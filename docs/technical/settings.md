# Settings

[Back to the technical reference](../TECHNICAL.md)

## Settings

Settings is the last item in the sidebar. Edit > Preferences also opens it. The pages are in a list on the left, and the chosen page is beside the list. The player keeps all values in `settings.json` in its own folder. The player shares nothing with another app. Changes reach both engines while they run, unless a note says otherwise.

- **Playback.**
  - "Continue long videos and recordings where you stopped" covers files on this computer of ten minutes or more. It does not cover web addresses or stations.
  - If you stop in the first 30 seconds, nothing changes. If you stop in the last 30 seconds, the player forgets the place.
  - The player keeps the places in `positions.json`.
  - The page also has the speed that new files start at (50% to 200%), volume matching with ReplayGain (off, per song, per album) and "Clear what I have played". "Clear what I have played" also forgets the places.
- **Audio.** The page has these controls:
  - Sound output.
  - Speakers (Automatic, Stereo, Mono, 5.1, 7.1).
  - "Make quiet and loud parts more even". This uses the `dynaudnorm` filter with a short window, `f=100:g=9:p=0.9`. The sound is at full level about half a second after a start, a seek or a station change. The defaults of the filter look 15 seconds around, and they left the sound almost silent for that time.
  - The equaliser:
    - "Use the equaliser" turns on ten bands, from -12 to +12 dB. Each band is a vertical slider that moves in steps of 2 dB.
    - "Set every band flat" puts all bands back to zero.
    - The player ignores drags while the equaliser is off.
    - "Preset" gives twelve ready-made settings: Flat, More bass, More treble, Vocal, Spoken word, Rock, Pop, Jazz, Classical, Electronic, Hip-hop and Acoustic. When you pick one, the player sets the bands and turns the equaliser on. The list shows "Custom" while the bands match no preset.
  - "Effects" has two sliders. They start at Off:
    - "Virtualizer" widens the stereo in steps of 10%, up to 100% (`extrastereo` and `stereowiden`).
    - "Bass boost" raises the low end in steps of 2 dB, up to +12 dB (the `bass` filter at 100 Hz).
  - When a band, the bass boost or the virtualizer raises the sound, the filter chain ends in `alimiter` (limit 0.95, no make-up gain). This prevents clipping.
- **Video.** The page has the graphics card switch, "Smooth interlaced video", scaling, picture shape and the five colour values that new files start from. It also has the screenshot settings: the folder (Pictures/Screenshots, unless you choose another folder) and the format (PNG or JPEG).
- **Subtitles.** The page has these controls: use the system font, size, height on the screen, text encoding, and add subtitle files that are next to a video.
- **Library.** The page has the folders with your music and videos (add, remove, look again). It also has the switches to read titles from the files and to show album pictures.
- **File types.** The page lists every audio and video type that the system knows. Each type has its usual endings (`.flac`, `.mkv` and so on) and a switch. "Select all" and "Select none" are above the list, so you do not need to scroll past every type. The ticked types start as the types that the package has always set.
  - When you tick a type, only the list changes.
  - "Apply" writes the ticked types as the defaults for every desktop. See [System integration](system-integration.md#default-player).
  - The player asks for an administrator password through polkit only when the shared defaults file must change.
- **Network.** The page has the read-ahead memory (Normal 150 MiB, Large 512 MiB, Small 32 MiB) and the name that the player sends to servers (user agent). A name that you clear takes full effect at the next start.
- **Keyboard and mouse.** The page has these items:
  - What a double click does on the picture, and what the mouse wheel does on the picture.
  - A list of the keys that work while the picture shows inside the window. Each key has Change and Reset.
  - A key does one thing. When you give a key to one action, the player takes it from another action.
  - Escape always leaves full screen.
- **Advanced.** The page has extra engine options as `name=value` lines.
  - "Copy my mpv settings" reads the options in your `mpv.conf`, up to the first profile. It copies the options that the player accepts. The player only reads the file.
  - The player refuses options that it depends on, options that load other code, and options that write files.
  - If you remove an option, the change takes effect at the next start.
- **Screenshots.** You can take a screenshot from the View menu, from the video right-click menu or with the screenshot key. The player names the file after the title and the time in the video. It never replaces an existing file.
