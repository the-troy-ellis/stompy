# Testers on a PC

The owner, 2026-12-03: "If i want someone to be able to test this game on their computer and give
feedback, what would i need", then, of a tester on Windows, "go ahead and set that up".

## What they get

Every push to `main` that passes the checks replaces the `windows-latest`
pre-release with `Stompy-windows.zip` (the `windows` and `release-windows` jobs
in `.github/workflows/deck-rs.yml`). Its link, for the tester:

    https://github.com/the-troy-ellis/stompy/releases/download/windows-latest/Stompy-windows.zip

They download it once. After that it keeps itself up to date.

In it, one folder, `Stompy`:

- `Play Stompy.bat` and `launcher\stompy-launch.ps1` (`tools/windows/`): the
  launcher, the Windows twin of the Deck's `stompy-launch.sh`. Each start it
  reads `Stompy-windows.txt` from the release (`build` and `sha256`); a build
  other than the one in `game\VERSION` is downloaded, checked against the
  checksum, unpacked next to the game and swapped in whole (the old one put
  back if that fails), then the game starts. Offline, or on any failure, it
  starts what it has. It updates the sheet and itself too, never the `.bat`
  (Windows reads a running `.bat` as it goes). Windows PowerShell 5.1, which
  every Windows 10 and 11 has. `STOMPY_UPDATE_URL`, `STOMPY_NO_UPDATE` and
  `STOMPY_NO_START` are for testing it; CI tests it on Windows against a copy
  of the release (an old build updated, then up to date, offline, a wrong
  checksum refused).
- `game\stompy.exe`: the game, built on Windows with the same Rust as every
  build. A release build opens no console window. `game\VERSION`: which
  build (the CI run and the commit).
- `game\SDL2.dll`: SDL's own Windows build (`SDL2_VERSION` in the workflow,
  its SHA-256 pinned and checked). No CMake, nothing new in the Deck's build.
  `SDL2-LICENSE.txt` is its licence (zlib), which asks for nothing more.
- `HOW TO PLAY.txt` (`tools/windows/`): starting it past SmartScreen, what it
  needs, the controls for a mech and the digger, and how to send notes. Keep
  it in step with `controls.md` when the controls change.

Developer mode is on by default, so the tester sees the build in the title
screen's corner and can try the digger and the cities. DEMO, first in the
main menu, is where to send them first (`specs/23-demo.md`). After each update the
game opens on WHAT'S NEW: the commits since the build they last played
(`controls.md`).

The Deck's `deck-rs-latest` release is built and published on its own, so a
Windows build that fails never holds back the Deck's.

## How it differs from the Deck

- Settings are in `%APPDATA%\stompy-rs` (`app::prefs::config_dir`), not
  `~/.config/stompy-rs`.
- No gyro or back buttons unless the pad has them: an Xbox or PlayStation pad
  through SDL, or the keyboard and mouse.
- The exe is not signed: SmartScreen warns the first time ("More info", "Run
  anyway"). Builds the launcher fetches itself aren't marked as from the
  internet, so it shouldn't warn again; to be confirmed on a real PC.
- Nobody has played the Windows build on a real Windows machine yet: CI builds
  it and runs every test on Windows, but the first run on a tester's PC is its
  first real check.
- The launcher downloads from the release's public address, with no token:
  it works only while the repository is public. Gone private, the move is to
  publish the Windows builds somewhere public (itch.io with a restricted page,
  or a public repository of builds only) and point the launcher there.

## Their notes

They come to the owner, who passes bugs on into `bugs.md` like any other,
with the build the tester names.
