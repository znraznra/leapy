# Work log

[Back to the README](../README.md) · [Roadmap](ROADMAP.md)

This log lists the days that people worked on the player. It comes from the commit history of `main`. Lapin Media Player began as the media player of Lapin UX (znraznra/lapin-ux#222). It moved to this repository with its history.

| Day | What moved | Phase |
|---|---|---|
| Mon 23 Nov 2026 | First stage: music, radio and video on an mpv engine. Media keys and MPRIS, playback inhibit, favourite songs, output device and mini player. Native file dialogs through the portal. Tags and album pictures, the Settings page and the video playlist panel. Video plays inside the window through libmpv, with a control bar, full screen and a graphics card switch. Audio and subtitle menus, external subtitle files, subtitle delay and size, playback speed, A-B loop, and chapter and video track menus. | Build |
| Tue 24 Nov 2026 | The station star works on every route. The player saves the output only if it is in the list. Paths that are not UTF-8 work. Private socket folder. Stream keys stay out of `plays.json`. The player tries covers again after a day. Mute and output device reach the video engine. | Build |
| Sun 29 Nov 2026 | The player uses the socket folder only if this process made it. Fixes for the findings in the review of embedded video. | Build |
| Mon 30 Nov 2026 | Picture controls for video. mpv as a build dependency. Fixes for the findings in the review of startup, fallback and render. The playing item is kept apart from the queue. Music pages and playlists in the sidebar. Full menus, the video right-click menu, properties and tags. Settings pages, screenshots and resume. Album order and album artists. Internet radio with the Radio Browser directory. Video sent straight to the screen, as an experimental route that is off by default. | Build |
| Mon 7 Dec 2026 | MIT licence, own README and build files. The layout of the repository follows Lapin UX: contributing and security guides, templates, and a technical reference split into area files. | Docs |
