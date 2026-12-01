use std::{collections::HashSet, sync::Arc};

use iced::{
    Task,
    widget::{self},
};

use crate::{
    component::sidebar::{
        event::{ContextAction, SidebarEvent},
        state::{RenameState, SidebarState},
    },
    domain::{
        context_menu_data::{ContextMenuData, ContextTarget},
        request_model::RequestSavedModel,
    },
    enums::method::HttpMethod,
    infra::local_storage::{
        folder_repo::FolderRepository, request_repo::RequestSavedRepository,
        sqlite_repo::SqliteRepository,
    },
};

impl SidebarState {
    pub fn new() -> Self {
        Self {
            folders: Vec::new(),
            root_requests: Vec::new(),
            active_request_id: None,
            selection_revision: 0,
            current_folder_id: None,
            context_menu: None,
            renaming: None,
            search_query: String::new(),
            search_results: Vec::new(),
            search_revision: 0,
            search_pending: false,
            status: None,
            rename_saving: false,
            expanded_folders: HashSet::new(),
        }
    }
    fn new_request(folder_id: Option<i64>) -> RequestSavedModel {
        RequestSavedModel {
            id: None,
            folder_id,
            name: "New Request".into(),
            method: HttpMethod::Get.to_string(),
            url: String::new(),
            headers: Vec::new(),
            params: Vec::new(),
            auth: crate::enums::auth_config::AuthConfig::None,
            body: String::new(),
            response: None,
        }
    }

    pub fn update(
        &mut self,
        event: SidebarEvent,
        repo: Option<&Arc<SqliteRepository>>,
    ) -> Task<SidebarEvent> {
        match event {
            SidebarEvent::ContextAction(target, action) => {
                self.context_menu = None;

                match (target, action) {
                    (ContextTarget::Workspace, ContextAction::CreateFolder) => {
                        self.update(SidebarEvent::CreateFolder(None), repo)
                    }

                    (ContextTarget::Folder(id), ContextAction::CreateFolder) => {
                        self.update(SidebarEvent::CreateFolder(Some(id)), repo)
                    }

                    (ContextTarget::Workspace, ContextAction::CreateRequest) => {
                        self.update(SidebarEvent::CreateRequest(Self::new_request(None)), repo)
                    }

                    (ContextTarget::Folder(id), ContextAction::CreateRequest) => self.update(
                        SidebarEvent::CreateRequest(Self::new_request(Some(id))),
                        repo,
                    ),

                    (ContextTarget::Request(id), ContextAction::Duplicate) => {
                        tracing::info!("Duplicate request {id}");
                        Task::none()
                    }

                    (ContextTarget::Request(id), ContextAction::Delete) => {
                        self.update(SidebarEvent::DeleteRequest(Some(id)), repo)
                    }

                    (ContextTarget::Folder(id), ContextAction::Delete) => {
                        self.update(SidebarEvent::DeleteFolder(Some(id)), repo)
                    }

                    (ContextTarget::Folder(id), ContextAction::Rename) => {
                        self.update(SidebarEvent::BeginRename(ContextTarget::Folder(id)), repo)
                    }

                    (ContextTarget::Request(id), ContextAction::Rename) => {
                        self.update(SidebarEvent::BeginRename(ContextTarget::Request(id)), repo)
                    }

                    (ContextTarget::Request(id), ContextAction::GenerateCurl) => {
                        let Some(repo) = repo.cloned() else {
                            return Task::none();
                        };
                        Task::perform(
                            async move {
                                let request = repo.fetch_request_by_id(id).await?;
                                Ok(crate::utils::curl::generate_curl_for_request(&request))
                            },
                            SidebarEvent::GenerateCurlReady,
                        )
                    }
                    _ => Task::none(),
                }
            }
            SidebarEvent::OpenContextMenu(target, position) => {
                self.context_menu = Some(ContextMenuData { target, position });

                Task::none()
            }
            SidebarEvent::CloseContextMenu => {
                self.context_menu = None;
                Task::none()
            }
            // AppState handles selection because the editor belongs to AppState
            SidebarEvent::SelectRequest(_) => Task::none(),
            SidebarEvent::CurrentRequestSaved { .. } => Task::none(),
            SidebarEvent::DeleteRequest(id) => {
                let Some(repo) = repo.cloned() else {
                    tracing::error!("Cannot delete request: repository unavailable");
                    return Task::none();
                };

                Task::perform(
                    async move {
                        repo.delete_request(id)
                            .await
                            .map(|_| id.expect("id should be exist"))
                            .map_err(|err| err.to_string())
                    },
                    SidebarEvent::RequestSaved,
                )
            }
            SidebarEvent::DeleteFolder(id) => {
                let Some(repo) = repo.cloned() else {
                    tracing::error!("Cannot delete request: repository unavailable");
                    return Task::none();
                };
                Task::perform(
                    async move {
                        repo.delete_folder(id)
                            .await
                            .map(|_| id.expect("id should be exist"))
                            .map_err(|err| err.to_string())
                    },
                    SidebarEvent::RequestSaved,
                )
            }
            SidebarEvent::CreateFolder(id) => {
                if let Some(repo) = repo {
                    let repo = repo.clone();
                    Task::perform(
                        async move {
                            repo.save_folder("New Folder", id).await?;
                            repo.fetch_workspace_tree().await
                        },
                        SidebarEvent::WorkspaceRender,
                    )
                } else {
                    Task::none()
                }
            }
            SidebarEvent::CreateRequest(request) => {
                let Some(repo) = repo.cloned() else {
                    tracing::error!("Cannot create request: repository unavailable");
                    return Task::none();
                };

                Task::perform(
                    async move {
                        repo.save_request(&request)
                            .await
                            .map_err(|err| err.to_string())
                    },
                    SidebarEvent::RequestCreated,
                )
            }
            SidebarEvent::SaveCurrentRequest {
                request,
                origin_revision,
            } => {
                let expected_id = request.id;
                let Some(repo) = repo.cloned() else {
                    tracing::error!("Cannot save request: repository unavailable");
                    return Task::none();
                };

                Task::perform(
                    async move {
                        let result = if let Some(id) = request.id {
                            // Keep stored metadata, which is not represented in the editor yet.
                            // In particular, do not overwrite a renamed item with "New Request".
                            match repo.fetch_request_by_id(id).await {
                                Ok(mut existing) => {
                                    existing.method = request.method;
                                    existing.url = request.url;
                                    existing.body = request.body;
                                    existing.response = request.response;
                                    repo.update_request(&existing).await.map(|_| id)
                                }
                                Err(err) => Err(err),
                            }
                        } else {
                            repo.save_request(&request).await
                        };

                        result.map_err(|err| err.to_string())
                    },
                    move |result| SidebarEvent::CurrentRequestSaved {
                        origin_revision,
                        expected_id,
                        result,
                    },
                )
            }
            SidebarEvent::WorkspaceRender(result) => {
                match result {
                    Ok(res) => {
                        self.folders = res.folders;
                        self.root_requests = res.requests;
                    }
                    Err(err) => tracing::error!("Failed render workspace: {err}"),
                }
                Task::none()
            }

            SidebarEvent::RequestCreated(result) => match result {
                Ok(id) => Task::batch([
                    Self::reload_workspace(repo),
                    self.update(SidebarEvent::SearchSelect(id), repo),
                ]),
                Err(err) => {
                    self.status = Some(format!("Create failed: {err}"));
                    Task::none()
                }
            },
            SidebarEvent::RequestSaved(result) => match result {
                Ok(id) => {
                    tracing::debug!("Request saved successfully: {id}");
                    Self::reload_workspace(repo)
                }

                Err(err) => {
                    tracing::error!("Failed to save request: {err}");
                    Task::none()
                }
            },
            SidebarEvent::ReloadWorkspace => Self::reload_workspace(repo),
            SidebarEvent::BeginRename(target) => {
                let Some(name) = self.target_name(target) else {
                    return Task::none();
                };

                if self.rename_saving {
                    return Task::none();
                }
                self.renaming = Some(RenameState {
                    target,
                    original_name: name.to_owned(),
                    draft: name.to_owned(),
                });

                self.context_menu = None;
                let id = widget::Id::new("sidebar-rename");
                Task::batch([
                    iced::widget::operation::focus(id.clone()),
                    iced::widget::operation::select_all(id),
                ])
            }
            SidebarEvent::RenameChanged(value) => {
                if let Some(state) = &mut self.renaming {
                    state.draft = value;
                }

                Task::none()
            }
            SidebarEvent::CancelRename => {
                if !self.rename_saving {
                    self.renaming = None;
                }
                Task::none()
            }
            SidebarEvent::CommitRename => {
                if self.rename_saving {
                    return Task::none();
                }
                let Some(state) = self.renaming.clone() else {
                    return Task::none();
                };

                let name = state.draft.trim().to_owned();
                if name.is_empty() {
                    self.status = Some("Name cannot be empty".to_owned());
                    return Task::none();
                }

                if name == state.original_name {
                    self.renaming = None;
                    return Task::none();
                }

                let Some(repo) = repo.cloned() else {
                    return Task::none();
                };

                self.rename_saving = true;
                Task::perform(
                    async move {
                        match state.target {
                            ContextTarget::Folder(id) => repo
                                .rename_folder(Some(id), &name)
                                .await
                                .map_err(|err| err.to_string()),

                            ContextTarget::Request(id) => repo
                                .rename_request(Some(id), &name)
                                .await
                                .map_err(|err| err.to_string()),

                            ContextTarget::Workspace => Ok(()),
                        }
                    },
                    SidebarEvent::RenameFinished,
                )
            }
            SidebarEvent::RenameFinished(result) => {
                self.rename_saving = false;
                match result {
                    Ok(()) => {
                        self.renaming = None;
                        Self::reload_workspace(repo)
                    }
                    Err(err) => {
                        self.status = Some(format!("Rename failed: {err}"));
                        tracing::error!("Rename failed: {err}");
                        Task::none()
                    }
                }
            }
            SidebarEvent::SearchChanged(value) => {
                self.search_query = value;
                self.search_revision = self.search_revision.wrapping_add(1);
                self.search_results.clear();
                self.search_pending = !self.search_query.trim().is_empty();
                if !self.search_pending {
                    return Task::none();
                }
                let revision = self.search_revision;
                Task::perform(
                    async move {
                        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        revision
                    },
                    SidebarEvent::SearchDebounced,
                )
            }
            SidebarEvent::SearchDebounced(revision) => {
                if revision != self.search_revision {
                    return Task::none();
                }
                let Some(repo) = repo.cloned() else {
                    return Task::none();
                };
                let query = self.search_query.trim().to_owned();
                Task::perform(
                    async move { (revision, repo.search_requests(&query).await) },
                    |(revision, result)| SidebarEvent::SearchFinished(revision, result),
                )
            }
            SidebarEvent::SearchFinished(revision, result) => {
                if revision == self.search_revision {
                    self.search_pending = false;
                    match result {
                        Ok(items) => self.search_results = items,
                        Err(err) => self.status = Some(format!("Search failed: {err}")),
                    }
                }
                Task::none()
            }
            SidebarEvent::SearchSelect(id) => {
                let Some(repo) = repo.cloned() else {
                    return Task::none();
                };
                Task::perform(
                    async move { repo.fetch_request_by_id(id).await },
                    SidebarEvent::RequestLoaded,
                )
            }
            SidebarEvent::RequestLoaded(result) => match result {
                Ok(req) => Task::done(SidebarEvent::SelectRequest(req)),
                Err(err) => {
                    self.status = Some(err);
                    Task::none()
                }
            },
            // AppState opens the app-level cURL preview / error toast.
            SidebarEvent::GenerateCurlReady(_) => Task::none(),
            SidebarEvent::ExpandedFolder(id) => {
                if !self.expanded_folders.insert(id) {
                    self.expanded_folders.remove(&id);
                }

                Task::none()
            }
        }
    }
}
