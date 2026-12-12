# Menus, properties and tags

[Back to the technical reference](../TECHNICAL.md)

## Menus

The menu bar has File, Edit, Media, View, Controls, Playlist, Window and Help (`menus.rs`). Items that can't be used right now are greyed out, items that are on have a tick, and some open a second list. Escape closes an open menu before it closes the details panel or leaves full screen.

- **File:** open a file or folder, add a folder to the library, import and export stations, quit.
- **Edit:** select all, rename or delete the open playlist, tags and cover art, add a radio station, preferences.
- **Media:** open a file, folder or web address, open a disc or device (audio CD, DVD, Blu-ray disc, camera), recent files, add to a playlist, save the queue as a playlist, properties, tags and cover art, show in Explorer.
- **View:** library, now playing, video, mini player, full screen, show or hide the sidebar and the queue, output device, statistics.
- **Controls:** play, stop, previous, next, jumps of 10 seconds and 1 minute, go to a time, chapters, speed, A-B loop, repeat, shuffle, frame steps, volume and mute, audio and subtitle tracks, add a subtitle file, audio and subtitle delay.
- **Playlist:** new playlist, add to a playlist, import a playlist file, save the queue, play next, play later, clear the queue.
- **Window:** the title bar at the top has minimise, maximise and close buttons, and dragging it moves the window (double click maximises). Also mini player and full screen.
- **Help:** about.

A right click on the video picture opens a second menu at the pointer with playback, speed, chapters, audio, subtitles and picture lists, full screen, mini player, queue, statistics, properties and show in Explorer.

Show in Explorer asks the file manager (`org.freedesktop.FileManager1`) to select the file, and opens the folder with `xdg-open` when none answers.

## Notices and errors

Notices and errors are shown at the left of the status bar along the bottom of the window, never under the transport bar. While one is up, "Playing: …" moves to the right end of the status bar, and a long message wraps onto more lines. Each new message plays the `dialog-warning` sound, also one that comes while an engine problem stays shown in front of it, from the Lapin UX sound scheme (`lapin_ux_core::sound`), so no sound plays when the scheme is set to none or that event is silenced. The mini player has no status bar, so there only the sound plays, and the message is waiting in the full player: the next item starting doesn't clear it while the mini player is up. In full screen video a notice still shows over the picture.


## Small windows

Nothing opens between the transport bar and the page. A typed answer (an address, a path, a playlist name, a time), the "Add to playlist" chooser, Properties, Tags and cover art, and Statistics outside video each open in a small window of their own (`popup.rs`). Each has one fixed size (its minimum and maximum are the same) and can't be maximised or minimised: its title bar moves it, and its close button or Escape lets go of what it was for. On Windows they have the same rounded corners and soft shadow as the main window. Choosing New playlist... in the chooser swaps it for the window that asks for the name.

- **Typed answer:** the question, the field, then Cancel and OK. OK and Enter wait until something is typed.
- **Add to playlist:** each playlist is one line in a box that scrolls, with its name cut off with an ellipsis and its song count on the right. A click adds the waiting songs to it. New playlist... and Cancel sit at the bottom.
- **Properties and Tags and cover art** share one window with two tabs for the same item. The lines sit in a box on alternating bands, the label on the left and the value on one line. Properties ends with Edit tags... and Close. Tags and cover art is a fixed 680 by 600 window with the same layout as the approved prototype: in MP3, M4A and FLAC files the cover sits on the left at 170 pixels, with Change cover... and Remove cover under it (Keep it undoes Remove), and the fields sit on the right in two columns, each with its label above. Title and Album take a full row. A field that can't be saved is marked in red with the reason below it, and Save stays greyed out until every field is valid: a title is needed, a year starts with four digits, and a track or disc is a number, optionally with a total such as 3/12. The footer shows No changes, Unsaved changes or the problem. Tags and cover art ends with Cancel, which drops the edits and goes back to Properties, and Save, which goes back to Properties once the file is saved. The tags tab and Edit tags... are greyed out for a stream or a kind of file the editor can't write. If the file dialog can't open, a field for the picture's path appears.

Opening one leaves full screen so it stays in sight; the mini player stays as it is.

With songs selected, the selection bar is a footer at the bottom of the window, just above the status bar.

A single click on a track row highlights that row alone, and a double-click plays the list from that row. Dragging a row onto the queue adds it there. Each list that has several songs has a Select button in its header. Select mode starts with it, or with Ctrl-click, Shift-click or Edit > Select all. In select mode a row gets a check mark when chosen, a click toggles it, Shift-click takes the rows from the last pick to this one, and the selection footer shows. Done leaves select mode and clears the selection. Play next, Play later and Add to queue end select mode. A right click on a row opens the Track menu at the pointer for the selection. A right click on a row outside the selection selects only that row first. The menu has Play and Add to queue, and Add to favourites or Remove from favourites. Tags and cover art and Show in Explorer appear only for one local file, and Remove from playlist appears only when a playlist is open. The pointer's place is tracked across the whole window, so the menu opens beside it on every page.

A single click on a card highlights it. A double-click plays an album, a song card in Listen Now, or a station, and opens an artist, genre, year, composer or folder. Dragging a card onto the queue adds all of its songs. A right click on a card (an album, artist, genre, year, composer or folder) opens the Card menu for the songs behind it: Open, Play, Add to queue and Add to playlist. A right click on a song card in Listen Now opens the Track menu for that song. A right click on a station, in Radio or under Favourite stations in Listen Now, opens the Station menu: Play, Add or Remove from favourites, Edit station, Move up and Move down (only where the whole list is shown), and Delete station. On Made for You, a right click on Play the most played or Play this mix opens the Card menu for that list.

## Properties, statistics and tags

All three are in `info.rs`. They act on the one selected item, or on what's playing when nothing is selected.

- **Properties** lists the address or path, the tags, and what libmpv reports about the format and each stream (the same details ffprobe used to give). For a stream it lists what is already known, without opening the address a second time.
- **Statistics** shows format, codecs, size, frame rate, hardware decoding and bitrates from mpv. While a video picture is on screen they lie over its top corner, small and see-through, and the pointer goes through them to the picture. Otherwise they open in a small window of their own, which moves with the picture: it closes when the video page or full screen shows, and opens again when you leave it. Closing that window turns the statistics off.
- **Tags and cover art** edits title, artist, album, album artist, genre, composer, date, track and disc in MP3, M4A, FLAC, Ogg (`.ogg`, `.oga`) and Opus files. A cover (JPEG or PNG, up to 20 MB) can be set or removed in MP3, M4A and FLAC files.

Saving never writes into the original. `ffmpeg` copies the streams into a new file in the same folder, and it replaces the original only when the sound is identical, the tags read back as typed, the cover count is right and the original didn't change meanwhile. Read-only files, files with a second name (hard links) and Ogg files that hold a picture or video are refused. The library is scanned again after a save.

Limits: custom tag frames and extended file attributes may be dropped by a save, a picture file in the folder is still shown instead of the cover inside the file, and the names shown for the item that's playing change the next time it's played.


## Dialogs, tags and covers

- Open, Open folder, playlists and station import or export use the system file dialogs through the portal (`pick.rs`).
- Titles, artists, albums and the other tags above are read from the files inside the player with `lofty` (no helper program; four at a time). Formats `lofty` cannot read (Matroska, WebM, AVI) fall back to `ffprobe`, time-limited and cached in `tags.json` by path, size and modified time. Album pictures come from `cover`, `folder` or `front` images in the album folder, or from a picture inside the file read with `lofty`, scaled to 256 px with `image` and cached in `covers/`. A scan that was replaced by a newer one is ignored.



Delete: Move to Trash, in the Track menu and the selection footer, moves the selected files on this computer to the Trash (Trash/files, with a note in Trash/info, so they can be put back). A file on another drive goes to that drive's own Trash folder, as the desktop's trash spec sets out (`.Trash/<your id>` or `.Trash-<your id>` at the top of the drive). It asks first in the footer, and stations are never touched. The file is then gone from the library, playlists, favourites and the queue. Remove from playlist shows in the footer on an open playlist, and Remove from favourites on a selection that has favourites. Files are moved, never erased, and the Trash note's date is in UTC.
