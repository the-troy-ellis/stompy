# Cities and their cranes

| | |
|---|---|
| Status | **First pass built** (2026-12-01; the owner: "Go ahead and do a first pass at the city and crane code"). In Free Play's CITY (developer mode). Not yet played on the Deck. **To be replaced**: the owner has since decided the crane becomes a many-armed surgeon at the city's middle, building like surgery, the city fanning out to the arms' reach (`../world.md`); the next pass follows that: `13-furnace-and-surgeon.md`. The owner, 2026-12-03: "The hook needs to go, it wasn't satisfying". |
| Milestone | P2, the engine, part 4 (cities); the base building it leads to is P4 |
| Depends on | `../world.md` (decided: the crane in the sky, one in each city, stepping in within range, repairing only at home), `07-crowd.md` (the camps and their ore), `09-ground.md` (the ore), `01-thunk.md` |

## Summary

The owner, 2026-12-01: "The rts is a god crane in the sky". "The crane is
planted in the city so cities become home bases that you have to make it to
in order to repair, this gives value to the smaller faster mechs since they
can get to the cities faster and people won't only use the big assault
mechs." "One crane in each city." Stepping into a demigod is a jump to its
view, not a physical act, "but maybe being within range to possess is an
interesting idea, that makes travel more valuable".

This first pass is the crane's handling and the loop round it: you start up
at your first city's crane, carry ore boulders in for your tiny robots, step
into a demigod in range, fight, walk it home to mend, and go back up.

## Built

### A city

- A **camp of tiny robots** (`07-crowd.md`) with a **crane** planted beside
  it (9 m off the middle, so it isn't on the ore pile). A city belongs to a
  side and makes one kind of demigod (`world.md`); the making isn't built yet.
- **Free Play's CITY** (DEVELOPER mode, like DIGGER): your first city where
  you start, a second of yours 320 m to the side (making another kind), a
  rival city 650 m ahead; ore boulders round each, some under the jib's reach
  and some past it; two more of your demigods by your first city and one by
  the second. Free Play's foes come as they always do. A sandbox: it never
  ends.

### The crane

- **Its look: a giant robot's limb, not a construction crane** (the owner,
  after seeing a lattice tower crane: "That crane looks too human like").
  A stone plinth, a turret that turns to face where it reaches, and a
  two-jointed limb that bends at its elbow as it reaches out and in (it
  follows the sim's trolley point, 40 m up, 7 m to 60 m out). The cable drops
  from its tip to a yellow three-fingered claw, open, or closed round a
  boulder's top. Yours in your paint, theirs in theirs (`citygfx.rs`).
  **Two shapes to choose from** (DEVELOPER's CRANE SHAPE, `--crane-shape`):
  - **ARM**: an upper arm with its piston, a forearm, and a wrist with one
    teal eye on its end.
  - **NECK**: a neck of plates and, at its end, a head peering down with two
    teal eyes; the cable comes out of its jaw.

  Every robot here has teal pupils (the owner: "Its the robots soul"), so
  the crane does too.
- **The trolley runs with momentum**: it pulls toward where the left stick
  points (as the view faces), tops out at 16 m/s, and coasts to a stop over
  about a second when you let go. It stays between 7 m and 60 m from the
  mast, stopping dead at either end.
- **The hook is a weight on a rope**: gravity, a little damping, held to the
  cable's length. Stop the trolley hard and it swings on past; it rests on
  the ground rather than sinking in. RT lowers it, LT raises it (4 m to
  37 m).
- **A grabs and lets go.** A boulder whose top is within 3 m of the hook is
  taken (the cable groans); with nothing there the hook clacks shut on
  nothing. Let go, a boulder falls (the crane's world falls a little faster
  than the real one, 14 m/s², so the swing and the drop read better) and,
  landing faster than 4 m/s, lands with a thunk: the drop feel row, a deep
  thud and a crack, dust, and any tiny robots under it flattened (yours: an
  honour).
- **A boulder is ore.** Lying still, it is a face of ore like the ones the
  digger cuts (a crowd spot, 20 pieces), and the robots walk to it and mine
  it. Lifted, its ore goes with it and the robots working it turn for home;
  set down, it is a face again where it lies. So carrying one in beside the
  camp shortens their walk. It shrinks as it is mined.
- **The view** (`godcam.rs`): up and back from the hook, looking down on it,
  between 48 m back and 20 m up (near) and 150 m back and 75 m up (far). The
  right stick turns it round and zooms. It glides after the hook rather than
  sitting on it, so the swing shows, and it flies over when you go to another
  city. A drop shakes it.

### Stepping in, going up

- **Your demigods within 220 m of the crane** have a ring on the ground; the
  one you'd step into is bright, with its name and how whole it is over it.
  That is the nearest the hook, or the one picked with X (X steps through
  them, nearest the hook first). **D-pad up steps in**: a cut to its cockpit,
  a rising sweep and a seat-thump. Anyone else's, or one out of range, can't
  be stepped into.
- **From inside, D-pad up goes back up** to the **nearest** of your cranes,
  however far the demigod walked, looking out toward where you left it. The
  demigod you leave thinks for itself, like any other.
- **B goes over to your next city's crane.**
- **Your demigod destroyed** doesn't end the game: DEMIGOD DESTROYED, and
  3.5 s later you're back up at the nearest crane.

### Mending

- A demigod within 70 m of one of its side's cities **mends**: every part not
  lost gains 3% of its full strength a second (MENDING on the cockpit's HUD).
  A part already lost stays lost. Away from home it doesn't mend at all, so a
  hurt one has to walk home.

### Controls (up at a crane)

| Pad | Keys | Does |
|---|---|---|
| Left stick | WASD | The trolley, as the view faces |
| Right stick | Arrows | Turn the view round; zoom in and out |
| RT / LT | Left click / F | Lower / raise the hook |
| A | Space | Grab, or let go |
| X | R | Pick the next demigod in range |
| D-pad up | Q | Step into the picked one (or the nearest the hook) |
| B | Tab | Over to your next city's crane |

From a demigod's cockpit, D-pad up (Q) goes back up.

## Numbers (placeholders)

Balance-relevant, flagged for the owner's tuning after playing: the step-in
range (220 m), the mending radius (70 m) and rate (3% a second), a
boulder's ore (20). The crane's handling (reach, speeds, cable, swing) is
feel, tuned the same way.

## Names (the owner's)

Placeholders: CRANE, the shapes ARM and NECK, and a city as its kind's name and TOWN (BARRY TOWN) in
`crates/sim/src/data/names.rs`. The words on the HUD (STEP IN, MENDING, ON
THE HOOK, NO DEMIGOD IN RANGE, DEMIGOD DESTROYED) are placeholders too.

## Not yet

- **The temple, buildings, making demigods** from the ore (`08-buildings.md`,
  P4). The ore the robots bring home only grows the camp, as before.
- **What the crane can lift** beyond boulders (buildings, demigods, tiny
  robots, dropping things on raiders: `world.md`, Open).
- **Broad orders from the crane** (guard, go there, raid: `world.md`,
  proposed) and leading from inside (the d-pad orders).
- **Seeing from the crane**: everything is visible for now; fog beyond the
  city's sight is proposed.
- **Rival cranes** stand idle; the rival city's robots do mine.
- Winning or losing a city.

## Acceptance criteria

- Up at a crane, the trolley glides and stops with weight, the hook swings
  after it, and a boulder dropped from high lands with a thunk you feel.
- Carrying a boulder in by the camp, the robots mine it and bring it home.
- You can step only into your own demigods within range, and D-pad up from
  inside always takes you back to the nearest crane.
- A demigod mends only near one of its side's cities.
- Losing your demigod in a city game puts you back up, never out.
- Deck check: open.

## Tests

`crates/sim/tests/sim/cities.rs`: a city game starts up at your
first crane; the trolley runs with momentum and stays under the jib; the hook
swings past the trolley when it stops; the crane lifts a boulder and drops it
with a thunk; a boulder dropped on tiny robots flattens them; the robots mine
a boulder set down by the camp; you step into a demigod only within range;
going up takes you to the nearest crane; the demigod you left thinks for
itself; a demigod mends only near home; losing your demigod takes you back
up, not out. `citygfx.rs`: a crane stays in its triangle budget (each shape); the limb
reaches the trolley's point everywhere it runs, its elbow up.
