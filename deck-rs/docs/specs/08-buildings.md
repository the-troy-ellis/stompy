# Buildings: the cultists' homes and the temple factory

| | |
|---|---|
| Status | **Proposed** (2026-11-29; the owner: "plan out the style of the buildings and temple factories and how they pop up, the buildings should be proportional to the number of cultists"). Mockups shown to the owner; waiting on the Ask below; no code yet. **Partly superseded** (2026-12-03): the vision walk-through puts the smelting in a furnace at the city's middle and has the surgeon print the buildings you place, homes making cultists (`13-furnace-and-surgeon.md`). The look below stands; the pop-up by count, the hoppers and the smelter don't; Ask 4 and 5 are answered there. |
| Milestone | P2, the engine, part 4 (buildings at two scales, `../parity.md`); the growth rule feeds P4 |
| Depends on | `../world.md` (temples are factories, the honour of the foot), `07-crowd.md` (the cultists), `02-look.md`, `01-thunk.md` |

## Summary

The tiny robots are **cultists** (the owner). Their city is homes they
build for themselves round a **temple**, the factory that turns ore and
salvage into demigods. The owner: the buildings are **proportional to the
number of cultists**. More cultists, more city; and you can watch it grow,
because a building **pops up** when it's needed.

This spec is the look and the rule. The loop that makes more cultists (ore,
feeding, the builder demigod) is P4. For now the count comes from the
crowd, and the buildings follow it.

## Proposed

### Two scales

- **The cultists'**, 2.4 m a storey, 1 to 3 storeys. A cultist is 1.6 m; a
  demigod (7 to 9 m) stands three storeys over its homes and can step on
  them.
- **The demigods'**, 7.5 m a storey: the temple. The dead cities' towers
  come later (P6).

### The style: built in their gods' image, from what they have

The leading direction (the owner, 2026-11-29: "Do a mockup of A's
materials and B's shape", after four directions were talked through:
scavenger shanty, built in their gods' image, factory as cathedral, built
of ore). **The cultists build what they worship, out of what they have**:
scrap materials, in the shapes of their city's demigod, copied a little
wrong.

- **Each home is a little copy of the city's patron demigod**:
  - **the bottom storey has its legs**: stubby posts with feet either side
    of the door;
  - **the middle storeys are its body**;
  - **the top storey is its head**.

  In a BARRY city that head has the one round eye with its six-blade iris
  glowing teal, a brow, the coil fins under it, the tag and the antenna.
  In a city built in BIG TROUBLE's image, a small porthole eye glows under
  a cocked heavy lid, with a jaw over the door, coil-spring porch posts
  and the mohawk crest on the roof. One or two borrowed features a home,
  never ten.
- **The temple is the patron's head at demigod scale**, on a stepped body:
  - the assembly door is its mouth, with gantry bars across the top like
    teeth;
  - the tribute stairs climb either side of the mouth to a ledge under the
    eye, and the ore is tipped in through the iris, where the smelter
    glows;
  - the coil fins under the eye glow with the smelter's heat;
  - the jet capacitors are teal tanks on its shoulders, the smelter's
    stacks are its ears, and its antenna flies the city's banner;
  - the tag the cultists tie on is demigod-sized.
- From outside walking in, you see the homes' backs (the doors face the
  temple). Open: should the eyes look outward, keeping watch, while the
  doors face the temple?

**A bit Bauhaus** (the owner, 2026-11-29: "Can we make it a bit bauhous
looking?"). The same demigod shapes in clean primary forms, mocked up:

- **Homes**: white cubes lifted on two columns with feet (the patron's
  legs; the entrance in a black core between them), storeys stacked a
  little offset and cantilevered, a black strip window on each, a flat
  black roof slab overhanging with a thin rod rail and the mast, one whole
  wall in the city's colour, a round stair drum in the city's colour on
  the taller ones. The eye is a clean circle in a black frame, the brow a
  flat slab; a scrap patch or two left on (the cultists still built it).
  Doors sometimes red.
- **BIG TROUBLE's city**: grey and white blocks on coil-spring columns,
  the cocked lid a tilted cantilevered slab over a small round window, the
  mohawk a row of vertical roof fins in its orange, the jaw a deep canopy.
- **The temple**: a long white factory block with a glass curtain wall
  and an exposed diagonal stair up its front; the head offset to one side,
  a white cube with the great round eye, a flat brow slab and one side all
  in the city's colour; the mouth a wide black door under a red lintel;
  the ears plain grey cylinders; the capacitors two teal drums on the
  roof; a tall sign tower in the city's colour with ORE TO ORE down it in
  block letters.
- The city's two colours are Bauhaus primaries already (slate blue,
  mustard); red is the one extra, for doors and lintels, on both sides.
- In the cockpit mockup the eyes face outward and the doors face the
  temple (the entrances sit under the houses, between the legs).

The rest of this section is the materials and the rules that hold in every
direction.

- **Homes look scavenged.** Drums and boxes of plate stacked up: bare
  steel, rust, pale steel, ore-clay. They are riveted, with a porthole on
  each storey, a pipe down the back and an ore heap by the door.
  - Storeys narrow as they rise: stacked, not designed.
  - A home has a dome or a pitched roof, topped with an aerial and banner
    or a chimney puffing steam.
- **The city's paint only as trim.** Doors, a band under each roof and the
  banners are in the side's colour (yours slate blue, theirs mustard), as
  the demigods are. A city is told by its trim, and stays readable on every
  place's ramp.
- **Lamps.** A lit window on each upper storey, warm, glowing at night.
  An empty storey is dark.
- **Reverence, shown.**
  - Every door faces the temple.
  - The homes stand in rings round it, leaving two roads clear: the
    tribute road to its stair and the hall road from its assembly door.
  - About one plot in nine is a **shrine**: a slab with ore heaped on it
    and a statuette of the city's demigod, slightly wrong (one leg too
    long).
- **Flat-shaded, few faces, dithered**, like everything else. Each home is
  built from a **kit of parts**, so a city is a handful of shapes drawn
  many times:
  - storey modules (drum and box);
  - roofs (dome and gable);
  - tops (aerial with banner, chimney);
  - door, porthole, pipe and ore heap.

### The temple factory

Demigod scale, and the heart of the city:

- **A stepped hall of plate and pipe.** Its tiers grow with the city: 1
  when founded, 2, then 3. A bigger temple builds bigger demigods
  (`world.md`). Each tier's edge is banded in the city's paint.
- **The tribute stair** up the front, where cultists climb with ore on
  their heads to the **hoppers** on top: two funnels the ore is tipped into.
- **The smelter's stacks**, glowing at the top, steaming.
- **The assembly hall's door** on the side, demigod-sized, under a gantry.
  New demigods walk out of it while the cultists cheer.
- **A statue** of the city's demigod on a plinth on top, slightly wrong:
  its head on crooked, an arm too many.
- **Banners** down the front, and the rite carved over the hall's door in
  polygon letters: ORE TO ORE.

### Proportional to the cultists

- **A storey houses four cultists.** The city has as many storeys as its
  cultists need: 24 cultists make 6 homes and 6 storeys; 160 make about 18
  homes and 40 storeys; 560 make about 50 homes and 140 storeys (the
  mockups).
- **It grows outward like a mound.** Homes go in rings round the temple.
  The inner rings build up to 3 storeys, the next to 2, the outer to 1, so
  the city is tallest by the temple and spreads at the edge. Each new four
  cultists add a storey to the lowest home in the innermost ring that has
  room. When every home in that ring has at least one storey, a new home
  opens on the next plot.
- **The temple's tiers** follow the count too (proposed: tier 2 at 100
  cultists, tier 3 at 400), each raised like a home, only bigger.
- **Shrinking**: when cultists are squished, the city has storeys to spare.
  Their lamps go out first. After a while (proposed: 30 s) the cultists take
  the top empty storey down, the pop-up backwards, from the outside in.
  Stomp a city and it visibly shrinks.

### How a building pops up

A building springs up in about a second, with a little thunk, because
thunk is the top pillar. From the mockup:

| Time | What happens |
|---|---|
| 0.0 s | A few cultists gather, stakes go in, dust puffs |
| 0.3 s | The frame springs up past its height |
| 0.5 s | It lands and squashes; the panels clack on from the bottom up |
| 0.8 s | It wobbles; the roof drops on |
| 1.2 s | The banner goes up, the lamp comes on, the cultists cheer |

- **A storey added to a home**: the roof springs up, the new storey slides
  in under it, and the roof drops back on.
- **The temple's new tier** rises the same way, slower and heavier: a deep
  thunk you feel from the cockpit nearby.
- **Felt**: a small `raise` feel row (a clank and a soft thump, rumble only
  close by). From the cockpit you watch the city grow as you walk through
  it.

### Stomping

Superseded by `17-breaking-buildings.md` (2026-12-09): homes break storey
by storey under every weapon, wading and a foot from the air; nothing tips
over; the temple stops a demigod and breaks only under heavy fire.

- **A foot that lands on a home flattens what's under it**: the storeys
  crumple into a pile of plate with a puff of dust. Cultists inside come
  out running (theirs) or are honoured (yours). Walking into one knocks its
  top storey off.
- **The temple is solid.** Demigods walk round it, not through it.

### How it's built

- **The sim**, `crates/sim/src/city.rs`:
  - a city is its temple (where, tiers), its plots (rings round the
    temple) and its homes (plot, storeys, kind, materials seed, being built
    or not);
  - the growth rule is a pure function of the cultists' count, so it is
    tested headless and is the same every run;
  - new `Raised` and `Crushed` events tell the game;
  - homes are boxes on the crowd's 8 m grid, so a foot's touchdown finds
    them as it finds cultists.
- **Drawing**: the kit's parts go out in the existing batches, one draw per
  part. A 500-cultist city is about 50 homes and 400 instances, which costs
  almost nothing next to the demigods. The pop-up's squash, stretch and
  wobble are drawn only, on springs, like the mechs' body motion.

**More shape** (the owner, 2026-11-29: "a bit too little shape for the
buildings. It's in the right direction though"). Four kinds of home, each
still legs, body and an eyed head, so a street isn't one shape repeated:

- **The tower**: tall and narrow, with a round stair drum in the city's
  colour, a glazed slot up it, corner windows wrapping a corner, and a
  balcony on each floor.
- **The bar**: long and low on two pairs of legs, a ribbon window its whole
  length, a rounded end, a roof terrace under a pergola, and the head as a
  box at one end of the roof.
- **The stepped house**: three storeys stepping back, each with a terrace,
  a rail and a planter of ore, an external stair up the side.
- **The round house**: a white drum on three short legs, ring balconies, a
  band of portholes, a flat disc roof cantilevered all round, and a small
  drum on top as the head's crown.

Every head has the eye in a recessed black frame, a cantilevered brow, a
roof slab with a rail, the mast and banner, and the tag. The way in is
under each home, between its legs, under a canopy in the city's colour.

**The temple**, reworked:
- a long hall with a sawtooth roof of north lights and a glass front;
- the head as a tall tower between two lower shoulder blocks, with teal
  capacitor drums on the shoulders;
- a cantilevered ledge with a rail under the eye, reached by a bridge from
  a glazed round stair tower;
- a deep canopy with a red edge over the mouth;
- ringed stacks for ears;
- the sign tower joined to the hall by a bridge.

**Each demigod has its own city** (the owner, 2026-11-29: "I like the idea
of each demigod having its own city"). Six city styles in the same
Bauhaus language, each from its demigod's look, painted in its side's
colour with the demigod's own accent as the second colour (proposed, not
yet mocked up):

- **BARRY's**: round eyes with irises, coil-fin vents, teal tanks; towers
  and round houses; civic and balanced (the mockups so far).
- **PURPLE PUNCHER's**: low and broad, shouldered blocks capped in purple,
  slit windows under heavy brow slabs, wrecking balls hung on chains from
  gantries, a punching bag in every yard. Its temple's eye is a wide slit
  under a scowling brow.
- **SKEDADDLE's**: light and leggy, homes up on long thin bird-leg stilts
  with ladders, glass bubble domes with a strut over the top, strings of
  amber lamps that flicker, bells. Its temple is a domed bird's head on
  long legs.
- **SLOWPOKE's**: low and armoured, roofs of lapped plates like a
  tortoise's shell, roller-shutter doors with hazard stripes, visor windows
  between pillars, wide streets. Its temple is a carapace with a turret
  head.
- **LONG LARRY's**: tall and thin, arched windows, masts with scopes and
  pennants; a city of watchtowers. Its temple is a tall arched head with a
  rangefinder mast.
- **BIG TROUBLE's**: crowded and patched, mismatched blocks, tilted slab
  lids, mohawk fins, coil-spring posts, more orange than anyone. Its
  temple's eye squints under a cocked lid.

### Streets (to plan with the ground)

The owner (2026-11-29), after the Bauhaus mockups: "Getting better but
needs more refinement. To make it feel more city like we'll need to figure
out streets which can be part of the ground / digging work." So streets
are ground, not buildings, and are planned with the voxel ground (P2 part
3). Homes front onto them. The buildings' look gets another pass once
streets exist to set them on.

**As built** (the owner, 2026-12-06: "Can we work more on the look of the
city layout", then picking streets in the ground, plot pads, and "The tubes
run over the center of the building's in its segment. This gives space for
the cultists to walk under the pipes"):

- **The streets are paving in the ground** (`print::street`,
  `Terrain::level`), laid flat when a city is founded: along the 8 spokes
  from the furnace out to 60 m, and in 3 rings at 34, 46 and 58 m, between
  the plots' rings, so each ring of homes has a street at its doors. 4 m
  wide (two corners of the 2 m ground). The paving is the top corner; dug
  through, the ground's own layers show under it.
- **Each plot has a pad**: an 8 m slab, a hand high, kerbed round its edge,
  with a gap in the kerb in front for the door (`citygfx::pad`). Drawn on
  every plot, built on or not, in the ground's colour.
- **A city's site is levelled** when it is founded (`print::lay_site`): flat
  out to 62 m at the land's average height there, so as much is cut as is
  filled, then graded back to the land round it over 30 m or more, never
  steeper than about 1 in 3. Before, only the streets were levelled, to
  the furnace's foot, so on a slope they stood out as banks with cliff ends.
- **The temple's double plot has a stepped pad**: a lower step reaching out
  in front of its door as a forecourt, and an upper one round the hall
  (`citygfx::temple_pad`). The ring street and its spoke run up to it.
- **The outer rings have more plots** (the owner, 2026-12-06: "There
  should be more buildings in each spoke as we get to the outer rings"):
  each gap between two spokes has 1 plot on the first ring, 2 on the second
  and 3 on the third (`print::PER_GAP`), spread evenly across the gap.
  The pads stay 8 m and never touch; the outer ones sit closer, so the
  outer rings read as a packed street front.
- **The temple's two gaps are its precinct** (the owner, 2026-12-07, a
  sketch round them: "This section that I outlined in blue should just be
  the temple"): no plots in them on any ring, and the whole wedge from the
  furnace out to the edge paved (`print::temples`, `print::street`). The
  temple stands at its inner end with a long forecourt in front, out of
  which a new demigod walks. That leaves 36 home plots in the other 6 gaps.
- **The temple is the surgeon's print hall** (2026-12-07): a court open to
  the sky with the bed the demigods are printed on, a gate in front, the
  sanctum behind; 28 m square, its middle 38 m out. See
  `13-furnace-and-surgeon.md`, "The temple is where the surgeon prints the
  demigods".
- **Every home is copied a little wrong** (the owner, 2026-12-07: "Is
  there a way we can make the buildings more varied looking?", then "lets
  also try option 1"). One kit, one seed per plot (`citygfx::home_seed`,
  from the city and the plot), and the seed picks:
  - **per storey** (`citygfx::storey`, its own dice, so a home keeps its
    lower storeys as it grows): a little wider or narrower, a little off
    centre, a shade of the paint, the windows (two, one, three or a slit),
    sometimes boarded up, a rust patch, a balcony or a box on the side;
  - **per home**: one of three kinds of legs, a canopy or a hood over the
    door, one or two pipes up the side, the roof's clutter (a tank, a
    dish, a stack, crates, a flag) and the head's details;
  - **built on** (the owner, 2026-12-08, asked whether homes in play get
    shapes too: "yes"; `citygfx::plain_adds`), one thing, sometimes two,
    each on its own side: a lean-to with its roof sloping off the house, a
    tank on legs piped in, a stair up the outside with a landing and a door
    at each storey, or a chimney tied on at each storey. Modest and
    hand-built, nothing grand. They rise with the print like the storeys.
  Each home is its own mesh, near and far, built when first seen (at most
  six a frame, so a city pops in over a few frames) and kept. A 3-storey
  home is under 4,200 triangles near and 320 far; a 10-storey one under
  12,000 near.
- **CITY TEST is a tall city** (the owner, 2026-12-07: "Yes do the
  mockup"): the middle ring's homes at 6 storeys and two towers of 10 on
  the outer ring, each in the middle plot of its gap (`state::tall`).
  Only a look: play's most (3, 3, 2) is as it was, and the homes still
  don't block or break. The extra storeys make room for more robots
  (568, up from 360). Homes taller than the tubes are fed through their
  side (`13-furnace-and-surgeon.md`, "The tubes").

### The wall and the sprawl (proposed, 2026-12-07)

The owner: "So here is a concept, there is a city wall at the edge of the
surgeons reach. The buildings inside house the upper class cultists,
(temple priests, wealthy robots). Outside of the walls are the lower class
miners / laborers the houses look much more hand built. This allows the
population to sprawl out more and makes the lore more interesting." Then:
"Yes do the mockup and write it into the spec".

**The idea.**
- **The wall is where printing stops.** The surgeon's arms reach 60 m
  (`city::REACH`) and the level site ends at 62 m (`print::SITE_R`).
  Everything inside is printed in metal. Past the wall the arms can't
  reach, so the robots build for themselves.
- **Inside: the upper class.** The temple's priests and the wealthy
  robots, in the printed homes (the kit above).
- **Outside: the lower class.** The miners and labourers, in shacks they
  built by hand from scrap, ore and what was left over. They are crooked
  and patched, on posts, built onto each other.
- **Built in their gods' image, from what they have** (the style above),
  split by class: the rich get the god's image, the poor get what they
  have. Some shacks have a can on the roof with an eye painted on it.
- **The population sprawls.** Inside, every bed costs the furnace metal.
  Outside it doesn't, so a city can grow past what it can print.
- **Class could carry the feelings** (`../vision.md`: devotion, fear,
  indifference). Priests near the temple lean to devotion. Miners outside
  lean to fear or indifference: they are the ones a stray foot lands on.
  Stomping the sprawl might cost less devotion than the inner city, and
  buy more fear.
- **The miners live nearer their work**, on the way out to the tunnels.

**The mockup, in CITY TEST** (`sim::sprawl`, `game::sprawlgfx`):
- **The wall** stands at 61 m, 7 m high, so a demigod looks over it. It is
  printed metal: riveted panels between posts, a band of the city's colour,
  teeth along the top, and lamps.
- **A gate on each spoke**: two towers and a lintel the robots walk under.
  The temple's spoke has the great gate, 16 m across and 14.5 m under its
  lintel, so the demigods it makes walk out. Its doors stand open and the
  city's eye is over it.
- **The sprawl, as big as a city gets** (the owner, 2026-12-08: "can we
  make the sprawl cover even more ground? I want to see what the max sized
  city would look like"): about 630 shacks in rows 7.5 m apart, from 6 m
  outside the wall out to 160 m from the furnace (`sprawl::SPRAWL_MAX`).
  - **Why 160 m:** it's half the 320 m between CITY's two cities of yours,
    so two cities this size would just meet. The whole city is then about
    320 m across, the wall a ring 122 m across in its middle.
  - **The layout** (`sprawl::keep`): packed by the wall, thinning further
    out, but strung out along the roads from the gates and in clumps here
    and there. There is an alley now and then, and the road out of each
    gate is kept clear. Ground too steep has none.
  - You start just past its edge, facing it.
- **Each shack** has:
  - its own seed;
  - posts down to the ground, braced where high;
  - a porch, and a body of two or three mismatched panels a little off true;
  - patches, a door, perhaps a curtain, and a window that may be lit;
  - a lean-to roof of ribbed plates;
  - sometimes a stove pipe, a lean-to on the side, a barrel or a heap of
    ore;
  - now and then a second storey up a ladder, and the painted can.
- **Two robots live in each shack.** They stand about it until there's
  ore to fetch. `factory::room` counts their beds. With the tall
  city inside, CITY TEST has about 1,830 robots (1,260 outside the wall,
  568 inside).
- **Only a look.** The wall blocks nothing. Robots and demigods walk
  through it, as they walk through the homes today. Nothing builds shacks
  in play: no city has a wall or shacks but CITY TEST's.
- **Cost:**
  - The wall is about 9,100 triangles. A shack is under 700 near and 36
    far.
  - The shacks are one mesh for each 40 m square of ground, near or far by
    distance, none past the fog: a few dozen draws for the whole sprawl.
  - The robots are drawn a batch for each shape, side and walk frame, not
    one at a time, so thousands cost a few dozen draws.
  - From the start, on the headless box: 509 draws and 741k triangles,
    against 1,427 draws and 674k for the smaller sprawl before. The sim
    takes about 0.06 ms a frame. Deck check: open.

**To decide after playing it:**
1. **Does the wall do anything?** Only a look, or does it block demigods
   at the gates, with the tubes running over? A wall that blocks is the
   first thing in a city that does: a big change for rival demigods coming
   in.
2. **How do shacks grow?** Free and on their own when the city is full,
   or from a share of the ore the miners carry, before it reaches the
   furnace?
3. **Can a robot move up?** For example, a shack family takes a printed
   home when one is free, or devotion buys a place inside.
4. **Who builds the wall?** The surgeon prints it (metal, a BUILD entry),
   or it's simply there.
5. **Do the robots use the gates?** Today they walk straight to the yard
   and the ore. Routing them through the gates would make the roads read
   as roads.
6. **Class in the numbers**: devotion, fear and indifference by class, and
   what a stomp inside or outside costs. A balance question, for its own
   issue.
7. **How big may a city get?** 160 m out is the mockup's guess, from how
   far apart CITY's cities are. Bigger cities would need them further
   apart, or sprawls that meet and merge.

### Inside, wealth (proposed, 2026-12-08)

The owner (2026-12-08): "What are ways we can make the central city look
significantly wealthier than the outer buildings?" Of the seven ways
offered, three were mocked up ("Go ahead"):

1. **Colour and finish.** Homes inside the wall are pale plate with brass
   trim: brass window frames, slit frames and eye ring, a brass rail on
   every balcony and roof, a flag where a poor home keeps crates, and a
   brass spire with a ball on the head. The wear (rust, patches) stays
   outside, on the shacks.
2. **Light.** Rich homes show their lit windows from far off, not only up
   close. Brass street lamps stand along the streets inside, lit warm.
   Shack windows are lit less often (about a third) and dimmer.
3. **The plaza.** Two, one either side of the temple's street, between
   the temple and the wall. Each is a pale paved square edged in brass: a stepped plinth with a gold statue of
   the city's demigod on it, a molten fountain beside it that glows and
   pulses, and four lamps.

**How it's built now:**
- **CITY TEST only.** All of it is gated on the city having a wall, so
  cities in play look as they did.
- The statue is the city's own demigod drawn in a new metal shader mode:
  its colours become a gold sheen, so it reads as cast, not painted.
- **Cost** (from the wide view on the headless box): 600 draws and 819k
  triangles, against 530 draws and 784k without it. A rich 3-storey home is
  under 4,400 triangles; the lamps and plazas under 30,000 for the city.
  Deck check: open.

**Not yet tried** (the other four ways): order (straight, even rows inside,
crooked ones out), ornament (carving, columns, crests on the homes), taps
(pipe taps that bring molten metal to the rich homes only), and robot
classes (priests and the wealthy look different from the miners).

**To decide after seeing it:**
1. Is brass the right rich colour, or should the rich wear the city's
   flame colour?
2. Does the statue stay, and is it always the city's demigod, or the one
   that has served longest?
3. Which of the four left to try, if any?

### Inside, who lives where (proposed, 2026-12-08)

The owner (2026-12-08): "Can we make the buildings in the inner city more
distinct from each other. Think through the class of robots that live
there". Earlier, they named who lives inside: "the upper class cultists,
(temple priests, wealthy robots)".

**What makes a robot rich here.** A city has two holy things, its flame and
its god, and one source of wealth, the ore the miners outside dig. So the
rich are the robots closest to one of the three:

| Class (placeholder) | Their job | Where | Their home |
| --- | --- | --- | --- |
| **Keepers of the flame** | Tend the furnace and its tubes. They hold the metal, so they're richest in it. | The inner ring, by the furnace | Squat and hot: dark iron and copper, iron straps up the corners, slit windows glowing orange, a molten seam at each storey's foot. Two tall stacks hooped in brass, embers at the top. A crucible on the roof. Their own tap off the city's metal: a copper pipe, a valve wheel, a basin glowing by the door. Two thick legs. Blinkers and a visor on the head. |
| **Priests** | Keep the temple and the shrines lit, and lead the devotion. | The middle ring, round the temple | Tall and pale: bone-white plate on a stepped plinth, one big eye window a storey (as their god's), two banners in the city's colour down the front with a brass eye on each storey. Two braziers burning on the roof. A brass halo, rayed, behind the head. |
| **Overseers** | Run the miners outside the wall and count the ore. | The outer ring, by the wall | Stepped and watchful: pale plate with the most brass, three windows a storey under awnings in the city's colour, a gallery railed in brass round every other storey. A telescope on a tripod and a searchlight on the roof, looking out over the wall. A spire, and a monocle on the eye. CITY TEST's two towers of 10 are theirs. |

So each class has its own outline from afar (stacks, halos, galleries) and
its own colour up close (iron, bone, brass). The rings already step in
height (3, 6, 3 with the towers), and the classes follow them.

**How it's built now:**
- **CITY TEST only.** A home's class comes from its ring, and only in a city
  with a wall; homes in play are plain cultists' homes, as before.
- It's only a look: a class changes nothing in the sim. Every home still
  makes cultists, and the robots look alike.
- **Cost** (the wide view on the headless box): 600 draws and 825k
  triangles, against 819k before. Near, a rich home of 3 storeys is under
  5,000 triangles, far under 360. Deck check: open.

**Proposed next, not built:**
- **Robots wear their class**, so the crowd shows it as the homes do:
  keepers sooty with goggles, priests pale with a little halo, overseers in
  brass with a monocle; miners outside plain and dusty.
- **Robots work where their class does**: keepers at the furnace and along
  the tubes, priests at the temple and the plazas, overseers at the gates,
  watching the miners come in.

**To decide after seeing it:**
1. **Names.** Keepers, priests and overseers are placeholders (the owner's
   words were "temple priests, wealthy robots").
2. **A class a ring, or mixed?** Rings make clear districts. Mixing them
   (by the plot's dice, or by who built it) would look more like a town.
3. **Does class matter in play?** For example, priests raise devotion,
   keepers speed the metal, overseers speed the miners; and a stomp costs
   more inside. That's balance, so it needs its own issue.
4. **A fourth class?** For example, the surgeon's builders, who keep the
   prints.

### Inside, the shapes (proposed, 2026-12-08)

The owner (2026-12-08): "Can we make the shapes of the buildings more
architecturally interesting?" A home was a stack of boxes, each a little
narrower, so every class had the same outline. Now each class builds round
its storeys in a way of its own:

- **The keepers' home is a works.** On one side, a round tank tower taller
  than the house, hooped in brass, with a cone on top and a copper pipe
  across. On the other, a shed with a sawtooth roof: three teeth, their
  lights glowing toward the street, and a big door glowing within.
- **The priests' home is a temple.**
  - A portico before the door: four columns with brass caps, a beam, a low
    pediment edged in brass, and a step.
  - Flying buttresses up both sides: a stepped pier with a pinnacle, and
    two arms flying up to the walls.
  - A pointed arch over each eye window, and pinnacles at the roof's back
    corners.
- **The overseers' home is a watch house.**
  - A round turret on a front corner, banded in the paint each storey, a
    lit slit in each looking out.
  - At the turret's top, a lantern, lit all round, under a tall cone.
  - An arcade of arches along the ground floor, with the first gallery on
    it.
  - The turret's lantern replaces the roof searchlight.

**How it's built:**
- Only in CITY TEST, like the classes.
- The storeys are untouched: everything is built round them. So the tubes
  and the head find a home where they did, and the buttresses stop below
  the side sockets of the tall priests' homes.
- From afar, each new part is a plain box, cone or drum, so the outlines
  still read past 110 m.
- **Cost:** the wide view is 832k triangles, against 825k before, with the
  same draws. Deck check: open.

**The owner's answers** (2026-12-08):
1. Homes in play get shapes too: "yes". Built: see "Every home is copied a
   little wrong", built on.
2. How the shapes print: "we can refine this later". For now they rise with
   the print like the storeys, and what stands over the roof (the tank's
   cone, the lantern) appears when the print is done.
3. Whether any is too much: "we'll see how it looks in play testing".

## Parts

Each part is its own PR, played before the next:

1. **The kit and the temple, drawn**: a static camp in Free Play
   (`--city N`) to look at from the cockpit and from WATCH.
2. **Proportional growth**: the rule in the sim, with tests; homes and
   temple tiers pop up as the count rises; the `raise` row.
3. **Stomping**: feet flatten homes; the temple is solid.
4. **Shrinking**: lamps out, empty storeys taken down.

## Ask

1. **The style.** Built in the patron demigod's image from scrap (above),
   the temple its head. Keep it? How silly: straight-faced copies or
   visibly wrong ones? Should materials change with the place (adobe,
   ice, basalt, scrap wood)? Should the eyes face outward?
2. **The density.** Four cultists a storey, up to three storeys by the
   temple, so a city of 500 is about 50 homes. Denser (taller, closer) or
   sparser?
3. **Shrinking.** When cultists are squished, should the city shrink
   (storeys taken down), or stand empty and dark?
4. **Who builds what.** `world.md` decided that a builder demigod puts up
   the buildings, and that buildings make tiny robots. Proposed: cultists
   raise their own homes, popping up as their count grows, and the builder
   demigod raises the temple's tiers and the demigod-scale buildings.
   Which then makes new cultists: the homes (slowly, when fed ore, in P4),
   or the temple?
5. **The temple's tiers.** By the count (100 and 400 cultists), or raised
   by the builder when there's ore for it?
6. **Stomping homes.** Proposed: a foot flattens a home and the temple is
   solid. Yes? *Answered (2026-12-09) in `17-breaking-buildings.md`: homes
   crush and break storey by storey; the temple breaks, but hard.*
7. **The word.** Is "cultists" their name in the game too? This also
   answers `07-crowd.md`'s last question.

## Acceptance criteria

1. Headless tests: the storeys always house the count (four a storey); the
   city grows from the temple outward and is tallest by it; doors face the
   temple and the two roads stay clear; the same count always gives the
   same city; a foot on a home flattens it; the temple stops a demigod.
2. Screenshots and a clip: a city at three sizes, the temple, a home
   popping up, a storey added, a home stomped.
3. On the Deck: the city reads as the cultists' (scavenged, devout, theirs
   by its trim), a pop-up is felt, and a 500-cultist city costs nothing you
   can see in the frame rate. **Deck check: open.**
