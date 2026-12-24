# The crowd answers you

| | |
|---|---|
| Status | **Built** (2026-12-24, *As built* below), not yet played on the Deck. Specified 2026-12-21. From a review of the city game. Asked whether stepping on your own robot should be an honour or frighten the city, the owner: "It depends on how frequently it happens. Too often and it shifts to fear". Built on "I haven't been able to test the changes yet on the deck but i want you to keep working", with the Ask below still open and its first question taken as yes. |
| Milestone | M2, and the first piece of M3 (the moods) |
| Depends on | `07-crowd.md` (much of this was proposed there), `17-breaking-buildings.md` (careful or fast), `../vision.md` (devotion, fear and apathy) |

## Why

The robots cheer the digger and a newly made demigod. They don't react to
the demigod you're in: not when you walk through, not when you step on one,
not when you wreck a home. The vision says the crowd is how you read a city.

## They know you're in there

Only the body you're in counts ("nobody worships a machine with no one
home"). A demigod of yours without you is a machine: they step out of its
way and carry on. When you step in, the robots near it look up.

## A city at ease

- **They turn and cheer** when you come within 50 m, hopping, tools up.
  Robots with work keep working: they lift a tool as they pass, and don't
  stop.
- **They keep 10 m off your line**, at the roadside.
- **A few kneel in your path**: 1 in 8 of those cheering, four at most.
  They stay down until you've passed. Step round them, or don't.
- **You bring down a foe** within 150 m of the city: all of it cheers.

## You step on one

A crunch in the step, a puff of ore dust, everyone still for a beat. Then
one of two things:

- **An honour**, if it's rare: a cheer goes up, bigger than before the
  step.
- **Fear**, if it's too often: no cheer. They look at you, and they run.

**What's too often.** The city keeps a count. Each of its robots flattened
by the body you're in adds one, underfoot or under the ball. One comes off
every 30 s. Past 1 in 8 of the city's robots (never less than two), the
city turns afraid. It calms once the count is under half that. So:

- in a city of 16, two are honours and a third soon after is fear;
- in a city of 80, ten are;
- charging through the yard is fear at once, in any city.

No meter shows this. The crowd does. (Starting values.)

## A city afraid

- **They scatter** from you inside 30 m, run at 4.5 m/s, and trip.
- **Nobody kneels or cheers.** The idle hide behind the homes.
- **They work flat out while you loom**: walking and mining half as fast
  again within 60 m of you.
- **Then they slump**: when it wears off, at three quarters of their pace
  for a minute.
- **So fear pays while you stand there**, and costs you hands before and
  time after. That's the vision's choice, raw output or cheerful devotion,
  with nothing to read but the crowd.

## The other side's

- A rival's robots run from yours, with you in it or not, inside 60 m, and
  drop what they carry. Yours run from theirs.
- Flattened by the other side: no beat and no cheer. The rest run harder.

## How it feels (rows for `01-thunk.md`)

| What | Feel |
|---|---|
| The crunch | a small bright crackle and a tick inside the footfall, never over it |
| The beat | the chirps stop for 0.3 s |
| The cheer | a chorus, more voices for more robots, six at most |
| Fear | one high squeal, then feet pattering, then quiet |

## Build order

One part: it only makes sense whole. The kneel, the cower and the run are
new poses for the six shapes (`models::cultist_posed`).

## As built (2026-12-24)

`crates/sim/src/mood.rs` decides what each robot makes of you (`Act`, its
pace, its cheer) and each camp's count (`Mood`); `crowd.rs` moves them;
`crates/game/src/scene/crowd.rs` poses them. In CITY, CITY TEST and the
camp in Free Play's DIGGER. All the numbers are the ones above, as starting
values, in one place at the top of `mood.rs`.

- **Poses.** One new set of baked frames, the walk with the arms up, for
  running and for a tool lifted in passing. Kneeling (a slow bow, tools
  up), cowering (crouched and shaking), and tripping (flat on its face) are
  the frames they had, tipped and squashed.
- **At work they keep at it.** Down a tunnel, at the ore or on the ramp
  they neither cheer nor run, from you or the other side. Everyone else
  runs from a rival's demigod.
- **After running** they crouch for 2 s before going on, and the idle ones
  walk back to where they stood.
- **The ore they drop** running from a rival is lost.
- **So a rival standing by your yard stops the city's work** until you see
  it off. That follows from the spec, but it's new, and it matters.
- **A foe you bring down** is cheered when it's you in the demigod that did
  it, not one of yours fighting for itself.
- **A chunk of ore dropped on them** counts for nothing, honour or fear:
  only your feet and the ball do.
- **Not as specified:** the rest don't run harder when the other side
  flattens one.
- **Ones with a load step aside too** (2026-12-24). A demigod of yours with
  nobody in it is cleared from about a second and a half off its line. Only
  the idle did at first, and once guards walked round their city they
  stepped on the robots going to the ore.
- **Cost:** 0.19 ms of a 3.3 ms frame of the sim, on the build machine, in
  the STRESS TEST with 2,200 robots and 256 demigods (`stress_cost`, an
  ignored test). Each robot thinks once in 6 frames.
- **For the tools:** `--mood-look 0` (at ease) and `--mood-look 1` (afraid).

## Not in this

- Apathy, a city's mood lasting between visits, and moods holding off a
  raid: M3 proper, after this has been played.
- Fear for wrecked homes: once the stepping reads right.
- The flattened into the furnace (spec 13, part 4).

## Acceptance

- Headless tests:
  - they cheer the body you're in and not one you aren't;
  - no more than four kneel, and none in a city that's afraid;
  - two flattened in a city of 16 are honours; three close together make it
    afraid; three spread over some minutes don't;
  - afraid, they work faster near you and slower for a minute after;
  - a rival's robots drop their ore and run;
  - a robot with work never stops to cheer.
- Measured: STRESS TEST's sim time with about 1,800 robots reacting.
- On the Deck: you can tell honour from fear with the sound off, and you
  step round the ones kneeling at least once. **Deck check: open.**

## Ask

1. Does rolling over them in the digger count the same as a foot?
2. Is a third robot in a small city about the right "too often"?
