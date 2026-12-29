# Testing status

[Back to the technical reference](../TECHNICAL.md)

## Retest on hardware

Each area below is compiled and unit-tested only, unless the text says that it was seen on a screen.

### Music pages

Use a real display with a tagged library. Check these items:

- Each sidebar entry, the shelves and "See all".
- Open albums, artists and the Browse lists. Use Back.
- Make, rename, reorder and delete a playlist. Add songs to it.
- Light and dark themes.
- The transport bar at the 720 px minimum width and at 900 px. Below 900 px, the bar has the layout of the mini player (mute and the volume slider, no output device or queue button). The output device list still opens from the View menu. The bar stays inside the window.

### Video

Use a real display with a video file. Check these items:

- **Picture and controls.**
  - The picture appears inside the window and changes size with it.
  - Audio and seek work.
  - The bar hides after 3 seconds. It returns on movement or a key. It stays while the video is paused.
  - F, double click and Esc work.
  - The playlist panel follows the file that plays.
  - In full screen, the bar has no Queue or Output device button.
  - Next from another page onto a video shows its picture.
- **Graphics card.**
  - Switch the graphics card setting off and on.
  - Play a file whose codec decodes only on the card.
  - With the graphics card switch on and then off, play several videos one after another. Each one must decode.
- **Start.**
  - Open a file that is named on the command line.
  - A video that you open when the player starts plays inside the window.
- **Menus.** Use a file with two audio tracks and several subtitles. Choose a track, choose Off, and check that the highlighted choice follows.
- **Adjust panel.**
  - Add an .srt next to a video.
  - Subtitle delay and sound delay change the timing as you press.
  - Subtitle size makes the text bigger and smaller.
  - Subtitle position moves the text up and down.
  - The colour buttons change the colour of the text.
  - A subtitle file in a non-UTF-8 encoding reads correctly after you choose its encoding.
  - Frame by frame steps and pauses.
  - The speed menu changes the speed, and the label on the bar follows.
  - A-B loop: press three times. The part between A and B repeats, and then the loop clears.
  - The chapter menu jumps and highlights the current chapter on a file with chapters.
  - The video track menu works on a file with two video tracks.
  - A press on a value resets it. The values go back to normal on the next file.
- **Picture panel.**
  - Picture shape.
  - Rotate turns the picture the correct way.
  - A phone video recorded sideways or upside down opens upright.
  - A rotated file with non-square pixels keeps its shape.
  - A mirrored file. It can lose the mirroring while a filter is on.
  - Each colour changes the picture and resets.
  - Colours and rotate work with the graphics card on and off.
  - The picture updates while the video is paused.
  - Interlaced video looks smooth with the switch on.
  - Each scaling choice works. Both saved choices are still set after you open the player again.
- **Fallback.**
  - Check the fallback window and its notice when libmpv is installed but its initialisation or render context creation fails.
  - Without libmpv, the player still starts. Music and video show that libmpv is missing.
- **Mini player and status bar.**
  - In the mini player, a file dialog that fails opens the typed path window over the mini player.
  - A station that fails to load shows its message in the status bar (not under the transport bar). It plays the warning sound one time. In the mini player, only the sound plays.

The filter graphs were checked for syntax with `ffmpeg` only. Nobody has seen these items on a screen: the rotation direction, rotated files with non-square pixels, mirrored files and the refresh of a paused frame.

### Menus and tags

Nobody has seen these items on a screen yet.

- **Menus.**
  - Each menu bar menu opens under its name. Its second lists stay inside the window, also in a narrow window.
  - A right click on the picture opens the video menu at the pointer, also near each edge. Escape closes it.
  - Show in Explorer selects the file.
  - Statistics stays readable over bright and dark video. A double click and the right-click menu still work on the picture under it.
  - With music, Statistics opens a window that you cannot resize. You can move it with its title bar. It turns the statistics off when you close it. If you go to the video page, the window closes and the overlay shows instead.
- **Small windows.**
  - The typed answer window takes the keyboard as it opens.
  - The Add to playlist chooser, the window that New playlist... opens, Properties, and Tags and cover art each open at their size. You cannot resize them. They move by their title bar. They close with the close button and with Escape.
  - If you open one from full screen, the player leaves full screen. If you open one from the mini player, the mini player stays.
  - The selection footer is just above the status bar. Nothing shows between the transport bar and the page.
  - The OK button of the typed answer stays grey until you type something.
  - The chooser lists the song count of each playlist. Long names end with an ellipsis.
  - The tabs of Properties and of Tags and cover art switch on the same item. Cancel and Save go back to Properties.
  - The tags tab is grey for a station or a WAV file.
  - The cover tile shows the folder picture, the picked picture, and No cover after Remove.
- **Tag editing.** On a copy of a song, change a tag and the cover. Save. Check that the library shows the change and that the song still plays.
- **Tag window.** Check these items:
  - The layout is a cover on the left, fields in two columns, and Title and Album at full width. The size is 680 by 600.
  - You cannot resize it.
  - A bad year, a bad track or disc, or an empty title is red and keeps Save grey.
  - The footer reads No changes, and then Unsaved changes.
- **Choose tracks.**
  - One click highlights a track without a play.
  - A double click plays from that track in the library, in a playlist and in the queue.
  - A drag from a row onto the queue adds it at the end. A short drag, or a drop in another place, does nothing.
- **Track menu.** Nobody has seen it on a screen, except its placement.
  - A right click outside the selection selects only that row.
  - Ctrl-click and Shift-click choose several rows.
  - Tags and cover art and Show in Explorer appear only for one local file.
  - Remove from playlist appears only in an open playlist.
  - Escape and a click outside close the menu.
- **Menu placement.** This was seen on a screen. The menus open beside the pointer on every page, not in the corner. This includes places near the edges of the screen.
- **Other menus.**
  - Card menus (Open, Play, Add to queue, Add to playlist) open on album, artist, genre, year, composer and folder cards. They also open on the two play buttons of Made for You.
  - Station menus open on stations in Radio and in Favourite stations. Move appears only in the full list.
  - Add to favourites or Remove from favourites appears on track menus.

### Settings

Nobody has seen these items on a screen yet.

- The list of pages beside the chosen page has not been checked in a narrow window.
- Each choice on each page works while something plays. It is still set after you open the player again.
- A long video continues where you stopped it.
- You can hear volume matching, speakers and the evening filter.
- A screenshot is saved from the menus and from the key. Check this for video in the window and in the fallback window, in both formats, and in a folder that you choose.
- Subtitle choices change the text.
- Changed keys, double click and wheel work.
- An advanced option takes effect. A refused option says why. Copying `mpv.conf` leaves the file unchanged.

### Radio

Nobody has seen these items on a screen. Nobody has tried a stream with the in-process libmpv audio path.

- Search by name, genre and country. Play a result, add it, and press Show more.
- The title in the transport card follows the stream.
- Add your own station with a logo. Edit it, move it, make it a favourite, delete it, and export and import the list.
- Cut the network while a station plays. Then restore it.
- A wrong address gives a clear message.
- Update the directory stations.
- With the network off, search says that the directory cannot be reached.

### Video sent straight to the screen

This route is experimental and off by default. Nobody has run it with a real mpv or seen it on a screen.

Three tests are skipped unless you ask for them (`--ignored`). They passed on one machine in a Lapin session. The tests check these items:

- Drawing into a shared buffer.
- Reading a picture back.
- The running compositor accepts the buffers of the card.

To test the route:

1. Turn on "Use the graphics card to play video" and "Send video straight to the screen (experimental)".
2. Play a 1080p file and a 4K file.
3. In full screen, check these items:
   - The picture appears the correct way up and in the correct colours.
   - Nothing shows through around the picture.
   - The control bar and menus are drawn over it.
   - It follows pause, seek, the next file and a change of resolution.
4. Enter and leave full screen several times, also while the video is paused.
5. In a window, the picture looks the same as with the switch off.
6. Rotate, mirrored files and the colour sliders work in both.
7. Subtitles show.
8. Take a screenshot and compare it with the screen.
9. Compare the processor use with the switch off.
10. If the log says "video cannot be sent straight to the screen", note the reason. The video must still play.
11. Turn the switch off again. The player goes back to the usual route.

### Equaliser, gapless playback and the radio address check

Nobody has heard or seen these items yet.

- **Equaliser.**
  - With the equaliser on, you can hear when you raise and lower a band. The setting stays after you open the player again.
  - "Set every band flat" restores the sound.
  - It works with "Make quiet and loud parts more even" on.
- **Gapless playback.**
  - Between two songs of one album there is no gap. The title, time and queue follow the new song.
  - Check also these cases: with shuffle; with repeat all at the end of the queue; after a skip while the next song is already handed over; after you remove the next song from the queue; and after you clear the queue or switch shuffle or repeat in the last 12 seconds. In the last case, the song that plays goes on, and what follows matches the new choice.
  - With gapless off, each song loads on its own as before.
- **Radio address check.** In Radio, a search does not list a station whose name points at a private address.

### One window

Nobody has tried this on a screen yet.

1. Start the player.
2. Run it again with a song path. Do this from a terminal and from "Open with" of the file manager. The first window comes forward and plays the song. No second window opens.
3. Run it again with no arguments. The first window is raised.
4. Close the first window. The next launch opens normally.
5. Run `COSMIC_SINGLE_INSTANCE=0` one time. A second window then opens.

### Drop files

Nobody has tried this on a screen yet.

- Drag these items from the file manager onto the library page, the video page and the mini player: a song, several songs, a folder, and a mix with a text file. They replace the queue and play.
- Drag them onto the queue (also the playlist beside a video that plays). They join the end of the queue, and the notice says how many.
- A link that you drag from a browser plays as a stream.
- The files stay where they were in the file manager.

### In-process music

libmpv replaces the separate mpv process. Nobody has tried this on real hardware.

- Playback, pause, seek, next and previous, and gapless between two songs.
- The equaliser.
- Radio streams with their title.
- A chosen output device.
- A video that falls back to its own window.
- The statistics window.
- A codec crash. A crash now closes the whole player. Check that the next launch works. Check that no `mpv` process is left running in Task Manager or the system monitor.
- After you install the package, no "mpv Media Player" entry appears in the application menu. (libmpv is built without the mpv program.)
- `/usr/lib/leapy/lib` holds `libmpv.so.2`.

### Delete

- Passed on a screen: files on the home drive.
- Not yet seen on a screen:
  - In select mode, Move to Trash asks in the footer before anything moves. Keep changes nothing. Move to Trash removes the files from Songs, albums, playlists and favourites.
  - The file is in the Trash of the desktop and you can put it back.
  - A file on another drive goes to the Trash folder of that drive (`.Trash-<your id>` at its top, or `.Trash/<your id>` when it is shared). You can put it back from the Trash of the desktop.
  - Remove from playlist and Remove from favourites appear in the footer where they apply.

## Windows release

- The MSI was built and unpacked with `msiexec /a`. Its 18 files match the bundle. Nobody has tried to install, upgrade or uninstall it.
- `cargo test` passes on Windows with `libmpv-2.dll` next to the test binary: 147 tests. The stations-file test runs on Unix only, because its location comes from `XDG_CONFIG_HOME`.
- Reported to work on Windows:
  - Playback.
  - Single-click highlight and double-click play on tracks, albums, artists, folders, stations and Listen Now.
  - Drag to the queue with its label, and the Clear button of the queue.
  - Back to list and tap to play or pause on the video picture.
  - The look of the popup windows.
  - The search box of the sidebar.
  - The app icon.
  - The process leaves Task Manager when you use the X of the title bar.
- Checked by launch of the built program: opening a file while it runs, several files at once, and two files with nothing running yet. All play in one copy.
- Not checked: the same from Explorer, the window coming to the front, and the Settings page that Apply opens.
- Not yet checked on Windows:
  - Folder watching (add, change and remove files while the player is open).
  - The Properties panel and the tag editor (libmpv and lofty read, ffmpeg writes).
  - Covers from the folder and from embedded pictures.
  - The message that shows when `libmpv-2.dll` is missing.
  - That no console windows appear while tags are read.
- Known limit: `lofty` reads Ogg FLAC files as AAC, so their tags come from ffprobe.

### Windows video on the graphics card

Someone measured this in the video engine on a Quadro P600. It gave the full frame rate at 1080p60 and 4K30. Nobody has tried it by eye. Check these items:

- Playback in the window and in full screen.
- Controls over the picture.
- Rotation and colour settings.
- Screenshots.
- Subtitles.
- Settings > Video > Choose the graphics card.

AMD and newer Intel graphics are untested.
