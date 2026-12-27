# Legends: prints of what really happened, kept in the Hall of Legends

| | |
|---|---|
| Status | **Written, not built.** |
| Milestone | Alongside (the look); the first part of M5's murals, `../roadmap.md` |
| Depends on | `28-printed-in-dots.md` (part 1, built) |

## What the owner has said

- "Are the prints dynamically generated?" (Partly: drawn from the game's models
  each time, but in poses and layouts set up in advance.) "Is it possible to
  dynamically make them?"
- "You can call them legends and you can collect legends in a temple you can
  view from the main menu".
- Of the menu's word for it: "Maybe call it hall of legends".

So the names are the owner's: a print is a **LEGEND**, and they hang in the
**HALL OF LEGENDS** (a "maybe", so it's settled once they've seen it).

## The idea

You do something big. The robots print it, as it really looked and as they feel
about it. It's hung in the temple, and the temple is what you come back to: a
wall of everything you ever stood on.

## Part 1: legends of the real moment

- **It remembers.** When you bring a foe down, the game keeps a copy of you both
  as you stood: pose, missing parts, and where. It changes nothing in the fight.
- **It looks for the picture.** When the battle ends it tries a dozen or so
  cameras round that moment, a few a frame, and scores each: your eye shows, the
  foe's whole outline shows, there's a gap or a clean edge between you, it fills
  the page, the words have room.
- **It prints the best.** The city's mood still picks the ink, the robots, the
  words and how it prints. The afraid page is still only your outline, but now
  it's the outline of what you did.
- **If none is good enough,** the posed page from spec 28 is printed, with your
  real damage. A legend is never a mess.
- **The words count.** IT STOOD ON THREE SKEDADDLES FOR US. IT HAD ONE ARM. From
  fixed lines, under the same text tests.

**A trial first:** stomps and punches only. A sheet of about 20 legends from
simulated battles, the good and the bad, and how many fell back, for the owner
to judge before the rest is built.

## Part 2: keeping them

- Every legend is kept by itself. No question at the end of a battle.
- **The finished page is saved,** not the recipe for it, so a legend never
  changes when a model does. One small file each (about 40 KB at the most), in
  `legends/` beside the settings, with what it's of: the deed, you, the foe, the
  mood, the time.
- A file that can't be read is skipped, and never stops the game.
- Ten to a place (below) at most. The oldest goes first, never the one on show.
- Tools' runs, watched battles and DEVELOPER's PRINTS keep nothing.

## Part 3: the Hall of Legends

A new line on the main menu, HALL OF LEGENDS. It's inside the robots' own temple,
in the game's world and its look: a long hall, the great eye at the far end,
your demigod standing under it, and the legends on the walls, in dots.

- **A place for each foe and each way of bringing it down:** six foes by four
  (stood on, OOPS BUTTON, punched, shot) is 24 places. An empty one is a bare
  patch with the foe's plain outline, so you can see what's missing.
- **One more by the door,** for the times you fell. They keep those too.
- **Tiny robots tend it:** more of them in front of the places with more
  legends, nobody at the bare ones.
- **Moving:** left and right go from place to place and the view glides there; up
  and down go through that place's legends. A brings one up to fill the screen.
  X puts the one you're looking at on show. B goes back.
- **It never explains itself.** No counts, no percentages, no prize. The bare
  patches say it.

## Not in this pass

- The same temple inside CITY, and legends on a city's own walls: once this one
  has been played.
- Sharing a legend as a picture file.
- Titles a demigod earns.

## How it's built

- `crates/sim/src/deeds.rs`: the moment kept with each deed (both demigods, the
  ones close by, the place).
- `crates/game/src/prints.rs`: the cameras and their scores, on top of
  `scene/shoot.rs`, which already draws one model alone and reads it back.
- `crates/game/src/legends.rs`: saving, loading, which place, which goes.
- `crates/game/src/app/hall.rs` and `scene/hall.rs`: the menu and the hall.
  Each legend on show is one mesh of dots, as it is on its page.

## Slices

1. **The trial** (part 1, stomps and punches). The owner looks at the sheet.
2. **The rest of part 1, and keeping them** (part 2). From here on nothing you do
   is lost, even before there's a temple to see it in.
3. **The Hall of Legends** (part 3). The owner plays it.

## Acceptance criteria

1. The same battle gives the same legend, and two different stomps give two
   different ones (test).
2. Your eye shows on every legend but a worn one, and nobody overlaps the words
   (checked on the sheet's 20, by the scores and by eye).
3. Keeping the moment changes no fight: matches stay pixel for pixel the same
   until they end.
4. Finding the picture never holds up a frame on the build machine.
5. A legend saved and loaded is the same page, dot for dot; a broken file is
   skipped (tests).
6. The one on show is never thrown away (test).
7. The hall with all 25 places full holds 60 on the Deck. **Deck check: open.**

## Ask the owner

1. A place for each foe and each way, with bare patches? Or just every legend in
   the order it happened?
2. Do the times you fell belong in the hall?
