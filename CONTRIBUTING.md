# Contributing to Leapy

Thank you for your help. Leapy is the music and video player for [Lapin UX](https://github.com/znraznra/lapin-ux), a desktop for people who want things to work. You do not need to write code to help. To test the player and report what does not work is also very useful.

Read the [Code of Conduct](CODE_OF_CONDUCT.md) first. Report security problems as the [Security Policy](SECURITY.md) says. Do not use a public issue.

## Ways to help

- **Test Leapy on your own computer** and report what does not work. You can check many things only on a real display, with real sound, video and graphics cards. The [testing guide](TESTING.md) lists what needs a test.
- **Fix or improve the docs.** These are the README, the files in [`docs/`](docs/) and the testing guide.
- **Pick up a bug or a feature** from the [issue list](https://github.com/znraznra/Leapy/issues).
- **Help others.** Answer questions in [Discussions](https://github.com/znraznra/Leapy/discussions).

## Report a bug

1. Look at the [open issues](https://github.com/znraznra/Leapy/issues). If the bug is there, add what you know to it.
2. If it is not there, open a new issue with the **Bug report** template.
3. Say how you ran Leapy, which file or station you used, and what you did before the problem started.
4. Attach the terminal output. To get it, start the player from a terminal. This output helps us find the cause.

If you do not know if it is a bug, ask in Discussions.

## Suggest a feature

Open an issue with the **Feature request** template. Say what you wanted to do and where Leapy stopped you. Do not only name the feature that you want. We left some things out on purpose. Read the "Not built yet" part of the [roadmap](docs/ROADMAP.md) first.

For a big change, talk to us in an issue before you start work.

## Send a change

You need Arch Linux (or an Arch-based system) and Rust. The first build takes a long time.

1. Fork the repository and make a branch.
2. Build with `cargo build` and try your change.
3. Run `cargo test`. All tests must pass.
4. Open a pull request and fill in the template.

### Rules that protect the computers of other people

These rules come from real bugs. Read [CLAUDE.md](CLAUDE.md) in full before you change anything in the areas below. It is for people and for AI assistants.

- **The player writes only to its own folders.** Its settings are in `~/.config/dev.lapinux.Leapy`. It must not change shared COSMIC or GTK settings. It must not change the mpv configuration of the user. There is one exception: File types. When the user selects Apply, the player sets the ticked audio and video types in the `mimeapps.list` of the user. It also sets them in the desktop-specific file of COSMIC, if that file exists. The user asked for this explicitly.
- **Do not use the network without a request.** Only these actions can use the network: play a station, open a web address, search or update the station directory, and add or save a station logo. See [the privacy rule](docs/TECHNICAL.md#privacy-rule).
- **Do not let the player crash.** Show the user the errors from files, D-Bus and the mpv engine. Do not turn them into a panic.

### Before you open the pull request

- `cargo build` and `cargo test` pass.
- `cargo check --locked` passes at the pinned revisions in `Cargo.toml`.
- You tried the change. Say how in the pull request.
- You attached screenshots for anything that the user can see.
- You updated the docs. Update the README if users will notice the change. Put the details in [`docs/TECHNICAL.md`](docs/TECHNICAL.md) and in the file for its area under `docs/technical/`.

### Words

Lapin UX is a desktop that you already know how to use, with zero learning curve. In the README, the docs, package descriptions, on-screen text and commit messages, describe what a thing does. Do not compare it to another operating system or to its version names. Call the key the **Super** key. [CLAUDE.md](CLAUDE.md) lists the few exceptions, such as third-party credits.

Write the docs in [ASD-STE100](https://www.asd-ste100.org/) (Simplified Technical English): short sentences, one idea in each sentence, active voice and simple words.

### Commits and issues

- Write the commit message in plain words. Say what changed and why.
- Refer to the issue with `Refs #123`. Do not use `Fixes #123`. We close bugs only after someone confirms the fix on real hardware.
- Keep one change in each pull request when you can. We review small pull requests faster.

## Licence

Leapy is released under GPL-3.0-only. See [LICENSE](LICENSE). When you send a change, you agree that it is released under GPL-3.0-only. Third-party assets keep their own licences. [CREDITS.md](CREDITS.md) lists them. Do not add anything that you do not have the right to share. Do not add Microsoft logos, artwork or proprietary fonts.

## Questions

Ask in [Discussions](https://github.com/znraznra/Leapy/discussions). No question is too basic.
