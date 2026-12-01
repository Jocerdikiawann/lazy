use iced::{
    Alignment, Element, Font, Length,
    widget::{button, column, container, responsive, row, scrollable, space::horizontal, text},
};

use crate::{
    app::{AppMessage, AppState},
    component::app_overlay::AppOverlay,
    icon::icon,
    style::button::LazyButton,
    theme::colors,
};

impl AppState {
    pub fn view<'a>(&'a self) -> Element<'a, AppMessage> {
        let main_content = responsive(move |size| {
            let navbar = self.navbar.view(&self.screen_size).map(AppMessage::Navbar);
            let header = self
                .header_bar
                .view(&self.screen_size)
                .map(AppMessage::Header);
            let request = self.request_panel.view().map(AppMessage::RequestPanel);
            let response = self.response_panel.view().map(AppMessage::ResponsePanel);

            let panels: Element<'a, AppMessage> = if size.width < 950.0 {
                column![
                    container(request)
                        .width(Length::Fill)
                        .height(Length::Fixed(390.0)),
                    container(response)
                        .width(Length::Fill)
                        .height(Length::Fixed(390.0)),
                ]
                .spacing(7)
                .width(Length::Fill)
                .into()
            } else {
                row![
                    container(request)
                        .width(Length::FillPortion(1))
                        .height(Length::Fill),
                    container(response)
                        .width(Length::FillPortion(1))
                        .height(Length::Fill),
                ]
                .spacing(7)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            };

            let content: Element<'a, AppMessage> = if size.width < 760.0 {
                column![
                    header,
                    scrollable(panels).height(Length::Fill).width(Length::Fill),
                ]
                .spacing(14)
                .padding(12)
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            } else {
                let main_area = container(
                    column![header, panels]
                        .spacing(14)
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .padding(16)
                .width(Length::Fill)
                .height(Length::Fill);

                if self.navbar.show_workspace {
                    let sidebar = self.sidebar.view().map(AppMessage::Sidebar);
                    row![
                        container(sidebar)
                            .width(Length::Fixed(232.0))
                            .height(Length::Fill),
                        main_area,
                    ]
                    .spacing(0)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .into()
                } else {
                    main_area.into()
                }
            };

            container(
                column![
                    navbar,
                    container(content).width(Length::Fill).height(Length::Fill)
                ]
                .spacing(0)
                .width(Length::Fill)
                .height(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::background(colors::BG))
            .into()
        });
        AppOverlay::new(
            main_content,
            self.toast_view(),
            self.curl_modal(),
            AppMessage::CloseCurlPreview,
        )
        .into()
    }

    fn curl_modal<'a>(&'a self) -> Option<Element<'a, AppMessage>> {
        let command = self.curl_preview.as_ref()?;
        let title = row![
            column![
                text("cURL Preview").size(18).color(colors::TEXT),
                text("POSIX shell (bash / zsh). Review secrets before sharing.")
                    .size(11)
                    .color(colors::MUTED),
            ]
            .spacing(6),
            horizontal(),
            button(icon("fa-close").size(22).color(colors::TEXT))
                .on_press(AppMessage::CloseCurlPreview)
                .style(|_, _| button::Style::default())
                .btn_style()
        ]
        .align_y(Alignment::Center);
        let code = container(
            scrollable(
                text(command)
                    .size(12)
                    .font(Font::with_name("Fira Code"))
                    .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                    .width(Length::Fill)
                    .color(colors::CYAN),
            )
            .height(Length::Fixed(220.0)),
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
        let actions = row![
            horizontal(),
            button(text("Close"))
                .on_press(AppMessage::CloseCurlPreview)
                .padding([9, 16])
                .btn_style(),
            button(text("Copy cURL"))
                .on_press(AppMessage::CopyCurlPreview)
                .padding([9, 16])
                .btn_style(),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        Some(
            container(column![title, code, actions].spacing(18).padding(20))
                .width(Length::Fixed(650.0))
                .style(|_| container::Style {
                    background: Some(colors::SURFACE.into()),
                    border: iced::Border {
                        color: colors::VIOLET,
                        width: 1.0,
                        radius: 12.0.into(),
                    },
                    ..Default::default()
                })
                .into(),
        )
    }
}
