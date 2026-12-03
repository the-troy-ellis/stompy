# Testers on a PC

The owner, 2026-12-03: "If i want someone to be able to test this game on their computer and give
feedback, what would i need", then, of a tester on Windows, "go ahead and set that up".

## What they get

Every push to `main` that passes the checks replaces the `windows-latest`
pre-release with `Stompy-windows.zip` (the `windows` and `release-windows` jobs
in `.github/workflows/deck-rs.yml`). Its link, for the tester:

    https://github.com/the-troy-ellis/stompy/releases/download/windows-latest/Stompy-windows.zip

In it, one folder, `Stompy`:

- `stompy.exe`: the game, built on Windows with the same Rust as every build.
  A release build opens no console window.
- `SDL2.dll`: SDL's own Windows build (`SDL2_VERSION` in the workflow, its
  SHA-256 pinned and checked). No CMake, nothing new in the Deck's build.
  `SDL2-LICENSE.txt` is its licence (zlib), which asks for nothing more.
- `HOW TO PLAY.txt` (`tools/windows/`): starting it past SmartScreen, what it
  needs, the controls for a mech and the digger, and how to send notes. Keep
  it in step with `controls.md` when the controls change.

Developer mode is on by default, so the tester sees the build in the title
screen's corner and can try the digger and the cities.

The Deck's `deck-rs-latest` release is built and published on its own, so a
Windows build that fails never holds back the Deck's.

## How it differs from the Deck

- Settings are in `%APPDATA%\stompy-rs` (`app::prefs::config_dir`), not
  `~/.config/stompy-rs`.
- No gyro or back buttons unless the pad has them: an Xbox or PlayStation pad
  through SDL, or the keyboard and mouse.
- The exe is not signed: SmartScreen warns once ("More info", "Run anyway").
- Nobody has played the Windows build on a real Windows machine yet: CI builds
  it and runs every test on Windows, but the first run on a tester's PC is its
  first real check.

## Their notes

They come to the owner, who passes bugs on into `bugs.md` like any other,
with the build the tester names.
