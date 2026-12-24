# Breaking buildings: storey by storey

| | |
|---|---|
| Status | **Part 1 built** (2026-12-09), not yet played: see "Part 1, as built". **Part 2 built** (2026-12-24), not yet played: see "Part 2, as built". **Parts 3 and 4 built** (2026-12-24), not yet played: see "Parts 3 and 4, as built". **Part 5 built** (2026-12-24), not yet played: see "Part 5, as built". The owner: "Lets talk through how to make the buildings destructible". Asked seven questions, they answered: "1 yes 2 storey 3 every weapon 4 no 5 no but hard to break 6 repair yes reprint no 7 now". Asked four more: "1 if they are carefully moving it should step around, but move too fast and it crushes 2 no on auto it rebuilds 3 keep 4 it should be able to be shot down but not walked through". Then: "I want the buildings to be destructible in a way that feels satisfying like the ground but makes sense for buildings being destroyed": **plate and frame**, mocked up in `--city-wreck`, proposed for part 2. Asked about it: "1 what are the other options? 2 yes 3 yes that would be funny" (shots go through holes; robots fall out). Then "Do a mock up": plate and frame with crumpled metal, in `--city-wreck`. Then: "I think what would sell it is fire and smoke spilling out of the holes": mocked up. Then (2026-12-24): "Yes, fire stays put" (plates, crumpling and fire for real; burning costs the storey hit points and doesn't spread), and "Careful at home" (your side's AI among its own homes). |
| Milestone | M2 (the loop, closed): it is how `13-furnace-and-surgeon.md`'s part 4 gets its rubble |
| Depends on | `08-buildings.md` (homes, storeys, the temple), `13-furnace-and-surgeon.md` (rubble into the furnace, printing, AUTO), `01-thunk.md` (the feel rows), `07-crowd.md` (the cultists) |
| From the browser | `../../docs/specs/38-buildings.md` (concrete in the voxels, rigid falls, `BUILDING DOWN.`): see Kept and Changed |

## Summary

Homes break the way they're built: a storey at a time. Every weapon hurts
them; a demigod moving carefully steps round them, but one moving fast
wades through and crushes them; a foot coming down from the air flattens
one. A storey that gives way drops the ones above it onto what's left, with
a thunk. Nothing tips over. The temple breaks too, but only under heavy
fire. Homes stop shots and sight, so they're cover from now on. The surgeon
mends what's damaged; on AUTO the city rebuilds what's lost, on PLACE you
do.

## The owner's answers (2026-12-09)

| Question | Answer | What it means |
|---|---|---|
| 1. Crush, stop, or walk through? | "yes" (crush) | A demigod wades through homes, crushing them, with a hitch in its stride. The temple stops it. |
| 2. The storey, or the whole home? | "storey" | Each storey takes damage and gives way on its own. |
| 3. Which weapons? | "every weapon" | Shots, beams, missiles, blasts, punches, stomps, the dash, BIG SCOOPER's ram, craters. |
| 4. Toppling and dominoes? | "no" | Storeys only drop straight down (pancake) or flatten in place (crumple). |
| 5. The temple unbreakable? | "no but hard to break" | It breaks, under a lot of fire; feet and wading don't hurt it. |
| 6. Reprint by itself? | "repair yes reprint no" | The surgeon mends damage on what stands. A lost storey isn't put back on purpose (see 9 for how a city grows back). |
| 7. Block sight and shots now? | "now" | Homes and the temple stop shots and the AI's sight from the start. |

And the second round:

| Question | Answer | What it means |
|---|---|---|
| 1. Your own city underfoot? | "if they are carefully moving it should step around, but move too fast and it crushes" | Any demigod moving slowly picks its way round homes and breaks nothing; above a speed, it wades and crushes (5). |
| 2. Does a lost storey stay lost on AUTO? | "no on auto it rebuilds" | On AUTO the city puts lost storeys back; on PLACE it waits for you (9). |
| 3. `TEMPLE DOWN.`? | "keep" | Kept (7). |
| 4. CITY TEST's wall? | "it should be able to be shot down but not walked through" | The wall stops demigods and breaks only to weapons, a panel at a time (12). |

## Part 1, as built (2026-12-09)

The owner: "start part 1". What's in, and what it decided along the way.

- **The shape in the sim** (`sim/homes.rs`): a storey's box comes from its
  own number (its width, depth and how far off true it sits, off the same
  dice the look always used) and its place in the stack (its floor). The
  look (`game/citygfx.rs`) takes its sizes from there, so the box is the
  storey you see. Homes look exactly as they did.
- **Which storeys stand** (`print::Floor`): a home keeps a list of its
  storeys from the ground up, each with its number and its hit points (30;
  the temple's 400). A storey that drops keeps its number, so it looks as it
  did, only lower; a new storey on top takes the number after the highest it
  has had.
- **Giving way** (`sim/wreck.rs`): a storey with storeys over it breaks into
  four pieces of rubble and the stack drops a storey onto what's left, with
  a squash and wobble about twice a print's settle, dust out of every side,
  and `storeyDown`. The top one's rubble falls round the home, away from
  what hit it. Drawn as the home with the storeys that stand (a mesh for
  each set); the drop is the squash only, there's no fall to see yet.
- **The crumple**: coming down faster than 3 m/s onto a home, below its
  roof, flattens it whole: every storey to rubble on its pad, a big ring of
  dust, `crumple`. A flattened home is drawn as nothing but its rubble; its
  plot can take a storey again.
- **Careful or fast**: careful is moving less than half the demigod's
  walking top speed (measured from how far it went that frame); a dash is
  never careful.
  - Careful, a home it walks into eases it out (a tenth of the way a
    frame) and turns what it was walking into the home along the home's
    side, so it **slides round** rather than stopping at a face: "step
    around". Where homes stand closer than it fits, the two ease against
    each other and it stops. Its feet land at least 0.5 m clear of every
    pad (the swing's target moved off; feet still never slide).
  - Fast, every storey its body reaches (from its feet to its top) takes
    0.3 hit points a second for each tonne and m/s (twice that in a dash):
    BARRY (45 t) at its top speed (15 m/s) breaks a storey in about a sixth
    of a second, so it goes through a home and out the other side. Each
    break costs a hitch (a third of its speed, a quarter of a second) and
    `wade`. Nothing tips over.
- **Solid**: the temple's sanctum as before (it isn't hurt). CITY TEST's wall
  stops a demigod except in a gate's opening, where it's kept off the
  gate's sides (a robots' gate is 6 m: only the great gate, 16 m, takes the
  bigger demigods).
- **Shacks** break like one-storey homes: 15 hit points, two pieces of
  rubble. A broken shack is gone, and the sprawl's meshes are rebuilt, all
  of them, which may hitch on the Deck (CITY TEST only).
- **Rubble** falls, bounces once and lies where it lands: lumps in the
  storey's plate (a shack's scrap), up to 800 at once (the oldest goes). It
  isn't carried yet (part 3).
- **Your demigods in a city game start clear of the homes**: two of them
  used to stand inside first-ring homes (it didn't matter while homes
  weren't solid).
- **AUTO**: a city that loses storeys has less room, so AUTO prints storeys
  again as it always does for room (lost ones first is part 4).
- **The AI** has the same rule: walking about a city slowly, it slides round
  homes; at a run, or dashing, it wrecks them, its own included.
- **Not in part 1**: damage looks, melt, weapons, sight and cover, the
  temple and wall panels falling (part 2); room, the flattened, carrying
  rubble, the cut tube drop and fear (part 3); mending (part 4); the ground
  under (part 5).
- **Tests**: `crates/sim/tests/sim/breaking.rs`.
- **Tools**: `--city-wreck` (CITY TEST broken here and there as a fight
  would leave it).
- **Cost**: the sim at 0.13 ms a frame in CITY TEST, as before; CITY TEST's
  wide view draws fewer triangles wrecked than whole. Deck check: open.

## Part 2, as built (2026-12-24)

The owner picked "Yes, fire stays put" and "Careful at home". `bite.rs` is
the whole of it; `geom::ray_hit` and `geom::blocked` ask it what's in the way.

- **Every weapon bites a home.** Shells, lances, TOASTER, missiles, the
  fusion pulse and PURPLE PUNCHER's ball land on the storey and the plate
  you see. A blow is spent on that plate and then the ones nearest it: at 1
  a plate is pushed in, at 4 it's knocked out. The storey loses as much, and
  gives way at none left of its 30, or with seven of its twelve plates out.
- **A dent is where it was hit.** The first blow that pushes a plate in
  leaves its dimple there (to an eighth of the plate); the ones it spills
  onto dimple where their dice say.
- **Holes let shots and sight through:** into the room, onto the far wall
  from inside, and out if that's gone too. So a gun held on one spot drills
  a home through and then stops hurting it; to bring a storey down you sweep
  along the wall. A roof and a floor always stop a shot.
- **What stops a shot:** the storeys' boxes, the temple's walls, tiers and
  pylons, the shacks, the wall, a furnace and the gates' towers (these two
  can't be hurt). What's built onto a home's sides, and its head, don't.
- **Blasts** hit every storey, shack and wall panel within 10 m, less
  further off. A big gun digs no crater where it hit a building.
- **Fire:** a plate out sets its storey burning for 25 s, at 0.4 hit points
  a second: a third of a storey, unless it's hit again. It never spreads.
  A storey with less left than that goes by its own fire.
- **Robots fall out:** a plate out drops one of the city's idle robots, one
  you can't see standing about, out of the hole. It tumbles, lands in a heap
  and gets up dazed; from the third storey up it's flattened.
- **The temple:** 400 hit points, weapons only. Smoke at its gate and
  front under two thirds, thicker and burning under a third. Down, it goes to
  a heap, what it was printing is lost, and yours says `Temple down.` It's
  placed again on its own ruin (on AUTO the city does it by itself).
- **CITY TEST's wall:** a panel at a time, 60 hit points; the gap lets a
  demigod through and leaves a stump.
- **Your side's AI is careful in its own city:** under the careful speed
  and no jets, till a foe it can see is within 90 m. A rival isn't.
- **Not as designed:** energy doesn't glow on a storey (lances aren't held
  on it now, spec 18). A blast on the ground by a home still digs, and what
  it does to the ground under a home is part 5.
- **Feel:** `plateOut` and `templeDown` (spec 01); sounds `dent`, `plate`,
  `catch` (a whoomp) and `crackle` from the nearest fire.
- **Cost:** the stress test's sim is 4.4 ms a frame on the build machine,
  0.5 of it looking for homes in the way of shots and sight.

`--city-wreck` now shows CITY TEST shot up by the real thing. Tests:
`biting.rs`. **Deck check: open.**

## Parts 3 and 4, as built (2026-12-24)

What a broken storey costs, and how it comes back. `haul.rs` is the
fetching, `print.rs` the arms' mending and cutting, `mood.rs` the fear.

- **One was in it:** a storey that gives way flattens one of the city's idle
  robots that you can't see, and leaves it in the rubble. A city never loses
  its last six this way. The beds go with the storey.
- **Rubble goes home:** within 60 m of the furnace, idle robots fetch what's
  lying there and tip it in: a storey's four pieces at 2 metal each, a plate
  shot off half, a shack's piece 1, and the flattened 1 (after lying 3 s,
  carried like a tray). At most half a camp hauls, so ore still comes in.
- **A fallen demigod is cut up:** an arm with nothing to print or mend cuts a
  piece off a wreck in reach every 1.5 s, one for every 6 tons, 4 metal each
  (BARRY: 36). Robots carry them in. (Spec 13 had an arm cutting it into
  parts and four robots to a part; this is one robot to a piece. An arm or a
  leg shot off a demigod still fades where it lies.)
- **Mending:** idle arms put plates back, one a second for 0.16 metal, holes
  before dents, the oldest damage first. The last hole closed puts the fire
  out. The temple gets 53 hit points a second for the same. The city's panel
  says MENDING.
- **AUTO puts back what it lost**, nearest the furnace first and before any
  new growth, once it has been quiet for 10 s with no rival within 110 m. On
  PLACE it stays lost.
- **Fear:** each storey you break in your own city counts as one of your own
  flattened (spec 20), with no honour in it. Another demigod's doing isn't
  yours.
- **The yard:** robots that come home now spread out over the yard; they used
  to stand on one spot.

**A storey broken gives back what it costs to print** (8 metal), if it's all
fetched. The price is the time, the robots and the beds. Say if that's too
kind. Tests: `hauling.rs`. **Deck check: open.**

## Plate and frame: how a home breaks (mocked up 2026-12-09, built 2026-12-24)

The owner asked why homes don't break like the ground, then: "I want the
buildings to be destructible in a way that feels satisfying like the
ground but makes sense for buildings being destroyed."

**What makes the ground satisfying:** a hit takes a bite exactly where it
lands, the bite stays, the bits fly and fall, and enough bites bring down
what stood on them. **What makes sense for a home:** it isn't solid. It's
a frame with plates hung on it and rooms inside. So a home bites the way
a home would.

- **A storey is a frame and twelve plates.** The frame is a slab under it,
  a slab over it and a post at each corner. The plates are its walls,
  three a side (`homes::panel`). Whole, a storey is drawn as one box, as
  now; once hurt, as its frame and plates.
- **A hit bites the plate it lands on** (`homes::panel_at`), the way a
  shot bites the ground where it lands:
  - a small hit **crumples the plate in** where it lands, like a kicked
    can: a dimple bent into it, creased where the metal buckled, deeper
    with each hit; its window pushed in with it and dark;
  - a big hit, or a second hit on a pushed-in plate, **knocks it out**: it
    flies off as a piece of rubble in its colour, spinning away from the
    hit, with dust, a crunch and a small rumble;
  - a blast knocks out the plate it lands on and pushes in the ones beside
    it and over and under it: a bigger weapon takes a bigger bite, as it
    makes a bigger crater.
- **The hole shows what's inside:** torn plate round its edge, the rods
  that held it bent out, and the room behind: its floor, a bunk, and its
  lamp, lit when someone's in, so a hole glows like a window. From across
  the city, a shot-up home is dark gaps and lit rooms.
- **The bites add up, and the storey gives way.** A storey still has its
  hit points (Numbers), and a plate knocked out takes its share. It gives
  way (pancake, as part 1 builds it) when its hit points are gone, or
  sooner, when **seven of its twelve plates are out**: a storey with no
  walls can't hold up what's over it. So you can chew through a home's
  middle and watch the top come down.
- **Wading bites too:** a demigod going through fast knocks out the plates
  it hits on the side it comes in, before the storey goes. Its shape is
  left in the wall.
- **The same everywhere:** the temple and CITY TEST's wall are plates on a
  frame as well, with harder plates (the temple's hit points). The shacks
  stay one piece: too small to bite.
- **Repair is re-plating** (the owner: "repair yes reprint no"): the
  surgeon's idle arms put plates back and push dents out, a plate at a
  time, cheaply. A storey that gave way is gone; on AUTO it comes back
  as a print, on PLACE when you place it (9).
- **Fire and smoke spill out of the holes** (the owner, 2026-12-10: "I
  think what would sell it is fire and smoke spilling out of the holes"):
  - a plate knocked out sets its storey **burning** (`BURN`, a starting
    25 s): flames lick out of the top of each of its holes and curl up the
    wall over it, fire burns on the room's floor behind, and thick black
    smoke pours out and climbs, so a burning home stands under its own
    column of smoke from across the city;
  - once it's burnt out, the storey **smoulders**: a thin grey thread from
    each hole, for as long as the hole is there;
  - re-plating a hole puts its fire out; a storey that gives way takes its
    fire with it, into the rubble;
  - flames and smoke are the game's own (the blasts' and the jets'):
    polygons, dithered away, never blended;
  - nothing goes up from a home too far to see (`SMOKE_FAR`, 240 m), and
    the flicker comes from the home's own dice, not the game's;
  - **its sound and feel are still to come** (part 2): a crackle by
    distance, louder close, and a whoomp when a plate goes and the storey
    catches.
- **Shots and sight go through a hole** (the owner, 2026-12-09: "yes"): a
  knocked-out plate lets a shot, a beam and the AI's sight through, to
  hit the room's far wall, or out the other side if that plate's gone
  too. A shot-up home stops being cover.
- **Robots fall out** (the owner: "yes that would be funny"): when a lit
  room's plate is knocked out, the robots in it tumble out of the hole,
  land in a heap, get up dazed and run home (or are flattened if it's high
  enough to hurt). A room with nobody in stays dark and drops nobody.
- **Nothing tips over,** and the storey stays the unit that falls
  (answers 2 and 4). Plates are only how a storey shows its damage and
  where it's weak.

**The mockup.** `--city-wreck` now also shoots up some of CITY TEST's
homes: holes, dents, a tower bitten on four storeys, most of them burning
and the rest smouldering (the smoke run for five seconds first, so it has
built up). Nothing in play bites plates or starts fires yet.

- **The sim** keeps each storey's plates on `print::Floor` (`holes` and
  `dents`, a bit a plate, and `burn`, how much longer it burns) and knows
  where they are (`homes::panel`, `homes::panel_at`). `wreck::smoulder`
  sends the fire and smoke up out of the holes every frame, and counts
  the burning down. Nothing sets them in play.
- **The look** (`citygfx::storey_body`) draws a hurt storey as its frame,
  its plates, the room behind and the tears. A crumpled plate is a grid
  bent in round one to three dimples (`citygfx::crumpled`); in the mockup
  the dimples' places come from the home's dice, and in play each dent
  would keep where it was hit. A home is rebuilt when its plates change,
  like when it loses a storey. A hurt storey costs about 1,000 triangles
  more than a whole one, and only near: far off, a home is drawn whole.
- **First mocked up with folded plates** (a dent folded each plate in at
  its middle). The owner asked for the other options, and the
  recommendation (plate and frame, with crumpled metal for the dents) was
  mocked up in its place, 2026-12-09.

### Other ways to break a home

The owner asked what else there is (2026-12-09). Each takes a bite where
the hit lands, except the last.

| Way | What you'd see | Cost and risk |
|---|---|---|
| **Plate and frame** (mocked up) | Plates pushed in or knocked out, the lit room behind, the storey giving way with most of its walls gone. | Cheap: a few bits a storey. Bites come in plate-sized steps (about 2 m). |
| **Crumpled metal** | The wall dimpled in where it's hit, like a kicked can, deeper with each hit; a hard enough hit tears it open. The home's own mesh bent round each hit. | The most "thunk" for a metal home. Bending a mesh round hits is new code, and a tear is harder to show than a gap. **Recommended with plate and frame, and mocked up that way:** plates dimple where hit instead of folding, and a big hit still knocks the plate out. |
| **Pre-broken chunks** | Each storey built from a dozen jagged pieces that fit together. A hit knocks out the piece it lands on, and it falls whole, tumbling. Looks like concrete or cast iron breaking. | More pieces to draw and keep. The jagged look fits stone better than plate. |
| **Fine voxels, just for homes** | Bites of any shape, right where they land, like the ground but finer (0.5 m). | The most like the ground, the most memory and remeshing, and the risk the owner named in the browser's spec 38: "ground that looks like buildings". |
| **Damage stages** | Each storey has a few looks (whole, battered, gutted), swapped as it's hurt. | The cheapest, but the damage isn't where you hit, so it isn't like the ground. |

**Why not the ground's own voxels?** The ground's cells are 4 m, about
half a home: a bite would take half a storey and leave blocks, which is
"ground that looks like buildings", the thing the owner warned against
in the browser's spec 38. Finer cells just for homes would cost memory
and remeshing for every home in a city, and still wouldn't look like
plates on a frame.

## Kept and changed (from the browser's spec 38)

**Kept:**
- Floors that lose their support drop onto the ones below: a pancake, not
  a crumble.
- The thunk scales with what falls, with dust.
- The AI's cover picking needs no change: it already tests sight against
  the world, so buildings count as soon as the test sees them.

**Changed:**
- **Storeys, not voxels.** Homes here are printed storey by storey and are
  meshes, not ground. Putting them in the ground grid was the riskiest part
  of spec 38 and too heavy for the Deck.
- **No rigid pieces tipping over** (answer 4).
- **No `BUILDING DOWN.` for homes.** A city has dozens; only the temple
  gets a line.

## Design

### 1. The sim knows a home's shape

- Each storey is a box in the sim: its width, depth, height and how far
  off centre it sits. These come from the same dice the look uses today
  (`citygfx::storey`), moved into the sim (`print.rs`), so **the box a shot
  hits is the storey you see**.
- Hit tests go through a city's ring first (its reach), then its
  buildings, each turned into its own frame: a few dozen box tests at most
  per ray.
- What's built round the storeys (lean-tos, tanks, stairs, turrets,
  porticos) isn't hit: shots pass through it. It goes when the storey it
  stands by goes.
- A home remembers which of its storeys still stand, so storeys that drop
  keep their looks (the look is still by the storey's own number).

### 2. Each storey takes damage

- **A storey has hit points** (Numbers), and shows its damage on its
  plates: pushed in, knocked out, the room behind showing ("Plate and
  frame"). Sparks where it's hit; smoke from a storey under a quarter.
- **Energy melts it**, as it does a demigod's armour ("melt belongs to the
  target"): the glow is the storey's, and it cools on the storey.
- At no hit points left, it **gives way** (4).

### 3. What hurts them

| Source | What it does |
|---|---|
| Shots and beams (every weapon) | Damage to the storey hit, as they'd do to armour. |
| Blasts (ANGRY BEES, FIRECRACKERS, the OOPS BUTTON) | Damage to every storey in the blast, less further out. |
| A punch (PURPLE PUNCHER's balls, any fist) | Big damage to the storey at the fist's height; a top storey punched out throws its rubble away from the punch. |
| A foot coming down from the air (a jump, the jets, landing a dash) | The home under it is flattened whole: crumple (4). |
| Wading (walking or running into one) | The storeys the legs and body push through take a blow by the demigod's mass and speed (5). |
| The dash and BIG SCOOPER's ram | As wading, harder. |
| The ground going (a crater, a tunnel under it) | The storey on the ground gives way, and the rest pancake into the hole. |

### 4. How a storey gives way

- **Pancake:** a storey with storeys above it breaks into rubble, and
  everything above drops one storey onto what's left, landing with the
  squash and wobble a home does when a storey finishes printing, but
  bigger. Then dust and a thunk.
- **Off the top:** the top storey breaks and its rubble falls round the
  home (away from a punch).
- **Crumple:** a foot from the air flattens the home whole: every storey
  to rubble in a pile on its pad, with a big puff of dust.
- **Nothing tips over** (answer 4). A tall CITY TEST tower cut at its foot
  pancakes straight down, storey after storey.
- **Drawn cheaply:** a dropping stack is the home's own mesh, cut at the
  break (the renderer already cuts a home at a height while it prints) and
  moved down. Rubble is lumps in the home's colours, a batch for the whole
  city.

### 5. Careful or fast: stepping round, or wading through

- **Careful** (the owner: "if they are carefully moving it should step
  around"): a demigod moving slower than its careful speed (Numbers) breaks
  nothing. Its feet land clear of the homes' pads (the gait picks a spot
  off them; feet still never slide), and its body is eased round a home it
  meets, as round a soft wall, with no damage. So you can walk home through
  your own city slowly and leave it standing.
- **Fast** ("but move too fast and it crushes"): above that speed, legs
  and body push through storeys; each storey they meet takes a blow by
  mass and speed, and a storey that gives way costs a hitch in the stride
  (a short loss of speed, a camera bump, a crunch). A light demigod at a
  run takes a storey or two off; a heavy one, or a dash, goes through a
  home and out the other side.
- **The same for everyone**: yours and the rivals', in any city. A raid at
  speed wrecks; a careful walk doesn't.
- **Where it can't fit** (homes closer than its stride, the sprawl's
  shacks), a careful demigod slows to a stop at the gap rather than break
  anything; push faster to go through.
- **The temple stops a demigod** (as `08-buildings.md` already says): it
  is solid to feet and bodies, and only weapons hurt it.

### 6. Homes stop shots and sight, now (answer 7)

- **Shots:** every weapon's ray and every shell's step tests homes and
  the temple along with the ground and the mechs (`geom::ray_hit`). A shot
  stops at a storey and hurts it.
- **Sight:** the AI's line-of-sight test tests them too (`geom::blocked`).
  So a demigod behind a home is hidden, and the AI's cover picking uses
  homes as cover without any change.
- **Lock-ons:** a missile lock needs sight, so homes break locks; missiles
  in flight that meet a home hit it.
- **Your aim:** the crosshair's point stops on a home, as it does on the
  ground.

### 7. The temple: hard to break (answer 5)

- **One piece**, with many times a storey's hit points (Numbers). Only
  weapons hurt it; it stops feet and bodies.
- Its damage shows in stages: dents, then holes and a dark eye, then fire
  and smoke at its gates.
- **When it falls** it crumples into a big pile: a lot of rubble, a lot of
  metal. A demigod it was printing is lost, its metal in the pile. The city
  makes no demigods until a temple stands again. The flame is in the
  furnace, so the city is still whoever's it was.
- **Its line**: when yours falls, a flat line: `TEMPLE DOWN.` (the owner:
  "keep").

### 8. What a lost storey costs

- **Room:** four cultists a storey. Those inside when it goes are some
  flattened, the rest out of house: they keep working, and the city makes
  no cultists until it has room again (`13-furnace-and-surgeon.md`).
- **Rubble:** four pieces a storey, for the cultists to carry to the
  furnace inside the city's reach (2 metal each, `13-furnace-and-surgeon.md`).
  Outside the reach it lies and fades. Feet press through rubble: it's low,
  and not ground you stand on (feet never slide).
- **Mood:** wrecking earns fear (`../vision.md`). Your own homes,
  wrecked by your own demigod while you're in it, scare your city.
- **Tubes:** the drop into a broken home is cut; the main run stays. A
  storey reprinted joins it again. (Breaking the tubes themselves stays
  M4.)

### 9. Repair, and rebuilding on AUTO (answers 6 and the second 2)

- **Repair:** a storey that's damaged but standing (and the temple) is
  mended by the surgeon's idle arms: a short print over the damage, its
  glow and hiss, and a little metal. The arms take mending after the
  printing jobs, oldest damage first.
- **On AUTO it rebuilds** (the owner: "no on auto it rebuilds"): a home
  that lost storeys gets them back, each a print job like any storey, as
  the metal allows; lost storeys come before new growth in AUTO's queue,
  nearest the furnace first. A fallen temple is queued again, as AUTO
  already does for a city with none.
- **On PLACE nothing rebuilds by itself:** a lost storey stays lost until
  you place it, as you'd place any storey.

### 10. Feel and sound (new rows in `01-thunk.md`)

| Row | When | Camera | Body | Sound | Rumble |
|---|---|---|---|---|---|
| `storey_hit` | A shot or blow on a storey | (none) | sparks, a few chips of plate | a clank, a crack | only a punch's |
| `storey_down` | A storey gives way (pancake or off the top) | a kick, by distance | the stack drops and squashes, dust out of every side | a crunch, then the stack's thud and sub-bass | a heavy pulse, near |
| `crumple` | A foot from the air flattens a home | the landing's, bigger | the home folds into its pile, a big ring of dust | a long crunch, sub-bass | the landing's, longer |
| `wade` | A demigod's body breaks a storey | a bump | a hitch in the stride | a crunch | a short thud |
| `temple_down` | The temple falls | a long shake, by distance | it folds in from the top, dust and fire | a deep collapse | long and heavy, even far |
| `mend` | An arm mends a storey | (none) | the patch glows and cools | the print's hiss | (none) |

### 11. Numbers (starting values, tuned in a balance issue after play)

| What | Start | Why |
|---|---|---|
| A storey's hit points | 30 | About a light demigod's torso: a punch and a half, a couple of missiles. |
| The temple's | 400 | Many storeys' worth: a few heavy demigods' torsos. |
| Wading blow | mass × speed, so a walking light demigod breaks a storey in a step or two | It should be faster to go round, satisfying to go through. |
| Hitch | a third of the stride's speed for a quarter of a second, a storey | Felt, not a stop. |
| Mending | a storey in 6 s, a tenth of its print's metal | Quick, but not free. |
| Careful speed | half the demigod's walking top speed | Under it, step round; over it, crush. |
| A wall panel's hit points | 60 | Twice a storey: the wall is meant to hold. |
| A shack's hit points | 15 | Half a storey (part 1). |
| Foot clear of a pad | 0.5 m | Part 1. |
| Falling onto a home to flatten it | faster than 3 m/s | Part 1: a jump or the jets coming down, not a step. |
| Plates out before a storey gives way | 7 of 12 | More than half its walls. |
| Re-plating | a plate in 1 s, a fiftieth of a storey's print metal | Mending is putting plates back. |
| A storey burns, once a plate is knocked out | 25 s, then it smoulders | Long enough to see the column across the city; not a city on fire for good. |

### 12. CITY TEST's wall and shacks (the second 4)

- **The wall** (the owner: "it should be able to be shot down but not
  walked through"): solid to demigods, as the temple is, and hurt only by
  weapons. It breaks a panel at a time (the stretch between two posts):
  a panel with no hit points left falls in with dust, leaving a gap a
  demigod can walk through. Gates stay open.
- **The shacks** break like one-storey homes, with less in them: half a
  storey's hit points, two pieces of rubble.

## Code touchpoints

- `sim/print.rs`: storey boxes (the size dice moved in), hit points a
  storey, which storeys stand, the temple's hit points; giving way; the
  pancake.
- `sim/geom.rs`: `ray_hit` and `blocked` test buildings.
- `sim/combat.rs`, `beams.rs`, `missiles.rs`, `fusion.rs`, `melee.rs`,
  `dash.rs`, `digger.rs`, `dig.rs`: each hit hurts the storey it reaches.
- `sim/gait.rs` and `drive.rs`: careful stepping (feet off the pads, the
  body eased round), wading and its hitch above the careful speed; the
  temple and the wall stop a demigod.
- `sim/print.rs` (`auto`): lost storeys rebuilt first on AUTO.
- `sim/sprawl.rs`: wall panels' hit points and gaps; shacks break.
- `sim/crowd.rs`, `factory.rs`: room lost, cultists out of house, the
  flattened; rubble jobs (with part 4).
- `sim/city.rs`: the arms' mending.
- `game/citygfx.rs`, `scene/cities.rs`: damage looks, the dropping stack
  (cut and moved), rubble lumps, the cut tube drop.
- `game/audio`, the effects sink: the new rows.

## Part 5, as built (2026-12-24)

What stands on ground that's dug, blasted or slides away comes down.
`under.rs` is the whole of it; `dig.rs` tells it where the ground moved, and
nothing else is looked at.

- **When:** nine places under a building are looked at. With most of them
  gone more than 1 m down, it falls. A crater beside a home, or one that
  only takes a corner, leaves it standing.
- **A home drops straight into the hole.** Nothing tips. From 1.5 m it loses
  its bottom storey, and one more for each 2.5 m past that; the rest stand
  in the hole, squashed and wobbling as a pancake does. If that's all of
  them, it goes flat.
- **A temple** takes 40 hit points for each metre it drops, of its 400.
- **A shack** breaks.
- **An empty plot or a ruin** goes down with its ground, so what's printed
  there next stands in the hole. Nothing fills holes in yet.
- **The digger:** a tunnel whose roof stays up does nothing. Homes your
  digger brings down count towards your city's fear, a storey each, as ones
  you stamp do.
- **Not covered:** the furnace, the wall and the tubes' posts don't fall.
- **Feel:** the ground's `collapse` as it goes and `storeyDown` as it lands,
  harder the further it fell.
- **Tests:** `crates/sim/tests/sim/undermined.rs`. **Tools:** `--city-hole`
  (CITY TEST with holes dug under three homes).
- All the numbers are starting values. Deck check: open.

## Parts, in order

1. **The shape in the sim, careful and fast:** storey boxes, hit points,
   pancake and off the top, the crumple from the air, stepping round when
   careful, wading and its hitch when fast, the temple and the wall solid;
   rubble lies where it falls.
2. **Every weapon, and sight:** shots, beams, blasts and punches bite
   plates and hurt storeys and the temple ("Plate and frame"); a storey
   gives way with seven plates out; wading knocks plates out; homes stop
   shots and sight; the temple can fall.
3. **What it costs:** room, the flattened, rubble carried to the furnace
   (with `13-furnace-and-surgeon.md` part 4), the cut tube drop, fear.
4. **Repair and rebuilding:** the arms mend damage; AUTO rebuilds lost
   storeys and a fallen temple.
5. **The ground under:** craters and tunnels drop homes.

Each part ends playable, with its feel rows, and waits for the owner to
play it before the next system.

## Acceptance criteria

- Headless tests:
  - a storey's box is where its look is;
  - a shot stops at a home and hurts the storey it hit;
  - sight through a home is blocked, and an AI behind a home can't see
    you;
  - a storey that gives way drops the ones above it by one storey, and
    they keep their looks;
  - a foot from the air flattens a home whole;
  - a demigod under its careful speed walks through a city and breaks
    nothing, its feet never on a pad; over it, wading breaks storeys and
    slows it; the temple and the wall stop it;
  - nothing tips over;
  - the temple falls only to weapons, and stops making demigods until a
    temple stands again;
  - a lost storey costs its room and leaves four pieces of rubble;
  - the arms mend damage; on AUTO lost storeys and a fallen temple are
    rebuilt, before new growth; on PLACE nothing comes back by itself;
  - the wall falls a panel at a time, to weapons only;
  - the same hits always break the same way.
- Screenshots and a clip: a home shot to pieces storey by storey, a
  demigod picking its way through a street and then running through it, a
  jump landing on a home, the temple falling, a gap shot in the wall.
- On the Deck: breaking a home is felt, wading through a city is fun and
  not a slog, and a fight in a city costs nothing you can see in the frame
  rate. **Deck check: open.**

## Ask

The first two rounds are answered (2026-12-09); see the answers above.

1. Part 1 makes a demigod moving slowly **slide round** a home it walks
   into, rather than stopping at it. Is that the "step around" you meant?
2. ~~Should the AI walk carefully in its own city?~~ **"Careful at home"**
   (2026-12-24): built.
3. ~~Plate and frame, with crumpled metal?~~ **"Yes, fire stays put"**
   (2026-12-24): built, burning costs a storey and doesn't spread.
4. A hole lets shots through, so to drop a storey you sweep along its wall.
   Is that right, or should a room take the rest of a shot that comes in?
5. A broken storey's rubble is worth what the storey cost. Is losing time,
   beds and a robot enough of a price?
