# Ore in chunks, and the digger in the city game

| | |
|---|---|
| Status | **Spec, not built** (2026-12-21). From a review of the city game. The owner: "The digger should be a third body. I want the ore to be discrete chunks that you dig out and once they're exposed the cultists can start harvesting". Waiting on the Ask below. |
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
