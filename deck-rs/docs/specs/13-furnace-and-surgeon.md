# The furnace and the surgeon

| | |
|---|---|
| Status | **Proposed** (2026-12-03; the owner: "Write the furnace and surgeon spec"). No code until the owner answers the Ask. |
| Milestone | M2, the loop, closed; P4 step 1 (`../parity.md`, `../roadmap.md`) |
| Replaces | The crane (`10-city.md`), the camp's "every five ore grows one" (`07-crowd.md`), the pop-up by count and the temple's hoppers and smelter (`08-buildings.md`) |
| Depends on | `../vision.md` and `../world.md` (decided 2026-12-03), `10-city.md` (stepping in, going up, mending), `07-crowd.md` (the cultists), `08-buildings.md` (the buildings' look), `01-thunk.md` |
| Browser specs read | 20 (build and fight), 23 (construction sites), 31 (the builder), 33 (production), 36 (the building registry); its `src/data/construct.js` for the numbers |

## Summary

The owner, 2026-12-03: "The central robot surgeon works like a 3d printer
it has a smelting furnace at its base to create the raw metal it uses to
build the city. Flattened cultists get thrown in and melted down." "The
cultists throw everything in, ore building rubble, demigod parts, etc. into
the central furnace. Tubes of molten metal feed the factories in the city."
"The buildings that arent temples are factories that produce the population
of cultists for the city." And for building: "For now lets just have it
place and and then print automatically."

So a city becomes one machine with one currency, **metal**:

```
 ore, rubble, parts, the flattened
        │  (the cultists carry it in and tip it in)
        ▼
    THE FURNACE ──── metal ────┬──► the surgeon's arms print buildings
     (the city's middle)       │
                               └──► tubes, out along the spokes
                                      ├──► homes: make cultists
                                      └──► the temple: makes the city's demigod
```

Ore BIG SCOOPER turns up ends as a new demigod walking out of the temple
(M2's "done when").

## What's there now

- **The crane** (`10-city.md`, `city.rs`): planted 9 m off a city's middle;
  a trolley with momentum, a hook on a swinging rope, boulders of ore to
  carry and drop with a thunk; stepping into your demigods within 220 m,
  going up to the nearest crane, mending within 70 m at 3% a second. Not
  yet played on the Deck.
- **The camp** (`07-crowd.md`, `crowd.rs`): 16 cultists to start; they find
  the ore the digger cuts, walk to it (through its tunnels), mine a piece and
  carry it home; every 5 pieces home, one more joins, up to 120. The
  flattened lie 30 s and vanish.
- **The buildings** (`08-buildings.md`): proposed, not built, its Ask not
  yet answered. Homes in the patron demigod's image, four cultists a storey,
  in rings round the temple, popping up as the count grows; the temple as the
  patron's head with a tribute stair, hoppers and a smelter.

## The city, as a machine

### The layout: rings and spokes

- **The furnace stands at the city's middle**, where the camp is now. The
  city fans out round it like Black Rock City: **8 spokes** from the furnace,
  and **rings** of plots across them at 28, 40, 52, 64 and 76 m.
- **A plot** is where a ring crosses the gap between two spokes: 8 a ring,
  40 in all, as far as the surgeon reaches (80 m). The inner two rings take
  homes up to 3 storeys, the next two up to 2, the outer one 1 (the mound of
  `08-buildings.md`).
- **The temple** takes a double plot on the first ring, its door facing out
  down a spoke, so a new demigod walks straight out of the city.
- **The spokes are its streets**: the cultists walk out and home along them,
  and the tubes run beside them.

### The furnace

- **A squat drum** of riveted plate, demigod scale: 16 m across, 10 m high,
  solid (demigods walk round it). A ramp spirals up one side to its
  **mouth** on top, glowing; a flame in the city's colour burns in it. The
  surgeon's column rises out of the middle of the mouth's rim.
- **Everything goes in at the mouth.** A cultist with a load climbs the
  ramp and tips it in: a spit of sparks, a glug. The furnace's metal goes up.
- **The metal is the city's.** One number, kept in the furnace, shown on the
  HUD up at the surgeon (METAL 34) and by the furnace's glow: the fuller it
  is, the brighter the mouth and the tubes.
- **What gives what** (placeholders, balance):

  | Thrown in | Metal | Carried by |
  |---|---|---|
  | A piece of ore | 1 | one cultist (as now) |
  | A flattened cultist | 1 | one cultist, dragging it |
  | Rubble, a piece of a flattened home | 2 | one cultist |
  | A demigod's part (`Debris`, a leg, an arm, a plate) | 4 | four cultists, a little procession |
  | A wreck (`Wreck`) in the city's reach | 10 light, 20 medium, 35 heavy, 50 assault (the browser's salvage) | cut into parts by a surgeon's arm, each part carried in |
  | A boulder, dropped in the mouth by the long arm | its ore, all at once | the long arm |

- **The flame** is the city's side (M4's embers start here); for now it
  never goes out.

### The surgeon

- **A column on the furnace**, 40 m (the crane's mast), with **a head** on
  top looking down with two teal eyes (the crane's NECK shape, kept) and
  **three slender jointed arms** round it (the ARM shape, kept): two that
  print and one long one.
- **The long arm is the crane.** Its tip is the trolley (with its momentum,
  7 to 80 m out), its cable and claw the hook, as built: it lifts boulders,
  and now drops them in the furnace's mouth whole, or anywhere for the
  cultists to mine. It is what you steer.
- **The printing arms** work by themselves: each takes the next job in the
  queue, swings out to its plot, and prints it. Two jobs at once; the rest
  wait their turn. They also cut up a wreck in reach when idle.
- **Its reach is the city**: 80 m, the outer ring's edge. Nothing is placed
  past it.

### Placing and printing

- **Placing** (BUILD, below): you pick HOME or TEMPLE, steer a plan of it
  (a dithered outline) that snaps to the nearest free plot within reach,
  and place it. Over an existing home with room, the plan is a STOREY.
  Placed, it is a job in the queue, with a stake and a little flag on the
  plot. Placing costs nothing yet; printing does.
- **Printing** is layer by layer, bottom up, like a 3D printer: the arm's
  nozzle sweeps back and forth over the plot, and the building rises behind
  it. The newest layer glows molten orange and cools through the furnace's
  colours to its paint over a second.
- **It draws metal as it prints**: a storey's metal spread over its time.
  With the furnace empty, the arm stops over the plot, the nozzle drips, and
  the job waits (NO METAL); it carries on when there is some.
- **Done**, the arm lifts away; the building settles with a squash and a
  wobble (`08-buildings.md`'s pop-up from its 0.5 s: the panels clack,
  the roof drops, the lamp comes on, the cultists cheer).
- **A tube is laid with it**: a building's first storey connects it to its
  spoke's tube, which runs from the furnace out to the outermost building on
  that spoke. A tube is a pipe on low posts, glowing where it carries metal.

### The tubes

- **They show the city working**: metal runs along them as a bright pulse
  wherever a building is drawing, from the furnace to the door. A city
  making a demigod has a fat pulse down the temple's spoke.
- **For now they are only shown**: the metal comes from the furnace's one
  number, whatever the distance. Breaking a tube (raids, a foot on it) is
  M4.

### Every building is a factory

- **A home makes cultists** while it has room and the furnace has metal: one
  every 8 s, for 5 metal, out of its door to join the crowd. A storey houses
  four, as `08-buildings.md` says, so a full home stops. To grow the city,
  print homes.
- **The temple makes the city's demigod** (its kind, `City::kind`) while the
  furnace has the metal: its tons times 1.6 (BARRY at 50 t: 80, the
  browser's 50 ore and 30 salvage), over 30 s times its tons over 50. The
  temple prints it bay by bay as the browser's assembly line did, seen
  through the open door: legs, then the body dropped on with a thunk, then
  the glowing core, then the arms, clank, clank. It walks out of the door
  down its spoke to cheering, on your side, and thinks for itself (it
  guards the city, until standing orders come). Up to 3 demigods a city;
  then it waits.
- **Making is automatic**: a home with room and a temple with room always
  make. Choosing what (or stopping one) is BUILD's later work.

### The cultists' new work

The crowd's loop stays: go out, get it, bring it home. Home is now the
furnace's mouth, and there's more to get.

- **Ore**: as now, but tipped into the furnace, not counted for growth.
- **The flattened**: a flattened cultist within the city's reach is picked
  up by the nearest idle one and dragged to the furnace (they still lie a
  little first: 3 s). Outside the reach they lie and vanish, as now. Ore to
  ore.
- **Rubble**: a home a foot flattens (`08-buildings.md`'s stomping, built
  here) crumples into a pile: one piece a storey's worth (four pieces a
  storey) for the cultists to carry in. A home flattened loses its storeys,
  and its cultists go out of house (they keep working; the city stops
  making cultists until it has room again).
- **Parts**: a demigod's part that lands in the city's reach stays (it
  doesn't fade) until four cultists carry it in.
- **Wrecks**: in the reach, an idle printing arm cuts one up into parts.

### Feel and sound (new rows in `01-thunk.md`)

| Row | When | Camera | Body | Sound | Rumble |
|---|---|---|---|---|---|
| `place` | A job placed | a tick of the view | the plan dips onto the plot | a clunk | a short tap |
| `print` | Each layer | (none) | the arm's tip twitches | a hiss and a nozzle tick | only close, in the cockpit |
| `raise` | A building done (`08-buildings.md`) | a nudge close by | squash and wobble | a clank and a soft thump | close by |
| `smelt` | Something tipped in | (none) | the mouth flares | a glug and sparks; bigger for parts | a part: a short thud |
| `smelt_big` | A boulder dropped in the mouth | the drop's shake | the furnace's rim jumps, sparks fountain | a deep glug and a hiss | a low roll |
| `birth` | A demigod walks out of the temple | (none) | the door's gantry clanks up | the seat-thump, then cheering | a long low pulse |

## Controls

Up at the surgeon (was: up at a crane; Free Play, CITY: ON):

| Pad | Keys | Does |
|---|---|---|
| Left stick | WASD | The long arm's tip, as the view faces (the trolley, as built). In BUILD, the plan. |
| Right stick | Arrows | Turn the view; zoom in and out. |
| RT / LT | Left click / F | Lower / raise the claw. |
| A | Space | Grab, or let go. In BUILD, place. |
| Y | E | BUILD, on or off. |
| D-pad left / right | Z / C | In BUILD, what to place: HOME, TEMPLE (if there's none). |
| X | R | Pick the next of your demigods in range. |
| D-pad up | Q | Step into the picked one. |
| B | Tab | Over to your next city's surgeon. In BUILD, out of BUILD. |

## Kept, changed and asked (`../parity.md`)

### Kept

- **From the crane** (`10-city.md`): its handling, as the long arm; its two
  shapes, now the head and the arms; stepping in within 220 m of the
  surgeon; going up to the nearest; mending near your cities (70 m, 3% a
  second; where a demigod mends is open in `../vision.md`); losing your
  demigod puts you back up.
- **From the crowd** (`07-crowd.md`): the loop, the routes through the
  tunnels, the squish and the honour, the cheering. A camp with no city
  (DIGGER mode) keeps growing by five ore, so that mode is unchanged.
- **From the buildings** (`08-buildings.md`): the look, four cultists a
  storey, the rings and the mound, the pop-up's last beats, stomping homes
  and the temple solid, the temple's door, statue, banners and ORE TO ORE.
- **From the browser** (specs 23, 31, 33, 36): a price and a time per
  building, in one table (`data/` here, as `construct.js` there); a build
  that waits for its material and goes on when it comes; making a demigod
  bay by bay (legs, body, core, arms); its starting numbers (a storey's 6 s,
  the 20 to start, the 80 for a demigod, the salvage by weight).

### Changed

- **The crane** becomes one of the surgeon's arms, and the city's middle
  is the furnace.
- **Growth**: the camp no longer grows by ore; ore is metal, and homes make
  cultists from it. The count follows the homes, not the other way round
  (`08-buildings.md` built homes for the count).
- **The temple** has no hoppers, smelter or tribute stair: those move to the
  furnace (its ramp is the tribute stair). Its glow comes down its tube.
- **From the browser**: no builder demigod (the surgeon prints); nothing
  carried to a building site (the tubes); one metal instead of ore,
  salvage, parts and isotopes; no silos (the furnace holds it all); no
  factory, shop, plant or line (the temple makes demigods).

## Numbers (placeholders, all balance)

| What | Value | From |
|---|---|---|
| Plots | 8 spokes; rings at 28, 40, 52, 64, 76 m | new |
| The surgeon's reach | 80 m | the crane's 60, stretched to the rings |
| A storey | 8 metal, 6 s | the browser's `buildTime` |
| The temple | 60 metal, 15 s | the browser's `factory` 60 ore |
| A cultist | 5 metal, 8 s, from a home with room | the crowd's `GROW` 5 |
| A demigod | tons times 1.6 metal, 30 s times tons over 50; 3 a city | the browser's `mechCost`, `mechTime` |
| Metal in | ore 1, flattened 1, rubble 2, part 4, wreck 10 to 50 | the browser's `salvage` |
| A city at the start | the furnace, the surgeon, the temple, 4 one-storey homes, 16 cultists, 20 metal | `START` 16, the browser's `startOre` 20 |
| Printing arms | 2 | new |

## How it's built

All of it in Free Play's CITY (DEVELOPER), where the crane is now.

- **Sim** (`crates/sim`):
  - `city.rs`: `City` gains `furnace: Furnace` (metal, the glow), `plots`,
    `buildings: Vec<Building>` (plot, kind, storeys, storeys printed, what
    it's making and how far), `jobs` (the queue) and `surgeon: Surgeon`
    (the long arm, which is today's `Crane` renamed, and two printing arms).
    Stepping in, going up and mending stay here.
  - `print.rs` (new): plots, placing, the queue, printing with metal drawn
    as it goes.
  - `factory.rs` (new): homes making cultists, the temple making demigods.
  - `crowd.rs`: a camp that belongs to a city takes its loads to the
    furnace's mouth; new jobs to drag the flattened, carry rubble, and carry
    a part as a gang of four. A camp with no city is as it was.
  - `data/build.rs` (new): the table of buildings and the numbers above.
  - Events out: `Sfx` and feel rows for `place`, `print`, `raise`, `smelt`,
    `smelt_big`, `birth`.
- **Game** (`crates/game`): `scene/citygfx.rs` draws the furnace, the
  surgeon (column, head, arms posed to their tips by the same two-joint
  solve the crane has), the tubes and their pulses, the plots and the plan,
  and buildings mid-print; the homes and the temple as `08-buildings.md`
  proposes, in one style (the patron's image) to begin with. **Printing is
  a cut height**: the building's mesh drawn below it only (a `discard` in
  the flat shader, no blending), the faces just under it shaded molten. The
  HUD: METAL, BUILD's bar, NO METAL, the queue. DEVELOPER's CRANE SHAPE goes.

Parts, each played before the next if the owner wants:

1. **The furnace and metal**: the furnace at the middle; the cultists tip
   ore in; METAL on the HUD. The surgeon's column and the long arm (the
   crane moved onto it), dropping boulders in.
2. **Printing**: plots, BUILD, the printing arms, the cut-height draw, the
   tubes.
3. **The factories**: homes make cultists, the temple makes demigods.
4. **Everything in**: the flattened, stomped homes and their rubble, parts,
   wrecks.

## Tests

`crates/sim/tests/sim/furnace.rs` and `printing.rs` (headless):

- In a city, ore carried home becomes metal, not a cultist; in DIGGER mode,
  five ore still grows one.
- A boulder dropped in the mouth gives its ore at once; dropped beside it,
  it's mined.
- Placing only on a free plot within reach, snapped to it; a storey only on
  a home with room for one.
- Printing takes its time and its metal, a little at a time; with none it
  waits, then finishes.
- A home makes cultists only with room (four a storey) and metal.
- The temple makes its city's kind of demigod, on your side, walking out of
  its door, and stops at three.
- The flattened in reach are dragged in and give metal; outside it they
  vanish as before.
- A foot flattens a home into rubble that the cultists carry in; the temple
  and the furnace are solid.
- A part in reach is carried in by four; a wreck in reach is cut up.
- **The whole loop**: in a city game, ore cut by the digger ends as a new
  demigod (sped up, headless).
- The crane's tests (`cities.rs`) keep passing, as the long arm.

In the game crate: the furnace, the surgeon, a home and the temple each in
their triangle budget; a city of 40 buildings and 160 cultists, one printing,
holds 60 on the Deck's settings (`perf`).

## Acceptance criteria

- Ore the digger turns up ends as a demigod walking out of the temple, with
  nothing but the cultists, the furnace and what you placed in between.
- Placing is quick: a home placed in under two seconds from BUILD.
- Printing is watchable and felt: you can see the layers rise and glow, and
  hear the arm work.
- The furnace's glow and the tubes' pulses show a working city from the
  cockpit and from above.
- Stomping a home costs a home and gives back rubble; a flattened cultist
  ends in the furnace.
- Deck check: open.

## Ask

1. **The surgeon's look**: a column on the furnace with the NECK head on
   top and three ARM arms (two print, one long one you steer)? Or more arms,
   like the surgical robot?
2. **The long arm**: keep the crane's handling and the boulders as the
   thing you steer, now dropping them into the furnace? Or drop the hook and
   just place?
3. **Placing**: Y for BUILD, the plan snapping to the rings, A to place.
   Right?
4. **The layout**: 8 spokes and 5 rings, 80 m across the reach, the temple on
   the first ring facing out. Bigger, smaller, or growing as the city does
   (the reach growing with the column)?
5. **Homes make cultists**, a storey housing four: so growth is printing
   homes. Yes? And does a full city stop growing, or press more into each
   home?
6. **The temple**: a demigod every 30 s or so for its weight in metal, up to
   three a city, made bay by bay through its door. Right rate? Right cap?
7. **What goes in**: ore, the flattened, rubble, parts and wrecks, with the
   metal each gives (Numbers). Anything else (a defeated rival's buildings,
   boulders)?
8. **Stomping homes**: now that it costs you a home (and gives back
   rubble), still yes (`08-buildings.md` Ask 6)?
9. **Printing's look**: layers glowing molten and cooling to paint. Right,
   or something else?
10. **Spec 08's open questions** still stand: the style (in the patron's
    image, how silly, materials by place, eyes out), and the word
    "cultists". Its Ask 4 and 5 (who builds, the temple's tiers) are
    answered by this spec: the surgeon prints; the temple's tiers wait.

## Names (the owner's)

Placeholders in `crates/sim/src/data/names.rs`: SURGEON, FURNACE, METAL,
HOME, TEMPLE, STOREY, BUILD, and the HUD's NO METAL, PRINTING and MAKING.
Any PR that shows them has a NAMING section.

## Not yet

- **The moods** (M3): how fast a city works will come from its mood; here
  it works at one steady rate.
- **Flames and embers** (M4): the flame burns and never goes out.
- **Rival surgeons**: the rival city's surgeon stands idle; its cultists
  still mine.
- **Breaking tubes**, raids on a city, standing orders.
- **A thunkier way to build** than place-and-print (`../vision.md`,
  *Open*).
- **Other buildings** (shrines, statues, `../world.md`), the temple's
  tiers, styles by place.
