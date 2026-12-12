// SPDX-License-Identifier: GPL-3.0-only
//! Properties of a file, the statistics overlay, and editing the tags and the
//! cover picture. Files are read with libmpv. Tags are written with ffmpeg into
//! a copy that is checked before it takes the file's place.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use std::ffi::CString;

use crate::mpv_ffi as ffi;
use serde_json::{Value, json};

use super::*;

const READ_SECONDS: u64 = 10;
const WRITE_SECONDS: u64 = 120;
const ROW_LIMIT: usize = 80;
const VALUE_LIMIT: usize = 200;
const PICTURE_LIMIT: u64 = 20 * 1024 * 1024;
/// File types whose tags can be written.
const EDITABLE: [&str; 6] = ["mp3", "m4a", "flac", "ogg", "oga", "opus"];
/// File types that can also take a cover picture.
const COVERS: [&str; 3] = ["mp3", "m4a", "flac"];

/// The statistics window's one size: room for every line of `STATS`.
pub const STATS_WINDOW_SIZE: Size = Size::new(440.0, 360.0);
const STATS_WINDOW_LABEL: f32 = 190.0;
/// The overlay's label column, and the most it takes of the picture's width.
const STATS_OVERLAY_LABEL: f32 = 150.0;
const STATS_OVERLAY_WIDTH: f32 = 360.0;

/// What the statistics show, as (mpv property, label).
pub const STATS: &[(&str, &str)] = &[
    ("file-format", "Format"),
    ("video-codec", "Video codec"),
    ("video-params/w", "Width"),
    ("video-params/h", "Height"),
    ("container-fps", "Frames per second"),
    ("video-bitrate", "Video bitrate"),
    ("frame-drop-count", "Dropped frames"),
    ("decoder-frame-drop-count", "Frames skipped by the decoder"),
    ("hwdec-current", "Hardware decoding"),
    ("audio-codec-name", "Audio codec"),
    ("audio-params/samplerate", "Sample rate"),
    ("audio-params/channel-count", "Channels"),
    ("audio-bitrate", "Audio bitrate"),
];

/// One line, without control characters, cut to a length that fits the panel.
fn clean(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(VALUE_LIMIT).collect::<String>().trim().to_string()
}

/// A property value as text. An empty answer removes the line.
pub fn stat_text(data: &Value) -> String {
    match data {
        Value::String(s) => clean(s),
        Value::Number(n) if n.is_i64() || n.is_u64() => n.to_string(),
        Value::Number(n) => n.as_f64().map(|f| format!("{f:.3}")).unwrap_or_default(),
        Value::Bool(b) => if *b { "yes" } else { "no" }.to_string(),
        _ => String::new(),
    }
}

fn bitrate(bits: f64) -> String {
    format!("{:.0} kb/s", bits / 1000.0)
}

/// A number without trailing zeros, such as 25 or 23.976.
fn short_number(f: f64) -> String {
    let text = format!("{f:.3}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn stat_shown(name: &str, text: &str) -> String {
    match (name, text.parse::<f64>()) {
        ("video-bitrate" | "audio-bitrate", Ok(f)) => bitrate(f),
        ("audio-params/samplerate", Ok(f)) => format!("{f:.0} Hz"),
        ("container-fps", Ok(f)) => short_number(f),
        _ => text.to_string(),
    }
}

fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} bytes");
    }
    let mut size = bytes as f64 / 1024.0;
    let mut unit = 0;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    format!("{size:.1} {}", UNITS[unit])
}

/// What libmpv says about one local file, in the shape the panel reads (the
/// fields ffprobe used to give: `format` and `streams`). A private libmpv handle
/// opens the file with no picture and no sound, and is destroyed on every path.
fn probe_json(path: &Path) -> Result<Value, String> {
    let unreadable = "The file could not be read.".to_string();
    let file = CString::new(path.to_string_lossy().as_bytes()).map_err(|_| unreadable.clone())?;
    // SAFETY: a handle of our own, used on this thread only; every path below destroys it.
    let h = unsafe { ffi::mpv_create() };
    if h.is_null() {
        return Err(ffi::load_error().unwrap_or_else(|| "libmpv could not start.".into()));
    }
    let options = [("config", "no"), ("vo", "null"), ("ao", "null"), ("idle", "yes"), ("pause", "yes"), ("hwdec", "no"), ("osc", "no"), ("terminal", "no"), ("load-scripts", "no"), ("input-default-bindings", "no"),
        // only the file itself is read: nothing it points to, and nothing over the network
        ("access-references", "no"), ("ytdl", "no"), ("demuxer-lavf-o", "protocol_whitelist=[file]")];
    for (k, v) in options {
        let (key, value) = (CString::new(k).unwrap_or_default(), CString::new(v).unwrap_or_default());
        // SAFETY: valid C strings, handle not yet initialised.
        if unsafe { ffi::mpv_set_option_string(h, key.as_ptr(), value.as_ptr()) } < 0 {
            // a limit that did not take would let the file reach further than itself
            // SAFETY: handle created above and destroyed only here on this path.
            unsafe { ffi::mpv_terminate_destroy(h) };
            return Err(format!("The details could not be read safely (libmpv refused the option {k})."));
        }
    }
    // SAFETY: handle created above and not yet destroyed.
    if unsafe { ffi::mpv_initialize(h) } < 0 {
        unsafe { ffi::mpv_terminate_destroy(h) };
        return Err(ffi::load_error().unwrap_or_else(|| "libmpv could not start.".into()));
    }
    let mut argv = [c"loadfile".as_ptr(), file.as_ptr(), c"replace".as_ptr(), std::ptr::null()];
    // SAFETY: argv is a NUL-terminated list of valid C strings that live for the call.
    unsafe { ffi::mpv_command(h, argv.as_mut_ptr()) };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(READ_SECONDS);
    let loaded = loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now()).as_secs_f64();
        if left <= 0.0 {
            break Err("Reading the file took too long.".to_string());
        }
        // SAFETY: the event is read before the next wait call.
        let id = unsafe { (*ffi::mpv_wait_event(h, left)).event_id };
        match id {
            ffi::mpv_event_id_MPV_EVENT_FILE_LOADED => break Ok(()),
            ffi::mpv_event_id_MPV_EVENT_END_FILE | ffi::mpv_event_id_MPV_EVENT_SHUTDOWN => break Err(unreadable.clone()),
            _ => {}
        }
    };
    let json = loaded.map(|()| {
        let duration = node_prop(h, "duration");
        let size = node_prop(h, "file-size");
        let mut format = json!({
            "format_long_name": node_prop(h, "file-format"),
            "duration": duration,
            "tags": node_prop(h, "metadata"),
        });
        if let (Some(d), Some(s)) = (duration.as_f64().filter(|d| *d > 0.0), size.as_f64()) {
            format["bit_rate"] = json!(s * 8.0 / d);
        }
        json!({ "format": format, "streams": streams_from(&node_prop(h, "track-list")) })
    });
    // SAFETY: last use of the handle.
    unsafe { ffi::mpv_terminate_destroy(h) };
    json
}

/// One libmpv property as JSON (through its node form, so lists and maps keep their shape).
fn node_prop(h: *mut ffi::mpv_handle, name: &str) -> Value {
    let Ok(name) = CString::new(name) else { return Value::Null };
    // SAFETY: a zeroed node is a valid out value; libmpv fills it, we read it and free it.
    unsafe {
        let mut node: ffi::mpv_node = std::mem::zeroed();
        if ffi::mpv_get_property(h, name.as_ptr(), ffi::mpv_format_MPV_FORMAT_NODE, (&mut node as *mut ffi::mpv_node).cast()) < 0 {
            return Value::Null;
        }
        let value = crate::video::node_value(&node);
        ffi::mpv_free_node_contents(&mut node);
        value
    }
}

/// libmpv's track list as the streams ffprobe used to list.
fn streams_from(tracks: &Value) -> Vec<Value> {
    tracks
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let kind = match t["type"].as_str()? {
                "video" => "video",
                "audio" => "audio",
                "sub" => "subtitle",
                _ => return None,
            };
            let frame_rate = t["demux-fps"].as_f64().filter(|f| *f > 0.0).map(|f| format!("{f}/1"));
            Some(json!({
                "codec_type": kind,
                "codec_name": t["codec"],
                // libmpv 0.37 and later name the codec's profile (High, Main 10, LC)
                "profile": t["codec-profile"],
                "width": t["demux-w"],
                "height": t["demux-h"],
                "avg_frame_rate": frame_rate,
                "channels": t["demux-channel-count"],
                "sample_rate": t["demux-samplerate"],
                "bit_rate": t["demux-bitrate"],
                "tags": { "language": t["lang"] },
                "disposition": { "attached_pic": i32::from(t["albumart"].as_bool() == Some(true)) },
            }))
        })
        .collect()
}

/// A value ffprobe gives as a number or as a string holding one.
fn number(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

fn text_of(v: &Value) -> Option<String> {
    let text = match v {
        Value::String(s) => clean(s),
        Value::Number(n) => n.to_string(),
        _ => return None,
    };
    (!text.is_empty() && text != "unknown").then_some(text)
}

fn is_picture(stream: &Value) -> bool {
    stream["disposition"]["attached_pic"].as_i64() == Some(1)
}

/// "30000/1001" as frames per second.
fn frame_rate(text: &str) -> Option<String> {
    let (top, bottom) = text.split_once('/')?;
    let (top, bottom) = (top.parse::<f64>().ok()?, bottom.parse::<f64>().ok()?);
    (top > 0.0 && bottom > 0.0).then(|| short_number(top / bottom))
}

/// The lines of the properties panel for a file, from ffprobe's answer.
fn properties(path: &Path, bytes: u64, json: &Value) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    let mut push = |label: String, value: String| {
        if !value.is_empty() && rows.len() < ROW_LIMIT {
            rows.push((label, value));
        }
    };
    let name = path.file_name().map(|n| clean(&n.to_string_lossy())).unwrap_or_default();
    push("File name".into(), name);
    push("Folder".into(), path.parent().map(|p| clean(&p.to_string_lossy())).unwrap_or_default());
    push("Size".into(), size_text(bytes));
    let format = &json["format"];
    push("Format".into(), text_of(&format["format_long_name"]).unwrap_or_default());
    if let Some(d) = number(&format["duration"]).filter(|d| *d > 0.0) {
        push("Length".into(), fmt_time(d));
    }
    if let Some(b) = number(&format["bit_rate"]) {
        push("Overall bitrate".into(), bitrate(b));
    }

    let streams = json["streams"].as_array().map(Vec::as_slice).unwrap_or_default();
    let kind = |s: &Value| match s["codec_type"].as_str() {
        Some("video") if is_picture(s) => Some("Cover picture"),
        Some("video") => Some("Video"),
        Some("audio") => Some("Audio"),
        Some("subtitle") => Some("Subtitles"),
        _ => None,
    };
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    for s in streams {
        let Some(group) = kind(s) else { continue };
        let n = seen.entry(group).or_insert(0);
        *n += 1;
        let several = streams.iter().filter(|other| kind(other) == Some(group)).count() > 1;
        let group = if several { format!("{group} {n}") } else { group.to_string() };
        let mut line = |what: &str, value: Option<String>| {
            if let Some(value) = value {
                push(format!("{group} {what}"), value);
            }
        };
        line("codec", text_of(&s["codec_name"]));
        line("profile", text_of(&s["profile"]));
        if let (Some(w), Some(h)) = (s["width"].as_u64(), s["height"].as_u64()) {
            line("size", Some(format!("{w} x {h}")));
        }
        if s["codec_type"] == "video" && !is_picture(s) {
            line("frame rate", s["avg_frame_rate"].as_str().and_then(frame_rate));
        }
        line("channels", s["channels"].as_u64().map(|c| c.to_string()));
        line("sample rate", number(&s["sample_rate"]).map(|r| format!("{r:.0} Hz")));
        line("bitrate", number(&s["bit_rate"]).map(bitrate));
        line("language", text_of(&s["tags"]["language"]));
    }

    const CONTAINER: [&str; 5] = ["major_brand", "minor_version", "compatible_brands", "handler_name", "vendor_id"];
    for (key, value) in all_tags(json) {
        if !CONTAINER.contains(&key.as_str()) && key != "language" {
            push(format!("Tag: {}", clean(&key)), clean(&value));
        }
    }
    rows
}

/// Every tag with its name in lower case. Ogg files keep them on the sound
/// stream, other files on the container, which wins when both have one.
fn all_tags(json: &Value) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let audio = json["streams"].as_array().and_then(|all| all.iter().find(|s| s["codec_type"] == "audio"));
    for place in [audio.map(|s| &s["tags"]), Some(&json["format"]["tags"])].into_iter().flatten() {
        let Some(map) = place.as_object() else { continue };
        for (key, value) in map {
            if let Some(value) = value.as_str() {
                found.insert(key.to_ascii_lowercase(), value.to_string());
            }
        }
    }
    found
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Artist,
    Album,
    AlbumArtist,
    Genre,
    Composer,
    Date,
    Track,
    Disc,
}

impl Field {
    pub const ALL: [Field; 9] = [Field::Title, Field::Artist, Field::Album, Field::AlbumArtist, Field::Genre, Field::Composer, Field::Date, Field::Track, Field::Disc];

    /// The name ffmpeg knows the tag by.
    fn key(self) -> &'static str {
        match self {
            Field::Title => "title",
            Field::Artist => "artist",
            Field::Album => "album",
            Field::AlbumArtist => "album_artist",
            Field::Genre => "genre",
            Field::Composer => "composer",
            Field::Date => "date",
            Field::Track => "track",
            Field::Disc => "disc",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Field::Title => "Title",
            Field::Artist => "Artist",
            Field::Album => "Album",
            Field::AlbumArtist => "Album artist",
            Field::Genre => "Genre",
            Field::Composer => "Composer",
            Field::Date => "Year or date",
            Field::Track => "Track number",
            Field::Disc => "Disc number",
        }
    }

    /// Why this value can't be saved, or None. A blank value is fine, except
    /// for the title. A year starts with four digits; a track or disc is a
    /// number, optionally followed by a total, such as 3 or 3/12.
    fn problem(self, value: &str) -> Option<&'static str> {
        let v = value.trim();
        if v.is_empty() {
            return (self == Field::Title).then_some("A title is needed.");
        }
        let digits = |p: &str| !p.is_empty() && p.len() <= 4 && p.bytes().all(|b| b.is_ascii_digit());
        match self {
            Field::Date if !(v.len() >= 4 && v.is_char_boundary(4) && digits(&v[..4])) => Some("Start with a 4-digit year, such as 2019."),
            Field::Track | Field::Disc => {
                let mut parts = v.splitn(2, '/');
                let ok = parts.next().is_some_and(digits) && parts.next().is_none_or(|t| digits(t.trim()));
                (!ok).then_some("Use a number, such as 3 or 3/12.")
            }
            _ => None,
        }
    }
}

pub type Fields = [String; 9];

/// The editable tags as the file has them, with nothing filled in from the name.
fn fields_of(json: &Value) -> Fields {
    let found = all_tags(json);
    Field::ALL.map(|f| {
        let other = (f == Field::AlbumArtist).then(|| found.get("albumartist")).flatten();
        found.get(f.key()).or(other).cloned().unwrap_or_default()
    })
}

/// What to do with the cover picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Cover {
    Keep,
    Remove,
    Set(PathBuf),
}

#[derive(Debug, Clone)]
pub struct Editor {
    /// What the window is about, so the tabs stay on it.
    item: Item,
    path: PathBuf,
    /// None until the file has been read.
    original: Option<Fields>,
    fields: Fields,
    picture: String,
    remove: bool,
    /// The file dialog could not open, so the picture's path is typed in.
    typing: bool,
}

#[derive(Debug, Clone)]
pub enum Panel {
    Properties { item: Item, rows: Vec<(String, String)>, loading: bool },
    Tags(Editor),
}

#[derive(Debug, Clone)]
pub enum Msg {
    /// Properties for what is chosen or playing, from a menu.
    Show,
    /// The tag editor for what is chosen or playing, from a menu.
    Edit,
    /// The Properties tab, for the item already in the window. Cancel in the
    /// tag editor goes back to it too.
    PropertiesTab,
    /// The tag editor's tab, for the item already in the window.
    TagsTab,
    Loaded(u64, Result<Vec<(String, String)>, String>),
    Editing(u64, Result<Fields, String>),
    Field(Field, String),
    Picture(String),
    ChooseCover,
    CoverPicked(u64, pick::Picked),
    RemoveCover(bool),
    Save,
    Saved(u64, Result<(), String>),
    Close,
    ToggleStats,
    /// The statistics window was closed.
    HideStats,
}

fn extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Whether the tag editor can open for this item: a file of a kind it writes.
fn tags_editable(item: &Item) -> bool {
    !item.stream && EDITABLE.contains(&extension(Path::new(&item.target)).as_str())
}

fn read_properties(path: &Path) -> Result<Vec<(String, String)>, String> {
    let meta = std::fs::metadata(path).map_err(|_| "The file is no longer there.".to_string())?;
    if !meta.is_file() {
        return Err("Only files have details to show.".to_string());
    }
    if is_playlist(path) {
        return Err("A playlist has no media details of its own.".to_string());
    }
    let json = probe_json(path)?;
    Ok(properties(path, meta.len(), &json))
}

/// A playlist names other files and addresses, which reading it for details
/// would open: known by its ending or by how a text playlist begins.
fn is_playlist(path: &Path) -> bool {
    use std::io::Read;
    let ending = path.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase);
    if ending.is_some_and(|e| matches!(e.as_str(), "m3u" | "m3u8" | "pls" | "xspf" | "asx" | "wpl" | "cue" | "txt")) {
        return true;
    }
    let mut start = [0u8; 16];
    let read = std::fs::File::open(path).and_then(|mut f| f.read(&mut start)).unwrap_or(0);
    let start = String::from_utf8_lossy(&start[..read]);
    let start = start.trim_start_matches('\u{feff}').trim_start();
    start.starts_with("#EXTM3U") || start.to_ascii_lowercase().starts_with("[playlist]")
}

fn read_fields(path: &Path) -> Result<Fields, String> {
    Ok(fields_of(&probe_json(path)?))
}

/// JPEG or PNG, told by the first bytes, as the name ffmpeg has for its reader.
fn picture_format(path: &Path) -> Result<&'static str, String> {
    use std::io::Read;
    let wrong = || "The cover has to be a JPEG or PNG picture.".to_string();
    let meta = std::fs::metadata(path).map_err(|_| "The picture was not found.".to_string())?;
    if !meta.is_file() {
        return Err(wrong());
    }
    if meta.len() > PICTURE_LIMIT {
        return Err("The picture is larger than 20 MB.".to_string());
    }
    let mut start = [0u8; 8];
    std::fs::File::open(path).and_then(|mut f| f.read_exact(&mut start)).map_err(|_| wrong())?;
    if start.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Ok("jpeg_pipe")
    } else if start == [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A] {
        Ok("png_pipe")
    } else {
        Err(wrong())
    }
}

/// A fingerprint of the sound, so that a rewritten file can be compared.
fn audio_hash(path: &Path) -> Option<String> {
    let mut cmd = Command::new("ffmpeg");
    crate::tags::hide_window(&mut cmd);
    cmd.args(["-v", "error", "-nostdin", "-protocol_whitelist", "file,pipe", "-i"]).arg(path);
    cmd.args(["-map", "0:a", "-c", "copy", "-f", "streamhash", "-hash", "md5", "-"]);
    let Some((tags::Ran::Done, out)) = tags::run_limited(cmd, WRITE_SECONDS) else { return None };
    let lines: Vec<&str> = std::str::from_utf8(&out).ok()?.lines().filter(|l| !l.starts_with('#')).collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// How many pictures the file holds, as lofty reads them. lofty reads M4A covers,
/// which libmpv does not list as a picture. Where lofty cannot read the file
/// (Ogg FLAC, for one), the picture streams in libmpv's answer are counted.
fn picture_count(path: &Path, json: &Value) -> usize {
    use lofty::file::TaggedFileExt;
    match crate::tags::read_tagged(path) {
        Some(file) => file.tags().iter().map(|t| t.pictures().len()).sum(),
        None => pictures(json),
    }
}

fn pictures(json: &Value) -> usize {
    json["streams"].as_array().map_or(0, |all| all.iter().filter(|s| is_picture(s)).count())
}

/// Removes the working copy unless it has taken the file's place.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Whether the file has another name (a hard link).
#[cfg(unix)]
fn hard_linked(_path: &Path, meta: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::MetadataExt;
    meta.nlink() > 1
}

/// On Windows the number of names comes from the file's own handle.
#[cfg(windows)]
fn hard_linked(path: &Path, _meta: &std::fs::Metadata) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle};
    let Ok(file) = std::fs::File::open(path) else { return false };
    // SAFETY: the handle stays open for the call, and `info` is a valid out pointer.
    let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) };
    ok != 0 && info.nNumberOfLinks > 1
}

#[cfg(not(any(unix, windows)))]
fn hard_linked(_path: &Path, _meta: &std::fs::Metadata) -> bool {
    false
}

/// Writes the changed tags and the cover. The new file is made beside the old
/// one and replaces it only after the sound, the tags and the pictures have been
/// checked, so a failure leaves the file as it was.
pub fn write_tags(path: &Path, changes: &[(Field, String)], cover: &Cover) -> Result<(), String> {
    let unchanged = "The file was left as it was.";
    let gone = || "The file is no longer there.".to_string();
    let real = std::fs::canonicalize(path).map_err(|_| gone())?;
    let before = std::fs::metadata(&real).map_err(|_| gone())?;
    if !before.is_file() {
        return Err("Only files can have their tags edited.".to_string());
    }
    if before.permissions().readonly() {
        return Err("The file is read only.".to_string());
    }
    // replacing it would break the link between the two names
    if hard_linked(&real, &before) {
        return Err("The file also exists under another name (a hard link), so it was not changed.".to_string());
    }
    let ext = extension(&real);
    if !EDITABLE.contains(&ext.as_str()) {
        return Err("Tags can be edited in MP3, M4A, FLAC, Ogg and Opus files.".to_string());
    }
    let old = probe_json(&real)?;
    let ogg = matches!(ext.as_str(), "ogg" | "oga" | "opus");
    let has_video = old["streams"].as_array().is_some_and(|all| all.iter().any(|s| s["codec_type"] == "video"));
    if ogg && has_video {
        return Err("This file holds a picture or a video that would be lost, so it was not changed.".to_string());
    }
    if *cover != Cover::Keep && !COVERS.contains(&ext.as_str()) {
        return Err("A cover can be changed in MP3, M4A and FLAC files.".to_string());
    }
    let picture = match cover {
        Cover::Set(chosen) => {
            let chosen = std::fs::canonicalize(chosen).map_err(|_| "The picture was not found.".to_string())?;
            Some((picture_format(&chosen)?, chosen))
        }
        _ => None,
    };
    let sound = audio_hash(&real).ok_or_else(|| format!("The sound in the file could not be read. {unchanged}"))?;

    let parent = real.parent().ok_or_else(gone)?;
    let temp = parent.join(format!(".lapin-tags-{}.{ext}", std::process::id()));
    // claim the name first, so that nothing already there is overwritten
    std::fs::OpenOptions::new().write(true).create_new(true).open(&temp).map_err(|_| format!("A working copy could not be made in that folder. {unchanged}"))?;
    let temp = Scratch(temp);

    let mut cmd = Command::new("ffmpeg");
    crate::tags::hide_window(&mut cmd);
    cmd.args(["-v", "error", "-y", "-nostdin", "-protocol_whitelist", "file", "-i"]).arg(&real);
    if let Some((format, chosen)) = &picture {
        cmd.args(["-protocol_whitelist", "file", "-f", format, "-i"]).arg(chosen);
    }
    cmd.args(["-map", "0", "-map", "-0:d?"]);
    match cover {
        Cover::Keep => {}
        Cover::Remove => {
            cmd.args(["-map", "-0:v"]);
        }
        Cover::Set(_) => {
            cmd.args(["-map", "-0:v", "-map", "1:v:0"]);
        }
    }
    cmd.args(["-c", "copy"]);
    if picture.is_some() {
        cmd.args(["-disposition:v:0", "attached_pic"]);
        if ext == "mp3" {
            cmd.args(["-metadata:s:v", "comment=Cover (front)"]);
        }
    }
    for (field, value) in changes {
        cmd.arg(if ogg { "-metadata:s:a:0" } else { "-metadata" });
        cmd.arg(format!("{}={}", field.key(), value.trim()));
    }
    cmd.arg(&temp.0);
    match tags::run_limited(cmd, WRITE_SECONDS) {
        Some((tags::Ran::Done, _)) => {}
        Some((tags::Ran::TimedOut, _)) => return Err(format!("Saving took too long. {unchanged}")),
        Some((tags::Ran::Failed, _)) => return Err(format!("The tags could not be written. {unchanged}")),
        None => return Err(format!("Saving needs ffmpeg, which did not start. {unchanged}")),
    }

    let failed = || format!("The new file did not pass the check. {unchanged}");
    if audio_hash(&temp.0).as_deref() != Some(sound.as_str()) {
        return Err(failed());
    }
    let new = probe_json(&temp.0).map_err(|_| failed())?;
    let (was, now) = (fields_of(&old), fields_of(&new));
    for (i, field) in Field::ALL.into_iter().enumerate() {
        let wanted = changes.iter().find(|(f, _)| *f == field).map_or(was[i].as_str(), |(_, v)| v.trim());
        if now[i].trim() != wanted.trim() {
            return Err(failed());
        }
    }
    let expected = match cover {
        Cover::Keep => picture_count(&real, &old),
        Cover::Remove => 0,
        Cover::Set(_) => 1,
    };
    if picture_count(&temp.0, &new) != expected {
        return Err(failed());
    }
    let after = std::fs::metadata(&real).map_err(|_| gone())?;
    if after.len() != before.len() || after.modified().ok() != before.modified().ok() {
        return Err("The file changed while it was being saved, so it was left alone.".to_string());
    }
    // Flushing to disk needs write access on Windows, so the copy is opened for writing
    // before it takes the original's permissions, which may not let its owner write.
    let copy = std::fs::OpenOptions::new().write(true).open(&temp.0).map_err(|_| failed())?;
    copy.set_permissions(before.permissions()).and_then(|()| copy.sync_all()).map_err(|_| failed())?;
    drop(copy);
    std::fs::rename(&temp.0, &real).map_err(|_| failed())
}

fn app_task(f: impl std::future::Future<Output = Msg> + Send + 'static) -> Task<Message> {
    Task::future(async move { cosmic::Action::App(Message::Info(f.await)) })
}

/// Runs file work away from the interface.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|_| Err("Something went wrong while working on the file.".to_string()))
}

impl App {
    /// The one selected item, or what is playing when nothing is selected.
    fn info_item(&self) -> Option<Item> {
        match self.selection.as_deref() {
            Some([one]) => Some(Item::from(one)),
            Some([]) | None => self.playing.clone(),
            Some(_) => None,
        }
    }

    pub(super) fn can_show_info(&self) -> bool {
        self.info_item().is_some()
    }

    pub(super) fn can_edit_tags(&self) -> bool {
        self.info_item().is_some_and(|i| tags_editable(&i))
    }

    /// The item the Properties window is about.
    fn panel_item(&self) -> Option<Item> {
        match self.panel.as_ref()? {
            Panel::Properties { item, .. } => Some(item.clone()),
            Panel::Tags(editor) => Some(editor.item.clone()),
        }
    }

    pub(super) fn note_stat(&mut self, video: bool, name: String, text: String) {
        let stats = if video { &mut self.stats_video } else { &mut self.stats_music };
        if text.is_empty() {
            stats.remove(&name);
        } else {
            stats.insert(name, text);
        }
    }

    pub(super) fn stat_rows(&self) -> Vec<(&'static str, String)> {
        if self.playing.is_none() {
            return Vec::new();
        }
        let stats = if self.video_on { &self.stats_video } else { &self.stats_music };
        STATS.iter().filter_map(|(name, label)| stats.get(*name).map(|text| (*label, stat_shown(name, text)))).collect()
    }

    pub(super) fn info_msg(&mut self, message: Msg) -> Task<Message> {
        match message {
            Msg::Show => {
                let Some(item) = self.pick_info_item() else { return Task::none() };
                return self.show_properties(item);
            }
            Msg::Edit => {
                let Some(item) = self.pick_info_item() else { return Task::none() };
                return self.edit_tags(item);
            }
            Msg::PropertiesTab => {
                if let Some(item) = self.panel_item().filter(|_| matches!(self.panel, Some(Panel::Tags(_)))) {
                    return self.show_properties(item);
                }
            }
            Msg::TagsTab => {
                if let Some(item) = self.panel_item().filter(|_| matches!(self.panel, Some(Panel::Properties { .. }))) {
                    return self.edit_tags(item);
                }
            }
            Msg::Loaded(seq, result) => {
                if seq == self.info_seq {
                    if let Some(Panel::Properties { rows, loading, .. }) = &mut self.panel {
                        *loading = false;
                        match result {
                            Ok(found) => *rows = found,
                            Err(why) => *rows = vec![("Problem".to_string(), why)],
                        }
                    }
                }
            }
            Msg::Editing(seq, result) => {
                if seq == self.info_seq {
                    match result {
                        Ok(found) => {
                            if let Some(Panel::Tags(editor)) = &mut self.panel {
                                editor.original = Some(found.clone());
                                editor.fields = found;
                            }
                        }
                        Err(why) => {
                            self.panel = None;
                            self.notice = Some(why);
                        }
                    }
                }
            }
            Msg::Field(field, value) => {
                if let Some(Panel::Tags(editor)) = &mut self.panel {
                    let at = Field::ALL.iter().position(|f| *f == field);
                    if let Some(at) = at {
                        editor.fields[at] = value;
                    }
                }
            }
            Msg::Picture(value) => {
                if let Some(Panel::Tags(editor)) = &mut self.panel {
                    editor.picture = value;
                    editor.remove = false;
                }
            }
            Msg::ChooseCover => {
                let seq = self.info_seq;
                return app_task(async move { Msg::CoverPicked(seq, pick::pick(pick::Job::Cover).await) });
            }
            Msg::CoverPicked(seq, picked) => {
                if seq == self.info_seq {
                    if let Some(Panel::Tags(editor)) = &mut self.panel {
                        match picked {
                            Ok(Some(path)) => {
                                editor.picture = path;
                                editor.remove = false;
                            }
                            Ok(None) => {}
                            Err(_) => {
                                editor.typing = true;
                                self.notice = Some("The file dialog could not open, so type the picture's path instead.".to_string());
                            }
                        }
                    }
                }
            }
            Msg::RemoveCover(remove) => {
                if let Some(Panel::Tags(editor)) = &mut self.panel {
                    editor.remove = remove;
                    editor.picture.clear();
                }
            }
            Msg::Save => return self.save_tags(),
            Msg::Saved(seq, result) => {
                self.saving = false;
                match result {
                    Ok(()) => {
                        self.notice = Some("The tags were saved.".to_string());
                        let scan = self.start_scan();
                        // back to Properties, read again, unless the window has moved on
                        if seq == self.info_seq {
                            if let Some(item) = self.panel_item() {
                                return Task::batch([self.show_properties(item), scan]);
                            }
                        }
                        return scan;
                    }
                    Err(why) => self.notice = Some(why),
                }
            }
            Msg::Close => self.panel = None,
            Msg::ToggleStats => self.show_stats = !self.show_stats,
            Msg::HideStats => self.show_stats = false,
        }
        Task::none()
    }

    /// The item to work on, saying why when there is not exactly one.
    fn pick_info_item(&mut self) -> Option<Item> {
        let item = self.info_item();
        if item.is_none() {
            self.notice = Some(if self.selection.as_ref().is_some_and(|s| s.len() > 1) { "Choose one item to see its details." } else { "Play or select something first." }.to_string());
        }
        item
    }

    fn show_properties(&mut self, item: Item) -> Task<Message> {
        self.info_seq += 1;
        if item.stream {
            let mut rows = vec![("Address".to_string(), clean(&item.target)), ("Title".to_string(), clean(&item.title))];
            let mut add = |label: &str, value: &str| {
                if !value.is_empty() {
                    rows.push((label.to_string(), clean(value)));
                }
            };
            add("Artist", &item.artist);
            if self.playing.as_ref().is_some_and(|p| p.target == item.target) {
                add("Album", &self.now.album);
                add("Station title", &self.now.stream_title);
                if self.now.dur > 0.0 {
                    add("Length", &fmt_time(self.now.dur));
                }
                rows.extend(self.stat_rows().into_iter().map(|(label, value)| (label.to_string(), value)));
            }
            self.panel = Some(Panel::Properties { item, rows, loading: false });
            return Task::none();
        }
        let (seq, path) = (self.info_seq, PathBuf::from(&item.target));
        self.panel = Some(Panel::Properties { item, rows: Vec::new(), loading: true });
        app_task(async move { Msg::Loaded(seq, blocking(move || read_properties(&path)).await) })
    }

    fn edit_tags(&mut self, item: Item) -> Task<Message> {
        let path = PathBuf::from(&item.target);
        if !tags_editable(&item) {
            self.notice = Some("Tags can be edited in MP3, M4A, FLAC, Ogg and Opus files.".to_string());
            return Task::none();
        }
        self.info_seq += 1;
        self.panel = Some(Panel::Tags(Editor { item, path: path.clone(), original: None, fields: Default::default(), picture: String::new(), remove: false, typing: false }));
        let seq = self.info_seq;
        app_task(async move { Msg::Editing(seq, blocking(move || read_fields(&path)).await) })
    }

    fn save_tags(&mut self) -> Task<Message> {
        if self.saving {
            return Task::none();
        }
        let Some(Panel::Tags(editor)) = &self.panel else { return Task::none() };
        let Some(original) = &editor.original else { return Task::none() };
        if Field::ALL.iter().enumerate().any(|(n, f)| f.problem(&editor.fields[n]).is_some()) {
            self.notice = Some("Fix the fields marked in red first.".to_string());
            return Task::none();
        }
        let changes: Vec<(Field, String)> =
            Field::ALL.into_iter().enumerate().filter(|(i, _)| editor.fields[*i].trim() != original[*i].trim()).map(|(i, f)| (f, editor.fields[i].trim().to_string())).collect();
        let picture = editor.picture.trim();
        let cover = if editor.remove {
            Cover::Remove
        } else if picture.is_empty() {
            Cover::Keep
        } else {
            Cover::Set(expand_tilde(picture))
        };
        if changes.is_empty() && cover == Cover::Keep {
            self.notice = Some("Nothing was changed.".to_string());
            return Task::none();
        }
        let (seq, path) = (self.info_seq, editor.path.clone());
        self.saving = true;
        app_task(async move { Msg::Saved(seq, blocking(move || write_tags(&path, &changes, &cover)).await) })
    }

    /// The statistics lines, a label column and a value column. `label` is
    /// how wide the labels are.
    fn stats_rows(&self, label: f32, empty: bool) -> Element<'_, Message> {
        let rows = self.stat_rows();
        let mut card = column::with_capacity(rows.len() + 1).spacing(2);
        if rows.is_empty() && empty {
            card = card.push(text::caption("Nothing to show until something is playing."));
        }
        for (name, value) in rows {
            card = card.push(row::with_capacity(2).spacing(8).push(text::caption(name).width(Length::Fixed(label))).push(text::caption(value).ellipsize(pages::ONE_LINE)));
        }
        card.into()
    }

    /// The statistics over the picture: small, see-through and out of the way
    /// in the top corner. The pointer goes through them to the picture, so a
    /// double click, the right-click menu and the bar still work under them.
    /// Nothing is drawn until mpv has something to say.
    pub(super) fn stats_overlay(&self) -> Element<'_, Message> {
        let card = container(self.stats_rows(STATS_OVERLAY_LABEL, false)).padding([6, 10]).max_width(STATS_OVERLAY_WIDTH).class(theme::Container::custom(|_| cosmic::iced::widget::container::Style {
            text_color: Some(cosmic::iced::Color::WHITE),
            icon_color: Some(cosmic::iced::Color::WHITE),
            background: Some(cosmic::iced::Color::from_rgba(0.0, 0.0, 0.0, 0.55).into()),
            border: cosmic::iced::Border { radius: 6.0.into(), ..Default::default() },
            ..Default::default()
        }));
        let shown: Element<'_, Message> = if self.stat_rows().is_empty() { column::with_capacity(0).into() } else { lapin_ux_ui::a11y::group("Statistics", card) };
        container(shown).padding(12).into()
    }

    /// The statistics window's lines. The window has one size, made to hold
    /// every line.
    pub(super) fn stats_body(&self) -> Element<'_, Message> {
        container(scrollable(self.stats_rows(STATS_WINDOW_LABEL, true))).padding([12, 16]).width(Length::Fill).height(Length::Fill).into()
    }

    /// The window's title: Properties or the tag editor, and which file.
    pub(super) fn info_title(&self) -> Option<String> {
        let (name, title) = match self.panel.as_ref()? {
            Panel::Properties { item, .. } => ("Properties", clean(&item.title)),
            Panel::Tags(editor) => ("Tags and cover art", editor.path.file_name().map(|n| clean(&n.to_string_lossy())).unwrap_or_default()),
        };
        Some(if title.is_empty() { name.to_string() } else { format!("{name}: {title}") })
    }

    /// Properties or the tag editor, in a window of one size: the two tabs,
    /// the lines in a box that scrolls, and the buttons at the bottom.
    pub(super) fn info_body(&self) -> Element<'_, Message> {
        let Some(panel) = self.panel.as_ref() else { return widget::Space::new().into() };
        let Some(item) = self.panel_item() else { return widget::Space::new().into() };
        let editable = tags_editable(&item);
        let on_tags = matches!(panel, Panel::Tags(_));

        let tab = |label: &'static str, open: bool, press: Option<Msg>| {
            button::custom(text::body(label)).padding([6, 10]).on_press_maybe(press.map(Message::Info)).class(palette::tab(open))
        };
        let tabs = row::with_capacity(2)
            .spacing(4)
            .push(tab("Properties", !on_tags, Some(Msg::PropertiesTab)))
            .push(tab("Tags and cover art", on_tags, editable.then_some(Msg::TagsTab)));
        let tabs = lapin_ux_ui::a11y::group("Tabs", tabs);

        // one label and its value, on a band that alternates with the next
        fn line<'a>(i: usize, label: String, value: Element<'a, Message>) -> Element<'a, Message> {
            let label = text::body(label).width(Length::Fixed(180.0)).class(cosmic::theme::Text::Color(palette::dim()));
            container(row::with_capacity(2).spacing(12).align_y(Alignment::Center).push(label).push(value))
                .padding([7, 14])
                .width(Length::Fill)
                .class(palette::stripe(i % 2 == 0))
                .into()
        }
        let reading = || -> Element<'static, Message> { container(text::body("Reading the file...")).padding([7, 14]).into() };

        let mut lines = column::with_capacity(16);
        let footer;
        match panel {
            Panel::Properties { rows, loading, .. } => {
                if *loading {
                    lines = lines.push(reading());
                }
                for (i, (key, value)) in rows.iter().enumerate() {
                    lines = lines.push(line(i, key.clone(), text::body(value.clone()).width(Length::Fill).ellipsize(pages::ONE_LINE).into()));
                }
                footer = row::with_capacity(3)
                    .spacing(8)
                    .push(palette::plain("Edit tags...").on_press_maybe(editable.then_some(Message::Info(Msg::TagsTab))))
                    .push(widget::Space::new().width(Length::Fill))
                    .push(palette::plain("Close").on_press(Message::Info(Msg::Close)));
            }
            Panel::Tags(editor) => {
                if editor.original.is_none() {
                    lines = lines.push(reading());
                } else {
                    lines = lines.push(self.tag_form(editor));
                }
                let problems = Field::ALL.iter().enumerate().filter(|(n, f)| f.problem(&editor.fields[*n]).is_some()).count();
                let changed = editor.remove
                    || !editor.picture.trim().is_empty()
                    || editor.original.as_ref().is_some_and(|o| o.iter().zip(&editor.fields).any(|(a, b)| a.trim() != b.trim()));
                let status = if editor.original.is_none() {
                    String::new()
                } else if self.saving {
                    "Saving...".to_string()
                } else if problems > 0 {
                    "Fix the fields marked in red.".to_string()
                } else if changed {
                    "Unsaved changes".to_string()
                } else {
                    "No changes".to_string()
                };
                let ready = editor.original.is_some() && !self.saving && problems == 0;
                footer = row::with_capacity(4)
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .push(palette::caption(status))
                    .push(widget::Space::new().width(Length::Fill))
                    .push(palette::plain("Cancel").on_press(Message::Info(Msg::PropertiesTab)))
                    .push(palette::primary(if self.saving { "Saving..." } else { "Save" }).on_press_maybe(ready.then_some(Message::Info(Msg::Save))));
            }
        }
        let lines = container(scrollable(container(lines).padding([6, 0]))).width(Length::Fill).height(Length::Fill).class(palette::boxed());
        column::with_capacity(3).spacing(10).padding([12, 16]).push(tabs).push(lines).push(footer).into()
    }

    /// The tag editor's body, as the approved prototype lays it out: the cover
    /// on the left with its buttons under it, and the fields on the right in
    /// two columns, each with its label above and any problem below.
    fn tag_form<'a>(&self, editor: &'a Editor) -> Element<'a, Message> {
        let with_cover = COVERS.contains(&extension(&editor.path).as_str());
        let cell = move |n: usize| -> Element<'a, Message> {
            let field = Field::ALL[n];
            let input = text_input::text_input("", &editor.fields[n]).on_input(move |v| Message::Info(Msg::Field(field, v))).width(Length::Fill);
            let mut col = column::with_capacity(3).spacing(4).width(Length::Fill).push(text::body(field.label()).class(cosmic::theme::Text::Color(palette::dim()))).push(input);
            if let Some(why) = field.problem(&editor.fields[n]) {
                col = col.push(text::body(why).size(12).class(cosmic::theme::Text::Color(cosmic::iced::Color::from_rgb(1.0, 0.45, 0.45))));
            }
            col.into()
        };
        // Title and album take a full row; the rest pair up in order.
        let mut grid = column::with_capacity(8).spacing(12).width(Length::Fill);
        let mut pending: Option<usize> = None;
        for n in 0..Field::ALL.len() {
            if matches!(Field::ALL[n], Field::Title | Field::Album) {
                if let Some(p) = pending.take() {
                    grid = grid.push(cell(p));
                }
                grid = grid.push(cell(n));
            } else if let Some(p) = pending.take() {
                grid = grid.push(row::with_capacity(2).spacing(14).push(cell(p)).push(cell(n)));
            } else {
                pending = Some(n);
            }
        }
        if let Some(p) = pending {
            grid = grid.push(cell(p));
        }
        let grid = container(lapin_ux_ui::a11y::group("Tags", grid)).width(Length::Fill);
        let mut form = row::with_capacity(2).spacing(20).padding([14, 16]);
        if with_cover {
            form = form.push(self.cover_column(editor));
        }
        form.push(grid).into()
    }

    /// The cover as it will be, and the buttons that change it, in a column
    /// 170 pixels wide.
    fn cover_column<'a>(&self, editor: &'a Editor) -> Element<'a, Message> {
        const SIDE: f32 = 170.0;
        let placeholder = |seed: &str, label: &'static str| -> Element<'static, Message> {
            container(text::body(label).size(11)).center(Length::Fixed(SIDE)).class(palette::cover(seed, 6.0)).into()
        };
        let picked = editor.picture.trim();
        let in_folder = editor.path.parent().filter(|_| self.settings.show_covers).and_then(|d| self.covers.get(d)).cloned();
        let tile: Element<'static, Message> = if editor.remove {
            placeholder("", "No cover")
        } else if !picked.is_empty() && Path::new(picked).is_file() {
            widget::image(widget::image::Handle::from_path(picked)).width(Length::Fixed(SIDE)).height(Length::Fixed(SIDE)).border_radius([6.0; 4]).into()
        } else if let Some(handle) = in_folder {
            widget::image(handle).width(Length::Fixed(SIDE)).height(Length::Fixed(SIDE)).border_radius([6.0; 4]).into()
        } else {
            placeholder(&editor.item.title, "Preview unavailable")
        };
        let tile = lapin_ux_ui::a11y::hidden(tile);

        let mut side = column::with_capacity(6).spacing(8).width(Length::Fixed(SIDE)).push(tile);
        if editor.remove {
            side = side.push(palette::plain("Keep it").width(Length::Fill).on_press(Message::Info(Msg::RemoveCover(false))));
            side = side.push(palette::caption("The cover picture will be removed."));
        } else {
            side = side.push(palette::plain("Change cover...").width(Length::Fill).on_press(Message::Info(Msg::ChooseCover)));
            side = side.push(palette::plain("Remove cover").width(Length::Fill).on_press(Message::Info(Msg::RemoveCover(true))));
        }
        if editor.typing && !editor.remove {
            side = side.push(text_input::text_input("Picture file", &editor.picture).on_input(|v| Message::Info(Msg::Picture(v))).width(Length::Fill));
        }
        side = side.push(palette::caption("A picture file in the same folder is still shown instead of the one inside the file."));
        side.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_values_are_checked_before_saving() {
        assert_eq!(Field::Title.problem("  "), Some("A title is needed."));
        assert_eq!(Field::Artist.problem(""), None);
        assert_eq!(Field::Date.problem("2019"), None);
        assert_eq!(Field::Date.problem("2019-06-01"), None);
        assert!(Field::Date.problem("19").is_some());
        assert!(Field::Date.problem("ábcd").is_some());
        assert_eq!(Field::Track.problem("3/12"), None);
        assert_eq!(Field::Disc.problem("1"), None);
        assert!(Field::Track.problem("3/").is_some());
        assert!(Field::Track.problem("three").is_some());
        assert!(Field::Disc.problem("1/2/3").is_some());
    }
    use serde_json::json;

    #[test]
    fn every_statistic_is_asked_of_both_players() {
        for (name, _) in STATS {
            assert!(video::observes_audio(name), "{name} is not observed by the music player");
            assert!(video::observes(name), "{name} is not observed by the video player");
            let events = engine::property(name, &json!("1"));
            assert!(matches!(events.as_slice(), [engine::Event::Stat(n, _)] if n == name), "{name}");
        }
    }

    #[test]
    fn statistics_read_well() {
        assert_eq!(stat_text(&json!(1920)), "1920");
        assert_eq!(stat_text(&json!(23.976023)), "23.976");
        assert_eq!(stat_text(&json!("h264\n")), "h264");
        assert_eq!(stat_text(&Value::Null), "");
        assert_eq!(stat_shown("video-bitrate", "2500400"), "2500 kb/s");
        assert_eq!(stat_shown("audio-params/samplerate", "48000"), "48000 Hz");
        assert_eq!(stat_shown("container-fps", "25.000"), "25");
        assert_eq!(stat_shown("video-codec", "h264"), "h264");
        assert_eq!(size_text(900), "900 bytes");
        assert_eq!(size_text(1536), "1.5 KB");
        assert_eq!(size_text(3 * 1024 * 1024), "3.0 MB");
    }

    #[test]
    fn properties_describe_each_stream_and_tag() {
        let json = json!({
            "format": {"format_long_name": "QuickTime / MOV", "duration": "65.2", "bit_rate": "1000000", "tags": {"TITLE": "Walk", "major_brand": "isom"}},
            "streams": [
                {"codec_type": "video", "codec_name": "h264", "width": 640, "height": 360, "avg_frame_rate": "30000/1001"},
                {"codec_type": "audio", "codec_name": "aac", "channels": 2, "sample_rate": "48000", "tags": {"language": "eng"}},
                {"codec_type": "audio", "codec_name": "ac3"},
                {"codec_type": "video", "codec_name": "mjpeg", "avg_frame_rate": "0/0", "disposition": {"attached_pic": 1}},
            ],
        });
        let rows = properties(Path::new("/v/a.mp4"), 2048, &json);
        let get = |k: &str| rows.iter().find(|(key, _)| key == k).map(|(_, v)| v.as_str());
        assert_eq!(get("File name"), Some("a.mp4"));
        assert_eq!(get("Size"), Some("2.0 KB"));
        assert_eq!(get("Length"), Some("1:05"));
        assert_eq!(get("Video size"), Some("640 x 360"));
        assert_eq!(get("Video frame rate"), Some("29.97"));
        assert_eq!(get("Audio 1 sample rate"), Some("48000 Hz"));
        assert_eq!(get("Audio 1 language"), Some("eng"));
        assert_eq!(get("Audio 2 codec"), Some("ac3"));
        assert_eq!(get("Cover picture codec"), Some("mjpeg"));
        assert_eq!(get("Cover picture frame rate"), None);
        assert_eq!(get("Tag: title"), Some("Walk"));
        assert_eq!(get("Tag: major_brand"), None);
    }

    /// A folder of its own for a test that writes files, or None without ffmpeg.
    fn media_dir(name: &str) -> Option<PathBuf> {
        let found = Command::new("ffmpeg").arg("-version").output().is_ok_and(|o| o.status.success());
        if !found {
            eprintln!("skipped: ffmpeg is not installed");
            return None;
        }
        let dir = std::env::temp_dir().join(format!("lapin-mp-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Some(dir)
    }

    fn make(args: &[&str], out: &Path) -> bool {
        Command::new("ffmpeg").args(["-v", "error", "-y", "-nostdin"]).args(args).arg(out).status().is_ok_and(|s| s.success())
    }

    const TONE: [&str; 4] = ["-f", "lavfi", "-i", "sine=duration=1"];

    fn value<'a>(fields: &'a Fields, field: Field) -> &'a str {
        &fields[Field::ALL.iter().position(|f| *f == field).unwrap()]
    }

    #[test]
    fn tags_are_written_and_the_sound_stays_the_same() {
        let Some(dir) = media_dir("tags") else { return };
        let mut tried = 0;
        for ext in EDITABLE {
            let file = dir.join(format!("a.{ext}"));
            let mut args = TONE.to_vec();
            args.extend(["-metadata", "title=Old", "-metadata", "genre=Jazz", "-metadata", "composer=Someone"]);
            if !make(&args, &file) {
                eprintln!("skipped {ext}: this ffmpeg cannot make it");
                continue;
            }
            tried += 1;
            let sound = audio_hash(&file).unwrap();
            let changes = [(Field::Title, "New = title; 'quoted'".to_string()), (Field::Artist, "Ünï".to_string()), (Field::Genre, String::new())];
            write_tags(&file, &changes, &Cover::Keep).unwrap_or_else(|why| panic!("{ext}: {why}"));
            let now = read_fields(&file).unwrap();
            assert_eq!(value(&now, Field::Title), "New = title; 'quoted'", "{ext}");
            assert_eq!(value(&now, Field::Artist), "Ünï", "{ext}");
            assert_eq!(value(&now, Field::Genre), "", "{ext}");
            assert_eq!(value(&now, Field::Composer), "Someone", "{ext}");
            assert_eq!(audio_hash(&file).unwrap(), sound, "{ext}");
        }
        assert!(tried > 0);
        let left = std::fs::read_dir(&dir).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().starts_with(".lapin-tags-")).count();
        assert_eq!(left, 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_cover_is_added_replaced_and_removed() {
        let Some(dir) = media_dir("cover") else { return };
        let (jpg, png) = (dir.join("one.jpg"), dir.join("two.png"));
        assert!(make(&["-f", "lavfi", "-i", "color=c=red:s=32x32", "-frames:v", "1"], &jpg));
        assert!(make(&["-f", "lavfi", "-i", "color=c=blue:s=48x48", "-frames:v", "1"], &png));
        let mut tried = 0;
        for ext in COVERS {
            let file = dir.join(format!("a.{ext}"));
            let mut args = TONE.to_vec();
            args.extend(["-metadata", "title=Song"]);
            if !make(&args, &file) {
                eprintln!("skipped {ext}: this ffmpeg cannot make it");
                continue;
            }
            tried += 1;
            let sound = audio_hash(&file).unwrap();
            let width = |file: &Path| -> Option<u32> {
                use lofty::file::TaggedFileExt;
                let tagged = crate::tags::read_tagged(file)?;
                let picture = tagged.tags().iter().flat_map(|t| t.pictures().iter()).next()?;
                image::load_from_memory(picture.data()).ok().map(|i| i.width())
            };
            for (cover, expect) in [(Cover::Set(jpg.clone()), Some(32)), (Cover::Set(png.clone()), Some(48))] {
                write_tags(&file, &[], &cover).unwrap_or_else(|why| panic!("{ext}: {why}"));
                assert_eq!(width(&file), expect, "{ext}");
            }
            // changing a tag keeps the picture
            write_tags(&file, &[(Field::Album, "Kept".to_string())], &Cover::Keep).unwrap_or_else(|why| panic!("{ext}: {why}"));
            assert_eq!(width(&file), Some(48), "{ext}");
            write_tags(&file, &[], &Cover::Remove).unwrap_or_else(|why| panic!("{ext}: {why}"));
            assert_eq!(width(&file), None, "{ext}");
            assert_eq!(value(&read_fields(&file).unwrap(), Field::Title), "Song", "{ext}");
            assert_eq!(audio_hash(&file).unwrap(), sound, "{ext}");
        }
        assert!(tried > 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_cannot_be_saved_safely_is_left_alone() {
        let Some(dir) = media_dir("refuse") else { return };
        let file = dir.join("a.flac");
        assert!(make(&TONE, &file));
        let title = [(Field::Title, "New".to_string())];
        let before = std::fs::read(&file).unwrap();

        let fake = dir.join("fake.jpg");
        std::fs::write(&fake, "ffconcat version 1.0\n").unwrap();
        assert!(write_tags(&file, &title, &Cover::Set(fake)).unwrap_err().contains("JPEG or PNG"));

        let linked = dir.join("b.flac");
        std::fs::hard_link(&file, &linked).unwrap();
        assert!(write_tags(&file, &title, &Cover::Keep).unwrap_err().contains("hard link"));
        std::fs::remove_file(&linked).unwrap();

        let mut readonly = std::fs::metadata(&file).unwrap().permissions();
        readonly.set_readonly(true);
        std::fs::set_permissions(&file, readonly).unwrap();
        assert!(write_tags(&file, &title, &Cover::Keep).unwrap_err().contains("read only"));
        assert_eq!(std::fs::read(&file).unwrap(), before);

        let other = dir.join("a.wav");
        assert!(make(&TONE, &other));
        assert!(write_tags(&other, &title, &Cover::Keep).is_err());

        let broken = dir.join("broken.mp3");
        std::fs::write(&broken, "not sound").unwrap();
        assert!(write_tags(&broken, &title, &Cover::Keep).is_err());
        assert_eq!(std::fs::read(&broken).unwrap(), b"not sound");
        let _ = std::fs::remove_dir_all(dir);
    }
}
