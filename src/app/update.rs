use std::sync::Arc;
use std::time::Instant;

use iced::{Subscription, Task, window};

use crate::app::event::{AppEvent, RequestSnapshot};
use crate::app::state::{AppState, ToastKind};
use crate::component::header_bar::{HeaderBarEvent, HeaderBarState};
use crate::component::navbar::NavbarEvent;
use crate::component::request::{RequestPanelEvent, RequestPanelState};
use crate::component::response::{ResponsePanelEvent, ResponsePanelState};
use crate::component::sidebar::{ContextAction, SidebarEvent, SidebarState};
use crate::domain::{
    context_menu_data::ContextTarget, environment::EnvironmentProfile, folder_model::FolderModel,
    request_model::RequestSavedModel,
};
use crate::enums::auth_config::AuthConfig;
use crate::enums::method::HttpMethod;
use crate::infra::client::http_client::HttpClient;
use crate::infra::local_storage::conn::init_db;
use crate::infra::local_storage::{
    folder_repo::FolderRepository,
    request_repo::RequestSavedRepository,
    sqlite_repo::{DBRepository, SqliteRepository},
};
use crate::modal::{
    DeleteStatus, DeleteTarget, EnvironmentDraft, ModalEvent, ModalId, ModalKind, ModalManager,
    ModalPolicy,
};

impl AppState {
    pub fn new() -> (Self, Task<AppEvent>) {
        let state = Self {
            sidebar: SidebarState::new(),
            header_bar: HeaderBarState::new(),
            request_panel: RequestPanelState::new(),
            response_panel: ResponsePanelState::new(),
            navbar: NavbarEvent::new(),
            screen_size: None,
            http_client: HttpClient::new(),
            repo: None,
            toasts: Vec::new(),
            next_toast_id: 0,
            modal: ModalManager::default(),
            environment: EnvironmentProfile::default(),
        };

        let init_task = Task::perform(
            async {
                let pool = init_db().await.map_err(|e| e.to_string());
                match pool {
                    Ok(p) => {
                        let repo = SqliteRepository::new(p);
                        repo.init_db().await?;
                        Ok(Arc::new(repo))
                    }
                    Err(err) => {
                        tracing::error!("failed init app, because pooling db err : {err}");
                        Err(err)
                    }
                }
            },
            AppEvent::DatabaseReady,
        );

        (state, init_task)
    }

    pub fn subscription(&self) -> Subscription<AppEvent> {
        window::resize_events().map(|(_id, size)| AppEvent::ScreenSize(Some(size)))
    }

    pub fn update(&mut self, message: AppEvent, _now: Instant) -> Task<AppEvent> {
        match message {
            AppEvent::None => Task::none(),
            AppEvent::ToastExpired(id) | AppEvent::CloseToast(id) => {
                self.toasts.retain(|toast| toast.id != id);
                Task::none()
            }
            AppEvent::CopyCurlPreview => {
                let preview = self.modal.active().and_then(|active| match active.kind() {
                    ModalKind::CurlPreview { command, .. } => Some((active.id(), command.clone())),
                    _ => None,
                });

                match preview {
                    Some((id, command)) => Task::batch([
                        iced::clipboard::write(command),
                        Task::done(AppEvent::Modal(ModalEvent::CurlCopied { id })),
                    ]),
                    None => Task::none(),
                }
            }
            AppEvent::Sidebar(SidebarEvent::RenameFinished(result)) => {
                let task = self
                    .sidebar
                    .update(
                        SidebarEvent::RenameFinished(result.clone()),
                        self.repo.as_ref(),
                    )
                    .map(AppEvent::Sidebar);
                let toast = match result {
                    Ok(()) => {
                        self.push_toast(ToastKind::Success, "Name updated", "Saved to SQLite")
                    }
                    Err(err) => self.push_toast(ToastKind::Error, "Rename failed", err),
                };
                Task::batch([task, toast])
            }
            AppEvent::Sidebar(SidebarEvent::RequestCreated(result)) => {
                let task = self
                    .sidebar
                    .update(
                        SidebarEvent::RequestCreated(result.clone()),
                        self.repo.as_ref(),
                    )
                    .map(AppEvent::Sidebar);
                let toast = match result {
                    Ok(_) => self.push_toast(
                        ToastKind::Info,
                        "Request created",
                        "Ready to edit and send",
                    ),
                    Err(err) => self.push_toast(ToastKind::Error, "Create failed", err),
                };
                Task::batch([task, toast])
            }
            AppEvent::Sidebar(SidebarEvent::GenerateCurlReady(result)) => match result {
                Ok(command) => {
                    match self.modal.open(
                        ModalKind::CurlPreview {
                            command,
                            copied: false,
                        },
                        ModalPolicy::PREVIEW,
                    ) {
                        Ok(_) => {
                            self.sidebar.context_menu = None;
                            Task::none()
                        }
                        Err(err) => {
                            tracing::warn!("cannot open cURL preview modal: {:?}", err);
                            Task::none()
                        }
                    }
                }
                Err(err) => self.push_toast(ToastKind::Error, "Generate cURL failed", err),
            },
            AppEvent::Sidebar(SidebarEvent::CurrentRequestSaved {
                origin_revision,
                expected_id,
                result,
            }) => {
                self.header_bar.is_saving = false;
                match result {
                    Ok(id) => {
                        if AppState::same_selection(
                            origin_revision,
                            expected_id,
                            self.sidebar.selection_revision,
                            self.sidebar.active_request_id,
                        ) {
                            self.sidebar.active_request_id = Some(id);
                        }
                        // distinct from generic RequestSaved: INSERT returns the real ID
                        Task::done(AppEvent::Sidebar(SidebarEvent::ReloadWorkspace))
                    }
                    Err(err) => self.push_toast(ToastKind::Error, "Save request failed", err),
                }
            }
            AppEvent::DatabaseReady(Ok(repo)) => {
                tracing::info!("database ready");
                self.repo = Some(repo.clone());
                Task::done(AppEvent::Sidebar(SidebarEvent::ReloadWorkspace))
            }
            AppEvent::DatabaseReady(Err(err)) => {
                tracing::error!("failed to initialize db: {err}");
                Task::none()
            }
            AppEvent::Sidebar(SidebarEvent::SelectRequest(req)) => {
                if self.sidebar.active_request_id == req.id && req.id.is_some() {
                    // double-click generates two ordinary clicks before BeginRename
                    // do not discard unsaved editor changes when re-clicking the active row
                    self.sidebar.context_menu = None;
                    return Task::none();
                }
                self.sidebar.selection_revision = self.sidebar.selection_revision.wrapping_add(1);
                self.sidebar.context_menu = None;
                self.header_bar.url = req.url;
                self.header_bar.request_dir = req.name; //TODO: should append folder_name + request_name;
                self.header_bar.method = req.method.parse().unwrap_or(HttpMethod::Get);
                self.sidebar.active_request_id = req.id;
                self.sidebar.current_folder_id = req.folder_id;
                let task_response = self
                    .response_panel
                    .response_editor
                    .set_content(&req.response.unwrap_or_default());
                let task_request = self.request_panel.request_editor.set_content(&req.body);

                Task::batch(vec![task_response, task_request]).map(|_e| AppEvent::None)
            }
            AppEvent::ScreenSize(size) => {
                self.screen_size = size;
                Task::none()
            }
            AppEvent::Sidebar(SidebarEvent::ContextAction(target, ContextAction::Delete)) => {
                self.sidebar.context_menu = None;

                // Do not race a request's HTTP completion or SQLite save with deletion.
                if self.header_bar.is_sending || self.header_bar.is_saving {
                    return self.push_toast(
                        ToastKind::Info,
                        "Request in progress",
                        "Wait for the current request/save operation to finish before deleting it.",
                    );
                }

                let delete_target = match target {
                    ContextTarget::Request(id) => DeleteTarget::Request(id),
                    ContextTarget::Folder(id) => DeleteTarget::Folder(id),
                    ContextTarget::Workspace => return Task::none(),
                };

                if let Err(err) = self.modal.open(
                    ModalKind::ConfirmDelete {
                        target: delete_target,
                        status: DeleteStatus::Ready,
                    },
                    ModalPolicy::CONFIRM,
                ) {
                    tracing::warn!("cannot open delete confirmation modal: {:?}", err);
                }

                Task::none()
            }
            AppEvent::Navbar(crate::component::navbar::NavbarMessage::OpenEnvironments) => {
                self.open_environment_editor()
            }
            AppEvent::Navbar(msg) => self.navbar.update(msg).map(AppEvent::Navbar),
            AppEvent::Sidebar(SidebarEvent::HideWorkspace) => {
                self.navbar.show_workspace = false;
                self.sidebar.context_menu = None;
                Task::none()
            }
            AppEvent::ShowWorkspace => {
                self.navbar.show_workspace = true;
                Task::none()
            }
            AppEvent::Sidebar(msg) => self
                .sidebar
                .update(msg, self.repo.as_ref())
                .map(AppEvent::Sidebar),
            AppEvent::Header(msg) => {
                if matches!(msg, HeaderBarEvent::SendReqeust) {
                    return Task::done(AppEvent::ExecuteRequest);
                }
                if matches!(msg, HeaderBarEvent::UrlEdited(_)) {
                    self.response_panel.response_editor.editor.lose_focus();
                    self.request_panel.request_editor.editor.lose_focus();
                    return self.header_bar.update(msg).map(AppEvent::Header);
                }
                self.header_bar.update(msg).map(AppEvent::Header)
            }
            AppEvent::RequestPanel(msg) => {
                if matches!(msg, RequestPanelEvent::BodyEdited(_)) {
                    self.response_panel.response_editor.editor.lose_focus();
                    return self.request_panel.update(msg).map(AppEvent::RequestPanel);
                }
                self.request_panel.update(msg).map(AppEvent::RequestPanel)
            }
            AppEvent::ResponsePanel(msg) => {
                if matches!(msg, ResponsePanelEvent::ResponseEditorAction(_)) {
                    self.request_panel.request_editor.editor.lose_focus();
                    return self.response_panel.update(msg).map(AppEvent::ResponsePanel);
                }
                self.response_panel.update(msg).map(AppEvent::ResponsePanel)
            }
            AppEvent::ExecuteRequest => {
                if self.header_bar.is_sending || self.header_bar.is_saving {
                    return Task::none();
                }
                if self.repo.is_none() {
                    return self.push_toast(
                        ToastKind::Error,
                        "Database not ready",
                        "Cannot save the request yet",
                    );
                }
                self.header_bar.is_sending = true;
                let snapshot = RequestSnapshot {
                    id: self.sidebar.active_request_id,
                    folder_id: self.sidebar.current_folder_id,
                    selection_revision: self.sidebar.selection_revision,
                    method: self.header_bar.method,
                    url: self.header_bar.url.clone(),
                    body: self.request_panel.request_editor.editor.content(),
                };
                let client = self.http_client.clone();
                Task::perform(
                    async move {
                        let start_time = Instant::now();
                        let result = match snapshot.method {
                            HttpMethod::Get => client.get(&snapshot.url).await,
                            HttpMethod::Post => client.post(&snapshot.url, &snapshot.body).await,
                            HttpMethod::Put => client.put(&snapshot.url, &snapshot.body).await,
                            HttpMethod::Delete => {
                                client.delete(&snapshot.url, &snapshot.body).await
                            }
                            HttpMethod::Patch => client.patch(&snapshot.url, &snapshot.body).await,
                        };
                        let elapsed = start_time.elapsed();
                        let time_str = format!("{} ms", elapsed.as_millis());
                        let result = match result {
                            Ok(response) => {
                                let status_code = response.status().as_u16().to_string();
                                response
                                    .text()
                                    .await
                                    .map_err(|e| e.to_string())
                                    .map(|body| (body, status_code, time_str))
                            }
                            Err(err) => Err(err.to_string()),
                        };
                        (snapshot, result)
                    },
                    |(snapshot, result)| AppEvent::RequestFinish { snapshot, result },
                )
            }
            AppEvent::RequestFinish { snapshot, result } => {
                self.header_bar.is_sending = false;
                let same_selection = Self::same_selection(
                    snapshot.selection_revision,
                    snapshot.id,
                    self.sidebar.selection_revision,
                    self.sidebar.active_request_id,
                );
                let response_task = if same_selection {
                    self.response_panel
                        .update(ResponsePanelEvent::ResponseReceived(result.clone()))
                        .map(AppEvent::ResponsePanel)
                } else {
                    Task::none()
                };

                match result {
                    Ok((body, _status, _elapsed)) => {
                        // keep Send disabled until INSERT/UPDATE returns, this also
                        // prevents a second INSERT before the new ID is available
                        self.header_bar.is_saving = true;
                        let request = RequestSavedModel {
                            id: snapshot.id,
                            folder_id: snapshot.folder_id,
                            name: "New Request".to_string(),
                            method: snapshot.method.to_string(),
                            url: snapshot.url,
                            headers: vec![],
                            params: vec![],
                            auth: AuthConfig::None,
                            body: snapshot.body,
                            response: Some(body), // actual HTTP body, not the previous editor contents
                        };
                        Task::batch([
                            response_task,
                            Task::done(AppEvent::Sidebar(SidebarEvent::SaveCurrentRequest {
                                request,
                                origin_revision: snapshot.selection_revision,
                            })),
                        ])
                    }
                    Err(err) => Task::batch([
                        response_task,
                        self.push_toast(ToastKind::Error, "HTTP request failed", err),
                    ]),
                }
            }
            AppEvent::Modal(event) => match event {
                ModalEvent::Open { kind, policy } => {
                    if let Err(err) = self.modal.open(kind, policy) {
                        tracing::error!("cannot open modal: {:?}", err);
                    } else {
                        self.sidebar.context_menu = None;
                    }
                    Task::none()
                }
                ModalEvent::Dismiss { id, reason } => {
                    self.modal.dismiss(id, reason);
                    Task::none()
                }
                ModalEvent::ConfirmDelete { id } => self.start_delete(id),
                ModalEvent::CurlCopied { id } => {
                    self.modal.mark_curl_copied(id);
                    Task::none()
                }
                ModalEvent::EnvironmentNameChanged { id, value } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.set_name(value);
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableKeyChanged {
                    id,
                    variable_id,
                    value,
                } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.set_variable_key(variable_id, value);
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableValueChanged {
                    id,
                    variable_id,
                    value,
                } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.set_variable_value(variable_id, value);
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableEnabledChanged {
                    id,
                    variable_id,
                    enabled,
                } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.set_variable_enabled(variable_id, enabled);
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableSecretChanged {
                    id,
                    variable_id,
                    secret,
                } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.set_variable_secret(variable_id, secret);
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableAdded { id } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.add_variable();
                    }
                    Task::none()
                }
                ModalEvent::EnvironmentVariableRemoved { id, variable_id } => {
                    if let Some(draft) = self.modal.environment_draft_mut(id) {
                        draft.remove_variable(variable_id);
                    }
                    Task::none()
                }
                ModalEvent::SaveEnvironment { id } => self.save_environment(id),
                ModalEvent::DeleteFinished { id, target, result } => {
                    self.finish_delete(id, target, result)
                }
            },
        }
    }

    fn open_environment_editor(&mut self) -> Task<AppEvent> {
        let draft = EnvironmentDraft::from_profile(&self.environment);
        match self
            .modal
            .open(ModalKind::EnvironmentEditor { draft }, ModalPolicy::EDITOR)
        {
            Ok(_) => {
                self.sidebar.context_menu = None;
                Task::none()
            }
            Err(error) => {
                tracing::warn!("cannot open environment editor: {:?}", error);
                Task::none()
            }
        }
    }

    fn save_environment(&mut self, modal_id: ModalId) -> Task<AppEvent> {
        let Some(draft) = self.modal.environment_draft(modal_id).cloned() else {
            return Task::none();
        };

        match draft.validate() {
            Err(error) => {
                if let Some(current) = self.modal.environment_draft_mut(modal_id) {
                    current.error = Some(error);
                }
                Task::none()
            }
            Ok(profile) => {
                let variable_count = profile.variables.len();
                let environment_name = profile.name.clone();
                self.environment = profile;
                self.modal.close_if_current(modal_id);
                self.push_toast(
                    ToastKind::Success,
                    "Environment saved",
                    format!(
                        "{environment_name} saved for this session ({variable_count} variables)."
                    ),
                )
            }
        }
    }

    fn start_delete(&mut self, modal_id: ModalId) -> Task<AppEvent> {
        let Some(target) = self.modal.begin_delete(modal_id) else {
            return Task::none();
        };

        let Some(repo) = self.repo.clone() else {
            self.modal.fail_delete(
                modal_id,
                "The database is not ready yet. Please try again.".to_owned(),
            );
            return Task::none();
        };

        let completion_target = target.clone();
        Task::perform(
            async move {
                match target {
                    DeleteTarget::Request(id) => repo.delete_request(id).await,
                    DeleteTarget::Folder(id) => repo.delete_folder(id).await,
                }
            },
            move |result| {
                AppEvent::Modal(ModalEvent::DeleteFinished {
                    id: modal_id,
                    target: completion_target,
                    result,
                })
            },
        )
    }

    fn finish_delete(
        &mut self,
        modal_id: ModalId,
        target: DeleteTarget,
        result: Result<(), String>,
    ) -> Task<AppEvent> {
        match result {
            Err(error) => {
                self.modal.fail_delete(modal_id, error);
                Task::none()
            }
            Ok(()) => {
                if !self.modal.close_if_current(modal_id) {
                    tracing::debug!("delete finished for stale modal id: {:?}", modal_id);
                }

                let should_clear_selection = match &target {
                    DeleteTarget::Request(request_id) => {
                        self.sidebar.active_request_id == Some(*request_id)
                    }
                    DeleteTarget::Folder(folder_id) => Self::folder_contains_selected_folder(
                        &self.sidebar.folders,
                        *folder_id,
                        self.sidebar.current_folder_id,
                    ),
                };

                self.sidebar.context_menu = None;
                let reload = Task::done(AppEvent::Sidebar(SidebarEvent::ReloadWorkspace));
                let search_refresh = if self.sidebar.search_query.trim().is_empty() {
                    Task::none()
                } else {
                    Task::done(AppEvent::Sidebar(SidebarEvent::SearchChanged(
                        self.sidebar.search_query.clone(),
                    )))
                };
                let toast = match target {
                    DeleteTarget::Request(_) => self.push_toast(
                        ToastKind::Success,
                        "Request deleted",
                        "The saved request was removed from SQLite",
                    ),
                    DeleteTarget::Folder(_) => self.push_toast(
                        ToastKind::Success,
                        "Folder deleted",
                        "The folder was removed from SQLite",
                    ),
                };

                if should_clear_selection {
                    Task::batch([reload, search_refresh, self.clear_active_request(), toast])
                } else {
                    Task::batch([reload, search_refresh, toast])
                }
            }
        }
    }

    fn clear_active_request(&mut self) -> Task<AppEvent> {
        self.sidebar.selection_revision = self.sidebar.selection_revision.wrapping_add(1);
        self.sidebar.active_request_id = None;
        self.sidebar.current_folder_id = None;
        self.sidebar.renaming = None;

        self.header_bar.url.clear();
        self.header_bar.request_dir.clear();
        self.header_bar.method = HttpMethod::Get;

        self.response_panel.status_text = "Waiting".to_owned();
        self.response_panel.time_text.clear();

        let request_task = self.request_panel.request_editor.set_content("");
        let response_task = self
            .response_panel
            .response_editor
            .set_content("// Response data will appear here after you send a request");

        Task::batch([
            request_task.map(|_| AppEvent::None),
            response_task.map(|_| AppEvent::None),
        ])
    }

    fn folder_contains_selected_folder(
        folders: &[FolderModel],
        target_folder_id: i64,
        selected_folder_id: Option<i64>,
    ) -> bool {
        let Some(selected_folder_id) = selected_folder_id else {
            return false;
        };

        fn contains_descendant(folder: &FolderModel, selected_folder_id: i64) -> bool {
            folder.id == Some(selected_folder_id)
                || folder
                    .subfolders
                    .iter()
                    .any(|child| contains_descendant(child, selected_folder_id))
        }

        fn find_target(
            folders: &[FolderModel],
            target_folder_id: i64,
            selected_folder_id: i64,
        ) -> bool {
            folders.iter().any(|folder| {
                if folder.id == Some(target_folder_id) {
                    contains_descendant(folder, selected_folder_id)
                } else {
                    find_target(&folder.subfolders, target_folder_id, selected_folder_id)
                }
            })
        }

        find_target(folders, target_folder_id, selected_folder_id)
    }

    fn same_selection(
        origin_revision: u64,
        expected_id: Option<i64>,
        current_revision: u64,
        active_id: Option<i64>,
    ) -> bool {
        origin_revision == current_revision && expected_id == active_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_id_is_adopted_only_by_original_editor_selection() {
        assert!(AppState::same_selection(9, None, 9, None));
        assert!(!AppState::same_selection(9, None, 10, None));
        assert!(!AppState::same_selection(9, Some(3), 9, Some(4)));
        assert!(AppState::same_selection(9, Some(3), 9, Some(3)));
    }
}
