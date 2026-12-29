# Menus, properties and tags

[Back to the technical reference](../TECHNICAL.md)

## Menus

The menu bar has File, Edit, Media, View, Controls, Playlist, Window and Help (`menus.rs`). Items that you cannot use now are grey. Items that are on have a tick. Some items open a second list. Escape closes an open menu before it closes the details panel or leaves full screen.

- **File:** open a file or folder, add a folder to the library, import and export stations, quit.
- **Edit:** select all, rename or delete the open playlist, tags and cover art, add a radio station, preferences.
- **Media:** open a file, folder or web address, open a disc or device (audio CD, DVD, Blu-ray disc, camera), recent files, add to a playlist, save the queue as a playlist, properties, tags and cover art, show in Explorer.
- **View:** library, now playing, video, mini player, full screen, show or hide the sidebar and the queue, output device, statistics.
- **Controls:** play, stop, previous, next, jumps of 10 seconds and 1 minute, go to a time, chapters, speed, A-B loop, repeat, shuffle, frame steps, volume and mute, audio and subtitle tracks, add a subtitle file, audio and subtitle delay.
- **Playlist:** new playlist, add to a playlist, import a playlist file, save the queue, play next, play later, clear the queue.
- **Window:** the title bar at the top has the minimise, maximise and close buttons. Drag the title bar to move the window. A double click maximises the window. The menu also has the mini player and full screen.
- **Help:** about.

A right click on the video picture opens a second menu at the pointer. It has these items: playback, speed, chapters, audio, subtitles and picture lists, full screen, mini player, queue, statistics, properties and show in Explorer.

"Show in Explorer" asks the file manager (`org.freedesktop.FileManager1`) to select the file. If no file manager answers, the player opens the folder with `xdg-open`.

## Notices and errors

Notices and errors show at the left of the status bar along the bottom of the window. They never show under the transport bar.

- While a notice is up, "Playing: …" moves to the right end of the status bar. A long message wraps onto more lines.
- Each new message plays the `dialog-warning` sound from the Lapin UX sound scheme (`lapin_ux_core::sound`). This also applies to a message that comes while an engine problem stays shown in front of it. No sound plays when the scheme is set to none or when that event is silenced.
- The mini player has no status bar. There, only the sound plays. The message waits in the full player. The start of the next item does not clear it while the mini player is up.
- In full-screen video, a notice still shows over the picture.

## Small windows

Nothing opens between the transport bar and the page. These items each open in a small window of their own (`popup.rs`):

- A typed answer (an address, a path, a playlist name or a time).
- The "Add to playlist" chooser.
- Properties.
- Tags and cover art.
- Statistics outside video.

Each window has one fixed size. Its minimum and maximum are the same. You cannot maximise or minimise it. Its title bar moves it. Its close button or Escape lets go of what it was for. On Windows, the windows have the same rounded corners and soft shadow as the main window. If you choose New playlist... in the chooser, the chooser changes to the window that asks for the name.

- **Typed answer.** The window has the question, the field, and then Cancel and OK. OK and Enter wait until you type something.
- **Add to playlist.** Each playlist is one line in a box that scrolls. The name is cut off with an ellipsis. The song count is on the right. A click adds the waiting songs to the playlist. New playlist... and Cancel are at the bottom.
- **Properties and Tags and cover art.** These two share one window. It has two tabs for the same item.
  - The lines are in a box on alternating bands. The label is on the left. The value is on one line.
  - Properties ends with Edit tags... and Close.
  - Tags and cover art is a fixed window of 680 by 600. It has the same layout as the approved prototype.
    - In MP3, M4A and FLAC files, the cover is on the left, at 170 pixels. Change cover... and Remove cover are under it. "Keep it" undoes Remove.
    - The fields are on the right, in two columns. Each field has its label above it. Title and Album take a full row.
    - A field that cannot be saved is red. The reason is below it. Save stays grey until every field is valid. A title is necessary. A year starts with four digits. A track or disc is a number, with a total if you want, such as 3/12.
    - The footer shows No changes, Unsaved changes or the problem.
    - Tags and cover art ends with Cancel and Save. Cancel drops the edits and goes back to Properties. Save goes back to Properties after the file is saved.
    - The tags tab and Edit tags... are grey for a stream, or for a kind of file that the editor cannot write.
    - If the file dialog cannot open, a field for the path of the picture appears.

When one of these windows opens, the player leaves full screen so that you can see it. The mini player stays as it is.

When songs are selected, the selection bar is a footer at the bottom of the window, just above the status bar.

### Select and menus on rows

- A single click on a track row highlights that row only. A double-click plays the list from that row. If you drag a row onto the queue, the player adds it there.
- Each list that has several songs has a Select button in its header.
  - Select mode starts with that button, with Ctrl-click, with Shift-click or with Edit > Select all.
  - In select mode, a row gets a check mark when you choose it. A click toggles the row. Shift-click takes the rows from the last pick to this row. The selection footer shows.
  - Done leaves select mode and clears the selection. Play next, Play later and Add to queue end select mode.
- A right click on a row opens the Track menu at the pointer for the selection. If the row is outside the selection, the player first selects only that row.
  - The menu has Play, Add to queue, and Add to favourites or Remove from favourites.
  - Tags and cover art and Show in Explorer appear only for one local file.
  - Remove from playlist appears only when a playlist is open.
  - The player tracks the place of the pointer across the whole window. The menu therefore opens beside the pointer on every page.

### Cards

- A single click on a card highlights it.
- A double-click plays an album, a song card in Listen Now, or a station. A double-click opens an artist, genre, year, composer or folder.
- If you drag a card onto the queue, the player adds all its songs.
- A right click on a card (an album, artist, genre, year, composer or folder) opens the Card menu for the songs behind it. The menu has Open, Play, Add to queue and Add to playlist.
- A right click on a song card in Listen Now opens the Track menu for that song.
- A right click on a station, in Radio or under Favourite stations in Listen Now, opens the Station menu. The menu has Play, Add to favourites or Remove from favourites, Edit station, Move up and Move down (only where the whole list shows), and Delete station.
- On Made for You, a right click on Play the most played or Play this mix opens the Card menu for that list.

## Properties, statistics and tags

All three are in `info.rs`. They act on the one selected item. If nothing is selected, they act on what plays.

- **Properties** lists the address or path, the tags, and what libmpv reports about the format and each stream. This is the same detail that ffprobe gave before. For a stream, Properties lists what the player already knows. It does not open the address a second time.
- **Statistics** shows format, codecs, size, frame rate, hardware decoding and bitrates from mpv.
  - While a video picture is on the screen, the statistics lie over its top corner. They are small and see-through. The pointer goes through them to the picture.
  - At other times, they open in a small window of their own. This window moves with the picture. It closes when the video page or full screen shows, and opens again when you leave it.
  - When you close that window, the statistics turn off.
- **Tags and cover art** edits title, artist, album, album artist, genre, composer, date, track and disc in MP3, M4A, FLAC, Ogg (`.ogg`, `.oga`) and Opus files. You can set or remove a cover (JPEG or PNG, up to 20 MB) in MP3, M4A and FLAC files.

Saving never writes into the original file. `ffmpeg` copies the streams into a new file in the same folder. The player replaces the original only when all of these are true:

- The sound is identical.
- The tags read back as you typed them.
- The cover count is right.
- The original did not change in the meantime.

The player refuses read-only files, files with a second name (hard links), and Ogg files that hold a picture or video. The player scans the library again after a save.

Limits:

- A save can drop custom tag frames and extended file attributes.
- A picture file in the folder still shows instead of the cover inside the file.
- The names shown for the item that plays change the next time it plays.

## Dialogs, tags and covers

- Open, Open folder, playlists and station import or export use the system file dialogs through the portal (`pick.rs`).
- The player reads titles, artists, albums and the other tags above from the files with `lofty`. It does not use a helper program. It reads four files at a time.
  - Formats that `lofty` cannot read (Matroska, WebM, AVI) fall back to `ffprobe`. This is time-limited. The player caches the result in `tags.json` by path, size and modified time.
  - Album pictures come from `cover`, `folder` or `front` images in the album folder. They can also come from a picture inside the file, read with `lofty`. The player scales the picture to 256 px with `image` and caches it in `covers/`.
  - The player ignores a scan that a newer scan replaced.

## Delete

"Move to Trash" is in the Track menu and in the selection footer. It moves the selected files on this computer to the Trash.

- The files go to Trash/files, with a note in Trash/info. You can put them back.
- A file on another drive goes to the Trash folder of that drive, as the trash spec of the desktop says (`.Trash/<your id>` or `.Trash-<your id>` at the top of the drive).
- The footer asks first. The player never touches stations.
- After the move, the file is gone from the library, playlists, favourites and the queue.
- Remove from playlist shows in the footer on an open playlist. Remove from favourites shows on a selection that has favourites.
- The player moves files. It never erases them. The date in the Trash note is in UTC.
