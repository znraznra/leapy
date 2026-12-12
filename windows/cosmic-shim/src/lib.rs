// SPDX-License-Identifier: GPL-3.0-only
//! The part of libcosmic's API that Leapy uses, built on upstream
//! iced 0.14, for Windows and Linux. It has no accessibility tree (no screen
//! reader support in this port, by decision) and no desktop integration.
//!
//! The player's code says `cosmic::...` on every platform; this crate gives it
//! that name. The folder is called `windows` from when only Windows used it.

mod ellipsis;
#[cfg(unix)]
mod portal;
mod style;
pub mod theme;
pub mod widget;

pub mod app;
pub mod config;
pub mod dialog;
pub mod executor;
pub mod font;
pub mod geometry;

pub use app::{Application, ApplicationExt, Core};
pub use theme::Theme;

/// The renderer the widgets draw with.
pub type Renderer = iced::Renderer;

/// A widget tree of this app's messages.
pub type Element<'a, M> = iced::Element<'a, M, Theme, Renderer>;

/// What an application's tasks produce: a message for `Application::update`.
#[derive(Debug, Clone)]
pub enum Action<M> {
    App(M),
}

/// The application's own window and theme state, as libcosmic's `cosmic::iced`
/// module exposes it. Upstream iced 0.14 is re-exported, with the few types
/// the player's code takes from libcosmic's fork replaced.
pub mod iced {
    pub use ::iced::*;

    /// Upstream iced's core crate. libcosmic's fork also has the text ellipsis
    /// types; they are defined in this crate's widget module instead.
    pub mod core {
        pub use ::iced_core::*;

        pub mod text {
            pub use crate::widget::text::{Ellipsize, EllipsizeHeightLimit};
            pub use ::iced_core::text::*;
        }
    }

    /// Layout limits, at the root as libcosmic's `iced` module has them.
    pub use ::iced_core::layout::Limits;

    /// The runtime's image allocation, which libcosmic's `iced` module exposes.
    pub mod runtime {
        pub use ::iced_runtime::*;
    }

    pub mod widget {
        pub use ::iced::widget::*;

        pub mod scrollable {
            pub use ::iced::widget::scrollable::*;
            pub use crate::widget::scrollable::scroll_to;
        }

        pub mod container {
            pub use ::iced::widget::container::*;
            pub use crate::style::ContainerStyle as Style;
        }
    }

    pub mod theme {
        pub use ::iced::theme::*;
        pub use crate::style::AppStyle as Style;
    }

    pub mod clipboard {
        pub use ::iced::clipboard::*;

        pub mod dnd {
            /// The actions a drag and drop can take. Only the shape is kept:
            /// files dropped on the window arrive through its own events (`FileDropped`).
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub enum DndAction {
                None,
                Copy,
                Move,
                Link,
                Ask,
            }
        }
    }
}

/// A second launch's message to the running copy, as libcosmic's `dbus_activation`.
pub mod dbus_activation {
    /// What a second launch sent.
    #[derive(Debug, Clone)]
    pub struct Message<Action = String, Args = Vec<String>> {
        pub activation_token: Option<String>,
        pub desktop_startup_id: Option<String>,
        pub msg: Details<Action, Args>,
    }

    /// The request a second launch made.
    #[derive(Debug, Clone)]
    pub enum Details<Action = String, Args = Vec<String>> {
        Activate,
        Open { url: Vec<url::Url> },
        ActivateAction { action: Action, args: Args },
    }
}
