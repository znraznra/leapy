// SPDX-License-Identifier: GPL-3.0-only
//! Padding and corner radii as libcosmic's widgets take them: one number for
//! every side, or an array in the order the player's code writes them. These
//! types are the shim's own, so the array forms can be added here (upstream
//! iced's types cannot take them).

/// The space inside a widget's edge, per side.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Padding(pub iced::Padding);

impl From<f32> for Padding {
    fn from(all: f32) -> Self {
        Self(iced::Padding::from(all))
    }
}

impl From<i32> for Padding {
    fn from(all: i32) -> Self {
        Self::from(all as f32)
    }
}

/// `[top, right, bottom, left]`.
impl From<[f32; 4]> for Padding {
    fn from([top, right, bottom, left]: [f32; 4]) -> Self {
        Self(iced::Padding { top, right, bottom, left })
    }
}

/// `[top, right, bottom, left]`.
impl From<[i32; 4]> for Padding {
    fn from(sides: [i32; 4]) -> Self {
        Self::from(sides.map(|side| side as f32))
    }
}

/// `[vertical, horizontal]`.
impl From<[f32; 2]> for Padding {
    fn from([vertical, horizontal]: [f32; 2]) -> Self {
        Self(iced::Padding::from([vertical, horizontal]))
    }
}

/// `[vertical, horizontal]`.
impl From<[i32; 2]> for Padding {
    fn from(pair: [i32; 2]) -> Self {
        Self::from(pair.map(|side| side as f32))
    }
}

/// The corner radius of a widget.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Radius(pub iced::border::Radius);

impl From<f32> for Radius {
    fn from(all: f32) -> Self {
        Self(iced::border::Radius::from(all))
    }
}

/// `[top_left, top_right, bottom_right, bottom_left]`.
impl From<[f32; 4]> for Radius {
    fn from([top_left, top_right, bottom_right, bottom_left]: [f32; 4]) -> Self {
        Self(iced::border::Radius { top_left, top_right, bottom_right, bottom_left })
    }
}
