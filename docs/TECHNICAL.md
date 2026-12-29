# Technical reference

[Back to the README](../README.md) · [Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Work log](WORKLOG.md)

This page is an overview of how Leapy is built and what each part does. The details are in one file for each area under [`technical/`](technical/). This way, parallel changes do not collide.

| Area | What it covers |
|---|---|
| [Engine and video](technical/engine-and-video.md) | libmpv inside the player for music, radio, video in the window and the video fallback. The graphics card routes |
| [Library and music](technical/library-and-music.md) | Two views, music pages, playlists, how the library is built, favourites, output device, mini player |
| [Menus, properties and tags](technical/menus-and-info.md) | The menu bar, the small windows, statistics, tag and cover editing, file dialogs |
| [Radio](technical/radio.md) | Stations, the Radio Browser directory, retries, logos |
| [System integration](technical/system-integration.md) | MPRIS and media keys, sleep inhibitor, default player, coexistence with Lapin UX |
| [Settings](technical/settings.md) | Every page of the Settings screen and where its values are kept |
| [Testing status](technical/testing-status.md) | What is compiled and unit-tested, and what needs a real display |

The [roadmap](ROADMAP.md) lists the one open item (always on top).

## Privacy rule

Nothing leaves the computer until the user asks. Only these actions use the network:

- Play a station.
- Type a web address into Open, or drop a web link on the window.
- Search or update the station directory.
- Add or save a station that has a logo.

The player stores its data only in its own folder, `~/.config/dev.lapinux.Leapy`.

## Files the player writes

The player keeps all files in `~/.config/dev.lapinux.Leapy`. On Windows, the same files are in `%APPDATA%\dev.lapinux.Leapy`.

| File | Holds |
|---|---|
| `settings.json` | Every Settings value |
| `plays.json`, `played.json` | Play counts and the time each file was last played |
| `playlists.json` | Playlists |
| `favourites.json` | Favourite songs |
| `positions.json` | Places in long files |
| `tags.json` | Tag cache, keyed by path, size and modified time |
| `output-device` | Chosen audio output |
| `stations.json` | Radio stations |
| `logos/`, `covers/` | Station logos and album pictures |
| `mpv/` | The player's own mpv configuration folder |

## Build notes

- The package builds libmpv from the mpv 0.42.0 source, as a library only. It has no mpv program and no desktop entry. The package installs libmpv in `/usr/lib/leapy/lib`. The system `mpv` package is not necessary. It can be present or absent.
- `curl` is a package dependency. It is used for the radio directory and for logos.
- The player reads tags and lengths in-process with `lofty`. `ffprobe` is the fallback for formats that `lofty` cannot read. The Properties panel reads through libmpv. `ffmpeg` writes tags. The player scales covers in-process with `image`.
- Windows: the player loads `libmpv-2.dll` when it starts (`src/mpv_ffi.rs`). The build does not need mpv files. The release bundle is self-contained. It has these files:
  - `leapy.exe`, with the Visual C++ runtime built in (`.cargo/config.toml`).
  - `libmpv-2.dll`.
  - `ffmpeg.exe`, `ffprobe.exe` and their DLLs, from an LGPL shared build.
  - `fallback\vulkan-1.dll`. The player loads it only when the system has no Vulkan loader.
  - `THIRD-PARTY-NOTICES.txt`, with the licence texts from `packaging/windows/`.

  The player finds the bundled FFmpeg because Windows looks in the program folder before it looks in the PATH.
- Windows installer: `packaging/windows/build-msi.ps1 -Wix <folder of the WiX 3.14 binaries>` packs `dist/windows` into `dist/Leapy-<version>-x64.msi`. The installer puts Leapy in `Program Files\Leapy` for all users and adds a Start menu shortcut. A newer version replaces an older version. The installer is not code-signed. When you uninstall, the file types that you ticked in Settings stay (they are written for each user). The settings folder also stays.
- Windows: the player draws through `windows/cosmic-shim` on upstream iced. Upstream iced has no text ellipsis. The shim shortens one-line text itself (`windows/cosmic-shim/src/ellipsis.rs`; run `cargo test -p cosmic-shim`).
