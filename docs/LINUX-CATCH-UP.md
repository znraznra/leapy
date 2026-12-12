# Linux on iced

Written 2026-12-12 on the branch `linux-iced-port`. On 2026-12-13 it was checked
on a Lapin UX (Wayland) desktop; only X11 is still untested. Delete this file once
that is done.

## What changed

Linux now uses iced 0.14 like the Windows build (see the exception in `CLAUDE.md`).

- `Cargo.toml` no longer names libcosmic, `lapin-ux-core`, `lapin-ux-ui` or the
  Wayland crates. The three stand-in crates in `windows/` serve both systems.
- `packaging/arch/PKGBUILD` takes nothing from Lapin UX and applies no patches.
  libmpv is no longer linked; the player loads it (`src/mpv_ffi.rs`).
- One copy runs through a socket in `$XDG_RUNTIME_DIR` (`src/handover_unix.rs`).
  A second launch hands its files to the first.
- Window edges are grips that start the window system's resize. File dialogs go
  through the desktop portal. The popups use the rabbit icon too; the SVG in
  `data/icons` is the source of the Windows icon, so both already match.

## Dropped

- Screen readers, on purpose.
- The Wayland video route (`src/direct.rs`) and its "Send video straight to the
  screen" switch, on purpose. Video is drawn by mpv's own renderer.
- Accepted on 2026-12-13: the crash report file and sound cues (they came from
  `lapin-ux-core`), and COSMIC's accent colour and tiling flag.

## Check on Linux

Done on a Lapin UX (Wayland) desktop on 2026-12-13: the package builds and its
tests pass; the window, its icon and edge resizing; the mini player switch both
ways; single instance and opening files in the running copy; file dialogs; the
About window; video; the theme following light and dark.

- [ ] The same on an X11 session.

## Left to do

- The icon's alternative text in `README.md` still describes the old film strip.
- The stand-in crates keep the folder name `windows/`.
