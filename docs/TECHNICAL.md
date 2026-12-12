# Technical reference

[Back to the README](../README.md) · [Architecture](ARCHITECTURE.md) · [Roadmap](ROADMAP.md) · [Work log](WORKLOG.md)

This is the overview of how Leapy is built and what each part does. The detail is split into one file per area under [`technical/`](technical/), so parallel changes don't collide:

| Area | What it covers |
|---|---|
| [Engine and video](technical/engine-and-video.md) | libmpv inside the player for music, radio, video in the window and the video fallback, the graphics card routes |
| [Library and music](technical/library-and-music.md) | Two views, music pages, playlists, how the library is built, favourites, output device, mini player |
| [Menus, properties and tags](technical/menus-and-info.md) | The menu bar, the small windows, statistics, tag and cover editing, file dialogs |
| [Radio](technical/radio.md) | Stations, the Radio Browser directory, retries, logos |
| [System integration](technical/system-integration.md) | MPRIS and media keys, sleep inhibitor, default player, coexistence with Lapin UX |
| [Settings](technical/settings.md) | Every page of the Settings screen and where its values are kept |
| [Testing status](technical/testing-status.md) | What is compiled and unit-tested, and what still needs a real display |

The one open item (always on top) is in the [roadmap](ROADMAP.md).

## Privacy rule

Nothing leaves the computer until the user asks. Playing a station, typing a web address into Open or dropping a web link on the window, searching or updating the station directory, and adding or saving a station that has a logo are the only actions that reach the network. The player stores its data only in its own folder, `~/.config/dev.lapinux.Leapy`.

## Files the player writes

Everything is kept in `~/.config/dev.lapinux.Leapy`. On Windows the same files are kept in `%APPDATA%\dev.lapinux.Leapy`.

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

- The package builds libmpv from mpv 0.42.0 source as a library only (no mpv program, no desktop entry) and installs it in `/usr/lib/leapy/lib`. The system's `mpv` package is not needed, and it is not required to be absent.
- `curl` is a package dependency (radio directory and logos).
- Tags and lengths are read in-process with `lofty`; `ffprobe` is the fallback for formats `lofty` cannot read. The Properties panel is read with libmpv. `ffmpeg` writes tags (covers are scaled in-process with `image`).
- Windows: `libmpv-2.dll` is loaded when the player starts (`src/mpv_ffi.rs`), so building needs no mpv files. The release bundle is self-contained: `leapy.exe` (with the Visual C++ runtime built in, `.cargo/config.toml`), `libmpv-2.dll`, `ffmpeg.exe`, `ffprobe.exe` and their DLLs from an LGPL shared build, `fallback\vulkan-1.dll` (loaded only when the system has no Vulkan loader), and `THIRD-PARTY-NOTICES.txt` with the licence texts from `packaging/windows/`. The player finds the bundled FFmpeg because Windows looks in the program's own folder before the PATH.
- Windows installer: `packaging/windows/build-msi.ps1 -Wix <folder of the WiX 3.14 binaries>` packs `dist/windows` into `dist/Leapy-<version>-x64.msi`. It installs for all users into `Program Files\Leapy` with a Start menu shortcut, and a newer version replaces an older one. It is not code-signed. Uninstalling leaves the file types ticked in Settings (written per user) and the settings folder.
- Windows: the player draws through `windows/cosmic-shim` on upstream iced, which has no text ellipsis. The shim shortens one-line text itself (`windows/cosmic-shim/src/ellipsis.rs`; `cargo test -p cosmic-shim`).
