use std::sync::Arc;

use iced::{
    Alignment, Background, Element, Length, Task,
    widget::{
        self, Space, button, column, container, mouse_area, row, space::horizontal, text,
        text_input,
    },
};

use crate::{
    component::{
        context_menu_widget::ContextMenu,
        rename_field::RenameField,
        sidebar::{
            event::{ContextAction, SidebarEvent},
            state::SidebarState,
        },
    },
    domain::{
        context_menu_data::{ContextMenuData, ContextTarget},
        folder_model::FolderModel,
        request_model::RequestSavedModel,
    },
    enums::method::HttpMethod,
    icon::icon,
    infra::local_storage::{folder_repo::FolderRepository, sqlite_repo::SqliteRepository},
    style::{method_color::get_method_color, text_input::LazyTextInput},
    theme::colors::{BG, BORDER, BTN_BG, MUTED, TEXT, VIOLET},
};

impl SidebarState {
    pub fn view<'a>(&'a self) -> Element<'a, SidebarEvent> {
        let header = row![
            column![
                text("Collections").size(15).color(TEXT),
                text("Your API workspaces").size(10).color(MUTED),
            ]
            .spacing(3),
            horizontal(),
            button(icon("fa-angle-left").size(15).color(MUTED))
                .style(|_, status| button::Style {
                    background: Some(if matches!(status, button::Status::Hovered) {
                        BTN_BG.into()
                    } else {
                        BG.into()
                    }),
                    border: iced::Border {
                        color: BORDER,
                        width: 1.0,
                        radius: 6.0.into(),
                    },
                    text_color: MUTED,
                    ..Default::default()
                })
                .on_press(SidebarEvent::HideWorkspace)
                .padding([5, 7]),
            button(icon("fa-plus").size(17))
                .style(|_theme, _style| button::Style {
                    background: Background::Color(BTN_BG).into(),
                    border: iced::Border {
                        color: BORDER,
                        width: 1.0,
                        radius: 1.0.into(),
                    },
                    text_color: VIOLET,
                    ..Default::default()
                })
                .on_press(SidebarEvent::CreateFolder(None))
                .padding([3, 10]),
        ]
        .align_y(Alignment::Center);

        let search_bar = text_input("Search requests by name or URL...", &self.search_query)
            .on_input(SidebarEvent::SearchChanged)
            .padding([9, 10])
            .size(12)
            .search_style();

        let mut workspace_tree = column![].spacing(6);
        if self.search_query.trim().is_empty() {
            for folder in &self.folders {
                workspace_tree =
                    workspace_tree.push(self.render_folder(folder, 0, self.context_menu));
            }
            for req in &self.root_requests {
                workspace_tree =
                    workspace_tree.push(self.render_request_item(req, 0, self.context_menu));
            }
        } else {
            for item in &self.search_results {
                let method = item.method.parse().unwrap_or(HttpMethod::Get);
                let content = row![
                    text(&item.method).size(10).color(get_method_color(&method)),
                    column![
                        text(&item.name).size(12).color(TEXT),
                        text(&item.url).size(10).color(MUTED),
                    ]
                    .spacing(3)
                    .width(Length::Fill),
                ]
                .spacing(9)
                .align_y(Alignment::Center);
                workspace_tree = workspace_tree.push(
                    button(content)
                        .on_press(SidebarEvent::SearchSelect(item.id))
                        .width(Length::Fill)
                        .padding([8, 6])
                        .style(|_, status| button::Style {
                            background: matches!(
                                status,
                                button::Status::Hovered | button::Status::Pressed
                            )
                            .then_some(BTN_BG.into()),
                            text_color: TEXT,
                            border: iced::Border {
                                radius: 6.0.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }),
                );
            }
            if self.search_pending {
                workspace_tree =
                    workspace_tree.push(text("Searching SQLite…").size(11).color(MUTED));
            } else if self.search_results.is_empty() {
                workspace_tree =
                    workspace_tree.push(text("No matching requests").size(11).color(MUTED));
            }
        }
        let list = iced::widget::scrollable(workspace_tree)
            .height(Length::Fill)
            .width(Length::Fill);
        let mut contents = column![header, search_bar, list];
        if let Some(status) = &self.status {
            contents = contents.push(text(status).size(10).color(MUTED));
        }
        let sidebar_content = container(
            contents
                .spacing(14)
                .padding([18, 10])
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| container::Style {
            background: Some(BG.into()),
            border: iced::Border {
                color: BORDER,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        });

        let target = ContextTarget::Workspace;

        let position = self
            .context_menu
            .and_then(|menu| (menu.target == target).then_some(menu.position));

        ContextMenu::new(
            sidebar_content,
            Self::context_menu(target),
            position,
            move |point| SidebarEvent::OpenContextMenu(target, point),
            SidebarEvent::CloseContextMenu,
        )
        .into()
    }

    fn render_folder<'a>(
        &'a self,
        folder: &'a FolderModel,
        depth: usize,
        active_menu: Option<ContextMenuData>,
    ) -> Element<'a, SidebarEvent> {
        let indent = (depth * 12) as f32;

        let name: Element<'_, SidebarEvent> = match folder.id {
            Some(id) => self.rename_input(ContextTarget::Folder(id), &folder.name),
            None => text(&folder.name).size(13).color(TEXT).into(),
        };

        let is_open = folder
            .id
            .map_or(false, |id| self.expanded_folders.contains(&id));

        let folder_icon = if is_open {
            "fa-folder_open"
        } else {
            "fa-folder"
        };

        let folder_header = row![
            Space::new().width(indent),
            icon(&folder_icon).size(13).color(VIOLET),
            name
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        let folder_header: Element<'_, SidebarEvent> = match folder.id {
            Some(id) if !self.is_renaming(ContextTarget::Folder(id)) => mouse_area(folder_header)
                .on_double_click(SidebarEvent::BeginRename(ContextTarget::Folder(id)))
                .on_press(SidebarEvent::ExpandedFolder(id))
                .into(),
            _ => folder_header.into(),
        };
        let folder_header = Self::with_context_menu(
            folder_header,
            folder.id.map(ContextTarget::Folder),
            active_menu,
        );

        let mut children = column![folder_header].spacing(4);

        if is_open {
            for subfolder in &folder.subfolders {
                children = children.push(self.render_folder(subfolder, depth + 1, active_menu));
            }

            for req in &folder.requests {
                children = children.push(self.render_request_item(req, depth + 1, active_menu));
            }
        }

        children.into()
    }

    fn render_request_item<'a>(
        &'a self,
        req: &'a RequestSavedModel,
        depth: usize,
        active_menu: Option<ContextMenuData>,
    ) -> Element<'a, SidebarEvent> {
        let indent = (depth * 12) as f32;
        let method = req.method.parse().unwrap_or(HttpMethod::Get);
        let method_color = get_method_color(&method);

        let name: Element<'_, SidebarEvent> = match req.id {
            Some(id) => self.rename_input(ContextTarget::Request(id), &req.name),
            None => text(&req.name).size(12).into(),
        };

        let item_content = row![
            Space::new().width(indent),
            text(&req.method).size(9).color(method_color),
            name
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let editing = req
            .id
            .is_some_and(|id| self.is_renaming(ContextTarget::Request(id)));
        // One mouse_area owns BOTH callbacks. A nested on_double_click mouse_area
        // captures the left press before an outer on_press can select the request.
        let item_content: Element<'_, SidebarEvent> = match req.id {
            Some(id) if !editing => mouse_area(item_content)
                .on_press(SidebarEvent::SelectRequest(req.clone()))
                .on_double_click(SidebarEvent::BeginRename(ContextTarget::Request(id)))
                .into(),
            _ => item_content.into(),
        };
        let request_content = Self::with_context_menu(
            item_content,
            req.id.map(ContextTarget::Request),
            active_menu,
        );

        let selected = req.id.is_some() && req.id == self.active_request_id;
        container(request_content)
            .width(Length::Fill)
            .padding([7, 8])
            .style(move |_| container::Style {
                background: selected.then_some(BTN_BG.into()),
                border: iced::Border {
                    color: if selected { VIOLET } else { BG },
                    width: if selected { 1.0 } else { 0.0 },
                    radius: 7.0.into(),
                },
                ..Default::default()
            })
            .into()
    }

    fn context_menu(target: ContextTarget) -> Element<'static, SidebarEvent> {
        use crate::component::menu::{MenuItem, menu};

        let actions: &[(&str, ContextAction)] = match target {
            ContextTarget::Workspace => &[
                ("Create Request", ContextAction::CreateRequest),
                ("Create Folder", ContextAction::CreateFolder),
            ],
            ContextTarget::Folder(_) => &[
                ("Create Request", ContextAction::CreateRequest),
                ("Create Folder", ContextAction::CreateFolder),
                ("Rename", ContextAction::Rename),
                ("Delete", ContextAction::Delete),
            ],
            ContextTarget::Request(_) => &[
                ("Rename", ContextAction::Rename),
                ("Duplicate", ContextAction::Duplicate),
                ("Generate cURL", ContextAction::GenerateCurl),
                ("Delete", ContextAction::Delete),
            ],
        };

        let items = actions
            .iter()
            .map(|(label, action)| {
                MenuItem::new(*label, SidebarEvent::ContextAction(target, *action))
            })
            .collect();

        menu(items)
    }

    fn with_context_menu<'a>(
        content: impl Into<Element<'a, SidebarEvent>>,
        target: Option<ContextTarget>,
        active_menu: Option<ContextMenuData>,
    ) -> Element<'a, SidebarEvent> {
        let content = content.into();

        let Some(target) = target else {
            return content;
        };

        let position =
            active_menu.and_then(|menu| (menu.target == target).then_some(menu.position));

        ContextMenu::new(
            content,
            Self::context_menu(target),
            position,
            move |point| SidebarEvent::OpenContextMenu(target, point),
            SidebarEvent::CloseContextMenu,
        )
        .into()
    }

    pub(super) fn reload_workspace(repo: Option<&Arc<SqliteRepository>>) -> Task<SidebarEvent> {
        let Some(repo) = repo.cloned() else {
            tracing::warn!("Repository is not ready");
            return Task::none();
        };

        Task::perform(
            async move { repo.fetch_workspace_tree().await },
            SidebarEvent::WorkspaceRender,
        )
    }

    fn find_folder_name(folders: &[FolderModel], id: i64) -> Option<&str> {
        for folder in folders {
            if folder.id == Some(id) {
                return Some(&folder.name);
            }

            if let Some(name) = Self::find_folder_name(&folder.subfolders, id) {
                return Some(name);
            }
        }

        None
    }

    fn find_request_name(folders: &[FolderModel], id: i64) -> Option<&str> {
        for folder in folders {
            if let Some(req) = folder.requests.iter().find(|req| req.id == Some(id)) {
                return Some(&req.name);
            }

            if let Some(name) = Self::find_request_name(&folder.subfolders, id) {
                return Some(name);
            }
        }

        None
    }

    pub(super) fn target_name(&self, target: ContextTarget) -> Option<&str> {
        match target {
            ContextTarget::Folder(id) => Self::find_folder_name(&self.folders, id),

            ContextTarget::Request(id) => self
                .root_requests
                .iter()
                .find(|req| req.id == Some(id))
                .map(|req| req.name.as_str())
                .or_else(|| Self::find_request_name(&self.folders, id)),

            ContextTarget::Workspace => None,
        }
    }

    fn is_renaming(&self, target: ContextTarget) -> bool {
        self.renaming
            .as_ref()
            .is_some_and(|state| state.target == target)
    }

    fn rename_input<'a>(
        &'a self,
        target: ContextTarget,
        name: &'a str,
    ) -> Element<'a, SidebarEvent> {
        if let Some(state) = &self.renaming {
            if state.target == target {
                let id = widget::Id::new("sidebar-rename");
                let input = text_input("Name", &state.draft)
                    .id(id)
                    .on_input(SidebarEvent::RenameChanged)
                    .on_submit(SidebarEvent::CommitRename)
                    .size(12)
                    .padding(4);
                return RenameField::new(
                    input,
                    SidebarEvent::CommitRename,
                    SidebarEvent::CancelRename,
                )
                .into();
            }
        }

        text(name).size(12).color(TEXT).into()
    }
}
