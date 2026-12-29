# How it fits together

[Back to the README](../README.md) · [Technical reference](TECHNICAL.md)

Leapy is one Rust program. It uses the Lapin UX crates: `lapin-ux-ui` for the widgets and `lapin-ux-core` for shared logic. Leapy plays media through two engines:

- **Audio engine.** libmpv runs inside the process. It plays music, radio and the video fallback. A thread named `lapin-audio` owns a libmpv handle that has no picture. No separate `mpv` program runs. A codec crash inside libmpv closes the whole window. This is the accepted trade-off.
- **Video engine.** libmpv also runs inside the process for video in the window. A thread named `lapin-video` owns the mpv handle and the render context.

Both engines report through the same event type. The rest of the player does not know which engine plays. Only the MPRIS service (`mpris.rs`) and the window own the playback state.

The [technical reference](TECHNICAL.md) gives the details of each part.
