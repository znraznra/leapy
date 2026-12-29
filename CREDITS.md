# Credits

Leapy is released under GPL-3.0-only. It uses these open-source projects.
Each project keeps its own licence.

| Component | Use | Licence | How it gets here | Source |
|---|---|---|---|---|
| mpv and FFmpeg | Playback engine (the player loads the `libmpv` library when it starts, to play music and radio and to show video; the tools of FFmpeg read file details and write tagged copies) | GPL-2.0-or-later / LGPL-2.1-or-later (as built by your distribution) | installed as dependencies | [mpv-player/mpv](https://github.com/mpv-player/mpv), [ffmpeg.org](https://ffmpeg.org) |
| libcosmic | Toolkit | MPL-2.0 | built into the program | [pop-os/libcosmic](https://github.com/pop-os/libcosmic) |
| iced | User interface library inside libcosmic | MIT | built into the program, with Lapin UX's patches | [pop-os/iced](https://github.com/pop-os/iced) |
| cryoglyph | Text renderer | MIT OR Apache-2.0 OR Zlib | built into the program, with Lapin UX's patch | [iced-rs/cryoglyph](https://github.com/iced-rs/cryoglyph) |
| smithay-clipboard | Clipboard, drag and drop | MIT | built into the program, with Lapin UX's patch | [pop-os/smithay-clipboard](https://github.com/pop-os/smithay-clipboard) |
| libmpv headers | Names and types that the libmpv loader of the player uses (`src/mpv_ffi.rs`) | ISC, as stated in mpv's header files | built into the program | [mpv-player/mpv](https://github.com/mpv-player/mpv) |
| libmpv-2.dll (Windows release only) | The mpv library. The player loads it at run time for music and video. The Windows release has it next to the program | GPL-3.0-or-later as built (mpv with its GPL parts, FFmpeg inside it with GPL version 3; see `packaging/windows/THIRD-PARTY-NOTICES.txt`) | shipped in the Windows bundle | [mpv-player/mpv](https://github.com/mpv-player/mpv) (version v0.42.0-269-gafd386480), [shinchiro/mpv-winbuild-cmake](https://github.com/shinchiro/mpv-winbuild-cmake) |
| FFmpeg (Windows release only) | `ffmpeg.exe` and `ffprobe.exe`. The player runs them to write tags, and to read files that its own tag reader cannot read | LGPL-3.0-or-later | shipped in the Windows bundle | [FFmpeg/FFmpeg](https://github.com/FFmpeg/FFmpeg) (n9.1-34-g0cad0744d7), [BtbN/FFmpeg-Builds](https://github.com/BtbN/FFmpeg-Builds) |
| Vulkan Loader (Windows release only) | Spare `vulkan-1.dll` for computers where the graphics driver installed none | Apache-2.0 | shipped in the Windows bundle | [KhronosGroup/Vulkan-Loader](https://github.com/KhronosGroup/Vulkan-Loader) (1.4.309.0) |
| lofty | Reads tags and lengths of audio files inside the player | MIT OR Apache-2.0 | built into the program | [crates.io](https://crates.io/crates/lofty) |
| COSMIC icons | Symbolic icons that the controls of the toolkit use | CC-BY-SA-4.0 | installed as a dependency (`cosmic-icon-theme`) | [pop-os/cosmic-icons](https://github.com/pop-os/cosmic-icons) |
| Music note glyph | Note inside the audio file icons | MIT (Kenan Gundogan, Fontsio) | drawn into the file icons, installed with the package | [svgrepo.com/svg/394295](https://www.svgrepo.com/svg/394295/music-note) |
| Closed-captions glyph (`cc-card`) | CC mark inside the subtitle file icons | Public domain (TableCheck) | drawn into the file icons, installed with the package | [svgrepo.com/svg/368256](https://www.svgrepo.com/svg/368256/cc-card) |
| Open Sans | Font bundled with the toolkit | Apache-2.0 (as stated in the bundled font files) | built into the program | [pop-os/libcosmic](https://github.com/pop-os/libcosmic) |
| Noto Sans Mono | Monospace font bundled with the toolkit | OFL-1.1 | built into the program | [pop-os/libcosmic](https://github.com/pop-os/libcosmic) |
| Lapin UX shared crates | Widgets and the crash log (`lapin-ux-ui`, `lapin-ux-core`) | GPL-3.0-only | built into the program | [znraznra/lapin-ux](https://github.com/znraznra/lapin-ux) |

`Cargo.lock` lists the other Rust crates with their exact versions.

**Radio station directory.** *Find stations* searches
[Radio Browser](https://www.radio-browser.info/), a community directory of
internet radio stations. Its homepage says that the data is public domain and
the software is GPL. Leapy ships no station list. It contacts the directory only
when you search or update. The stations own their names, logos and streams.

## Trademarks

Microsoft, Windows, Fluent and Selawik are trademarks of Microsoft. COSMIC is a
trademark of System76. Leapy is an independent open-source project. It is not
affiliated with, sponsored by or endorsed by Microsoft, System76 or any other
trademark owner. It ships no Microsoft logos, artwork or proprietary fonts.
