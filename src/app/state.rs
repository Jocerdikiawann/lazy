use std::sync::Arc;

use iced::Size;

use crate::{
    component::{
        header_bar::HeaderBarState, navbar::NavbarEvent, request::RequestPanelState,
        response::ResponsePanelState, sidebar::SidebarState,
    },
    domain::environment::EnvironmentProfile,
    infra::{client::http_client::HttpClient, local_storage::sqlite_repo::SqliteRepository},
    modal::ModalManager,
};

pub struct AppState {
    pub(super) sidebar: SidebarState,
    pub(super) header_bar: HeaderBarState,
    pub(super) request_panel: RequestPanelState,
    pub(super) response_panel: ResponsePanelState,
    pub(super) navbar: NavbarEvent,
    pub(super) screen_size: Option<Size<f32>>,
    pub(super) http_client: HttpClient,
    pub(super) repo: Option<Arc<SqliteRepository>>,
    pub(super) toasts: Vec<ToastNotification>,
    pub(super) next_toast_id: u64,
    pub(super) modal: ModalManager,
    pub(super) environment: EnvironmentProfile,
}

#[derive(Debug, Clone, Copy)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct ToastNotification {
    pub(super) id: u64,
    pub(super) title: String,
    pub(super) description: String,
    pub(super) kind: ToastKind,
}
