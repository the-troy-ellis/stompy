# Legends: prints of what really happened, kept in the Hall of Legends

| | |
|---|---|
| Status | **The trial (slice 1) is built**: stomps and punches. The rest waits for the owner to judge its sheet. **Deck check: open.** |
| Milestone | Alongside (the look); the first part of M5's murals, `../roadmap.md` |
| Depends on | `28-printed-in-dots.md` (part 1, built) |

## What the owner has said

- "Are the prints dynamically generated?" (Partly: drawn from the game's models
  each time, but in poses and layouts set up in advance.) "Is it possible to
  dynamically make them?"
- "You can call them legends and you can collect legends in a temple you can
  view from the main menu".
- Of the menu's word for it: "Maybe call it hall of legends".
- A place for each foe and each way, with bare patches: "Yes". The times you
  fell too: "Sure". And: "Its a hall of legends and records".
- "I think the hall of legends is the only time you get to control a cultist".
- Of the first real ones: "The fear versions need to be more ominous. The demigod
  is kind of small and not looming in those examples". And: "The ambivalent ones
  should just have the demigod insignificant in the background while the cultists
  are preoccupied with something else. Like 'i dunno i was munching'".

So the names are the owner's: a print is a **LEGEND**, and they hang in the
**HALL OF LEGENDS** (a "maybe", so it's settled once they've seen it).

## The idea

You do something big. The robots print it, as it really looked and as they feel
about it. It's hung in the temple, and the temple is what you come back to: a
wall of everything you ever stood on.

## Part 1: legends of the real moment

- **It remembers.** When you bring a foe down, the game keeps a copy of you both
  as you stood: pose, missing parts, and where. Only for the deed that would be
  printed. It changes nothing in the fight.
- **It looks for the picture.** When the battle ends it tries up to 32 cameras
  round that moment, two a frame, and scores each: your eye shows, most of you
  both shows, you're big on the page, a stomp is over its foe, a punch is seen
  from the side. It takes about a quarter of a second, on a bare page.
- **It prints the best.** The picture goes beside the words if it's tall and under
  them if it's wide (a punch, with its chain).
- **Each mood has its own way:**
  - Devoted, and at ease: the two of you, whole.
  - Afraid: only you, as a tiny robot at your feet would see you. Your head's at
    the top of the page and the rest runs off it: your outline, your eyes, and a
    glint of the rest. When what you did gives no good view from there, you're
    just coming.
  - Apathetic: three robots, big, in front, eating ore. You and your deed are a
    small grey shape on the horizon behind them. I DUNNO. I WAS MUNCHING.
- **If none is good enough,** the posed page from spec 28 is printed, short of the
  arms you were short of. A legend is never a mess.
- **The words count.** IT STOOD ON THREE SKEDADDLES FOR US. IT HAD ONE ARM. From
  fixed lines, under the same text tests.
- **Not in it yet:** the ground and the buildings round you. The demigods read
  best on a bare page; to try once the owner has seen the trial.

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
- **You're one of the tiny robots.** It's the only place in the game you are.
  Everywhere else you look down at them; here you look up. The legends are as
  tall as demigods, the demigod under the eye is one you'd come up to the toe of,
  and nobody shoots.
- **Moving:** the left stick walks, the right stick looks round, seen from
  just behind and low down. Small quick steps, no weight: the opposite of a
  demigod. Walk up to a legend and A prints it again, line by line, to fill the
  screen; left and right go through that place's others, and X hangs the one
  you're looking at. B goes back, and from the hall, out to the menu. Mouse and
  keyboard: WASD, the mouse, and the same buttons as the menus.
- **The other robots** mind their own business, look up when you look up, and
  shuffle over to make room.
- **Which robot:** one of the six at random each time you come in.
- **The legends' walls never explain themselves.** No counts, no percentages, no
  prize. The bare patches say it.
- **The records are the end wall,** under the great eye: a board in dots, a line
  each, with who you were when you did it.

| Record | |
|---|---|
| FARTHEST SHOVE | How far one hit sent a foe |
| MOST IN ONE BATTLE | Brought down by you |
| MOST STOOD ON | In one battle |
| QUICKEST WIN | Against three or more |
| MOST HURT AND STILL WON | Damage taken |
| TIMES IT FELL | All of them. They count |

  Beat one and the numbers page after the battle says so, in yellow, with the
  old one beside it. Records are counted from part 2 on, in one small file.

## Not in this pass

- The same temple inside CITY, and legends on a city's own walls: once this one
  has been played.
- Sharing a legend as a picture file.
- Titles a demigod earns.

## How it's built

- `crates/sim/src/deeds.rs`: the moment kept with each deed (both demigods, the
  ones close by, the place).
- `crates/game/src/legend.rs`: the cameras and their scores, on top of
  `scene/shoot.rs`, which draws one model alone and reads it back; `prints.rs`
  lays the page out round what it finds. `--legend SEED HOW FEELING` plays a fight
  with a tool at the sticks and prints its legend.
- `crates/game/src/hall.rs`: saving, loading, which place, which goes.
- `crates/game/src/app/hall.rs` and `scene/hall.rs`: walking the hall, and
  drawing it. It's a place of its own with no match running, so nothing in
  `crates/sim` learns to be a tiny robot.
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

1. The records above: which to keep, and what else is worth bragging about?
2. As a tiny robot, is there anything to do but walk and look? A cheer on a
   button (they cheer already) would be enough.
