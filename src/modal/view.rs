use iced::Element;

use crate::{app::AppEvent, modal::ActiveModal};

/// The single presentation dispatch point for modal contents.
///
/// A new modal adds one domain variant and one renderer module. Placement,
/// backdrop handling, keyboard policy and input isolation remain in ModalHost.
pub(crate) fn view<'a>(active: &'a ActiveModal) -> Element<'a, AppEvent> {
    match active.kind() {
        super::ModalKind::ConfirmDelete { .. } => super::confirm_delete::view(active),
        super::ModalKind::CurlPreview { .. } => super::curl_preview::view(active),
        super::ModalKind::EnvironmentEditor { .. } => super::environment::view(active),
    }
}
