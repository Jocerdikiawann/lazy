use std::sync::Arc;

use iced::Size;

use crate::{
    component::{
        header_bar::HeaderBarEvent, navbar::NavbarMessage, request::RequestPanelEvent,
        response::ResponsePanelEvent, sidebar::SidebarEvent,
    },
    enums::method::HttpMethod,
    infra::local_storage::sqlite_repo::SqliteRepository,
    modal::ModalEvent,
};

#[derive(Debug, Clone)]
pub enum AppEvent {
    Sidebar(SidebarEvent),
    Header(HeaderBarEvent),
    RequestPanel(RequestPanelEvent),
    ResponsePanel(ResponsePanelEvent),
    Navbar(NavbarMessage),
    ExecuteRequest,
    RequestFinish {
        snapshot: RequestSnapshot,
        result: Result<(String, String, String), String>,
    },
    ToastExpired(u64),
    CloseToast(u64),
    CopyCurlPreview,
    ScreenSize(Option<Size<f32>>),
    ShowWorkspace,
    Modal(ModalEvent),

    DatabaseReady(Result<Arc<SqliteRepository>, String>),
    None,
}

/// snapshot from Send time, not mutable editor state at HTTP completion time
#[derive(Debug, Clone)]
pub struct RequestSnapshot {
    pub(super) id: Option<i64>,
    pub(super) folder_id: Option<i64>,
    pub(super) selection_revision: u64,
    pub(super) method: HttpMethod,
    pub(super) url: String,
    pub(super) body: String,
}
