# Linux catch-up

Written 2026-12-11 for the branch `windows-port-step1`, which includes `main` up
to `aa1b5ae`. Delete this file once the Linux build has caught up.

The player's code is shared, so this branch already gives Linux most of the work.
What is left is to build it, test it and decide a few things. **None of it has
been compiled or run on Linux.**

## 1. Get the branch

```sh
git fetch origin
git switch windows-port-step1
```

## 2. What arrives with the branch

Behaviour:

- One click selects. A double-click plays a song, song card or station, and opens
  an album, artist, genre, year, composer or folder.
- Any of those can be dragged onto the queue, with a label that follows the
  pointer. The queue has a Clear button.
- Starting a track by choice always plays it, even if playback was paused.
- Video: a tap plays or pauses, "Back to list" shows the lists while the video
  keeps playing, control bar panels open over their buttons, and the bar has new
  sliders and a darker backing.
- Settings choices are drop-down lists.
- Library folders are watched, so added and changed files show without a restart.
- The playing card shows album art, and a station's logo is fetched when it plays.
- The name on screen and in the desktop entries is Leapy, with the rabbit icon.
- Quitting ends the process after two seconds even if something is still running.

Under the hood:

- libmpv is loaded when the player starts (`src/mpv_ffi.rs`); `libmpv2-sys` is gone.
- Tags are read inside the player with `lofty`, with `ffprobe` as the fallback.
  The tag cache version changed, so the first start reads every file again.
- The Properties panel reads through libmpv. Covers are scaled with `image`.
- Engine messages go to `mpv.log` in the player's config folder.
- New crates: `lofty`, `image`, `notify`. `Cargo.lock` changed with them.

## 3. Check on Linux

- [ ] `cd packaging/arch && makepkg -f` builds and the tests pass.
- [ ] The installed player finds libmpv in `/usr/lib/leapy/lib`. The `PKGBUILD`
      still passes `-L` and `-rpath` for libmpv; nothing links it now, so these can
      be tidied once the build works.
- [ ] Long titles, artists and albums end in an ellipsis, in rows and on cards.
- [ ] Info, Settings and other small windows still float at a fixed size. They are
      now marked resizable, with equal minimum and maximum sizes.
- [ ] The mini player switch works. Remembering its position needs window
      positions, which Wayland does not give apps, so expect no effect there.
- [ ] Screen readers: the Windows build has none, so the new controls were never
      checked. The drag label is not hidden with `a11y::hidden`.
- [ ] Quitting still saves play positions and settings.
- [ ] Folder watching copes with a large library.

## 4. Where Linux is behind: drawing video

By default Linux draws video on the processor. It uses the graphics card only
with "Send video straight to the screen (experimental)", which is off. Windows
now draws on a dedicated card by default.

`src/direct.rs` already draws on the card and reads the picture back for the
window, but it waits for each read. On Windows that wait was the bottleneck.
Reading in the card's own pixel order into a pixel buffer, and collecting it when
a fence says it is ready (`start` and `finish` in `src/direct_windows.rs`), took
an Intel UHD 630 from about 30 to about 50 pictures a second at 1080p60. This was
measured on Windows only.

## 5. Windows only, nothing to port

- `windows/cosmic-shim`, including its ellipsis and wrapping card grid.
- The graphics card choice and its settings button.
- File types registration, Trash, Explorer, the single-instance lock, window edge
  resizing, the mini player animation, window corners and the taskbar icon.
- The self-contained bundle (FFmpeg, Visual C++ runtime, spare Vulkan loader).
  The Linux package depends on the system's libraries instead.

## 6. Decide or tidy

- Decided 2026-12-12: the learned rule to build with iced applies to Linux too.
  Linux moves off libcosmic, so the `PKGBUILD` and the shared-crate pins in
  `Cargo.toml` change with it, and Wayland and screen-reader support are dropped.
  Not started: the Windows iced shims (`windows/`) are the base to port from.
- Done: the icon's alternative text in `README.md` now describes the rabbit.
