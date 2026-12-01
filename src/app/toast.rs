use std::time::Duration;

use iced::{
    Alignment, Element, Length, Task,
    widget::{button, column, container, row, text},
};

use crate::{
    app::{
        AppMessage, AppState,
        state::{ToastKind, ToastNotification},
    },
    icon::icon,
    theme::colors,
};

impl AppState {
    pub(super) fn push_toast(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Task<AppMessage> {
        let expiration = if matches!(kind, ToastKind::Error) {
            Duration::from_secs(7)
        } else {
            Duration::from_secs(4)
        };
        self.push_toast_for(kind, title, description, expiration)
    }

    // customize duration per notification without changing the overlay widget
    fn push_toast_for(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        description: impl Into<String>,
        expiration: Duration,
    ) -> Task<AppMessage> {
        self.next_toast_id = self.next_toast_id.wrapping_add(1);
        let id = self.next_toast_id;
        if self.toasts.len() >= 4 {
            self.toasts.remove(0);
        }
        self.toasts.push(ToastNotification {
            id,
            title: title.into(),
            description: description.into(),
            kind,
        });
        // capturing id makes late expiration safe after a manual dismissal
        Task::perform(
            async move {
                tokio::time::sleep(expiration).await;
                id
            },
            AppMessage::ToastExpired,
        )
    }

    pub(super) fn toast_view<'a>(&'a self) -> Option<Element<'a, AppMessage>> {
        if self.toasts.is_empty() {
            return None;
        }
        let mut notifications = column![].spacing(9);
        for toast in &self.toasts {
            let accent = match toast.kind {
                ToastKind::Info => colors::CYAN,
                ToastKind::Success => colors::GREEN,
                ToastKind::Error => colors::RED,
            };
            let dismiss = button(icon("fa-close").size(20).color(colors::MUTED))
                .on_press(AppMessage::CloseToast(toast.id))
                .style(|_, _| button::Style::default())
                .padding([0, 6]);
            let card = container(
                row![
                    container(icon("fa-list-ol").size(11).color(accent)).padding([4, 0]),
                    column![
                        text(&toast.title).size(13).color(colors::TEXT),
                        text(&toast.description).size(11).color(colors::MUTED),
                    ]
                    .spacing(4)
                    .width(Length::Fill),
                    dismiss,
                ]
                .align_y(Alignment::Start)
                .spacing(10),
            )
            .width(Length::Fill)
            .padding(13)
            .style(move |_| container::Style {
                background: Some(colors::SURFACE.into()),
                border: iced::Border {
                    color: accent,
                    width: 1.0,
                    radius: 10.0.into(),
                },
                ..Default::default()
            });
            notifications = notifications.push(card);
        }
        Some(container(notifications).width(Length::Fixed(345.0)).into())
    }
}
