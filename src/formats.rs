// SPDX-License-Identifier: GPL-3.0-only
//! The audio and video file types the player opens by default. The choice is
//! kept in the player's own settings, and Apply writes it to the defaults file
//! the package ships for every desktop. That file is in a system folder, so
//! writing it asks for an administrator password (through `pkexec`).

use std::collections::{BTreeMap, BTreeSet};
#[cfg(unix)]
use std::io::Write;
#[cfg(unix)]
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::process::{Command, Stdio};

/// The defaults file every desktop reads (the shared `mimeapps.list` name).
/// The package installs it, and only this player writes it, through Apply.
#[cfg(unix)]
pub const SYSTEM_FILE: &str = "/usr/share/applications/mimeapps.list";
/// The desktop entry the defaults point at.
const DESKTOP_ID: &str = "dev.lapinux.Leapy.desktop";
/// The shared MIME database, which lists every known type and its file endings.
#[cfg(unix)]
const SHARED_TYPES: &str = "/usr/share/mime/types";
#[cfg(unix)]
const SHARED_GLOBS: &str = "/usr/share/mime/globs2";
/// The header written at the top of the defaults file.
const HEADER: &str = "# Default audio and video apps, shipped by leapy for every\n\
# desktop. The user's own ~/.config/mimeapps.list still wins over it.\n\
# Written by Leapy from Settings > File types.\n";

/// What is chosen before the person changes anything: the same types the
/// package's defaults file names.
pub const DEFAULT_TYPES: [&str; 15] = [
    "audio/mpeg",
    "audio/flac",
    "audio/ogg",
    "audio/x-wav",
    "audio/mp4",
    "audio/aac",
    "audio/opus",
    "audio/x-vorbis+ogg",
    "video/mp4",
    "video/x-matroska",
    "video/webm",
    "video/quicktime",
    "video/x-msvideo",
    "audio/x-mpegurl",
    "audio/x-scpls",
];

/// One audio or video type that can be chosen, with its usual file endings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Format {
    pub mime: String,
    /// Endings such as `.flac`, separated by spaces. Empty when none are known.
    pub endings: String,
}

impl Format {
    /// The line shown beside the switch: the type, then its endings.
    pub fn label(&self) -> String {
        if self.endings.is_empty() { self.mime.clone() } else { format!("{}   {}", self.mime, self.endings) }
    }
}

/// Only audio and video types with plain names can be written to the file.
pub fn is_media(mime: &str) -> bool {
    let media = mime.starts_with("audio/") || mime.starts_with("video/");
    media && mime.matches('/').count() == 1 && mime.bytes().all(|b| b.is_ascii_alphanumeric() || b"/+.-_".contains(&b))
}

/// Every audio and video type the system knows, with its file endings. When
/// the shared database cannot be read, the defaults are all there is.
pub fn formats() -> Vec<Format> {
    #[cfg(unix)]
    let (types, globs) = (
        std::fs::read_to_string(SHARED_TYPES).unwrap_or_default(),
        std::fs::read_to_string(SHARED_GLOBS).unwrap_or_default(),
    );
    // Windows has no shared MIME database read here: the list is the one below.
    #[cfg(not(unix))]
    let (types, globs) = (String::new(), WINDOWS_GLOBS.to_string());
    build(&types, &globs)
}

/// The file endings of the types Windows offers, in the same format as the
/// shared `globs2` list. Each type's icon is in windows/icons.
#[cfg(not(unix))]
const WINDOWS_GLOBS: &str = "\
50:audio/mpeg:*.mp3
50:audio/flac:*.flac
50:audio/ogg:*.oga
50:audio/x-vorbis+ogg:*.ogg
50:audio/x-wav:*.wav
50:audio/mp4:*.m4a
50:audio/aac:*.aac
50:audio/opus:*.opus
50:video/mp4:*.mp4
50:video/mp4:*.m4v
50:video/x-matroska:*.mkv
50:video/webm:*.webm
50:video/quicktime:*.mov
50:video/x-msvideo:*.avi
50:audio/x-mpegurl:*.m3u
50:audio/x-mpegurl:*.m3u8
50:audio/x-scpls:*.pls
";

/// The endings of each type on Windows, by type.
#[cfg(windows)]
pub fn windows_endings() -> BTreeMap<String, Vec<String>> {
    endings_from_globs(WINDOWS_GLOBS)
}

/// The list the Settings page shows. The shipped defaults are always in it, even
/// where the system database does not know them, so they can be unticked.
fn build(types: &str, globs: &str) -> Vec<Format> {
    let endings = endings_from_globs(globs);
    let mut list = media_from_types(types);
    list.extend(DEFAULT_TYPES.iter().map(|t| (*t).to_string()));
    list.sort();
    list.dedup();
    list.into_iter()
        .map(|mime| {
            let endings = endings.get(&mime).map(|e| e.join(" ")).unwrap_or_default();
            Format { mime, endings }
        })
        .collect()
}

/// The audio and video names in the shared `types` list, sorted.
fn media_from_types(text: &str) -> Vec<String> {
    let mut list: Vec<String> = text.lines().map(str::trim).filter(|l| is_media(l)).map(String::from).collect();
    list.sort();
    list.dedup();
    list
}

/// The plain `*.ext` endings from the shared `globs2` list, by type.
fn endings_from_globs(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.splitn(3, ':');
        let (_weight, mime, glob) = (parts.next(), parts.next(), parts.next());
        let (Some(mime), Some(glob)) = (mime, glob) else { continue };
        let Some(ext) = glob.strip_prefix("*.") else { continue };
        if !is_media(mime) || ext.is_empty() || !ext.bytes().all(|b| b.is_ascii_alphanumeric()) {
            continue;
        }
        let ending = format!(".{ext}");
        let list = map.entry(mime.to_string()).or_default();
        if !list.contains(&ending) {
            list.push(ending);
        }
    }
    for list in map.values_mut() {
        list.sort();
    }
    map
}

/// Turns one type on or off in a chosen list, keeping it sorted.
pub fn set(chosen: &mut Vec<String>, mime: &str, on: bool) {
    chosen.retain(|t| t != mime);
    if on {
        chosen.push(mime.to_string());
    }
    chosen.sort();
}

/// The defaults file for these types. Only audio and video types are written.
pub fn file_text(chosen: &[String]) -> String {
    let mut list: Vec<&str> = chosen.iter().map(String::as_str).filter(|t| is_media(t)).collect();
    list.sort();
    list.dedup();
    let mut out = String::from(HEADER);
    out.push_str("[Default Applications]\n");
    for mime in list {
        out.push_str(&format!("{mime}={DESKTOP_ID}\n"));
    }
    out
}

/// The types a defaults file associates with this player. Comments, header and
/// line order do not count, so two files that give the same defaults match.
pub fn associations(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(_, desktop)| desktop.trim() == DESKTOP_ID)
        .map(|(mime, _)| mime.trim().to_string())
        .collect()
}

/// The script pkexec runs as the administrator. The new file is written beside
/// the old one and only renamed over it when complete, so a failed write leaves
/// the old defaults in place. Only the path, passed as `$1`, is ever used.
#[cfg(unix)]
const WRITE_SCRIPT: &str = r#"cat > "$1.new" && mv -f "$1.new" "$1" || { rm -f "$1.new"; exit 1; }"#;

/// Writes the shared defaults file through pkexec, which asks for the
/// administrator password. Errors are shown to the person as they are.
#[cfg(unix)]
fn write_system(text: &str) -> Result<(), String> {
    let mut child = Command::new("pkexec")
        .args(["/bin/sh", "-c", WRITE_SCRIPT, "sh", SYSTEM_FILE])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Could not ask for the administrator password: {e}. Is polkit installed?"))?;
    if let Some(mut stdin) = child.stdin.take() {
        // a write that fails here shows up in the exit status below
        let _ = stdin.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    // pkexec exits 126 when the password request is dismissed
    if out.status.code() == Some(126) {
        return Err("Nothing was changed, because the password request was cancelled.".into());
    }
    let why = String::from_utf8_lossy(&out.stderr).trim().to_string();
    Err(if why.is_empty() { "Nothing was changed. The defaults could not be written.".into() } else { format!("Nothing was changed: {why}") })
}

/// Sets each chosen type to this player in the `[Default Applications]` section
/// of a mimeapps file. Other types, other sections and comments are kept as
/// they are, and the section is created when the file has none.
pub fn with_user_defaults(text: &str, chosen: &BTreeSet<String>) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut section = String::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut has_defaults = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && trimmed.ends_with(']') {
            if section == "Default Applications" {
                push_missing(&mut out, chosen, &seen);
            }
            section = trimmed[1..trimmed.len() - 1].to_string();
            has_defaults |= section == "Default Applications";
            out.push(line.to_string());
            continue;
        }
        if section == "Default Applications" {
            if let Some((mime, _)) = trimmed.split_once('=') {
                let mime = mime.trim();
                if chosen.contains(mime) {
                    seen.insert(mime.to_string());
                    out.push(format!("{mime}={DESKTOP_ID}"));
                    continue;
                }
            }
        }
        out.push(line.to_string());
    }
    if section == "Default Applications" {
        push_missing(&mut out, chosen, &seen);
    }
    if !has_defaults {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("[Default Applications]".into());
        push_missing(&mut out, chosen, &seen);
    }
    let mut result = out.join("\n");
    result.push('\n');
    result
}

fn push_missing(out: &mut Vec<String>, chosen: &BTreeSet<String>, seen: &BTreeSet<String>) {
    for mime in chosen.iter().filter(|m| !seen.contains(*m)) {
        out.push(format!("{mime}={DESKTOP_ID}"));
    }
}

/// The person's own mimeapps files that name apps for these types: the main
/// one, and the desktop-specific one that COSMIC's file manager reads (named
/// after the whole XDG_CURRENT_DESKTOP, lowercased) when it exists.
#[cfg(unix)]
pub fn user_files() -> Vec<PathBuf> {
    let config = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")));
    let Some(config) = config else { return Vec::new() };
    let mut files = vec![config.join("mimeapps.list")];
    if let Ok(desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
        let path = config.join(format!("{}-mimeapps.list", desktop.to_ascii_lowercase()));
        if path.exists() {
            files.push(path);
        }
    }
    files
}

/// Updates one of the person's mimeapps files. Nothing is asked for: the file
/// is in their own folder. It is only rewritten when something changes.
#[cfg(unix)]
fn write_user_file(path: &Path, chosen: &BTreeSet<String>) -> Result<(), String> {
    if chosen.is_empty() {
        return Ok(());
    }
    let old = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("Could not read {}: {e}", path.display())),
    };
    let new = with_user_defaults(&old, chosen);
    if new == old {
        return Ok(());
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".new");
    let tmp = PathBuf::from(tmp);
    let written = std::fs::write(&tmp, &new).and_then(|_| std::fs::rename(&tmp, path));
    written.map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Could not update {}: {e}", path.display())
    })
}

/// Makes the ticked types open in this player. The shared defaults file is
/// written when it differs (pkexec asks for the password), and then the
/// person's own mimeapps files are updated without asking.
#[cfg(unix)]
pub fn apply(chosen: &[String]) -> Result<(), String> {
    let wanted: BTreeSet<String> = chosen.iter().filter(|t| is_media(t)).cloned().collect();
    let current = std::fs::read_to_string(SYSTEM_FILE).map(|t| associations(&t)).unwrap_or_default();
    if current != wanted {
        write_system(&file_text(chosen))?;
    }
    for path in user_files() {
        write_user_file(&path, &wanted)?;
    }
    Ok(())
}

/// On Windows the types are registered for the player under the person's user
/// hive, and Windows then offers the player in Default apps.
#[cfg(windows)]
pub fn apply(chosen: &[String]) -> Result<(), String> {
    crate::file_types_windows::apply(chosen)
}

#[cfg(not(any(unix, windows)))]
pub fn apply(_chosen: &[String]) -> Result<(), String> {
    Err("Setting file types is not available on this system. Nothing was changed.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TYPES: &str = "application/ogg\naudio/flac\naudio/mpeg\naudio/x-wav\nimage/png\nvideo/mp4\nvideo/x-matroska\n";
    const GLOBS: &str = "# comment\n50:audio/flac:*.flac\n50:audio/mpeg:*.mp3\n50:audio/mpeg:*.MP2\n50:audio/mpeg:*.[Mm]p3\n50:video/mp4:*.mp4\n50:image/png:*.png\n";

    #[test]
    fn only_audio_and_video_names_are_media() {
        assert!(is_media("audio/flac"));
        assert!(is_media("video/x-matroska"));
        assert!(is_media("audio/x-vorbis+ogg"));
        assert!(!is_media("application/ogg"));
        assert!(!is_media("audio/flac\n[Desktop Action]"));
        assert!(!is_media("video/x=evil"));
        assert!(!is_media("audio/../../x"));
    }

    #[test]
    fn builds_the_list_with_endings() {
        let list = build(TYPES, GLOBS);
        let find = |mime: &str| list.iter().find(|f| f.mime == mime).cloned().unwrap();
        // not audio or video, so never offered
        assert!(list.iter().all(|f| is_media(&f.mime)));
        assert!(!list.iter().any(|f| f.mime == "image/png" || f.mime == "application/ogg"));
        assert_eq!(find("audio/flac").endings, ".flac");
        // the bracket pattern is skipped, and endings sort with capitals first
        assert_eq!(find("audio/mpeg").endings, ".MP2 .mp3");
        assert_eq!(find("audio/x-wav").endings, "");
        assert_eq!(find("audio/flac").label(), "audio/flac   .flac");
        assert_eq!(find("audio/x-wav").label(), "audio/x-wav");
    }

    #[test]
    fn the_shipped_defaults_are_always_listed() {
        // this database lacks them, yet they must still be offered
        let list = build("", "");
        assert_eq!(list.len(), DEFAULT_TYPES.len());
        let all = build(TYPES, GLOBS);
        assert!(DEFAULT_TYPES.iter().all(|t| all.iter().any(|f| f.mime == *t)));
    }

    #[test]
    fn toggles_keep_the_list_sorted_and_unique() {
        let mut chosen = Vec::new();
        set(&mut chosen, "video/mp4", true);
        set(&mut chosen, "audio/flac", true);
        set(&mut chosen, "video/mp4", true);
        assert_eq!(chosen, ["audio/flac", "video/mp4"]);
        set(&mut chosen, "audio/flac", false);
        assert_eq!(chosen, ["video/mp4"]);
    }

    #[test]
    fn the_file_names_only_chosen_media_types() {
        let chosen = vec!["video/mp4".to_string(), "text/plain".to_string(), "audio/flac\n[Evil]".to_string(), "audio/flac".to_string()];
        let text = file_text(&chosen);
        assert!(text.contains("[Default Applications]\naudio/flac=dev.lapinux.Leapy.desktop\nvideo/mp4=dev.lapinux.Leapy.desktop\n"));
        assert!(!text.contains("text/plain"));
        assert!(!text.contains("Evil"));
    }

    #[test]
    fn a_file_with_the_same_defaults_matches_whatever_its_order_and_header() {
        let chosen = vec!["video/mp4".to_string(), "audio/flac".to_string()];
        let reordered = "# another header\n[Default Applications]\nvideo/mp4=dev.lapinux.Leapy.desktop\naudio/flac=dev.lapinux.Leapy.desktop\naudio/ogg=other.desktop\n";
        let wanted: BTreeSet<String> = chosen.iter().cloned().collect();
        assert_eq!(associations(reordered), wanted);
        assert_eq!(associations(&file_text(&chosen)), wanted);
        assert!(!associations(reordered).contains("audio/ogg"));
    }

    #[test]
    fn the_defaults_are_all_media_types() {
        assert!(DEFAULT_TYPES.iter().all(|t| is_media(t)));
        let text = file_text(&DEFAULT_TYPES.iter().map(|t| (*t).to_string()).collect::<Vec<_>>());
        assert_eq!(text.matches("=dev.lapinux.Leapy.desktop").count(), DEFAULT_TYPES.len());
    }

    #[test]
    fn user_defaults_point_the_ticked_types_at_the_player() {
        let chosen: BTreeSet<String> = ["audio/mpeg", "video/mp4"].iter().map(|s| s.to_string()).collect();
        let before = "[Default Applications]\naudio/mpeg=mpv.desktop\nvideo/x-matroska=mpv.desktop\n\n[Added Associations]\nvideo/mp4=io.mpv.Mpv.desktop\n";
        let after = with_user_defaults(before, &chosen);
        let defaults = after.split("[Added Associations]").next().unwrap();
        assert!(defaults.contains("audio/mpeg=dev.lapinux.Leapy.desktop\n"));
        assert!(defaults.contains("video/mp4=dev.lapinux.Leapy.desktop\n"));
        // not ticked, so kept
        assert!(defaults.contains("video/x-matroska=mpv.desktop\n"));
        // other sections are kept as they were
        assert!(after.ends_with("[Added Associations]\nvideo/mp4=io.mpv.Mpv.desktop\n"));
    }

    #[test]
    fn user_defaults_creates_the_section_when_missing() {
        let chosen: BTreeSet<String> = ["audio/flac"].iter().map(|s| s.to_string()).collect();
        let after = with_user_defaults("[Added Associations]\nx/y=a.desktop\n", &chosen);
        assert!(after.ends_with("[Default Applications]\naudio/flac=dev.lapinux.Leapy.desktop\n"));
        assert_eq!(with_user_defaults("", &chosen), "[Default Applications]\naudio/flac=dev.lapinux.Leapy.desktop\n");
    }

    #[test]
    fn writing_the_same_defaults_twice_changes_nothing() {
        let chosen: BTreeSet<String> = ["audio/mpeg", "video/mp4"].iter().map(|s| s.to_string()).collect();
        let once = with_user_defaults("[Default Applications]\nvideo/mp4=mpv.desktop\n", &chosen);
        assert_eq!(with_user_defaults(&once, &chosen), once);
    }
}
