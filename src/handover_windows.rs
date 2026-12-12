// SPDX-License-Identifier: GPL-3.0-only
//! Windows: only one copy of the player runs, so a second launch passes its
//! files to the first over a named pipe and ends. Without this, opening a file
//! while the player is running would do nothing. The pipe is this sign-in
//! session's own, takes no network clients, and other accounts cannot write to it.

use std::io::Write;
use std::time::{Duration, Instant};

use cosmic::iced::Subscription;
use cosmic::iced::stream;
use futures::SinkExt;
use futures::channel::mpsc;
use tokio::io::AsyncReadExt;
use tokio::net::windows::named_pipe::ServerOptions;
use windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows_sys::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow;

/// The longest list of files one launch may pass over.
const MOST: u64 = 256 * 1024;
/// Files picked together are opened by one launch each; those that arrive this
/// close to one another are passed on as one list.
const QUIET: Duration = Duration::from_millis(300);
/// How long a launch waits for the running copy, which may still be starting.
const PATIENCE: Duration = Duration::from_secs(10);

fn pipe_name() -> String {
    let mut session = 0;
    // SAFETY: `session` outlives the call.
    unsafe { ProcessIdToSessionId(std::process::id(), &mut session) };
    format!(r"\\.\pipe\dev.lapinux.Leapy.{session}")
}

/// Passes this launch's files to the running copy. An empty list only asks it to
/// come to the front.
pub fn send(files: &[String]) -> bool {
    send_to(&pipe_name(), files)
}

fn send_to(name: &str, files: &[String]) -> bool {
    // this launch may take the foreground, and hands that right to the running copy
    // SAFETY: the call takes no pointers; u32::MAX means any process.
    unsafe { AllowSetForegroundWindow(u32::MAX) };
    let Ok(message) = serde_json::to_vec(files) else { return false };
    let until = Instant::now() + PATIENCE;
    loop {
        match std::fs::OpenOptions::new().write(true).open(name) {
            // `sync_all` returns once the running copy has read it all
            Ok(mut pipe) => return pipe.write_all(&message).and_then(|()| pipe.sync_all()).is_ok(),
            Err(_) if Instant::now() < until => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
}

/// The files later launches pass over.
pub fn subscription() -> Subscription<Vec<String>> {
    Subscription::run(|| {
        stream::channel(4, move |out: mpsc::Sender<Vec<String>>| async move {
            listen(pipe_name(), out).await;
            std::future::pending::<()>().await;
        })
    })
}

async fn listen(name: String, mut out: mpsc::Sender<Vec<String>>) {
    let mut server = match ServerOptions::new().first_pipe_instance(true).create(&name) {
        Ok(server) => server,
        Err(e) => {
            tracing::warn!("files opened from outside will not reach this window: {e}");
            return;
        }
    };
    let (tx, mut messages) = tokio::sync::mpsc::unbounded_channel::<Vec<String>>();
    let accept = async move {
        loop {
            let connected = server.connect().await;
            // the next instance is made first, so a launch always finds one
            let next = match ServerOptions::new().create(&name) {
                Ok(next) => next,
                Err(e) => {
                    tracing::warn!("no longer listening for opened files: {e}");
                    return;
                }
            };
            let client = std::mem::replace(&mut server, next);
            if connected.is_err() {
                continue;
            }
            let tx = tx.clone();
            tokio::spawn(async move {
                let mut message = Vec::new();
                // the sender closing its end can read as an error, with all of it here
                let _ = tokio::time::timeout(PATIENCE, client.take(MOST).read_to_end(&mut message)).await;
                if let Ok(files) = serde_json::from_slice(&message) {
                    let _ = tx.send(files);
                }
            });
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

    #[tokio::test(flavor = "multi_thread")]
    async fn files_from_several_launches_arrive_as_one_list() {
        let name = format!(r"\\.\pipe\leapy-test-{}", std::process::id());
        let (out, mut lists) = mpsc::channel(4);
        let server = tokio::spawn(listen(name.clone(), out));
        let launches: Vec<_> = ["C:\\a song.mp3", "C:\\bé.mp3", "C:\\c.mp3"]
            .into_iter()
            .map(|file| {
                let name = name.clone();
                tokio::task::spawn_blocking(move || send_to(&name, &[file.to_string()]))
            })
            .collect();
        for launch in launches {
            assert!(launch.await.unwrap());
        }
        let mut files = tokio::time::timeout(PATIENCE, lists.next()).await.unwrap().unwrap();
        files.sort();
        assert_eq!(files, ["C:\\a song.mp3", "C:\\bé.mp3", "C:\\c.mp3"]);
        server.abort();
    }
}
