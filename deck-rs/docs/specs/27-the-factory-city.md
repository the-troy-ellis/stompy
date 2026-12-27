# The factory city: a test

| | |
|---|---|
| Status | **Built, parts 1 to 3** (2026-12-26); part 4, the owner playing it, is open. Deck check: open. *The surgeon on its track* is **built** too, with its own HUD; the owner playing it is open. A test on its own in Free Play; nothing in CITY changes. |
| Depends on | `13-furnace-and-surgeon.md`, `17-breaking-buildings.md`, `19-ore-and-the-third-body.md`, `25-the-glow.md`, `26-the-cursor.md` |

The owner, 2026-12-26:

- "I also am not sire we have the city building gameplay nailed down"
- "The size of the cities is too small to do any meaningful building strategy,
  the layout is mostly fixed and the cities are unipurpose"
- "I would like the city to have some factorio elements of trying to optimize
  producing parts for the demigods to optimize how fast you can make them.
  The weapons you build to go into the demigods can be another
  differentiator"
- Of pipes: "I like the idea so far". Of the speeds below: "That sounds good
  for now".

## The question

**Is making BARRYs faster fun on its own?** One BARRY city, no rival, no
raids, no moods. If ten minutes of it makes you want to fix one more thing,
the rest gets built. If not, little is lost.

## The rules

1. **Metal runs from the furnace down your pipes.** A building must touch a
   pipe. When metal is short, whatever is nearest the furnace, along the
   pipe, gets it first.
2. **Shops turn metal into parts.** Robots carry the parts to the temple.
3. **The temple bolts them together**, and a BARRY walks out.

That's all of it: three steps, never more. The game is finding the slowest
thing and fixing it.

## The buildings

Placeholder names. All starting values.

| | Does | Costs |
|---|---|---|
| **PIPE** | Carries metal. Goes where you lay it, up to 150 m from the furnace. | 1 for 10 m |
| **HOME** | Robots: 4 a storey, as now | 8 a storey |
| **LEG SHOP** | A leg every 30 s, from 8 metal | 20 |
| **BODY SHOP** | A body every 60 s, from 24 metal | 20 |
| **WEAPON SHOP** | A weapon every 30 s, from 8 metal | 20 |
| **ORE POST** | Robots mine the ore within 25 m and drop it here. It goes home down the pipe. | 20 |
| **TEMPLE** | Already there. Bolts a BARRY together in 27 s, as now. One a city: it's the top speed. | |

A BARRY is 2 legs, a body and 4 weapons: 72 metal, what it costs now. A weapon
shop makes whichever of BARRY's own weapons the temple is shortest of;
choosing them comes later.

**Backing up.** A shop with two finished parts at its door stops until one is
taken. The temple keeps two sets of each part. So trouble shows where it is.

**Robots pick their own work**, carrying first, then mining. You never give
one a job. Four carry a leg or a weapon, or a body.

## The sums

What the rules should give, to be checked by the tests:

| Shops (leg, body, weapon) | One BARRY every | Metal a minute |
|---|---|---|
| 1, 1, 1 | 2 minutes (weapons are slowest) | 36 |
| 1, 1, 2 | 1 minute | 72 |
| 2, 2, 4 | 30 seconds | 144 |

- **Mining.** A robot walks 2.5 m/s and carries 1 metal. From a field 110 m off
  that's about 90 s a trip; to a post beside it, about 11 s. So 144 a minute
  is about 27 robots at posts. Walking it home would take over 200.
- **Carrying.** At top speed, 14 parts a minute. With the shops 40 m from the
  temple that keeps about 30 robots busy; at 80 m, 60. **So where you put
  things matters.**
- **The whole city at top speed**: 8 shops, about 4 posts and 5 homes, the
  temple. 18 buildings or so.

You start with the furnace, the temple, 16 robots in their homes and 200
metal: enough for a first pipe, one of each shop and a post.

## Placing things

Up at the surgeon, with the cursor.

*(The wheel, REMOVE and the arms have changed since: see The surgeon on its
track.)*

- **Hold Y** for the wheel: PIPE, HOME, LEG SHOP, BODY SHOP, WEAPON SHOP, ORE
  POST, REMOVE.
- **Pipe:** starts at the furnace or any pipe. A sets a corner; B stops. It
  goes over the ground as it lies.
- **A building** snaps to the side of the nearest pipe, wherever along it you
  are, clear of the ones there. A places it; it stays in hand.
- **REMOVE:** A on a building or a pipe's end gives all its metal back. Trying
  things must be free.
- **The surgeon's arms** print what they can reach. Further out, a small arm
  rides along the pipe to the job. (To be replaced: *The surgeon on its
  track*.)

There are no plots and no rings. The ground is levelled only by the furnace;
elsewhere each building levels its own spot, and one too steep won't take.

## Seeing what's wrong

No panel. The city shows it (the first of the HUD proposals, 2026-12-26):

- **A shop working** smokes and thumps, a thump a part. **Out of metal**, it's
  dark and quiet. **Full**, two parts lie at its door.
- **The BARRY on the bed** is missing what it's waiting for: no legs, no arms.
- **Parts are big.** Four robots carry a leg down the street on their backs.
- **The cursor on a building** says its name and one line: MAKING A LEG. NEEDS
  METAL. NOBODY TO CARRY IT.
- **On the screen**, two things only: the metal, and BARRY EVERY 1:12, over the
  last three.

## When BARRYs pile up

There's no war here to use them. Each new one is cheered, and with eight
standing the oldest marches off over the hills. The factory never stops for
being full.

You can step into any of them, and into the digger. Your feet break homes,
shops and pipes as they break homes now; past a break in a pipe, everything
goes dark until it's mended.

## Building it

FACTORY TEST, in Free Play's developer rows, beside CITY TEST.

1. **The rules, no pictures**: pipes, shops, carrying, posts, the temple
   (`crates/sim`). Tests lay out the three cities in *The sums* and time them.
2. **Placing**: the wheel, laying pipe, snapping, REMOVE. Plain shapes.
3. **Making it read**: the shops' looks, parts carried, smoke, the thumps, the
   lines.
4. **The owner plays it.** Nothing past here is started before that.

**It's done when:**

- The three layouts come within 15% of their times, with no player, and
  spreading the shops out makes the city slower.
- A break in a pipe stops what's past it and nothing else.
- From the start, someone who knows how can reach one a minute in 10 minutes.
- STRESS TEST and CITY draw and play as before.
- Deck check: open. Left to the owner: speed, and the question at the top.

## As built

`works.rs` (the rules), `layouts.rs` (cities laid out ready, for the tests
and the tools), `scene/works.rs` (the look). Where it differs from the above,
or adds to it:

- **Timed, with no player**: 120 s, 60 s and 30 s for the three layouts. From
  the start, a player who knows how is at one a minute from about 8 minutes.
- **What you place gets its metal before the shops do.** Without that, a city
  with busy shops never had any left to grow with.
- **Parts go in at the temple's sides**, not its gate: crews and new BARRYs
  got in each other's way there.
- **Robots at a post bring 2 ore a trip**, not 1, and some robots are kept
  back from mining to carry, fewer when metal is short.
- **Pipes don't stop robots**: they climb over. Careful feet step round a pipe.
- **The ore runs out.** At top speed the test's fields last about 17 minutes;
  then the factory stops. More ore, or richer ore, is a number to pick after
  playing.
- **To look at it**: `--factory N` (0 as it starts, 1 a shop of each, 2 top
  speed, 3 with a pipe broken, 4 to 6 with something in hand, 7 a shop being
  printed far out).

## The surgeon on its track

**Built** (2026-12-26; *As built*, below). Deck check: open. It changes this
test only; the surgeons in CITY stay where they stand. The owner, the same day:

- "How do we handle the cities extending beyond the reach of the surgeon?"
- "The surgeon moving along the pipe sounds interesting. You would need pipe
  that feeds and then track for the surgeon. If it moves slowly that would
  affect how you decide to lay out the city since it needs to move to do
  repairs"
- "You should be able to queue up jobs for the surgeon. That way we don't have
  to lean on automatic mode"
- "STAY HERE feels right"

**The question:** does a slow surgeon make you think about where things go and
what gets done first, or is it only waiting?

### The rules

1. **Pipe is where metal goes. Track is where the surgeon goes.** The furnace
   and its flame stay put. The surgeon gets down off the furnace and rolls.
2. **It works on what is within 30 m of it**, so nothing can be placed further
   than that from track, pipe included. Track not laid yet counts, if it's
   queued.
3. **It does what you queue, in your order, and nothing else.** Nothing mends
   itself, and lost storeys don't come back until you say so.

### Track

**A beam up on legs** (2026-12-27; it was rails on the ground first). The
owner: "The track looks a bit too locomotive like and not robot enough. How
about it runs on an elevated monorail". The legs are robots' legs, bent at the
knee, holding the beam in both hands.

All starting values.

| | |
|---|---|
| Costs | 3 metal for 10 m, three times what pipe does |
| Goes | up to 150 m from the furnace, as pipe does |
| Takes up | a street 6 m wide. Nothing stands under it. |
| Stands | its top 10.5 m up, by the furnace's rim. BARRY, 7.9 m, walks under. A leg about every 13 m, clear of any pipe |
| The surgeon rolls | 3 m/s; a robot walks 2.5. The furnace to 120 m out is 40 s. |
| You start with | 40 m, beside the first pipe |

- **Laid like pipe:** A sets a corner, B stops. It can end on other track, so
  it can make a loop. The surgeon takes the shortest way round.
- **It goes over pipe**, robots and demigods. It doesn't go over buildings, the
  temple or ore.
- **Only a leg breaks it.** Run into one and it's knocked out, and the beam
  breaks there. Walking carefully, you're stopped by it. A gap in the
  surgeon's way is mended on the way, as part of the job it's going to. So
  it's never stuck.
- **It lays its own**, from the end it's standing at.
- **REMOVE** takes up track the surgeon isn't on, if the rest still joins up.
  A building left with no track near it works on, but can't be mended.

### The queue

- **What goes in it:** anything placed, pipe and track with the rest;
  something broken; a fallen demigod to cut up for its metal.
- **It rolls until the first job is in reach.** Its other arms take the next
  jobs in the queue that it can also reach from there. So a good order is one
  trip, and a bad one is there and back.
- **It doesn't skip.** Short of metal, it waits at the job. It passes over a
  job only when no track goes near it any more, and that job says so.
- **It's kept while you're away**, in a mech or the digger.

| Pad | Keys | Does |
|---|---|---|
| A | Space | With something in hand, places it: last in the queue. On something broken, or a fallen demigod: the same. On a job in the queue: takes it off. |
| A (hold) | Space (hold) | Puts it first. |

- **You see it in the city:** each job has its number over it, and the track
  from the surgeon to the next one glows. And in the strip, below.
- **The cursor on the surgeon** says what it's at: ROLLING. PRINTING A LEG
  SHOP. WAITING FOR METAL. NOTHING TO DO.
- **The view never waits for it.** The cursor goes where you push it, all over
  the city. The surgeon comes in its own time.

### The strip

**Built** (2026-12-27). Deck check: open. The owner: "I think the queue for the
surgeon should be a strip of actions along the bottom of the screen so you can
see progress and also go through and edit or cancel ones".

- **A tile for each job, in order**, along the bottom: a picture of the thing,
  the number it has in the city, and a bar for how far along it is. Amber, an
  arm is at it; red, no track goes near it; a red mark, it's waiting for metal.
  A white plate on the picture means it's a repair. STAY HERE is always last.
- **It's only there when there's something in it.** With more than 14 jobs it
  moves along with the one you're on, and says how many are off each end.
- **The view goes to each job as you pick it**, so you see which it is.

With nothing in hand:

| Pad | Keys | Does |
|---|---|---|
| LB, RB, D-pad sides | F, R | Into the strip, and along it. With the cursor on a job, in at that one. |
| A | Space | Picks the job up; again, puts it down. Picked up, LB and RB move it along the line. |
| A (hold) | Space (hold) | Does it first |
| B (hold) | Tab (hold) | Cancels it. One a hold; the next is picked. |
| B | Tab | Puts it down; then back to the city |
| Left stick | WASD | Back to the city |

- **Put it somewhere else:** pick up a building nobody has begun and push the
  left stick. It's in your hand, and the bumpers change which shop it is. Put
  it down and it keeps its place in the line. Drop it (B) and it goes back
  where it was.
- **Cancelling** is taking it off, as before: what wasn't begun goes, its metal
  back; what's laid of pipe or track stays; something broken stays broken.

### STAY HERE

For when you're off stomping. On the wheel, and it snaps to the track, with a
ring on the ground 30 m out.

- **The surgeon parks there and mends what breaks inside the ring**, broken
  pipe and track first, then whatever broke first. What breaks outside it
  stays broken until you queue it.
- **There's one, and it's always last.** Queue something else and the surgeon
  goes and does it, then comes back. A on it takes it away.
- **It only mends.** It places nothing.

### What it doesn't do any more

- **The temple bolts BARRYs together itself**, in the same 27 s. One of the
  surgeon's arms does it now, so every repair would stop the factory.
- **The small arm on the pipe goes.** The surgeon comes instead.

### Something to mend

With nobody about, a slow surgeon is only a wait. So raiders come, and the
test is no longer peaceful:

- **A SKEDADDLE every 2 minutes**, the first after 4, each from another side.
  It goes for whatever is nearest: pipe, track, a shop, the surgeon.
- **One more for every two BARRYs standing**, or they'd be shot before they
  broke anything.
- **They can knock the surgeon out**, never kill it: by a leg within 9 m of it
  going. Its arms hang for 30 s,
  then it carries on where it was. Where you leave it matters.
- Still no moods, and nobody takes the city.

### Building it

1. **The rules, no pictures:** track, the surgeon rolling, the queue, STAY
   HERE, the temple on its own. With tests.
2. **The controls:** TRACK and STAY HERE on the wheel (nine slices; if they
   don't read at the Deck's size, that's sorted first), A and hold A, the
   numbers.
3. **Raiders**, and the surgeon knocked out.
4. **The look:** the surgeon off the furnace on its carriage, shorter, since
   it reaches half as far; the track; the glow.
5. **The owner plays it.**

**It's done when:**

- The three layouts still come within 15% of their times, with no raiders.
- From the start, with no raiders, someone who knows how can reach one a
  minute in 12 minutes. (It was 10; now the surgeon has to get there.)
- The same breaks are mended sooner in a city close round its track than in
  one spread out, and sooner in a good order than a bad one.
- Nothing is mended that wasn't queued or inside STAY HERE's ring.
- Whatever track is broken, the surgeon gets to its job.
- CITY and STRESS TEST draw and play as before.
- Deck check: open. Left to the owner: speed, and the question at the top.

### What's on the screen

The owner: "This is where we will have to revise the hud as the city / factory
gameplay gets fleshed out", and "Go ahead and do those so i can test out the
feel". It shows the choices you're making and nothing else. No panels.

| You're asking | Where it shows |
|---|---|
| What's slowing my BARRYs down? | The top: METAL 189, BARRY EVERY 0:34, WAITING ON LEGS (or AS FAST AS IT GOES) |
| What's the surgeon doing next? | The strip along the bottom; a number over each job; its way to the next one glows on the track |
| What just broke? | Steam and torn ends on the thing, and a red mark till it's queued. Out of view, an arrow at the screen's edge |
| What am I holding, can I afford it? | Under the cursor: green, yes; amber, not yet; red, it can't go there, and why |
| Is my city all right while I'm in a mech? | One line in the cockpit: "Pipe broken." |

- **The wheel has six:** PIPE, TRACK, HOME, SHOP, ORE POST, STAY HERE. With a
  shop in hand, the bumpers (F and R) flick between leg, body and weapon.
- **REMOVE is off the wheel.** Hold B on something with nothing in hand.
- **The line of controls** says only what the buttons do now.

### As built

- **A raider** charges the nearest thing, then creeps on round the city for 7 s
  and charges another. After two, or 75 s in the city, it goes home. It minds
  you only within 45 m. (With nobody to stop it and three charges, one broke 5
  to 10 things; without the creeping, up to 19.)
- **Pipe laid past the track's reach** stops where the reach does.
- **From the start** the first BARRY comes at about 5 minutes and one a minute
  from about 12 and a half, with no raiders.
- **The surgeon** is the one from CITY at just over half its size, on a
  carriage.
- **CITY, CITY TEST and STRESS TEST** draw the same, to the pixel.
- **The strip** (`strip.rs`, `striphud.rs`): in it, what you're on is said over
  its tile and not over the thing.

## If it's fun, next

In this order, each its own spec:

1. **A SLOWPOKE city beside it**: four legs, so it wants different shops.
2. **Choosing weapons**: what a shop makes is what your demigods carry.
3. **War**: raids that go for pipes; about 8 demigods a city instead of 3, and
   the extras sent to fight; guns and walls; shooting an arm off a rival's and
   carrying it home.
4. **CITY moves over to it**: rivals that lay out their own cities, cities
   further apart than 320 m, the rings gone.

It would change three things in `vision.md`, left alone until the owner has
played: cities laid out in rings; no refitting (it would become: you choose
in the city, never on a menu); and the surgeon standing at the middle of its
city.

## Ask the owner

1. **Laying pipe**: from above first, as here. Is digging a trench for the
   metal to run down worth trying after?
2. **Should REMOVE stay free** past the test?
3. **A weapon nobody makes** (once you choose them): does the demigod wait for
   it, or walk out without?
4. **STAY HERE after another job**: does the surgeon go back to it by itself?
   Taken as yes, until you take it away.
5. **The surgeon off its furnace**: how should it look, rolling? A shorter
   column on a carriage, to start with.
6. **The numbers in the city**, now there's a strip: keep both?
