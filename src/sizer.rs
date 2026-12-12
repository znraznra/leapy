//! Resizes the main window from inside the view.
//!
//! The app asks for a window size from inside the view, and this widget, which
//! takes no space, confirms it: it asks for `target` once and then sends `done`
//! with the size it asked for. Whoever handles `done` keeps the window's fixed
//! minimum and maximum until the window gets there, and then sets the usual
//! ones again; some desktops drop a resize and only move a window into its limits.

use cosmic::iced::core::event::Event;
use cosmic::iced::core::layout::{self, Layout};
use cosmic::iced::core::widget::{Tree, Widget};
use cosmic::iced::core::{Clipboard, Element, Length, Rectangle, Shell, Size, mouse, renderer};

pub struct Sizer<Message> {
    target: Option<Size>,
    done: fn(Size) -> Message,
}

/// Asks for `target` as the window's logical size, then publishes `done` with
/// it, so a newer target set meanwhile is not taken as answered.
/// `None` does nothing.
pub fn sizer<Message>(target: Option<Size>, done: fn(Size) -> Message) -> Sizer<Message> {
    Sizer { target, done }
}

impl<Message: Clone, Theme, Renderer: renderer::Renderer> Widget<Message, Theme, Renderer> for Sizer<Message> {
    // Not `Fixed(0.0)`: a `stack` drops children of that size without a word.
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        layout::Node::new(Size::ZERO)
    }

    fn draw(
        &self,
        _tree: &Tree,
        _renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Some(size) = self.target else { return };
        // The app resizes the window itself (`ToggleMini`), so the sizer confirms
        // on its next update.
        let _ = (event, clipboard);
        self.target = None;
        shell.publish((self.done)(size));
    }
}

impl<'a, Message: Clone + 'a, Theme: 'a, Renderer: renderer::Renderer + 'a> From<Sizer<Message>> for Element<'a, Message, Theme, Renderer> {
    fn from(sizer: Sizer<Message>) -> Self {
        Element::new(sizer)
    }
}
