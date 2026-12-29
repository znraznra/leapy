# Roadmap

[Back to the README](../README.md) · [Technical reference](TECHNICAL.md) · [Work log](WORKLOG.md)

The player has all the features that it ships with. Most of the remaining work is to test them on real hardware. See [testing status](technical/testing-status.md).

## Not built yet

- **Always on top.** An app has no way to ask for this on Wayland, so the View menu does not offer it.

## Built, but not tested

These features are built. They wait for a test with a real display and speakers:

- The audio equaliser (Settings, Audio). It has ten bands of plus or minus 12 dB.
- Gapless playback. The player gives the next song to the engine shortly before the current song ends.

## Waiting for a real display

- Music pages, video in the window, menus and tags, settings, radio and the experimental direct route. [Testing status](technical/testing-status.md) has a list for each one.
