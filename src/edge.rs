// SPDX-License-Identifier: GPL-3.0-only
//! Windows: resizing the main window from its edges and corners. The window has no
//! decorations, so Windows does not resize it from its own border. Thin grips in the
//! window send `ResizeFrom`, and this moves the window's edge with the pointer until
//! the button is let go. The size never goes below the same minimum as on Linux.

use cosmic::iced::Size;
use cosmic::iced::window::Direction;
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetSystemMetrics, GetWindowRect, SM_SWAPBUTTON, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};

/// A resize in progress: which side moves, where the pointer and the window were when it began.
#[derive(Clone, Copy)]
pub struct Drag {
    direction: Direction,
    cursor: POINT,
    rect: RECT,
    /// The smallest the window may be, in logical pixels.
    least: Size,
}

fn cursor() -> POINT {
    let mut at = POINT { x: 0, y: 0 };
    // SAFETY: `at` lives across the call.
    unsafe { GetCursorPos(&mut at) };
    at
}

/// Starts a resize from `direction`, with the window's smallest size `least`.
pub fn start(direction: Direction, least: Size) -> Option<Drag> {
    let hwnd = super::main_hwnd()?;
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: `rect` lives across the call and the window is live.
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some(Drag { direction, cursor: cursor(), rect, least })
}

/// Moves the window's edge to follow the pointer. False once the button is let go.
pub fn follow(drag: &Drag) -> bool {
    // the primary button, which is the right one when the buttons are swapped
    // SAFETY: both calls only read state and take no pointers.
    let swapped = unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0;
    let down = unsafe { GetAsyncKeyState(if swapped { 0x02 } else { 0x01 }) } as u16 & 0x8000 != 0;
    if !down {
        return false;
    }
    let Some(hwnd) = super::main_hwnd() else { return false };
    let at = cursor();
    // SAFETY: the window is live; the call takes no pointers.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let scale = if dpi == 0 { 1.0 } else { dpi as f32 / 96.0 };
    let (dx, dy) = (at.x - drag.cursor.x, at.y - drag.cursor.y);
    let RECT { left: mut l, top: t, right: mut r, bottom: mut b } = drag.rect;
    let (min_w, min_h) = ((drag.least.width * scale).ceil() as i32, (drag.least.height * scale).ceil() as i32);
    match drag.direction {
        Direction::East => r += dx,
        Direction::West => l += dx,
        Direction::South => b += dy,
        Direction::SouthEast => {
            r += dx;
            b += dy;
        }
        Direction::SouthWest => {
            l += dx;
            b += dy;
        }
        _ => {}
    }
    // The far side stays where it is when the window would go under its least size.
    if r - l < min_w {
        if matches!(drag.direction, Direction::West | Direction::SouthWest) {
            l = r - min_w;
        } else {
            r = l + min_w;
        }
    }
    if b - t < min_h {
        b = t + min_h;
    }
    // SAFETY: the window is live; the call takes no pointers.
    unsafe { SetWindowPos(hwnd, std::ptr::null_mut(), l, t, r - l, b - t, SWP_NOZORDER | SWP_NOACTIVATE) };
    true
}
