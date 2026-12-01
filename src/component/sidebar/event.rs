use iced::Point;

use crate::domain::{
    context_menu_data::ContextTarget, request_model::RequestSavedModel,
    workspace_tree::WorkspaceTree,
};

#[derive(Debug, Clone, Copy)]
pub enum ContextAction {
    CreateRequest,
    CreateFolder,
    Duplicate,
    Delete,
    Rename,
    GenerateCurl,
}

#[derive(Debug, Clone)]
pub enum SidebarEvent {
    SelectRequest(RequestSavedModel),
    ExpandedFolder(i64),

    // Commands
    CreateFolder(Option<i64>),
    CreateRequest(RequestSavedModel),
    SaveCurrentRequest {
        request: RequestSavedModel,
        origin_revision: u64,
    },
    CurrentRequestSaved {
        origin_revision: u64,
        expected_id: Option<i64>,
        result: Result<i64, String>,
    },
    ReloadWorkspace,
    DeleteRequest(Option<i64>),
    DeleteFolder(Option<i64>),

    // Database results
    WorkspaceRender(Result<WorkspaceTree, String>),
    RequestSaved(Result<i64, String>),
    RequestCreated(Result<i64, String>),

    // Context menu
    OpenContextMenu(ContextTarget, Point),
    CloseContextMenu,
    ContextAction(ContextTarget, ContextAction),

    BeginRename(ContextTarget),
    RenameChanged(String),
    CommitRename,
    CancelRename,
    RenameFinished(Result<(), String>),
    SearchChanged(String),
    SearchDebounced(u64),
    SearchFinished(
        u64,
        Result<Vec<crate::infra::local_storage::request_repo::RequestSearchResult>, String>,
    ),
    SearchSelect(i64),
    RequestLoaded(Result<RequestSavedModel, String>),
    GenerateCurlReady(Result<String, String>),
}
