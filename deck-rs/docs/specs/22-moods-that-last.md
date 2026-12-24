# 22: Moods that last

**Status:** written and built 2026-12-24, on the owner's "I want you to keep
working on the city building portion", as the next thing in the roadmap (M3).
Not yet played. Deck check: open.

## What the owner has said

- "one drive is to maintain devotion of your cultists. This is one of the
  things that keep you switching between mechs."
- "if growth is all you care about the meter should be a bit more on the fear
  side, but that makes the cultists not as jovial. So the player has to decide
  if they want raw output or balanced output and cheerfully devoted cultists."
- "Yes, devotion as defence, carry the ember."

`20-the-crowd-answers.md` built the crowd's answer in the moment: honour, or
fear. This is what a city goes on feeling after you've left.

## What a city feels

Each of your cities has a devotion, from none to full, that you never see as a
number. It starts at half. (All the numbers here are starting values.)

| | Devotion | Work | When you come | When raided |
|---|---|---|---|---|
| **Devoted** | from 0.75, till under 0.65 | 1.15 of the usual pace | they see you from 80 m; up to eight kneel | the flame drops half as fast (40 s to put out); they only run from a raider inside 30 m, not 60 |
| **At ease** | between | the usual pace | as in spec 20 | as in spec 21 |
| **Apathetic** | under 0.25, till over 0.35 | 0.7 of it | nobody turns; they shuffle aside at the last moment | the flame never burns past 0.6 |
| **Afraid** | (over all of these) | as in spec 20: 1.5 near you, then a slump | they run | the flame drops half as fast again |

**What raises it**

- **Being there,** in a body, within 90 m of its yard: none to full would take
  4 minutes, but company alone stops at 0.65. The city's own kind of demigod
  counts in full; any other body counts half.
- **Deeds,** which is how a city becomes devoted: a foe you bring down within
  150 m, 0.15; a chunk of ore your digger bares, 0.08; each robot honoured
  underfoot, 0.04.

**What lowers it**

- **Staying away:** full to none in 20 minutes. A city left alone from the start
  turns apathetic after 5. Up at its surgeon you hold it where it is.
- **Fear:** 0.15 as it turns afraid, then full to none in 150 s while it stays
  so. So a terrorised city ends up indifferent, unless it was very devoted to
  begin with.

**A city you've just taken** is afraid, with 0.15 of devotion. Win it round.

**The rival's cities** stay at ease: nobody steps into their demigods.

## How you see it

No meter, and nobody tells you. From the crowd:

- **Devoted:** one idle robot in five bows to the furnace, tool up, whether
  you're there or not. The furnace's flame stands a third taller. When a city
  turns devoted the flame jumps with a whoomp and all of it cheers.
- **Apathetic:** the idle sit about, slumped, and look at nothing. The flame
  is low. It's quiet.

## Not in this pass

- Statues, shrines and murals (M5).
- Fear and devotion differing by district.
- Anything a city does by itself about being unhappy.

## Tests

`crates/sim/tests/sim/devotion.rs`. To look at it: `--mood-look 2` (devoted)
and `3` (apathetic).

## Ask

1. Is 5 minutes alone too soon for apathy? It's what makes you switch.
2. Should only the city's own kind of demigod count? Now any body does, at half.
3. Can you tell the four apart from the crowd alone?
