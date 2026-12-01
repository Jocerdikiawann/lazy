use iced::{
    Alignment, Element, Length, Size, Task,
    widget::{button, container, row, space::horizontal, text},
};

use crate::{
    style::button::LazyButton,
    theme::colors::{BORDER, SURFACE, TEXT, VIOLET},
};
pub struct NavbarEvent {
    pub show_workspace: bool,
}

#[derive(Debug, Clone)]
pub enum NavbarMessage {
    ToggleWorkspace,
    OpenEnvironments,
    OpenImportCurl,
}

impl NavbarEvent {
    pub fn new() -> Self {
        Self {
            show_workspace: true,
        }
    }

    pub fn update(&mut self, message: NavbarMessage) -> Task<NavbarMessage> {
        match message {
            NavbarMessage::ToggleWorkspace => {
                self.show_workspace = !self.show_workspace;
                Task::none()
            }
            NavbarMessage::OpenEnvironments => Task::none(),
            NavbarMessage::OpenImportCurl => Task::none(),
        }
    }

    pub fn view<'a>(&'a self, screen_size: &Option<Size<f32>>) -> Element<'a, NavbarMessage> {
        let logo = row![
            text("Lazy").size(21).color(TEXT),
            text("BETA").size(5).color(VIOLET),
        ]
        .spacing(7)
        .align_y(Alignment::Center);

        let window_width = screen_size.map(|s| s.width).unwrap_or(800.0);

        let nav_items: Element<'a, NavbarMessage> = {
            let environments = button(text("Environments").size(12))
                .btn_style()
                .padding([8, 10]);

            let import_curl = button(text("Import cURL").size(12))
                .btn_style()
                .padding([8, 10]);

            if window_width < 560.0 {
                row![environments].align_y(Alignment::End).into()
            } else if window_width < 780.0 {
                row![environments, import_curl]
                    .spacing(4)
                    .align_y(Alignment::End)
                    .into()
            } else {
                row![environments, import_curl]
                    .spacing(4)
                    .align_y(Alignment::End)
                    .into()
            }
        };

        let toggle_label = if self.show_workspace {
            "Hide Workspace"
        } else {
            "Show Workspace"
        };

        let toggle = button(text(toggle_label).size(12))
            .on_press(NavbarMessage::ToggleWorkspace)
            .btn_style();

        container(
            row![logo, horizontal(), toggle, nav_items]
                .spacing(12)
                .align_y(Alignment::Center)
                .padding([11, 18]),
        )
        .height(Length::Shrink)
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(SURFACE.into()),
            border: iced::Border {
                color: BORDER,
                width: 1.0,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
    }
}
