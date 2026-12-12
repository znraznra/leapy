// SPDX-License-Identifier: GPL-3.0-only
//! Fonts the player asks for by weight.

use iced::font::{Font, Weight};

/// The system's interface font, semibold. Upstream iced uses the system
/// default family.
pub fn semibold() -> Font {
    Font { weight: Weight::Semibold, ..Font::DEFAULT }
}

/// The system's interface font, bold.
pub fn bold() -> Font {
    Font { weight: Weight::Bold, ..Font::DEFAULT }
}
