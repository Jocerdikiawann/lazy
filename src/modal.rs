mod event;
mod frame;
mod manager;
mod state;
pub(crate) mod environment;
pub(crate) mod view;

pub(crate) mod confirm_delete;
pub(crate) mod curl_preview;

pub use state::{
    ActiveModal, DeleteStatus, DeleteTarget, DismissReason, EnvironmentDraft, ModalId, ModalKind, ModalPolicy,
};

pub use event::ModalEvent;
pub use manager::{ModalManager, ModalOpenError};
