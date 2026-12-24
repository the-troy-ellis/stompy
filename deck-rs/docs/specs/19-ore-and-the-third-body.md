# Ore in chunks, and the digger in the city game

| | |
|---|---|
| Status | **Built** (2026-12-24): part 1, the chunks (2026-12-22), part 2, the third body, and part 3, CITY's fields, each written up below. Not yet played on the Deck. From a review of the city game. The owner: "The digger should be a third body. I want the ore to be discrete chunks that you dig out and once they're exposed the cultists can start harvesting". "Go ahead", to part 1; then, before playing it, "I haven't been able to test the changes yet on the deck but i want you to keep working", to the rest. The Ask below is still open. |
| Milestone | M2 (the loop, closed) |
| Depends on | `07-crowd.md` (the ore loop), `09-ground.md` and `11-digger-engine.md` (the digger), `13-furnace-and-surgeon.md` (cities, stepping in), bug 15 in `../bugs.md` |

## Why

CITY was run by itself for 24 minutes, four times (2026-12-21):

- All three cities had something waiting for metal 92 to 99% of the time.
  None grew past its first 16 robots.
- Your first city has 140 ore round it, all in boulders. BARRY costs 72
  metal. When the boulders are gone there is no more, because only the
  digger finds ore, and the digger can't be played in CITY.
- Robots walked 600 m to another city's boulders when their own ran out.
- Bug 15 (robots stuck behind the furnace) makes it worse. With it fixed as
  a trial, the city still ran dry.

## 1. Ore is chunks

Now ore is a layer in the ground: a cut anywhere in it makes a spot worth
12, and nothing you can see comes out. Instead:

- **A chunk is a thing.** A lump of ore with a few big flat faces, brighter
  than its rock, buried whole. It has a place, a size and so much ore. The
  seams in the ground go, in every place.
- **Three sizes** (starting values):

| Chunk | Across | Ore | Where |
|---|---|---|---|
| Small | 4 m | 12 | shallow: 3 to 10 m down |
| Middling | 6 m | 40 | 8 to 20 m |
| Big | 9 m | 120 | 15 to 40 m |

- **You dig the ground off it.** The buckets can't bite a chunk. Boring
  into one is a clang and a jolt, and then the ball slides round its side,
  so pushing on round it is what digs it out. A scoop or a crater takes the
  ground off it and leaves it whole.
- **How bare it is, is how many can work it.** Points all over its surface
  are each open or buried.
  - Under a quarter open: nobody can work it yet.
  - A quarter open: two robots. All of it open: four at a small one, eight
    at a middling one, sixteen at a big one.
  - So one bore up to a big chunk starts a trickle, and digging right round
    it fills the tunnel with robots.
- **They still have to get there**, as now: over the ground, or in through
  your tunnels.
- **It drops.** Dig out what's under a chunk and it falls straight down to
  the floor, with a thunk by its size. Anyone under it is flattened.
- **It shrinks** as it's mined, a face at a time, and the last piece leaves
  nothing.

### Finding them

- **Fields.** Chunks lie in clumps: one big, about three middling and five
  small, about 300 ore, or four BARRYs.
- **A field shows.** One or two small chunks stick out of the ground over
  it, so you can see from a distance where to dig. These replace the
  boulders, and a city's robots can start on them without you.
- **The digger senses the nearest buried chunk**, by its ping, as now, from
  40 m (it was 20 m: chunks are further apart than seams were). Once
  sensed, its shape shows through the ground, dithered.
- **The moment one comes bare** enough to work: a chime, a flash off its
  faces, and robots set off from the yard.

### Where they are in CITY

- One field by each city, 80 to 150 m out. Two more between your cities and
  the rival's, richer, for either side.
- Robots go no further than 250 m from their yard for ore. (Now there is no
  limit.)
- The rival has no digger yet, so for now its field starts bare. A digger
  the AI plays is its own piece of work, with the league (M4).

## 2. The digger is a third body

- **BIG SCOOPER starts by your first city** and is yours to hop into like a
  demigod: STEP IN on the wheel, or D-pad up with the gaze near it, within
  the same 220 m. D-pad up again goes back up to the nearest surgeon.
- **The demigod you left fights on** by itself, as when you go up now. (In
  Free Play's DIGGER it's parked off the field. That stays there.)
- **The digger you left stops where it is**, safely in its tunnel if it was
  boring, and waits. It does nothing by itself.
- **Nobody attacks it.** Foes ignore it, as now: it can't fight and has no
  hit points. (Ask 3.)
- **One digger**, shared by all your cities. Its tunnels are how it gets
  between them fast.
- **In a city** it's a heavy ball: rolled fast into a home it breaks
  storeys as a dash does; slowly, it goes round (`17-breaking-buildings.md`).
  The furnace, the temple and the wall stop it, and it can't bore away the
  ground right under the furnace or the temple. Under the rest of the city
  it can, so a tunnel can come up by the yard.
- **From the surgeon** you see where it is: a mark on the edge of the view
  when it's too far to see.

## How it feels (rows for `01-thunk.md`)

| What | Feel |
|---|---|
| Boring into a chunk | a clang, a hard jolt by speed and size, sparks, the ball squashing against it |
| Sliding round it | a scrape and a grind in the hands for as long as it touches |
| A chunk comes bare | a chime, a flash, a light double tick |
| A chunk drops | a thunk by size, dust out of the sides, the ground shakes near it |
| Stepping into the digger | the demigod's STEP IN, lower |

## Build order

Each part can be played by itself.

1. **Chunks:** the lumps, how bare they are, the digger against them,
   dropping, sensing, the look and the feel, in Free Play's DIGGER with the
   camp. The seams go.
2. **The third body:** hopping in and out in CITY, the digger waiting,
   breaking homes.
3. **CITY's fields** in place of its boulders, and the 250 m limit. Bug 15
   has to be fixed by now, or robots will still get stuck.

Then the owner plays it, with `20-the-crowd-answers.md`, before anything
else is added.

## Part 1, as built (2026-12-22)

In Free Play's DIGGER, with the camp. `crates/sim/src/ore.rs`; drawn by
`crates/game/src/scene/ore.rs`.

- **The seams are gone** from the ground in every place, with their glints
  and the `biteOre` row. Ore is chunks only.
- **Laid in fields:** one about 65 m ahead of the digger's start and to its
  right, in sight, with one or two small chunks sticking out of the ground;
  more all over the map, about 300 m apart, none on your start. In the
  desert that's 333 chunks. Each field is one big, three middling and five
  small, about 300 ore.
- **How bare** is 32 points spread over a chunk. Lying on a floor with
  everything else dug away, about two thirds of them are open, so that
  counts as all of it. A quarter of that and it's found: the chime and the
  flash, once.
- **Places.** A robot keeps its place at a chunk till it's home with its
  piece. They stand round the chunk, along the floor beside it, as far as
  the floor goes without a step over 1.6 m, and face it. A chunk that's
  bare but has no floor beside it (over your head) is worked by nobody till
  there is one.
- **The first piece mined** lets the ground go from where the chunk sat, so
  as it shrinks it leaves a hollow, not a mound.
- **The digger against one** (`digger::against_ore`): it can't go in. Hit
  at over 3 m/s it clangs, once each half second; pushed on into while
  boring, it slides round the side it's already on (dead on, to its right)
  at up to 5 m/s. One pass along a big one bares enough for the first
  robots.
- **Dropping:** with over half of it open and nothing under it, it falls
  straight down, lands on the first floor, and flattens the robots there.
- **Sensing:** the nearest chunk nobody has found, from 40 m, by the ping
  and the arrow as before. Its shape shows through the ground, faint at
  40 m and plainer the nearer.
- **Cost:** 333 chunks are laid in 3 ms; on the build machine a frame of the
  sim went from 0.02 to 0.07 ms with them (worst 0.3), some of it the
  robots now having work (`ore_cost`, an ignored test).
- **For the tools:** `--ore-look` (two chunks dug out by the camp, robots
  at them, from above) and `--ore-bore` (the digger boring at a big one).
- **Different from the spec above:** a chunk shrinks evenly, not a face at a
  time. Demigods still walk through a chunk, as they do through a boulder.
- **Boulders in CITY** went with part 3.

**Deck check: open.** What to try: is finding one easy with the HUD's arrow
and without it, is digging right round a big one a pleasure or a chore, and
does the clang feel like hitting something that won't move?

## Parts 2 and 3, as built (2026-12-24)

In Free Play's CITY. `crates/sim/src/digger.rs` (`leave`, `wait`,
`against_town`), `city.rs` (`Body`, `nearest_body`, `enter`), `wreck.rs`
(`ball`), `ore.rs` (`Field`), `state.rs` (`city_mode`).

- **Stepping in.** The digger stands about 60 m from your first city's
  furnace, facing its ore field. STEP IN and D-pad up take you into
  whichever body is nearest the gaze, demigod or digger, so moving the gaze
  is how you pick. D-pad up from it goes to the nearest of your surgeons.
- **The demigod you left** thinks for itself, is shot at and can be lost;
  lose it and you go on digging. Its cockpit's hum, rumble and shake stay
  with it (up at a surgeon too, where they used to follow you).
- **The digger you left:** boring, it stops dead in its tunnel, and bores on
  when you're back. Otherwise it stands up, comes to rest and waits. It
  pings for no ore and flattens nobody. Robots walk past it, so it can't
  stop up its own tunnel.
- **The ball against homes:** rolling faster than 8 m/s it goes through,
  hitting as hard as a dash (as 45 tons, a starting value). Each storey it
  breaks takes a third of its speed. Slower, or standing, homes stop it and
  it slides round. The same for shacks.
- **What doesn't give:** the furnace, the temple and CITY TEST's wall, with
  the ore's clang and jolt. The furnace and temple stop it boring too, at
  any depth. It can bore under the wall and the homes.
- **From the surgeon:** a ring on the ground at the digger (over it, when
  it's in a tunnel), its name and how far it is. Out of view, an arrow at
  the edge.
- **In the digger:** the nearest city's metal and robots, top left.
- **The fields:** one 114 m from each city. The rival's lies out on the
  ground, all of it bare. Two richer ones (two big, five middling, five
  small, about 500 ore) are 217 m out from your first city and from the
  rival's, so each side's robots can reach one of them.
- **250 m** is measured along the way they'd walk, tunnels and all.
- **For the tools:** `--city-dig` (CITY, in the digger).

### Measured

CITY by itself for 24 minutes, two seeds, with a buried chunk of your first
city's field opened up every 3 minutes (`city_24_minutes`, an ignored test):

| | Ore home, first city | Demigods | Robots |
|---|---|---|---|
| Nobody digs | 36 and 48, then it runs dry at about 15 min | 0 | 16 |
| A chunk every 3 min | 141 and 155, still coming | 2 | 14 to 16 |
| The rival, all its ore bare | 171 | 1 | 16 or 17 |

So digging now decides whether the city lives, and it makes demigods the
whole time. **It doesn't grow.** The temple takes metal as fast as it comes
in, so the homes never get the 8 for a storey or the 5 for a robot. Trying
it the other way round (homes first) grew the city to about 50 robots in 24
minutes and brought in 1.5 to 2 times the ore, but it made no demigods at
all. That's balance, so it was asked (Ask 4).

**Half each** (the owner, 2026-12-24). While both want metal and there's
little of it, the homes and the temple take turns at it, a robot's worth
(5) each (`factory::draw`); with plenty in the furnace nobody waits.
Measured again, 24 minutes, two seeds:

| | Ore home, first city | Demigods | Robots |
|---|---|---|---|
| Nobody digs | 36 and 48 | 0 | 18 and 19 |
| A chunk every 3 min | 220 and 216 | 1 | 33 |
| The rival, all its ore bare | 235 | 0 | 35 |

So the city grows, and a demigod takes about twice as long as when the
temple took everything: with one face of ore by the yard, 29 minutes on
AUTO against 10 with nothing building. More faces dug out is what
shortens it, since each takes only so many robots.

**Deck check: open.** What to try: is hopping between the three bodies
quick and clear, is it plain where the digger is, and does digging for the
city feel worth leaving a fight for?

## Not in this

- Pushing a loose chunk home with the ball. It would suit the digger, but
  dig, bare, harvest comes first. (Ask 2.)
- A digger for the rival, and orders for yours while you're away.
- Different ore in each place (M5).
- Rubble, parts and wrecks into the furnace (spec 13, part 4).

## Acceptance

- Headless tests:
  - a buried chunk is worked by nobody; a quarter bare, two robots; all
    bare, its full number;
  - boring at a chunk never takes any of it, and pushing on bares it;
  - undermined, it lands on the floor below and flattens who's there;
  - every piece of ore is counted, from chunk to furnace;
  - in CITY: into the digger and back; the demigod left behind fights and
    can be hit; the crowd moves at its usual pace while you dig;
  - nobody goes past 250 m for ore;
  - the same seed lays the same chunks.
- Measured: CITY for 24 minutes with one chunk dug out every few minutes.
  The city should grow and make demigods the whole time.
- On the Deck: digging one out is a pleasure by itself, you can find one
  without the HUD, and it holds 60. **Deck check: open.**

## Ask

1. Are three sizes right, with the biggest wider than the digger's 8 m
   tunnel?
2. Later, should the ball be able to push a loose chunk home along its
   tunnel?
3. Should foes be able to hurt the digger, or leave it alone for now?
4. *Answered (2026-12-24): half each, homes and the temple.* Is a first
   demigod after 15 to 30 minutes too slow, now that you play it?
