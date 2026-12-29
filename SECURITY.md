# Security Policy

Leapy plays the files and streams that you choose. It talks to mpv over a local socket. It listens to the media keys and sleep signals of the desktop over D-Bus. Security problems matter here too. Thank you for helping to keep Leapy safe.

## Supported versions

Leapy is a preview. Only the latest code is supported.

| Version | Supported |
|---|---|
| `main` branch (what `makepkg` builds from) | Yes |
| Older commits and older installed builds | No: update with `git pull` and build again |

Fixes go into `main`. There are no separate release branches yet.

## Report a vulnerability

**Do not open a public issue for a security problem.** Report it in private:

1. Open the **Security** tab of the repository.
2. Choose **Report a vulnerability**.
3. Describe what you found. Only the maintainer can see the report.

These details help us:

- What is affected (for example the video path, the socket to mpv, the station directory, tag editing or MPRIS).
- The steps to reproduce the problem, or a short proof of concept.
- What an attacker can do with it, and what the attacker needs first (a local account, a malicious file or a malicious station).
- Your build (the commit that `git log -1` shows in the folder you built from) and your Linux distribution.

A partial report is fine. Send what you have. You can add to it later.

## What to expect

Volunteers maintain Leapy. These are goals, not guarantees:

- A first reply in **7 days**.
- A status update in **14 days**. It says if we confirm the problem and how serious we think it is.
- A fix for serious problems as soon as we can make it safely. Smaller problems can wait for the next round of work.
- Credit in the fix notes, if you want it. Say so in your report. You can also ask to stay anonymous.

There is no bug bounty.

Give us reasonable time to fix a problem before you tell anyone else. We keep you informed. We tell you when it is safe to publish.

## What counts

These parts handle data from outside the player. Reports about them are especially welcome:

- Files and playlists that make the player read, write or run something that it must not (`.m3u`, `.pls`, subtitle files, tags, cover pictures).
- The **mpv socket** and the engine: a way for another local program to take control of playback or to change mpv settings.
- **Station directory and logo downloads**: a response that makes the player run something, write outside its own folder, or fetch more than it was asked to fetch.
- **MPRIS and media keys** on the session bus: a message from another program that does more than control playback.
- The **settings and data files** in `~/.config/dev.lapinux.Leapy`. For example, stream keys or private addresses that are written where other people can read them.
- The **video path**, including the experimental route that sends video straight to the screen.

## What does not count

- Problems in software that the player uses, such as mpv, libmpv, FFmpeg, libcosmic, the crates of Lapin UX, or the third-party services in [CREDITS.md](CREDITS.md). Report those to their own projects. If the player makes the problem worse, tell us also.
- Problems that need full administrator (root) access first.
- Missing "hardening" with no way to exploit it.
- Everyday bugs, crashes and look problems that are not a security risk. Use the normal [issue tracker](https://github.com/znraznra/Leapy/issues) for those.

## Good faith

You can look for problems if you are careful and you follow this policy. This means: test only on your own machines, do not touch the data of other people, do not disrupt the use of other people, and report in private. We treat this as help, not as an attack, and we do not take action against you.

## Stay safe while Leapy is a preview

- Build and install only from this repository.
- Keep your system and mpv up to date.
- Do not play files or open stations from people that you do not trust. This is the same as with any media player.
