use iced::{
    Alignment, Element, Length,
    widget::{button, column, container, row, space::horizontal, text},
};

use crate::{
    app::AppEvent,
    modal::{ActiveModal, DeleteStatus, DeleteTarget, DismissReason, ModalEvent, ModalKind},
    theme::colors,
};

use super::frame::modal_frame;

pub fn view<'a>(active: &'a ActiveModal) -> Element<'a, AppEvent> {
    let ModalKind::ConfirmDelete { target, status } = active.kind() else {
        return text("Invalid modal state").into();
    };

    let id = active.id();
    let busy = matches!(status, DeleteStatus::Deleting);

    let (title, description, target_label) = match target {
        DeleteTarget::Request(request_id) => (
            "Delete request?",
            "This saved request will be permanently removed from your collection.",
            format!("Request #{request_id}"),
        ),
        DeleteTarget::Folder(folder_id) => (
            "Delete folder?",
            "This folder will be removed from your collection. The final effect on related rows follows your SQLite foreign-key rules.",
            format!("Folder #{folder_id}"),
        ),
    };

    let mut body = column![
        text(target_label).size(13).color(colors::TEXT),
        text(description)
            .size(12)
            .color(colors::MUTED),
        text("This action cannot be undone.")
            .size(11)
            .color(colors::ORANGE),
    ]
    .spacing(10);

    if let DeleteStatus::Failed(error) = status {
        body = body.push(
            container(
                text(error.as_str())
                    .size(11)
                    .color(colors::RED),
            )
            .width(Length::Fill)
            .padding(10)
            .style(|_| container::Style {
                background: Some(iced::Color::from_rgba(0.42, 0.08, 0.14, 0.22).into()),
                border: iced::Border {
                    color: colors::RED,
                    width: 1.0,
                    radius: 7.0.into(),
                },
                ..Default::default()
            }),
        );
    }

    if busy {
        body = body.push(text("Deleting… please keep this dialog open.").size(11).color(colors::CYAN));
    }

    let close_message = (!busy).then_some(AppEvent::Modal(ModalEvent::Dismiss {
        id,
        reason: DismissReason::CloseButton,
    }));

    let cancel = button(text("Cancel").size(12).color(colors::TEXT))
        .on_press_maybe(close_message.clone())
        .padding([9, 15])
        .style(|_, _| button::Style {
            background: Some(colors::BTN_BG.into()),
            text_color: colors::TEXT,
            border: iced::Border {
                color: colors::BORDER,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        });

    let confirm_label = match status {
        DeleteStatus::Deleting => "Deleting…",
        DeleteStatus::Failed(_) => "Try again",
        DeleteStatus::Ready => "Delete permanently",
    };

    let confirm = button(text(confirm_label).size(12).color(iced::Color::WHITE))
        .on_press_maybe(
            (!busy).then_some(AppEvent::Modal(ModalEvent::ConfirmDelete { id })),
        )
        .padding([9, 15])
        .style(|_, _| button::Style {
            background: Some(colors::RED.into()),
            text_color: iced::Color::WHITE,
            border: iced::Border {
                color: colors::RED,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        });

    let footer = row![horizontal(), cancel, confirm]
        .spacing(10)
        .align_y(Alignment::Center);

    modal_frame(
        title,
        Some("Confirm this destructive action"),
        body.into(),
        footer.into(),
        close_message,
        470.0,
    )
}
