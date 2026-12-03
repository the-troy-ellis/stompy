# Aim and walk: the sticks

| | |
|---|---|
| Status | **Step 1 built, waiting for the owner to play it** (2026-12-03). The owner: "The range of motion is too restricted, we should probably move to a traditional fps control scheme where the left stick is walking direction, right sick is turning and aiming". A first try (#461: the legs turning to walk the way the stick points, at the chassis's turn rate) merged; then "I think titanfall is the feel im aiming for", "Same aim speed for all, start step 1". NEW (aim and walk) is the game's default; the old sticks are in DEVELOPER's MECH STICKS to compare. |
| Milestone | M1 (played, then tuned): how your demigod answers the sticks |
| Depends on | `12-mech-drive.md` (the steps push it: unchanged under this), `00-core.md` (the gait; feet never slide), `05-cockpit.md` (the view) |

## Summary

The feel aimed for is Titanfall's titans: heavy, not slow. A big machine
that turns as fast as you aim, strafes and backpedals on real steps, and
gets its weight from its footfalls, the camera, the sound and the rumble
rather than from sluggish controls.

- **The right stick turns the whole demigod**, as fast for every one of
  them, as far round as you like, and pitches the aim. The cockpit, the
  torso and the legs all face the aim: no twist. Its feet stay planted
  where they were and the legs step round to catch up.
- **The left stick is where to walk, as the view faces**: up ahead,
  sideways a strafe, back a backpedal, or anything between. It keeps
  facing the aim and steps that way (`Mech::walk`, the way it walks off its
  heading).
- **Off ahead it's a little slower**: sideways 85% of its top speed and
  backward 70%, and sideways no faster than its side-steps carry it (below).
- **Side-steps are short and quick**: across, a stride is no longer than
  1.7 times the gap between the feet, so they never cross, and it steps at
  most twice as often as walking ahead. The strafe's speed comes out of
  that: about half its top speed on the narrow two-legged demigods (BARRY
  65%), the full 85% on the wide ones (SLOWPOKE on its four legs, PURPLE
  PUNCHER).
- **Changing the way it walks** while it's moving swings round at 5 rad/s,
  walking less until it's round. Asked to go back the way it came, it stops
  first (spec 12's braking stamps), then goes.
- **Turning while it walks**, the way it walks turns with the view: strafing
  round a foe while aiming at it works.
- **A jump** goes the way it was walking, and steers the way the stick
  points.
- **The weight** stays in the steps (spec 12 pushes it at each footfall),
  the hull's lean into the ask (along the way it walks: backpedalling it
  leans back, strafing not at all), the camera, the sound and the rumble.

Unchanged: the steps push it (spec 12), the guided volley on the right
stick, the gyro (it adds to the aim), the pitch's range, and every other
button. Every other demigod (the AI, one you've left, anyone on the old
sticks) walks ahead as before; one you leave mid-strafe swings back to
walking ahead.

## Controls

| Pad | Keys and mouse | Aim and walk (NEW) | The old sticks (OLD) |
|---|---|---|---|
| Left stick | W A S D | Where to walk, as the view faces | Up and down the throttle, sideways turns the legs |
| Right stick, gyro | The mouse, arrows | Turn the demigod and aim (and pitch) | Twist and pitch the torso |
| B, R5 | C | Nothing (there's no twist to centre) | The torso back over the legs |

## DEVELOPER: MECH STICKS

NEW (AIM AND WALK), the default, or OLD (LEGS AND TORSO). Right away.
Pref `devOldSticks`; tools `--sticks aim|old`, and `--hold X Y` holds the
left stick (X left, Y ahead) for screenshots. A tools run and AUTOPILOT (the
demo pilot drives the old way) use the old sticks unless asked; so do the
sim's own tests, which drive the old way.

## As built (2026-12-03)

- `crates/sim/src/sticks.rs`: `Sticks` (`Tank`, the old; `Aim`),
  `aim_walk` (turns it, sets the way it walks and the throttle), and
  `walk_share` (how fast it walks the way it's walking).
  `update::drive` calls it on `Aim`; every other demigod's `walk` swings
  back to 0. `Game::sticks` is kept through a reset like the drive.
- `Mech::walk`: the way it walks off its heading. The move
  (`mech::step_mech`), the jump (`jets.rs`) and where feet are put down
  (`gait::rest_foot`) all go along it; with it 0, nothing changes for
  anyone.
- `gait.rs`: off ahead the stride is shorter (20% at full sideways, the
  legs reaching less far from their hips), and sideways no longer than
  `side_cap` (1.7 times the feet's gap); the lurch after a footfall and the
  run's lean only count walking ahead.
- `drive.rs`: the lean into the ask goes along the way it walks.
- Numbers (feel, not balance): the aim turns at 3 rad/s at full tilt, every
  demigod (the old twist's 1.6; the legs' old 0.6 to 1.9); strafe 85% and
  backpedal 70% of top speed; side-steps at most twice as often as walking
  ahead; the way it walks swings at 5 rad/s. Halved on one leg, mid-punch,
  and staggered, as the old turn was.

Measured (headless, full stick, after 3 s), footfalls a second and speed:

| | Ahead | Strafe | Backpedal |
|---|---|---|---|
| BARRY | 2.3, 15 m/s | 5.3, 9.7 m/s | 2.3, 10.5 m/s |
| SKEDADDLE | 3.0, 19 m/s | 6.0, 10 m/s | 3.0, 13.3 m/s |
| SLOWPOKE | 2.7, 8 m/s | 3.3, 6.8 m/s | 2.0, 5.6 m/s |
| BIG TROUBLE | 3.7, 22 m/s | 7.3, 11.4 m/s | 3.7, 15.4 m/s |
| LONG LARRY | 2.3, 13 m/s | 5.3, 7.1 m/s | 2.3, 9.1 m/s |
| PURPLE PUNCHER | 1.7, 9 m/s | 3.0, 7.7 m/s | 1.7, 6.3 m/s |

### Tests

`crates/sim/tests/sim/sticks.rs`: the old sticks are the sim's and both are
kept through a reset; every demigod turns at the same aim speed, facing it
(no twist); ahead, a strafe either way, a diagonal ahead and back and a
backpedal each go the way the stick points at the speed they should, facing
the aim; strafing while turning the view stays a strafe; reversing at speed
stops before it goes back; feet never slide on any demigod through every
move and all of them in a row, and no move stretches the legs more than a
hair beyond walking ahead; the feet never cross strafing; side-steps at most
about twice as often as walking ahead, at half the top speed or more; only
the demigod you drive walks off its heading; the old sticks unchanged; a
jump steers the stick's way.

## Not yet

- **Step 2, the dash**: a quick burst sideways or back with a couple of
  charges (Titanfall's titans). A new action, so its own spec with a feel
  row, sound and rumble, after the owner has played step 1.
- A camera roll leaning into a strafe.

## Ask (after play)

1. **The strafe's speed**: about half of top speed on the narrow
   two-legged demigods, because their side-steps are short so the feet
   don't cross. Faster means quicker steps (more skittering) or crossing
   legs.
2. **The aim's speed**, 3 rad/s at full tilt, the same for everyone.
3. **Backpedalling** at 70%.
4. **Bug 8** (SLOWPOKE's legs stretch walking backward) shows more now that
   backpedalling is easy.

Deck check: open.
