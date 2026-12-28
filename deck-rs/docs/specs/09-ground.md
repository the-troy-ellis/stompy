# The ground: dug, bored and built on

| | |
|---|---|
| Status | Proposed (2026-11-29; the owner: "write the ground spec", after talking it through). **Part 1 (measure) built**, measured on the Deck (2026-11-30). **Part 2 (the grid under play) built** (the owner: "Start part 2"), played on the Deck. **Part 3 (materials and layers) built** (the owner, 2026-11-30: "Go ahead and do different materials next"). **Part 4 (the digger) built** as a placeholder (the owner: "Work on the next step"). **Deck check: open** for parts 3 and 4. |
| Milestone | P2, the engine, part 3 (`../parity.md`) |
| Depends on | the browser version's `specs/18-voxel-ground.md`, `27-fine-dig.md` and `29-ground-4m.md` for what they learned; `04-big-battles.md` (the ground's budget, the dig table); `06-knockdown.md` (falling into a pit); `07-crowd.md` (cultists in the tubes); `08-buildings.md` (streets and plots); `../world.md` (the digger) |

> **Since 2026-12-28** (the clean-up, `../roadmap.md`): only the new ground at 2 m, and the camera at 45°, are left. The old
> ground, 4 m, the ground test and the other cameras, and the DEVELOPER switches
> and flags for them, are history here.

## Summary

The ground stops being a height map and becomes something you dig into,
bore through and build on. It is made of materials in layers you can read:
sand, earth, rock, ore seams, bedrock, paving.

Its main user is **the digger**, the demigod that can't really fight and is
all about satisfying movement (the owner):
- it rolls, dives under, holds a depth, pops out and digs;
- the tunnels it rolls through become **tubes** it can shoot through later;
- its cultists carry ore home through the same tubes.

The same ground gives the cities their **streets** and level plots, and gives
big weapons their craters.

The reference for the feel (the owner): a game whose digging handles very
nicely. In it, every hit visibly changes the shape, every material looks,
sounds and breaks differently, digging is how you get about, and digging
finds things.

## Now

- The ground is a height map: 96 × 96 cells of 24 m, 2.3 km a side, from
  value noise, flat round the start (`sim/terrain.rs`).
- `Terrain::height` samples the same triangle split the drawn mesh uses, so
  mechs stand exactly on what's drawn (an invariant).
- It is drawn in 16 chunks built once at the start (`mesh.rs`,
  `build_terrain_chunk`), in the place's ramp with the dither.
- Nothing digs. Hits leave scorch marks.

## Kept from the browser version

What it learned, and the owner approved there:

- **Density on the corners of a grid, drawn with surface nets.** One vertex
  per crossed cell, one quad per crossed edge, flat-shaded. That gives
  faceted, chunky ground that suits the look: not cubes, not smooth.
- **4 m cells** (its spec 29: 8 m distorted digging too much). Over today's
  map that's 576 × 576 cells, about 300 m tall from a bedrock floor.
  - Stored in chunks of 16 cells (64 m). A chunk that's all solid or all
    empty is just a flag, so memory follows what's been dug.
- **Fine 2 m patches where you dig** (its spec 27), so each bite is round
  and crisp. **Changed: they stay fine for good** and don't settle back to
  4 m after 15 s, as the reference game keeps its holes as dug, and so
  tubes keep their round walls. When the ground runs out of room, the
  reclaiming takes some back (below).
- **Rebuilding off the sim.** The sim changes the grid; the game remeshes the
  chunks it touched on a worker thread, nearest first, a few a frame, with
  the far ground at a coarser step past about 300 m.
- **Asking the ground.**
  - A top-surface height map serves feet and movement, redone only where the
    ground changed. What you see is what you stand on, so the invariant
    holds.
  - A ray steps through the grid for sight, shots and beams.
- **Falling ground.** Ground cut free from the land falls and shatters, and
  an overhang too long for its section snaps (its torque rule). The checks
  are capped a frame.
- **The AI's way about**: a coarse 32 m nav grid of open and blocked squares,
  remade where the ground changed.
- **Only big weapons and diggers dig** (the owner, `04-big-battles.md`, with
  its table of radii). Everything else scorches.

## Changed, and why

- **The digger replaces the browser's hold-to-dig construction mech**
  (`../world.md`, the owner's picture). Below.
- **Tubes.** Tunnels persist as lined tubes with a recorded path, for fast
  travel, shared with the cultists (the owner). New.
- **Materials in layers**, from the talk about the reference: the browser
  had only ground with ore and dirt counted per corner. Each corner now has a
  material, each with its own look, sound, hardness and debris.
- **Sand slumps.** It flows back into holes over a few seconds, so a tunnel
  through sand caves in behind you, leaving a trench. Rock holds its shape.
- **Streets and plots** for the cities (the owner: streets are part of the
  ground work).

## The materials

All in the place's ramp (the look's invariant: the ground, sky and fog only
in the ramp). Materials are told apart by where they sit on it and by their
facets, not by new colours.

| Material | Where | Digs | Look and sound |
|---|---|---|---|
| Sand | the top layer in the desert, dunes | one bite; slumps back | the ramp's light end; a soft hiss, a spray |
| Earth | under the sand, most of the volume | steady | mid-ramp; a thud, clods |
| Rock | deeper, outcrops, mesas | several bites; cracks first so you see progress | the dark end, banded; a crack, chips |
| Ore seams | veins through earth and rock | as their host | glinting: small sparks in the ore's own colour (an effect, so its own paint) on any face that cuts a seam. The reveal. |
| Bedrock | the floor | never | the darkest; a dull clank |
| Paving | streets and plots | like rock | a lighter band, cut in tiles |

**Layers.** A cut into a hill shows strata: bands of sand, earth and rock
along the ramp, with seams through them.

**Each place has its own layer recipe.** Ice over rock on the glacier;
basalt and rich seams on the volcanic plain; earth over old scrap in the
forest.

## The feel of a bite

Thunk is the top pillar, so every bite pays off:

- the shape changes where you hit;
- chunks fly as debris lumps in the material's colour;
- dust bursts;
- a sound and a feel row per material: `bite_sand`, `bite_earth`,
  `bite_rock`, `crack` (a rock bite that hasn't broken through yet),
  `bite_ore` (with a bright chime).

Big weapons' craters use the same bites at their radius. Ground that falls
lands with the `collapse` row; a fine patch settling uses `settle`.

## The digger on the ground

From `../world.md` (all the owner's). Its look and name come later; here is
how it moves.

- **Third person.** The camera trails behind. Underground it follows inside
  the tube just bored, which is open space, so it sees the digger ahead.
  Ground between the camera and the digger at a bend turns see-through with
  the dither.
- **Rolling** freely on the surface, a ball with momentum: faster downhill,
  launching off lips.
- **Diving in** where it rolls into the ground hard enough (or on B).
- **Underground it holds its depth** while the stick steers.
  - A rises a layer, B sinks a layer (about 4 m).
  - A tap steps one layer with a thunk as it settles; a hold keeps rising or
    sinking.
  - (As built since: the right stick tilts its digging up and down instead
    of the layer steps; see part 4.)
  - **A at the shallowest depth bursts it out of the ground**: earth sprays,
    it unfolds in the air and lands with the biggest thunk it makes (`pop`).
- **Boring.** Rolling underground carves a round tunnel about 6 m across.
  Sand caves in behind it into a trench; earth and rock hold, and become a
  tube.
- **Popped out** it digs with its claws or shields: scoop bites that chain
  in a rhythm, and pits.
  - **Its only attack**: dig a pit or bore a tunnel under an enemy demigod,
    and the ground gives way. It falls in, knocked down (`06-knockdown.md`).
- **How it feels.** Momentum and chaining, like a skating game: roll, dive,
  rise, pop, slide, dig. Sand is quick and loose, earth steady, rock judders
  and slows it, and ore glints as it passes.

## Tubes

- **What one is.** Each tunnel through earth or rock becomes a tube: the
  carved space in the grid, a lining (ribbed rings in the cultists' Bauhaus
  style, a lamp now and then), and its path, recorded as a line of points.
  Where tubes cross, they join.
- **Shooting through.** Roll into a tube's mouth (or a broken wall into one)
  and the digger snaps onto its path and shoots along it at speed, rings
  flashing past.
  - At a junction the stick picks the branch.
  - At the far end it launches out of the mouth.
  - The `tube` feel: a rising whoosh, a thump at each junction, a burst at
    the end.
- **The cultists' ore road** (the owner). Cultists carry ore home through
  the tubes, a lamp each, so you see them coming. Shoot through and you may
  squish your own: a crunch inside the whoosh, an honour, a gatherer fewer.
  A good network, from the seams to the temple, is a faster harvest.
- **Drawing a tube** is the ground's own surface (the hole) plus the lining,
  instanced along the path like everything else.

## When the ground runs out of room: the reclaiming

The owner (2026-11-29): something like an event in another game that
resets its world when memory runs out, made part of the world. "Some
tunnels get reclaimed and cultists currently in that tunnel get killed."

Dug ground costs memory and remeshing for as long as it stays dug. When it
nears its budget (measured on the Deck in part 1), **the ground reclaims
some of what was dug**, as an event in the world, not a loading screen.

- **The warning.**
  - A low rumble builds across the whole map for about 30 s.
  - Dust sifts from the ceilings of the tunnels to be reclaimed, and their
    lamps flicker.
  - The place's light shifts along its ramp toward its darkest end (the
    dusk-to-night blend we already have).
  - Cultists who notice run for the mouths.
  - The cockpit voice, flat: `The ground is settling.`
- **The reclaiming.**
  - The chosen tunnels slump shut and fill, and old craters round off back
    into plain ground (the browser's settle, now everywhere at once), with
    a deep `reclaim` thump felt anywhere on the map.
  - **Cultists still inside are taken**: ore to ore. They aren't honoured by
    a foot, they're returned to the ground, so the cultists' reverence and
    the dry humour both fit.
  - After it, the light comes back and the voice: `Contents have settled.`
- **What it takes: whatever a digger hasn't been through lately** (the
  owner: "The digging demigod protects the tunnel by going through it.
  Tunnels that haven't been visited by a digger recently are most at
  risk").
  - Each tube (and each stretch of dug ground) remembers when a digger last
    passed through it. The longest unvisited go first.
  - Cultists walking it don't protect it; only a digger does. So shooting
    through your network is upkeep: the digger's patrol keeps the roads
    open.
  - **Only its own city's digger counts** (the owner). A rival's digger
    shooting through your tube doesn't protect it, and yours doesn't
    protect theirs.
  - **A tube shows its age** (the owner: yes), so you can see which need a
    run. Its lamps dim and dust gathers as the time since its own digger
    last came through grows, and a run through it brightens it again.
  - Never more than it needs to get back under budget, and never a tube
    you're in at that moment.
- **Counted**: the debrief and readout show RECLAIMED (a placeholder word).
- **Named by the cultists**, in the naming concept (`../world.md`): a worn
  warning label. Candidates for the owner: SETTLA, from CONTENTS MAY
  SETTLE; GRUNDMASETL, from GROUND MAY SETTLE.

## Streets and plots

- **A street** is a strip of paving cells, levelled to a gentle grade.
  - Demigod avenues are about 12 m wide; cultist lanes are one cell (4 m).
  - Through a dune or a hill a street runs in a cutting: the digger's work,
    or the city's.
- **A plot** is a levelled square of paving for a home. Homes front onto the
  streets.
- **Footsteps** leave potholes in paving, which the cultists patch over time
  (`08-buildings.md` and `07-crowd.md` do the patching).
- **As built (2026-12-06)**: a city's site is levelled and its streets laid
  when it is founded (`Grid::level`: each column cut or filled to its new
  height, the top solid corner laid with paving on a street; `08-buildings.md`, "Streets"). Paving is coloured
  between the ground's top and its middle colour, so it reads as part of the
  ground. The plots' pads are drawn, not ground, for now: a pad a hand high
  is less than a corner of the ground. No potholes yet.

## How it's built

- **Sim** (`crates/sim/src/ground.rs`, replacing the height map; no
  dependencies, deterministic):
  - the chunked corner grid: density and material;
  - the top-surface height map;
  - the ray;
  - bites: a sphere or a capsule at a point, by material hardness;
  - the tube record (paths, junctions, mouths);
  - falling ground with its caps;
  - the nav grid.
- **Game:**
  - the surface-nets mesher on a worker thread (std only);
  - chunk meshes swapped in when ready, the far ground at a coarser step;
  - the materials' ramp bands and the ore's glints;
  - the tube linings in the batches;
  - the digger's camera.
- **Invariants:** feet still never slide; the ground queries still match the
  mesh; still polygons only, in the ramp.

## What it should cost (to measure first)

The budget from `04-big-battles.md`: the ground's work under about 3 ms a
frame in a big battle with craters.

The digger adds its own load: boring at full speed touches one or two
chunks a frame.

The browser version rebuilt a 128 m chunk in 2.8 ms on a phone in
JavaScript; Rust on the Deck should do a 64 m chunk well under that, but
that is to be measured, not assumed:
- remeshing a chunk;
- boring a tube at speed;
- a crater;
- memory for a dug-up map;
- the first build at load.

## Part 1, as built: the measurements

The diggable ground standing alone. It is not what the game plays on yet:
`terrain.rs` still is.

- **The grid** (`crates/sim/src/ground.rs`):
  - corners `cell` metres apart, each a density in 64ths of a cell and a
    material;
  - chunks of 16 corners a side; a chunk wholly solid or wholly empty is
    only a flag, its corners worked out when it's first dug;
  - layers: sand (3 m), earth, rock, ore seams through the earth and rock,
    and bedrock from 60 m under the surface;
  - `carve` digs a sphere or a capsule (bedrock holds) and marks the chunks
    to redraw;
  - the top of each column is kept for feet;
  - the density at any point is blended from its eight corners, so what is
    solid matches what is drawn;
  - a ray for sight and shots.

  Tests: it matches the terrain until dug, the layers, a bite, bedrock
  holding, a tunnel under the surface, a ray, memory.
- **The surface** (`crates/game/src/surface.rs`): surface nets,
  flat-shaded, CPU only. Each face takes the natural layer just inside it,
  so a layer thinner than a cell still reads (sand on top, strata in a
  cut). Tests: undug ground is drawn on the surface facing up, two
  triangles a cell or so; a shaft shows walls and a floor.
- **The measurements** (`crates/game/src/groundbench.rs`):
  - DEVELOPER, GROUND TEST on the Deck, or `--ground-test` from the command
    line;
  - the lines are saved as `~/.config/stompy-rs/ground-test.txt`;
  - `--ground-obj file [cell]` writes a dug patch out to look at.
- **Looked at**: a tube bored under the ground that bursts out, a crater
  and a shaft, at 4 m and 2 m, drawn from the file; the tube shows in a
  cutaway, the strata in the shaft.

**On the Deck** (the owner's run, 2026-11-30; 8 threads), against the build
machine:

| | Deck | Build machine |
|---|---|---|
| A chunk's redraw | 0.31 ms, worst 0.64 | 0.21 to 0.28 |
| Boring at full speed, redraw a frame | 1.6 ms, worst 3.3 | 1.0, worst 2.2 |
| A 6 m crater | 2.0 ms, worst 5.4 | 1.1 to 1.3, worst 3.6 |
| 2 m boring | 1.65 ms, worst 3.5 | 1.4 to 1.7, worst 8 |
| Sight rays | 10.5 µs each | about the same |
| The grid at load | 1.8 s | 1.1 to 1.4 s |
| Memory | 16.4 MB | the same |

The Deck is about 1.3 to 1.5 times slower a core. Averages fit; the worst
frames (3.3 ms boring, 5.4 ms a crater) are over the ground's 3 ms. So the
rebuilding goes on worker threads (part 2). Fine 2 m ground is affordable.

**On the build machine** (one core about the Deck's; two runs, the range):

| | 4 m |
|---|---|
| The whole map's grid | 576 × 64 × 576 corners; 1,984 of 5,184 chunks stored; **16.4 MB**; built in 1.1 to 1.4 s |
| Its first draw | 0.43 to 0.56 s on one thread; 905,000 triangles |
| A chunk's redraw | **0.2 to 0.3 ms**, worst 0.7 |
| Boring at 20 and 40 m/s, a 6 m tube | dig 0.01 ms a frame; redraw **about 1 ms a frame** (3.6 to 3.8 chunks), worst 2.2 |
| A 6 m crater (OOPS BUTTON's) | 1.1 to 1.3 ms, dig and redraw, worst 3.6 |
| A 3.5 m crater | 0.9 to 1.0 ms, worst 2.1 |
| 2,000 sight rays of 500 m | 17 to 22 ms in all: about 10 µs a ray |
| Memory after 400 m of tube and 60 craters | +5 chunks: digging near the surface is nearly free |

| | 2 m, over 512 m |
|---|---|
| The grid | 371 chunks, 3.1 MB, built in 0.2 s |
| Boring at 20 m/s | redraw 1.4 to 1.7 ms a frame (6 chunks), **worst 8 ms** |
| A 6 m crater | 2.2 to 2.8 ms, worst 5.4 |

**What it says.**
- **4 m holds comfortably.** Boring at full speed, the digger's redraw is
  about a third of the ground's 3 ms budget, even on the main thread. A
  crater fits too.
- **2 m is fine on average, but its worst frames would hitch** on the main
  thread. So the redraw goes on a worker thread (the Deck has eight), with
  a cap a frame, nearest first, as the spec planned. The Deck has the
  cores for it.
- **Memory is no worry**: the whole map is 16 MB, and digging near the
  surface adds almost nothing. The reclaiming will only matter with 2 m
  ground over large areas, or bigger maps.
- **To speed up in part 2:**
  - the ray: step through cells and skip whole empty chunks;
  - the grid's build at load: work out a chunk's materials only when it is
    first dug;
  - chunks redrawn only because a neighbour changed: often more than
    needed.
- **The Deck's numbers decide it**: they go in this table from the
  owner's run.

## Part 2, as built: the grid under play

The owner: "Start part 2". The game now plays on the diggable ground by
default.

- **The ground is still one type.** `Terrain` keeps its height map as where
  the ground starts, and holds the grid (`Terrain::with_grid`, 4 m over the
  whole map). `height` and `ray` answer from the grid, so feet, the gait,
  jets, sight, shots, the AI and the ragdolls all work on it unchanged.
- **`Game::grid_ground`** is kept when a match starts, like the difficulty.
  The game turns it on, and the tests turn it on where they need it.
- **The grid, faster:**
  - a corner's layer is worked out only when asked (from where it is), so
    the grid at load went from 1.1 s to 25 ms on the build machine;
  - a chunk's rebuild went from 0.25 to 0.14 ms;
  - the ray strides over open ground by half its height above the top of
    the ground, then bisects for the surface: three times faster.
- **Craters** (`crates/sim/src/dig.rs`). Only big weapons dig: the browser
  version's approved table, for the owner to adjust.
  - BIG BONKER 3.5 m and ANGRY ZAPPER 4 m, where the shell lands.
  - The OOPS BUTTON's pulse, 6 m, under the mech it kills.
  - A mech's death blast, 5 m by its size and at most 7 m, under it.
  - The rest scorch, as before.
  - Clods of the ground fly out.
  - Feet over the hole drop straight down onto what's left (feet never
    slide), and a mech over it falls in under gravity and lands with the
    landing's feel.
  - On the old height map nothing digs.
- **Falling ground** (`Grid::drop_islands`). After a dig, a box round it
  (grown two cells) is flooded from its sides and floor through solid
  corners. Whatever isn't reached is cut free: it's removed and falls as
  debris with a thump. Bounded by the box; a box over 48 cells a side is
  skipped.
- **Drawing it** (`crates/game/src/groundgfx.rs`). The ground is drawn in
  256 m squares, one draw each:
  - **Near the eye** (within 280 m), in full detail. Each chunk's surface
    is built on worker threads (up to 4) from a copy of its corners, and
    joined into the square's mesh.
  - **Further out,** a light mesh of the top of the ground on a 16 m step
    (a crater still shows as a dip), a metre low so the seams tuck under.
  - Each frame it compares every chunk's version with what it drew and
    sends the changed ones off. A square is drawn again when any of its
    chunks comes back; one a frame behind is drawn while the newest is on
    its way.
  - At load, the near squares are built across the threads at once, so
    nothing pops in. Detail is dropped for squares that move out past 440 m.
  - It's in the old ground's colours, by height and slope, with a little
    grain. Earth is darker, rock and bedrock darker still, so a crater's
    walls read.
- **On the build machine** (software GL; the Deck's to measure), the same
  view:

  | | Old ground | New ground |
  |---|---|---|
  | Draws a frame | 52 | 79 |
  | Triangles | 24,000 | 69,000 |

  Before the squares it was 751 draws and 420,000 triangles.
- **On the Deck** (the owner, 2026-11-30): a battle of 256 mechs on the
  new ground, mostly locked at 90 fps with a couple of dips to 88, the
  drawing about 1.2 to 1.5 ms a frame; **2 m and 4 m about the same** (the
  owner). So **2 m is the default** (it looks clearly better: rounder
  craters, smoother hills), and 2 m only where dug isn't needed: the whole
  map at 2 m is simpler and as fast. DEVELOPER, GROUND DETAIL can still
  pick 4 M.
- **DEVELOPER, GROUND DETAIL: 4 M or 2 M** (the owner, 2026-11-30: "Yes add
  the 2m switch"; `--fine-ground` for the tools). The whole map at 2 m:
  the simple way to fine dug ground, to see whether the Deck holds it
  before building 2 m only where dug. It did (below); now the default.
  - Memory and load go up (about 32 MB; a fraction of a second).
  - Squares stay 256 m, so the draws are the same.
  - Near triangles about three times as many: 203,000 against 70,000 in
    the same view on the build machine.
  - If the frame holds on the Deck it may be all the fine ground needs;
    if not, 2 m only where dug (the spec's plan) comes next.
  - A test walks on it and digs a crater: a deep middle, a rim near the
    old surface.
- **DEVELOPER, GROUND: NEW or OLD**, to compare or fall back (`--old-ground`
  for the tools). `--craters N` blasts N craters ahead of you during the
  first seconds of play, to look at.
- **Tests:**
  - feet stand on the new ground while walking and never slide;
  - only the big guns dig, and a cannon shell scorches;
  - a mech over a new crater falls in and lands, and on the old ground
    nothing digs;
  - ground cut free falls;
  - the fast ray agrees with the old one;
  - dug ground is watertight across chunks (no edge left open).
- **Not yet:**
  - the AI's way round obstacles (open ground and craters don't need it;
    tunnels will);
  - the overhang rule (only ground cut wholly free falls);
  - a wreck's ammunition digging.

## Part 3, as built: materials and layers

> **2026-12-22:** the ore seams below are gone, with their glints and the
> `biteOre` row. Ore is chunks buried in the ground
> ([19-ore-and-the-third-body.md](19-ore-and-the-third-body.md)).

The owner: "Go ahead and do different materials next."

- **Each place has its own layers** (`ground::layer`), all with bedrock
  60 m down:

  | Place | From the top down | Ore seams |
  |---|---|---|
  | The desert | sand (about 3 m), earth to about 22 m, rock | through the earth and rock, from 8 m |
  | The glacier | snow (about 2.5 m), ice to about 18 m, rock | fewer, in the rock only |
  | The volcanic plain | ash (about 2 m), basalt to about 30 m, rock | rich, from 5 m |
  | The forest | earth, a 3 m layer of old scrap about 7 m down, earth, rock | through the earth and rock, from 10 m |

  Each layer's floor wanders a few metres, so cuts aren't ruled lines.
  Snow, ash and sand are **loose**; the rest hold.
- **Told by how light or dark it is** (`ground::tint`), in the place's ramp:
  loose ground is the surface's own colour, earth darker, ice a little
  darker than snow, old scrap darker than earth, rock darker still, basalt
  darker than rock, bedrock the darkest, ore a little brighter than its rock.
- **Strata.** Earth, ice, scrap, rock and basalt are drawn in bands about
  2.5 m thick that wander a little (`ground::band`), alternately 15% lighter
  and darker, so a pit's walls show stripes down to the floor.
- **Ore glints.** The mesher keeps a point on every face that cuts a seam.
  Within 140 m, on faces turned to the eye, each flares now and then as a
  small star in the ore's own colour, at its own beat (an effect, so its
  own paint; at most 400 a frame).
- **Loose ground slumps** (`Grid::settle`, fifteen times a second). A loose
  corner with nothing under it falls a cell; one with nothing beside it and
  under that side slides down that way. So:
  - a crater's rim in sand slides in to about 45° and the sand lies in the
    bowl (it keeps its colour: a corner can carry a material laid over the
    natural layers);
  - a tunnel through sand caves in to a trench; one through earth stays a
    tube.

  Only the corners next to what a dig emptied, and next to what then moved,
  are looked at, so it costs what moves: 0.16 ms a step after 20 craters at
  once on the build machine (worst 0.57). Feet on ground that moved go
  straight onto it again, up or down (feet never slide).
- **A bite feels like what it bit.** A crater samples what it's about to
  take and plays its row and sound, felt by distance (gone at 150 m):

  | Bite | Row | Sound | Clods |
  |---|---|---|---|
  | Loose (sand, snow, ash) | `biteSand` | a soft hiss | a spray of small ones |
  | Earth | `biteEarth` | a thud | clods |
  | Rock, ice, basalt | `biteRock` | a crack, then chips | fewer, bigger chips |
  | An ore seam | `biteOre` | rock's crack and a bright chime | chips and sparks in the ore's colour |
  | Bedrock | `biteBedrock` | a dull clank | chips |
  | Old scrap | `biteScrap` | a clang and a rattle | clods |

  Clods are the material's colour. Ground cut free comes down with
  `collapse` and a low rumble; sand starting to slide hisses softly with
  `settle`.
- **The measurements** gained a line: the sand settling after the craters
  (`--ground-test`).
- **For the tools:** `--place N` plays free play in place N, and
  `--pit-cam` watches the first of the `--craters` from above it. Every
  other crater digs the first one deeper, so its walls show the layers.
- **Tests:**
  - each place has its own layers, with richer seams on the volcanic plain
    than on the glacier;
  - a hole in sand slumps and one in rock stands;
  - a tunnel through sand caves in and one through earth holds;
  - a crater sounds and feels like what it bit, and far off it's heard but
    not felt;
  - each place digs its own layers in play;
  - sand slumps into a crater and the feet on it follow it down;
  - a cut through an ore seam glints and one through earth doesn't;
  - a cut face shows bands, and each layer down is darker.
- **Not yet:**
  - rock that cracks before it breaks: that's the digger's bites (part 4);
    craters break it at once;
  - the reclaiming: it takes back tunnels, so it comes with the tubes
    (part 5);
  - fine 2 m patches: the whole map is 2 m now, so there's nothing to
    settle back;
  - paving: with the streets (part 6).

## Part 4, as built: the digger

The owner: "Work on the next step". A placeholder you can play, to feel the
movement before its look and name are settled (`crates/sim/src/digger.rs`).
Free play, DIGGER: ON (developer mode) puts you in it instead of your mech,
which is parked off the field where nobody targets it. It's a sandbox: the
digger can't fight, so it never ends. The controls are in
`../controls.md`.

- **Its speeds, slowest to fastest** (the owner, 2026-11-30: "I want the
  tunnels to be the fastest way for the digger to travel. Slowest to
  fastest for the digger: digging, rolling on the surface, rolling through
  the tunnels"):

  | | Top speed | How quickly it gets there |
  |---|---|---|
  | Digging (boring) | 43 km/h, by what's ahead: 47 in sand, 39 in earth, 27 in rock | 9 m/s² |
  | Rolling on the surface | 72 km/h; downhill up to 115 | 11 m/s² |
  | Rolling through its tunnels, buckets in | 122 km/h; downhill up to 150 | 18 m/s², and a third of the drag |

  So once a tunnel's dug, it's the quick way back: dig slow, travel fast.
  A test checks the order: 10.8, 20.1 and 34.3 m/s with the stick full
  ahead for five seconds.
- **Rolling.** A ball with momentum:
  - the stick pushes along where it faces, up to its speed (above);
    downhill it goes faster;
  - it grips, swinging its roll round to where it faces;
  - it launches off lips;
  - let go and it slows; slow, it unfolds and stands, even on a slope;
  - A hops.
- **Digging, one way everywhere** (the owner, 2026-11-30, after playing:
  "the digging depth should be controlled by the right joystick instead of
  the a and b buttons so you have finer control of the angles", and "there
  is a bit of a disconnect with the digging and raising and lowering
  digging. There are situations where maybe the angle is steep and im not
  able to dig up or down just slowly in standard digging"). The layers and
  the separate digging up a wall are gone; with the buckets out it always
  bores the way it faces, at an angle the right stick sets.
  - **The angle:** the right stick up digs up, down digs down, in
    proportion, as steep as 66° at full tilt; centred, it bores level and
    holds its depth. The angle follows the stick at 126° a second, so its
    tunnels bend rather than kink. Mouse and keyboard: the mouse up and
    down moves it and it stays there until the buckets go in; Up and Down
    hold it like the stick.
  - **Going in** (the clunk, `layer`, and a bite of what's ahead):
    - pushing into a wall or bank, at any speed: it bores into it at the
      stick's angle, up it, level into it or down; out of a pit, it's the
      stick tilted up and pushing on;
    - the right stick tilted down past about 17°, on the ground: it digs in
      where it is at that angle;
    - B on the ground: a dive. Earth sprays where it goes in and it goes in
      steeply (52°, 12 m/s) until it's 6 m down, then takes the stick's
      angle;
    - slamming into a steep bank;
    - RT pressed again in a tunnel: it bores on from where it is.
  - The left stick steers and pushes: it eases to the stick's speed, slower
    to lose it than to gain it, so going in at speed carries.
  - **Coming out:** digging up through the surface, with open sky over it
    and nothing more in front to dig, it comes out with the speed it had and
    a little hop, a small crater at the mouth and a half-size `pop`. A
    bursts it straight up and out from any depth (`burst`): a chimney up
    through the roof, a spray of what was over it, thrown up 15 m/s, and it
    lands with `pop`, the biggest thunk it makes. Into open space with
    nothing ahead or under it (a pit, a cliff), it falls.
  - Bedrock (60 m down) stops it; it has to angle up.
- **Boring.** A tunnel 6 m across behind it, with what that cuts free
  falling, and the sand caving in behind it (part 3). What's ahead sets the
  pace: loose ground 1.1, earth 0.9, scrap 0.8, rock and ore 0.62 of its
  top speed of 43 km/h, and its own tunnel 1.15 (with the buckets in it
  rolls its tunnels far faster). Grains of boring sound
  and rumble in the material's own voice, quicker the faster it goes; rock
  judders hardest. Coming into an ore seam chimes.
- **Scooping** (a punch button): a bite with the shields ahead and down, or straight
  down when standing (pits). Pressed again 0.12 to 0.75 s after the last
  they chain, each bite bigger (2.7 m to 4.2 m) up to four, with a lunge
  into it when moving; mashing faster doesn't count. It still scoops
  dropping into its own pit, so a chain digs straight down.
- **Its attack (at first its only one; ramming and slam pits came later,
  below):** a demigod whose planted feet drop 2 m or more when
  the ground under it gives way goes down (`06-knockdown.md`): under the
  digger's own scoops and dives, its tunnels, and sand settling. A big
  weapon's crater still only drops it in.
- **The camera** (`crates/game/src/digcam.rs`). On the surface, 16 m behind
  and 6.5 m up, never under the ground. Underground, 10 m back along the
  trail it bored, inside the tunnel. The right stick swings it round (since
  2026-12-01 it holds there and then follows lazily; see "Steering, speed
  and surfing" below). The thunks drop and shake it.
- **The model** (the owner, 2026-11-30, after playing the first version:
  "the center of the sphere should look like a strip mining wheel... It
  digs by spinning that wheel and scooping. The two arms are the wheels it
  rides on that raise or lower the center body to dig up or down").
  Then a sphere of two rolling halves with the bucket wheel round its
  middle (the owner: "more sphere like... roll but the center buckets
  spin"); then an armadillo, which was "too animal like". Now (the owner,
  with a photo of the rolling robot that's the reference: "Robot that
  curls up into a ball except with the center having pop up scoops that
  spin and dig"), and then (the owner: "more detail so it is on par with
  the other demigods, it doesn't have to be white"). Built like them
  (`models::digger`: bevelled plates, joint drums, pistons, rivets, vents;
  about 11,300 triangles at full detail, 6,000 at medium, a test keeps it
  on the others' budget), in its side's paint with hazard-orange trim and
  lit eyes:
  - **standing** (its walking form, below; it was once just how it looked
    slow on open ground): upright on two crouched
    legs with big flat feet, stepping as it walks; a domed head with a
    crest, a brow over two lit eyes, a jaw and cheek vents; its body is the
    bucket wheel, armour ridges round its rim, held in a frame (bearings,
    a vented backpack, the neck); its arms (shoulder drums, elbows, a
    piston each) out to the sides holding two big round shields, flattened
    to discs, ribbed with a hub boss and bolts; armoured thighs with knee
    drums, shins with guards and pistons, flat feet with three toes;
  - **curled** (its rolling form: X, digging, spinning up; it was once
    whenever it went past 18 km/h): the shields close in as the ball's two sides, slotted and
    two-tone so you see them roll; the bucket wheel is the band round its
    middle, with **scoops that pop up, spin and dig** (RT) and lie flush
    when it rolls (each scoop with a shark fin's profile since 2026-12-05, spec 11); the
    head, frame, arms and legs tuck away.

  For the sim it is still a ball 6 m across, so all the movement is as
  before. What the new look brings:
  - **the bucket wheel spins** as it bores (faster the faster it goes) and
    with each scoop (harder in a chain), and runs down when it stops;
  - **the arms lower the buckets to dig down and raise them to dig up**
    (gone 2026-12-05: the middle stays on the axle, spec 11).
  The first version's ball with shields is gone.
- **Digging is engaged** (the owner, 2026-11-30: "there should be a way to
  engage the digging, ie extend the buckets on the wheel. This would allow
  for rolling down the tunnels without digging into adjacent dirt").
  - **RT held puts the buckets out**; let go and they go in. Only with them
    out does it bore, dive (B, or rolling hard into a bank) or burst out.
  - **Buckets in, underground,** it drops onto its tunnel's floor and rolls
    along its tunnels like on the surface (gravity, momentum, the stick),
    without cutting into them, and stops at solid ground.
  - **RT held again in a tunnel:** it bores on from the layer nearest where
    it is.
  - The buckets slide out round the rim and in flush with it; the HUD says
    DIGGING while they're out.
  - **Scoops moved to the punch buttons** (R4, L4, the right stick's click;
    E on the keyboard), so engaging the buckets on the surface doesn't also
    bite.
  - **Rolling is now against the ground itself** (`Grid::contact`), not the
    height map: points round the ball are tested for solid ground (so what
    it touches is what's drawn), the normal comes from the ones inside, and
    it's pushed out by halves. So it rolls on the floor and walls of a
    tunnel, into a tunnel's mouth, and down into pits. Rolling, its middle
    rides 2.2 m off the ground, well inside the 3 m tunnels it bores (their
    walls come in a little on the 2 m grid).
- **Getting out of what it dug** (the owner: "the digger gets stuck in some
  areas, for instance if you dig straight down").
  - **Digging up:** with the buckets out, pushing into the pit's side with
    the right stick tilted up bores up it and out over the top: from a pit
    14 m deep, in under two seconds. (First built as its own ramp-digging
    move; now it's the same digging as everywhere.)
  - **Straight down stays straight down:** a scoop goes ahead only when the
    stick is pushed. Before, the speed of falling into its own pit turned
    the rest of a chain into lunges that tunnelled forward and down, too
    steep to roll back up.
  - **Holding RT doesn't switch to boring:** only a fresh press of RT in a
    tunnel starts it boring there.
  - **B with the buckets out dives anywhere on the ground,** pit or not.
  - **Buried** (loose ground slid in all round it), it's pushed up and out
    rather than through the ground.
  - Underground the camera sits straight behind it (back up the tunnel's
    slope where it dug up or down), its full 10 m back through ground or
    not. (It used to be pulled in short of the ground in the way, and got
    stuck inside the digger's body; the owner, 2026-12-02: "Its on if the
    camera goes through the walls of the tunnel, just have line of sight to
    the digger dithered".) Looking through the ground has its own pattern,
    a diagonal hatch (a line two dither cells thick every eighth, a quarter
    there: a cut section's pattern on a drawing; the owner asked for "a
    specific dithering pattern for underground material to indicate the
    camera is looking through the ground"). While ground blocks the camera's
    line of sight to the digger, the ground near that line is cut away to the
    hatch (fading to solid at its edge; a cone 1.6 m round at the camera to
    3.2 m at the digger, stopping 3.5 m short of it), eased in and out over a
    few frames (`Gl::cut`, the scene's `cut_k`). With the camera inside the
    ground, what's past everything (the sky) is the hatch on the earth's
    darkest tone and the fog is the earth's: wherever it looks into solid
    ground it sees the hatch, not open air (the owner: "the ground beyond the
    walls cant just look like open space"); the tunnels it sees into from
    there are drawn clean ("The tunnel shouldn't have the hatch just the
    ground"), with a crisp edge. (A fray of the hatch a little way into the
    tunnels was tried: drawn surface by surface it can't tell a tunnel's
    outline from a wall seen at a slant, and spread over those too. The owner
    chose no fray for now; doing it properly means drawing the frame
    offscreen and fraying along the outline in one more pass.)
  - **From above (2026-12-04).** The owner, from the view over a tunnel's
    mouth: "The camera angle helps because you can see where the tunnel is
    going relative to the surface and other tunnels". So underground the
    camera now looks down on it from above: 18 m back the way the camera
    faces, at 45°, and never less than 3 m over the ground's top (deeper
    down it looks down more steeply), aimed 6 m ahead of it (`digcam.rs`'s
    `HIGH_BACK`). The cut through the ground is wider, 9 m round at the
    digger's end (`CUT_WIDE`), so its tunnel and the ones near it show
    through, hatched. Banking with its swing up a tube's wall, the view tilts
    only a third as much, so the ground's top stays level. DEVELOPER's TUNNEL
    VIEW: ABOVE (the default) or BEHIND, the view as it was, back along the
    tunnel. Only the camera changes: the stick still steers from the way it
    faces. Ask after play: high enough, or higher? Is the hatch over the ball
    too much? Deck check: open.
  - **At 45, always (2026-12-04).** Kept over the ground's top, most tunnels
    (12 to 17 m down) put the camera right over the surface, looking down at
    about 55° from 22 m off (at 30 m down, 69° from 35 m). The owner: "Lets
    add the 45 always as a developer mode". DEVELOPER's TUNNEL VIEW: AT 45
    keeps 45° and 18 m at any depth; deep down the camera's in the ground, so
    the tunnels it sees into are drawn clean and the ball isn't under the
    hatch, and the surface shows only when it's shallow (`TunnelView::At45`).
    Deck check: open.
  - **At 45, the default (2026-12-05).** The owner, after playing all three:
    "Oh yeah 45 is definitely the way to go". AT 45 is how it ships; ABOVE
    and BEHIND stay in DEVELOPER to compare. The saved setting is read under
    a new name (`devTunnelCam`), so a Deck that had ABOVE saved starts on AT
    45.
- **The HUD:** its name, its speed, a depth gauge down the right (the
  surface to bedrock, a tick every 10 m) with its depth in metres, and,
  boring, its digging angle (a line the way it's going and LEVEL, UP 30,
  DOWN 45); a scoop chain's count, and the keys.
- **Feel rows:** `pop`, `layer` and `burst`, all under the wrecking ball's.
  `layer` is now the clunk of going in and, quieter, of a tube catching it.
- **Riding its tunnels** (the owner: "Movement still isn't satisfying. It
  gets caught up in the tunnels"). (Riding a path, as below, was replaced on
  2026-12-01 by rolling freely against the tubes' smooth walls: see "No
  track".) Rolling a ball through a winding,
  sloping tunnel against its faceted walls lost speed at every touch (10
  to 17 m/s of the 34 it could do, bouncing). So the tubes came early
  (`crates/sim/src/tube.rs`):
  - **its path is recorded** as it bores (or digs up a wall), a point every
    2 m down the tunnel's middle, from the mouth it dived in by to where it
    stopped or burst out;
  - **with the buckets in, it rides that path:** on the tunnel's floor
    down its middle, round every bend and over every change of layer,
    touching no wall. Up pushes it along where it faces at the tunnels'
    speed; downhill it goes faster, uphill slower; it faces the way it's
    going, so the camera follows;
  - **held back, it brakes, then turns round** to go the other way;
  - **at a junction** (another tube close by) the stick's sideways picks
    the way: straight on, or off to that side; at a tube's end it carries
    on along one that goes on from it;
  - **at a dead end it stops; out of a mouth it launches** (a dive now
    always goes in at a slope, so mouths are rideable); A hops it off;
    where sand has caved in over the path, it stops short;
  - it gets on in a tunnel near its path, or rolling into a mouth along it;
    a moment after bursting out or hopping off it won't, so it lands.
  - **Like a pinball** (the owner, 2026-11-30: "Entering the tunnels should
    be a little bit smoother since these are intended for travel, right now
    there is a little bit of alignment you have to nail to go in a tunnel
    and it makes the process a bit jerky. It should feel like a pinball
    machine where the ball smoothly flys through existing tunnels"): a tube
    catches it from 3.5 m off its path (was 2), keeps all its speed along
    the tube unless it came in nearly across it, and it glides onto the
    path over about a seventh of a second rather than snapping, with a
    small squash and a quiet clunk.
  - **Only where it's still a tube** (the owner: "the pipe mechanism works
    well, except if you dig out an open space underground, then the pipe
    becomes an invisible road you roll back and forth around in the pattern
    you dug it out in"): a tube catches it only between walls close on both
    sides (4.2 m out from its middle), and after 7.5 m along it with no wall
    on either side, roofed over (a dug-out cavity, not a tunnel crossing or
    a fork), it lets go and the digger rolls free, and isn't caught again
    until it rolls into a tunnel. Out in the open by a mouth it still
    catches.

  Through the same winding tunnel it now goes flat out (over 30 m/s) and
  never drops under 12.
- **Walking, and spinning up** (the owner, 2026-12-01, asked whether ball
  mode should be a button: "Lets try out walking as its own thing with the
  spin up / boost as an option. Should we have some better physics for this
  one since its very motion and control focused?"). It has two forms now,
  and you choose:
  - **X curls it up or stands it up.** It starts standing. Digging (RT)
    and spinning up (LT) curl it up on their own, since the buckets are round
    the ball; standing up is only ever X. Told to stand while rolling fast,
    it brakes hard (22 m/s²) as a ball until it's down to walking pace, then
    opens. Only curled does a tube catch it; standing up in one, it steps
    off and walks. A clack-and-thud as the shields close or open (`curl`).
  - **Standing, it walks:** up to 16 km/h ahead and 8 back, there in a
    quarter of a second and stopped as quickly when let go; it turns on the
    spot (2.6 radians a second); it doesn't drift sideways, slide or roll
    downhill; it walks up ground to about 50° and treats anything steeper as
    a wall (it doesn't climb it); A jumps and it lands on its feet. Scoops
    work standing too.
  - **Its feet are planted** (`legs` in the sim): a foot stays exactly where
    it landed while the body moves over it, lifts when its turn in the
    2.8 m step cycle comes, arcs 0.55 m up, and lands half a stride ahead.
    The cycle runs by the ground covered, and by turning on the spot, so
    faster walking is quicker steps, turning in place steps its feet round,
    and standing still, a foot in the air puts itself down. Feet find the
    ground under them, so in a tunnel they stand on its floor. Each footfall
    is felt (`step`, the step sound, a little squash); the legs reach down to
    them, knees forward (two bones, `gait::solve_knee`).
  - **LT spins it up:** it curls, braces and stops (30 m/s²), and its spin
    builds to full in 0.8 s, grinding higher and rumbling harder (`rev`),
    grit spraying out behind; the left stick aims it; the HUD shows a SPIN
    bar. Let go and it launches (`boost`, a thump and a whoosh, a ring of
    dust) at 43 km/h from a short spin-up to 108 from a full one; a blip of
    under a sixth does nothing. In a tube, it shoots off along it at once,
    the way it faces, like a pinball off the plunger.
- **Its own spin** (the better physics, written here rather than taken from a
  library: the sim has none, and a general one would fight the dug ground
  and the feel). The ball's spin is now its own state, not worked out from
  the ground covered: how fast its surface turns can differ from how fast it
  goes, and the ground's grip pulls them together (up to 80 m/s²), what it
  takes from the spin going into the speed (the spin's share of its weight,
  0.4). So a ball spun up in place skids, spraying grit, then grips away;
  one landing with spin carries on; one dragged faster than it spins (a
  hard landing at speed) skids too. When it isn't slipping it handles as
  before. The drawn ball turns with its spin, so a spin-up spins it on the
  spot.
- **Smaller steps at speed:** faster than 0.4 m a frame it takes the frame in
  up to eight steps against the ground. Contact already held at these speeds
  (a test launches it at a trench's steep far bank and checks it's never
  inside the ground, with or without them), so this is a margin for the
  tunnels' top speed and anything faster later.
- **Steering, speed and surfing** (the owner, 2026-12-01: "The digger
  controls, motion and tunnel surfing need to be refined, it doesn't quite
  feel satisfying enough yet"; asked what was off, they picked steering, no
  sense of speed, and tunnel surfing being stiff, and the half-pipe for how
  the tunnels should feel).
  - **The stick points where to go, relative to the camera** (it was tank
    steering: sideways turned it). It turns that way, quicker the slower it's
    going, and pushes on as it comes round. Pulled back, it turns round and
    comes toward the camera; rolling fast and pulled back, it brakes first.
    Standing, it turns at 7 radians a second, its feet stepping round.
    Underground and in a tube the camera's right behind, so it steers as
    before: sideways steers (or leans, below), up pushes.
  - **The camera** is the sim's now (`cam_yaw`), since the stick steers by
    it. The right stick swings it, and it stays where it's swung for a
    second. Then, moving, it lazily comes round after the way the digger's
    going (at most a radian a second), but not when it's coming back toward
    it, or "back" would swing round with it and it would go in circles.
    Nearly still in the open, it stays put. Held to one side, the digger
    makes a wide circle, about four seconds round. Underground and in a
    tube it sits close behind.
  - **Speed is felt:** the faster, the wider the view (up to 0.35 radians
    more at full speed), the further back and lower the camera hangs on the
    surface (5 m further), and a tremble flat out. A grain of sound and a
    buzz in the hands (`roll`) every 0.16 s slow to 0.06 s flat out:
    rolling, a rumble of grit, with dust thrown up behind it; in a tube, a
    whoosh, higher and louder the faster, buzzing harder when it carves.
  - **Tunnels are a half-pipe.** (First built as a swing on the path it
    rode, a pendulum as if in a pipe 3.5 m deep; since "No track", below, it's
    the ball's real place round the tube's wall.) A bend at speed flings it
    up the outside wall, right round the top if fast enough. The stick
    sideways leans it up that side. **Carving:** leaning into a bend's
    outside wall while riding where it's flung gains speed (up to 12 m/s² in
    a hard bend, past what the stick can push to, up to the tunnels' top
    speed); leaning against a bend scrubs speed off. The ball leans in
    toward the tube's middle as it rides up, and the view banks with it (0.6
    of how far round it is, at most about 50°).
  - The tunnels are 6 m across and the ball rolls with its middle 2.2 m
    off the wall, so it can only ride 0.8 m up the wall; the banking view is
    what makes it read as a half-pipe. Wider tunnels would let it ride
    further up, at a cost to the ground's budget: one to try if this isn't
    enough.
- **No track** (the owner, 2026-12-01: "Its an improvement but still not
  quite there, the way it locks into pipes doesn't feel consistent when
  there are carved out areas, it still feels like it can lock onto an
  invisible track when you don't want it to"). However carefully it chose
  where to grab, riding a recorded path could always grab it where you
  didn't expect. So there's no riding a path any more: the ball always
  rolls freely against the ground, in a tunnel as anywhere. The tubes'
  paths only do three things:
  - **Smooth the walls that are really there.** Rolling against a tunnel's
    wall, it meets the round wall the tunnel was bored as, not the facets
    the ground's grid draws it with, so it doesn't snag or lose speed at
    every touch (the reason the riding was built). Only inside a tube's
    bore (its middle within 1.4 m of the path), and only where the ground
    really is there in the wall where it touches and at a side of it:
    enclosed, as a tube is. In a dug-out space, a crossing, a fork's open
    side or a mouth, it's the plain ground. A test rolls it across an old
    tube's line in a hall dug out round it: nothing turns it by a tenth of a
    radian.
  - **Give the half-pipe's controls** while it's rolling against a tube's
    walls (and a moment after): it faces the way it's going; up pushes it
    along the tube at the tunnels' speed; held back brakes it, then turns it
    round; sideways leans it (12 m/s², about 35° up the wall at full lean),
    and its sway across dies away; let go and slow, it settles where it is
    rather than creeping; carving, as above. Coasting into a bend at
    26 m/s it comes out at 28 carving, 17 not leaning, 12 leaning against.
  - **Help at the two places with no wall to do it,** both openings you can
    see: a **mouth** (a tube's end open to the sky): rolling at it within
    7 m and heading in, its way turns toward the tunnel's (down into it if
    it slopes down) and it's drawn toward its line, so going in isn't a
    matter of lining up, and at speed it doesn't sail over the hole; and a
    **fork** (where it's in two tunnels at once): leaning toward a branch
    turns its way into it, as a curved wall would; at speed it would
    otherwise hit the point between them. Not leaning, it goes where it's
    heading.
  - Out of the ground's way, a dead end stops it (it rocks a moment and
    settles); out of a mouth it rolls out; A hops in a tube; LT spins it up
    in one and letting go shoots it off along it at once.
- **Rebuilt** (the owner, 2026-12-02: the digger's movement "feels like a
  bunch of different pieces without a cohesive engine"): the curled digger is
  now one physical rolling ball with the game's helps kept apart, in
  `11-digger-engine.md` (see its *As built*). What it should do, below, still
  holds; the numbers and the tube's smoothed wall in what follows are the old
  engine's, kept for the record.
- **Climbing walls** (the owner, 2026-12-02: "I think the digger should be
  able to roll climb up walls"). Curled, with the stick held into a wall (the
  buckets in: with them out it bores into it instead), its grip takes it up
  the wall, gyro or not:
  - it climbs at up to 6 m/s (10 m/s on the gyro), building to it at
    16 m/s², pressed to the wall, with only 0.2 of its weight still pulling;
  - held at an angle to the wall, it climbs at that angle;
  - at the top it rolls on over the lip (carried 4 m/s on, still going up at
    least 2.5 m/s), so it comes out of a trench or a pit and keeps going;
  - let go of the stick and it drops off (its full weight back);
  - not overhangs (a face leaning out over it more than 0.3);
  - a bucket bites every 0.12 s while it climbs: a short gritty scrape and a
    clink, a tick in the hands (the climb feel row), the ball squashed a
    little against the wall, grit falling from where it bit.

  Rolled at a wall fast, a curved foot throws it up it as a ramp would, as
  before; the climb is the slow, held way up. The gyro's wall ride (fast,
  along a wall) is unchanged. `--dig-climb` puts it at the foot of a
  trench's wall, climbing it, watched from the far rim.
- **The gyro, and acrobatics** (the owner, 2026-12-01, asked "Would it be a
  fun mechanic if the center section can spin and act as a gyro when rolling
  fast?"; I suggested it ride walls, steady it and steer stiffer, and dump
  into speed, all on LT; "Give it a try. I also want it to feel more
  acrobatic. The way you can shoot out of a tunnel and get airborne on the
  surface has some fun potential").
  - **The acrobatics are gone** (the owner, 2026-12-02, with the new engine:
    "lets start fresh and work from there since we are completely changing
    how the motion is modeled"): the air dash, the wall kick, the flips, the
    clean landing and the wipe, the slam and its pits, and a mouth's kicker.
    What's below about them is the record; `11-digger-engine.md` is what
    there is now.
  - **The gyro (LT held).** It curls and spins up the bucket wheel in its
    middle, full in 0.8 s, with a rising grind and hum and a harder buzz in
    the hands; the wheel spins faster the more it's spun. From still (under
    3 m/s on the ground or in a tube) it braces and spins in place as
    before. Moving, it rolls on, and spun up:
    - it steers stiffer at speed (up to 0.55 less turn at 15 m/s and up);
    - fast enough (over 9 m/s) it rides walls: it rolls on ground up to past
      vertical, pressed to it (10 m/s²), with its weight eased by 0.6, so it
      arcs along a wall and down; and what it hits a wall with carries it up
      the wall (0.8 of it), as a ramp would, rather than stopping it. On
      the trench in the test it rides 3.7 m up the side at 20 m/s and on up
      the slope above;
    - A on a wall kicks it off (9 m/s out, 7 up).
  - **Let go: the spin dumps.** On the ground, from still a launch as before
    (43 to 108 km/h); moving, 14 m/s more on top (50 km/h), at least as much
    as a launch from still; in a tube, off along it at once. In the air, a
    dash of up to 14 m/s the way the stick points, once a jump (after that
    the spin's just lost). Faster than its top speed (a dump, a clean
    landing), it now eases back down over a second or so rather than being
    cut off.
  - **In the air, curled, the stick flips it** (ahead and back) **and rolls
    it** (sideways), up to 8.4 radians a second (a turn in about 0.75 s),
    slower with the gyro spun (it resists turning); let go and it stops
    turning within a moment. It doesn't steer in the air any more.
  - **Landing:** after whole turns, within 0.6 radians (35°) of upright, it's
    clean: 4 m/s more a turn, up to three, a thump and a rising chord (a note
    a turn, `trick`), and TURNS X2 on the HUD. Landed mid-turn, it's a wipe:
    it skids and keeps 0.55 of its speed. In a test, one forward flip landed
    clean comes out quicker, half of one slower.
  - **B in the air slams it down** at 28 m/s, landing with `pop`; with the
    buckets out it goes straight on into the ground, diving in.
  - **A tunnel's mouth flings it into the air:** coming out of a tube going
    up, it's thrown up 5 m/s more and 0.12 of its speed: out of a tube
    rising at 30° at 28 m/s, it's over 8 m up.
  - The ball is round, so a flip shows by its shields and band turning over;
    a trail or the camera following the turn may be wanted to read it.
- **Its movement is its attack** (the owner, 2026-12-01, asked whether the
  game seemed balanced: "I feel like the digger has movement and the
  fighting robots have all the different weapons plus jump jets"; of the
  ways I suggested to make its movement count, "1 and 2 feel like a natural
  fit": momentum hits and slam pits). Still no guns. (Slam pits went with
  the acrobatics, 2026-12-02; ramming stays.)
  - **Ramming** (curled): rolling into a demigod faster than 10 m/s
    closing on it is a ram. An enemy is shoved (9 m/s at a knockdown's
    speed, less slower) and staggered; at 24 m/s (86 km/h: a launch, a
    gyro dump, downhill, a mouth's fling) it's knocked down. Slammed down
    onto one from above knocks it down too. A friend is left alone. It
    bounces off, back the way it came and up, dazed for half a second (the
    stick does nothing), with a deep boom (`ram`), a rattle, the clang on
    the demigod, and the `punch` row in the hands. Slower than 10 m/s it's
    only stopped: it doesn't roll through them. Standing, it walks among
    them.
  - **Slam pits:** a slam (B in the air) digs a pit where it lands, 5 m in
    radius, 6 m from a hard slam: what's standing in it whose feet drop 2 m
    or more goes down (as with every pit it digs). The digger can't land
    nearer than about 4.6 m from a demigod's middle without landing on it,
    so the pit reaches that far. It bounces up out of its pit.
  - So the acrobatics are its attack: out of a tunnel's mouth, flip, slam
    beside a demigod; or dump the gyro and ram it. It still can't be hurt
    (nothing targets it yet), so there's no risk but the daze: one to add.
  - Damage: none. It knocks down; others do the hurting.
- **Smooth tunnels, and the gyro's poise** (the owner, 2026-12-01: "What
  about the digger rolling and tumbling when the gyro isn't engaged and when
  it is it rolls upright or banks along curves and roll smoothly through
  tunnels. How can we smooth out the movement in the tunnels? It still
  catches a bit in a way that ruins the momentum").
  - **Why it caught:** the smooth wall was built round the recorded path,
    which is straight pieces 2 m long with a corner at every point, so the
    wall had a crease at every corner on the inside of a bend and where a
    tunnel levels out or tips down; rolling along, the ball caught in them.
    Measured riding back through a tunnel bored winding and down, up and
    level: 4 catches, 9.5 m/s lost in all, the worst 13 to 8 m/s where it
    levelled out.
  - **The path is rounded off** (`Tubes::near_smooth`): round the piece the
    ball is by, the corners are cut, twice over, and its way eases from
    piece to piece, so the wall bends smoothly.
  - **Its walls turn it rather than stopping it:** a touch on a tube's wall
    going into it at under 0.35 of its speed is a glance and keeps 85% to
    all of it; on the gyro, touches up to 0.7 do. Not the floor it rests its
    weight on.
  - The same ride now: no catches, gyro or not. A test rides it and fails at
    any drop of 0.6 m/s in a frame in the tunnel.
  - **Without the gyro, a free ball:** hit hard (over 6 m/s into it) it's
    knocked wobbling off true (rocked back hit from ahead, pitched over
    slammed down rolling on, rolled away hit from a side), and out on the
    open ground it bounces back 0.2 of the hit; not in a tunnel, which stays
    smooth.
  - **On the gyro:** the wobble dies at once (it stays upright), it doesn't
    bounce, and rolling round a curve it leans into it like a wheel, as
    much as the turn throws it out (at most 0.6 radians), the view leaning a
    little with it.
- **For the tools:** `--dig-air` throws it 25 m up.
  `--dig-surf` puts it in a bending tube underground at
  speed, pushing on. `--dig-walk` walks it ahead and `--dig-rev` holds LT,
  through the `--skip` seconds and the shot. `--digger` plays free play as it; `--dig-dive` dives
  it in, angles down a while, and bores ahead through the `--skip` seconds
  and the shot; `--dig-view A` looks
  at it from A radians round from its nose.
- **Tests:**
  - curled (X), it rolls on the surface, hops and comes down, rolls to a
    stop when let go and stands up on X; your parked mech can't be targeted, and the sandbox doesn't
    end;
  - it dives; the right stick tilted down digs it deeper, centred it holds
    its depth, full down it eases to 66° a little at a time; it bores a
    tunnel under a roof; tilted up it digs up and out through the surface
    (not a burst) and rolls on; and A bursts it straight out from 12 m
    down, landing with `pop`;
  - rolling into a bank with the buckets out digs it in, and tilted up it
    digs up the bank and out on top;
  - scoops chain in rhythm (1, 2, 3, 4) and start again when too slow, and
    a pit under a demigod knocks it down;
  - the bucket wheel spins as it digs;
  - without the buckets out B doesn't dive it in; with them in, underground,
    it rolls along its tunnel without digging, stops at the end, sits still
    on the floor, rolls back down it, and bores on when they go out again;
  - dug straight down (two chains of scoops), it stays over the pit, can't
    roll out, and digs its way up and out with the buckets out and the
    right stick tilted up;
  - it's slowest digging, quicker rolling on the surface, and quickest
    rolling through its tunnels (at least 1.4 times the surface);
  - its path is recorded as a tube; with the buckets in it rolls on and
    rests at the dead end, then back round every bend at over 30 m/s
    without dropping under 12, digging nothing, and out of the mouth it went
    in by;
  - at a fork, the stick straight on goes straight on and leaning takes
    the branch;
  - through a tube that runs on into a dug-out cavity, its walls guide it
    in the tunnel and nothing guides it in the cavity: it goes straight on,
    not round the zigzag the tube took; and rolled across an old tube's line
    in a hall dug out round it, it isn't turned at all;
  - rolling at a mouth fast, 2 m off its line and a little across it, it's
    funnelled in, without losing a fifth of its speed or jumping more than
    0.8 m in a frame, and in and down it goes;
  - standing, it walks at its pace with planted feet that never slide (a
    test checks every planted foot every frame), steps as it goes, stops
    when let go and stays put, steps round turning on the spot, and jumps
    and lands on its feet; it won't walk up a trench's steep side;
  - X curls it and stands it; at speed it brakes first, then stands;
  - LT spins it up in place (aiming as it revs), and letting go launches it
    with a skid to near 108 km/h; a blip does nothing and half a spin-up is
    slower; in a tube it shoots off at once;
  - launched at a steep bank, it's never inside the ground;
  - the stick steers relative to the camera: pulled back from still, it
    turns round and rolls toward the camera; rolling fast and pulled back,
    it brakes before it turns; held left, it goes left and the camera
    swings after it; swung with the right stick, the camera holds, and up on
    the stick then walks off the way it looks;
  - in a tube, leaning holds it up the wall, and let go it swings back past
    the bottom and settles;
  - a bend at speed flings it up the outside wall, and coasting through it
    leaning into the outside wall comes out quicker than not leaning, which
    is quicker than leaning against it (by more than 3 m/s);
  - rolling fast and riding a tube make their rush of sound;
  - on the move the gyro spins up without braking, steers stiffer, and let
    go dumps into a burst of more than 8 m/s;
  - in the air a forward flip landed clean is quicker, half of one a wipe
    and slower;
  - in the air the gyro dumps into one dash the way the stick points, not
    two; B slams it down with a thunk; with the buckets out a slam digs in;
  - on the gyro it rides a steep trench side well higher than without, and
    A kicks it off the wall; without, it never rides the wall;
  - out of a tube rising at 30°, a tunnel's mouth flings it over 8 m up;
  - rammed at a launch's speed an enemy goes down and the digger bounces
    off with a boom; slower, shoved and staggered, not down; a friend is
    left alone; coasting slowly into one it's stopped and doesn't pass
    through;
  - ridden back through a tunnel bored winding and down, up and level, it
    never catches, gyro or not;
  - a free ball hitting a bank hard is knocked wobbling; on the gyro it
    stays upright; rolling fast round a curve on the gyro it leans into it,
    and without it doesn't;
  - a slam beside an enemy (just clear of it) digs a pit and down it goes,
    by the pit, not a ram; slammed right onto one, down it goes by the
    blow.
- **Not yet:**
  - see-through ground between the camera and the digger at a bend (the
    camera follows the tunnel, so it's rarely needed);
  - rock that cracks before it breaks;
  - its name (DIGGER is a placeholder), and its look past placeholder
    shapes;
  - enemies that come after it: nobody targets it yet;
  - the rest of tubes (part 5): linings, lamps, their own whoosh, and
    the cultists in them. Recording the paths and riding them came early
    (below).
- **Bugs 10 and 11** (2026-12-03, `docs/bugs.md`): in a tunnel the camera
  sits behind only when it steers along its tunnel or its bore; steered as
  the camera faces (spinning the gyro up, standing, at a mouth), it follows
  as on the surface, so it can't chase its own heading round. Braked to a
  stop with the stick held back, it stays facing on; a fresh pull back
  turns it round. The drawn view eases between its tunnel and surface
  places, and along its trail, instead of switching. Boring, slow, it turns
  quicker (`SPOT_V`, up to `BORE_TURN` from a stop) and the stick's side
  creeps it on as it turns (`SIDE_PUSH`): stopped in its tunnel and pushed
  toward a branch, it faces it in about a second and a half and bores off.
- **Its walk and its transformation** (2026-12-03; the owner: "The digger
  needs to bob and sway when it walks, like the other mechs do. The
  transition into ball mode needs to be refined to more of a
  transformation instead of the head shrinking into the center"). Drawn
  only. Walking, it waddles: it dips as each foot lands (0.16 m), rocks
  over the planted foot (0.2 m, leaning 0.09 rad), nods into each step and
  turns its shoulders a little, its feet staying where they landed
  (`anim::digger_body`). Curling, in order (`scene::digger::curl_pose`):
  the legs fold up, the feet drawn under the front of the wheel; the head
  ducks face down and sinks into the frame, its eyes going out; the wheel
  swells to its band; the arms swing the shields in and they clap shut, a
  hair past shut and back. Nothing shrinks while it shows. Standing up plays
  it backward. It takes 0.42 s to curl and 0.45 s to stand (was 0.2 and
  0.33). Tools: `--dig-curl S`, `--dig-open X` (held that far stood up).
  Ask after play: quicker or slower; a clunk as the shields shut?
- **The leap** (2026-12-03; the owner: "I think he should leap forward when
  transforming so the ball starts out with some momentum"). X from standing
  on the ground: it leaps off the way the left stick points (as the camera
  faces), or the way it faces let go, at 11 m/s on top of what it walked
  that way and 6 m/s up (`LEAP_V`, `LEAP_UP`), spinning as it will roll. It
  curls up in the air and lands about 7 m on, rolling without a skid. A
  stamp (the hop's sound, louder), dust off its feet, the curl's thump in
  the hands, a squash; the landing's thump. Not when LT curls it (it
  braces to spin up) nor when RT does. `Did::Leap`. Test:
  `curling_up_from_standing_it_leaps_and_lands_rolling`. Ask after play:
  further, higher, or only with the stick pushed?
- **Carving, not pushing** (2026-12-03; the owner: "the digging looks like
  its just pushing the walls out of the way instead of carving into the
  soil"). Boring, each bucket that passes the face (eight a turn of the
  wheel) takes a bite: clods of what it cut fly up off the face and back
  over the ball, faster than it goes, and land on the tunnel's floor behind
  it (a spray of loose ground, clods of earth, a chip of rock; half the size
  of a crater's). Off rock, a pair of small sparks at the rim. Small puffs of
  dust stream back past its flanks where the rim meets the walls. Each bite
  squashes it, harder in harder ground. Clods and sparks now land on
  whatever ground is under them, a tunnel's floor included, and bounce
  back off its walls (they used to jump up onto the surface over the
  tunnel). The bore's sound and rumble are as before. Test: `boring_its_buckets_throw_what_they_cut_back_into_its_tunnel`.
  Ask after play: more clods, a heavier shudder per bite, a sound per bite?
- **A stream of dust** (2026-12-03; the owner, after bug 12: "More dust when
  its rolling so its a stream of dust instead of puffs"). Rolling on the
  ground, a small puff off each side every 0.45 m it rolls (`DUST_EVERY`),
  spread along its way so they overlap at any speed: two trails of dust
  behind it, the lane between them clear for the camera. Each is kicked out
  a little and left where it was kicked up. Test:
  `rolling_its_dust_kicks_out_to_its_sides_and_stays_behind`. Ask after
  play: thicker, taller, or longer lasting?

## Parts

Each its own PR, played before the next:

1. **Measure** (built, above). The grid and the mesher standing alone, with
   a tool that bores and blasts on a timer. Timed on the build machine; the
   Deck's run is open.
2. **The grid replaces the height map** (built, above).
   - The same hills (cut into cells, a little more faceted).
   - Feet, sight, shots and the AI on it.
   - Big weapons' craters; falling ground.
3. **Materials and layers** (built, above). The ramp bands, ore seams that
   glint, sand that slumps, the bite feel rows. The reclaiming moves to
   part 5, with the tubes.
4. **The digger** (built, above). A placeholder model: roll, dive, hold a
   depth, pop out, dig, pits; the third-person camera.
5. **Tubes.** Recorded paths, shooting through, junctions (begun early with
   the digger, below), linings.
6. **Streets and plots**, with the cities (`08-buildings.md`).

## Ask

1. ~~Do tubes last?~~ **Answered** (2026-11-29): they cave in "under
   particular circumstances". Proposed: only where a big weapon's crater
   reaches the tube; that stretch fills with rubble, the tube splits in
   two, and the digger can bore it through again. Raiding a city's tubes
   is then a way to starve it of ore. To confirm.
2. ~~Footsteps over shallow tubes~~ **Answered:** no, footsteps never cave
   a tube in.
3. ~~Fine 2 m patches that settle~~ **Answered:** dug ground stays fine for
   good. When memory runs out, the reclaiming takes some back as an event
   in the world, and cultists inside are lost (above). Open within it:
   only when memory demands, or also now and then as a rhythm of the
   world? Its name?
4. ~~How deep~~ **Answered:** start with 60 m (15 layers) under the
   surface before bedrock.
5. ~~Sand slumping back~~ **Answered:** yes.
6. **Grabbing chunks and throwing them** (the reference's signature): later,
   or never?
7. **The map** stays 2.3 km a side for now (bigger maps are their own part of
   P2)?

## Acceptance criteria

1. Headless tests:
   - the same seed makes the same ground;
   - feet stand on the drawn surface on dug ground;
   - a ray stops at the first solid cell;
   - only big weapons and diggers dig, at their radii;
   - cut-free ground falls;
   - a tunnel through sand caves into a trench and one through earth becomes
     a tube (built);
   - the digger holds its depth, steps a layer per tap and bursts out from
     the shallowest (built);
   - a tube's path carries it end to end and picks branches;
   - a pit under a demigod knocks it down (built).
2. The measurements table, filled in on the build machine and the Deck.
3. On the Deck: digging and rolling feel satisfying, the materials read,
   tubes are a thrill, and the frame holds 60. **Deck check: open.**
