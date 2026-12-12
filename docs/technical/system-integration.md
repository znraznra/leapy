# System integration

[Back to the technical reference](../TECHNICAL.md)

## Media keys, MPRIS and sleep

`mpris.rs` serves `org.mpris.MediaPlayer2` and `.Player` on the session bus as `org.mpris.MediaPlayer2.dev.lapinux.Leapy`. Media keys, the desktop's media controls and `playerctl` can play, pause, skip, stop, seek and raise the window. App state is published through a `watch` channel and commands return as messages, so the window stays the only owner of playback. While something plays the player holds a logind `idle:sleep` inhibitor (dropped on pause or stop), so the screen does not lock or sleep mid-song. With no session bus the player works as before and only logs a warning.

## One window

The player runs as one instance. It holds a Unix socket in the person's runtime folder (`$XDG_RUNTIME_DIR/dev.lapinux.Leapy.sock`, `src/handover_unix.rs`). If another copy already answers on it, a second launch does not open a window: it sends that copy the files it was given and exits. A socket left behind by a copy that crashed is replaced. The running window is asked to come to the front (a desktop may only flash it), and the files play as if they had been dropped on it. Files picked together arrive from one launch each, so those that come within 2 seconds of one another join the queue instead of replacing it. A second launch with no files only raises the window. Without `XDG_RUNTIME_DIR`, every launch opens its own window.


## Default player

This package ships `/usr/share/applications/mimeapps.list`, the shared defaults file that every desktop reads, which names this player for the audio and video types ticked in Settings > File types. It is the lowest-priority source: the person's own `~/.config/mimeapps.list` still wins over it for any type it lists, so Apply also sets the ticked types there.

The player's desktop entry lists every audio and video type in the shared MIME database, plus the shipped defaults, so a ticked type always resolves to this player. Apply in File types writes the ticked types to the real file, and the symlink keeps pointing at it. That file is in a system folder, so Apply asks for an administrator password through `pkexec`, which runs a fixed `/bin/sh` script that writes the new file in place. If the file already says what is ticked, nothing is asked for. A cancelled or refused request changes nothing. Apply also sets each ticked type to this player in the user's own `~/.config/mimeapps.list`, and in COSMIC's `lapinux:cosmic-mimeapps.list` when that file exists, since COSMIC's file manager reads it first. Only the ticked types change, and nothing is asked for. Unticked types are left as they are. Those files are in the user's home folder, so this needs no `items()` entry; removing the package removes only the shared file.

## Upgrading from the old name

The package was `lapin-media-player` with the app ID `dev.lapinux.MediaPlayer`.

- `leapy` replaces and conflicts with the old package, so pacman removes it. If File types had changed the shared `mimeapps.list`, pacman keeps it as `.pacsave` and `leapy.install` brings it back with the new desktop ID.
- A hidden `dev.lapinux.MediaPlayer.desktop` is installed, so defaults saved under the old ID still open the player.
- At startup, `~/.config/dev.lapinux.MediaPlayer` is renamed to `dev.lapinux.Leapy` if the new folder does not exist yet. An existing new folder is never touched.

## File icons

The package installs a file icon for each audio, video and subtitle MIME type it knows, in `/usr/share/icons/hicolor/scalable/mimetypes/`. The file is named after the MIME type with `/` replaced by `-` (`audio/mpeg` is `audio-mpeg.svg`), which is how desktops look up file icons, so a file shows the icon for its type whether or not this player is the default for it. Each icon carries one extension of its type as its label, such as `MP3` or `MKV`; extensions that share a MIME type, such as `.mp4` and `.m4v`, share its icon. Subtitle icons (`text-x-ssa.svg` and the rest) are installed too, but File types does not yet offer subtitle types, so they show for those files only once it does. The source SVGs are in `data/icons/hicolor/scalable/mimetypes/`. Icon themes that have their own icon for a type take precedence over these files.


## Windows file types

On Windows, Apply in File types registers the player with Windows for the ticked types. It writes one ProgID per type under the person's `HKEY_CURRENT_USER\Software\Classes` (its command and its icon), adds the player to each ticked ending's `OpenWithProgids`, and lists the player under `HKEY_CURRENT_USER\Software\RegisteredApplications` so it appears in Settings > Apps > Default apps. Unticked types are removed again. The icons are written to `%LOCALAPPDATA%\leapy\icons`. Windows keeps the final choice of default app and lets no program set it, so Apply then opens the player's own page there (`ms-settings:defaultapps?registeredAppUser=dev.lapinux.Leapy`), where the person picks the player for each type, and the page in the player says so. The icons are made from the Linux set by `packaging/windows/make-file-icons.sh`.

## Windows: one copy

Only one copy runs, held by the named mutex `Local\dev.lapinux.Leapy`. A second launch passes its files and addresses to the first over a named pipe for that sign-in session (`src/handover_windows.rs`) and ends; the first plays them and comes to the front. Files picked together arrive from one launch each, so those that come within 2 seconds of one another join the queue instead of replacing it. A launch with no files only brings the window forward.

## App icon

The program's icon is the rabbit in `data/icons/hicolor/scalable/apps/dev.lapinux.Leapy.svg`. On Windows, `build.rs` embeds it in the exe from `windows/app/rabbit.ico`, and the main window and the popups set `windows/app/rabbit-256.rgba` as their window icon, so the taskbar shows it while the player runs. Both files are rendered from that SVG (256 by 256 pixels); regenerate them when the icon changes.

## Coexistence

The player writes only its own `dev.lapinux.Leapy` folder, plus the File types defaults described above, which are the only changes it makes to the person's `mimeapps.list` files. On Windows it also writes the registry keys listed under "Windows file types". Nothing is added to `items()` in Lapin UX's `tools/lapin-ux-uninstall`. It replaces no COSMIC package, so nothing goes in `LAPIN_PKGS` or `STOCK` there. Uninstalling never deletes the library data folder.


