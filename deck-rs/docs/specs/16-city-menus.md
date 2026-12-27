# The city's menus: the wheel and the city at a glance

| | |
|---|---|
| Status | **Spec, not built** (2026-12-04). The owner, thinking about how city building will work: "this is in game menus". Shown four mockups (a wheel round the gaze, a strip along the bottom, choices on the surgeon's arms, the city at a glance), they picked the wheel and asked to talk through the city at a glance: "we can address the issue of it covering the city by putting the camera so that the city is in the right side of the frame (rule of thirds) leaving 2/3 on the left for the menu system". Then: "Hold x, small d always on, keep camera at 2/3 always". |
| Milestone | M2 (the loop, closed) |
| Depends on | `13-furnace-and-surgeon.md` (the surgeon, the furnace, plots, BUILD, printing), `07-crowd.md` (the robots' jobs), `godcam.rs` (the view from the surgeon) |

> **Changed 2026-12-26** (`26-the-cursor.md`): what you steer is a quick cursor
> that snaps, not the gaze; the surgeon's head follows it in its own time.
> Where this says "the gaze", read the cursor.

## Summary

Up at a surgeon, the city sits in the right third of the view and the left
two thirds are the menus' room. Three things live there:

- **The wheel** (hold Y): what to do here. Building first: HOME, TEMPLE,
  STOREY, each with its cost. Later, the surgeon's other jobs on the same
  wheel: orders, embers, stepping into a demigod.
- **The city, small** (always on): the city's name, its metal, its robots,
  what's being made, and anything stuck, in red.
- **The city, all of it** (hold X): the same, opened out over the left two
  thirds, and over each building in the world, what it's doing.

Nothing covers the city: the menus sit on the empty ground the framing
leaves on the left.

## The framing

The surgeon's camera (`godcam.rs`) looks at the gaze from up and back as now,
but shifted sideways so the gaze lands on the right third of the screen
(about x = 853 of 1280). It's shifted the same at every zoom: about 0.275 of
the camera's distance from the gaze, to its left, eye and aim together (the
mockups were shot this way). Always, not only while a menu is open, so the
view never slides as menus come and go.

The left stick still glides the gaze as the view faces; the right stick
still turns and zooms round it. Only where the gaze sits on the screen
changes.

## The wheel (hold Y)

- **Hold Y** and the wheel opens on the left (its middle about a quarter of
  the way across and halfway down, about 430 px across). The view and the
  gaze stay put.
- **The left stick picks a slice** (it was the right one till 2026-12-27; the
  owner: "it doesn't make any sense for the wheel button to be y and the wheel
  control to be the right stick. Those two are right next to each other and
  its hard to contort your hand to do that"). The cursor stays put meanwhile,
  and after it till the stick is let go. Opened on the move, the wheel waits
  for the stick to go some other way before it takes it for pointing.
  (Pointed, past a dead zone; let go of the
  stick and the last one pointed at stays picked). The picked slice is
  amber; the rest are green, or dim if they aren't there yet.
- **The middle says what it is**: its name, a board-book line ("MAKES
  ROBOTS."), and its cost against the furnace's metal ("HAVE 7. NEED 8." in
  red when short).
- **A dotted line runs from the picked slice to the gaze**, and the plan
  stands at the gaze (as BUILD's plan does now).
- **Let go of Y** and the picked one is in hand: the wheel closes and the
  plan stays at the gaze, going with it. **A places it** there; **B drops
  it**. (So you can still move the gaze before placing. Ask 1.)
- **The slices, for now**: HOME (8 metal), TEMPLE (30, only if the city has
  none), STOREY (6, on the nearest home with room). Dim, not there yet:
  ORDERS, EMBER, STEP IN. Up to eight slices fit; more would want a second
  ring.

Placing works as BUILD's A does now (`print::place`): the nearest free plot,
or a storey on the nearest home with room. The wheel replaces BUILD's
on/off and the D-pad's pick.

## The city, small (always on)

Top left, on a dark dithered plate about a quarter of the screen wide:

- **The name** (large), then **metal** (amber), **robots**, and the
  **mood** as five pips once there is a mood (there isn't yet; until then,
  no pips).
- **What's being made**, a row each: a building printing or a demigod at the
  temple, with a bar. Something that can't go on says why, in red, instead
  of a bar: NEEDS METAL, NO PLOT. Three rows at most; more shows "AND 2 MORE".
- **Idle robots**, in amber, when there are any.
- **X MORE** under it, dim.

And in the world: anything stuck keeps a small red plate over it (NEEDS
METAL) whether X is held or not, so trouble shows without asking.

## The city, all of it (hold X)

Hold X and the small panel opens out over the left two thirds; let go and it
closes. In it:

- **The furnace**: metal (large, amber); how fast it's coming in (metal a
  minute, over the last minute); ore on the way (robots carrying it home).
- **Being made**: every building printing and every demigod being made,
  with its bar, and what anything waiting is waiting for.
- **The robots**: how many at each job, a pip each: digging (out and
  mining), carrying ore (home), at the furnace (tipping it in), idle
  (amber). These are the robots' jobs as the sim keeps them (`crowd::Job`:
  Out, Mining, Home, Tip, Idle); a job they get later gets a row.
- **The mood**, once there is one.

And over every building near the gaze (within the view's middle, so a big
city isn't a wall of labels), a plate: what it's doing and a bar (PRINTING,
ROBOT, BARRY), or why it's stuck.

## Controls

Up at the surgeon. Changed from `13-furnace-and-surgeon.md`:

| Pad | Keys | Does |
|---|---|---|
| Left stick | WASD | The gaze, as now. With a plan in hand, it goes with it. While Y is held, pick a slice (the arrows and the mouse too). |
| Right stick | Arrows | Turn the view and zoom, as now. |
| Y held | E held | The wheel. Let go: the picked one is in hand. |
| A | Space | Place what's in hand at the gaze. |
| B | Tab | Drop what's in hand; with nothing in hand, over to your next city, as now. |
| X held | R held | The city, all of it. |

The mouse, with E held, picks a slice the way it points from the wheel's
middle.

X was "pick the next of your demigods in range" and D-pad up "step into it";
they move to the wheel's STEP IN when that's built, and stay where they are
until then, X becoming a hold only when this is built (Ask 3).

## AUTO and PLACE

DEVELOPER's BUILDING switch stays as it is for now: on AUTO (the default)
the city builds what it needs and the wheel's buildings are dim; on PLACE,
the wheel places. Whether the wheel should work on AUTO too (yours first,
then what the city wants) is Ask 2.

## Feel

The wheel and the panel are quiet: a soft tick as the wheel opens and as
the pick moves slice to slice, a lower one on letting go with something in
hand; placing keeps BUILD's place thunk. No rumble but the place.

## What's new to build

- The camera's sideways shift (`godcam.rs`).
- The wheel: drawing (the HUD's lines and plates), picking by the right
  stick and the mouse, the plan in hand.
- The small panel and the full one, and the plates over buildings. Most of
  what they show is kept already (the furnace's metal, the robots and their
  jobs, printing and the temple's progress); new: the metal a minute (from
  the furnace's `fed` over the last minute), and the reasons something is
  stuck, as the sim decides them (a few words each, kept in the sim, tested).
- Tests: a sim test that a stuck print says why; the wheel's pick from a
  stick angle; the HUD text is flat and fits.

## Not yet

- ORDERS and EMBER on the wheel: dim slices until those exist.
- The mood (devoted, afraid, apathetic): pips appear when it does.
- Picking a row in the full panel to send the gaze there (Ask 4).

## As built (first draft, 2026-12-04)

The owner: "Go ahead and implement a first draft so i can try it out and give
feedback". The Asks below are open; the draft takes these defaults, each
easy to change after a play:

1. Letting go of Y puts the pick in hand; A places it (again and again: it
   stays in hand), B drops it. A temple leaves your hand once placed.
2. The wheel places on AUTO too; AUTO still queues what the city needs, after
   what you placed (it waits while anything is waiting). AUTO and PLACE are
   still two settings.
3. X is held for the city. X's "pick the next demigod" is gone; STEP IN is
   live on the wheel (the demigod nearest the gaze), and D-pad up still
   steps in too.
4. No row picking yet.
5. The robots' jobs are in the full panel, a pip each.

What's where:

- The sim: `crates/sim/src/wheel.rs` (the slices, the pick from the stick or
  the mouse, in hand, place, drop), `crates/sim/src/report.rs` (what each
  building is doing or why it's stuck; the robots by job), the furnace's
  metal a minute (`Furnace::rate`, over about 30 s). Tests:
  `crates/sim/tests/sim/city_menus.rs`.
- The game: `crates/game/src/cityhud.rs` (the wheel, the city small and all
  of it, the plates over buildings), `godcam.rs` (the city on the right
  third), `scene/cities.rs` (the plan stands at the gaze while the wheel
  points at a building).
- Tools: `--wheel K` holds the wheel open on slice K, `--city-full` holds X
  (with `--city`).
- The stuck reason so far is only NEEDS METAL (a print whose arm is dry, a
  home or the temple short of what the next one costs).
- On keys: E held is the wheel (the mouse or the arrows point), R held the
  city, Space places, Tab drops.

## Placing, from straight above (2026-12-05)

The owner: "I think for the building placement part the camera should be top down. For the rest i
like the angle".

- **Placing:** with a building in hand from the wheel, the view glides round, in about a
  quarter of a second, to straight down over the gaze.
  - It's 60 m up near and 170 m up far, by the zoom.
  - The way it faces is at the screen's top, so the stick moves the gaze the same way as before.
  - The gaze stays on the right third (`godcam.rs`).
- **Placed or dropped,** it glides back to the usual angle.
- **While the wheel is open,** it keeps the usual angle.
- Deck check: open.

## Ask

1. **Letting go of Y**: pick it and place with A (as above, so the gaze can
   still move), or place it right there on letting go?
2. **On AUTO**, should the wheel still place (yours first, then what the
   city wants), and AUTO and PLACE become one?
3. **X** goes from "pick the next demigod" to holding the city; picking and
   stepping into a demigod move to the wheel's STEP IN. All right?
4. **In the full panel**, should the D-pad pick a row and A send the gaze to
   that building (a stuck one, say)?
5. **The robots' jobs** in the full panel: worth it, or too much to read?

Deck check: open (when built).
