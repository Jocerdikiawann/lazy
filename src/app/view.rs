use iced::{
    Element, Length,
    widget::{column, container, responsive, row, scrollable},
};

use crate::{
    app::{AppEvent, AppState},
    component::app_overlay::AppOverlay,
    modal::{DismissReason, ModalEvent},
    theme::colors,
};

impl AppState {
    pub fn view<'a>(&'a self) -> Element<'a, AppEvent> {
        let main_content = responsive(move |size| {
            let navbar = self.navbar.view(&self.screen_size).map(AppEvent::Navbar);
            let header = self
                .header_bar
                .view(&self.screen_size)
                .map(AppEvent::Header);
            let request = self.request_panel.view().map(AppEvent::RequestPanel);
            let response = self.response_panel.view().map(AppEvent::ResponsePanel);

            let panels: Element<'a, AppEvent> = if size.width < 950.0 {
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

            let content: Element<'a, AppEvent> = if size.width < 760.0 {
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
                    let sidebar = self.sidebar.view().map(AppEvent::Sidebar);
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

        let dismiss_messages = self.modal.active().map(|active| {
            let id = active.id();
            (
                AppEvent::Modal(ModalEvent::Dismiss {
                    id,
                    reason: DismissReason::Backdrop,
                }),
                AppEvent::Modal(ModalEvent::Dismiss {
                    id,
                    reason: DismissReason::Escape,
                }),
            )
        });

        AppOverlay::new(
            main_content,
            self.toast_view(),
            self.modal_view(),
            dismiss_messages,
            self.workspace_reopen_view(),
        )
        .into()
    }

    fn modal_view<'a>(&'a self) -> Option<Element<'a, AppEvent>> {
        self.modal.active().map(crate::modal::view::view)
    }

    fn workspace_reopen_view<'a>(&'a self) -> Option<Element<'a, AppEvent>> {
        if self.navbar.show_workspace {
            return None;
        }

        Some(
            iced::widget::button(crate::icon::icon("fa-bars").size(17).color(colors::TEXT))
                .on_press(AppEvent::ShowWorkspace)
                .padding([9, 11])
                .style(|_, status| iced::widget::button::Style {
                    background: Some(match status {
                        iced::widget::button::Status::Hovered => colors::BTN_BG.into(),
                        _ => colors::SURFACE.into(),
                    }),
                    text_color: colors::TEXT,
                    border: iced::Border {
                        color: colors::BORDER,
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    ..Default::default()
                })
                .into(),
        )
    }
}
