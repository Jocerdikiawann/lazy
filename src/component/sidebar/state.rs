use std::collections::HashSet;

use crate::domain::{
    context_menu_data::{ContextMenuData, ContextTarget},
    folder_model::FolderModel,
    request_model::RequestSavedModel,
};

#[derive(Debug, Clone)]
pub struct RenameState {
    pub target: ContextTarget,
    pub original_name: String,
    pub draft: String,
}

pub struct SidebarState {
    pub folders: Vec<FolderModel>,
    pub root_requests: Vec<RequestSavedModel>,

    pub active_request_id: Option<i64>,
    // incremented when selecting a different request, so async saves cannot hijack selection
    pub selection_revision: u64,
    pub current_folder_id: Option<i64>,

    pub context_menu: Option<ContextMenuData>,

    pub renaming: Option<RenameState>,
    pub search_query: String,
    pub search_results: Vec<crate::infra::local_storage::request_repo::RequestSearchResult>,
    pub search_revision: u64,
    pub search_pending: bool,
    pub status: Option<String>,
    pub rename_saving: bool,
    pub expanded_folders: HashSet<i64>,
}
