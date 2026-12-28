# The digger's engine: one rolling ball

| | |
|---|---|
| Status | **Built, waiting for the owner to play it** (2026-12-02; see *As built* and *The owner's answers*). The owner: "the diggers movement feels like a bunch of different pieces without a cohesive engine. Is the a more in depth design or rewrite that would get us on the right track?"; then, after the outline below, "Lets do it"; and on building it beside the old one: "no i agree with you it needs to be rebuilt, no need to do it side by side". |
| Milestone | P2, part 4 (the digger, `09-ground.md`): a rewrite of how the curled digger moves |
| Depends on | `09-ground.md` (the ground and its density; the digger as built), `01-thunk.md` (every feel row it fires), `../world.md` (the digger is all movement) |

> **Since 2026-12-28** (the clean-up, `../roadmap.md`): what the owner picked is all there is: 8 m tunnels, bored gently, the
> ball pushed freely, the gyro climbing. The DEVELOPER switches (`DigOpts`) and the
> old ways behind them are history here.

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
- **Held on the move, it builds speed** (2026-12-05, below).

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
- *(Dropped, 2026-12-02: the mouth's fling, flips, clean landings, the wipe,
  the slam and its pits. See* The owner's answers*.)*
- Rams knock demigods down; it flattens tiny robots at speed and nudges them
  slow.
- Unchanged: walking (feet never slide), boring, scooping, sensing ore.

## How it's built

**In place of the old one** (the owner: "no need to do it side by side"):

1. **The smooth ground**: the field's distance and normal, tested against
   the drawn mesh (how close) and for smoothness (rolled round a tube's ring
   and over a pit's lip, the normal never jumps).
2. **The ball**: body, contact, friction, motor, steering, grip (climbing,
   walls, tunnels as half-pipes, the lip), the gyro (brace, dump, steadying,
   its grip), replacing the old curled movement.
3. **The assists**: hop, kick, slam, flips and landings, mouths, forks, soft
   cap.
4. **The old curled movement deleted** with its constants; the tests that
   pin its numbers dropped, the ones that say what it should do kept (and
   passing on the new engine).
5. **The owner plays it** on the Deck and it's tuned.

One PR, every step committed on the way.

## As built (2026-12-02)

Steps 1 to 4 are done and in `crates/sim/src/digger.rs` (`roll`) and
`crates/sim/src/terrain.rs` (`nearest`); step 5, the owner playing it, is next.
Where the build differs from the plan above, it says why.

### What it is

- **One ground.** Every contact, curled or walking, is `Terrain::nearest`:
  the ground's density sampled round the ball's shell (26 directions, then
  followed round to the closest point), its normal the density's gradient over
  half a cell. Deep in a tunnel the density isn't a distance, so the ball reads
  it at its shell, where it is. Tested against what's solid, and rolled round a
  tunnel's ring and over a lip without jumps (`dug_ground.rs`).
- **The wheel.** Its spin is the rim's speed (`roll_w`), one number about the
  axis across its heading, not the vector the plan had: a vector spin was
  more than the tumble needed, and the drawn tumble stays as it was. Friction
  at the contact couples spin and speed as a ball's would (`HEFT` 0.67), up
  to `GRIP_MU` 1.2 times how hard it's pressed on; past that it skids.
  Launches, landings and dumps all go through it.
- **The motor** is power-limited: up to `MOTOR_ACC` 50 m/s², and no more than
  `MOTOR_POWER` 260 over its speed (more with the gyro, `GYRO_POWER` 0.8, and
  in tunnels, `TUNNEL_POWER` 2). It drives toward the stick's speed (20 m/s on
  the surface, 34 in tunnels) and never brakes down to it, so downhill and
  launched it goes faster still.
- **The buckets' grip**: driving, they press it onto what it touches
  (`GRIP` 1.2 g, plus `GYRO_GRIP` 0.6 g at full spin), reaching 0.3 m for it,
  fading out under an overhang. Climbing, going over the lip, wall rides and
  dropping off when let go all come from it. No mantle, no cling, no wall
  rules.
- **Rolling resistance** `ROLL_DRAG` 0.18 (0.06 in tunnels); let go below
  3 m/s it settles to a stop.

### What physics didn't give, so it stays (named, as assists)

- **The glance rule.** The dug ground is a grid's surface: its facets meet at
  creases a ball at speed feels as knocks. A hit going in at less than 35% of
  its speed (75% in a tunnel or on the gyro) turns it and keeps 85% to all of
  its speed. Without it, tunnels caught again.
- **Tread**: on gentle open ground, grip across its heading, so it rolls
  where it points rather than sliding off sideways. Never in a tunnel.
- **In a tunnel** it faces the way it's going, and leaning is a steady push up
  that side of the wall (`LEAN_PUSH` 12 m/s²), not the motor; carving into a
  bend's wall gains a little.
- **The funnel** at a mouth now steers it while it draws it in (the stick
  would otherwise steer it straight back out).
- **The fork**: where its tunnel meets another (two tubes within 4 m, both
  going on ahead), leaning turns it toward the branch on that side (3 a
  second at full lean) and draws it onto that branch's line, as a mouth
  does. The round tube alone didn't pick the branch.
- Steering, the hop (now straight off whatever it's on: on a wall, away from
  it) and the soft cap, as the plan said.

### The owner's answers (2026-12-02)

- **The target is tunnel surfing** "when it works well".
- **The tricks start fresh** ("lets start fresh and work from there since we
  are completely changing how the motion is modeled"; only the tricks, the
  tunnel helps stay). Gone: the air flips, the clean landing's bonus and its
  TURNS on the HUD, the wipe, the air dash, the slam and its pits, the wall
  kick, the mouth's kicker; their sound (`trick`) and feel row with them. In
  the air the stick does nothing now. B in the air does nothing. The gyro
  dumped in the air is held till it lands, then it launches off as from the
  ground (`DUMP` faster than it landed). Tricks come back only from play.
- **A free ball is more physical** ("yes"). Without the gyro, a hard hit
  (over 6 m/s into it) sets it tumbling, 0.8 rad/s for each m/s, and it turns
  right over (it was held within 0.8 rad of upright before); in the air it
  keeps turning, on the ground the ground slows it (2 a second) and, slow, it
  rights itself. Let go (not driving: its buckets aren't biting), it bounces
  back 0.4 of the hit (was 0.2) and a hit against the way it rolls takes 3%
  of its wheel's spin for each m/s (at most 60%), so it skids till it grips
  again. Driving, it doesn't bounce: the buckets hold it, so it still
  climbs. Hard knocks while rolling now thump (the landing's feel and sound);
  before, only landings did. On the gyro, none of this: it's held upright
  and doesn't bounce.

### A ball, not a wheel (2026-12-02, after build 224)

The owner played it: "the ball should roll like a ball unless the gyro is engaged, you have it
rolling like it has wheels". It was a wheel: its spin was one number about the axle across
its heading, the stick turned that heading, and grip across its way (tread) held it to its
line. Now, as the plan above had it:

- **Its spin is a vector** (`w`), any way at all. Grip at the contact ties it to its speed
  whichever way it slides (a sphere's: the ground's push is shared with its spin, `HEFT`).
- **The stick pushes it the way it points** (camera-relative): the motor spins it to roll that
  way. There's no heading to turn; turning is pushing against the way it's going, so at speed
  it swings round wide. Its heading only says where it digs and where the camera looks (the
  way it goes; slow, the way it's pushed).
- **No tread.** Shoved sideways it goes on sideways, rolling.
- **Its shell turns with its spin** (`shell`, drawn whole): it rolls over any way it goes, and
  tumbles when knocked, because it spins.
- **On the gyro it's a wheel**, as before: its spin held about the axle across its heading
  (turned onto it, not trimmed), the heading steered, grip across its way on gentle ground;
  in a tunnel it rolls the way it's going and slides freely across (the half-pipe). The gyro
  holds the shell's axle level and leans it into curves.
- **In a tunnel (an assist)**, a free ball's spin is carried round with what it touches: it
  rolls the same way along the wall it's on now as along the one before, so the round tube
  doesn't scrub it at every facet; in the air there its spin eases to its flight. Without
  these, a ball rolling along the floor met the side wall spinning the wrong way and lost
  most of its speed.
- **The climbing rule** (facing into a bank, the motor drives up it) fades out under
  overhangs: on a tunnel's ceiling side it aimed the wheel off across the ceiling.
- Braced on the gyro, it now holds within half a metre of the ground too: a ball resting in a
  tube's round floor lifts off it for a frame now and then, and its stored spin mustn't grip
  and go.
- The knock's tumble kick and knocked-out spin are gone: a ball's own spin does both.

Measured: shoved sideways at 6 m/s while rolling, a ball goes on 2.8 m in a second; the wheel,
1.0. Dropped into a trench, a ball bounces 6.8 m/s; the wheel doesn't. Through the winding
tunnel: 9.0 m/s of sudden drops off the gyro (nearly all landings after short flights round
the creases), 2.0 on it (the old engine: 9.5).

### Tunnels to try (2026-12-02, DEVELOPER)

The owner: "the tunnels still feel unsatisfying and maybe its the way the tunnels are
structured?" Measured, they were:

- **Too tight.** 6 m across round a 4.4 m ball: 0.65 to 0.8 m of room off the middle. Leaning
  hard it rises 0.7 m up the wall; there's no half-pipe in that.
- **Stepped where they bend and fall.** The ground's 2 m cells can't draw a 6 m tube smoothly:
  bored turning while going down, its floor jumped 25° in 0.2 m (smooth in 10 m ones: 0.7°).
- **Bent tighter than a ball can ride.** Boring at speed it turned round curves about 7 m
  across and pitched over crests about 5.5 m across: at 20 m/s a ball is thrown off those at
  about four times gravity, and its flights and landings were most of the speed it lost.

The owner: "Lets try those options. Also what about an additional force like a pneumatic tube
that goes in the direction the ball entered in to help push the ball through the tunnel?"
Three DEVELOPER switches, all off by default (`DigOpts`; `--tunnel`, `--gentle`, `--push`):

- **TUNNEL SIZE** 6, 8 or 10 m across (`TUNNEL_SIZES`): the bore, the dive's hole, the
  burst's chimney, the tiny robots' tunnel floors and the camera in a tunnel all follow it.
  Leaning in one, it rides 0.7, 1.9 and 2.9 m up the wall.
- **GENTLE BORE**: at speed it turns no tighter than an 18 m radius (`BEND_R`) and pitches no
  tighter than 24 m (`CREST_R`): at 12 m/s, 0.67 rad/s and 0.5 against 1.7 and 2.2. (Made the
  default, it gained a floor, 0.5 and 0.4 rad/s, so a slow bore through rock doesn't steer
  sluggishly; there its curves are a little tighter.)
- **TUNNEL PUSH** (`tube_push`; gone (removed 2026-12-04, the owner: "Remove mech drive old, mech sticks old, ball as it was and tunnel push. Lets remove the code")): in a tunnel it's pushed along the tunnel's line, 8 m/s² up to
  28 m/s (`PUSH`, `PUSH_TOP`), the way it went in; rolled on (its spin with it), so none of the
  push goes into spinning it up. Only along: across it's free, so it's no track. Held back it
  lets go; sent back the other way it turns with it. Caught by it: a soft whoosh (boost's sound
  and feel, small).

The winding tunnel ridden back through (the test above), each way:

| Tunnel | Gentle | Push | Drops off the gyro | On the gyro | Top speed (off / on) |
|---|---|---|---|---|---|
| 6 m | off | off | 9.0 m/s | 2.0 | 20.8 / 27.3 |
| 10 m | off | off | 4.8 | 0.6 | 21.0 / 23.9 |
| 6 m | on | off | 0.6 | 0.0 | 23.8 / 29.6 |
| 10 m | on | off | 0.0 | 0.0 | 23.3 / 29.4 |
| 10 m | on | on | 0.6 | 0.0 | 28.8 / 29.3 (out in 107 frames, not 170) |

Gentle boring does the most; the size gives the half-pipe; the push makes it quicker. To
decide on the Deck, then make the chosen ones the default. A 10 m tunnel moves 2.8 times the
ground of a 6 m one, caves in under demigods more readily, and needs to look right being dug
by a 4.4 m ball (the buckets reaching out, say): open questions if it's chosen.

### 8 m tunnels, and riding your line (2026-12-02)

The owner: "8m tunnels have a good balance feel. How should navigating tunnel branches be
handled"; then, of the outline below, "Yes, build ride your line with 8m default".

- **8 m tunnels are the default** (`DigOpts::default`, and DEVELOPER's TUNNEL SIZE starts at
  8 M). The ball has 1.8 m of room off the middle.
- **The lean is the line it rides**: the stick sideways sets how far up that wall (full over,
  1.2 radians, about 70°; `LEAN_LINE`), and it's steered there by its speed up the wall, its
  weight held up, and rolled (its spin with it, so it doesn't carry on past). It gets there in
  about 0.6 s and holds (0.91 radians for 0.84 asked). Let go, it swings back down, a
  half-pipe. In a tunnel its heading follows the tunnel's recorded line, not its own way: riding
  up a wall its own way points across the tunnel, and steering from that made it overshoot to
  nearly vertical. (Only in a tunnel walled close on both sides: out in a dug-out hall, an old
  tunnel's line pulls nothing.)
- **The line picks the branch** (`ride_fork`, `pick`): up a side wall past 0.3 radians, that
  side's branch; nearer the middle, the straightest; in the air going up, a branch rising out of
  the roof. Physics does most of it; at the fork a gentle pull, 1.5 radians a second at most,
  never a snap. The lean-only fork help is gone.
- **Rising branches** open in the tunnel's roof (a branch's floor is inside the tunnel's own
  space until it rises out of it, about 6 m up), so one's taken by hopping at speed: in the air,
  rising, near it, its way is turned up toward it harder (3 radians a second, within 10 m). At
  22 m/s a hop at the fork carries it in; on the floor it goes on under.
- **Told before it comes** (`fork_ahead`): its tunnel's recorded line is followed ahead 1.6 s
  (at least 12 m); a fork is where another tunnel leads somewhere else 20 m on (more than a
  tunnel's radius from the rest), so a branch peeling away gently counts. A new fork: a chime
  and a tick in the hands (`Sfx::Fork`, `Feel::Fork`); FORK and its distance on the HUD with an
  arrow the way it would take; the camera in the tunnel looks a little that way, more the
  nearer. The words are placeholders.
- `--dig-fork` (tools): a tunnel forking left, ridden up its left wall.

Found on the way: in 8 m tunnels bored sharply (GENTLE BORE off), the ball has room to fly off
the sharpest crests and land hard; on the winding test tunnel, once from 19 to 8 m/s. Bored
gently it doesn't. The owner: "Gentle bore yes, tunnel push not yet": gentle boring is the
default (DEVELOPER can still turn it off); the tunnel push stays a switch, off.

### What it measures

- **Never catches**: ridden back through a tunnel bored winding, rising and
  falling, it now loses 4.0 m/s in sudden drops in all (7.2 on the gyro);
  the old engine lost 9.5 in four catches. Most of the gyro's is one crease
  where the bore turned and rose at once, met at 27 m/s: 4.6 m/s over 4
  frames. No frame costs more than 8% rolling; landing off a wall keeps 88%.
- `digger.rs` is 1,771 lines (was 1,920) with 91 constants (was 103); about
  twenty are the ball's own. Walking, boring, the camera and the gyro keep
  theirs. Smaller than before, not as much as hoped.
- 109 sim tests pass, the old ones restated as what it should do rather than
  the numbers it did it with (the tricks' three dropped with them). Through a
  winding tunnel from a standstill it reaches 21.9 m/s; the old test's 22
  had counted the kicker's fling at the mouth.

### Found on the way

- **Tunnels in loose ground fill in.** Sand, snow and ash slump into what's
  dug (an existing ground rule); the old engine's smoothed tube hid it by
  rolling on the tube's path, not the ground. The new one feels the slumped
  fill, so in the desert, the glacier and the volcanic place a bored tunnel is
  rough to roll through. The tunnel tests run in the Forest. Whether bored
  tunnels should hold in loose ground is the owner's call (Ask 5).
- The tube's rounded path (`near_smooth`) is gone with the old wall; the
  recorded line stays for mouths, forks and the tiny robots.

### Agile (2026-12-03)

The owner: "Can we make the ball feel more agile? Rolling on the surface
feels tedious". On the surface a free ball turned only by grinding the spin
it had round on the ground's grip, and its motor's power ran out well short
of its top speed. Now, on gentle ground (where a wheel's tread holds, so
banks and walls climb as before) and out of its tunnels:

- **It carves.** Pushed off the way it's rolling, its speed and spin turn
  toward the push together, up to 3 radians a second and no harder than
  40 m/s² across its way (`carve_round`). Pushed back against its way (past
  2 radians off), it brakes as before.
- **More power**: 420 for 260 (`AGILE_POWER`), so it gets going quicker.

| | As it was | Agile |
|---|---|---|
| 10 m/s from still | 0.77 s | 0.58 s |
| 18 m/s from still | never in 5 s (16.5) | 1.9 s |
| Held sideways at speed, round 90° | 2.1 s, slowing to 16.5 m/s | 0.6 s, keeping 20 |
| A slalom, half a second each way | swung 2.2 m | 13.8 m |
| Pulled back at speed, stopped | 0.95 s | 0.97 s |

DEVELOPER's BALL: AGILE (the default) or AS IT WAS, right away (pref
`devOldBall`). The switch and the ball as it was are gone (2026-12-04, the owner's call): agile is
the only ball. Test: `agile_the_ball_gets_going_quicker_and_carves_round_keeping_its_speed`.
Ask after play: quick enough, or more? Too twitchy? Should a hard carve
throw dust and scrape?

### Climbing on the gyro (2026-12-04)

The owner, after playing: "digger controls are improved, not yet 100% but better. Navigating
the tunnels is still the sticky point. I think if the gyro is engaged it should be able to
climb walls". Without the gyro it climbed only with the stick held into a wall, its buckets
let go under an overhang, and leaning in a tunnel held it about 47° up the side. On the gyro
now (assists, named):

- **It clings** (`CLING`): its buckets bite into anything it touches, overhangs and a
  tunnel's roof too, and press it on harder the more the ground faces down (a wall 0.6 g
  more, a roof 1.6 g, at full spin). That's enough to hang on a wall with the stick let go.
- **Pushed at a wall, it climbs**, even from still. Within 3 m ahead (a bank too steep to
  roll up, the wall it's on, a tunnel's end, a shaft), the stick pushed at it rolls it there
  and up, instead of bracing. It climbs at up to 11 m/s, 6 m up in a second. Facing across a
  tunnel it still braces, because its sides are always that close.
- **Under an overhang the motor still drives it up** (`drive_on`); without the gyro that
  fades out, as before.
- **Leaning in a tunnel goes further**: full lean takes it 2.4 radians round (`LEAN_LINE_GYRO`),
  about 136°, up past the side toward the roof. In a 10 m tunnel its middle rises to 2.0 m
  over the tube's middle; without the gyro it reaches 0.9 m under it.
- **Let go of LT hanging on a wall**: the spin dumps straight up it, as it does along a tube,
  since without the gyro's grip, spinning up the wall would only drop it. It shoots up and over
  the top of an 8 m trench.

Without the gyro nothing changes. DEVELOPER's GYRO CLIMB turns all of this on (the default) or
off (`DigOpts::climb`; the owner, 2026-12-04: "Make the gyro wall climbing a toggle switch"); off,
the gyro is as it was before. Climbing keeps the climb's feel (a bucket's bite, a scrape and
a clink, a tick in the hands). Tests: `on_the_gyro_it_climbs_a_wall_and_hangs_on_with_the_stick_let_go`
and `on_the_gyro_leaning_in_a_tunnel_takes_it_up_round_toward_the_roof`. Ask after play: should
it cling to a tunnel's roof with no lean at all, rolling along upside down? Does the 3 m reach
feel right, or does it snatch at walls you only meant to aim the launch past?

### Steered freely (2026-12-04)

The owner, after playing: "I think the main issue is that there is a 'direction' the ball is
supposed to face to move instead of just rolling freely. It becomes confusing which way to
point the joystick to get the ball to move in the direction you want". On open ground the
curled ball was already pushed the way the stick points; in a tunnel it wasn't: up drove it
on the way it faced, sideways leaned it up a wall, back braked it and then turned it round.
Now (`DigOpts::free`, the default):

- **Curled, the stick pushes it the way it points, from the camera, everywhere.** In a tunnel
  too: up rolls it on ahead, pulled back it slows, stops and rolls back (in about half a
  second from 12 m/s, back at 13 m/s a second later); sideways it rolls up that side of the
  wall, its weight bringing it back down when let go. There's no facing to keep track of.
  (Sideways now leans it to a line it holds: *The tunnels' review*, below.)
- **In a tunnel the camera looks along the tunnel** (bug 13, `line_camera`): along the
  tunnel's recorded line, toward a point a little way on (0.4 s of its speed, 3 to 12 m), so
  it's already turning into a bend as the ball gets there, and held ahead the ball rides round
  every bend without the stick moving. It ignores the ball rolling across and up the walls. It
  turns round only once the ball has rolled back along the tunnel faster than 2 m/s for half a
  second with the stick not pulling it back: pulled back, the camera stays put and the ball
  comes toward it; let go, it comes round behind. (At first it followed the way the ball
  rolled, four times as firmly as on open ground; in a round tunnel that swung it about: 163°
  in all, coasting to a stop after a nudge in a straight tunnel. Now under 6°, and through
  bends within 6° of the tunnel, where it lagged 16°.) Where there's no recorded line (an
  open cavern), it follows as on open ground.
- **On the gyro in a tunnel** a wheel rolls the way it goes and slides across, so turning its
  heading would do nothing there: the push splits along the tunnel (driving it on, or braking
  it, and stopped, turning it round) and across it (leaning it up that side, round toward the
  roof as far as before, `LEAN_LINE_GYRO`). On open ground the gyro is still a wheel that
  turns toward where the stick points.

Forks pick as before, by the line it rides: rolled up a side wall, that side's branch. DEVELOPER's BALL STEER: FACING brings
back the tunnels as they were. Tests: `pushed_freely_it_rides_its_tubes_round_every_bend_and_back_out`,
`pushed_freely_in_a_tunnel_sideways_takes_it_up_that_side_and_back_brings_it_back`,
`on_the_gyro_pushed_freely_in_a_tunnel_sideways_rides_it_up_that_side_and_on`. Ask after play:
pulled back in a tunnel, should the camera swing round to face the way it now goes, or stay
looking the way it was (as it does now, until the stick is let go)?

### The tunnels' review (2026-12-04)

The owner, of the camera fix: "This is an improvement. Do a deep analysis of the tunnel motion
code and recommend improvements"; then, of the six recommendations, "Do all of them". Measured
headless before anything changed (the old numbers in the tests' comments):

1. **A brake hid in every touch of the ground.** A hit glancing off the ground keeps its speed
   less 15% of how hard it met it. But a ball resting on the ground meets it a little every
   step (its weight, its buckets' grip, a bend pressing it on, each facet of the 2 m grid), and
   each counted: a steady 3 to 6 m/s² that held it to 30.5 m/s (of 34) in a straight tunnel
   and stopped it from 30 in 10 s. Now slower than `REST` (1 m/s) into the ground is resting,
   and what went in is only taken out. 30 m/s in 2.7 s (was 4.7), and it holds 34. On open
   ground too: a coast from 15 m/s goes a little further.
2. **Let go in a tunnel, it coasts on**: its rolling resistance there is `TUNNEL_DRAG` and a
   steady `COAST` (1 m/s²), not two and a half times the drag: from 30 m/s it still has 18
   after 3 s and about 9 after 10; from 5 it stops in about 2. (The extra settling at a crawl
   is only at the tunnel's bottom, else it stopped part way up its wall and stayed there.)
3. **Pushed freely across its tunnel, it leans** (the free ball as the gyro already did):
   the push splits, along the tunnel driving it on, across leaning it up that side to a line
   it holds (as the stick's sideways did before). It was pushed straight at the wall, drove
   up it and over the top: off the ground 110 frames of 300 and spinning round. The stick is
   taken along the tunnel where the ball is (the camera looks a little across round a bend, at
   a point ahead), and a thumb a little off straight (`LEAN_DEAD`) doesn't lean it. Leaning
   carves again (it never did, freely).
4. **Round a bend, its line is where it would ride by itself** (`tube_frame`, `BEND_LEAN`): up
   the outside wall as far as the bend's pull outweighs its weight, judged 4 m either way along
   the tunnel. Held on, it rides that line (leaning moves it from there); let go, it swings as
   a half-pipe, but its climb up a wall dies away (`SWING_DAMP`, 3 a second, climbing only:
   falling back it swings freely, past the bottom and up the other side). At 30 m/s round an
   18 m bend it had swung up the outside wall to the roof (2.3 radians round, 3 m up) and off
   it, 4 to 7 times a bend; now 1.4 radians held on, 1.6 let go, under 2 m up.
5. **The grid shows through less**: the ground's normal turned less than 15° from one step to
   the next is eased half way from the last (`SOFT`: the biggest jolt between frames in a bend
   12° to 6 to 9°), and off the ground for less than 0.12 s (`COYOTE`) it still steers: along a
   tunnel at 45° to the grid it skips a hand's width 30 times in 5 s, and each skip was a frame
   the stick did nothing (flat out there 33.9 m/s, was 29.4).
6. **Smaller things.** Where two tunnels meet, the camera keeps to the one it was looking along
   (if about as near: `LINE_NEAR`), and through the gap in its walls keeps looking along it for
   up to `CAM_GAP` (0.4 s). Each tunnel keeps a box (`tube.rs`), so looking for tunnels near the
   ball skips the far ones: 6 km of tunnels cost 0.55 ms a frame, now 0.18. Hopped at a branch
   rising out of the roof, the lift up into it is as strong as the ball is quick (`FORK_LIFT_V`):
   quicker now, it flew too flat and hit the lip.

These are feel numbers (how it rolls), not balance. Tests: `in_its_tunnel_it_gets_to_its_top_speed_and_coasts_on`,
`pushed_freely_across_its_tunnel_it_leans_up_that_side_and_holds_there`,
`round_a_bend_it_rides_up_the_outside_and_down_again_never_off_the_roof`,
`a_tunnel_across_the_grounds_grid_doesnt_hold_it_back`,
`through_a_crossing_the_camera_keeps_to_its_tunnel`, and `tube.rs`'s own. Ask after play:

1. **Quicker everywhere**: it climbs walls up to about 8 m/s now (the brake held it nearer 6),
   and coasts further on open ground. Too lively?
2. **Let go in a tunnel**, is the coast (30 m/s down to 18 in 3 s) about right?
3. **Round a bend held on**, it rides its own line up the outside wall: does it feel like
   riding a bobsleigh run, or like it's held?

Deck check: open.

## The gyro builds speed (2026-12-05)

The owner, after playing the tunnels: "I think with the digger if you hold
down the gyro the speed will slowly accelerate as if the gyro is adding
speed. Some speed vibration and tunnel vision would look good when it gets
going fast enough."

- **Held on the move** (faster than `BRACE`, 3 m/s; on whatever it rolls on,
  stick or no stick), the gyro spins the shell's rim on `GYRO_ACC` (18 m/s²)
  the way it's rolling; gripping, that's about 3.5 m/s more each second,
  less what the ground's drag takes. Its top while LT is held is `GYRO_TOP`
  (1.4) times its usual one in a tunnel: 59 m/s (212 km/h). From a tunnel's
  driven 34 m/s it passes its usual top (42) in about 3 s and is flat out in
  about 8.
- **Out in the open, less** (the owner, 2026-12-05: "Build in the open too,
  but not as much as the tunnels"): `GYRO_TOP_OPEN`, 1.2 times its top there,
  38 m/s (138 km/h). The open ground drags three times as hard, so its push
  is more (`GYRO_ACC_OPEN`, 26 m/s²) to come out at about 3 m/s faster a
  second: from a driven 20 m/s to its top in about 6 s, slower up a hill. Let go and the spin dumps as
  before, then it eases back to its usual top over a second or two (the soft
  cap). Still, it braces and launches as before.
- **Past its usual top** (`overspeed`, 0 at the top, 1 flat out on the gyro):
  - in the hands, the rush of speed (`roll`'s feel row) comes quicker and up
    to `RUSH_OVER` (2) times harder (it used to stop while LT was held);
  - the camera shudders (`OVER_SHAKE`, up to 0.1 m more tremble) and widens
    more (`OVER_FOV`, 0.12 radians);
  - speed blur (the owner, 2026-12-05, after the tunnel vision: "Tunnel vision
    was maybe the wrong description. What could read as speed blur in our
    design style?", then "Build 1 and 2"), in place of the tunnel vision:
    - **streaks**: thin pale slivers at the screen's edges, not its middle (the owner: "The
      streaks should be on the edges of the screen, not the middle").
      - Each appears 18 to 50 m in front of the camera, out toward the edges and corners, and is
        left there in the world. It rushes past, so they stream off the edges.
      - Each is stretched back along the way it's going, as long as a tenth of a second of its
        speed (6 m flat out). It's about 4 pixels wide wherever it is.
      - Each dithers away over a fifth to a third of a second, or as it nears the middle.
      - Up to 140 appear a second flat out.
      - They're drawn over the picture, in their own colour: the tunnel's walls, the ground and
        the fog don't hide them (`scene/digger.rs`, `draw_streaks`).
    - **the ball smeared**: curled, it's drawn twice more behind itself, 1.4
      and 3 m back flat out, stretched along the way it's going (1.35 and
      1.7 times), dithered thin (half and a quarter of the pixels);
    - all polygons and the dither, no blending, none of it in the sim.
- Tools: `--dig-fast` puts it in a straight tunnel 1 km long, on the gyro,
  past its top. Tests: `held_on_the_move_the_gyro_builds_speed_past_its_top_and_let_go_it_eases_back`,
  `out_in_the_open_the_gyro_builds_speed_too_but_less_than_in_a_tunnel`.
- Ask after play: too slow to build, or too quick? Is 212 km/h enough at the
  top? Are the streaks and the smear too much, or too little? Is 138 km/h on
  the open ground about right?
  Deck check: open.

## Its look: the ball rolls true (2026-12-05)

The owner: "I don't like the way the gyro section is off center so it wobbles when you roll. I
don't want the center section to raise and lower as you dig either".

- Curled, the band (the bucket wheel round the ball's middle) sits on the axle, dead centre. Before,
  the arms held it up to ride and down to dig, up to 0.55 m off the axle; that offset turned with
  the rolling shell, so the band swung round as it rolled. The sim's `lift` is gone with it (only
  the drawing used it). Standing, the wheel still sits 0.1 m up, as before.
- A thump's squash now presses along the world's up, not the shell's, so a squashed ball doesn't
  wobble as it rolls either.
- The scoops have a shark fin's profile (the owner: "I want the scoops profile to be more like a
  shark fin than a box", then "They should be the same width and still look like excavator scoops
  just with the new profile").
  - Each one is still an excavator's bucket, as wide as before (1.24 m).
  - Its two side plates are the fin, hooked forward, the way the band turns.
    - The concave edge leads and is the bucket's open mouth (the owner: "Why is the scoop and teeth
      on the convex side? That makes no sense for scooping").
    - The convex edge is the curved back. It rises steeply from the hinge and curves over to the tip.
  - Between the side plates there's the curved back and a floor, dark inside.
  - The tip is the blade: a steel lip and three teeth pointing the way it cuts (the owner: "The
    scoop teeth are in the wrong spot they are on the scooping blade no?") (`models/digger.rs`).
- Deck check: open.

## Digging's thunk (2026-12-05)

The owner: "The digging doesn't feel thunky enough. The sound sounds like clicking instead of
rumbly digging. More dust and dirt/rubble should be flinging back from the scoops".

- **A rumble while it bores** (`Digger::bore_sound`, the audio's loops). It's a deep roar of earth
  giving way, low-passed noise with a sub-bass growl under it.
  - It chugs each time a bucket comes round and bites, faster the faster it bores.
  - It's darker in loose ground and grittier in rock.
  - It's louder the harder it's going.
- **Each bucket's bite is a chunk** (`Sfx::Bore`): a low thud of what it cut, long enough to run
  together into a churn. Before, it was a short blip every seventh of a second, which read as
  clicking.
- **Each bite is felt.** Before, it was felt every seventh of a second. Now each bite (eight a turn
  of the wheel) is felt in the buckets' rhythm, at 0.25 times the ground's hardness (1 loose to 2
  bedrock, `BITE_THUNK`, `bite_hard`).
  - **Its own row** (`Feel::Bore`, the owner: "Tone down the shaking a bit with the boring").
    - The ground's bite rows shook too much at that rate, because the shake adds up.
    - Its own row keeps the thud and the buzz: sub-bass 0.55, rumble 40 ms (times the hardness).
    - It shakes less: in earth 0.075 a bite, not 0.1; in rock 0.1, not 0.23.
    - The eye kicks a little less too.
- **More spoil, flung harder.**
  - Each bite throws twice the clods: 6 in loose ground, 4 in earth or scrap, 3 in rock.
  - They go back at 14 to 24 m/s, up at 3 to 9, in a range of sizes.
  - A plume of dust is thrown back off the top of the buckets with them.
  - Debris thrown up into a tunnel's roof is knocked back down; before, it stuck in it.
- Ask after play: thunky enough, or too much shake in a long bore? Does the rumble read as digging?
  Deck check: open.

## Risks

- **Feel moves.** Physics brings its own feel; what's tuned now will feel
  different and will need tuning again on the Deck. The old engine stays in
  git history if anything is wanted back.
- **Some assists may stay.** A tunnel's mouth and a fork may still want
  help; they'll be few and named.
- **Cost**: a rewrite of the curled digger's movement, several sessions.
- **The ground's density** is trilinear, so its gradient bends at cell
  edges; taken over half a cell it should be smooth enough to roll on. If it
  isn't, a smoother sample (more points, or tricubic) is the fix, in the
  field, not in the digger.

## Ask

1. *(Answered: rebuilt in place, not side by side.)*
2. *(Answered: tunnel surfing, when it works well.)*
3. *(Answered: the tricks start fresh.)*
4. *(Answered: more physical.)*
5. **Tunnels in sand, snow and ash**: should a bored tunnel hold its shape
   there (as in the Forest), or fill in as loose ground does now, so they're
   rough to roll through?
6. *(Answered: 8 m tunnels, bored gently; the tunnel push not yet.)*
