// SPDX-License-Identifier: GPL-3.0-only
//! Stand-in for Lapin UX's `lapin-ux-core` crate, with the two parts the player
//! calls. The Lapin UX crate reads Unix process and file details that Windows
//! does not have, and the player no longer depends on it on any system.

/// Crash reports: the program name is kept for the report, and a panic is
/// written to standard error. There is no crash log folder yet.
pub mod crash {
    /// Records panics for `program`.
    pub fn install(program: &'static str) {
        let default = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            eprintln!("{program} stopped: {info}");
            default(info);
        }));
    }
}

/// Sound cues. There is no cue player in this port, so these are silent.
pub mod sound {
    /// Plays the cue named `event`. Silent for now.
    pub fn play(event: &str) {
        let _ = event;
    }
}
