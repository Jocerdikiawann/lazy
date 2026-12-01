use crate::{
    enums::method::HttpMethod,
    style::{button::LazyButton, method_color::get_method_color, text_input::LazyTextInput},
    theme::colors::{BG, BORDER, MUTED, SURFACE, VIOLET},
};
use iced::{
    Alignment, Element, Length, Padding, Size, Task,
    widget::{button, column, container, pick_list, row, space::horizontal, text, text_input},
};

pub struct HeaderBarState {
    pub url: String,
    pub method: HttpMethod,
    pub is_sending: bool,
    pub is_saving: bool,
    pub request_dir: String,
}

#[derive(Debug, Clone)]
pub enum HeaderBarEvent {
    UrlEdited(String),
    SendReqeust,
    MethodSelected(HttpMethod),
}

impl HeaderBarState {
    pub fn new() -> Self {
        Self {
            url: String::from("https://jsonplaceholder.typicode.com/posts"),
            method: HttpMethod::Get,
            is_sending: false,
            is_saving: false,
            request_dir: String::new(),
        }
    }

    pub fn update(&mut self, message: HeaderBarEvent) -> Task<HeaderBarEvent> {
        match message {
            HeaderBarEvent::UrlEdited(url) => self.url = url,
            HeaderBarEvent::SendReqeust => self.is_sending = true,
            HeaderBarEvent::MethodSelected(method) => self.method = method,
        }
        Task::none()
    }

    pub fn view<'a>(&'a self, screen_size: &Option<Size<f32>>) -> Element<'a, HeaderBarEvent> {
        let window_width = screen_size.map(|s| s.width).unwrap_or(800.0);
        let request_name = &self.request_dir;
        let breadcrumb = row![
            text("WORKSPACE").size(10).color(MUTED),
            text("/").size(11).color(MUTED),
            text(request_name).size(12).color(VIOLET), //TODO: Based on request name
            horizontal(),
            text("REST CLIENT").size(10).color(MUTED),
        ]
        .align_y(Alignment::Center);

        let method_picker = pick_list(
            &HttpMethod::ALL[..],
            Some(&self.method),
            HeaderBarEvent::MethodSelected,
        )
        .style(|_theme, _status| iced::widget::pick_list::Style {
            background: SURFACE.into(),
            border: iced::Border {
                color: get_method_color(&self.method),
                width: 1.0,
                radius: 1.0.into(),
            },
            text_color: get_method_color(&self.method),
            placeholder_color: MUTED,
            handle_color: get_method_color(&self.method),
        })
        .width(Length::Fixed(104.0))
        .padding([10, 9]);

        let url_input = text_input("https://api.example.com/endpoint", &self.url)
            .on_input(HeaderBarEvent::UrlEdited)
            .padding([11, 12])
            .size(14)
            .width(Length::Fill)
            .search_style();

        let send_label = if self.is_saving {
            "Saving…"
        } else if self.is_sending {
            "Sending…"
        } else {
            "Send"
        };
        let send_btn = button(text(send_label).size(13).color(BG))
            .on_press_maybe(
                (!self.is_sending && !self.is_saving).then_some(HeaderBarEvent::SendReqeust),
            )
            .padding([11, 18])
            .btn_execute_style();

        let request_controls: Element<'a, HeaderBarEvent> = if window_width < 520.0 {
            column![
                row![method_picker, url_input].width(Length::Fill),
                row![horizontal(), send_btn],
            ]
            .spacing(9)
            .width(Length::Fill)
            .into()
        } else {
            row![method_picker, url_input, send_btn]
                .spacing(9)
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .into()
        };

        container(
            column![
                container(breadcrumb).padding(Padding {
                    top: 2.0,
                    bottom: 2.0,
                    left: 10.0,
                    right: 2.0
                }),
                request_controls,
            ]
            .spacing(2)
            .padding([14, 16]),
        )
        .width(Length::Fill)
        .style(|_| container::Style {
            background: Some(SURFACE.into()),
            border: iced::Border {
                color: BORDER,
                width: 1.0,
                radius: 1.0.into(),
            },
            ..Default::default()
        })
        .into()
    }
}
