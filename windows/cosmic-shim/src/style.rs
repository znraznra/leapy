// SPDX-License-Identifier: GPL-3.0-only
//! The style values the player builds, with the fields libcosmic had. Each one
//! converts to the matching upstream iced style when a widget draws.

use iced::{Background, Border, Color, Shadow, border::Radius};

/// A container's look. `icon_color` is kept for the player's code; iced's
/// container has no such field, so it is dropped on conversion.
#[derive(Debug, Clone, Default)]
pub struct ContainerStyle {
    pub text_color: Option<Color>,
    pub icon_color: Option<Color>,
    pub background: Option<Background>,
    pub border: Border,
    pub shadow: Shadow,
}

impl ContainerStyle {
    pub(crate) fn to_iced(&self) -> iced::widget::container::Style {
        iced::widget::container::Style {
            text_color: self.text_color,
            background: self.background,
            border: self.border,
            shadow: self.shadow,
            snap: false,
        }
    }
}

/// A button's look in one state.
#[derive(Debug, Clone, Default)]
pub struct ButtonStyle {
    pub background: Option<Background>,
    pub text_color: Option<Color>,
    pub icon_color: Option<Color>,
    pub border_radius: Radius,
    pub border_width: f32,
    pub border_color: Color,
    pub shadow: Shadow,
}

impl ButtonStyle {
    pub(crate) fn to_iced(&self, fallback_text: Color) -> iced::widget::button::Style {
        iced::widget::button::Style {
            background: self.background,
            text_color: self.text_color.unwrap_or(fallback_text),
            border: Border { radius: self.border_radius, width: self.border_width, color: self.border_color },
            shadow: self.shadow,
            snap: false,
        }
    }
}

/// A text field's look in one state.
#[derive(Debug, Clone)]
pub struct TextInputAppearance {
    pub background: Background,
    pub border_radius: Radius,
    pub border_offset: Option<f32>,
    pub border_width: f32,
    pub border_color: Color,
    pub label_color: Color,
    pub placeholder_color: Color,
    pub selected_text_color: Color,
    pub icon_color: Option<Color>,
    pub text_color: Option<Color>,
    pub selected_fill: Color,
}

impl TextInputAppearance {
    pub(crate) fn to_iced(&self) -> iced::widget::text_input::Style {
        iced::widget::text_input::Style {
            background: self.background,
            border: Border { radius: self.border_radius, width: self.border_width, color: self.border_color },
            icon: self.icon_color.unwrap_or(self.placeholder_color),
            placeholder: self.placeholder_color,
            value: self.text_color.unwrap_or(self.label_color),
            selection: self.selected_fill,
        }
    }
}

/// The application's own style: the window background and default text.
#[derive(Debug, Clone, Copy)]
pub struct AppStyle {
    pub background_color: Color,
    pub icon_color: Color,
    pub text_color: Color,
}
