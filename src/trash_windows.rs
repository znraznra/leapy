// SPDX-License-Identifier: GPL-3.0-only
//! Moving music files to the Recycle Bin, the way Explorer's Delete does it.
//! Windows keeps the file, remembers where it came from and lets the user put
//! it back, so nothing is erased here.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::UI::Shell::{FO_DELETE, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOF_WANTNUKEWARNING, SHFILEOPSTRUCTW, SHFileOperationW};

/// Moves a file on this computer to the Recycle Bin.
pub fn move_to_trash(file: &Path) -> Result<(), String> {
    if !file.is_absolute() {
        return Err("the file's place is not known".into());
    }
    // The shell reads `*` and `?` as patterns and a NUL as the end of one name,
    // so a path holding them could name other files too.
    let from: Vec<u16> = file.as_os_str().encode_wide().collect();
    if from.iter().any(|&c| c == 0 || c == u16::from(b'*') || c == u16::from(b'?')) {
        return Err("the file's name holds characters Windows reads as a pattern".into());
    }
    if !file.is_file() {
        return Err("the file is not there".into());
    }
    // The shell reads the path as a list that ends with two NUL characters.
    let mut from = from;
    from.push(0);
    from.push(0);
    let mut op = SHFILEOPSTRUCTW {
        hwnd: std::ptr::null_mut(),
        wFunc: FO_DELETE,
        pFrom: from.as_ptr(),
        pTo: std::ptr::null(),
        // Where there is no Recycle Bin (some USB drives, network shares) the shell
        // would erase the file; the warning lets the person say no instead.
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOF_WANTNUKEWARNING) as u16,
        fAnyOperationsAborted: 0,
        hNameMappings: std::ptr::null_mut(),
        lpszProgressTitle: std::ptr::null(),
    };
    // SAFETY: `op` and the path list it points to stay alive for the whole call,
    // and the list is terminated the way the shell requires.
    let code = unsafe { SHFileOperationW(&mut op) };
    if code != 0 {
        return Err(format!("Windows could not move the file to the Recycle Bin (error {code:#x})"));
    }
    if op.fAnyOperationsAborted != 0 {
        return Err("the move to the Recycle Bin was cancelled".into());
    }
    if file.exists() {
        return Err("Windows did not move the file to the Recycle Bin".into());
    }
    Ok(())
}
