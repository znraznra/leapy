// SPDX-License-Identifier: GPL-3.0-only
//! Stand-in for Lapin UX's `lapin-ux-ui` crate, with the parts the player
//! uses. There is no screen reader support, so the accessibility groups only
//! pass their content through.

use cosmic::iced::widget::slider::{Handle, HandleShape, Rail, Style};
use cosmic::iced::{Background, Border, Color, border::Radius};

/// Accessibility grouping. The names are not published.
pub mod a11y {
    use cosmic::Element;

    /// Content the screen reader should not see on its own. Here it is just
    /// the content.
    pub fn hidden<'a, M: 'a>(content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        content.into()
    }

    /// A named group of content. Here it is just the content.
    pub fn group<'a, M: 'a>(_name: impl Into<String>, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
        content.into()
    }
}

/// The player's slider look: a thin rail in the accent with a round handle.
pub fn slider() -> cosmic::theme::Slider {
    fn look(theme: &cosmic::Theme, radius: f32) -> Style {
        let cosmic = theme.cosmic();
        Style {
            rail: Rail {
                backgrounds: (Background::Color(cosmic.accent_color()), Background::Color(cosmic.bg_color())),
                width: 4.0,
                border: Border { radius: Radius::from(2.0), ..Default::default() },
            },
            handle: Handle {
                shape: HandleShape::Circle { radius },
                background: Background::Color(cosmic.on_bg_color()),
                border_width: 0.0,
                border_color: Color::TRANSPARENT,
            },
        }
    }

    cosmic::theme::Slider::Custom {
        active: Box::new(|t| look(t, 7.0)),
        hovered: Box::new(|t| look(t, 8.0)),
        dragging: Box::new(|t| look(t, 8.0)),
    }
}
