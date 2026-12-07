use iced::{
    Alignment, Element, Length,
    widget::{Space, button, column, container, row, text},
};

use crate::{icon::icon, theme::colors};

/// Shared visual shell for every application modal.
/// The host controls placement and input isolation; this frame only handles
/// the reusable card layout and its header/body/footer composition.
pub fn modal_frame<'a, Message: Clone + 'a>(
    title: &'a str,
    subtitle: Option<&'a str>,
    body: Element<'a, Message>,
    footer: Element<'a, Message>,
    on_close: Option<Message>,
    max_width: f32,
) -> Element<'a, Message> {
    let heading: Element<'a, Message> = match subtitle {
        Some(subtitle) => column![
            text(title).size(17).color(colors::TEXT),
            text(subtitle).size(11).color(colors::MUTED),
        ]
        .spacing(4)
        .into(),
        None => text(title).size(17).color(colors::TEXT).into(),
    };

    let close = button(icon("fa-close").size(17).color(colors::MUTED))
        .on_press_maybe(on_close)
        .padding([6, 8])
        .style(|_, _| button::Style::default());

    let header = row![heading, Space::new().width(Length::Fill), close]
        .align_y(Alignment::Center);

    container(column![header, body, footer].spacing(18))
        .padding(20)
        .width(Length::Fill)
        .max_width(max_width)
        .style(|_| container::Style {
            background: Some(colors::SURFACE.into()),
            border: iced::Border {
                color: colors::BORDER,
                width: 1.0,
                radius: 12.0.into(),
            },
            ..Default::default()
        })
        .into()
}
