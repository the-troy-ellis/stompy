# Architecture

A Rust workspace of two crates that only meet in `crates/game/src/app/`:

- **`stompy-sim`** (`crates/sim`): the simulation. Headless, deterministic,
  tested. It has **no dependencies at all**, so it cannot reach SDL, GL or
  audio by construction; the compiler enforces what a lint used to.
- **`stompy`** (`crates/game`): the game. The platform (SDL2: window, pad,
  audio, rumble), the renderer (OpenGL 3.3 through glow: flat polygons, the
  HUD), the screens and the loop.

Libraries: `sdl2` (with `hidapi`, for the Deck's gyro and trackpads) and
`glow` (OpenGL bindings). Both approved by the owner on 2026-11-10. Any other
library needs the owner's yes first (docs/README.md § Decisions).

```
deck-rs/
  Cargo.toml            the workspace; cargo build, cargo test, cargo clippy, cargo fmt
  crates/
    sim/                stompy-sim: the simulation, no dependencies
      src/data/         every tuned number, ported from the reference's src/data; names.rs (display names, voice pools)
      tests/            sim/ (the invariants and acceptance criteria, one test program, a file per
                        area: fighting, dug_ground, knockdown, digging, ore_chunks, ore_loop, cities), tone.rs (the tone guide)
    game/               stompy: the binary
  tools/shot.sh         a screenshot under a virtual screen, for boxes with no display
  tools/build-release.sh  the release build and its package (CI runs it in the Steam Runtime)
  tools/stompy-launch.sh  the Deck's launcher: updates from the deck-rs-latest release, then runs the game
  tools/windows/        the Windows build's launcher (it updates itself each start) and sheet (docs/testers.md)
  docs/                 this plan
```

## The sim (`crates/sim/src`)

| File | Role |
|---|---|
| `game.rs` | Every state type: `Game` (the whole state), `Mech`, `Weapon`, `Shot`, particles, debris, wrecks, pulses, beams, messages; `Input` (the per-frame snapshot) and `Event` (what the sim asks the outside world to do). |
| `data/mod.rs` | The tables as typed statics: weapons, chassis, body plans and `geo_for`, gaits, melee, the feel table, jets, difficulty, AI tunables, palettes, weather, Act I. Keys are enums (`Ch`, `Wpn`, `Sec`, `Cat`...). |
| `data/names.rs` | Every display name and line of text: chassis, weapons, roles, missions, verdicts, the voice's pools, the warnings. |
| `math.rs`, `rng.rs`, `spring.rs` | `V3` and `M4` (column-major, OpenGL's layout), mulberry32, damped springs. |
| `terrain.rs` | The ground: a 96 by 96 grid of 24 m cells with value-noise heights and a flat zone round the start. `height` samples the same triangle split the mesh is built from. `ray` marches and bisects. |
| `state.rs` | `Game::new`, `new_mech` (the stock loadout, the AI, the feet, the springs), `start_mission`, `start_free_play`, palettes by time of day, the fog. |
| `deeds.rs` | What you did in the battle (each foe you brought down and how), the biggest of it with the two of you as you stood (`specs/29-legends.md`), and which city prints it, feeling how (`specs/28-printed-in-dots.md`). Only a record: it changes no fight. |
| `records.rs` | The six records the Hall of Legends keeps, what a battle's worth in each, and which it beat; and the odd things the tiny robots count (`Odd`), noted as they happen (`specs/29-legends.md`). |
| `mood.rs` | What the tiny robots make of the body you're in and of the other side's (`specs/20-the-crowd-answers.md`): cheering, kneeling, honours and fear, running and hiding. `crowd.rs` moves them. What lasts too: a city's devotion (`specs/22-moods-that-last.md`). |
| `city.rs` | Cities (`specs/13-furnace-and-surgeon.md`): the furnace and its metal, the ramp the robots climb to tip things in, the surgeon's cursor and its head that follows it (`specs/26-the-cursor.md`), stepping into a body within range (a demigod or the digger) and going back up, mending near home, the furnace solid. |
| `ore.rs` | Ore in chunks (`specs/19-ore-and-the-third-body.md`): the fields they lie in, how bare each one is and so how many robots can work it, where they stand round it, the drop when it's undermined, the nearest one still hidden. |
| `print.rs` | Placing and printing (`specs/13-furnace-and-surgeon.md`): the rings and spokes of plots, BUILD, the queue, the surgeon's arms printing layer by layer as the metal lets them, the temple solid; on `Build::Auto` (the default, DEVELOPER's BUILDING) each city queues what it needs itself (`auto`). |
| `raid.rs` | Flames, embers and raids (`specs/21-raids.md`): a city's flame stamped out and another lit in it, the orders demigods that think for themselves are under, the rival's raids and who defends. |
| `haul.rs` | Everything into the furnace (`specs/13-furnace-and-surgeon.md`, part 4): idle robots sent for rubble, the flattened and pieces of fallen demigods, and what each is worth. |
| `homes.rs` | A home's shape as the sim knows it (`specs/17-breaking-buildings.md`): its seed, a box for each storey by the storey's own number and its place in the stack (the look takes its sizes from here), its twelve plates round each storey, the dice they're thrown with. |
| `bite.rs` | Weapons against buildings (`specs/17-breaking-buildings.md`, part 2): what of a city a ray meets (every shot, and every look the AI takes), what a blow does to it (plates pushed in and knocked out, the temple, a panel of the wall), blasts, and what burning costs. |
| `wreck.rs` | Homes breaking a storey at a time (`specs/17-breaking-buildings.md`): a storey giving way (the pancake, off the top), a home flattened from the air, shacks broken; careful demigods eased round homes and their feet kept off the pads, fast ones wading through with a hitch; rubble falling and lying; fire and smoke out of a storey's holes (`smoulder`). |
| `under.rs` | The ground under buildings (`specs/17-breaking-buildings.md`, part 5): where `dig.rs` says it moved, a home drops into the hole and loses storeys, a temple cracks, a shack breaks. |
| `stress.rs` | The stress test (`specs/04-big-battles.md`, "The stress test"): CITY TEST's city, every home burning, every bed full, as many demigods as the game holds fighting through it; kept full each second (the fallen back in their slots, the metal, the robots, the fire). |
| `mark.rs` | What's pointed out, and so glows (`specs/25-the-glow.md`): up at a surgeon the body you'd step into, in the demo what its line is about, a furnace filling as you work at it. |
| `tour.rs` | The demo (`specs/23-demo.md`): the goals of one guided match, what to say next from wherever you are, and what is set out for it. The HUD draws the line. |
| `factory.rs` | Every building a factory (`specs/13-furnace-and-surgeon.md`): homes making robots while there's room and metal, the temple making the city's kind of demigod up to its cap. |
| `works.rs` | The factory city (`specs/27-the-factory-city.md`), for a city with `works`: its pipes as a tree from the furnace, what's fed and in what order, shops making parts, crews carrying them, posts and their miners, the temple bolting; laying, snapping and REMOVE. |
| `track.rs` | A factory city's surgeon: its track (a beam on legs: joints and runs, the shortest way over them, where its legs stand), its queue of jobs and STAY HERE, its arms at them, what the cursor is on, and the raiders that come to break things |
| `strip.rs` | A factory city's jobs as a strip: where you are in it, moving a job along, taking a building nobody has begun to go elsewhere, cancelling (drawn by the game's `striphud.rs`) |
| `layouts.rs` | Factory cities laid out ready, for the tests and the tools. |
| `update.rs` | One frame: the player's controls into the mech, the aim ray, the lock, the triggers by category, every mech's think and step, beams, collisions, objectives, shots, deaths, pulses, particles, debris, wrecks, the camera numbers' decay. |
| `geom.rs` | Frames, `muzzle_of`, `eye_of`, `center_of`, the upright-cylinder ray test, `ray_hit` (mechs, ground and buildings), `section_hit`, `lead_point`, line of sight. |
| `gait.rs` | Planted feet and the distance clock: the swing, the footfall, the pendulum body on its springs; `solve_knee` for the renderer. |
| `mech.rs` | `step_mech`: speed and the slope, the push and its decay, jets, gravity, the landing (dig-in, stomp), heat and the 100/45 shutdown, cooldowns, the springs, then the gait. |
| `feel.rs` | The body springs (squash, wobble, sag, inertia tilt), the camera bob, and `feel(g, event, ...)`: one call per event, one row of the table. |
| `combat.rs` | `damage` (sections, overflow to the torso, sparks, the clang, the AI's alert), `lose_section`, the death in beats, wrecks, `fire`, shells and bursts, volleys, `step_shots`. |
| `beams.rs` | Lasers charged and fired (`18-lasers.md`): the charge and its heat, the lance, the hot spots that glow and cool. TOASTER held: the target's melt (shared by every beam on it), its cone and heat, `cool_armour`. |
| `missiles.rs` | Tap to fire, hold to guide, let go to detonate; the blast's falloff and shove; `fire_cat`, `cycle_target`. |
| `fusion.rs` | The OOPS BUTTON: the scan (slack, grace, assist), the discharge (heat to 140, shutdown, feedback), the pulse that kills on arrival. |
| `melee.rs` | The punch (wind-up, hit frame, recovery), the stomp, `knock` (mass-scaled, with the aim jolt), the drawn pose. |
| `jets.rs` | Blast-off jets: charge, the lock and the aimed blast, the ring, the flight's steering and where it lands. |
| `dash.rs` | The dash (`specs/15-dash.md`): a hop on the jets the way the stick points, half the fuel, the feet tucked up; walking on with what it lands with; the shove into an enemy; a dashing tank for a demigod without jump jets. |
| `ai.rs` | Perception (sight, the react delay, the shout, lost contact), the profiles (baseline, harass, line, skirmish, sniper, brawler) as drivers and shapers, fire discipline by difficulty, `think`. |
| `effects.rs` | Messages, the particle pool, debris, `hit_sparks`, `explode`, scorches. |
| `voice.rs` | The cockpit voice's pools: a seeded pick, no dry line twice, one a minute. |

### How the pieces talk

- **`Game` is the one state object.** Only the sim mutates it; the renderer
  and HUD read it; input writes nothing to it directly (it makes an `Input`).
- **What you control is `Game::seat`** (`Seat`): your demigod (`Mech`, the
  cockpit), the digger (`Digger`), a city's surgeon (`Surgeon(city)`), or watching
  (`Watch`). The sim's controls, the app's camera (`App::follow_seat`) and the
  HUD each follow it, and `Game::parked` (watching, or in Free Play's DIGGER:
  your demigod is off the field and nobody targets it), `away` (up at a surgeon,
  or digging in a city game: it thinks for itself), `watching`, `digging` and
  `surgeon` read it. The digger itself is `Game::digger`, there whether or not you're in it.
- **Mechs are indices** (`MechId`) into `Game::mechs`, never references.
  The player is `Game::player`: index 0 (`PLAYER`) at the start, changed only
  by stepping into another of your demigods from a city's surgeon (`city.rs`,
  `specs/13-furnace-and-surgeon.md`); while you're up at a surgeon it is the one
  you were last in, thinking for itself. A mech stays in the list for the
  whole match (the dead become wrecks), so an index is good for the match.
  New ones are added during a city game (a temple's demigods: `factory.rs`),
  never removed.
- **`Input`** (`controls.rs` → `update`): `thr`, `turn`, `twist`, `pitch`
  (-1..1 rates), `twist_by`, `pitch_by` (radians this frame, from the gyro
  and the mouse), the held triggers by category, and the presses.
- **`Event`s** are how the sim asks for anything outside itself: `Say` (a
  voice line, maybe delayed), `Sfx` (a sound, positioned or your own),
  `Thump` (the feel table's bass, duck and rumble columns), `FusionSound`.
  The sim pushes them onto `Game::events`; the app drains them every frame
  into the synthesiser, the HUD's messages and the pad's rumble. The tests
  read them.
- **The frame** (`app/mod.rs`): poll the platform → map the raw state to an
  `Input` → `update` at a fixed 1/60 (up to four steps after a hitch, presses
  on the first only) → drain the events → the audio's loops follow the state
  → `Scene::render` → `draw_hud` → the screen on top → swap, with vsync.

### The data model

A **mech**: its chassis and body plan, team; position, `yaw` (the legs),
`twist` and `pitch` (the torso), `speed`, `throttle`, `heat`, `fuel`;
`hp` and `max` by section (`Sec::T`, `LA`, `RA`, `LL`, `RL`); its weapons;
the feet and the gait's clock and drawn body; the melt (the target's); the
fusion scan; the melee swing; the jets; the push and every spring; the AI.

**Weapons** have a kind (beam, shell, missile, fusion) and a category
(energy, ballistic, missile, fusion). Fire controls are by category. There
are no weapon groups by design.

**Chassis** hold speed, turn, sink, scale, the AI's range, accuracy and
profile, per-section hp, colours, the mechlab block (tons, frame, hardpoints
locked to categories, stock systems), fists, a body plan override, the unlock.

**Missions**: a biome, a seed, a time of day and weather, a ramp, the foes by
polar [bearing, distance] from the centre, the objective, the brief. Only
ELIMINATE is implemented.

## The game (`crates/game/src`)

| File | Role |
|---|---|
| `main.rs` | Arguments, then `App::new` and `run`. |
| `app/` | `mod.rs`: the effects sink (events into sound, voice text and rumble), starting a match, the fixed-step loop, the camera for what you're controlling (`follow_seat`), the menu's turntable. `prefs.rs`: the settings file. `menus.rs`: every screen but play. `tools.rs`: the command line (`Args`), the tools' set-ups (`--crowd-look`, `--ore-look`, `--dither-look`, `--city-look`...), the demo pilot and screenshots. |
| `platform.rs` | SDL: a 3.3 core context with vsync, the pad (hidapi for the Deck, so paddles, trackpad touch and the gyro come through), keyboard and mouse, rumble (the strongest buzz wins until it runs out). |
| `controls.rs` | `Raw` → `Input` and the menus' presses. Pure, with unit tests. The Deck layout is at its top. |
| `audio.rs` | The synthesiser in SDL's audio callback: oscillator and filtered-noise voices for the one-shots (the reference's recipes), the sub-bass thump through a soft clipper, the loops (hum, jets, servo, beam, sizzle, fusion scan) on a bus that ducks under impacts. No samples yet. |
| `gl.rs` | One shader through glow: a colour per vertex, one light, the palette's sky and fog, the ordered 4 by 4 dither that is the look (the ground, sky and fog onto the place's ramp; a mech's light in fifths; fog and fades by pixel), a 2D mode for the HUD. Meshes, instancing, screenshots. |
| `cockpit.rs` | The demigod's head round the eye, built in the view's own space and drawn with the camera: BARRY's porthole, ring and rivets, the dash's dials and lamps reading the machine, the maintenance tag on its springs. |
| `models/` | Detailed models built on the box models' joints, and the live pistons' anchors: `mechs.rs` (every demigod, their eyes and pupils), `digger.rs`, `robots.rs` (the tiny robots, posed and baked). |
| `anim.rs` | Drawn-only motion with a profile per chassis: arm swing and lag, foot roll, live pistons, the antenna's whip, the pods' bounce, recoil. Springs carried frame to frame. |
| `scene/`'s batch | A frame's drawing gathered by shape (each chassis's parts at two details, each effect lit or glowing) and flushed one instanced draw a shape; mechs past 120 m use their plain model. |
| `look.rs` | The look's table: a ramp of nine colours for each place at each time of day, and the tone range that spreads a place over it. |
| `mesh.rs` | The builder (cube, cylinder, sphere, tri), every chassis's parts ported from the reference's `mesh/mechParts.js`, the effect shapes, the terrain in 16 chunks, the sky dome, the wrecks. |
| `scene/` | `mod.rs`: the cockpit camera (kick, bob, shake, wobble, heat sway, squash, sag, the fall; the volley's nose camera), the world, each mech posed from its planted feet by IK, the cockpit's own arms, debris, wrecks, shots, beams, particles instanced by shape, shockwaves dithered away, the jets' landing ring. A file a subject, each its part of `Scene`: `mechs.rs` (each mech posed, the knocked-down, the ragdolls), `effects.rs` (particles, debris, shots, beams, glints), `digger.rs`, `crowd.rs`, `cities.rs`. |
| `hall.rs`, `hallway.rs`, `app/hall.rs`, `scene/hall.rs` | The Hall of Legends (`specs/29-legends.md`): what's kept on disk; the hall as a place, you in it and the other robots; walking it and opening a page; drawing it. No match runs in it. |
| `hud.rs`, `font.rs` | A 5 by 7 pixel font as quads, lines and arcs as quads; the ring (heat, jets, speed, the damage diagram), the weapons by category, the radar, the crosshair, the target's brackets, the compass, the messages, the dithered flashes. |

## Releases

Every push to `main` that passes the checks runs the `release` job in
`.github/workflows/deck-rs.yml`: `tools/build-release.sh` inside Valve's Steam
Runtime 3 SDK container (glibc 2.31, older than any SteamOS 3), then the
package and its SHA-256 replace the `deck-rs-latest` pre-release. On the Deck,
`tools/stompy-launch.sh` compares that checksum with the installed one,
downloads and verifies a new build, swaps it in whole and starts the game;
offline or on any failure it runs what it has (docs/deck-setup.md). The
repository is public (the owner, 2026-12-04: "Ill keep github public for now
since i only have one or two people testing it"), so the launcher can fetch
from the release's public address with no token. With a read-only token kept
on the Deck (`~/.config/stompy-rs/github-token`, from when the repository was
private) it fetches through the GitHub API instead, and keeps working if the
repository goes private again; if the token fails, it tries the public address
too. The package carries the launcher, which swaps its own newest copy in
after an update (never in a checkout of the repository); `tools/test-launch.sh`
checks all of it, in CI. The Windows launcher has no token and would stop
updating if it went private (docs/testers.md). CI runs the Rust checks on
pull requests and on main, and the deprecated web version's workflows only
when something outside `deck-rs/` changes: set up to stay within a private
repository's Actions minutes, which a public one doesn't count.

A Windows build for testers is built and tested on Windows on pull requests
and on main, with SDL's own `SDL2.dll` (pinned and checked), and on main
replaces the `windows-latest` pre-release (docs/testers.md). It is published
on its own: a Windows failure never holds back the Deck's build.

## Invariants you must not break

- **Feet never slide.** A planted foot's world position is fixed until it
  lifts; swings land where the rest spot will be at touchdown. The gait
  clock is distance, not time. A test walks every chassis and checks it.
  **One exception, the owner's** (2026-11-28): a mech thrown by a wrecking
  ball skids when it lands, and its feet slide with it until the shove dies
  down (`Mech::skid`); then they plant again.
- **Ground queries match the mesh.** On the old height map,
  `Terrain::height` and `build_terrain_chunk` use the same triangle split.
  On the diggable ground (`specs/09-ground.md`) the height comes from the
  same corner densities the surface is drawn from, within a fraction of a
  cell (a test walks on it).
- **Mechs are vertical cylinders** for hits. Sections are routed by height
  and lateral offset in torso space.
- **Melt belongs to the target**, shared by every beam on it (only TOASTER melts; lasers are charged and fired, `18-lasers.md`).
- **Heat 100 shuts the reactor down, 45 restarts it.** The fusion cannon
  deliberately jumps heat to 140.
- **The sim has no dependencies.** Adding one to `crates/sim/Cargo.toml` is
  the one change that needs the most justification.
- **`dt` is a fixed 1/60.** Nothing depends on frame count for timing.
- **Everything visible is a polygon.** No textures, no blending; fades are
  shrink, colour toward the fog, or the dither.
- **The dither is the look.** The ground, the sky and the fog are drawn in
  the place's ramp only; mechs and effects in their own colours. Anything
  new that is ground (a crater, a prop) is drawn as world; anything that
  moves keeps its paint.
- **Balance numbers change only in issues about balance.**

## Checks

```
cargo test --workspace                          # the sim's tests and the controls' tests
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo build --release                           # target/release/stompy
```

The sim's tests cover: the data merges and the tonnage budgets, feet never
sliding on all six chassis, the distance clock, heat and shutdown, the melt,
sections and sitting down, the death beats, the autocannon, the shove by
mass, the stomp, the fusion discharge and its slip, the jets, the missiles'
lock and guide, springs, every feel row, reduced motion, knockback's aim
jolt, the sag and overshoot, the AI's heat cap on each difficulty, line of
sight, the heavies' line, the harasser's flip, the punch on HARD, the
missions' starts, and the tone rules on every brief and voice line.
