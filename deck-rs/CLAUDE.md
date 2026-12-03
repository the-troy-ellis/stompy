# Stompy for the Steam Deck: notes for agents

This folder is Stompy: the game, in Rust, for the Steam Deck. **Stompy is a
base builder in a world of robots** (the owner, 2026-11-28; rewritten with
them on 2026-12-03, `docs/vision.md`): cities of tiny robots worship the
demigods that guard them and feel devotion, fear or apathy about them; you
are the god in those machines, hopping between them; everything a city gets
goes into its furnace, whose molten metal feeds its factories; a city is
whoever's flame burns in its furnace. The browser version around this folder is
**deprecated** and kept only as a reference: read its `docs/specs/`, `src/`
and `test/` when bringing something across, and its `src/data/` for a tuned
number to start from (don't reinvent a number it already tuned). Never change
the browser version. Bringing a feature across follows
`deck-rs/docs/parity.md`: a port spec that says what is kept, what is
changed and why, and what to ask the owner, before any code. **The plan of record is in
`deck-rs/docs/`**; start with `docs/README.md`.

Rules that are easy to miss:

- Rust (a cargo workspace), SDL2 and OpenGL 3.3 core. The approved crates are
  `sdl2` and `glow`, in `crates/game` only. Any other library (or a tool the
  build depends on) needs the owner's yes first: ask, and say what it does,
  why writing it here is worse, its licence and its size. Don't add it until
  they answer. `crates/sim` has no dependencies at all: that is how the sim
  stays headless.
- Thunk is the top pillar: heavy, not slow, and the world answers; then
  flow, unless it conflicts with thunk (`docs/vision.md`). Anything that adds
  an action or an impact ships with its feel row, sound, rumble and body
  reaction (`docs/specs/01-thunk.md`).
- Steam Deck first: the pad, 1280 by 800, a locked 60. Mouse and keyboard
  second. No touch. A feature is not done until it was played on a real Deck
  in Game mode. No new system ships before the owner has played the last one.
- Keep the invariants in `docs/architecture.md`: feet never slide, ground
  queries match the mesh, melt belongs to the target, heat 100/45, the sim
  never includes the platform, `dt` is a fixed 1/60, everything visible is a
  polygon (no textures, no blending), and the ordered dither is the look:
  the ground, sky and fog in the place's ramp (`crates/game/src/look.rs`,
  `docs/specs/02-look.md`).
- Names are the owner's: stable enum keys in code, display names only in
  `crates/sim/src/data/names.rs`, placeholders for anything new, a NAMING section on any
  PR that makes a new thing visible.
- Text: board-book briefs, a flat cockpit voice, jokes after the fact, no
  exclamation marks, no references outside the game. `cargo test` checks it.
- Balance numbers change only in issues about balance.
- Bugs the owner reports go in `docs/bugs.md` and wait there. Don't fix one
  until the owner picks it, even if it looks like a one-liner.
- Every push to `main` that passes CI is published as the `deck-rs-latest`
  release, and the owner's Deck installs it on its next start
  (`tools/stompy-launch.sh`); a Windows build for testers goes out as
  `windows-latest` (`docs/testers.md`). Keep `main` playable, on both.
- New sim logic gets a test in `crates/sim/tests/sim/` (a file per area). Mechs are indices,
  not references; the sim talks to the outside only through `Game::events`.

`rust-toolchain.toml` pins the Rust version for every build; bump it on
purpose, in its own commit. Build and check: `cargo test --workspace`, `cargo clippy --workspace
--all-targets -- -D warnings`, `cargo fmt --all --check`. Run: `cargo run
--release -- --window`. Screenshots on a headless box:
`tools/shot.sh out.png 30 --free --demo --skip 30`.
