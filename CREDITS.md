# Credits

Leapy is released under GPL-3.0-only. It builds on these open-source
projects, each under its own licence.

| Component | Use | Licence | How it gets here | Source |
|---|---|---|---|---|
| mpv and FFmpeg | Playback engine (the system `mpv` package: it runs as a separate program for music and radio, and the player loads its `libmpv` library when it starts, to play music and show video; FFmpeg's tools read file details and write tagged copies) | GPL-2.0-or-later / LGPL-2.1-or-later (as built by your distribution) | installed as dependencies | [mpv-player/mpv](https://github.com/mpv-player/mpv), [ffmpeg.org](https://ffmpeg.org) |
| iced | User interface toolkit (version 0.14). The stand-in crates in `windows/` give the player the API it was written against | MIT | built into the program | [iced-rs/iced](https://github.com/iced-rs/iced) |
| rfd | File dialogs (the desktop portal on Linux) | MIT | built into the program | [PolyMeilex/rfd](https://github.com/PolyMeilex/rfd) |
| libmpv headers | Names and types the player's libmpv loader uses (`src/mpv_ffi.rs`) | ISC, as stated in mpv's header files | built into the program | [mpv-player/mpv](https://github.com/mpv-player/mpv) |
| libmpv-2.dll (Windows release only) | The mpv library, loaded at run time for music and video; the Windows release ships it next to the program | GPL-3.0-or-later as built (mpv with its GPL parts, FFmpeg inside it with GPL version 3; see `packaging/windows/THIRD-PARTY-NOTICES.txt`) | shipped in the Windows bundle | [mpv-player/mpv](https://github.com/mpv-player/mpv) (version v0.42.0-269-gafd386480), [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake) |
| FFmpeg (Windows release only) | `ffmpeg.exe` and `ffprobe.exe`, run to write tags and to read files the player's tag reader cannot | LGPL-3.0-or-later | shipped in the Windows bundle | [FFmpeg/FFmpeg](https://github.com/FFmpeg/FFmpeg) (n9.1-34-g0cad0744d7), [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) |
| Vulkan Loader (Windows release only) | Spare `vulkan-1.dll` for computers whose graphics driver installed none | Apache-2.0 | shipped in the Windows bundle | [KhronosGroup/Vulkan-Loader](https://github.com/KhronosGroup/Vulkan-Loader) (1.4.309.0) |
| lofty | Reads tags and lengths of audio files inside the player | MIT OR Apache-2.0 | built into the program | [crates.io](https://crates.io/crates/lofty) |
| Music note glyph | Note inside the audio file icons | MIT (Kenan Gundogan, Fontsio) | drawn into the file icons, installed with the package | [svgrepo.com/svg/394295](https://www.svgrepo.com/svg/394295/music-note) |
| Closed-captions glyph (`cc-card`) | CC mark inside the subtitle file icons | Public domain (TableCheck) | drawn into the file icons, installed with the package | [svgrepo.com/svg/368256](https://www.svgrepo.com/svg/368256/cc-card) |

The other Rust crates are listed, with exact versions, in `Cargo.lock`.

**Radio station directory.** *Find stations* searches
[Radio Browser](https://www.radio-browser.info/), a community directory of
internet radio stations. Its homepage states that the data is public domain and
the software GPL. No station list is shipped, and the directory is contacted only
when you search or update. Station names, logos and streams belong to the
stations.

## Trademarks

Microsoft, Windows, Fluent and Selawik are trademarks of Microsoft. COSMIC is a
trademark of System76. Leapy is an independent open-source project
and is not affiliated with, sponsored or endorsed by Microsoft, System76 or any
other trademark owner. It ships no Microsoft logos, artwork or proprietary fonts.
