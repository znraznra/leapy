# System integration

[Back to the technical reference](../TECHNICAL.md)

## Media keys, MPRIS and sleep

`mpris.rs` serves `org.mpris.MediaPlayer2` and `.Player` on the session bus. The name on the bus is `org.mpris.MediaPlayer2.dev.lapinux.Leapy`. Media keys, the media controls of the desktop and `playerctl` can do these actions: play, pause, skip, stop, seek and raise the window.

The app publishes its state through a `watch` channel. Commands come back as messages. Because of this, the window stays the only owner of playback.

While something plays, the player holds a logind `idle:sleep` inhibitor. The player drops the inhibitor when you pause or stop. The screen therefore does not lock or sleep during a song.

If there is no session bus, the player works as before. It only writes a warning to the log.

## One window

The player runs as one instance. It starts through `run_single_instance` of libcosmic. This function asks the session bus for the app ID `dev.lapinux.Leapy`.

If another copy already holds that name, a second launch does not open a window. Instead, it does these steps:

1. It makes the paths of the files that it received absolute. The running copy has its own folder.
2. It sends the files to the running copy.
3. It exits.

The running window comes to the front. The files play as if you dropped them on the window. A second launch with no files only brings the window to the front.

If there is no session bus, or if `COSMIC_SINGLE_INSTANCE=0` is in the environment, every launch opens its own window as before.

## Default player

This package ships `/usr/share/applications/mimeapps.list`. This is the shared defaults file that every desktop reads. It names this player for the audio and video types that you tick in Settings > File types.

This file has the lowest priority. The own `~/.config/mimeapps.list` of the user still wins over it for any type that it lists. For this reason, Apply also sets the ticked types in the file of the user.

The desktop entry of the player lists every audio and video type in the shared MIME database, plus the shipped defaults. A ticked type therefore always resolves to this player.

When you select Apply in File types:

- **The shared file.** Apply writes the ticked types to the real file. The symlink keeps pointing at it.
  - The file is in a system folder. Apply therefore asks for an administrator password through `pkexec`. `pkexec` runs a fixed `/bin/sh` script that writes the new file in place.
  - If the file already says what is ticked, Apply does not ask for a password.
  - If you cancel the request, or the system refuses it, nothing changes.
- **The files of the user.** Apply sets each ticked type to this player in the own `~/.config/mimeapps.list` of the user. It also sets them in `lapinux:cosmic-mimeapps.list` of COSMIC when that file exists, because the file manager of COSMIC reads it first.
  - Only the ticked types change. Apply does not ask for a password.
  - Apply does not change unticked types.
  - These files are in the home folder of the user, so they need no `items()` entry. When you remove the package, only the shared file is removed.

## Upgrade from the old name

The old package was `lapin-media-player`, with the app ID `dev.lapinux.MediaPlayer`.

- `leapy` replaces the old package and conflicts with it, so pacman removes the old package. If File types had changed the shared `mimeapps.list`, pacman keeps it as `.pacsave`. Then `leapy.install` brings it back with the new desktop ID.
- The package installs a hidden `dev.lapinux.MediaPlayer.desktop`. Defaults that you saved under the old ID therefore still open the player.
- At startup, the player renames `~/.config/dev.lapinux.MediaPlayer` to `dev.lapinux.Leapy` if the new folder does not exist yet. It never touches an existing new folder.

## File icons

The package installs a file icon for each audio, video and subtitle MIME type that it knows. The icons are in `/usr/share/icons/hicolor/scalable/mimetypes/`.

- The file name is the MIME type with `/` replaced by `-`. For example, `audio/mpeg` is `audio-mpeg.svg`. Desktops look up file icons in this way. A file therefore shows the icon of its type, also when this player is not the default for it.
- Each icon has one extension of its type as a label, for example `MP3` or `MKV`. Extensions that share a MIME type, such as `.mp4` and `.m4v`, share its icon.
- The package also installs subtitle icons (`text-x-ssa.svg` and the others). File types does not offer subtitle types yet. The subtitle icons show for those files only after it does.
- The source SVGs are in `data/icons/hicolor/scalable/mimetypes/`.
- Icon themes that have their own icon for a type take precedence over these files.
