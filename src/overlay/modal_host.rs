use iced::{
    Color, Element, Event, Point, Size,
    advanced::{
        Clipboard, Layout, Overlay, Shell, layout, mouse::Cursor, renderer, widget::Operation,
        widget::Tree,
    },
    keyboard, mouse, touch,
};

pub struct ModalHost<'a, 'b, Message> {
    content: &'a mut Element<'b, Message>,
    tree: &'a mut Tree,
    on_backdrop: Message,
    on_escape: Message,
}

impl<'a, 'b, Message> ModalHost<'a, 'b, Message> {
    pub fn new(
        content: &'a mut Element<'b, Message>,
        tree: &'a mut Tree,
        on_backdrop: Message,
        on_escape: Message,
    ) -> Self {
        Self {
            content,
            tree,
            on_backdrop,
            on_escape,
        }
    }
}

impl<Message: Clone> Overlay<Message, iced::Theme, iced::Renderer> for ModalHost<'_, '_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, window: Size) -> layout::Node {
        let available = Size::new(
            (window.width - 32.0).max(0.0),
            (window.height - 32.0).max(0.0),
        );
        let limits = layout::Limits::new(Size::ZERO, available);
        let child = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let child_size = child.size();
        let origin = Point::new(
            ((window.width - child_size.width) / 2.0).max(0.0),
            ((window.height - child_size.height) / 2.0).max(0.0),
        );
        let child = child.move_to(origin);

        layout::Node::with_children(window, vec![child])
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: Cursor,
    ) {
        use iced::advanced::Renderer as _;

        let window_bounds = layout.bounds();
        renderer.fill_quad(
            renderer::Quad {
                bounds: window_bounds,
                ..renderer::Quad::default()
            },
            Color::from_rgba(0.015, 0.02, 0.04, 0.72),
        );

        renderer.with_layer(window_bounds, |renderer| {
            self.content.as_widget().draw(
                self.tree,
                renderer,
                theme,
                style,
                layout.child(0),
                cursor,
                &window_bounds,
            );
        });
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        if matches!(event, Event::Window(_)) {
            return;
        }

        let window_bounds = layout.bounds();
        let card_layout = layout.child(0);
        let card_bounds = card_layout.bounds();
        let pointer_inside_card = cursor
            .position()
            .is_some_and(|position| card_bounds.contains(position));

        if matches!(
            event,
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Escape),
                ..
            })
        ) {
            shell.publish(self.on_escape.clone());
            shell.capture_event();
            return;
        }

        if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
            if !pointer_inside_card {
                shell.publish(self.on_backdrop.clone());
                shell.capture_event();
                return;
            }
        }

        if let Event::Touch(touch::Event::FingerPressed { position, .. }) = event {
            if !card_bounds.contains(*position) {
                shell.publish(self.on_backdrop.clone());
                shell.capture_event();
                return;
            }
        }

        let should_forward = match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => pointer_inside_card,
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => pointer_inside_card,
            Event::Mouse(mouse::Event::CursorMoved { .. }) => true,
            Event::Mouse(mouse::Event::ButtonReleased(_)) => true,
            _ => true,
        };

        if should_forward {
            self.content.as_widget_mut().update(
                self.tree,
                event,
                card_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                &window_bounds,
            );
        }

        shell.capture_event();
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout.child(0), renderer, operation);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let card_layout = layout.child(0);
        let card_bounds = card_layout.bounds();
        if cursor
            .position()
            .is_some_and(|position| card_bounds.contains(position))
        {
            self.content.as_widget().mouse_interaction(
                self.tree,
                card_layout,
                cursor,
                &layout.bounds(),
                renderer,
            )
        } else {
            mouse::Interaction::None
        }
    }

    fn index(&self) -> f32 {
        100.0
    }
}
