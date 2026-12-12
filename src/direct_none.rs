// SPDX-License-Identifier: GPL-3.0-only
//! Stands in for `direct_windows.rs` on Linux: there is no graphics-card drawing
//! path here. mpv draws with its own software renderer and the window shows the
//! pixels, which is the one route on this platform. `open` always says no, so the
//! video engine never holds a `Direct` and every other method is unreachable in
//! practice; they exist so the engine compiles unchanged.

use std::ffi::c_int;

use crate::mpv_ffi as ffi;

pub struct Direct;

impl Direct {
    pub fn open(_nudge: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        Err("this platform draws video with mpv's own renderer".into())
    }

    pub fn render_context(&mut self, _handle: *mut ffi::mpv_handle) -> Result<*mut ffi::mpv_render_context, c_int> {
        Err(-1)
    }

    pub fn surfaces(&self) -> bool {
        false
    }

    pub fn ready(&mut self, _size: (u32, u32)) -> bool {
        true
    }

    pub fn reading(&self) -> bool {
        false
    }

    pub fn rest(&mut self) {}
}
