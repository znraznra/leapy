<p align="center">
  <img src="data/icons/hicolor/scalable/apps/dev.lapinux.Leapy.svg" alt="Leapy icon: a cyan-to-blue rabbit on a dark indigo rounded square" width="128" height="128">
</p>

<h1 align="center">Leapy</h1>

<p align="center">
  <b>Music and video that play offline, with internet radio when you ask for it.</b><br>
  The media player of <a href="https://github.com/znraznra/lapin-ux">Lapin UX</a>, a desktop you already know how to use.
</p>

<p align="center">
  <a href="LICENSE"><img alt="License: GPL-3.0" src="https://img.shields.io/badge/license-GPL--3.0-blue"></a>
  <img alt="Status: preview" src="https://img.shields.io/badge/status-preview-orange">
  <img alt="Built with Rust" src="https://img.shields.io/badge/built%20with-Rust-b7410e">
  <img alt="Engine: mpv" src="https://img.shields.io/badge/engine-mpv-6a3d9a">
  <img alt="Platform: Arch Linux" src="https://img.shields.io/badge/platform-Arch%20Linux-1793d1">
  <a href="https://raw.githubusercontent.com/znraznra/Leapy/badges/coderabbit.json" title="The number of CodeRabbit reviews, as text"><img alt="Reviewed by CodeRabbit. The link opens the current number of reviews as text." src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fznraznra%2FLeapy%2Fbadges%2Fcoderabbit.json"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="docs/TECHNICAL.md">Documentation</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

Leapy keeps your music library, plays video inside its own window and tunes in to internet radio stations you choose. The mpv engine does the playing, and the player keeps its own mpv settings, so your own mpv setup stays as it is. It lives in its own repository so it can be updated apart from the rest of Lapin UX, and Lapin UX does not install it for you.

> **Preview.** Everything listed below is built. Most of the work left is checking it on real hardware: the audio equaliser and gapless playback are built and wait for a test with a real display and speakers. See the [roadmap](docs/ROADMAP.md) and the [testing status](docs/technical/testing-status.md).

## Features

- **Music library.** Listen Now, albums, artists, songs, genres, years, composers and folders, plus favourites, playlists and search.
- **Video.** Plays inside the window, with chapters, audio and subtitle tracks, playback speed, A-B repeat and picture adjustments.
- **Radio.** Add your own stations, or find some in the [Radio Browser](https://www.radio-browser.info/) directory. No station list is built in.
- **The usual controls.** A menu bar, media keys, a mini player, a choice of output device, and `.m3u` and `.pls` playlists.
- **File details.** Tags and cover art can be edited without the player ever writing into the original file.
- **Settings** for playback, audio, video, subtitles, the library, the network, keyboard and mouse, and advanced options. The player follows the system's light or dark theme.

### Private by default

Nothing leaves your computer until you ask for it. The player goes online only when you play a station, open a web address, search or update from the station directory, or add or save a station that has a logo.

## Quick start

You need Arch Linux or an Arch-based distribution. Prebuilt packages aren't published yet, so build the package yourself:

```sh
git clone https://github.com/znraznra/Leapy.git
cd Leapy/packaging/arch
makepkg -si
```

`makepkg -s` installs what the build and the player need.

- **Coming from an older Lapin UX?** Builds of Lapin UX from before the player moved here include it. Update Lapin UX first, since its new build leaves the player out, and then install this package.
- **Installed it as `lapin-media-player`?** Answer yes when pacman asks to remove that package. Your settings, playlists and stations move over the first time Leapy starts.
- **Want it gone?** Run `sudo pacman -R leapy`. Your settings stay in `~/.config/dev.lapinux.Leapy`.
- **Something broke?** The [test checklist](TESTING.md) says what to check, then [open an issue](https://github.com/znraznra/Leapy/issues/new/choose).

## Keyboard shortcuts

These keys work while a video is shown. Each one can be changed in Settings, on the Keyboard and mouse page. Escape always leaves full screen.

| Key | What happens |
|---|---|
| Space | Play or pause |
| Left / Right | Back or forward 10 seconds |
| Up / Down | Volume up or down |
| M | Mute |
| F | Full screen |
| N / P | Next / previous |
| S | Take a screenshot |
| [ / ] | Slower / faster |
| Backspace | Normal speed |
| V | Next subtitle track |

## Building for development

```sh
cargo build
cargo test
```

A plain `cargo build` uses the libraries as published. The package build also applies Lapin UX's patches (screen readers, text contrast, drag and drop) inside a private cargo home, so test those through `makepkg`.

The title bar label, the slider widgets and the crash log come from the `lapin-ux-ui` and `lapin-ux-core` crates in Lapin UX. `Cargo.toml` pins both to one commit and the patches come from that same commit, so the two revisions always move together.

## Documentation

| | |
|---|---|
| [Technical reference](docs/TECHNICAL.md) | How the player is built, with one file per area under [`docs/technical/`](docs/technical/) |
| [Architecture](docs/ARCHITECTURE.md) | The two engines, the shared event type, and who owns playback state |
| [Roadmap](docs/ROADMAP.md) | What is still to build, and what needs a real display to test |
| [Work log](docs/WORKLOG.md) | The days the player was worked on, from the commit history |
| [Testing](TESTING.md) | How to check a change before a pull request |
| [Credits](CREDITS.md) | Third-party parts and trademarks |

## Get involved

- **Help:** read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request, and follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- **Ask:** use the [issue templates](https://github.com/znraznra/Leapy/issues/new/choose) for bugs and feature requests.
- **Security:** please report problems privately, as described in [SECURITY.md](SECURITY.md).

## License

Copyright © 2026 Znra. Leapy is released under GPL-3.0-only, the same licence as the Lapin UX crates it builds on. The full text is in [LICENSE](LICENSE). Third-party parts keep their own licences. [CREDITS.md](CREDITS.md) lists them, along with the trademark notices.

Leapy is an independent project, not affiliated with or endorsed by Microsoft. It ships no Microsoft logos, artwork or proprietary fonts.
