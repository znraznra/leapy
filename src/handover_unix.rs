// SPDX-License-Identifier: GPL-3.0-only
//! Linux: only one copy of the player runs, so a second launch passes its files
//! to the first over a Unix socket and ends. Without this, opening a file while
//! the player is running would do nothing. The socket lives in the user's own
//! runtime folder (`XDG_RUNTIME_DIR`, readable by that user alone, or the
//! player's own cache folder without one) and takes no
//! network clients. A lock file beside it decides which copy is the first one.

use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use cosmic::iced::Subscription;
use cosmic::iced::stream;
use futures::SinkExt;
use futures::channel::mpsc;
use tokio::io::AsyncReadExt;

/// The longest list of files one launch may pass over.
const MOST: u64 = 256 * 1024;
/// Files picked together are opened by one launch each; those that arrive this
/// close to one another are passed on as one list.
const QUIET: Duration = Duration::from_millis(300);
/// How long a launch waits for the running copy, which may still be starting.
const PATIENCE: Duration = Duration::from_secs(10);

/// The socket this copy listens on, once `claim` has made it.
static CLAIMED: Mutex<Option<UnixListener>> = Mutex::new(None);
/// The lock file this copy holds for as long as it runs.
static HELD: Mutex<Option<std::fs::File>> = Mutex::new(None);

/// The folder for the lock and the socket: the user's runtime folder, or the
/// player's own cache folder when there is none.
fn folder() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|d| d.is_absolute())
        .or_else(|| dirs::cache_dir().map(|d| d.join("dev.lapinux.Leapy")))
}

fn socket_path() -> Option<PathBuf> {
    Some(folder()?.join("dev.lapinux.Leapy.sock"))
}

/// Makes this copy the running one. `Ok(false)` when another copy already
/// runs; an error when that cannot be told, so the launch stops rather than
/// risk a second copy.
pub fn claim() -> Result<bool, String> {
    let dir = folder().ok_or("there is no runtime or cache folder")?;
    claim_in(&dir)
}

/// A lock file serialises the launches: only the copy that holds it may clear
/// a socket left by a crash and listen, so two launches never both win.
fn claim_in(dir: &std::path::Path) -> Result<bool, String> {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let lock_path = dir.join("dev.lapinux.Leapy.lock");
    let lock = std::fs::OpenOptions::new().create(true).truncate(false).write(true).mode(0o600).open(&lock_path).map_err(|e| format!("{}: {e}", lock_path.display()))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(false),
        Err(std::fs::TryLockError::Error(e)) => return Err(format!("{}: {e}", lock_path.display())),
    }
    // this copy holds the lock, so whatever socket is there belongs to no one
    let path = dir.join("dev.lapinux.Leapy.sock");
    let _ = std::fs::remove_file(&path);
    let listener = UnixListener::bind(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let _ = listener.set_nonblocking(true);
    *CLAIMED.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
    *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some(lock);
    Ok(true)
}

/// Passes this launch's files to the running copy. An empty list only asks it to
/// come to the front.
pub fn send(files: &[String]) -> bool {
    match socket_path() {
        Some(path) => send_to(&path, files),
        None => false,
    }
}

fn send_to(path: &std::path::Path, files: &[String]) -> bool {
    // A long list goes over in parts that each fit the running copy's limit; parts
    // that arrive close together are joined again there. An empty list is one part.
    let mut parts: Vec<&[String]> = Vec::new();
    let mut start = 0;
    let mut size = 2;
    for (i, file) in files.iter().enumerate() {
        let one = serde_json::to_vec(file).map_or(usize::MAX, |b| b.len() + 1);
        if one as u64 + 2 > MOST {
            eprintln!("A name is too long to pass to the running copy: {file}");
            return false;
        }
        if (size + one) as u64 > MOST {
            parts.push(&files[start..i]);
            start = i;
            size = 2;
        }
        size += one;
    }
    parts.push(&files[start..]);
    parts.into_iter().all(|part| send_part(path, part))
}

fn send_part(path: &std::path::Path, files: &[String]) -> bool {
    let Ok(message) = serde_json::to_vec(files) else { return false };
    let until = Instant::now() + PATIENCE;
    loop {
        match UnixStream::connect(path) {
            Ok(mut socket) => {
                // closing the write side tells the running copy that this is all of it
                return socket.write_all(&message).and_then(|()| socket.shutdown(std::net::Shutdown::Write)).is_ok();
            }
            Err(_) if Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
}

/// The files later launches pass over.
pub fn subscription() -> Subscription<Vec<String>> {
    Subscription::run(|| {
        stream::channel(4, move |out: mpsc::Sender<Vec<String>>| async move {
            let listener = CLAIMED.lock().unwrap_or_else(|e| e.into_inner()).take();
            if let Some(listener) = listener.and_then(|l| tokio::net::UnixListener::from_std(l).ok()) {
                listen(listener, out).await;
            }
            std::future::pending::<()>().await;
        })
    })
}

async fn listen(listener: tokio::net::UnixListener, mut out: mpsc::Sender<Vec<String>>) {
    let (tx, mut messages) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
    let accept = async move {
        loop {
            let Ok((client, _)) = listener.accept().await else {
                tracing::warn!("no longer listening for opened files");
                return;
            };
            // read one launch at a time, so the parts of a long list keep their order
            let mut message = Vec::new();
            // the sender closing its end can read as an error, with all of it here
            let _ = tokio::time::timeout(PATIENCE, client.take(MOST).read_to_end(&mut message)).await;
            if let Ok(files) = serde_json::from_slice(&message) {
                let _ = tx.send(files);
            }
        }
    };
    let deliver = async move {
        while let Some(mut files) = messages.recv().await {
            while let Ok(Some(more)) = tokio::time::timeout(QUIET, messages.recv()).await {
                files.extend(more);
            }
            if out.send(files).await.is_err() {
                return;
            }
        }
    };
    tokio::join!(accept, deliver);
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::StreamExt;

    fn test_socket(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("leapy-{tag}-{}.sock", std::process::id()))
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn files_from_several_launches_arrive_as_one_list() {
        let path = test_socket("together");
        let _ = std::fs::remove_file(&path);
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let (out, mut lists) = mpsc::channel(4);
        let server = tokio::spawn(listen(listener, out));
        let launches: Vec<_> = ["/music/a song.mp3", "/music/bé.mp3", "/music/c.mp3"]
            .into_iter()
            .map(|file| {
                let path = path.clone();
                tokio::task::spawn_blocking(move || send_to(&path, &[file.to_string()]))
            })
            .collect();
        for launch in launches {
            assert!(launch.await.unwrap());
        }
        let mut files = tokio::time::timeout(PATIENCE, lists.next()).await.unwrap().unwrap();
        files.sort();
        assert_eq!(files, ["/music/a song.mp3", "/music/bé.mp3", "/music/c.mp3"]);
        server.abort();
        let _ = std::fs::remove_file(&path);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_list_longer_than_one_message_arrives_whole() {
        let path = test_socket("long");
        let _ = std::fs::remove_file(&path);
        let listener = tokio::net::UnixListener::bind(&path).unwrap();
        let (out, mut lists) = mpsc::channel(4);
        let server = tokio::spawn(listen(listener, out));
        let files: Vec<String> = (0..2000).map(|i| format!("/music/{}/{i:05}.mp3", "a".repeat(120))).collect();
        let sent = files.clone();
        let path2 = path.clone();
        assert!(tokio::task::spawn_blocking(move || send_to(&path2, &sent)).await.unwrap());
        let got = tokio::time::timeout(PATIENCE, lists.next()).await.unwrap().unwrap();
        assert_eq!(got, files);
        server.abort();
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn only_the_lock_holder_runs_and_a_stale_socket_is_replaced() {
        let dir = std::env::temp_dir().join(format!("leapy-claim-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        // a socket file left behind by a copy that crashed
        std::fs::create_dir_all(&dir).unwrap();
        drop(UnixListener::bind(dir.join("dev.lapinux.Leapy.sock")).unwrap());
        assert_eq!(claim_in(&dir), Ok(true));
        assert!(UnixStream::connect(dir.join("dev.lapinux.Leapy.sock")).is_ok());
        // a second launch finds the lock taken (a new handle to the file, as another process has)
        let other = std::fs::OpenOptions::new().write(true).open(dir.join("dev.lapinux.Leapy.lock")).unwrap();
        assert!(matches!(other.try_lock(), Err(std::fs::TryLockError::WouldBlock)));
        drop(CLAIMED.lock().unwrap().take());
        drop(HELD.lock().unwrap().take());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
