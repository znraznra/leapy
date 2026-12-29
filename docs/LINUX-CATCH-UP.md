# Linux catch-up

Written 2026-12-11 for the branch `windows-port-step1`. The branch includes `main` up to `aa1b5ae`. Delete this file when the Linux build has caught up.

The code of the player is shared. This branch therefore already gives Linux most of the work. What is left is to build it, test it and decide a few things. **Nobody has compiled or run any of it on Linux.**

## 1. Get the branch

```sh
git fetch origin
git switch windows-port-step1
```

## 2. What arrives with the branch

Behaviour:

- One click selects. A double-click plays a song, song card or station. It opens an album, artist, genre, year, composer or folder.
- You can drag any of those onto the queue. A label follows the pointer. The queue has a Clear button.
- When you start a track by choice, it always plays, even if playback was paused.
- Video:
  - A tap plays or pauses.
  - "Back to list" shows the lists while the video keeps playing.
  - The panels of the control bar open over their buttons.
  - The bar has new sliders and a darker backing.
- The choices in Settings are drop-down lists.
- The player watches the library folders. Files that you add or change show without a restart.
- The playing card shows album art. The player fetches the logo of a station when it plays.
- The name on the screen and in the desktop entries is Leapy, with the rabbit icon.
- When you quit, the process ends after two seconds, even if something still runs.

Under the hood:

- The player loads libmpv when it starts (`src/mpv_ffi.rs`). `libmpv2-sys` is gone.
- The player reads tags inside the player with `lofty`. `ffprobe` is the fallback. The version of the tag cache changed, so the first start reads every file again.
- The Properties panel reads through libmpv. The player scales covers with `image`.
- Engine messages go to `mpv.log` in the config folder of the player.
- New crates: `lofty`, `image` and `notify`. `Cargo.lock` changed with them.

## 3. Check on Linux

- [ ] `cd packaging/arch && makepkg -f` builds, and the tests pass.
- [ ] The installed player finds libmpv in `/usr/lib/leapy/lib`. The `PKGBUILD` still passes `-L` and `-rpath` for libmpv. Nothing links libmpv now, so you can remove these when the build works.
- [ ] Long titles, artists and albums end in an ellipsis, in rows and on cards.
- [ ] Info, Settings and other small windows still float at a fixed size. They are now marked resizable, with equal minimum and maximum sizes.
- [ ] The mini player switch works. To remember its position, the player needs window positions. Wayland does not give them to apps, so expect no effect there.
- [ ] Screen readers: the Windows build has none, so nobody checked the new controls. The drag label does not use `a11y::hidden`.
- [ ] Quitting still saves play positions and settings.
- [ ] Folder watching copes with a large library.

## 4. Where Linux is behind: video drawing

By default, Linux draws video on the processor. It uses the graphics card only with "Send video straight to the screen (experimental)", which is off. Windows now draws on a dedicated card by default.

`src/direct.rs` already draws on the card and reads the picture back for the window. But it waits for each read. On Windows, this wait was the bottleneck. These two changes took an Intel UHD 630 from about 30 to about 50 pictures a second at 1080p60:

- Read in the own pixel order of the card, into a pixel buffer.
- Collect the buffer when a fence says that it is ready (`start` and `finish` in `src/direct_windows.rs`).

Someone measured this on Windows only.

## 5. Windows only, nothing to port

- `windows/cosmic-shim`, with its ellipsis and wrapping card grid.
- The graphics card choice and its settings button.
- File types registration, Trash, Explorer, the single-instance lock, window edge resizing, the mini player animation, window corners and the taskbar icon.
- The self-contained bundle (FFmpeg, Visual C++ runtime, spare Vulkan loader). The Linux package depends on the libraries of the system instead.

## 6. Decide or tidy

- Decided 2026-12-12: the learned rule to build with iced applies to Linux too. Linux moves off libcosmic. The `PKGBUILD` and the shared-crate pins in `Cargo.toml` change with it. Wayland and screen-reader support are dropped. This is not started. The Windows iced shims (`windows/`) are the base to port from.
- Done: the alternative text of the icon in `README.md` now describes the rabbit.
