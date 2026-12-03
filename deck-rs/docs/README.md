# Stompy for the Steam Deck: the plan of record

This folder is the plan for Stompy, a base builder in a world of robots,
for the Steam Deck: cities of tiny robots worship the demigods that guard
them, and you are the god in those machines.
It exists so that the owner, or any agent, can pick up a piece of work cold,
build it the way the project wants, and hand it off without a conversation.
The game is in `deck-rs/crates`. The browser version around it is
deprecated (2026-11-28): a reference for specs, code and tuned numbers,
never changed.

Read in this order the first time:

| Doc | What it answers |
|---|---|
| [vision.md](vision.md) | What Stompy is: the cities' moods, the god in the machine, the furnace, flames and embers, the rule that settles arguments, what it is not, and what's open. Rewritten with the owner on 2026-12-03. |
| [world.md](world.md) | The world in detail, being worked out: what's decided (with the owner's words), what's proposed, what's open. |
| [architecture.md](architecture.md) | The code as it is: the sim, the platform, the renderer, how they talk, the invariants. |
| [controls.md](controls.md) | The Deck layout, the gyro, the paddles, and the keyboard and mouse second. |
| [deck-setup.md](deck-setup.md) | Building it, putting it on the Deck, the Steam Input layout, playtesting. |
| [testers.md](testers.md) | A tester on a Windows PC: the `windows-latest` build, what is in it, how their notes come back. |
| [parity.md](parity.md) | **The plan**: the order things are built in (P1 to P6), where each stands, how a feature comes across from the deprecated browser version, and the decision log. |
| [roadmap.md](roadmap.md) | The milestones, what is in each, what the owner plays before the next starts. |
| [workflow.md](workflow.md) | How work is claimed, tested, playtested on the Deck and merged. The definition of done. |
| [bugs.md](bugs.md) | The owner's bug list. Logged as found, fixed only when the owner picks one. |
| [issues.md](issues.md) | The backlog, as ready-to-file issues. |
| [specs/](specs/) | One spec per feature: what was built, what it touches, acceptance criteria, tests. |

If you read one spec before any other, read [specs/01-thunk.md](specs/01-thunk.md):
it is what the game is supposed to feel like, and it is the pillar that wins
every argument.

## Where this stands (2026-12-03)

Built and on the owner's Deck: the fighting demigods (walking on planted
feet with the new drive, heat, sections, the weapon groups, PURPLE
PUNCHER's wrecking balls, jets, knockdowns, the AI, big battles), the
diggable ground, BIG SCOOPER rolling and boring its tunnels, the first
slice of the crowd carrying ore home, and a city's furnace and surgeon: the
robots tip ore into the furnace, you place homes and the surgeon prints them,
homes make robots and the temple makes demigods (the loop, closed: M2 in
[roadmap.md](roadmap.md), its first three parts). Next, once the owner has
played it.

**No new system ships before the owner has played the last one.** The
brief's own rule. See [roadmap.md](roadmap.md) and [parity.md](parity.md).

## Decisions already made

These came from the owner's brief and are not up for re-litigation in a PR.

- **Thunk above all: heavy, not slow.** Everything is felt and the
  controls answer at once; the world answers back. Then flow, unless it
  conflicts with thunk. When two good ideas conflict, the thunkier one wins.
  A feature that makes the game lighter, twitchier or more polite is wrong.
- **Steam Deck first.** 1280 by 800, a 7 inch screen, two hands on the pad.
  The Deck's whole layout is used. A locked 60. Mouse and keyboard on a Linux
  desktop are second. No touch, no phones.
- **Made for fun, by one person, for their own Deck.** Not a market. A Steam
  release may come later and must not steer anything.
- **Port the numbers, do not reinvent them.** `src/data` in the reference is
  the result of a lot of tuning. Balance numbers change only in issues about
  balance.
- **The sim is headless and tested.** `crates/sim` has no dependencies, so
  it cannot reach SDL or GL; the compiler enforces it.
- **Names are the owner's.** Stable keys in code, display names in one table
  (`crates/sim/src/data/names.rs`), placeholders for anything new, and a NAMING section
  on any PR that makes a new thing visible.
- **Tone:** minimal, not solemn. Board-book briefs, a flat cockpit voice,
  jokes after the fact, silly hardware names, no characters, no references.
- **Look and sound:** 1996 on a very good machine. Flat-shaded hand-built
  polygons at the screen's own resolution, no textures, no imported models,
  no shadows, no blending. The ordered dither is the style: each place's
  own ramp of colours, and the see-through (specs/02-look.md). Synthesised tones, with a few CC0 samples to come.
- **Tech:** Rust (the owner, 2026-11-10: modern development, old school
  looks), SDL2 and OpenGL 3.3 core. The crates `sdl2` and `glow` are
  approved; SDL is the platform (the Deck ships it). Any other library needs the owner's yes first: ask, with a
  justification (what it does, why writing it here is worse, its licence,
  its size), and wait for the answer. Single-file, permissively licensed
  libraries are the easiest yes.
- **Stompy is a base builder** (the owner, 2026-11-28; the vision
  walk-through, 2026-12-03): cities whose cultists feel devotion, fear or
  apathy about their demigod; you, the god in the machine, hopping between
  them; a furnace at each city's heart; a map won by lighting your flame in
  every furnace. Many demigods on the map (eight is not enough). No
  mechlab, no campaign, no ammo. The bucket must visibly
  bite and drag the dirt continuously (the owner's note on the browser
  version's digging).
