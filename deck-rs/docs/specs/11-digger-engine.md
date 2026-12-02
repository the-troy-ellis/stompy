# The digger's engine: one rolling ball

| | |
|---|---|
| Status | **Proposed** (2026-12-02). The owner: "the diggers movement feels like a bunch of different pieces without a cohesive engine. Is the a more in depth design or rewrite that would get us on the right track?"; then, after the outline below, "Lets do it". Waiting on the owner's yes to this spec and the asks at the end; no code yet. |
| Milestone | P2, part 4 (the digger, `09-ground.md`): a rewrite of how the curled digger moves |
| Depends on | `09-ground.md` (the ground and its density; the digger as built), `01-thunk.md` (every feel row it fires), `../world.md` (the digger is all movement) |

## Summary

The curled digger becomes **one physical model of a rolling ball**: a ball with
real spin, touching the ground at a point, driven by a motor in its wheel,
held to what it rolls on by its buckets' grip, steadied by its gyro. What the
owner asked for one piece at a time (rolling, launches, half-pipe tunnels,
wall rides, climbing, tumbling, staying upright on the gyro) comes out of
that one model instead of each being its own rule. On top of it sits a small
layer of **assists**, kept apart and named: the game's deliberate helps and
tricks, which physics doesn't give.

The walking form, boring underground (`Phase::Under`), scooping, sensing ore
and everything the crowd does with the digger stay as they are.

## Why: what's there now

The digger (`crates/sim/src/digger.rs`) is 1,920 lines with **103 tuning
constants**, **63 fields** of state and **about 70 checks of which mode it's
in**. Each thing the owner asked for was added as its own rule on top of the
last, and it shows in play:

- **It's a sliding point, not a rolling ball.** The digger is a point that
  slides and is pushed out of the ground; rolling is a spin number nudged
  toward its speed (`roll_w`, `SLIP_K`). So a rolling ball's behaviour (grip,
  skids, spin turning into speed, tumbling) never comes for free: each is
  written by hand.
- **The same situation is different code by mode.** A ball against a wall
  is the tube's smoothed wall (`tube_wall`, the glance rule), the gyro's wall
  ride (`WALL_MIN`, `CLING`, `WALL_GRAV`, `WALL_CARRY`), the climb (`CLIMB_*`,
  `MANTLE`) or plain terrain, each with its own numbers, so a wall feels
  different depending on which rule caught you.
- **The seams are where it feels broken.** Every rule switches on at a
  threshold: what counts as a wall (`n.y < 0.45`), the gyro at 9 m/s, a
  tube's mouth (the funnel), the top of a climb (the mantle, a patch to get
  over the lip). Crossing one, the physics changes under you.
- **Two grounds.** In a tube the wall is smoothed from its path (Chaikin
  rounding); everywhere else it's the ground's own contact, which takes its
  normal from 26 fixed directions round the ball, so it comes in steps.
  Stepped normals are what catch and rattle it at tunnel edges and mouths.

## The model

### The body

A ball of radius `ROLL_R` (2.2 m, as now), mass 1, with:

- **position and velocity**;
- **spin**, a vector (not a number): how the shell turns, any way at all,
  with an inertia `I = HEFT · R²` (`HEFT` about 0.4, a solid ball; less makes
  it quicker to spin up and to skid);
- **orientation** of its shell, carried from the spin, so it tumbles because
  it spins, and what's drawn is what's simulated;
- the **gyro's store**: the inner wheel's spin (LT), apart from the shell's.

Integrated in fixed substeps as now (at most `SUBSTEP` 0.4 m a step, up to
8 a frame), gravity `GRAV` 18 m/s² as now.

### One ground, smooth everywhere

Every contact reads **one smooth field**: the ground's own density (the
same numbers the drawn surface is made from, `ground.rs`), sampled
trilinearly, its normal the density's gradient taken over half a cell. The
same query for open ground, pits, trenches and tubes: no tube paths in the
contact (they stay for the robots' routes), no stepped normals. The surface
it rolls on is the drawn one within a few centimetres (the invariant: ground
queries match the mesh; a test pins how close).

### Contact, friction, bounce

At each substep, if the ball is into the ground:

1. **Out of it**, along the normal, and the speed into it removed (a hard hit
   keeps a little as a bounce, `BOUNCE` 0.2 as now, open ground only).
2. **Friction at the contact point.** The ground slides past the ball's
   underside at `v + ω × (−R n)`. Friction pushes against that slide, as much
   as `GRIP_MU` times how hard the ball is pressed on (gravity's share into
   the surface plus the buckets' grip, below). Within that limit it rolls
   without slipping; past it, it skids. Launches spinning faster than it's
   going, landings spinning slower, carving, a spun-up dump: all of it is
   this one rule.
3. **Rolling resistance**, a little (`ROLL_DRAG`), so it slows when let go.

### The motor: the stick drives the wheel

The stick sets **a target spin** for the shell about the axis across the way
it should roll (on whatever it's touching), and a motor torque (`MOTOR`,
capped at `TOP_SPIN`) turns the shell toward it. Friction does the rest:
on the flat it rolls up to its top speed; downhill gravity adds speed;
uphill and up walls gravity takes it, so it climbs slower; let go, the motor
stops and rolling resistance and the slope have it.

### The buckets' grip

The one game-specific force: **curled and driving, the buckets bite** and
press the ball onto what it touches, `GRIP` m/s² along the contact normal
(about 1.2 g; zero with the stick let go). It counts toward how hard it's
pressed, so it adds friction, and it holds it to the surface:

- **Climbing** is grip that beats gravity: on a wall, friction from the press
  (`GRIP_MU · GRIP`) holds its weight and the motor drives it up. With `GRIP`
  1.2 g and `GRIP_MU` 1.2 it holds on up to a slight overhang and lets go past
  about `n.y` −0.4 (gravity pulls it off faster than the buckets hold): the
  limit comes out of the numbers, not a rule.
- **Over the lip** the press follows the surface round the edge: no mantle.
- **Let go** and the press goes: it drops off a wall, slides down a steep
  bank.
- **A wall at speed** (today's gyro wall ride) is grip plus momentum: it
  carries along and up a wall until its speed runs out. The gyro adds to the
  grip (below), so on the gyro it rides further.
- **Tunnels are half-pipes because they're round**: pressed to the curved
  wall, carried round a bend by its speed. No lean force, no carve rule, no
  glance rule: leaning (the stick sideways) is the motor driving it up that
  side.

The buckets out (RT) still bore into a wall pushed into, as now.

### The gyro

LT spins up the inner wheel (the gyro's store), as now, full in 0.8 s. While
it's spun:

- **It steadies the shell**: a torque that keeps it upright and leans it into
  curves, strongest at full spin. Without it a free ball tumbles when knocked
  (the shell's own spin); with it, it stays upright. Today's wobble and lean
  springs become this.
- **It adds grip** (`GYRO_GRIP`, a share more), so it rides walls further.
- **Still, it braces**: the shell held while the store builds.
- **Let go, it dumps**: the store goes into the shell's spin, and friction
  turns that into speed (on the ground: the launch, a burst moving); in the
  air, into a dash (an assist, below).

### In the air

No contact: gravity and the shell's own spin. The flips and the clean
landing are assists (below).

### The assists

The game's deliberate helps and tricks, kept in one place, after the
physics each step, each with its name and its numbers:

- **Steering**: the stick points where to go as the camera looks, and the
  heading (the motor's axis) turns that way at a rate, slower fast; pulled
  back, it brakes and turns round. (Camera-relative steering, as now.)
- **Hop** (A), **wall kick** (A on a wall), **slam** (B in the air),
  **air dash** (the dump in the air), as now.
- **Flips** (the stick in the air) and the **clean landing**'s bonus (each
  whole turn, more speed), and the **wipe** (landed mid-turn: a skid).
- **A tunnel's mouth**: drawn in when it rolls at it (today's funnel), and
  flung up out of one going up (the kicker).
- **At a fork**, leaning picks the branch (today's fork assist), if the
  round tube alone doesn't.
- **Speed above top** eases back over a second (today's soft cap).
- **Ramming** and **squishing** read its velocity, as now.

If the physics turns out to give one of these on its own (the mouth, the
fork), it's dropped.

### What it costs to tune

Instead of 103 constants, the ball has about fifteen physical ones (`HEFT`,
`GRIP_MU`, `ROLL_DRAG`, `MOTOR`, `TOP_SPIN`, `GRIP`, `GYRO_GRIP`, the
gyro's spin-up, store, steadying and dump, `BOUNCE`), plus each assist's own
few. Most can be felt directly: grip, motor, how heavy the wheel is.

## What must survive

Each of these is a test today or becomes one (intent, not exact numbers):

- Rolls on the surface, faster downhill, slows let go; hops.
- Still on the gyro it braces; let go it launches; moving, a dump adds
  speed; in a tube, off along it; in the air, a dash.
- In a tube it swings up the wall like a half-pipe and holds there leaning;
  through a bend at speed it rides up the outside wall; carving gains.
- **Never catches in a tunnel** (the regression of 2026-12-01: through bends
  and forks and mouths, no sudden loss of speed).
- Curled and held into a wall, it climbs it, over the top; let go, it drops
  off; not past a slight overhang.
- On the gyro, fast, it rides along a wall and up it; A kicks it off.
- A free ball hit hard tumbles and wobbles; on the gyro it stays upright and
  leans into curves.
- Out of a tube's mouth going up it's flung into the air; flips and clean
  landings pay; a wipe skids.
- Rams knock demigods down; slams dig pits; it flattens tiny robots at speed
  and nudges them slow.
- Unchanged: walking (feet never slide), boring, scooping, sensing ore.

## How it's built

Beside the old one, never in place of it until the owner says so:

1. **The smooth ground**: the field's distance and normal, tested against
   the drawn mesh (how close) and for smoothness (rolled round a tube's ring
   and over a pit's lip, the normal never jumps).
2. **The ball on open ground**: body, contact, friction, motor, steering.
   Behind a DEVELOPER switch, **DIGGER ENGINE: OLD / NEW**, so both can be
   played on the Deck back to back. The old engine untouched.
3. **Grip**: climbing, walls, tunnels as half-pipes, the lip.
4. **The gyro**: brace, dump, steadying, its grip.
5. **The assists**: hop, kick, slam, flips and landings, mouths, forks,
   soft cap.
6. **The owner plays both** and the new one is tuned.
7. **The switch**: the new engine the only one, the old deleted (about 1,000
   lines and most of its constants), the tests that pin the old numbers
   dropped, the ones that say what it should do kept.

Steps 1 to 3 are one PR (a ball that rolls, climbs and rides tunnels, to
feel); 4 and 5 a second; 7 a third after the owner has played it.

## Risks

- **Feel moves.** Physics brings its own feel; what's tuned now will feel
  different and will need tuning again on the Deck. The toggle is there so
  nothing is lost while it does.
- **Some assists may stay.** A tunnel's mouth and a fork may still want
  help; they'll be few and named.
- **Cost**: a rewrite of the curled digger's movement, several sessions.
- **The ground's density** is trilinear, so its gradient bends at cell
  edges; taken over half a cell it should be smooth enough to roll on. If it
  isn't, a smoother sample (more points, or tricubic) is the fix, in the
  field, not in the digger.

## Ask

1. Is building it **beside the old one, behind DIGGER ENGINE: OLD / NEW**,
   the way you want to judge it?
2. **What feels best now**, to keep as the target? (The tunnel surfing, the
   launch, the climb, the flips?)
3. **Anything to drop** rather than carry over (the wipe, the slam, the
   mouth's kicker)?
4. **A free ball**: more physical than now (it tumbles, skids and bounces
   more when knocked about), or about as tame as now?
