# The ground: dug, bored and built on

| | |
|---|---|
| Status | **Proposed** (2026-11-29; the owner: "write the ground spec", after talking it through). Waiting on the Ask below; no code yet. |
| Milestone | P2, the engine, part 3 (`../parity.md`) |
| Depends on | the browser version's `specs/18-voxel-ground.md`, `27-fine-dig.md` and `29-ground-4m.md` for what they learned; `04-big-battles.md` (the ground's budget, the dig table); `06-knockdown.md` (falling into a pit); `07-crowd.md` (cultists in the tubes); `08-buildings.md` (streets and plots); `../world.md` (the digger) |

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

## Parts

Each its own PR, played before the next:

1. **Measure.** The grid and the mesher standing alone, with a tool that
   bores and blasts on a timer. Timed on the build machine, then on the Deck
   (on the DEVELOPER screen).
2. **The grid replaces the height map.**
   - The same hills (cut into cells, a little more faceted).
   - Feet, sight, shots and the AI on it.
   - Big weapons' craters; falling ground.
3. **Materials and layers.** The ramp bands, ore seams that glint, sand that
   slumps, the bite feel rows, fine patches, the reclaiming.
4. **The digger.** A placeholder model: roll, dive, hold a depth, pop out,
   dig, pits; the third-person camera.
5. **Tubes.** Recorded paths, shooting through, junctions, linings.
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
     a tube;
   - the digger holds its depth, steps a layer per tap and bursts out from
     the shallowest;
   - a tube's path carries it end to end and picks branches;
   - a pit under a demigod knocks it down.
2. The measurements table, filled in on the build machine and the Deck.
3. On the Deck: digging and rolling feel satisfying, the materials read,
   tubes are a thrill, and the frame holds 60. **Deck check: open.**
