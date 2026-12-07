use iced::{
    Alignment, Element, Length,
    widget::{button, checkbox, column, container, row, scrollable, space::horizontal, text, text_input},
};

use crate::{
    app::AppEvent,
    modal::{ActiveModal, DismissReason, ModalEvent, ModalKind},
    style::text_input::LazyTextInput,
    theme::colors,
};

use super::frame::modal_frame;

pub fn view<'a>(active: &'a ActiveModal) -> Element<'a, AppEvent> {
    let ModalKind::EnvironmentEditor { draft } = active.kind() else {
        return text("Invalid modal state").into();
    };

    let id = active.id();
    let close_message = AppEvent::Modal(ModalEvent::Dismiss {
        id,
        reason: DismissReason::CloseButton,
    });

    let name_input = text_input("Environment name", &draft.name)
        .on_input(move |value| {
            AppEvent::Modal(ModalEvent::EnvironmentNameChanged { id, value })
        })
        .padding([9, 11])
        .size(12)
        .width(Length::Fill)
        .search_style();

    let name_section = column![
        text("ENVIRONMENT NAME").size(10).color(colors::MUTED),
        name_input,
    ]
    .spacing(7);

    let columns = row![
        text("VARIABLE").size(10).color(colors::MUTED).width(Length::FillPortion(2)),
        text("VALUE").size(10).color(colors::MUTED).width(Length::FillPortion(3)),
        text(" ").width(Length::Fixed(34.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut variable_rows = column![columns].spacing(9);

    for variable in &draft.variables {
        let variable_id = variable.id;

        let key_input = text_input("API_BASE_URL", &variable.key)
            .on_input(move |value| {
                AppEvent::Modal(ModalEvent::EnvironmentVariableKeyChanged {
                    id,
                    variable_id,
                    value,
                })
            })
            .padding([8, 9])
            .size(11)
            .width(Length::FillPortion(2))
            .search_style();

        let value_input = text_input("Value", &variable.value)
            .on_input(move |value| {
                AppEvent::Modal(ModalEvent::EnvironmentVariableValueChanged {
                    id,
                    variable_id,
                    value,
                })
            })
            .secure(variable.secret)
            .padding([8, 9])
            .size(11)
            .width(Length::FillPortion(3))
            .search_style();

        let remove = button(text("×").size(16).color(colors::RED))
            .on_press(AppEvent::Modal(ModalEvent::EnvironmentVariableRemoved {
                id,
                variable_id,
            }))
            .padding([5, 9])
            .style(|_, _| button::Style {
                background: Some(colors::BTN_BG.into()),
                text_color: colors::RED,
                border: iced::Border {
                    color: colors::BORDER,
                    width: 1.0,
                    radius: 6.0.into(),
                },
                ..Default::default()
            });

        let enabled = checkbox(variable.enabled)
            .label("Enabled")
            .on_toggle(move |enabled| {
                AppEvent::Modal(ModalEvent::EnvironmentVariableEnabledChanged {
                    id,
                    variable_id,
                    enabled,
                })
            })
            .size(13)
            .spacing(6);

        let secret = checkbox(variable.secret)
            .label("Secret")
            .on_toggle(move |secret| {
                AppEvent::Modal(ModalEvent::EnvironmentVariableSecretChanged {
                    id,
                    variable_id,
                    secret,
                })
            })
            .size(13)
            .spacing(6);

        let controls = row![enabled, secret, horizontal(), text(format!("#{}", variable_id)).size(9).color(colors::MUTED)]
            .spacing(12)
            .align_y(Alignment::Center);

        let entry = container(
            column![
                row![key_input, value_input, remove]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                controls,
            ]
            .spacing(8),
        )
        .padding(10)
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(colors::EDITOR_BG.into()),
            border: iced::Border {
                color: colors::BORDER,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        });

        variable_rows = variable_rows.push(entry);
    }

    let variables = container(
        scrollable(variable_rows)
            .height(Length::Fixed(285.0))
            .width(Length::Fill),
    )
    .width(Length::Fill);

    let add_variable = button(text("+ Add variable").size(11).color(colors::CYAN))
        .on_press(AppEvent::Modal(ModalEvent::EnvironmentVariableAdded { id }))
        .padding([7, 10])
        .style(|_, _| button::Style {
            background: Some(colors::BTN_BG.into()),
            text_color: colors::CYAN,
            border: iced::Border {
                color: colors::BORDER,
                width: 1.0,
                radius: 7.0.into(),
            },
            ..Default::default()
        });

    let mut body = column![
        name_section,
        row![
            text("KEY / VALUE PAIRS").size(10).color(colors::MUTED),
            horizontal(),
            text(format!("{} variables", draft.variables.len()))
                .size(10)
                .color(colors::MUTED),
        ]
        .align_y(Alignment::Center),
        variables,
        row![add_variable, horizontal(), text("Changes apply to this app session only.").size(10).color(colors::MUTED)]
            .align_y(Alignment::Center),
    ]
    .spacing(13);

    if let Some(error) = &draft.error {
        body = body.push(
            container(text(error.as_str()).size(11).color(colors::RED))
                .padding(9)
                .width(Length::Fill)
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

    let cancel = button(text("Cancel").size(12).color(colors::TEXT))
        .on_press(close_message.clone())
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

    let save = button(text("Save environment").size(12).color(colors::BG))
        .on_press(AppEvent::Modal(ModalEvent::SaveEnvironment { id }))
        .padding([9, 15])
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

    let footer = row![horizontal(), cancel, save]
        .spacing(10)
        .align_y(Alignment::Center);

    modal_frame(
        "Environment Editor",
        Some("Manage variables for your development environment"),
        body.into(),
        footer.into(),
        Some(close_message),
        760.0,
    )
}
