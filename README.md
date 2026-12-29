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
  <a href="#screenshots">Screenshots</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#features">Features</a> ·
  <a href="docs/TECHNICAL.md">Documentation</a> ·
  <a href="docs/ROADMAP.md">Roadmap</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

Leapy keeps your music library. It plays video in its own window. It also plays internet radio stations that you choose. The mpv engine plays the media. Leapy keeps its own mpv settings, so your own mpv setup does not change. Leapy lives in its own repository, so you can update it separately from Lapin UX. Lapin UX does not install Leapy for you.

> **Preview.** All the features below are built. Most of the remaining work is to test them on real hardware. The audio equaliser and gapless playback are built, but nobody has tested them with a real display and speakers. See the [roadmap](docs/ROADMAP.md) and the [testing status](docs/technical/testing-status.md).

## Features

- **Music library.** Listen Now, albums, artists, songs, genres, years, composers and folders. You also get favourites, playlists and search.
- **Video.** Video plays inside the window. It has chapters, audio and subtitle tracks, playback speed, A-B repeat and picture adjustments.
- **Radio.** Add your own stations, or find stations in the [Radio Browser](https://www.radio-browser.info/) directory. Leapy has no built-in station list.
- **The usual controls.** Leapy has a menu bar, media keys, a mini player and a choice of output device. It reads `.m3u` and `.pls` playlists.
- **File details.** You can edit tags and cover art. Leapy never writes into the original file.
- **Settings.** Pages cover playback, audio, video, subtitles, the library, the network, keyboard and mouse, and advanced options. Leapy follows the light or dark theme of the system.

### Private by default

Nothing leaves your computer until you ask for it. Leapy goes online only when you do one of these actions:

- Play a station.
- Open a web address.
- Search or update the station directory.
- Add or save a station that has a logo.

## Screenshots

These screenshots come from a headless session with a small demo library of generated tones and a test-pattern video. They do not show real media.

| | |
|---|---|
| <img src="docs/images/music-album-queue.png" alt="Leapy playing the song Parade from Demo Album. The song list is in the centre and the queue is on the right."> | <img src="docs/images/video-playback.png" alt="Leapy playing a test-pattern video inside its window, with the control bar over the picture."> |
| **Music.** An album page with the queue. | **Video.** Video plays inside the window. |
| <img src="docs/images/music-albums.png" alt="The Albums page of Leapy with one album card."> | <img src="docs/images/radio.png" alt="The Radio page of Leapy with the fields to search the station directory."> |
| **Albums.** Each album is a card. | **Radio.** Search the directory, or add your own station. |
| <img src="docs/images/settings-audio.png" alt="The Audio page of Settings, with sound output, speakers and the equaliser."> | |
| **Settings.** The Audio page has the equaliser. | |

## Quick start

You need Arch Linux or an Arch-based distribution. Prebuilt packages are not available yet. Build the package yourself:

```sh
git clone https://github.com/znraznra/Leapy.git
cd Leapy/packaging/arch
makepkg -si
```

`makepkg -s` installs the packages that the build and the player need.

- **Do you use an older Lapin UX?** Older builds of Lapin UX include the player. Update Lapin UX first, because its new build does not include the player. Then install this package.
- **Did you install it as `lapin-media-player`?** Answer yes when pacman asks to remove that package. Your settings, playlists and stations move to the new name the first time Leapy starts.
- **Do you want to remove it?** Run `sudo pacman -R leapy`. Your settings stay in `~/.config/dev.lapinux.Leapy`.
- **Does something not work?** The [test checklist](TESTING.md) tells you what to check. Then [open an issue](https://github.com/znraznra/Leapy/issues/new/choose).

## Keyboard shortcuts

These keys work while a video shows. You can change each key in Settings, on the Keyboard and mouse page. The Escape key always leaves full screen.

| Key | Action |
|---|---|
| Space | Play or pause |
| Left / Right | Go back or forward 10 seconds |
| Up / Down | Increase or decrease the volume |
| M | Mute |
| F | Full screen |
| N / P | Next / previous |
| S | Take a screenshot |
| [ / ] | Slower / faster |
| Backspace | Normal speed |
| V | Next subtitle track |

## Build for development

```sh
cargo build
cargo test
```

A plain `cargo build` uses the libraries as published. The package build also applies the Lapin UX patches (screen readers, text contrast, drag and drop) in a private cargo home. To test the patches, use `makepkg`.

The title bar label, the slider widgets and the crash log come from the `lapin-ux-ui` and `lapin-ux-core` crates in Lapin UX. `Cargo.toml` pins both crates to one commit. The patches come from that same commit, so the two revisions always change together.

## Documentation

| | |
|---|---|
| [Technical reference](docs/TECHNICAL.md) | How the player is built. One file for each area is in [`docs/technical/`](docs/technical/) |
| [Architecture](docs/ARCHITECTURE.md) | The two engines, the shared event type and who owns the playback state |
| [Roadmap](docs/ROADMAP.md) | What is not built yet, and what needs a real display to test |
| [Work log](docs/WORKLOG.md) | The days that people worked on the player, from the commit history |
| [Testing](TESTING.md) | How to check a change before you open a pull request |
| [Credits](CREDITS.md) | Third-party parts and trademarks |

## Get involved

- **Help:** read [CONTRIBUTING.md](CONTRIBUTING.md) before you open a pull request. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).
- **Ask:** use the [issue templates](https://github.com/znraznra/Leapy/issues/new/choose) for bug reports and feature requests.
- **Security:** report problems in private, as [SECURITY.md](SECURITY.md) describes.

## License

Copyright © 2026 Znra. Leapy is released under GPL-3.0-only, the same licence as the Lapin UX crates it uses. The full text is in [LICENSE](LICENSE). Third-party parts keep their own licences. [CREDITS.md](CREDITS.md) lists them, with the trademark notices.

Leapy is an independent project. It is not affiliated with or endorsed by Microsoft. It ships no Microsoft logos, artwork or proprietary fonts.
