# Testing Leapy

This page tells you how to check a change, and what still needs a real display. Read [CONTRIBUTING.md](CONTRIBUTING.md) first for the workflow.

## 0. Before you start

You need Arch Linux (or an Arch-based system), Rust and `mpv`. The `mpv` package provides `libmpv.so`, which the video path needs. Build and install the player with `makepkg` in `packaging/arch`.

## Stage A: unit tests and a build

Run these commands in the root of the repository. They need no display and they install nothing:

```sh
cargo build
cargo test
```

The unit tests cover the parts that do not need a screen:

- the library scan
- tags
- playlists
- the mpv command line and its IPC messages
- radio stations and the directory
- settings

Some tests need a running compositor or a real graphics card. They are skipped by default. Run them only where a compositor or a graphics card is present:

```sh
cargo test -- --ignored
```

Passing tests show that the logic is correct. They do not show that the screen looks correct. You must also do the checks below.

## Stage B: run it in a real session

Build and install the package. Then start the player from the menu or from a terminal:

```sh
cd packaging/arch
makepkg -si
leapy
```

When you start the player from a terminal, it prints messages. These messages help in a bug report. The player writes only to `~/.config/dev.lapinux.Leapy`.

## What needs a real display

Nobody has seen the items below on a screen yet. [docs/technical/testing-status.md](docs/technical/testing-status.md) has the full list, with the exact steps. This is a short list:

- **Music pages.** Check each sidebar entry, albums, artists, Browse lists and playlists (make, rename, reorder, delete). Check them in the light and dark themes.
- **Video in the window.** The picture changes size with the window. The control bar hides and comes back. Check full screen, subtitles, the audio and subtitle menus, speed, A-B repeat, chapters, and picture rotation and colour.
- **Menus, tags and settings.** Check the menu bar and the folded volume button in a narrow window. Check the video right-click menu. Edit tags and covers on a copy of a song. Check every Settings page.
- **Radio.** Search, play a result, add and edit your own station with a logo, and turn the network off to see what happens.
- **Media keys, sleep and the mini player.** Check the keys while the window is hidden, the sleep inhibitor during playback, and the mini player.
- **The experimental direct route.** This route sends video straight to the screen. It is off by default. The testing status file has its own checks.

When you report what you saw, say which items you checked. Also say which items you did not check.

## Checks before a pull request

- `cargo build` and `cargo test` pass.
- `cargo check --locked` passes.
- If you changed a patch or the package build, `makepkg` builds from a clean folder.
- If you changed a document, the links in the README and in `docs/` still point to real files.
