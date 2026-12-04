# Aim and walk: the sticks

| | |
|---|---|
| Status | **Step 1 built and played** (2026-12-03): "This feels much better". The dash, step 2, is built (`15-dash.md`). The owner: "The range of motion is too restricted, we should probably move to a traditional fps control scheme where the left stick is walking direction, right sick is turning and aiming". A first try (#461: the legs turning to walk the way the stick points, at the chassis's turn rate, holding the aim back) merged. Then "I think titanfall is the feel im aiming for", "Same aim speed for all, start step 1"; built as side-steps, then, of those: "wouldn't mechs that were able to, twist their legs instead of side stepping?", "Build it, same leg speed for all". NEW (aim and walk) is the game's default; the old sticks are in DEVELOPER's MECH STICKS to compare. |
| Milestone | M1 (played, then tuned): how your demigod answers the sticks |
| Depends on | `12-mech-drive.md` (the steps push it: unchanged under this), `00-core.md` (the gait; feet never slide), `05-cockpit.md` (the view) |

## Summary

The feel aimed for is Titanfall's titans: heavy, not slow. A big machine
that turns as fast as you aim, walks any way you push, and gets its weight
from its footfalls, the camera, the sound and the rumble rather than from
sluggish controls.

- **The right stick turns the aim**, as fast for every demigod, as far
  round as you like, and pitches it. The cockpit and torso face the aim.
  The aim is never held back: past the torso's twist (about 109° either
  way) it drags the legs round, their feet staying put and stepping to
  catch up.
- **The left stick is where to walk, as the view faces**: up ahead,
  sideways a strafe, back a backpedal, or anything between.
- **A biped twists its legs**: they swing round to face the way it walks,
  as fast for every demigod (4 rad/s, a quarter turn in 0.4 s), and walk
  ahead that way while the torso twists over them to hold the aim. Pointed
  further back than about 100° off the aim, the legs face the aim (or as
  near as the twist lets them) and it backpedals.
- **While the legs swing round**, it already goes the way the stick points,
  side-stepping the difference (`Mech::walk`, the way it walks off its
  legs), so the stick answers at once.
- **SLOWPOKE, on four legs, side-steps**: it keeps facing the aim and steps
  any way. Crabbing suits it, and its stance is wide.
- **Standing**, the legs shuffle round under the aim once it's about 20°
  off, and while you're turning the aim they keep after it all the way.
- **Off ahead it's a little slower**: sideways 85% of its top speed and
  backward 70%. Side-steps are short and quick (across, a stride no longer
  than 1.7 times the gap between the feet, so they never cross) and no more
  than twice as often as walking ahead, which caps a side-step's speed;
  with the legs twisted round, it walks at the full share.
- **Changing the way it walks** while moving swings round at 5 rad/s,
  walking less until it's round. Asked to go back the way it came, it stops
  first (spec 12's braking stamps), then goes.
- **Turning while it walks**, the way it walks turns with the view:
  strafing round a foe while aiming at it works.
- **A jump** goes the way it was walking, and steers the way the stick
  points.
- **The weight** stays in the steps (spec 12 pushes it at each footfall),
  the hull's lean into the ask (along the way it walks off its legs), the
  camera, the sound and the rumble.

Unchanged: the steps push it (spec 12), the guided volley on the right
stick, the gyro (it adds to the aim), the pitch's range, and every other
button. Every other demigod (the AI, one you've left, anyone on the old
sticks) walks as before; one you leave mid-side-step swings back to
walking ahead.

## Controls

| Pad | Keys and mouse | Aim and walk (NEW) | The old sticks (OLD) |
|---|---|---|---|
| Left stick | W A S D | Where to walk, as the view faces | Up and down the throttle, sideways turns the legs |
| Right stick, gyro | The mouse, arrows | Turn and aim (and pitch) | Twist and pitch the torso |
| B, R5 | C | The legs round under the aim | The torso back over the legs |

## DEVELOPER: MECH STICKS

> The switch and the old sticks are gone (removed 2026-12-04, the owner: "Remove mech drive old, mech sticks old, ball as it was and tunnel push. Lets remove the code"). Aim and walk is the only way, for the sim's
> tests, the tools and AUTOPILOT too (it aims with the right stick and walks ahead); `--hold X Y`
> still holds the left stick for screenshots. What follows is how it was.

NEW (AIM AND WALK), the default, or OLD (LEGS AND TORSO). Right away.
Pref `devOldSticks`; tools `--sticks aim|old`, and `--hold X Y` holds the
left stick (X left, Y ahead) for screenshots. A tools run and AUTOPILOT (the
demo pilot drives the old way) use the old sticks unless asked; so do the
sim's own tests, which drive the old way.

## As built (2026-12-03)

- `crates/sim/src/sticks.rs`: `Sticks` (`Tank`, the old; `Aim`),
  `aim_walk` (turns the aim, the legs, sets the way it walks and the
  throttle), `twists` (a biped), `walk_share` (how fast it walks, off the
  aim). `update::drive` calls it on `Aim`; every other demigod's `walk`
  swings back to 0. `Game::sticks` is kept through a reset like the drive.
- `Mech::walk`: the way it walks off its legs' heading. The move
  (`mech::step_mech`), the jump (`jets.rs`) and where feet are put down
  (`gait::rest_foot`) all go along it; with it 0, nothing changes for
  anyone.
- `gait.rs`: off ahead the stride is shorter (20% at full sideways, 15%
  walking backward, the legs reaching less far from their hips), and
  sideways no longer than `side_cap` (1.7 times the feet's gap); the lurch
  after a footfall and the run's lean only count walking ahead.
- `drive.rs`: the lean into the ask goes along the way it walks.
- Numbers (feel, not balance): the aim turns at 3 rad/s at full tilt and
  the legs swing at 4 rad/s, every demigod (the old legs' 0.6 to 1.9);
  strafe 85% and backpedal 70% of top speed; side-steps at most twice as
  often as walking ahead; the way it walks swings at 5 rad/s. Halved on
  one leg, mid-punch, and staggered, as the old turn was.

Measured (headless, full stick, after 3 s), footfalls a second and speed:

| | Ahead | Strafe | Backpedal |
|---|---|---|---|
| BARRY | 2.3, 15 m/s | 2.3, 12.8 m/s | 2.7, 10.5 m/s |
| SKEDADDLE | 3.0, 19 m/s | 3.0, 16.1 m/s | 3.7, 13.3 m/s |
| SLOWPOKE (side-steps) | 2.7, 8 m/s | 3.3, 6.8 m/s | 2.7, 5.6 m/s |
| BIG TROUBLE | 3.7, 22 m/s | 3.7, 18.7 m/s | 4.0, 15.4 m/s |
| LONG LARRY | 2.3, 13 m/s | 2.7, 11.1 m/s | 2.7, 9.1 m/s |
| PURPLE PUNCHER | 1.7, 9 m/s | 1.7, 7.7 m/s | 1.7, 6.3 m/s |

### Tests

`crates/sim/tests/sim/sticks.rs`: every demigod turns at the same aim speed, never past
its twist, and its legs come under the aim when let go; a biped's legs
swing a quarter turn at the same speed on every one, the aim held; ahead, a
strafe either way, a diagonal ahead and back and a backpedal each go the way
the stick points at the speed they should, facing the aim, on a biped
walking along its legs and on SLOWPOKE side-stepping; strafing while turning
the view stays a strafe; reversing at speed stops before it goes back; feet
never slide on any demigod through every move and all of them in a row, and
no move stretches the legs more than a hair beyond walking ahead; the feet
never cross side-stepping; side-steps at most about twice as often as
walking ahead, at half the top speed or more; only the demigod you drive
walks off its legs; a jump steers the stick's way.

## Not yet

- **Step 2, the dash**: a quick burst sideways or back with a couple of
  charges (Titanfall's titans). Built (`15-dash.md`), waiting for the
  owner to play it.
- A camera roll leaning into a strafe.

## Ask (after play)

1. **The legs' swing**, 4 rad/s for all: quick enough, or should it show
   more?
2. **The aim's speed**, 3 rad/s at full tilt, the same for everyone.
3. **SLOWPOKE side-stepping** while the bipeds twist.
4. **Backpedalling** at 70%.
5. **Bug 8** (SLOWPOKE's legs stretching walking backward): measured as
   drawn, they don't (`docs/bugs.md`); say if it still looks wrong.

Deck check: open.
