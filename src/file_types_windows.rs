// SPDX-License-Identifier: GPL-3.0-only
//! Windows file types: makes Leapy an app Windows offers for the
//! audio and video types ticked in Settings > File types, and shows each type's
//! own icon in Explorer. Everything is written under the person's own user
//! hive (HKEY_CURRENT_USER) and the player's own folder. Windows keeps the last
//! word on the default app: this registers the player, and the person picks it
//! in Settings > Apps > Default apps.

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_NONE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegDeleteValueW,
    RegOpenKeyExW, RegSetValueExW,
};
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

use crate::formats;

/// The player's name in Windows' list of apps and in the file type descriptions.
const APP_NAME: &str = "Leapy";
/// The name the player registers under in Default apps.
pub const REGISTERED_NAME: &str = "dev.lapinux.Leapy";
/// Where the player's registration lives, under the person's own user hive.
const CAPABILITIES: &str = "Software\\dev.lapinux.Leapy\\Capabilities";

/// The icon for each type, as a multi-size .ico made by
/// packaging/windows/make-file-icons.sh from the Linux icon set.
const ICONS: [(&str, &[u8]); 15] = [
    ("audio/mpeg", include_bytes!("../windows/icons/audio-mpeg.ico")),
    ("audio/flac", include_bytes!("../windows/icons/audio-flac.ico")),
    ("audio/ogg", include_bytes!("../windows/icons/audio-ogg.ico")),
    ("audio/x-wav", include_bytes!("../windows/icons/audio-x-wav.ico")),
    ("audio/mp4", include_bytes!("../windows/icons/audio-mp4.ico")),
    ("audio/aac", include_bytes!("../windows/icons/audio-aac.ico")),
    ("audio/opus", include_bytes!("../windows/icons/audio-opus.ico")),
    ("audio/x-vorbis+ogg", include_bytes!("../windows/icons/audio-x-vorbis+ogg.ico")),
    ("video/mp4", include_bytes!("../windows/icons/video-mp4.ico")),
    ("video/x-matroska", include_bytes!("../windows/icons/video-x-matroska.ico")),
    ("video/webm", include_bytes!("../windows/icons/video-webm.ico")),
    ("video/quicktime", include_bytes!("../windows/icons/video-quicktime.ico")),
    ("video/x-msvideo", include_bytes!("../windows/icons/video-x-msvideo.ico")),
    ("audio/x-mpegurl", include_bytes!("../windows/icons/audio-x-mpegurl.ico")),
    ("audio/x-scpls", include_bytes!("../windows/icons/audio-x-scpls.ico")),
];

/// The icon file name for a type: the MIME type with `/` as `-`.
fn icon_name(mime: &str) -> String {
    format!("{}.ico", mime.replace('/', "-"))
}

/// The ProgID for a type, named after its first ending (`.mp3` gives `mp3`).
fn prog_id(ending: &str) -> String {
    let short: String = ending.trim_start_matches('.').chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    format!("{REGISTERED_NAME}.{short}")
}

/// The command Windows runs for a file: the player with the file's path.
fn open_command(exe: &std::path::Path) -> String {
    format!("\"{}\" \"%1\"", exe.display())
}

/// The folder the icons are written to, in the player's own local data folder.
fn icon_dir() -> Result<PathBuf, String> {
    dirs::data_local_dir()
        .map(|d| d.join("leapy").join("icons"))
        .ok_or_else(|| "Could not find the local app data folder. Nothing was changed.".to_string())
}

fn wide(text: &str) -> Vec<u16> {
    OsStr::new(text).encode_wide().chain(once(0)).collect()
}

fn check(error: u32, what: &str) -> Result<(), String> {
    if error == ERROR_SUCCESS { Ok(()) } else { Err(format!("Could not write {what} (error {error}). Nothing more was changed.")) }
}

/// Opens a key under the user hive for writing, creating it when missing.
fn create_key(path: &str) -> Result<HKEY, String> {
    let name = wide(path);
    let mut key: HKEY = std::ptr::null_mut();
    let mut disposition = 0u32;
    // SAFETY: the name is a valid NUL-terminated wide string; the out pointers are valid.
    let error = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            name.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut key,
            &mut disposition,
        )
    };
    check(error, path)?;
    Ok(key)
}

/// Sets a text value. An empty `name` sets the key's default value.
fn set_text(path: &str, name: &str, value: &str) -> Result<(), String> {
    let key = create_key(path)?;
    let (name, data) = (wide(name), wide(value));
    // SAFETY: the data is `data.len()` UTF-16 units, read as bytes of the same buffer.
    let bytes = unsafe { std::slice::from_raw_parts(data.as_ptr().cast::<u8>(), data.len() * 2) };
    // SAFETY: `key` was opened above and is closed below; the buffers outlive the call.
    let error = unsafe { RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, bytes.as_ptr(), bytes.len() as u32) };
    // SAFETY: closing the key opened above.
    unsafe { RegCloseKey(key) };
    check(error, path)
}

/// Sets a value with no data: how Windows lists an app that opens a type.
fn set_empty(path: &str, name: &str) -> Result<(), String> {
    let key = create_key(path)?;
    let name = wide(name);
    // SAFETY: as in `set_text`; REG_NONE takes no data.
    let error = unsafe { RegSetValueExW(key, name.as_ptr(), 0, REG_NONE, std::ptr::null(), 0) };
    // SAFETY: closing the key opened above.
    unsafe { RegCloseKey(key) };
    check(error, path)
}

/// Removes one value. A key or value that is already missing is fine.
fn delete_value(path: &str, name: &str) -> Result<(), String> {
    let (path_w, name_w) = (wide(path), wide(name));
    let mut key: HKEY = std::ptr::null_mut();
    // SAFETY: valid wide strings and a valid out pointer.
    let open = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, path_w.as_ptr(), 0, KEY_WRITE, &mut key) };
    if open == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(open, path)?;
    // SAFETY: `key` was opened above and is closed below.
    let error = unsafe { RegDeleteValueW(key, name_w.as_ptr()) };
    // SAFETY: closing the key opened above.
    unsafe { RegCloseKey(key) };
    if error == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(error, path)
}

/// Removes a key and everything under it. A missing key is fine.
fn delete_tree(path: &str) -> Result<(), String> {
    let path_w = wide(path);
    // SAFETY: a valid wide string.
    let error = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, path_w.as_ptr()) };
    if error == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    check(error, path)
}

/// Makes the ticked types open in this player and unregisters the rest. Only
/// the player's own keys change, plus one value per type under each ending's
/// `OpenWithProgids` and the player's entry in Default apps.
pub fn apply(chosen: &[String]) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("Could not find the player's program: {e}"))?;
    let icons = icon_dir()?;
    let endings = formats::windows_endings();
    let wanted: BTreeSet<String> = chosen.iter().filter(|t| formats::is_media(t)).cloned().collect();

    for (mime, bytes) in ICONS {
        if !wanted.contains(mime) {
            continue;
        }
        std::fs::create_dir_all(&icons).map_err(|e| format!("Could not create {}: {e}", icons.display()))?;
        let path = icons.join(icon_name(mime));
        std::fs::write(&path, bytes).map_err(|e| format!("Could not write {}: {e}", path.display()))?;
    }

    for (mime, _) in ICONS {
        let Some(exts) = endings.get(mime) else { continue };
        let Some(first) = exts.first() else { continue };
        let prog = prog_id(first);
        let class = format!("Software\\Classes\\{prog}");
        if wanted.contains(mime) {
            let icon = icons.join(icon_name(mime));
            set_text(&class, "", &format!("{APP_NAME} {mime}"))?;
            set_text(&format!("{class}\\DefaultIcon"), "", &format!("\"{}\",0", icon.display()))?;
            set_text(&format!("{class}\\shell\\open\\command"), "", &open_command(&exe))?;
            for ext in exts {
                set_empty(&format!("Software\\Classes\\{ext}\\OpenWithProgids"), &prog)?;
                set_text(&format!("{CAPABILITIES}\\FileAssociations"), ext, &prog)?;
            }
        } else {
            for ext in exts {
                delete_value(&format!("Software\\Classes\\{ext}\\OpenWithProgids"), &prog)?;
                delete_value(&format!("{CAPABILITIES}\\FileAssociations"), ext)?;
            }
            delete_tree(&class)?;
        }
    }

    if wanted.is_empty() {
        delete_value("Software\\RegisteredApplications", REGISTERED_NAME)?;
        delete_tree("Software\\dev.lapinux.Leapy")?;
    } else {
        set_text(CAPABILITIES, "ApplicationName", APP_NAME)?;
        set_text(CAPABILITIES, "ApplicationDescription", "The player for the audio and video you choose.")?;
        set_text("Software\\RegisteredApplications", REGISTERED_NAME, CAPABILITIES)?;
    }

    // SAFETY: a plain notification with no item ids.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, std::ptr::null(), std::ptr::null()) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offered_type_has_an_icon_and_an_ending() {
        let endings = formats::windows_endings();
        for mime in formats::DEFAULT_TYPES {
            assert!(ICONS.iter().any(|(m, _)| *m == mime), "no icon for {mime}");
            assert!(endings.get(mime).is_some_and(|e| !e.is_empty()), "no ending for {mime}");
        }
        assert_eq!(ICONS.len(), formats::DEFAULT_TYPES.len());
    }

    #[test]
    fn names_follow_the_type() {
        assert_eq!(icon_name("audio/x-vorbis+ogg"), "audio-x-vorbis+ogg.ico");
        assert_eq!(prog_id(".mp3"), "dev.lapinux.Leapy.mp3");
        assert_eq!(open_command(std::path::Path::new(r"C:\Program Files\LMP\lmp.exe")), "\"C:\\Program Files\\LMP\\lmp.exe\" \"%1\"");
    }
}
