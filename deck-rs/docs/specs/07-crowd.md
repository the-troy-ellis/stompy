# The crowd: tiny robots by the thousand

| | |
|---|---|
| Status | **Proposed** (2026-11-29; the owner: "start planning the crowd"). Waiting on the owner's answers to the Ask below; no code yet. |
| Milestone | P2, the engine, part 2 (`../parity.md`) |
| Depends on | `../world.md` (the tiny robots, the honour of the foot), `04-big-battles.md` (batches, distance detail, how to measure), `01-thunk.md`, `06-knockdown.md` (bodies that fall on them) |

> **2026-12-21:** cheering, kneeling, scattering and the honour are now in
> [20-the-crowd-answers.md](20-the-crowd-answers.md), and ore as chunks in
> [19-ore-and-the-third-body.md](19-ore-and-the-third-body.md). Where they
> differ from this, they win. The chunks are built (2026-12-22): where this
> says a seam, a cut face or a spot of 12, it's now a chunk.

## Summary

The world (`world.md`, decided): the cities' people are **tiny robots**,
about person-sized, thousands of them. They don't fight. They cheer their
own demigods, scatter from the other city's, and get squished back into ore
underfoot: an honour for them, a gatherer fewer for the city. Hence Stompy.

This is the engine part: the crowd as cheap agents in the sim, drawn in
batches from a few shapes, the squish felt, all measured on the Deck like
the battles. The ore they leave, gathering and carrying it home, and the
buildings that make them are P4. Until there are cities (P2 part 4) they
live in **camps**: a clump of them near each side's start in Free Play.

## Proposed

### What a tiny robot is

- **About 1.6 m tall** next to a demigod's 7 to 9 m: it comes up to the
  shin. From the cockpit they are small but clearly little people, not
  specks.
- **Not a mech.** No sections, weapons, heat, gait or IK. A point on the
  ground with a heading, a speed, a side, a mood and a timer. That is what
  lets there be thousands.
- **A few shapes**: a round head, a box head, a tall one with an aerial.
  Each is a body, two arms and two legs, about 150 triangles near, with the
  side's paint (yours slate blue, theirs mustard) on the chest and head.
  Each robot gets a shape and a small height difference (0.9 to 1.1).

### What they do

They choose what to do about twice a second, staggered so only a few dozen
choose in any one frame, and move every frame:

- **Mill about** at home: wander between spots round their camp, stop, look
  about, sometimes in twos and threes.
- **Gather and cheer** for their own demigod: when one comes within about
  50 m, they come to the roadside, keeping 10 to 18 m off the line it is
  walking, face it, and cheer: hop, arms up, a chirp. They follow it a
  little way, slower than it walks.
- **Kneel in its path**: a few of the cheering ones (proposed: 1 in 50)
  walk out ahead of it onto its line and kneel there until it has passed.
  Step on them (an honour, a gatherer fewer) or step round them. Your
  choice, every time you walk through your own city.
- **Scatter** from the other city's demigods: when one comes within about
  60 m, they run away from it at about 4.5 m/s (a demigod walks at 10 to
  20), arms up, chirping high. Some trip and get up. The ones it catches
  are flattened, not honoured.
- **Tossed**: a blast, a landing, a wrecking ball rolling by flings them.
  They tumble, lie a moment, get up dazed and wobble off.
- **Squished**: under a foot, or a demigod's body when it falls: flattened
  into a pancake of their paint, with a nugget of ore beside it. The
  pancake fades after half a minute; the ore stays (for P4's gatherers to
  carry home).

### What squishing feels like

From `world.md`: a small crunch, a puff of ore dust, and the cheering a beat
after.

- **A new feel row, `squish`**: a crunch (a short, bright synthesised
  crackle), a tiny sub-bass thump, an 8 ms tick of rumble, a puff of ore
  dust. More of them at once is a bigger crunch, never more than a step's
  thump: you feel the step first, the squish inside it.
- **Honoured** (your own side's): the robots round about cheer a beat after
  (about 0.3 s), a chorus of chirps.
- **Flattened** (theirs): no cheer. The others nearby scatter harder.
- **Counted**: the debrief and the battle readout get HONOURED and
  FLATTENED (placeholder words, yours to name).

### How it's built

- **The sim**, `crates/sim/src/crowd.rs`. The crowd is one struct of arrays
  (positions, speeds, headings, shapes, sides, moods, timers), not a `Vec`
  of structs, and nothing is allocated in a frame. A grid of 8 m cells over
  the map, rebuilt each frame by counting (linear in the crowd), finds
  neighbours and whoever is under a foot.
  - Each robot keeps off its neighbours (a few checks in its own cell) and
    follows the ground's height.
  - Squishing hooks into a foot's touchdown (`gait.rs`, `foot_down`): the
    robots in the foot's disc are squished. A falling body (`down.rs`,
    `Dying`) squishes what is under it when it lands.
  - The sim tells the game only through `Game::events`: a new `Squish`
    event (where, how many, honoured or not).
  - Robots far from every demigod think and move less often (every fourth
    frame, four frames' worth at once). Decided by where the demigods are,
    never by the camera, so the sim stays headless and the same on every
    machine.
- **Drawing**: in the existing batches, one instanced draw per shape and
  level of detail.
  - Near (under 50 m): body, arms and legs as separate instances, so they
    hop, wave and kneel.
  - Middle (to 150 m): one piece, about 40 triangles.
  - Far (to 400 m): a 12-triangle lump in the paint.
  - Past that: none (the fog has them).
- **Sound**: the crunch, the cheer and the scatter chirps are synthesised
  like everything else. A crowd's chirps are capped to a few voices, louder
  for more.

### What it should cost (to measure)

Measured like the battles (`tests/crowd.rs` grows a crowd), on the build
machine and then the Deck. Targets to start from, not promises:

| | Target |
|---|---|
| Sim, 4,000 robots, 16 demigods walking through them | under 1.5 ms a frame |
| Draws added | under 12 a frame, however many robots |
| Triangles added, 4,000 robots, most of them far | under 150,000 |

The number for the game (1,000? 4,000? 10,000?) is picked from the Deck's
readout, not guessed, as with the battles.

## Parts

Each part is its own PR, played before the next:

1. **The crowd in the sim** (headless, tested): camps; milling, cheering,
   kneeling, scattering, tossed and squished; the `Squish` event; the
   counts; the timings table.
2. **Drawn**: the shapes, the levels of detail and the near animation
   (hop, cheer, kneel, run, tumble, pancake); draws and triangles measured.
3. **Felt**: the `squish` row, the crunch, the dust, the cheer a beat
   after, the scatter chirps; HONOURED and FLATTENED on the debrief and the
   readout.
4. **In the game**: a CROWD setting in Free Play and battles (none, some,
   lots), camps near each side's start; then the owner plays it on the Deck
   and the readout says how many it holds.

## The first slice: tunnels with a purpose (2026-12-01)

The owner, after the digger: "Lets do more tuning later after i test out
tunnels that have a purpose." So the crowd starts with the ore loop's first
piece: cultists who gather the ore the digger exposes and carry it home
through its tunnels. Answered so far:

- **Tunnels: access and shortcut.** Ore is underground: cultists can only
  reach ore the digger has exposed (cut by a tunnel or a pit). They walk the
  ground and its tunnels, so a tunnel from the camp to a seam is a short,
  safe route and a faster harvest.
- **What the ore does, before buildings: a count, and growth.** An ore count
  at the camp, and every so much ore a new cultist joins.
- **The digger squishes them in its tunnels,** as `../world.md` says:
  curled and fast, it flattens cultists in its way (an honour, a gatherer
  fewer).
- **Their look first** ("Can we test out the three to see how they look").
  Three shapes were built and shown at 1.6 m and 1 m by BARRY's feet. The
  owner: "1.6m is right but i want more distinct shapes for them, but we
  want tons of them so the polygon count can't be too high". So **1.6 m**,
  and six body plans told apart by their outline, not detail
  (`models::cultist`): a squat one on a single
  wheel, one on long stilts, a fat barrel, a hopper (below), a
  three-legged one with one big eye lamp, and a worker in a bucket hat.
  Bare metal, the side's paint, dark eyes. No hands holding tools (the
  owner: "A pick is too human like, I assume these robots would have
  dedicated tool arms"): each has a tool built into its right arm, drawn
  big enough to read: a shovel scoop (wheel), a long two-prong grabber
  (stilts), a drill (barrel), a magnet (hopper), its two claws (tripod), a pick
  head (bucket). 220 to 290 triangles each.
- **No TV** (the owner: "The tv one is too human shaped. Why would a robot
  here have something tv looking?"). Nothing in this world would build a TV,
  and the game keeps to things of its own. Their shapes come from their
  work: it became a **hopper**, a hauler wide and low on four splayed
  struts like a crab, an open bin of the side's paint on its back with ore
  in it, no head, its eyes in a sensor bar across its front and its magnet
  reaching out ahead.
- **Teal pupils** (the owner: "They need teal pupils too. Its the robots
  soul"): glowing, as the demigods', each shape's in its own eye
  (`models::cultist_pupils`): two in the wheelie's visor, one slit in the
  stilts' eye slot, two in the barrel's stripe, two in the hopper's sensor
  bar, one in the tripod's lamp, two small ones under the bucket's brim. Far off they'll be the same still teal dots as far demigods'. Far off they'll be drawn
  simpler still (as in the proposal). Shown with `--crowd-look A` (past 3:
  a scale shot beside BARRY's feet). Their manner waits on the owner.

### Built: the ore loop's first slice (2026-12-01)

The owner: "Lets move onto the ore loop". `crates/sim/src/crowd.rs`, drawn by
`scene.rs`. Playing the digger (free play, DIGGER: ON):

- **A camp** of your tiny robots, 16 of them, 30 m behind where the digger
  starts, milling about it.
- **Ore they can mine:** when the digger bores into an ore seam, or a pit it
  digs cuts one, that face is ore for them (a spot, 12 pieces). A few lumps
  of ore lie by it while there's ore left.
- **Their way there** (`crowd::plan`, worked out once a camp, again when the
  tunnels or the faces change and every 2 s): ore under the open sky, over
  the ground; ore underground, over the ground to a tunnel's open end (its
  mouth, or where a pit or a shallow stretch opens it) and along the
  digger's tunnels, across forks and crossings (tunnel points 3.5 m apart
  join), the shortest way. Ore no tunnel reaches, they can't get to. So a
  tunnel to a seam is the way in, and one with its mouth near the camp the
  short way.
- **A trip:** out at 2.5 m/s, four at a face at most, mining a piece for
  3 s (leaning into it, a tink), home with it held up over them, onto the
  camp's pile (a pile of lumps that grows), a moment's rest, and out again.
- **Growth:** every 5 pieces home, one more joins the camp (two rising
  chirps), up to 120.
- **The digger flattens them** rolling curled faster than 8 m/s: a pancake
  of their paint for 30 s, a tinny crunch and a squeak, a small feel row
  (`squish`); counted. Slower, it nudges them aside.
- **The HUD:** ORE and ROBOTS under the digger's name (placeholder words).
- **Tests:** ore from a pit open to the sky comes home, every piece
  counted; ore sealed in the ground isn't reached, and with a tunnel to it
  they walk through it under the ground and bring it home; with two
  tunnels to it, they take the near one, the short way; ore home grows the
  camp; the digger fast flattens one in its way, slow nudges it aside;
  boring into an ore seam cuts a face.
- **Then (the owner: "Keep going"):**
  - **The digger senses ore** within 20 m: every 0.4 s it feels round
    itself (points on shells 4 to 20 m out) for ore still in the ground,
    and pings, a chime and a light tick in the hands (`ping`), every 1.3 s
    far to every 0.25 s near. The HUD shows an arrow the way it is (as the
    camera looks), how far, and ABOVE or BELOW.
  - **Walk and cheer poses**, baked: each shape is built in six frames of
    its walk and a cheer (`models::cultist_posed`), the same mesh posed,
    so a robot costs one mesh a frame whatever it's doing. The wheel turns
    a spoke a cycle; the walkers step, arms swinging against their legs;
    the stilts stride long; the hopper shuffles its struts in diagonal
    pairs; the tripod skitters, each foot in turn. The frame follows how
    far it's walked (each shape's stride, so its feet keep pace with the
    ground). In the cheer, arms and tools go up, hopping.
  - **Cheering:** idle ones within 25 m of their own demigod (the digger)
    face it and cheer, a flurry of little beeps (`chirp`). The ones with
    ore to fetch still go.
  - **Stomped:** a demigod's planted foot flattens what's under it (1 m
    across times its size): its own side's an honour, the other side's
    stomped, both counted, a crunch where it lands.
- **Not yet:** the other side's camp, scattering, kneeling in your path,
  the far-off simpler drawing, and ore doing more than growing the camp.
- For the tools: `--ore-look` digs two chunks out by the camp and
  watches from above.

## Ask

1. **Their size.** About 1.6 m, up to a demigod's shin. Smaller (1 m, more
   toy-like) or bigger?
2. **Before cities exist**, should they live in camps near each side's
   start in Free Play and battles? Or wait for buildings (P2 part 4)?
3. **What squishes them.** Proposed: only a foot or a falling demigod's
   body. Shots and blasts toss them about, but they get up. Or should big
   blasts squish too?
4. **Kneeling in your path.** About 1 in 50 cheering robots, so walking
   through your own city means picking your steps. More, fewer, or none
   until there's a cost to it (P4)?
5. **Their manner** (`world.md`, open 4). Proposed: a simple crowd with a
   little character (beeps, hops, trips, kneels), no individuals. Or
   beeping, squabbling characters of their own?
6. **The words.** HONOURED and FLATTENED are placeholders for the counts.
   And what are they called in-game, if anything: "tiny robots", or a name
   of yours?

## Acceptance criteria

1. Headless tests: they mill at home, gather and cheer for their own
   demigod and keep off its line, scatter from the other side's, are
   squished by a foot that lands on them and by a falling body, never by a
   foot that lands beside them, and are counted honoured or flattened by
   side. The sim is the same run to run (seeded).
2. The timings table, filled in on the build machine; draws and triangles
   measured in a battle with a crowd.
3. On the Deck: a squish is felt inside the step, the cheer reads, the
   scatter reads, and the frame holds 60 with the chosen number. **Deck
   check: open.**
