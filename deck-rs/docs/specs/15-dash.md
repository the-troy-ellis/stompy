# The dash: a hop on the jets

| | |
|---|---|
| Status | **Built, waiting for the owner to play it** (2026-12-03). The owner: "I think titanfall is the feel im aiming for"; step 1 (`14-aim-and-walk.md`) played: "This feels much better"; "Do the dash spec"; then, of its Ask: "1 hop 2 sure 3 it should spend jump jet fuel 4 move its punch to r4 5 shove since we already have that mechanic with the digger 6 no heat cost 7 do recommended 8 no dash". |
| Milestone | M1 (played, then tuned): step 2 of the Titanfall feel |
| Depends on | `14-aim-and-walk.md` (the way it walks, as the view faces), `jets.rs` (the fuel, the landing), `12-mech-drive.md` (it walks on at the speed it lands with), `01-thunk.md` (two new rows) |

> **Since 2026-12-28** (the clean-up, `../roadmap.md`): DEVELOPER's DASH: OFF (`Game::no_dash`) is gone. Everyone dashes.

## Summary

A quick burst on the jets, the way the left stick points. It is how a big
machine gets out of the way: heavy, not slow. A press, and it hops off low
and fast, lands, digs its feet in and walks on.

- **Click the left stick** (or L4, Shift, the mouse's side button) and it
  dashes **the way the left stick points, as the view faces**: sideways,
  back, ahead, or between. With the stick let go, it dashes back, away from
  what it's looking at.
- **About 11 m in 0.3 s**, every demigod the same (as the aim and the legs
  are), whatever it weighs.
- **It spends half the jets' fuel**: two dashes from full, or a dash and
  then no jump until the jets are full again (3 s from empty). No heat.
  LONG LARRY and PURPLE PUNCHER, with no jump jets, have a tank for dashing
  alone that fills as fast.
- **The aim stays yours**: the right stick and the gyro keep turning it,
  and every gun keeps firing. A dash is a dodge, not a pause.
- **The feet never slide.** It hops a hand's breadth off the ground on its
  jets; the feet tuck up off the ground and come down under it as it lands.
- **It walks on** at the speed it lands with, if the stick still points
  that way (no faster than its top speed, and the landing digs in a
  little). Let go, the braking stamps stop it (spec 12).
- **Into an enemy**, it shoves and staggers it, as the digger's ram does
  (by weight, as a punch's knock); **into a friend**, it just stops. Either
  way it stops against it and comes down.

Not in the air, knocked down, shut down, staggered, mid-punch, without
legs, charging a jump, or without the fuel. A press then does nothing and a
flat tick says so.

## Controls

| Pad | Keys and mouse | Does |
|---|---|---|
| Left stick click, L4 | Shift, the mouse's side button (5) | Dash the way the left stick (W A S D) points, as the view faces; let go, back |
| R4, right stick click | E, the mouse's button 4 | Punch (PURPLE PUNCHER). L4 punched too; it dashes now (the owner: "move its punch to r4") |

The digger still scoops with L4 (and Shift). The surgeon doesn't dash.

## How it moves

1. **The press.** The way: where the stick points off the aim; let go,
   straight back. Half the fuel is spent.
2. **Off.** Up 0.2 m and up at 2.7 m/s, thrown along at 54 m/s plus what it
   was walking that way, its legs carrying nothing. Its speed bleeds off to
   22 m/s over 0.3 s; then it's down (it only comes down when the time's
   up, or later off a drop).
3. **The legs** tuck up off the ground and come down under it as it lands;
   the torso holds the aim. A biped's legs don't swing round mid-dash.
4. **Down.** The jump's landing, light (`Land` at 0.25: the dig-in cuts
   15% for a moment). What it carries along the dash's way, up to its top
   speed, it walks on with.
5. **Into a demigod**: within its reach, closing on it: an enemy is shoved
   (10 m/s at full speed, by weight) and staggered (up to 0.5 s); a friend
   isn't. It stops against it, the punch's thunk, the ram's boom and the
   clang.

## Feel

- **dash** (a new row): the eye drops a little (0.5), a sharp shake (0.5),
  the body squashes and springs (0.3), the torso rolls away from the way it
  goes (0.7), a short low cough (0.8), a puff (2), 90 ms strong in the hands.
- **land** at 0.25 coming down, and **punch** into a demigod.
- **dashBack** (a new row): fuel enough to dash again, half full or full: a
  light tick in the hands (10 ms) and a soft click.
- **The sound**: a short low cough of the jets, brighter than the
  blastoff's roar, and a rattle; nothing to dash with, a flat tick.
- **The puff**: the jets' smoke from the hips and dust off the ground,
  thrown back from the way it goes, a lick of flame, and a trail of smoke
  while it's up.

## The HUD

The jets' arc on the ring, with a notch half way up, lit when there's fuel
for a dash. A demigod without jump jets shows its dashing tank there. The
speed reads what it's going mid-dash (about 180 KPH off).

## DEVELOPER: DASH

ON (the default) or OFF, right away. Pref `devNoDash`. Tools: `--dash S`
presses it S seconds into the `--skip` (with `--hold` for the way, and
`--watch-from` to see it from outside).

## As built (2026-12-03)

- `crates/sim/src/dash.rs`: `Dash` (time left, its velocity, the way),
  `can_dash`, `way_of`, `dash`, `step` (the speed bleeding off, the way it
  walks held to the dash, the smoke, `ram`), `land` (the hand-over),
  `refuel` (the dashing tank), `back_in` (the click). `Mech::dash`,
  `Input::dash`, `Game::no_dash` (kept through a reset).
- `update::drive`: the press, both sticks; mid-dash on aim and walk
  `sticks::aim_only` turns the aim and nothing else.
- `mech.rs`: mid-dash the legs carry nothing and the dash's velocity moves
  it; it comes down only when its time's up; the landing hands over.
- `gait.rs`: mid-dash the feet tuck up and come down under it, lifted.
- Game: `controls.rs` (the left stick's click, L4, Shift, mouse 5; punch
  off L4), `platform.rs` (left Shift), `audio.rs`, `hud.rs`, the
  DEVELOPER row, `--dash`.

Measured (headless, from standing, a strafe):

| | The dash | Lands at | Top |
|---|---|---|---|
| BARRY | 11.1 m in 0.30 s | 12.8 m/s | 15 m/s |
| SKEDADDLE | 11.1 m in 0.30 s | 16.1 m/s | 19 m/s |
| SLOWPOKE | 11.1 m in 0.30 s | 6.8 m/s | 8 m/s |
| BIG TROUBLE | 11.1 m in 0.30 s | 18.7 m/s | 22 m/s |
| LONG LARRY | 11.1 m in 0.30 s | 11.1 m/s | 13 m/s |
| PURPLE PUNCHER | 11.1 m in 0.30 s | 7.7 m/s | 9 m/s |

### Tests (`crates/sim/tests/sim/dash.rs`)

Every demigod dashes 10 to 14 m the way the stick points (ahead, either
side, back, a diagonal, and back with it let go) and is down within half a
second; it walks on with what it lands with and stops when let go; feet
never slide through a dash and its landing, from standing and from walking,
any way; a dash spends half the fuel and no heat, two then none, one back in
half the recharge and both in all of it; the aim turns and the guns fire
through it; no dash knocked down, shut down, staggered, in the air, charging
a jump or without the fuel (a flat tick), nor with DASH OFF (kept through a
reset); an enemy dashed into is shoved, a friend isn't, and it never goes
through either; the AI never dashes.

## Not yet

- The AI dashing (out of a missile volley or a fusion scan).
- The view lagging a hair and rolling into a dash (spec 14's camera roll).

## Ask (after play)

1. **Distance and speed**: 11 m in 0.3 s; longer, shorter, quicker?
2. **The fuel**: half a tank a dash, so a dash costs the next jump 1.5 s.
3. **The shove**: enough, or should a dash knock a light one over, as the
   digger's ram does at speed?
4. **L4 and the left stick's click** both dash: keep both?

Deck check: open.
