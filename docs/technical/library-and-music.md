# Library and music

[Back to the technical reference](../TECHNICAL.md)

## Two views

- **Music library.** This view has a search box, a sidebar and a transport bar.
  - The sidebar has these items: Listen Now, Browse (Genres, Years, Composers, Folders), Radio, Library (Recently Added, Artists, Albums, Songs, Favourite Songs, Videos, Made for You), your Playlists and Settings.
  - The transport bar has these controls: previous, play/pause, next, shuffle, repeat, seek, volume, output device and queue.
  - When the window is less than 900 px wide, the bar uses the layout of the mini player. It has the play controls, the now-playing card, mute and the volume slider. It does not have the output device and queue buttons. Both stay in the View menu.
  - You cannot make the window narrower than 720 px.
  - Cards show album pictures. If an album has no picture, the card shows a coloured tile.
  - Song lists have a header row with the columns Title, Album and Time. The time comes from the file.
  - You can drag the edges between the column headings to make Album and Time wider or narrower. Title takes the space that is left. The player saves the widths in `settings.json`.
  - Every cell stays on one line. It ends in "…" when the text does not fit.
- **Video mode.** The Videos page lists the video files that the player found. When you play one, the picture shows inside the window (see Engine and video), with the playlist beside it.

## Music pages

- **Listen Now** has shelves for Top Picks, Recently Played and Recently Added. "See all" opens the whole list. Back returns.
- **Albums, artists, genres, years, composers and folders** each open their own page. The page has Play, Shuffle and Add to playlist.
  - The player groups albums by album name and album artist. Two albums with the same name stay apart, also when their files are in the same folder.
  - The songs are in disc and track order. The disc comes from the tag, or from a disc folder such as CD1.
- **Playlists** are in the sidebar. A playlist page can play, shuffle, rename and delete the playlist. Delete asks first. The page can also move or remove songs.
  - You add songs from a song row or from a whole page.
  - The player keeps playlists in `playlists.json` in its own folder. If the player cannot read that file, it tells you and does not write over the file.
- **Tags.** Genre, year, composer, album artist, disc and track number come from the tags. The length comes from the same file probe as the tags, and it fills the Time column. If a file has no tags, or if tag reading is off, those lists stay empty and the Time column is blank. The first start after this change reads the tags again, because the cache format changed.
- **Search** shows the matching songs.

The window follows the light or dark theme of the system. Buttons, text and the selection colour come from COSMIC. The background and card surfaces use fixed colours (`src/palette.rs`). In dark mode they come from the prototype. A matching light set is also available.

## How it works

- **Scan.** The scan walks Music and Videos in the background. It builds the library from file names and folders (artist and album come from the folder layout). Then the player reads the music tags in the background. The tags replace those names. The player also looks up covers (see "Dialogs, tags, covers and Settings").
- **Folder watch.** The player watches the library folders (`src/folder_watch.rs`). A file or folder that you add, change or remove shows without a restart.
  - The player reads the library again when the folders have been quiet for 2 seconds. It also reads the library again after 10 seconds of continuous change, so a long copy shows as it goes.
  - A change during a scan waits for that scan to end. Then the player reads the library one more time.
  - If a new read finds the same files, nothing changes. "Look again" in Settings reads the tags of every file again.
  - Temporary download files (`.tmp`, `.part`, `.crdownload`) do not cause a new read.
  - The transport bar and the media controls of the desktop show the tags that mpv reports while a file plays.
- **Queue.** The queue beside the page lists each entry as "title - artist". If an entry has no artist, the list shows the title alone. If a file has no tags, the list shows the file name. The player cuts long text short with an ellipsis. The length of the entry is at the right.
  - The names and lengths come from the library. The player reads files outside the library one time in the background. A stream shows the name that it came with, and no length.
  - You can drag the left edge of the queue to change its width. The width is between 200 px and half the window (640 px at most). The player saves the width as `queue_width` in `settings.json`.
- **Open, import and export.** These actions ask for a path or an address in a strip above the transport bar. The player loads `.m3u` and `.pls` playlists. The queue exports as `.m3u`.
  - Open takes a path, `~/...`, a `file://` address (the player decodes percent codes) or a web address.
  - The player resolves relative paths against the current folder. An exported playlist always has absolute paths.
  - Playlists keep `=` in plain `.m3u` paths. The player applies `.pls` rules only inside `[playlist]`. It drops entries that have a web address that is not http, https, mms, rtmp or rtsp.
  - The player refuses to export a target that has a line break.
- **Drag and drop.** You can drop files, folders and web links (`text/uri-list`) from a file manager or a browser on the window.
  - If you drop them anywhere on the window, they replace the queue and play, like Open.
  - If you drop them on the queue, the player adds them to the end of the queue. They start at once if nothing plays.
  - The player searches folders for music and videos. It leaves out files that it cannot play.
  - The drop is always a copy, so the file manager never moves or deletes the files.
- **Errors.**
  - The scan skips files with names that are not valid UTF-8. The player shows how many entries it could not read.
  - The player skips a file that fails to open. If every item in the queue fails in a row, playback stops with a notice. It does not cycle.
  - Repeat One does not play a failed file again.
  - The player ignores the end-of-file event of mpv for the file that it replaces. A change of track therefore never skips a track.
  - If the engine refuses a seek (for example in a live stream), the player puts the position back and shows a notice.
  - The player does not count streams in play counts.
  - If the player cannot read the stations file, it shows a notice and does not overwrite the file. A missing file only means that there are no stations yet.
- **Play counts.** The player keeps play counts in `~/.config/dev.lapinux.Leapy/plays.json`. It keeps the time that each file last played in `played.json` in the same folder. These files drive Listen Now and Made for You. When you clear the play history, the player removes both files. If the player cannot save them, it tells you. The player saves stations in the same folder, and writes them atomically.
- **Screen readers.** Icon-only buttons have accessible names. The surfaces are in groups with `lapin_ux_ui::a11y::group`.

## Favourites, output device, mini player

- **Favourite Songs.** Every song row and the transport card has a star. The player keeps the list in `~/.config/dev.lapinux.Leapy/favourites.json`.
- **Output device.** The headphones button (or View, Output device) opens a list under the button, over the page. The list shows the outputs that mpv finds (`audio-device-list`).
  - When you pick an output, the player switches with `audio-device` and closes the list. Escape, or a press outside the list, also closes it.
  - The player cuts long names short with an ellipsis. The list scrolls when the window is too short to show all of it.
  - The player saves the choice in `output-device` in its own folder. It applies the choice when mpv starts.
  - The player never changes the sound settings of the desktop.
- **Mini player.** View, Mini player (or the box button in the title bar) makes the window as small as the title bar and the transport bar. Nothing shows below them.
  - Notices and errors do not show there. Only their sound plays. The status bar of the full player shows them.
  - The bar keeps the play controls, the now-playing card, a mute button and the volume slider. The queue and output device buttons are not there, as in a window that is less than 900 px wide.
  - The title bar has the box button (back to the full player), minimise and close.
  - You cannot maximise the mini player. The maximise button and the double-click to maximise come back only with the full player.
  - If a typed path is necessary (when a file dialog cannot open), its small window opens over the mini player.
- **Resize for the mini player.** COSMIC flags floating windows as tiled when it clips their corners. The toolkit then drops the own resize of the app. For this reason, `src/sizer.rs` asks for the size from inside the view. It uses `request_logical_window_size` of libcosmic, which also sets the minimum and maximum of the window to that size.
  - The player keeps those limits until the window reaches the size, or for 2 seconds at most. Then it sets the usual limits again.
  - The sizer reports the size that it asked for. If a second switch comes before the first request goes out, the player still asks for the newer size.
  - The compositor of Lapin UX (`lapin-ux-comp` 0013, znraznra/lapin-ux#262) moves a floating window into its new limits. On other compositors, the plain resize still works.
