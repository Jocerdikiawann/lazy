use iced::{
    Alignment, Element, Font, Length,
    widget::{button, container, row, scrollable, text},
};

use crate::{
    app::AppEvent,
    modal::{ActiveModal, DismissReason, ModalEvent, ModalKind},
    theme::colors,
};

use super::frame::modal_frame;

pub fn view<'a>(active: &'a ActiveModal) -> Element<'a, AppEvent> {
    let ModalKind::CurlPreview { command, copied } = active.kind() else {
        return text("Invalid modal state").into();
    };

    let id = active.id();
    let close_message = AppEvent::Modal(ModalEvent::Dismiss {
        id,
        reason: DismissReason::CloseButton,
    });

    let code = container(
        scrollable(
            text(command.as_str())
                .size(12)
                .font(Font::with_name("Fira Code"))
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                .width(Length::Fill)
                .color(colors::CYAN),
        )
        .height(Length::Fixed(260.0)),
    )
    .width(Length::Fill)
    .padding(12)
    .style(|_| container::Style {
        background: Some(colors::EDITOR_BG.into()),
        border: iced::Border {
            color: colors::BORDER,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    });

    let copy_label = if *copied { "Copy again" } else { "Copy cURL" };
    let copy = button(text(copy_label).size(12).color(colors::BG))
        .on_press(AppEvent::CopyCurlPreview)
        .padding([9, 16])
        .style(|_, _| button::Style {
            background: Some(colors::CYAN.into()),
            text_color: colors::BG,
            border: iced::Border {
                color: colors::CYAN,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        });

    let footer = row![
        text(if *copied {
            "Copied to clipboard. Review secrets before sharing."
        } else {
            "Review secrets before sharing this command."
        })
            .size(10)
            .color(if *copied { colors::CYAN } else { colors::MUTED }),
        iced::widget::Space::new().width(Length::Fill),
        copy,
    ]
    .align_y(Alignment::Center);

    modal_frame(
        "cURL Preview",
        Some("POSIX shell · bash / zsh"),
        code.into(),
        footer.into(),
        Some(close_message),
        660.0,
    )
}
