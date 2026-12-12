# Contributing to Leapy

Thanks for wanting to help. Leapy is the music and video player for [Lapin UX](https://github.com/znraznra/lapin-ux), a desktop for people who just want things to work. You don't have to write code to make it better. Testing it and telling us what broke is just as valuable.

Please read the [Code of Conduct](CODE_OF_CONDUCT.md) first. Security problems follow the [Security Policy](SECURITY.md), not a public issue.

## Ways to help

- **Test it on your own computer** and report what doesn't work. Much of it can only be checked on a real display with real sound, video and graphics cards. The [testing guide](TESTING.md) lists what still needs a look.
- **Fix or improve the docs**: the README, the files in [`docs/`](docs/), the testing guide.
- **Pick up a bug or a feature** from the [issue list](https://github.com/znraznra/Leapy/issues).
- **Help others** by answering questions in [Discussions](https://github.com/znraznra/Leapy/discussions).

## Reporting a bug

1. Check the [open issues](https://github.com/znraznra/Leapy/issues) first. If it's there, add what you know to it.
2. Otherwise open a new issue with the **Bug report** template.
3. Tell us how you ran it, which file or station you used, and what you did before the problem appeared.
4. Attach the terminal output from starting the player from a terminal. It saves a lot of guessing.

If you're not sure whether it's a bug, ask in Discussions.

## Suggesting a feature

Open an issue with the **Feature request** template. Say what you were trying to do and where it got in the way, not only the feature you'd like. A few things are left out on purpose, so check the "Not planned" part of the [roadmap](docs/ROADMAP.md) first.

For anything big, please talk to us in an issue before you spend time on it.

## Sending a change

You'll need Arch Linux (or an Arch-based system), Rust, and a little patience: the first build takes a while.

1. Fork the repository and make a branch.
2. Build with `cargo build` and try your change.
3. Run `cargo test`. All tests must pass.
4. Open a pull request and fill in the template.

### Rules that protect other people's computers

These come from real bugs. Please read [CLAUDE.md](CLAUDE.md) in full before changing anything in the areas below. It is written for both people and AI assistants.

- **The player writes only its own folders.** Its settings live in `~/.config/dev.lapinux.Leapy`. It must not change shared COSMIC or GTK settings, or the user's own mpv configuration. The one exception is File types: Apply sets the ticked audio and video types in the user's `mimeapps.list` (and COSMIC's desktop-specific file when present), at the user's explicit request.
- **No network access you were not asked for.** Only playing a station, opening a web address, searching or updating the station directory, and adding or saving a station logo may reach the network. See [the privacy rule](docs/TECHNICAL.md#privacy-rule).
- **Keep the player working without a crash.** Errors from files, D-Bus and the mpv engine must be shown to the user, not turned into a panic.

### Before you open the pull request

- `cargo build` and `cargo test` pass.
- `cargo check --locked` passes at the pinned revisions in `Cargo.toml`.
- You tried the change, and you say how in the pull request.
- Screenshots are attached for anything people can see.
- The docs are updated: the README if it's something users notice, and [`docs/TECHNICAL.md`](docs/TECHNICAL.md) with the details in the file for its area under `docs/technical/`.

### Words matter

Lapin UX is described as a desktop you already know how to use, with a zero learning curve. In the README, docs, package descriptions, on-screen text and commit messages, describe what the thing does and don't compare it to another operating system or its version names. Call the key the **Super** key. [CLAUDE.md](CLAUDE.md) lists the few exceptions, such as third-party credits.

### Commits and issues

- Write the commit message in plain words: what changed and why.
- Refer to the issue with `Refs #123`, not `Fixes #123`. Bugs here are closed only after someone confirms the fix on real hardware.
- Keep one change per pull request where you can. Small ones are reviewed faster.

## Licence

Leapy is released under GPL-3.0-only, see [LICENSE](LICENSE). By sending a change you agree that it is released under GPL-3.0-only. Third-party assets keep their own licences, listed in [CREDITS.md](CREDITS.md). Please don't add anything you don't have the right to share, and don't add Microsoft logos, artwork or proprietary fonts.

## Questions

Ask in [Discussions](https://github.com/znraznra/Leapy/discussions). No question is too basic.
