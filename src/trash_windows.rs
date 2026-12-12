// SPDX-License-Identifier: GPL-3.0-only
//! Moving music files to the Recycle Bin, the way Explorer's Delete does it.
//! Windows keeps the file, remembers where it came from and lets the user put
//! it back, so nothing is erased here.

use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeNameForVolumeMountPointW, GetVolumePathNameW};
use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW};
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
    // USB sticks, memory cards and network shares have no Recycle Bin, and the
    // shell would erase the file there, so such a file is left where it is.
    let Some(root) = fixed_drive_root(&from) else {
        return Err("this drive has no Recycle Bin, so the file was left where it is".into());
    };
    // Where the Recycle Bin is turned off, or the file is larger than it may hold,
    // Windows would erase the file instead; it is left where it is.
    let size = std::fs::metadata(file).map(|m| m.len()).unwrap_or(0);
    if !recycles(&root, size) {
        return Err("the Recycle Bin is turned off for this drive or cannot hold the file, so the file was left where it is".into());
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
        // Should the shell still find it cannot recycle the file, it asks the
        // person in its own window before erasing it.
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

/// The root of the fixed drive the path lies on (the only kind of drive that
/// keeps a Recycle Bin), NUL-terminated, or `None` for any other drive.
fn fixed_drive_root(path: &[u16]) -> Option<Vec<u16>> {
    const DRIVE_FIXED: u32 = 3;
    let mut name = path.to_vec();
    name.push(0);
    let mut root = vec![0u16; name.len() + 2];
    // SAFETY: `name` is NUL-terminated and `root` is as long as the length passed.
    let found = unsafe { GetVolumePathNameW(name.as_ptr(), root.as_mut_ptr(), root.len() as u32) };
    // SAFETY: on success `root` holds a NUL-terminated volume path.
    (found != 0 && unsafe { GetDriveTypeW(root.as_ptr()) } == DRIVE_FIXED).then_some(root)
}

/// Whether the Recycle Bin of the drive at `root` takes a file of `size` bytes:
/// not turned off by policy or for the drive, and not smaller than the file.
fn recycles(root: &[u16], size: u64) -> bool {
    let policy = "Software\\Microsoft\\Windows\\CurrentVersion\\Policies\\Explorer";
    if [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].into_iter().any(|hive| dword(hive, policy, "NoRecycleFiles") == Some(1)) {
        return false;
    }
    let mut volume = [0u16; 64];
    // SAFETY: `root` is NUL-terminated and ends in a backslash; `volume` is as long as passed.
    if unsafe { GetVolumeNameForVolumeMountPointW(root.as_ptr(), volume.as_mut_ptr(), volume.len() as u32) } == 0 {
        // the drive's own settings cannot be found; the shell's warning still stands guard
        return true;
    }
    let volume = String::from_utf16_lossy(&volume[..volume.iter().position(|&c| c == 0).unwrap_or(volume.len())]);
    let Some(guid) = volume.find('{').and_then(|start| volume[start..].find('}').map(|end| &volume[start..=start + end])) else { return true };
    let key = format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\BitBucket\\Volume\\{guid}");
    if dword(HKEY_CURRENT_USER, &key, "NukeOnDelete") == Some(1) {
        return false;
    }
    // the most the bin holds, in megabytes; a file larger than that is erased
    dword(HKEY_CURRENT_USER, &key, "MaxCapacity").is_none_or(|most| size <= u64::from(most) << 20)
}

/// A number stored in the registry, if it is there.
fn dword(hive: HKEY, key: &str, value: &str) -> Option<u32> {
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (key, value) = (wide(key), wide(value));
    let mut data: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    // SAFETY: both names are NUL-terminated; `data` holds the four bytes `len` gives.
    let code = unsafe { RegGetValueW(hive, key.as_ptr(), value.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut data as *mut u32).cast(), &mut len) };
    (code == 0).then_some(data)
}
