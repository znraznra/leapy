# Testing Leapy

How to check a change, and what still needs a real display. Read [CONTRIBUTING.md](CONTRIBUTING.md) first for the workflow.

## 0. Before you start

You need Arch Linux (or an Arch-based system), Rust, and `mpv` (it provides `libmpv.so`, which the video path needs). The player is built and installed with `makepkg` from `packaging/arch`.

## Stage A: the unit tests and a build

Run this in the repository root. It needs no display and installs nothing:

```sh
cargo build
cargo test
```

The unit tests cover the parts that don't need a screen: the library scan, tags, playlists, the mpv command line and its IPC messages, radio stations and the directory, and settings. Some tests need a running compositor or a real graphics card, so they are skipped by default. Run them only where those exist:

```sh
cargo test -- --ignored
```

Passing the tests shows the logic is right. It doesn't show that anything looks right, so the checks below are still needed.

## Stage B: run it on a real session

Build and install the package, then start the player from the menu or from a terminal:

```sh
cd packaging/arch
makepkg -si
leapy
```

Starting it from a terminal shows the messages the player prints, which helps with a bug report. Keep your settings folder in mind: `~/.config/dev.lapinux.Leapy` is the only place the player writes.

## What still needs a real display

Nothing below has been seen on a screen yet. The full list, with the exact steps, is in [docs/technical/testing-status.md](docs/technical/testing-status.md). In short:

- **Music pages**: each sidebar entry, albums, artists, Browse lists, playlists (make, rename, reorder, delete), in light and dark.
- **Video in the window**: the picture resizes with the window, the control bar hides and returns, full screen, subtitles, audio and subtitle menus, speed, A-B repeat, chapters, and picture rotation and colour.
- **Menus, tags and settings**: the menu bar and the folded volume button in a narrow window, the video right-click menu, tag and cover editing on a copy of a song, every Settings page.
- **Radio**: search, playing a result, adding and editing your own station with a logo, and what happens with the network off.
- **Media keys, sleep and the mini player**: keys while the window is hidden, the sleep inhibitor during playback, and the mini player.
- **The move to iced on Linux**: the checks in `docs/LINUX-CATCH-UP.md` (single copy, opening files in the running player, window edges, the mini player, the theme, file dialogs and video).

When you report what you saw, say which items you checked and what you did not check.

## Checks before a pull request

- `cargo build` and `cargo test` pass.
- `cargo check --locked` passes.
- If you changed a patch or the package build, `makepkg` builds from a clean folder.
- If you changed a document, the link checks in the README and `docs/` still point to real files.
