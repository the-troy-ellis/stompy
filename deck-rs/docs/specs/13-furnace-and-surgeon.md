# The furnace and the surgeon

| | |
|---|---|
| Status | **Parts 1 to 3 built** (2026-12-03; the owner: "Write the furnace and surgeon spec", then answered the Ask: see *Answered*). The loop is closed in Free Play's CITY (developer mode): ore in, a demigod out. **Part 4 built** (2026-12-24) with `17-breaking-buildings.md`'s parts 3 and 4: rubble, the flattened and fallen demigods go into the furnace. Then the owner asked whether placing is gameplay at all: the city now builds itself by default, placing kept behind DEVELOPER's BUILDING to compare (*BUILDING: AUTO*). Not yet played on the Deck. |
| Milestone | M2, the loop, closed; P4 step 1 (`../parity.md`, `../roadmap.md`) |
| Replaces | The crane (`10-city.md`), the camp's "every five ore grows one" (`07-crowd.md`), the pop-up by count and the temple's hoppers and smelter (`08-buildings.md`) |
| Depends on | `../vision.md` and `../world.md` (decided 2026-12-03), `10-city.md` (stepping in, going up, mending), `07-crowd.md` (the cultists), `08-buildings.md` (the buildings' look), `01-thunk.md` |
| Browser specs read | 20 (build and fight), 23 (construction sites), 31 (the builder), 33 (production), 36 (the building registry); its `src/data/construct.js` for the numbers |

> **Changed 2026-12-26** (`26-the-cursor.md`): what you steer is a quick cursor
> that snaps, not the gaze; the surgeon's head follows it in its own time.
> Where this says "the gaze", read the cursor.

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
                               └──► tubes, out over the plots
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
  and **rings** of plots across them at 28, 40 and 52 m, as far as the
  surgeon reaches (60 m).
- **A plot** is where a ring crosses the gap between two spokes: 8 a ring,
  24 in all. (As built: the outer rings have more, 1, 2 and 3 a gap, and
  the temple's two gaps have none, 36 in all; `08-buildings.md`, "Streets".) The inner two rings take homes up to 3 storeys, the third up
  to 2 (the mound of `08-buildings.md`).
- **The reach grows later, as an upgrade to the furnace** (the owner: "the
  reach should grow as an upgrade down the road, the furnace can be
  upgraded"): each upgrade adds a ring (at 64 m, then 76 m, and on), the
  outer rings one storey. Not in this pass.
- **The temple** takes a double plot on the first ring, its door facing out
  down a spoke, so a new demigod walks straight out of the city. (As built,
  2026-12-07: its two gaps are all its own, a paved precinct out to the
  edge.)
- **The spokes are its streets**: the cultists walk out and home along them.
  The tubes run overhead, over the middle of the plots between them
  (`08-buildings.md`, "Streets").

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

- **The flame** is the city's side (M4's embers start here); for now it
  never goes out.

### The surgeon

- **A column on the furnace**, 40 m (the crane's mast), with **a head** on
  top looking down with two teal eyes (the crane's NECK shape, kept) and
  **three slender jointed arms** round it (the ARM shape, kept; the owner:
  "That sounds good").
- **No hook** (the owner: "The hook needs to go, it wasn't satisfying"). The
  crane's trolley, cable, claw and carrying are gone. What you steer up
  here is **the surgeon's gaze**: a ring on the ground that glides where the
  left stick points, with the trolley's momentum, and the view follows it.
  The head turns to look at it. In BUILD it carries the plan.
- **The arms print by themselves**: each takes the next job in the queue,
  swings out to its plot, and prints it. Three jobs at once; the rest wait
  their turn. Idle, they fold up against the column, and cut up a wreck in
  reach.
- **Its reach is the city**: 60 m to begin with (the crane's), the outer
  ring's edge. Nothing is placed past it.
- **Boulders** stay, as ore lying about for the cultists to mine; nothing
  carries them.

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
- **A tube is laid with it**: a building connects it to its gap's tube,
  which runs from the furnace's top out over the middle of the gap between
  two spokes to the outermost building in it, high on posts, with a drop
  down into each roof. Glowing where it carries metal.

### The tubes

- **They show the city working**: metal runs along them as a bright pulse
  wherever a building is drawing, from the furnace to the door. A city
  making a demigod has a fat pulse down the temple's spoke.
- **A home taller than the tubes is fed through its side** (2026-12-07):
  the tubes run at 11.5 m, so a home that tops that (CITY TEST's tall
  homes) takes its tube into a socket on its side, not a drop to its roof:
  the main run stops at the back face of a home on it, a branch at the
  side of one off it.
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
  here; how homes break is now `17-breaking-buildings.md`) crumples into a pile: one piece a storey's worth (four pieces a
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
| `birth` | A demigod walks out of the temple | (none) | the door's gantry clanks up | the seat-thump, then cheering | a long low pulse |

## Controls

Up at the surgeon (was: up at a crane; Free Play, CITY: ON). Since
2026-12-04, BUILD, the D-pad's pick and X's pick are the wheel and the city's
panels instead (`specs/16-city-menus.md`, `controls.md`); this table is as
it was:

| Pad | Keys | Does |
|---|---|---|
| Left stick | WASD | The surgeon's gaze, as the view faces, gliding with momentum. In BUILD, the plan with it. |
| Right stick | Arrows | Turn the view; zoom in and out. |
| A | Space | In BUILD, place. |
| Y | E | BUILD, on or off. |
| D-pad left / right | Z / C | In BUILD, what to place: HOME, TEMPLE (if there's none). |
| X | R | Pick the next of your demigods in range. |
| D-pad up | Q | Step into the picked one. |
| B | Tab | Over to your next city's surgeon. In BUILD, out of BUILD. |

## Kept, changed and asked (`../parity.md`)

### Kept

- **From the crane** (`10-city.md`): the trolley's glide, as the gaze; its
  two shapes, now the head and the arms; stepping in within 220 m of the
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

- **The crane** goes: no hook, no carrying (the owner). Its shapes become
  the surgeon's head and arms, and the city's middle is the furnace.
  DEVELOPER's CRANE SHAPE goes.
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
| Plots | 8 spokes; rings at 28, 40, 52 m; 1, 2, 3 a gap | new |
| The surgeon's reach | 60 m; each furnace upgrade (later) a ring more | the crane's 60 |
| A storey | 8 metal, 6 s | the browser's `buildTime` |
| The temple | 60 metal, 15 s | the browser's `factory` 60 ore |
| A cultist | 5 metal, 8 s, from a home with room | the crowd's `GROW` 5 |
| A demigod | tons times 1.6 metal, 30 s times tons over 50; 3 a city (to be found in play: the owner) | the browser's `mechCost`, `mechTime` |
| Metal in | ore 1, flattened 1, rubble 2, part 4, wreck 10 to 50 | the browser's `salvage` |
| A city at the start | the furnace, the surgeon, the temple, 4 one-storey homes, 16 cultists, 20 metal | `START` 16, the browser's `startOre` 20 |
| Printing arms | 3 | new |

## How it's built

All of it in Free Play's CITY (DEVELOPER), where the crane is now.

- **Sim** (`crates/sim`):
  - `city.rs`: `City` gains `furnace: Furnace` (metal, the glow), `plots`,
    `buildings: Vec<Building>` (plot, kind, storeys, storeys printed, what
    it's making and how far), `jobs` (the queue) and `surgeon: Surgeon`
    (the gaze, which keeps the trolley's glide, the view, the pick, and
    three arms). `Crane`, the hook and the carrying go.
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
   ore in; METAL on the HUD. The surgeon's column, head and arms; the hook
   gone, the gaze steered instead.
2. **Printing**: plots, BUILD, the printing arms, the cut-height draw, the
   tubes.
3. **The factories**: homes make cultists, the temple makes demigods.
4. **Everything in**: the flattened, stomped homes and their rubble, parts,
   wrecks.

## Tests

`crates/sim/tests/sim/furnace.rs` and `printing.rs` (headless):

- In a city, ore carried home becomes metal, not a cultist; in DIGGER mode,
  five ore still grows one.
- The gaze glides with momentum and stays within the reach.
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
- The crane's tests (`cities.rs`) for stepping in, going up, mending and
  being destroyed keep passing; its hook and boulder tests go.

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

## Answered (2026-12-03)

1. **The surgeon's look**, a column with the NECK head and three ARM arms:
   "That sounds good".
2. **The hook**: "The hook needs to go, it wasn't satisfying". Gone; you
   steer the gaze.
3. **Placing**, Y for BUILD, snapping, A to place: "lets start with this".
4. **The layout**: "the reach should grow as an upgrade down the road, the
   furnace can be upgraded". Three rings to begin with; upgrades later.
5. **Homes make cultists**, four a storey: "yes except the furnace can have
   upgraded reach". A full city stops growing until its reach is upgraded.
6. **The temple's rate and cap**: "this is a balancing decision that will
   need gameplay time to determine". The placeholders stand.
7. **What goes in**: not answered; the list above stands.
8. **Stomping homes**: "yes".
9. **Printing's look**, molten layers cooling to paint: "yes".
10. **Spec 08's open questions** (the style, the word "cultists"): "to be
    determined".

## As built (parts 1 to 3, 2026-12-03)

In Free Play's CITY (DEVELOPER), as the crane was. Your first city, a second
of yours and a rival's each start with the furnace, the surgeon, the temple,
four one-storey homes (room for the 16 robots), and 20 metal.

- **The furnace** (`city.rs`, `citygfx.rs`): the drum, its paint bands and
  rivets, the ramp round half of it from the yard's side, the mouth's pool
  brighter the more metal is in it and flaring when something goes in, and
  five tongues of flame in the city's colour. Solid: a demigod is pushed out
  of it (`city::solid`).
- **The robots** (`crowd.rs`): the yard (their camp) is 19 m from the
  furnace. Home with ore, they climb the ramp (`Job::Tip`), tip it in (a glug
  and sparks, `smelt`) and walk back down. Over the ground they walk round
  the furnace, not through it. A camp with no furnace (DIGGER mode) still
  grows by five ore.
- **The surgeon**: the column, the NECK head turning to look at the gaze,
  and three ARM arms with a print nozzle each, bent by two-bone IK to the
  tips the sim moves (`print::Arm`, a critically damped spring). All three
  print; idle, they fold in under their shoulders. The gaze glides with the
  trolley's numbers and stops at the reach.
- **Placing** (`print.rs`): Y (E) for BUILD, the D-pad's sides (Z, C) for
  what, A (Space) to place, B (Tab) or Y to leave. The plan is a see-through
  ghost of what would print, the free plots dim rings. HOME snaps to the
  nearest free plot or the nearest home with room for a storey; TEMPLE is
  offered only to a city without one.
- **Printing**: an arm takes the oldest job no other arm has, swings out,
  and prints when its nozzle is over the plot, sweeping back and forth a
  layer above what's printed. A storey is 8 metal over 6 s, the temple 60 over
  15 s, drawn a frame at a time; with too little, the arm waits over it and
  the HUD says NO METAL. The building is drawn cut at the print's height
  (`Gl::print_top`, a `discard` in the shader), the band under the cut molten
  through the dither. A tick and a hiss each eighth of a storey; done, `raise`
  (the building squashes and wobbles, its window lights) and the idle robots
  near turn and cheer.
- **The tubes**: along each spoke with a building on it, from the furnace to
  the last one, a branch to each, glowing more the fuller the furnace, with a
  bright pulse running out to any building drawing metal.
- **The tubes, raised (2026-12-06)**. The owner: "The tubes run over the
  center of the building's in its segment. This gives space for the
  cultists to walk under the pipes".
  - Each gap between two spokes with a building in it has a tube.
  - It rises out of an outlet on the furnace's top, then runs level at
    11.5 m over the middle of the gap, out to the last building in it.
  - 11.5 m clears a home of three storeys and its head, so the cultists
    walk under, and so do the spokes' streets.
  - A post holds it up at the back of each plot's pad, with a saddle under
    the tube.
  - A drop comes down from it into each home's roof (into the print while
    it's printing). A home off the gap's middle (the outer rings have 2 or
    3 a gap) gets a level branch across to over its roof first. The temple
    is fed from the outlets of its two gaps: a tube from each, across to a
    socket on its sanctum's first roof (below).
  - The pulse runs up out of the furnace, along, and down into the building
    drawing.
- **The factories** (`factory.rs`): each home with a printed storey makes a
  robot every 8 s for 5 metal while the city has room (four a printed
  storey, the city's homes all told), so a new storey's room fills four at
  once. The new one comes out of its door and walks to the yard. The temple
  draws its demigod's metal (tons times 1.6) over its time (30 s times tons
  over 50) whenever the city has fewer than three of its own standing, a
  `raise` clank at each bay's part; done, the demigod walks out of the door
  on its city's side (`birth`, the robots cheer) and thinks for itself.
  Arms take their metal before the factories each frame.
- **The temple is where the surgeon prints the demigods (2026-12-07)**. The
  owner: "Lets make the temple bigger and more elaborate, remember it is
  also a factory", then "the 3d printer robot will be printing the demigods
  in the temple so design the temple around that concept".
  - **What it is**: a court open to the sky with a round print bed in it,
    walled either side (9 m, waist high to a demigod, gantry rails and a
    parked trolley on top, buttresses, slits glowing down the outside). A
    gate in front: two 16 m pylons with banners and lamps, a lintel with
    teeth, 17 m wide and 14 m clear, so PURPLE PUNCHER (10.8 m) walks out
    under it. Behind the court, the sanctum: three stepped tiers, ribbed and
    vented, two ringed stacks at its back, the tubes' two sockets on its
    first roof, four bay lamps on its front over the bed, and the patron's
    head on top looking out over the bed.
  - **How big**: 28 m wide and 28 m deep (the old one 18 by 16), 25 m to the
    stacks' tops. Its middle stands 38 m from the furnace's (was 30), so the
    gate opens 52 m out and its forecourt runs on to the city's edge, a
    darker way down its middle. About 6,800 triangles, and 470 for what
    glows.
  - **Printing a demigod**: while the city wants one, the first free arm
    takes it before any building, swings over the bed and prints it there,
    bottom up, sweeping across it just above what's printed, the same metal
    and time as before (`factory::print_demigod`). Nothing is printed until
    an arm is over the bed; with no metal it waits there, half made. A tick
    every 24th of it, a `raise` clank at each bay's part.
  - **Seen**: the demigod on the bed as far as it's printed, cut at the
    print's height with the molten band (the city's own kind, in a plain
    standing pose, its eyes dark); the bay lamps lit one by one (legs, body,
    core, arms), the one being printed blinking; the bed's ring and the
    walls' slits bright while it prints; the pulses run up the temple's
    tubes.
  - **Done**: it steps off the bed facing the gate and walks out
    (`factory::door` is now the bed).
  - **Solid**: only the sanctum, a circle 8 m round its middle; the court's
    walls are stepped over. (Homes, since 2026-12-09: stepped round slowly,
    crushed at speed, `17-breaking-buildings.md`.)
- **The HUD**: SURGEON and the city; METAL and ROBOTS n OF room; PRINTING n;
  NO METAL; MAKING BARRY n%; in BUILD, what A would place and its metal.
- **Measured** (headless, `the_whole_loop_ore_to_a_demigod`): with no metal
  and the 16 robots mining a face 17 m from the yard, BARRY (45 t, 72 metal)
  walks out after about 380 s.
- **Gone**: the crane, its hook, boulder carrying, and DEVELOPER's CRANE
  SHAPE. The boulders lay past the city's edge (66 to 90 m), ore to mine, until
  ore came in chunks (2026-12-24, `19-ore-and-the-third-body.md`).
- **Tools**: `--city-look` (BUILD on, homes placed and printing),
  `--surgeon-close` (the furnace and surgeon from the side),
  `--city-plain` (CITY TEST as a city in play would look built out: no
  wall or sprawl, plain homes at play's heights), `--city-wreck` (CITY TEST
  broken here and there as a fight would leave it: stacks dropped, tops
  knocked off, homes flattened, shacks broken, the rubble lying, and
  homes shot up, their plates knocked out and pushed in;
  `17-breaking-buildings.md`).

### BUILDING: AUTO (2026-12-03)

The owner, after the above: "Im wondering if there is even a solid gameplay
element with the building or if it should just be rts style management with
auto printing instead of manually building". Placing as built decides what
and when, but hardly where: the plan snaps, and nothing depends on where a
building stands. So, to compare, "Add the auto switch".

- **DEVELOPER's BUILDING**: AUTO (IT BUILDS ITSELF), the default, or PLACE
  (YOU PICK), as built above. Pref `devPlace`; tools `--build auto|place`
  (`--city-look` places, so it's on PLACE). Applies at once.
- **On AUTO** (`print::auto`), every city, yours and the rivals': with
  nothing printing, it queues its temple if it has none; otherwise a storey
  whenever its robots are within a storey of filling their room, nearest the
  furnace first (a storey on a home with room, else a new home). One job at
  a time. The room it adds, its homes fill, which needs more room: the city
  grows as fast as its metal lets it, and no faster than its robots. A soft
  place sound where the job goes in; no rumble (it isn't yours).
- **No BUILD on AUTO**: Y does nothing, and the keys line doesn't offer it.
  The gaze, stepping in, the next city: as before.
- **Not built**: the lean (more robots, more demigods, or balanced) that
  would be AUTO's one choice, and reach upgrades. They wait for the owner's
  call on AUTO.
- **Measured** (headless, the same face of ore): ore to a demigod takes
  about 450 s on AUTO (380 placing nothing), the city one storey bigger by
  then. In the first seconds of a city game the temple drinks the 20 starting
  metal while the arm swings out to its first storey, which then waits
  (NO METAL): the competition above, plainer on AUTO.

### Not built yet

- **Part 4**: the flattened, rubble from stomped homes, demigods' parts and
  wrecks into the furnace. A foot on a home doesn't flatten it yet.
- **Rival cities** place nothing on PLACE, but their robots mine and their
  temples make their demigods like yours. On AUTO they build like yours.

### Found on the way

- The temple starts making a demigod with a city's first metal, so early on
  it competes with printing. Since 2026-12-07 it takes an arm to print it,
  and it gets the first free one, so the buildings print with two arms
  while it does. A balance question for play.
- Every city's yard faces the same way (world -z), so the temple, opposite
  it, does too.

### Tests

`crates/sim/tests/sim/cities.rs` (the city game starts at your first
surgeon with its buildings and room; the gaze glides and stays in reach; a
demigod is pushed out of the furnace; stepping in, going up, mending and
losing your demigod as before), `furnace.rs` (ore goes up the ramp and in;
the robots walk round the furnace), `printing.rs` (on PLACE: placing snaps, a storey on
a home, a full home sends it elsewhere, B leaves BUILD; the temple offered
only where there's none; printing takes its time and metal and waits for
metal; a home makes robots only with room and metal; the temple makes its
city's kind on your side up to three; the whole loop, ore to a demigod, on
both; on AUTO: the default, one job at a time and only for the robots, the
temple first where there's none and BUILD off, the rivals build too).
`citygfx.rs`: the furnace and surgeon, the temple and a home in their
budgets; an arm reaches every plot with its elbow bending up.

**The look, to the demigods' level** (the owner, 2026-12-04: "refine the
models for the city so they are more in line with the quality of the
mechs"). The same sizes and joints; built from the mechs' parts (bevelled
plate, capped joints, pistons, vents, rivets, eyes in raised rings):

- **The furnace**: on a plinth, seamed plates, beaded and riveted bands, four
  buttresses on the side away from the ramp, a firebox hatch whose grate
  glows with the metal (drawn with the pool), two short stacks, a flanged
  outlet on each spoke, a raised lip round the mouth and a chute where the
  ramp comes in. The ramp has treads, a handrail in the paint, legs low and
  brackets to the wall higher up.
- **The surgeon**: the column tapers, with gussets at its foot, collars, a
  ladder up the yard's side, two cable runs and a turret hub at the
  shoulders. The head's eyes sit in rings under a brow, with cheek plates,
  ears, a vented jaw and two aerials. Each bone is an armoured beam with side
  plates, bolts, a piston on lugs and a hose; the print head has an eye,
  cooling rings and a cone to its point.
- **The temple** (rebuilt 2026-12-07 as the print hall, above; this was the
  first one): ribs and vents on the tiers; the mouth under a lintel with
  teeth; stairs up either side with a rail; banners on bars; on top the
  patron's head with one great eye, a six-blade iris round a teal pupil,
  coil fins, teal capacitors, ringed stacks for ears, an aerial with a
  pennant and the tag.
- **A home**: jointed legs with toes, riveted storeys narrowing as they rise
  (one pale, one with a rusty patch), two portholes a storey (lit as
  before), a door under a canopy with steps, a pipe down the back, a roof
  slab with a rail, and the head on the roof: one eye with a teal pupil once
  it's finished, a brow, coil fins, an aerial, a tag.
- **The tubes**: eight sides, flanged where they start, branch and end.
- **Cost**: the furnace and surgeon about 15,000 triangles, the temple about
  4,700, a home 2,100 to 3,000. Past 110 m a home is drawn plain (about 150), as
  mechs are past 120 m. The busy city view went from about 200,000 triangles
  a frame to about 280,000. Deck check: open.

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
- **The furnace's upgrades**, the first being its reach (a ring more each).
- **Other buildings** (shrines, statues, `../world.md`), the temple's
  tiers, styles by place.
