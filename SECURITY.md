# Security Policy

Leapy plays the files and streams you choose, talks to mpv over a local socket, and listens to the desktop's media keys and sleep signals over D-Bus. Security problems matter here too. Thank you for helping keep it safe.

## Supported versions

Leapy is still a preview, and only the latest code is supported.

| Version | Supported |
|---|---|
| `main` branch (what `makepkg` builds from) | Yes |
| Older commits and older installed builds | No: update with `git pull` and build again |

Fixes go into `main`; there are no separate release branches yet.

## Report a vulnerability

**Please don't open a public issue for a security problem.** Report it privately:

1. Open the repository's **Security** tab.
2. Choose **Report a vulnerability**.
3. Describe what you found. Only the maintainer can see the report.

Helpful details:
- what is affected (for example the video path, the socket to mpv, the station directory, tag editing, MPRIS)
- the steps to reproduce it, or a short proof of concept
- what an attacker could do with it, and what they need first (a local account, a malicious file, a malicious station)
- your build (the commit shown by `git log -1` in the folder you built from) and your Linux distribution

A partial report is fine. Send what you have, and add to it later.

## What to expect

Leapy is maintained by volunteers, so these are goals, not guarantees:

- A first reply within **7 days**.
- A status update within **14 days**, saying whether it is confirmed and how serious we think it is.
- A fix for serious problems as soon as it can be made safely. Smaller ones may wait for the next round of work.
- Credit in the fix notes if you want it. Say so in your report, or ask to stay anonymous.

There is no bug bounty.

Please give us reasonable time to fix a problem before telling anyone else. We will keep you informed, and we will tell you when it is safe to publish.

## What counts

These parts handle data from outside the player, so reports about them are especially welcome:

- files and playlists that make the player read, write or run something they should not (`.m3u`, `.pls`, subtitle files, tags, cover pictures)
- the **mpv socket** and the engine: a way for another local program to take control of playback or change mpv settings
- **station directory and logo downloads**: a response that makes the player run something, write outside its own folder, or fetch more than it was asked to
- **MPRIS and media keys** on the session bus: a message from another program that does more than control playback
- the **settings and data files** in `~/.config/dev.lapinux.Leapy`, for example stream keys or private addresses being written where other people can read them
- the **video path**, including the experimental route that sends video straight to the screen

## What doesn't

- Problems in software the player is built on, such as mpv, libmpv, FFmpeg, libcosmic, Lapin UX's own crates, or the third-party services credited in [CREDITS.md](CREDITS.md). Please report those to their own projects. If the player makes the problem worse, tell us as well.
- Things that need you to already have full administrator (root) access.
- Missing "hardening" with no way to exploit it.
- Everyday bugs, crashes and look problems that aren't a security risk. Please use the normal [issue tracker](https://github.com/znraznra/Leapy/issues) for those.

## Acting in good faith

If you look for problems carefully and follow this policy (test only on your own machines, don't touch other people's data, don't disrupt other people's use, and report privately), we will treat it as help, not as an attack, and we won't pursue it.

## Staying safe while it's a preview

- Build and install from this repository only.
- Keep your system and mpv updated.
- Don't play files or open stations from people you don't trust, the same as with any media player.
