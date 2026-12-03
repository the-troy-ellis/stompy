# The dash: a burst on the jets

| | |
|---|---|
| Status | **Proposed** (2026-12-03), waiting on the Ask below; no code yet. The owner: "I think titanfall is the feel im aiming for"; step 1 (`14-aim-and-walk.md`) played: "This feels much better"; then "Do the dash spec". |
| Milestone | M1 (played, then tuned): step 2 of the Titanfall feel |
| Depends on | `14-aim-and-walk.md` (the way it walks, as the view faces), `jets.rs` (the jump's flight and landing), `12-mech-drive.md` (it walks on at the speed it lands with), `01-thunk.md` (a new row) |

## Summary

A quick burst on the jets, the way the left stick points. It is how a big
machine gets out of the way: heavy, not slow. A press, and it lurches off
low and flat, lands, digs its feet in and walks on. It has two dashes;
each comes back on its own.

- **Click the left stick** (or L4, Shift, the mouse's side button: see the
  Ask) and it dashes **the way the left stick points, as the view faces**:
  sideways, back, ahead, or between. With the stick let go, it dashes
  back, away from what it's looking at.
- **About 12 m in about a third of a second**, every demigod the same
  (as the aim and the legs are), then it lands and walks on.
- **Two dashes.** Each comes back in about 4 s, one at a time.
  Separate from the jets' fuel, so a dash never spoils a jump.
- **The aim stays yours**: the right stick and the gyro keep turning it,
  and every gun keeps firing. A dash is a dodge, not a pause.
- **The feet never slide.** It hops a hand's breadth off the ground on its
  jets, so its feet are up the whole way (as in a jump), and put down when
  it lands (Ask 1 has the other way).
- **It walks on** at the speed it lands with, if the stick still points
  that way (no faster than its top speed). Let go, the braking stamps stop
  it (spec 12).

Not while knocked down, shut down, staggered, mid-punch, without legs, in
the air or charging a jump. A press then does nothing and a flat tick says
so.

## Controls

| Pad | Keys and mouse | Does |
|---|---|---|
| Left stick click | Shift, the mouse's side button (X2) | Dash the way the left stick points, as the view faces; let go, back |
| L4 (not on PURPLE PUNCHER, which punches with it) | | The same (Ask 4) |

The left stick click is free (nothing reads `Pb::Ls` on foot) and it's where
the thumb already is when it picks a way. Shift is new to the keys
(`Key::Shift`); X2 is read but bound to nothing now. The digger and the
surgeon don't dash: a click there does nothing.

## How it moves

1. **The press.** Where the stick points, as the view faces, is the dash's
   way (`want` in `sticks::aim_walk`); let go, it's straight back from the
   aim. A charge is spent.
2. **Off.** The jets fire sideways from the hips: it's lifted 0.4 m and
   thrown along at 40 m/s, the speed it had added in, then held low by the
   jets (the jump's flight, `jets.rs`, with gravity and a low ceiling). Its
   speed bleeds off quickly; after about 0.3 s, around 12 m on, it's down.
3. **The legs** tuck up and lean away from the way it goes, the torso
   holding the aim. A biped doesn't swing its legs round mid-dash; it
   lands with them as they were.
4. **Down.** The jump's landing (feet put down where they'll be, the dig-in
   cut, `DIG_CUT`), light. Whatever speed it lands with along the stick's
   way it keeps as walking speed (no more than its top speed), so dash,
   then run on, flows.
5. **Into something.** A building or a demigod stops it as a jump does, with
   a thump (Ask 5: whether a demigod gets shoved).

Every demigod alike: the dash's push is scaled to its mass, so it goes as
far. SLOWPOKE too.

## Feel

A new row in `FEEL`, **dash**, and the landing's existing row:

| | dash | its landing |
|---|---|---|
| kick | small, the eye drops at once | **land** at k = 0.4 |
| shake | short and sharp | (land's) |
| squash | the body crouches then springs | (land's) |
| wobble | the torso rolls away from the dash, the hull's weight left behind, then catches up | |
| bass | a short low cough of the jets | a thud |
| dust | a puff from both feet, thrown away from the way it goes | a smaller ring |
| haptic | about 90 ms, strong | about 50 ms |
| push | none: the dash is its own move | |

- **The view** lags a hair behind the hull and catches up (the eye on a
  spring), and rolls a few degrees into the dash. That's the first of the
  camera roll spec 14 left for later. It never pitches: the aim stays where
  it was.
- **The sound**: the blastoff's thruster, shorter and brighter (a cough,
  not a roar), a rattle of the hull, and on landing a scrape and a thud.
  Each demigod's own pitch: heavier is lower.
- **The jets' puff**: the blastoff's smoke and dust, from the hips, thrown
  back from the way it goes.
- **A charge coming back**: a soft click and a light tick in the hands.
- **Nothing left**: the flat tick, nothing in the view.

## The HUD

Two pips by the jets' bar, DASH beside them (a placeholder). Each fills as
its charge comes back.

## The AI

Doesn't dash at first. Once the owner has played it: a demigod with a
missile volley coming at it, or a fusion scan on it, may dash out sideways.

## DEVELOPER: DASH

ON (the default) or OFF, right away, to compare with walking alone. Pref
`devNoDash`; tools `--dash` (one at the start, with `--hold` for the way)
for screenshots. On the old sticks (MECH STICKS OLD) it dashes as the
legs face: the left stick's sideways is turning there, so a dash with the
stick sideways goes sideways off the legs.

## How it'd be built

- `crates/sim/src/dash.rs` (new): `DASH` (the numbers, in `data`),
  `dash(g, m, way)`, its flight while it lasts, the charges coming back.
  `Input::dash` (a press). `Mech::dash` (the charges, 0 to 2) and
  `Mech::dash_t` (time left in it).
- `jets.rs`: its flight and landing are the jump's, with the dash's lift,
  ceiling and drag; the landing passes on the speed along the stick.
- `update::drive`: the press, and nothing else steers in a dash.
- `Event::Dash` for the feel row, sound, rumble and puff; `Event::DashBack`
  for the click.
- Game: `controls.rs` (Ls, L4, Shift, X2), `prefs.rs`, `menus.rs`,
  `hud.rs` (the pips), `tools.rs`, `main.rs`.

### Tests (`crates/sim/tests/sim/dash.rs`)

- every demigod goes 10 to 14 m, the way the stick points, as the view
  faces: ahead, either side, back, a diagonal, and back with the stick let
  go;
- it's down within half a second, and walks on at the speed it landed with
  while the stick holds that way, stops when let go;
- feet never slide on any demigod through a dash and its landing (the
  existing check, through every way);
- two dashes, then none; one back after about 4 s, both after about 8;
  the jets' fuel untouched;
- the aim turns and the guns fire through a dash;
- no dash while knocked down, shut down, staggered, mid-punch, legless, in
  the air or charging a jump;
- into a wall or a demigod, it stops;
- the AI never dashes; with DASH OFF a press does nothing.

## Ask

1. **Up on its jets, or skidding on its feet?** Recommended: a hop a hand's
   breadth up on the jets, so the feet are off the ground and nothing
   slides. The other way is Titanfall's look: it stays on its feet and
   skids, sparks off its soles, which would be a second exception to
   *feet never slide* (the first is the wrecking ball's throw, yours,
   2026-11-28).
2. **How far and how fast**: about 12 m in a third of a second, the same
   for every demigod (as the aim and legs are), or shorter for the heavy
   ones (PURPLE PUNCHER, SLOWPOKE)?
3. **How many and how quickly**: two, each back in 4 s; separate from the
   jets' fuel, or spending it?
4. **The button**: the left stick click, Shift and the mouse's side button.
   Also L4 on every demigod but PURPLE PUNCHER (which punches with it)? Or
   move PURPLE PUNCHER's punch to R4 and the right stick click alone, so
   L4 dashes on everyone?
5. **Dashing into a demigod**: just stop, or shove it and stagger it a
   little (a shoulder charge)? Recommended: just stop for now.
6. **Heat**: none (recommended; the two charges are the limit), or a
   little, as a jump costs?
7. **With the stick let go**: back (recommended, away from what you're
   looking at), or ahead?
8. **In the air**: no dash (recommended for now), or one sideways jink
   mid-jump?

Deck check: open.
