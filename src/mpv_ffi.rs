// SPDX-License-Identifier: GPL-3.0-only
//! libmpv, loaded when the player starts instead of being linked at build time,
//! so building the player needs no libmpv files. The DLL (`libmpv-2.dll` on
//! Windows, `libmpv.so.2` on Linux) is looked up next to the program first and
//! then by the system's normal search. Without it, video and music cannot play:
//! `load_error` says why, and the callers report that instead of crashing.
//!
//! The types and constants follow libmpv's client and render headers (client.h
//! and render.h, ISC licence), with only the parts the player uses. Every
//! function has the same name and signature as in libmpv.
#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

use std::ffi::{c_char, c_int, c_void};
use std::sync::OnceLock;

use libloading::Library;

#[repr(C)]
pub struct mpv_handle {
    _unused: [u8; 0],
}

#[repr(C)]
pub struct mpv_render_context {
    _unused: [u8; 0],
}

#[repr(C)]
pub struct _drmModeAtomicReq {
    _unused: [u8; 0],
}

pub type mpv_format = u32;
pub type mpv_event_id = u32;
pub type mpv_log_level = u32;
pub type mpv_end_file_reason = u32;
pub type mpv_render_param_type = u32;
pub type mpv_render_update_flag = u32;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mpv_node {
    pub u: mpv_node__bindgen_ty_1,
    pub format: mpv_format,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub union mpv_node__bindgen_ty_1 {
    pub string: *mut c_char,
    pub flag: c_int,
    pub int64: i64,
    pub double_: f64,
    pub list: *mut mpv_node_list,
    pub ba: *mut mpv_byte_array,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mpv_node_list {
    pub num: c_int,
    pub values: *mut mpv_node,
    pub keys: *mut *mut c_char,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct mpv_byte_array {
    pub data: *mut c_void,
    pub size: usize,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_event_property {
    pub name: *const c_char,
    pub format: mpv_format,
    pub data: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_event_log_message {
    pub prefix: *const c_char,
    pub level: *const c_char,
    pub text: *const c_char,
    pub log_level: mpv_log_level,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_event_end_file {
    pub reason: mpv_end_file_reason,
    pub error: c_int,
    pub playlist_entry_id: i64,
    pub playlist_insert_id: i64,
    pub playlist_insert_num_entries: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_event {
    pub event_id: mpv_event_id,
    pub error: c_int,
    pub reply_userdata: u64,
    pub data: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_render_param {
    pub type_: mpv_render_param_type,
    pub data: *mut c_void,
}

pub type mpv_render_update_fn = Option<unsafe extern "C" fn(cb_ctx: *mut c_void)>;

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_opengl_init_params {
    pub get_proc_address: Option<unsafe extern "C" fn(ctx: *mut c_void, name: *const c_char) -> *mut c_void>,
    pub get_proc_address_ctx: *mut c_void,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_opengl_fbo {
    pub fbo: c_int,
    pub w: c_int,
    pub h: c_int,
    pub internal_format: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_opengl_drm_draw_surface_size {
    pub width: c_int,
    pub height: c_int,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mpv_opengl_drm_params_v2 {
    pub fd: c_int,
    pub crtc_id: c_int,
    pub connector_id: c_int,
    pub atomic_request_ptr: *mut *mut _drmModeAtomicReq,
    pub render_fd: c_int,
}

// Constants, as libmpv's headers number them.
pub const MPV_RENDER_API_TYPE_OPENGL: &[u8; 7] = b"opengl\0";
pub const MPV_RENDER_API_TYPE_SW: &[u8; 3] = b"sw\0";
pub const mpv_format_MPV_FORMAT_NONE: mpv_format = 0;
pub const mpv_format_MPV_FORMAT_STRING: mpv_format = 1;
pub const mpv_format_MPV_FORMAT_OSD_STRING: mpv_format = 2;
pub const mpv_format_MPV_FORMAT_FLAG: mpv_format = 3;
pub const mpv_format_MPV_FORMAT_INT64: mpv_format = 4;
pub const mpv_format_MPV_FORMAT_DOUBLE: mpv_format = 5;
pub const mpv_format_MPV_FORMAT_NODE: mpv_format = 6;
pub const mpv_format_MPV_FORMAT_NODE_ARRAY: mpv_format = 7;
pub const mpv_format_MPV_FORMAT_NODE_MAP: mpv_format = 8;
pub const mpv_format_MPV_FORMAT_BYTE_ARRAY: mpv_format = 9;
pub const mpv_event_id_MPV_EVENT_NONE: mpv_event_id = 0;
pub const mpv_event_id_MPV_EVENT_SHUTDOWN: mpv_event_id = 1;
pub const mpv_event_id_MPV_EVENT_LOG_MESSAGE: mpv_event_id = 2;
pub const mpv_event_id_MPV_EVENT_GET_PROPERTY_REPLY: mpv_event_id = 3;
pub const mpv_event_id_MPV_EVENT_SET_PROPERTY_REPLY: mpv_event_id = 4;
pub const mpv_event_id_MPV_EVENT_COMMAND_REPLY: mpv_event_id = 5;
pub const mpv_event_id_MPV_EVENT_START_FILE: mpv_event_id = 6;
pub const mpv_event_id_MPV_EVENT_END_FILE: mpv_event_id = 7;
pub const mpv_event_id_MPV_EVENT_FILE_LOADED: mpv_event_id = 8;
pub const mpv_event_id_MPV_EVENT_IDLE: mpv_event_id = 11;
pub const mpv_event_id_MPV_EVENT_TICK: mpv_event_id = 14;
pub const mpv_event_id_MPV_EVENT_CLIENT_MESSAGE: mpv_event_id = 16;
pub const mpv_event_id_MPV_EVENT_VIDEO_RECONFIG: mpv_event_id = 17;
pub const mpv_event_id_MPV_EVENT_AUDIO_RECONFIG: mpv_event_id = 18;
pub const mpv_event_id_MPV_EVENT_SEEK: mpv_event_id = 20;
pub const mpv_event_id_MPV_EVENT_PLAYBACK_RESTART: mpv_event_id = 21;
pub const mpv_event_id_MPV_EVENT_PROPERTY_CHANGE: mpv_event_id = 22;
pub const mpv_event_id_MPV_EVENT_QUEUE_OVERFLOW: mpv_event_id = 24;
pub const mpv_event_id_MPV_EVENT_HOOK: mpv_event_id = 25;
pub const mpv_end_file_reason_MPV_END_FILE_REASON_EOF: mpv_end_file_reason = 0;
pub const mpv_end_file_reason_MPV_END_FILE_REASON_STOP: mpv_end_file_reason = 2;
pub const mpv_end_file_reason_MPV_END_FILE_REASON_QUIT: mpv_end_file_reason = 3;
pub const mpv_end_file_reason_MPV_END_FILE_REASON_ERROR: mpv_end_file_reason = 4;
pub const mpv_end_file_reason_MPV_END_FILE_REASON_REDIRECT: mpv_end_file_reason = 5;
pub const mpv_render_param_type_MPV_RENDER_PARAM_INVALID: mpv_render_param_type = 0;
pub const mpv_render_param_type_MPV_RENDER_PARAM_API_TYPE: mpv_render_param_type = 1;
pub const mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_INIT_PARAMS: mpv_render_param_type = 2;
pub const mpv_render_param_type_MPV_RENDER_PARAM_OPENGL_FBO: mpv_render_param_type = 3;
pub const mpv_render_param_type_MPV_RENDER_PARAM_FLIP_Y: mpv_render_param_type = 4;
pub const mpv_render_param_type_MPV_RENDER_PARAM_DEPTH: mpv_render_param_type = 5;
pub const mpv_render_param_type_MPV_RENDER_PARAM_ICC_PROFILE: mpv_render_param_type = 6;
pub const mpv_render_param_type_MPV_RENDER_PARAM_AMBIENT_LIGHT: mpv_render_param_type = 7;
pub const mpv_render_param_type_MPV_RENDER_PARAM_X11_DISPLAY: mpv_render_param_type = 8;
pub const mpv_render_param_type_MPV_RENDER_PARAM_WL_DISPLAY: mpv_render_param_type = 9;
pub const mpv_render_param_type_MPV_RENDER_PARAM_ADVANCED_CONTROL: mpv_render_param_type = 10;
pub const mpv_render_param_type_MPV_RENDER_PARAM_NEXT_FRAME_INFO: mpv_render_param_type = 11;
pub const mpv_render_param_type_MPV_RENDER_PARAM_BLOCK_FOR_TARGET_TIME: mpv_render_param_type = 12;
pub const mpv_render_param_type_MPV_RENDER_PARAM_SKIP_RENDERING: mpv_render_param_type = 13;
pub const mpv_render_param_type_MPV_RENDER_PARAM_DRM_DISPLAY: mpv_render_param_type = 14;
pub const mpv_render_param_type_MPV_RENDER_PARAM_DRM_DRAW_SURFACE_SIZE: mpv_render_param_type = 15;
pub const mpv_render_param_type_MPV_RENDER_PARAM_DRM_DISPLAY_V2: mpv_render_param_type = 16;
pub const mpv_render_param_type_MPV_RENDER_PARAM_SW_SIZE: mpv_render_param_type = 17;
pub const mpv_render_param_type_MPV_RENDER_PARAM_SW_FORMAT: mpv_render_param_type = 18;
pub const mpv_render_param_type_MPV_RENDER_PARAM_SW_STRIDE: mpv_render_param_type = 19;
pub const mpv_render_param_type_MPV_RENDER_PARAM_SW_POINTER: mpv_render_param_type = 20;
pub const mpv_render_update_flag_MPV_RENDER_UPDATE_FRAME: mpv_render_update_flag = 1;


struct Api {
    _library: Library,
    mpv_create: unsafe extern "C" fn() -> *mut mpv_handle,
    mpv_initialize: unsafe extern "C" fn(*mut mpv_handle) -> c_int,
    mpv_terminate_destroy: unsafe extern "C" fn(*mut mpv_handle),
    mpv_set_option_string: unsafe extern "C" fn(*mut mpv_handle, *const c_char, *const c_char) -> c_int,
    mpv_set_property_string: unsafe extern "C" fn(*mut mpv_handle, *const c_char, *const c_char) -> c_int,
    mpv_request_log_messages: unsafe extern "C" fn(*mut mpv_handle, *const c_char) -> c_int,
    mpv_command: unsafe extern "C" fn(*mut mpv_handle, *mut *const c_char) -> c_int,
    mpv_wait_event: unsafe extern "C" fn(*mut mpv_handle, f64) -> *mut mpv_event,
    mpv_observe_property: unsafe extern "C" fn(*mut mpv_handle, u64, *const c_char, mpv_format) -> c_int,
    mpv_get_property: unsafe extern "C" fn(*mut mpv_handle, *const c_char, mpv_format, *mut c_void) -> c_int,
    mpv_free_node_contents: unsafe extern "C" fn(*mut mpv_node),
    mpv_set_wakeup_callback: unsafe extern "C" fn(*mut mpv_handle, Option<unsafe extern "C" fn(*mut c_void)>, *mut c_void),
    mpv_error_string: unsafe extern "C" fn(c_int) -> *const c_char,
    mpv_render_context_create: unsafe extern "C" fn(*mut *mut mpv_render_context, *mut mpv_handle, *mut mpv_render_param) -> c_int,
    mpv_render_context_render: unsafe extern "C" fn(*mut mpv_render_context, *mut mpv_render_param) -> c_int,
    mpv_render_context_free: unsafe extern "C" fn(*mut mpv_render_context),
    mpv_render_context_update: unsafe extern "C" fn(*mut mpv_render_context) -> u64,
    mpv_render_context_set_update_callback: unsafe extern "C" fn(*mut mpv_render_context, mpv_render_update_fn, *mut c_void),
}

static API: OnceLock<Result<Api, String>> = OnceLock::new();

/// The libmpv functions, once they are found. `None` when libmpv is missing.
fn api() -> Option<&'static Api> {
    API.get_or_init(load).as_ref().ok()
}

/// Why libmpv is not available, or `None` when it is.
pub fn load_error() -> Option<String> {
    API.get_or_init(load).as_ref().err().cloned()
}

fn library_names() -> Vec<String> {
    let names: &[&str] = if cfg!(windows) {
        &["libmpv-2.dll", "mpv-2.dll", "libmpv-1.dll"]
    } else if cfg!(target_os = "macos") {
        &["libmpv.2.dylib", "libmpv.dylib"]
    } else {
        &["libmpv.so.2", "libmpv.so.1", "libmpv.so"]
    };
    let mut found = Vec::new();
    // next to the program first, so a release can ship its own copy
    if let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.to_path_buf())) {
        found.extend(names.iter().map(|n| dir.join(n).to_string_lossy().into_owned()));
    }
    // the Linux package installs its libmpv here
    if cfg!(unix) && !cfg!(target_os = "macos") {
        found.extend(names.iter().map(|n| format!("/usr/lib/leapy/lib/{n}")));
    }
    found.extend(names.iter().map(|n| n.to_string()));
    found
}

/// The client API major version these bindings are written for (mpv 0.35 on).
const API_MAJOR: u64 = 2;

/// The first libmpv that loads, speaks client API 2 and has every function the
/// player calls; or, for each name tried, why it was passed over.
fn open() -> Result<Api, Vec<String>> {
    let mut tried = Vec::new();
    for name in library_names() {
        // SAFETY: loading a library runs its initialisers, as with any shared library the player uses.
        let library = match unsafe { Library::new(&name) } {
            Ok(library) => library,
            Err(_) => {
                tried.push(name);
                continue;
            }
        };
        match api_major(&library).and_then(|major| if major == API_MAJOR { bind(library) } else { Err(format!("client API {major}, not {API_MAJOR}")) }) {
            Ok(api) => return Ok(api),
            Err(why) => tried.push(format!("{name} ({why})")),
        }
    }
    Err(tried)
}

/// The library's client API major version, before any other function is used.
fn api_major(library: &Library) -> Result<u64, String> {
    let version: unsafe extern "C" fn() -> std::ffi::c_ulong = symbol(library, "mpv_client_api_version")?;
    // SAFETY: takes no arguments and only returns a number.
    Ok(u64::from(unsafe { version() }) >> 16)
}

/// The Windows libmpv needs the Vulkan loader, which usually arrives with the
/// graphics driver. The release carries a spare in `fallback\` for a computer
/// without one. It is loaded only after libmpv failed, so the system's own
/// loader is always preferred, and stays loaded for libmpv to use.
#[cfg(windows)]
fn load_spare_vulkan() -> bool {
    let Some(spare) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("fallback").join("vulkan-1.dll"))) else { return false };
    // SAFETY: the loader shipped with the player; its initialisers are safe to run.
    match unsafe { Library::new(&spare) } {
        Ok(library) => {
            std::mem::forget(library);
            true
        }
        Err(_) => false,
    }
}

fn load() -> Result<Api, String> {
    #[cfg_attr(not(windows), allow(unused_mut))]
    let mut found = open();
    #[cfg(windows)]
    if found.is_err() && load_spare_vulkan() {
        found = open();
    }
    found.map_err(|tried| format!("libmpv (libmpv-2.dll on Windows) was not found, so video and music cannot play. Put it next to the program. Looked in: {}", tried.join(", ")))
}

fn symbol<T: Copy>(library: &Library, name: &str) -> Result<T, String> {
    // SAFETY: T is always the function pointer type libmpv declares for this name.
    unsafe { library.get::<T>(format!("{name}\0").as_bytes()).map(|s| *s) }.map_err(|e| format!("libmpv is too old: {name} is missing ({e})"))
}

fn bind(library: Library) -> Result<Api, String> {
    Ok(Api {
        mpv_create: symbol(&library, "mpv_create")?,
        mpv_initialize: symbol(&library, "mpv_initialize")?,
        mpv_terminate_destroy: symbol(&library, "mpv_terminate_destroy")?,
        mpv_set_option_string: symbol(&library, "mpv_set_option_string")?,
        mpv_set_property_string: symbol(&library, "mpv_set_property_string")?,
        mpv_request_log_messages: symbol(&library, "mpv_request_log_messages")?,
        mpv_command: symbol(&library, "mpv_command")?,
        mpv_wait_event: symbol(&library, "mpv_wait_event")?,
        mpv_observe_property: symbol(&library, "mpv_observe_property")?,
        mpv_get_property: symbol(&library, "mpv_get_property")?,
        mpv_free_node_contents: symbol(&library, "mpv_free_node_contents")?,
        mpv_set_wakeup_callback: symbol(&library, "mpv_set_wakeup_callback")?,
        mpv_error_string: symbol(&library, "mpv_error_string")?,
        mpv_render_context_create: symbol(&library, "mpv_render_context_create")?,
        mpv_render_context_render: symbol(&library, "mpv_render_context_render")?,
        mpv_render_context_free: symbol(&library, "mpv_render_context_free")?,
        mpv_render_context_update: symbol(&library, "mpv_render_context_update")?,
        mpv_render_context_set_update_callback: symbol(&library, "mpv_render_context_set_update_callback")?,
        _library: library,
    })
}

/// libmpv's `mpv_create`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_create() -> *mut mpv_handle {
    match api() { Some(a) => unsafe { (a.mpv_create)() }, None => std::ptr::null_mut() }
}

/// libmpv's `mpv_initialize`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_initialize(ctx: *mut mpv_handle) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_initialize)(ctx) }, None => -1 }
}

/// libmpv's `mpv_terminate_destroy`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_terminate_destroy(ctx: *mut mpv_handle) {
    if let Some(a) = api() { unsafe { (a.mpv_terminate_destroy)(ctx) } }
}

/// libmpv's `mpv_set_option_string`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_set_option_string(ctx: *mut mpv_handle, name: *const c_char, data: *const c_char) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_set_option_string)(ctx, name, data) }, None => -1 }
}

/// libmpv's `mpv_set_property_string`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_set_property_string(ctx: *mut mpv_handle, name: *const c_char, data: *const c_char) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_set_property_string)(ctx, name, data) }, None => -1 }
}

/// libmpv's `mpv_request_log_messages`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_request_log_messages(ctx: *mut mpv_handle, min_level: *const c_char) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_request_log_messages)(ctx, min_level) }, None => -1 }
}

/// libmpv's `mpv_command`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_command(ctx: *mut mpv_handle, args: *mut *const c_char) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_command)(ctx, args) }, None => -1 }
}

/// libmpv's `mpv_wait_event`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_wait_event(ctx: *mut mpv_handle, timeout: f64) -> *mut mpv_event {
    match api() { Some(a) => unsafe { (a.mpv_wait_event)(ctx, timeout) }, None => std::ptr::null_mut() }
}

/// libmpv's `mpv_observe_property`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_observe_property(mpv: *mut mpv_handle, reply_userdata: u64, name: *const c_char, format: mpv_format) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_observe_property)(mpv, reply_userdata, name, format) }, None => -1 }
}

/// libmpv's `mpv_get_property`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_get_property(ctx: *mut mpv_handle, name: *const c_char, format: mpv_format, data: *mut c_void) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_get_property)(ctx, name, format, data) }, None => -1 }
}

/// libmpv's `mpv_free_node_contents`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_free_node_contents(node: *mut mpv_node) {
    if let Some(a) = api() { unsafe { (a.mpv_free_node_contents)(node) } }
}

/// libmpv's `mpv_set_wakeup_callback`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_set_wakeup_callback(ctx: *mut mpv_handle, cb: Option<unsafe extern "C" fn(*mut c_void)>, d: *mut c_void) {
    if let Some(a) = api() { unsafe { (a.mpv_set_wakeup_callback)(ctx, cb, d) } }
}

/// libmpv's `mpv_error_string`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_error_string(error: c_int) -> *const c_char {
    match api() { Some(a) => unsafe { (a.mpv_error_string)(error) }, None => c"libmpv is not loaded".as_ptr() }
}

/// libmpv's `mpv_render_context_create`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_render_context_create(res: *mut *mut mpv_render_context, mpv: *mut mpv_handle, params: *mut mpv_render_param) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_render_context_create)(res, mpv, params) }, None => -1 }
}

/// libmpv's `mpv_render_context_render`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_render_context_render(ctx: *mut mpv_render_context, params: *mut mpv_render_param) -> c_int {
    match api() { Some(a) => unsafe { (a.mpv_render_context_render)(ctx, params) }, None => -1 }
}

/// libmpv's `mpv_render_context_free`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_render_context_free(ctx: *mut mpv_render_context) {
    if let Some(a) = api() { unsafe { (a.mpv_render_context_free)(ctx) } }
}

/// libmpv's `mpv_render_context_update`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_render_context_update(ctx: *mut mpv_render_context) -> u64 {
    match api() { Some(a) => unsafe { (a.mpv_render_context_update)(ctx) }, None => 0 }
}

/// libmpv's `mpv_render_context_set_update_callback`, or a failure value when libmpv is not loaded.
pub unsafe fn mpv_render_context_set_update_callback(ctx: *mut mpv_render_context, callback: mpv_render_update_fn, callback_ctx: *mut c_void) {
    if let Some(a) = api() { unsafe { (a.mpv_render_context_set_update_callback)(ctx, callback, callback_ctx) } }
}
