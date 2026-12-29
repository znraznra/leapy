# Engine and video

[Back to the technical reference](../TECHNICAL.md)

## Engine

Music, radio and the video fallback play through libmpv inside the player. They run on their own thread, `lapin-audio`. No separate `mpv` program runs. This means:

- No `mpv` program shows in the process list of the system.
- No `mpv` program stays after you force-quit the player.

The reasons for this design are:

- The player loads libmpv when it starts (`src/mpv_ffi.rs`). It does not link libmpv at build time, so the build of the player needs no libmpv files. On Windows, the release has `libmpv-2.dll` next to the program. On Linux, the package builds libmpv from the mpv 0.42.0 source, as a library only. The package does not install an mpv program or a desktop entry. libmpv is in `/usr/lib/leapy/lib`, and the loader also searches that folder.
- A codec crash inside libmpv closes the whole window, not only the playback. This is the accepted trade-off for one player process.
- libmpv runs with `config-dir=~/.config/dev.lapinux.Leapy/mpv`. The player never reads or changes the mpv settings of the user. The player reads `~/.config/mpv/mpv.conf` only when you select "Copy my mpv settings" (see Settings).

If libmpv cannot start video in the window, video falls back to a separate libmpv window (`--wayland-app-id=dev.lapinux.Leapy.Video`). The player shows a notice.

### Windows graphics card

On Windows, the player draws video on a dedicated graphics card when one is present (`src/direct_windows.rs`). The steps are:

1. mpv draws with OpenGL into a hidden buffer.
2. The player reads the finished pixels back for the window.

The controls therefore stay on top of the picture. The player sends nothing straight to the screen.

The mpv software renderer does the drawing in these cases:

- The computer has only Intel built-in UHD or HD graphics.
- OpenGL is in software.
- The "Use the graphics card" switch is off.

The program asks the drivers for the high-performance card. You can choose a different card in the graphics settings of the system, or in Settings > Video > Choose the graphics card. The player picks the card when it starts.

## Video in the window

- **Engine.** Video in the window runs through libmpv. The player loads libmpv with its own loader in `src/mpv_ffi.rs` when it starts. The queue and MPRIS belong to the app. They send their commands to the engine that plays. The same libmpv plays music, radio and the video fallback (see Engine above). The choice of output device applies to both engines. The package builds its own libmpv, and the player needs it to run.
- **Threads.** Two threads each own a libmpv handle. `lapin-video` plays video and also owns the render context. `lapin-audio` plays music and radio, with no picture. Both threads report through the same `engine::Event` type. The rest of the player does not know which engine plays.
- **Software route (the usual route).** The player draws frames into an RGBA buffer. The buffer has the size of the picture area, at most 1920x1080. The player shows the buffer as an image.
  - The player copies each frame to the graphics card (`iced::runtime::image::allocate`) before the frame replaces the frame on the screen.
  - The player copies a frame of more than 2 MiB (for example a full-screen frame) on another thread. If the player showed the frame before the copy ends, the redraw would draw nothing. This causes a black flash.
  - At most two frames wait for the window. This count includes the time of the copy. A newer frame replaces an older frame that was not shown.
  - A second, optional route is in "Drawing on the graphics card" below.
- **Settings and network.** The engine uses `config=no` and its own config folder. It never reads or changes `~/.config/mpv`. The engine uses the network only to play a station or a web address.
- **Hardware decoding.** A Settings switch controls it. The switch is on by default. Its name is "Use the graphics card to play video". On means `hwdec=auto-safe`.
  - The software render path cannot take pictures that stay on the card. In this path, the player changes the methods that work only zero-copy (vaapi, nvdec, cuda, drm and similar) to their `-copy` form. If nothing works, the player tries `auto-copy-safe` one time.
  - When mpv draws on the graphics card (below), the player uses those methods as they are.
  - Off means software decoding.
  - When you change the switch, the player restarts the video engine and stops a video that plays.
- **Drawing on the graphics card.** This is an experimental second route (`direct.rs`). It has its own Settings switch, "Send video straight to the screen (experimental)". The switch is off by default. The route is in use only while the graphics card switch is also on.
  - The mpv OpenGL render API draws with OpenGL ES (3, or 2 if 3 is not available) into XRGB8888 GBM buffers.
  - In full screen, the player gives those buffers to the compositor as they are (`linux-dmabuf`). The compositor shows them on a subsurface under a window that is made transparent for this. No picture is copied through system memory. The control bar and the menus stay on top.
  - In a window, the player reads back the picture of the same renderer and shows it with the image widget.
  - The player loads libEGL, libgbm and libGLESv2 the first time it needs them.
  - At start, the player looks for a render node that has the necessary EGL extensions and a buffer layout that the compositor accepts. If it finds no such node, or if mpv refuses the OpenGL renderer, the player uses the software route. The log gives the reason.
  - If the player cannot make a full-screen buffer later, it copies the pictures instead.
  - Limits: the player draws pictures at the logical size of the picture area, up to 1920x1080. It does not apply display scaling. Scaling has no effect. Nobody has checked screenshots against the rotation and colours on the screen.
  - mpv loads its OpenGL renderer inside the process of the player. A driver fault there closes the player. To avoid this route, turn the switch off.
- **Video page.** The page has the picture, a control bar that hides automatically, and the playlist beside the picture.
  - The bar hides after about 3 seconds without mouse movement. It shows again on mouse movement or on any key. It never hides while the video is paused.
  - A tap on the picture plays or pauses the video, as on video sites.
  - F or a double click enters full screen. Esc leaves full screen.
  - The "Back to list" button is in the top-right corner of the picture. It hides the picture and shows the Videos list while the video keeps playing. "Show video" is beside Select in the header of that list. It brings the picture back.
  - In full screen, the bar does not show the Queue and Output device buttons.
  - When playback stops or the queue ends, the player leaves the Video page and full screen.
  - Screen readers: icon-only buttons have names, and surfaces are in groups.
- **Control bar.** The bar has these buttons, in this order:
  1. Chapters (shown if the file has more than one chapter).
  2. Video tracks (shown if the file has more than one real video track; cover art does not count).
  3. Audio tracks (shown if the file has more than one audio track).
  4. Subtitles (shown if the file has any subtitle track).
  5. A-B loop.
  6. Speed.
  7. Picture.
  8. Adjust.

  Each list opens above the bar. The list highlights the current choice. The Subtitles list also has Off.
  - The player reads tracks from the libmpv `track-list`. It chooses them with `aid`, `sid` and `vid`.
  - Chapters come from `chapter-list`. A choice sets `chapter`.
  - Speed offers 0.5x, 0.75x, 1x, 1.25x, 1.5x, 2x and 3x (`speed`).
  - The A-B loop button cycles with the mpv `ab-loop` command. The first press sets the start (A). The second press sets the end (B) and starts the loop. The third press clears the loop. The name of the button tells you which press is next.
- **Adjust panel.** The panel has these controls:
  - Add subtitle file. The player uses the system file dialog. If the dialog cannot open, you can type a path. The player sends the file to mpv as `sub-add` and selects it at once.
  - Subtitle delay and Sound delay (`sub-delay`, `audio-delay`). The steps are 0.1 seconds, up to 60 seconds in each direction.
  - Subtitle size (`sub-scale`). The steps are 10%, from 30% to 300%.
  - Subtitle position (`sub-pos`). The steps are 5, from 0 (top) to 100 (bottom).
  - Subtitle colour (`sub-color`): white, yellow, green or cyan.
  - Subtitle text encoding (`sub-codepage`): Auto, UTF-8 and common regional encodings. When you change it, the player runs `sub-reload` to read the subtitle file again.
  - Frame by frame (`frame-step`, `frame-back-step`). This pauses the video.
- **Picture panel.** The panel has these controls:
  - Picture shape (`video-aspect-override`): original, 16:9, 4:3, 21:9 or 1:1.
  - Rotate (90-degree turns).
  - Brightness, Contrast, Saturation, Gamma and Hue. The steps are 10, from -100 to 100.
  - Smooth interlaced video (the mpv `deinterlace` option).
  - Scaling (Automatic, Fast, Smooth or Sharp): `sws-allow-zimg` and `sws-scaler`.

  The software renderer applies neither the mpv rotation nor the mpv colour equaliser. The player does both with its own filter. The filter is `vf`, set to a `lavfi` graph of `transpose` or `hflip,vflip`, `eq` and `hue`.
  - mpv runs with `video-rotate=no`. The player adds the turn that the file asks for to the turn that you choose. The file turn is `video-dec-params/rotate`, or the `demux-rotation` of the track if the first is not present.
  - If mpv refuses the filter, the player shows a notice. It sends the filter again with the next picture change.
  - When the graphics card switch is on, the frames are already copied to system memory, so the same filter works.
  - When mpv draws on the graphics card, the player uses the `video-rotate` and colour settings of mpv. There is no `vf` filter.
- **What the player keeps.** For each new file, these values start from the values in Settings (or the usual values): speed, loop, track choices, delays, subtitle look, encoding, picture shape, rotation and colours. If you press a value, it goes back to the start value. The player saves Smooth interlaced video and Scaling in `settings.json`. They are also on the Settings page. The cycling buttons show the current choice. They move to the next choice on each press.
- Picture settings apply only to video inside the window. They do not apply to the fallback window.
- If you choose a video while the engine starts, the video waits for the engine. The player shows a notice, and then plays the video.
- The player plays video in the own window of mpv if one of these events occurs:
  - libmpv cannot start.
  - The render context cannot be made.
  - The video engine stops.
  - The picture fails to draw 30 times in a row.

  The player gives a message. A video that played opens again in that window from the beginning. The player does not count this as another play.

## Audio features

- **Equaliser.** Go to Settings, Audio. The equaliser has ten bands (32 Hz to 16 kHz). Each band is plus or minus 12 dB, in steps of 2. The player sends the bands as ffmpeg `equalizer` filters in the `af` option of the engine, together with the loudness evening. The player sends only the bands that are not at 0.
- **Gapless playback.** This feature works on the music engine only, and only for files on this computer.
  1. In the last 12 seconds of a song (for songs of 20 seconds or more), the player adds the next song to the engine (`loadfile ... append`, with `--gapless-audio=yes`).
  2. When the engine ends the song and goes on by itself, the player follows (`adopt_preloaded`). It does not load anything.
  3. If you clear or add to the queue, switch shuffle or repeat, or turn gapless off, the player takes the added song back (`playlist-clear`). This keeps the song that plays. The player chooses a new song again near the end.
  4. If the queue changed in some other way, the player takes the usual step.

  The player does not use gapless playback for radio, video or repeat-one. You can turn it off in Settings, Audio.
