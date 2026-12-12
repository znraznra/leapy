// SPDX-License-Identifier: GPL-3.0-only
//! Stands in for `direct.rs` on Windows: mpv draws each picture with OpenGL on
//! the graphics card, and the finished pixels are read back for the window.
//! The read is started right after drawing and collected when the card has
//! finished, so the engine does not stand still while it works.
//! Scaling, colour conversion, tone mapping and turning are then the card's
//! work, and the player's controls still lie over the picture as before.
//! Nothing is sent straight to the screen here (`surfaces` is always false).
//!
//! Intel's built-in UHD and HD graphics are not used: measured on a UHD 630,
//! reading the pixels back could not keep up with 1080p at 60 pictures a
//! second, which mpv's own software drawing did.
//!
//! The OpenGL context belongs to the thread that calls `open`, and every other
//! call has to come from that same thread: the video engine's.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HMODULE, HWND};
use windows_sys::Win32::Graphics::Gdi::{GetDC, HDC, ReleaseDC};
use windows_sys::Win32::Graphics::OpenGL::{
    ChoosePixelFormat, HGLRC, PFD_DRAW_TO_WINDOW, PFD_SUPPORT_OPENGL, PFD_TYPE_RGBA, PIXELFORMATDESCRIPTOR, SetPixelFormat, glFlush, glGetError,
    glGetString, glPixelStorei, glReadPixels, wglCreateContext, wglDeleteContext, wglGetProcAddress, wglMakeCurrent,
};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, HWND_MESSAGE};

use crate::mpv_ffi as ffi;

const GL_VERSION: u32 = 0x1F02;
const GL_RENDERER: u32 = 0x1F01;
const GL_RGBA8: u32 = 0x8058;
/// The card's own pixel order; reading in it is about twice as fast.
const GL_BGRA: u32 = 0x80E1;
const GL_UNSIGNED_INT_8_8_8_8_REV: u32 = 0x8367;
const GL_STREAM_READ: u32 = 0x88E1;
const GL_MAP_READ_BIT: u32 = 0x0001;
const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
const GL_SYNC_FLUSH_COMMANDS_BIT: u32 = 0x0001;
const GL_ALREADY_SIGNALED: u32 = 0x911A;
const GL_CONDITION_SATISFIED: u32 = 0x911C;
/// The longest wait for the card before a picture counts as failed.
const PATIENCE_NS: u64 = 500_000_000;
const GL_PACK_ROW_LENGTH: u32 = 0x0D02;
const GL_PACK_ALIGNMENT: u32 = 0x0D05;
const GL_PIXEL_PACK_BUFFER: u32 = 0x88EB;
const GL_FRAMEBUFFER: u32 = 0x8D40;
const GL_RENDERBUFFER: u32 = 0x8D41;
const GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;
const GL_FRAMEBUFFER_COMPLETE: u32 = 0x8CD5;

/// The address of an OpenGL function, newer ones from the driver and the old
/// ones from `opengl32.dll` itself. Null when there is no such function.
fn address(name: &CStr) -> *mut c_void {
    // SAFETY: `name` is NUL-terminated; a context is current on this thread.
    let found = unsafe { wglGetProcAddress(name.as_ptr().cast()) };
    let found = found.map_or(null_mut(), |f| f as usize as *mut c_void);
    // some drivers answer 1, 2, 3 or -1 for a function they do not have
    if !matches!(found as isize, -1..=3) {
        return found;
    }
    // loaded once and kept, so the library's count does not grow with every restart
    static OPENGL32: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let library = *OPENGL32.get_or_init(|| {
        let dll: Vec<u16> = "opengl32.dll\0".encode_utf16().collect();
        // SAFETY: the name is NUL-terminated.
        unsafe { LoadLibraryW(dll.as_ptr()) as usize }
    }) as HMODULE;
    // SAFETY: the name is NUL-terminated; the library is never freed.
    unsafe { GetProcAddress(library, name.as_ptr().cast()).map_or(null_mut(), |f| f as usize as *mut c_void) }
}

unsafe extern "C" fn proc_address(_ctx: *mut c_void, name: *const c_char) -> *mut c_void {
    // SAFETY: mpv passes a NUL-terminated function name.
    address(unsafe { CStr::from_ptr(name) })
}

macro_rules! gl_functions {
    ($($name:ident: fn($($arg:ty),*) $(-> $ret:ty)?;)*) => {
        /// The functions newer than `opengl32.dll`, looked up from the driver.
        #[allow(non_snake_case)]
        struct Gl { $($name: unsafe extern "system" fn($($arg),*) $(-> $ret)?,)* }

        impl Gl {
            fn load() -> Result<Self, String> {
                Ok(Self { $($name: {
                    let name = CStr::from_bytes_with_nul(concat!(stringify!($name), "\0").as_bytes()).map_err(|e| e.to_string())?;
                    let found = address(name);
                    if found.is_null() {
                        return Err(format!("the graphics driver has no {}", stringify!($name)));
                    }
                    // SAFETY: the address is the function of this name and signature.
                    unsafe { std::mem::transmute::<*mut c_void, unsafe extern "system" fn($($arg),*) $(-> $ret)?>(found) }
                },)* })
            }
        }
    };
}

gl_functions! {
    glGenFramebuffers: fn(i32, *mut u32);
    glBindFramebuffer: fn(u32, u32);
    glDeleteFramebuffers: fn(i32, *const u32);
    glGenRenderbuffers: fn(i32, *mut u32);
    glBindRenderbuffer: fn(u32, u32);
    glDeleteRenderbuffers: fn(i32, *const u32);
    glRenderbufferStorage: fn(u32, u32, i32, i32);
    glFramebufferRenderbuffer: fn(u32, u32, u32, u32);
    glCheckFramebufferStatus: fn(u32) -> u32;
    glBindBuffer: fn(u32, u32);
    glGenBuffers: fn(i32, *mut u32);
    glDeleteBuffers: fn(i32, *const u32);
    glBufferData: fn(u32, isize, *const c_void, u32);
    glMapBufferRange: fn(u32, isize, isize, u32) -> *mut c_void;
    glUnmapBuffer: fn(u32) -> u8;
    glFenceSync: fn(u32, u32) -> *mut c_void;
    glClientWaitSync: fn(*mut c_void, u32, u64) -> u32;
    glDeleteSync: fn(*mut c_void);
}

/// An OpenGL context with no window to show: a message-only window gives it the
/// device context it needs, and gets none of the desktop's broadcasts.
struct Context {
    window: HWND,
    dc: HDC,
    gl: HGLRC,
}

impl Context {
    fn open() -> Result<Self, String> {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a built-in window class; every failure drops what was made.
        unsafe {
            let window = CreateWindowExW(0, class.as_ptr(), null(), 0, 0, 0, 1, 1, HWND_MESSAGE, null_mut(), null_mut(), null());
            if window.is_null() {
                return Err("no window for OpenGL".into());
            }
            let mut context = Context { window, dc: GetDC(window), gl: null_mut() };
            if context.dc.is_null() {
                return Err("no device context for OpenGL".into());
            }
            let mut wanted: PIXELFORMATDESCRIPTOR = std::mem::zeroed();
            wanted.nSize = std::mem::size_of::<PIXELFORMATDESCRIPTOR>() as u16;
            wanted.nVersion = 1;
            wanted.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL;
            wanted.iPixelType = PFD_TYPE_RGBA;
            wanted.cColorBits = 32;
            let format = ChoosePixelFormat(context.dc, &wanted);
            if format == 0 || SetPixelFormat(context.dc, format, &wanted) == 0 {
                return Err("no pixel format for OpenGL".into());
            }
            context.gl = wglCreateContext(context.dc);
            if context.gl.is_null() || wglMakeCurrent(context.dc, context.gl) == 0 {
                return Err("OpenGL could not start".into());
            }
            Ok(context)
        }
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: handles made by `open` on this thread, freed once.
        unsafe {
            if !self.gl.is_null() {
                wglMakeCurrent(null_mut(), null_mut());
                wglDeleteContext(self.gl);
            }
            if !self.dc.is_null() {
                ReleaseDC(self.window, self.dc);
            }
            DestroyWindow(self.window);
        }
    }
}

fn text(name: u32) -> String {
    // SAFETY: a context is current; the answer is a NUL-terminated string or null.
    unsafe {
        let found = glGetString(name);
        if found.is_null() { String::new() } else { CStr::from_ptr(found.cast()).to_string_lossy().into_owned() }
    }
}

/// Whether the OpenGL found is worth using: a card that keeps up, and OpenGL 3
/// or newer. A computer without a graphics driver, or a remote session, offers a
/// software OpenGL that is slower than mpv's own software drawing, and so are
/// Intel's built-in UHD and HD graphics at reading pictures back.
fn usable(renderer: &str, version: &str) -> bool {
    let software = ["GDI Generic", "llvmpipe", "SwiftShader", "Basic Render"];
    let major = version.split('.').next().and_then(|v| v.trim().parse::<u32>().ok()).unwrap_or(0);
    let slow = renderer.contains("Intel") && (renderer.contains("UHD Graphics") || renderer.contains("HD Graphics"));
    major >= 3 && !slow && !software.iter().any(|name| renderer.contains(name))
}

/// Where mpv draws, and the buffer on the card its pixels are read into.
struct Back {
    framebuffer: u32,
    renderbuffer: u32,
    buffer: u32,
    size: (u32, u32),
}

pub struct Direct {
    back: Option<Back>,
    /// Signalled by the card when the picture being read is in its buffer.
    reading: Option<*mut c_void>,
    gl: Gl,
    /// The graphics card, as its driver names it.
    name: String,
    /// Dropped last: everything above needs it.
    _context: Context,
}

impl Direct {
    /// `nudge` is how the Linux renderer says a screen buffer came free; there
    /// are none here.
    pub fn open(_nudge: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        let context = Context::open()?;
        let (renderer, version) = (text(GL_RENDERER), text(GL_VERSION));
        if !usable(&renderer, &version) {
            return Err(format!("this graphics chip is not used for drawing ({renderer}, OpenGL {version})"));
        }
        let gl = Gl::load()?;
        tracing::info!("video is drawn by {renderer} (OpenGL {version})");
        Ok(Self { back: None, reading: None, gl, name: renderer, _context: context })
    }

    pub fn render_context(&mut self, handle: *mut ffi::mpv_handle) -> Result<*mut ffi::mpv_render_context, c_int> {
        let mut init = ffi::mpv_opengl_init_params { get_proc_address: Some(proc_address), get_proc_address_ctx: null_mut() };
        let mut params = [
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_API_TYPE, ffi::MPV_RENDER_API_TYPE_OPENGL.as_ptr() as *mut c_void),
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, (&raw mut init).cast()),
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_INVALID, null_mut()),
        ];
        let mut context = null_mut();
        // SAFETY: a live mpv handle, the context current, and parameters that
        // outlive the call
        let code = unsafe { ffi::mpv_render_context_create(&mut context, handle, params.as_mut_ptr()) };
        if code < 0 { Err(code) } else { Ok(context) }
    }

    /// The graphics card, without the bus details some drivers add.
    pub fn name(&self) -> &str {
        self.name.split('/').next().unwrap_or(&self.name)
    }

    pub fn surfaces(&self) -> bool {
        false
    }

    pub fn ready(&mut self, _size: (u32, u32)) -> bool {
        true
    }

    /// Whether a picture is on its way back from the card.
    pub fn reading(&self) -> bool {
        self.reading.is_some()
    }

    /// Draws the current picture on the card and asks for its pixels, which
    /// `finish` collects; false on failure. A picture still on its way is
    /// dropped, so collect it first.
    pub fn start(&mut self, rc: *mut ffi::mpv_render_context, size: (u32, u32)) -> bool {
        self.forget();
        if self.back.as_ref().is_none_or(|b| b.size != size) {
            self.rest();
            self.back = self.make(size);
        }
        let Some(back) = &self.back else { return false };
        let mut target = ffi::mpv_opengl_fbo { fbo: back.framebuffer as c_int, w: size.0 as c_int, h: size.1 as c_int, internal_format: 0 };
        // an unflipped picture is read back top row first
        let mut flip: c_int = 0;
        let mut params = [
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_FBO, (&raw mut target).cast()),
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_FLIP_Y, (&raw mut flip).cast()),
            param(ffi::mpv_render_param_type_MPV_RENDER_PARAM_INVALID, null_mut()),
        ];
        // SAFETY: `rc` is live, its context current, the parameters outlive the
        // call, and the bound buffer holds exactly the picture that is read.
        let fence = unsafe {
            if ffi::mpv_render_context_render(rc, params.as_mut_ptr()) < 0 {
                return false;
            }
            // mpv leaves its own state behind
            while glGetError() != 0 {}
            (self.gl.glBindFramebuffer)(GL_FRAMEBUFFER, back.framebuffer);
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, back.buffer);
            glPixelStorei(GL_PACK_ALIGNMENT, 4);
            glPixelStorei(GL_PACK_ROW_LENGTH, 0);
            glReadPixels(0, 0, size.0 as i32, size.1 as i32, GL_BGRA, GL_UNSIGNED_INT_8_8_8_8_REV, null_mut());
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
            if glGetError() != 0 {
                return false;
            }
            let fence = (self.gl.glFenceSync)(GL_SYNC_GPU_COMMANDS_COMPLETE, 0);
            // the card gets on with it while the engine does other things
            glFlush();
            fence
        };
        self.reading = (!fence.is_null()).then_some(fence);
        self.reading.is_some()
    }

    /// Collects the picture asked for by `start` into `pixels`, four bytes each
    /// in RGBA order, top row first, and gives its size. `Ok(None)` when none is
    /// on its way, or the card is still at work and `wait` is false.
    pub fn finish(&mut self, pixels: &mut Vec<u32>, wait: bool) -> Result<Option<(u32, u32)>, ()> {
        let (Some(fence), Some(back)) = (self.reading, &self.back) else { return Ok(None) };
        // SAFETY: the fence was made in the current context and not yet deleted.
        let state = unsafe { (self.gl.glClientWaitSync)(fence, GL_SYNC_FLUSH_COMMANDS_BIT, if wait { PATIENCE_NS } else { 0 }) };
        if !matches!(state, GL_ALREADY_SIGNALED | GL_CONDITION_SATISFIED) {
            if !wait {
                return Ok(None);
            }
            self.forget();
            return Err(());
        }
        let size = back.size;
        let count = size.0 as usize * size.1 as usize;
        pixels.resize(count, 0);
        // SAFETY: the buffer holds `count` pixels of four bytes, and the mapping
        // is read only while it lasts.
        let copied = unsafe {
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, back.buffer);
            let mapped = (self.gl.glMapBufferRange)(GL_PIXEL_PACK_BUFFER, 0, (count * 4) as isize, GL_MAP_READ_BIT);
            // a false unmap means the driver lost the data while it was mapped
            let intact = !mapped.is_null() && {
                std::ptr::copy_nonoverlapping(mapped.cast::<u32>(), pixels.as_mut_ptr(), count);
                (self.gl.glUnmapBuffer)(GL_PIXEL_PACK_BUFFER) != 0
            };
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
            intact
        };
        self.forget();
        if !copied {
            return Err(());
        }
        for pixel in pixels.iter_mut() {
            *pixel = rgba(*pixel);
        }
        Ok(Some(size))
    }

    fn forget(&mut self) {
        if let Some(fence) = self.reading.take() {
            // SAFETY: made in the current context, deleted once.
            unsafe { (self.gl.glDeleteSync)(fence) };
        }
    }

    fn make(&self, size: (u32, u32)) -> Option<Back> {
        let mut back = Back { framebuffer: 0, renderbuffer: 0, buffer: 0, size };
        // SAFETY: a context is current; the names are written before use.
        let complete = unsafe {
            (self.gl.glGenFramebuffers)(1, &mut back.framebuffer);
            (self.gl.glGenRenderbuffers)(1, &mut back.renderbuffer);
            (self.gl.glBindRenderbuffer)(GL_RENDERBUFFER, back.renderbuffer);
            (self.gl.glRenderbufferStorage)(GL_RENDERBUFFER, GL_RGBA8, size.0 as i32, size.1 as i32);
            (self.gl.glBindFramebuffer)(GL_FRAMEBUFFER, back.framebuffer);
            (self.gl.glFramebufferRenderbuffer)(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, back.renderbuffer);
            (self.gl.glGenBuffers)(1, &mut back.buffer);
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, back.buffer);
            (self.gl.glBufferData)(GL_PIXEL_PACK_BUFFER, size.0 as isize * size.1 as isize * 4, null(), GL_STREAM_READ);
            (self.gl.glBindBuffer)(GL_PIXEL_PACK_BUFFER, 0);
            (self.gl.glCheckFramebufferStatus)(GL_FRAMEBUFFER) == GL_FRAMEBUFFER_COMPLETE
        };
        if complete {
            Some(back)
        } else {
            self.free(&back);
            None
        }
    }

    fn free(&self, back: &Back) {
        // SAFETY: names made by `make` in the current context.
        unsafe {
            (self.gl.glDeleteFramebuffers)(1, &back.framebuffer);
            (self.gl.glDeleteRenderbuffers)(1, &back.renderbuffer);
            (self.gl.glDeleteBuffers)(1, &back.buffer);
        }
    }

    /// Lets the picture buffers go.
    pub fn rest(&mut self) {
        self.forget();
        if let Some(back) = self.back.take() {
            self.free(&back);
        }
    }
}

impl Drop for Direct {
    fn drop(&mut self) {
        self.rest();
    }
}

/// A pixel as the card gives it (blue in the lowest byte) turned into the
/// window's order (red in the lowest byte), and made opaque.
fn rgba(bgra: u32) -> u32 {
    0xFF00_0000 | (bgra & 0x0000_FF00) | ((bgra >> 16) & 0xFF) | ((bgra & 0xFF) << 16)
}

fn param(type_: ffi::mpv_render_param_type, data: *mut c_void) -> ffi::mpv_render_param {
    ffi::mpv_render_param { type_, data }
}

#[cfg(test)]
mod tests {
    use super::{rgba, usable};

    #[test]
    fn red_and_blue_change_places() {
        assert_eq!(rgba(0x0011_2233).to_le_bytes(), [0x11, 0x22, 0x33, 0xFF]);
    }

    #[test]
    fn only_a_real_card_with_opengl_3_is_used() {
        assert!(usable("NVIDIA GeForce RTX 3060/PCIe/SSE2", "4.6.0 NVIDIA 551.23"));
        assert!(usable("Intel(R) Arc(TM) A770 Graphics", "4.6.0 - Build 31.0.101.5000"));
        assert!(!usable("Intel(R) UHD Graphics 630", "4.6.0 - Build 31.0.101.2111"));
        assert!(!usable("GDI Generic", "1.1.0"));
        assert!(!usable("llvmpipe (LLVM 15.0.7, 256 bits)", "4.5 (Core Profile) Mesa"));
        assert!(!usable("Some card", "2.1.0"));
    }
}
