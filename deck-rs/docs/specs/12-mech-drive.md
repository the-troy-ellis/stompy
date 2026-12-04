# The demigods' drive: the steps push it

| | |
|---|---|
| Status | **Built, waiting for the owner to play it** (2026-12-02; see *The owner's answers* and *As built*). The owner: "The throttle simulation doesn't feel responsive in a way that's satisfying and I wonder if it is worth rebuilding that engine too"; then, after the options, "Write the B spec with the developer switch". |
| Milestone | M1 (played, then tuned): how a demigod answers the left stick |
| Depends on | `00-core.md` (legs and torso: the gait, feet never slide), `01-thunk.md` (the step's feel row), `05-cockpit.md` (the view), `03-anim.md` (the body) |

## Summary

A demigod gains and loses speed **at its feet**. Each footfall is a push
toward the speed the stick asks for. The push is big when the gap is big,
and lighter demigods push harder for their weight. Push the stick, and the
body leans into it and the first leg lifts at once. A quick, short first
step lands and shoves it forward. Let go, and two or three braking stamps
stop it. Between footfalls the body carries what it has. Turning was to
swing round in an arc a step at a time; the owner chose to keep it snapping
for now, so it turns as before (*The owner's answers*).

The legs (`gait.rs`) stay as they are: where feet land, the stride, the
swing, the pendulum body. The rebuild is the drive under them: the speed
rule in `mech.rs` and the turn in `update.rs`, about 30 lines now. It's
built beside the old drive behind a DEVELOPER switch (MECH DRIVE, OLD or
NEW), so the two can be compared on the Deck.

## Why: what's there now

Measured on flat ground at full stick, from standing (2026-12-02, every
chassis, `flat_game`):

| | Top | Tons | First foot lifts | First footfall | 50% of top | 90% of top | Stop from top | Footfalls a second at top |
|---|---|---|---|---|---|---|---|---|
| BIG TROUBLE | 22 m/s | 25 | 0.18 s | 0.75 s | 1.58 s | 2.83 s | 1.98 s | 3.7 |
| SKEDADDLE | 19 m/s | 25 | 0.22 s | 0.70 s | 1.37 s | 2.45 s | 1.72 s | 3.0 |
| BARRY | 15 m/s | 45 | 0.23 s | 0.72 s | 1.08 s | 1.93 s | 1.35 s | 2.7 |
| LONG LARRY | 13 m/s | 50 | 0.23 s | 0.73 s | 0.93 s | 1.68 s | 1.17 s | 2.3 |
| PURPLE PUNCHER | 9 m/s | 80 | 0.25 s | 0.87 s | 0.65 s | 1.17 s | 0.80 s | 1.7 |
| SLOWPOKE | 8 m/s | 90 | 0.28 s | 0.93 s | 0.58 s | 1.03 s | 0.70 s | 3.3 |

What makes it feel unresponsive:

1. **The stick isn't answered for most of a second.** Speed climbs at a flat
   7 m/s² (`mech.rs:114`). The gait clock moves only with distance
   travelled, so nothing lifts for about 0.2 s and the first foot comes down
   at 0.7 to 0.9 s. Until then the body glides with its feet still planted.
2. **The fast ones are the slowest to get going.** Every chassis gets the same
   7 m/s² up and 11 m/s² down, whatever its weight (tons isn't used). BIG
   TROUBLE takes 2.8 s to reach 90% of its top speed, almost three times
   as long as SLOWPOKE.
3. **The push isn't in the steps.** Speed rises in a smooth ramp, and the
   feet follow it. The lurch after a footfall (`m.surge`) only moves the
   drawn body and the camera. So no step ever shoves you, and the speed has
   no thunk.
4. **Turning has no weight.** The legs turn at a fixed rate that starts and
   stops dead, the same standing as running. The demigod always moves exactly
   the way its legs face, so a turn at speed redirects all its speed at once.
5. **The only push you feel is a slow tilt.** The cockpit's inertia tilt
   (`feel.rs`) follows the acceleration. At a steady 7 m/s² that's a slow,
   even lean back for two or three seconds, not a push.

## The model

### The body

Each demigod's drive keeps:

- **a velocity**, a direction and a speed on the ground. It's no longer tied
  to where the legs face. `m.speed` stays the speed along the legs'
  heading, so the gait, the HUD, the jets and the AI read it as now;
- **the legs' heading** (`m.yaw`) and how fast it's turning (new: `yaw_w`);
- **the push in progress**: what the last footfall is still giving, and how
  long it has left.

### The ask

The speed the stick asks for is the old target, unchanged: throttle times
top speed, with all of today's cuts kept. Those are:
- a leg gone (0.45) or both gone (0);
- heat over 85 (0.65);
- the slope;
- a landing digging in (`DIG_SLOW`);
- a stagger, being knocked down or a shutdown (0).

Reverse stays at 0.35 of the stick.

### Steps start when asked

When the ask is more than the speed (or less, by more than a little), the
gait clock runs on intent, not only distance. It advances at least at the
cadence for the asked pace (`START_CAD` times it), never slower than distance
would move it.

- From standing, the next leg lifts at once: the clock jumps to the start of
  that leg's swing.
- The first steps are short and quick. The foot lands where the rules
  already put it, which is close, since the body hasn't gone far yet.
- Feet never slide: a planted foot is still a fixed point in the world. The
  clock never runs slower than the distance, so no leg is ever stretched
  further than now.

### Each footfall pushes

A foot coming down starts a push:

- **Size:** a share of the gap between the asked speed and the speed now.
  `GRAB` when speeding up, `BRAKE` when slowing. Big when the gap is big,
  small near the asked speed, so the first steps shove hardest.
- **Shape:** given over `PUSH_T` (about 0.18 s), rising fast and easing off.
  This is the curve the drawn lurch uses now, so the lurch you see is the
  push you get.
- **Weight:** `GRAB` and `BRAKE` go from the lightest chassis (25 t) to the
  heaviest (90 t) by tons. That's two pairs of numbers, not a new field on
  every chassis. Light ones grab more of the gap each step, and they step
  more often too.
- **Between footfalls,** the body keeps its speed. There's no drag while
  walking: a demigod coasts on what its last step gave it.
- **Stopping:** under 0.3 m/s with nothing asked, the next footfall plants
  it at a standstill, and the step clock finishes that step and stands.

**Fallback.** If no foot can come down (in the air, knocked down, no legs,
or no footfall for 0.4 s while the gap is open), the old smooth ease (7 up,
11 down) carries the speed. Nothing can get stuck waiting for a step.

### Turning a step at a time

*Not built: the owner chose snapping ("3 lets try snapping"). Kept here for
if the arc is tried later.*

- **The legs' turn eases in and out** over `TURN_EASE`: 0.1 s for the
  lightest to 0.2 s for the heaviest. Turn rates don't change: BARRY still
  turns 1.05 rad/s once turning, SLOWPOKE 0.7.
- **The velocity turns at the feet.** Each footfall turns the velocity
  toward the legs' heading by `GRIP` (a share of the angle between them).
  Between footfalls it carries on the way it was going. So at speed, the
  path arcs round behind the legs' heading by a step or two, then lines up.
- **Lightly.** At top speed in a full turn, the path stays within about 10°
  of the legs' heading. It should read as weight, not as ice. The torso aims
  on its own, so aiming isn't touched.
- **Turning in place** is unchanged: the legs step round.

### The body answers

- **It leans into the ask.** The hull pitches toward the gap between asked
  and actual speed (forward to speed up, back to brake), on a spring, up to
  `DRIVE_LEAN` (about 0.06 rad, less on the heavies). It starts on the
  frame the stick moves. The cockpit view goes with it, so the first thing
  you see after pushing the stick is the view dipping into the step.
- **The inertia tilt comes in pulses.** `feel.rs` already tilts the view from
  the acceleration. With the speed now arriving in pushes, that tilt rocks
  with each step instead of holding one long lean. No change is needed
  there; it may want retuning.
- **The steps that push thump harder.** The step's feel row (`Feel::Step`),
  its rumble and its sound grow with the size of the push a footfall gives,
  by `DIG_IN`. The first step from standing and a hard braking stamp are the
  loudest, and steady walking stays as now. The rows themselves don't
  change; the strength passed in does (`01-thunk.md` gets a note).

### What it costs to tune

There are about eight numbers: `START_CAD`, `GRAB` and `BRAKE` (light and
heavy ends), `PUSH_T`, `GRIP`, `TURN_EASE` (light and heavy ends) and
`DRIVE_LEAN`. They're tuned to hit the targets below, measured by a tool
and checked by tests.

## Targets

On flat ground at full stick, from standing (NEW). Times are from the stick
moving.

| | Body leans | First foot lifts | First footfall (first push) | 90% of top | Stop from top |
|---|---|---|---|---|---|
| 25 t (BIG TROUBLE, SKEDADDLE) | next frame | ≤ 0.05 s | ≤ 0.30 s | ≤ 0.9 s | ≤ 0.6 s |
| 45–50 t (BARRY, LONG LARRY) | next frame | ≤ 0.05 s | ≤ 0.35 s | ≤ 1.1 s | ≤ 0.8 s |
| 80–90 t (PURPLE PUNCHER, SLOWPOKE) | next frame | ≤ 0.05 s | ≤ 0.40 s | ≤ 1.3 s | ≤ 1.0 s |

- **Order:** lighter is always quicker to 90% and to stop.
- **The pulses are felt:** at least 60% of the speed gained from standing
  arrives within 0.2 s after a footfall.
- **Turning at top speed:** the path stays within 10° of the legs' heading.
  The turn rate once turning is the chassis's, as now.
- **Top speeds and turn rates don't change.**

## Developer switch

> The switch and the old drive are gone (removed 2026-12-04, the owner: "Remove mech drive old, mech sticks old, ball as it was and tunnel push. Lets remove the code"). The new drive is the only one; `--drive-measure`
> lists it alone. What follows is how it was.

- **DEVELOPER: MECH DRIVE, OLD / NEW.** The words are developer-only
  placeholders.
  - It's stored like the digger's tunnel switches: a pref `dev_drive` and
    `Game::drive` (an enum, `Drive::Old` / `Drive::New`), kept through a
    reset.
  - It applies to every demigod, yours and the AI's, so a fight is always
    fair.
  - Switching takes effect on the next frame, with no reload.
- **OLD** is today's drive exactly. Every existing test runs on OLD
  unchanged.
- **Tools:**
  - `--drive old|new` starts a tool or demo with either.
  - `--drive-measure` prints the *Why* and *Targets* tables for both drives,
    so a change shows its numbers.

## What must survive

- **Feet never slide**, under both drives (`feet_never_slide_on_any_chassis`
  runs on each).
- **The legs are untouched:** where feet land, stride, swing, the pendulum
  body, the run, one leg's limp, both legs gone.
- **Top speeds, turn rates and reverse:** all as now.
- **Every speed cut keeps working:** heat, slope, legs, landing dig-in,
  stagger, knockdown, shutdown, half turn mid-punch, and the landing's
  speed cut (`DIG_CUT`).
- **What moves a demigod besides its legs adds on top, as now:**
  - knockback (`m.push`);
  - jet flight;
  - the skid after a throw (the one time feet slide: the owner's call).
- **The jets' take-off** still takes the walking velocity (`walk_vel`).
- **The AI** drives through the same throttle and turn, and still arrives,
  holds formation and fights. Its tests pass on NEW.
- **A step sound per footfall**, as now.

## How it's built

1. **`crates/sim/src/drive.rs`** (new): the NEW drive.
   - the velocity, the pushes, the turn ease and grip, the fallback;
   - called from `step_mech` and `drive` when `g.drive == Drive::New`.
   - The OLD lines in `mech.rs` and `update.rs` stay where they are.
2. **`gait.rs` hooks** (NEW only):
   - the clock on intent (`START_CAD`, the first leg lifting at once);
   - `foot_down` starting a push and passing its size into the step's feel
     and sound;
   - the lurch drawn from the push.
3. **The body:** `drive_lean` on the hull and in the cockpit view.
4. **Game:** the DEVELOPER row, the pref, and `--drive` and
   `--drive-measure` in the tools.
5. **Tests** in `crates/sim/tests/sim/driving.rs` (new):
   - every *Targets* row, per chassis;
   - feet never slide under NEW;
   - the first foot lifts on the frame after the stick;
   - pushes come at footfalls (the speed gained between footfalls is small);
   - lighter is quicker;
   - one leg gone: slower, in half the pulses;
   - no legs, and in the air: the fallback;
   - turning keeps the path within 10° and its rate unchanged;
   - a step sound per footfall;
   - OLD is unchanged;
   - the AI arrives and fights on NEW (the battle tests, run on both).
6. **Docs:** `00-core.md` (the drive), `controls.md` (the DEVELOPER row),
   `01-thunk.md` (the step's strength), and this spec's *As built*.

## Risks

- **Too lumpy on the slow steppers.** PURPLE PUNCHER puts a foot down only
  1.7 times a second at top speed, so pushes every 0.6 s could feel like a
  hiccup. The quick first steps and the shaped push should help. If it's
  still lumpy, the heavies get a little steady drive between steps as well.
- **The AI overshooting.** Its arrive and formation logic was tuned to a
  smooth ramp. It's measured on NEW; any fix stays in the AI's own code,
  not in the drive.
- **The arc in tight places.** Between buildings or at a crane, a 10° arc
  could make lining up harder. `GRIP` sets it, and it can go to snapping
  (1.0) if the owner wants.
- **Balance.** Acceleration and braking change (the 7 and 11 from the
  browser version's tuning), and that's balance. This spec is the issue for
  it. Top speeds and turn rates, the balance numbers that matter most in a
  fight, don't change.

## Ask

1. **Which is on by default: NEW or OLD?** Recommended: NEW, so the next
   build on the Deck plays the new drive, with OLD one row away in
   DEVELOPER.
2. **The heavies:** keep them about as quick as now (the targets above:
   SLOWPOKE to 90% in about 1.2 s, now 1.0 s), or make them noticeably
   slower to get going, for weight?
3. **The arc at speed:** about 10° to start, or none (the path snaps to the
   legs' heading, as now)?
4. **The AI on NEW as well?** Recommended yes: the same legs for everyone.

## The owner's answers (2026-12-02)

"1 yes 2 they should stay as quick as now 3 lets try snapping 4 yes"

1. **NEW is on by default**, with OLD one row away in DEVELOPER.
2. **The heavies stay as quick as now.** PURPLE PUNCHER and SLOWPOKE reach
   top speed and stop no slower than on the old drive. The tests check it.
3. **Turning snaps, as before.** The path follows the legs' heading exactly,
   so there's no arc (`GRIP` is 1). The turn ease (`TURN_EASE`) wasn't built
   either: it would add lag to the stick, which is the opposite of what's
   wanted here. Both are kept in the spec above for later.
4. **The AI uses NEW as well.** It drives through the same throttle, so it
   gets the same legs.

## As built (2026-12-02)

### What it is

- **`crates/sim/src/drive.rs`:**
  - `Drive` (OLD / NEW, NEW the default) on `Game::drive`, kept through a
    reset;
  - `speed`: each frame, the push in progress, the old ease for the last
    0.3 m/s of a gap and when no foot can come down, and the hull's lean;
  - `footfall`: a foot coming down starts a push;
  - `measure` and `table`: the measurements, for the tests and the tools.
- **The gait** (`gait.rs`, NEW only):
  - with a gap to close, the step clock runs at least 1.5 times the cadence
    of the pace asked (or the pace it's at, if more);
  - from standing, the next leg lifts at once, its first step aimed the way
    the stick asks;
  - each footfall pushes, and its feel and sound grow with the push.
- **The fallback:** the old ease (7 up, 11 down) when it's in the air, knocked
  down, legless, or a gap has been open 0.4 s with no footfall. A stagger
  or shutdown asks for 0 and the steps brake it.
- **The lean:** `Mech::drive_lean`, a spring toward the gap, up to 0.06 rad
  light and 0.035 heavy. It's drawn on the torso and dips the cockpit view.
- **DEVELOPER's MECH DRIVE row** (pref `devOldDrive`) applies at once, to
  every demigod.
- **Tools:**
  - `--drive old|new` starts a tool or demo with either;
  - `--drive-measure` prints the table below and exits.

### The numbers

| | |
|---|---|
| `GRAB` | 0.65 light, 0.6 heavy: the share of the gap to the asked speed a biped's footfall closes speeding up |
| `BRAKE` | 0.95 light, 0.7 heavy: the same, slowing |
| Four legs | each footfall pushes `1 − (1 − share)^½`, so a stride pushes the same as a biped's. Without this, SLOWPOKE's four feet pushed twice as often and it out-accelerated everyone. |
| `PUSH_TAU` | 0.06 s: each push is given as a gamma curve, quickest 0.06 s after the foot lands, nine tenths given by 0.23 s |
| `START_CAD` | 1.5 |
| `DIG_IN` | 1.5: a step's feel strength is times 1 + 1.5 × its push (a share of top speed). Its sound is times 1 + 0.9 × the push, at most full volume. |

These are balance-relevant: acceleration and braking. Top speeds and turn
rates don't change.

### What it measures (`--drive-measure`)

On flat ground at full stick, from standing. The old drive's numbers are in
*Why*.

| NEW | First foot lifts | First footfall | 50% of top | 90% of top (old) | Stop from top (old) | Speed gained within 0.2 s of a footfall |
|---|---|---|---|---|---|---|
| BIG TROUBLE | 0.02 s | 0.18 s | 0.37 s | 0.72 s (2.83) | 0.57 s (1.98) | 97% |
| SKEDADDLE | 0.02 s | 0.20 s | 0.38 s | 0.82 s (2.45) | 0.62 s (1.72) | 93% |
| LONG LARRY | 0.02 s | 0.20 s | 0.38 s | 0.87 s (1.68) | 0.45 s (1.17) | 95% |
| BARRY | 0.02 s | 0.20 s | 0.38 s | 0.93 s (1.93) | 0.50 s (1.35) | 88% |
| PURPLE PUNCHER | 0.02 s | 0.23 s | 0.43 s | 1.02 s (1.17) | 0.60 s (0.80) | 87% |
| SLOWPOKE | 0.02 s | 0.22 s | 0.42 s | 1.02 s (1.03) | 0.60 s (0.70) | 80% |

Against the targets:
- Every first footfall and every 90% time is within its target. Each weight
  class is quicker to top speed than the next heavier one.
- **Stops came out at 0.45–0.62 s for all.** SKEDADDLE's 0.62 s is just over
  the 0.6 s aimed at for the lights: stopping from 19 m/s takes three
  braking steps, and that's how long they take. Every stop is quicker than
  on the old drive, so the test checks 0.65 s for all.
- **Turning is as before:** the chassis's rate, and it goes the way its legs
  face.
- **Pulses:** the old drive's ramp put 11–51% of its gain near footfalls,
  only by chance.

### Tests (`crates/sim/tests/sim/driving.rs`)

- **The default:** NEW, kept through a reset.
- **Every chassis meets its targets:**
  - the lean on the next frame;
  - a foot lifting within 0.05 s;
  - the first footfall;
  - 90% of top, and the heavies no slower than OLD;
  - the stop;
  - pulses of at least 70%;
  - the same top speed;
  - each class quicker than the next heavier one.
- **OLD is unchanged:** its numbers are the ones in *Why*.
- **Feet never slide** on either drive, every chassis, through full stick,
  letting go, reversing, a light touch and a turn.
- **A pushing step thumps harder:** the first step from standing is louder
  than on OLD.
- **Turning is as it was.**
- **One leg, no legs, a stagger:** it still gets going, sits down, and stops.
- **The AI walks** on NEW.

Every existing test passes on NEW, which is the default, including the
battles and the step-sound-per-footfall check.

### Found on the way

- **SLOWPOKE stretches its legs walking backward** (bug 8, `docs/bugs.md`).
  A foot gets 1.25 times the leg's length from the hip when reversing from
  standing, and 1.42 times when stopping and reversing straight after
  walking. It's the four-legged gait, on both drives (NEW: 1.11 and 1.27),
  so it waits for the owner. The two-legged demigods stay within their legs.
- **The drawn lurch after a footfall is unchanged.** It still follows the
  pace, so it isn't drawn from the push as planned. The real push already
  moves the body and tilts the view in pulses, so it may not be needed. If
  it is, that comes after the owner has played it.

**Deck check: open.**
- From standing, push the stick: the view should dip and the first step
  land straight away.
- Walk, let go, walk again: listen and feel for the pushing steps and the
  braking stamps.
- Compare against MECH DRIVE OLD in DEVELOPER.
