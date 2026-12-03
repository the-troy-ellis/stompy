# Aim and walk: the sticks

| | |
|---|---|
| Status | **Built, waiting for the owner to play it** (2026-12-03). The owner: "The mech movement is an improvement but i want to iterate on it. The range of motion is too restricted, we should probably move to a traditional fps control scheme where the left stick is walking direction, right sick is turning and aiming". NEW (aim and walk) is the game's default; the old sticks are in DEVELOPER's MECH STICKS to compare. |
| Milestone | M1 (played, then tuned): how your demigod answers the sticks |
| Depends on | `12-mech-drive.md` (the steps push it: unchanged under this), `00-core.md` (legs and torso; feet never slide), `05-cockpit.md` (the view is the torso's) |

## Summary

The right stick turns where you aim, as far round as you like, and pitches
it. The left stick is where to walk, as the view faces: up walks ahead,
sideways strafes, back backpedals, and anything between. The cockpit faces
the aim throughout. The legs do the rest.

A demigod is still a thing on legs: it only ever walks the way its legs
face, at its own turn rate, and its feet never slide. So the sticks don't
move it directly. They say where to aim and where to go, and the legs turn
to walk that way while the torso twists over them to hold the aim:

- **Strafing**: the legs swing round to walk sideways, the torso twisted
  over them, still on the aim.
- **Backpedalling**: pointed further back than about 100° off the aim, the
  legs face the aim and walk backward (at the old slow reverse) rather than
  turn their back on it.
- **Turning while it walks**: the walking way turns with the aim, so
  walking ahead and turning the view walks round, as an FPS does.
- **Standing**: once the aim is about 20° off the legs, they shuffle round
  under it and stop when they're there. B (R5) does that at once.
- **As far round as you like**: the torso turns faster than the legs, up to
  its twist (about 109° either way). Past that the aim is held at the
  twist until the legs catch up, so a heavy demigod still swings round
  heavily: a quick 109°, then its legs' turn rate.
- **While the legs turn, it walks less**: as hard as the stick asks once
  they face the way, less while they're swinging round, so it never walks
  off sideways from where the stick points.
- **A jump** steers the way the left stick points, as the view faces.

Unchanged: the steps push it (spec 12, NEW and OLD alike), the guided
volley on the right stick, the gyro (it adds to the aim), the pitch's
range, the AI (it drives itself as before), and every other button.

## Controls

| Pad | Keys and mouse | Aim and walk (NEW) | The old sticks (OLD) |
|---|---|---|---|
| Left stick | W A S D | Where to walk, as the view faces | Up and down the throttle, sideways turns the legs |
| Right stick, gyro | The mouse, arrows | Turn and aim (and pitch) | Twist and pitch the torso |
| B, R5 | C | The legs under the aim | The torso back over the legs |

## DEVELOPER: MECH STICKS

NEW (AIM AND WALK), the default, or OLD (LEGS AND TORSO). Right away.
Pref `devOldSticks`; tools `--sticks aim|old`. A tools run, and AUTOPILOT
(the demo pilot drives the old way), use the old sticks unless asked; so do
the sim's own tests, which drive the old way.

## As built (2026-12-03)

- `crates/sim/src/sticks.rs`: `Sticks` (`Tank`, the old; `Aim`) and
  `aim_walk`, which turns the aim, the legs and sets the throttle and the
  twist. `update::drive` calls it on `Aim`. `Game::sticks`, kept through a
  reset like the drive.
- Numbers (feel, not balance): the aim turns at 2.4 rad/s at full tilt (the
  old twist's 1.6); backpedal past 1.75 rad (about 100°) off the aim; the
  legs settle under the aim past 0.35 rad (about 20°); the twist is the old
  ±1.9 rad.
- The legs' turn rates are the chassis's, unchanged (balance numbers):
  SKEDADDLE 1.9 rad/s down to PURPLE PUNCHER's 0.6. A full turn of the aim
  takes about 2.4 s on the light ones and 7.3 s on PURPLE PUNCHER.
- Tests: `crates/sim/tests/sim/sticks.rs`: the old sticks are the sim's
  and both are kept through a reset; the aim turns all the way round on
  every chassis, the twist within its limit, and the legs settle under it
  after; ahead, a strafe either way, a diagonal and a backpedal each go the
  way the stick points with the aim held; walking ahead and turning the aim
  walks round with it; feet never slide on any chassis through all of it;
  the old sticks unchanged; a jump steers the stick's way.

## Ask (after play)

1. **The heavies' turn.** The legs turning at the chassis's rate is what
   keeps the range of motion restricted on the heavies (7 s round on PURPLE
   PUNCHER). Faster legs, a wider twist, or keep it as weight? (Turn rates
   are balance numbers: a balance issue to change them.)
2. **Strafing's look.** Legs walking sideways under a twisted torso, or
   should a demigod step sideways (crab) without turning its legs? (A new
   gait: more work.)
3. **Backpedalling** is slow (the old reverse, 35%). Keep it slow?
4. **The aim's speed**, 2.4 rad/s at full tilt, with the curve that's fine
   near the centre.
5. **Bug 8** (SLOWPOKE's legs stretch walking backward) shows more now that
   backpedalling is easy.

Deck check: open.
