# Controls

The pad is the primary input and the Deck's whole layout is used. Everything
here is in `crates/game/src/controls.rs` (pure, with unit tests) and
`crates/game/src/platform.rs` (SDL). Settings live in SETTINGS.

## Steam Deck

| Control | Does |
|---|---|
| Left stick | Where to walk, as the view faces: up ahead, sideways a strafe, back a backpedal, and between, a little slower off ahead. A biped's legs swing round to walk that way, the torso holding the aim; pointed back, it backpedals. SLOWPOKE keeps facing the aim and side-steps (`specs/14-aim-and-walk.md`). |
| Right stick | Turns the aim, as far round as you like and as fast for every demigod, and pitches it (57° up, 52° down); past the torso's twist it drags the legs round. Fine control near the centre, speed at the edge. Steers a guided volley. |
| Gyro | Fine aim, added to the aim, while a finger rests on the **right trackpad** (GYRO: RIGHT PAD, the default). GYRO: ALWAYS and OFF are in SETTINGS. |
| RT | Energy weapons: lasers charge while held and fire when let go; TOASTER stays on while held; bolts refire. |
| RB | Ballistic weapons, held. |
| LT | Missiles. Tap to fire a volley; hold to fly it from the nose camera; let go to detonate. |
| LB | OOPS BUTTON (the fusion cannon): hold the scan on one mech for three seconds. |
| A | Jump jets: hold to charge, let go to blast off. Steer the flight with the left stick. Knocked down: mash A to get up. |
| B | The legs round under the aim. |
| X | Next target (nearest first). |
| Y | Zoom (toggle). |
| Left stick click, L4 | Dash: a hop on the jets the way the left stick points, as the view faces; let go, straight back. Half the jets' fuel, no heat; not in the air (`specs/15-dash.md`). |
| Right stick click, R4 | Punch (PURPLE PUNCHER only: punching is its own). |
| R5 | As B, so the right thumb never leaves the stick. |
| L5, D-pad down | Full stop. |
| Start, View | Pause. |
| At home, outside your demigod | In your own city the view comes out behind it (`specs/30-outside-at-home.md`). The left stick walks it the way you look, carefully; hold L4 (or the left stick's click) to run. The right stick swings the view, Y brings it nearer. Any trigger takes you back in. D-pad right (V on the keys) goes in and out by hand. |
| View held + Y, or F3 | The debug readout: fps, draws, particles, shots; then mechs alive, the sim's and the 3D drawing's ms a frame, and triangles (for measuring battles). |

Menus: D-pad or the left stick moves, A picks, B goes back, left and right
change a value.

**Developer mode** is on by default while the game is being made (the
owner, 2026-11-29): every mech and mission is open whatever has been
cleared, and the main menu has DEVELOPER, the tools' options on the pad.
DEVELOPER lists its pages, each with how many of its switches differ from
how the game ships (AS IT SHIPS, or 2 CHANGED); A (or right) opens one, B
goes back. On a page, left and right change the picked switch, changed
values show in amber, and the bottom says what it does and when it takes:
right away, or at the next start (2026-12-04, the owner: "developer options
needs to be organized and cleaned up").

**VIEW**

- READOUT: the debug readout from the start (View + Y or F3 still toggle it).
  Right away.
- DETAIL: the models' detail (boxes, medium, full). Right away.
- CAMERA: the cockpit, or outside following your mech (outside, behind,
  in front). Right away.
- HOME VIEW: outside your demigod in your own city, or still in the cockpit
  (`specs/30-outside-at-home.md`). Right away.
- COCKPIT FACE: force what the head shows: the heat states, the faces, a
  blink, or zoomed in. Right away.
- DITHER PATTERN: the dither's pattern, BAYER 4X4 (the look) or one of six
  others to compare it against (`specs/02-look.md`). Right away.

**TESTING**

- AUTOPILOT: the mech flies itself (the demo pilot). Right away.
- TEST FOE and TEST FOE AT: an aware foe of that kind, that far in front
  of you at the start. Next start.
- SEED: a fixed seed for Free Play and battles, or a new one each time.
  Next start.

**MECHS**

- DASH: ON (the default) or OFF, the dash on the left stick's click
  (`specs/15-dash.md`). Right away.

**DIGGER** (`specs/11-digger-engine.md`)

- BALL STEER: FREE (the default) or FACING, the curled digger in its
  tunnels. Free, the stick pushes it the way it points, from the camera, as
  on open ground. Facing, as it was: up drives it on the way it faces,
  sideways leans it up a wall. Right away.
- GYRO CLIMB: ON (the default) or OFF. On, the gyro (LT) climbs walls: its
  buckets cling to anything, pushed at a wall it climbs from still, it hangs
  on with the stick let go, leans further round a tunnel, and let go of LT
  on a wall it's off up it. Off, the gyro as it was before. Right away.
- TUNNEL VIEW: AT 45 (the default, the owner's pick), ABOVE or BEHIND.
  Above, underground the camera looks down on the digger from over the
  ground, so its tunnels show against the surface and each other; deep down,
  it looks down more steeply from further off. At 45, it always looks down
  at 45° from 18 m off, in the ground if it's deep. Behind, as it was: back
  along its tunnel. Right away.
- TUNNEL SIZE: the digger's tunnels 6 M, 8 M (the default, the owner's pick)
  or 10 M across. Next start.
- GENTLE BORE: boring at speed, the digger turns and pitches no tighter than
  a ball can ride, so its tunnels come out as gentle curves; slow, it
  turns quicker, nearly on the spot from a stop. On by default (the
  owner's pick); off to bore sharply. Next start.

**GROUND** (`specs/09-ground.md`)

- GROUND: NEW (diggable, the default) or OLD (the height map, nothing
  digs). Next start.
- GROUND DETAIL: 2 M (the default) or 4 M, the diggable ground's cells.
  Next start.
- GROUND TEST: press A to measure the diggable ground (part 1); the lines
  show under the switches while it's picked and are saved as
  `~/.config/stompy-rs/ground-test.txt`. It takes a few seconds.

**CITY**

- BUILDING: AUTO (IT BUILDS ITSELF, the default) or PLACE (YOU PICK), how
  the cities' buildings come (`specs/13-furnace-and-surgeon.md`). On AUTO
  every city queues what it needs, after what you place with the wheel; on
  PLACE only what you place with the wheel (hold Y) is built. Right away.
- PRINTS: press A to look through the pages a city prints after a battle; up
  and down for what you did, left and right for its mood, A for another foe.

**DEMO** (a placeholder name, `specs/23-demo.md`), the first line of the main
menu, is one guided match through the whole game: a walk home, a fight, the
digger, a new body from the surgeon, an ember and the rival's city. What to do
next is on the screen with the buttons for it, the pad's or the keys'. For the
tools: `--tour`, `--tour-at K`.

In developer mode, FREE PLAY also has **PUNCHERS ONLY** (the owner,
2026-11-29, for testing): you and everyone else are PURPLE PUNCHERs with
every gun and the fusion cannon taken off, only the wrecking-ball fists
left. It works with the allies, enemies and WATCH settings, and skips
picking a mech.

And **DIGGER** (`specs/09-ground.md`, part 4): you play the digger, a
placeholder ball, instead of a mech. Free play as a sandbox: the enemies
are there to trip, and it never ends.

In a city (any city, yours or a rival's), walk slowly, under half your top
speed, and your demigod picks its way round the homes: its feet land clear of
their pads, it slides round one it walks into, and it breaks nothing; where
they stand too close for it, it stops. Faster, it wades through them, a
storey at a time, each one it breaks a hitch in its stride; a dash goes
through harder. Coming down on a home from the air flattens it whole. The
temple stops you (`specs/17-breaking-buildings.md`). Every weapon bites a home
where it lands: sweep along a storey's wall to drop it, or shoot through the
holes. Your side's demigods walk carefully at home until a foe is close.

And **CITY TEST** (the owner, 2026-12-06: "Lets make a new test map for
city work"): one city of yours in the middle of the map, built out (every
plot at its most storeys, the temple up), full of its robots, metal in its
furnace, and no other city. Since 2026-12-07 it is a tall city, to see one:
the middle ring at 6 storeys and two towers of 10 on the outer ring (only a
look; a city in play still stops at 3). It also has the proposed wall
at the surgeon's reach, a gate on each spoke, and a sprawl of hand-built
shacks outside it with their robots, out to 160 m: as big as a city gets
(`specs/08-buildings.md`, "The wall and the sprawl"). Inside the wall it
looks rich: homes with brass, street lamps, and two plazas with a gold
statue of your demigod (`specs/08-buildings.md`, "Inside, wealth"). Each
ring is a class with homes of its own: the keepers of the flame by the
furnace, the priests round the temple, the overseers by the wall
(`specs/08-buildings.md`, "Inside, who lives where"), each its own shape: a
works, a temple, a watch house ("Inside, the shapes"). You
start in your demigod past the sprawl's edge, facing it; ENEMIES sets how many come (0 for a quiet look round). The
wall stops you; walk in through a gate (the great one, on the temple's
spoke, takes any demigod). It comes before
CITY and DIGGER, and never ends.

And **STRESS TEST** (the owner, 2026-12-10: "i want to always have a perf
stress test scenario"): the worst case, to measure. CITY TEST's city with
every home burning and every bed full, and as many demigods as the game
holds fighting through it, topped up as they fall. You watch it with the
free camera; hold View and press Y (or F3) for the readout. It comes before
everything else on that page (`specs/04-big-battles.md`, "The stress
test").

And **FACTORY TEST** (2026-12-26, `specs/27-the-factory-city.md`): one city
of yours and no rival, to see how fast you can get it making BARRYs. It comes
before CITY TEST. Its controls are the surgeon's, below.

In developer mode the title screen and main menu also show the version and
which build it is, bottom right: the CI run's number and its commit (`0.2.0  BUILD 57
1A2B3C4`), or LOCAL for a build of your own.

**WHAT'S NEW** (developer mode; the owner, 2026-12-04: "Since the game is only
developer mode right now, commit messages with its own screen before the
title"). After an update, the game opens on the commits since the build you
last played, newest first, each with its date; the first time, the newest
ten. Up and down scroll a line, left and right a page; A or Enter (or B,
Escape) goes on to the title, and it isn't shown again until the next
update. The release builds bake in the last 40 commits that touched the game
(`STOMPY_CHANGES`, `tools/build-release.sh` and the Windows job;
`crates/game/src/changes.rs`); a build of your own has none and goes straight
to the title. `--screen changes` opens it with all of them, for screenshots.

SETTINGS, DEVELOPER MODE turns it all off. A tools run's flags always win
over these.

### Watching a battle (Free Play, VIEW: WATCH)

| Pad | Keys and mouse | |
|---|---|---|
| Left stick | W A S D | Fly. |
| Right stick, or the gyro | The mouse | Look. |
| A | Space | Rise. |
| B | C | Sink. |
| RT held | Left button held | Fly four times as fast. |
| X | R | Jump to the fighting: behind your side, looking at theirs. |
| Start, View | Esc | Pause. |

Your own mech is parked off the field and nobody targets it; the battle ends
when either side is gone.

### The digger (Free Play, DIGGER: ON)

Third person. Your mech is parked off the field and nobody targets it. The
digger starts standing: it walks on its feet, slow and sure-footed, and curls
up into a ball to roll, dig and ride its tunnels.

| Pad | Keys and mouse | On the surface | Underground |
|---|---|---|---|
| X | R | Curl up into a ball, or stand up (rolling fast, it brakes first, then stands). Standing, it walks; curled, it rolls. Curling from standing it leaps, the way the left stick points (or the way it faces), about 7 m, and lands rolling. | |
| LT held | F, or the middle button | The gyro: it curls and spins up the wheel in its middle (the SPIN bar, full in 0.8 s). Still, it braces and spins in place (the left stick aims it); moving, it rolls on as a wheel, upright (a free ball rolls any way, and knocked hard bounces and tumbles; on the gyro it doesn't), leaning into curves, glancing off tunnel walls without losing speed, steering stiffer, and it climbs walls (DEVELOPER's GYRO CLIMB, on by default): its buckets hold it to anything, overhangs and a tunnel's roof too. Pushed at a wall (within 3 m, even from still) it rolls up it; the stick let go, it hangs there. Leaning in a tunnel takes it up round toward the roof. Held on the move, it builds speed, about 13 km/h a second, past its usual top to 212 km/h in a tunnel (less in the open: about 11 km/h a second, to 138); past its top, the hands buzz harder, the view shudders, streaks rush past and the ball smears. Let go and the spin dumps: from still a launch up to 108 km/h, moving a burst of 50 km/h more on top, in a tube off along it at once, hanging on a wall off up it, in the air held till it lands and then off it goes. A blip does nothing. | |
| RT held | Left button held | The buckets out: digging engaged (it curls up if it's standing). Pushing into a wall or bank, it bores into it at the right stick's angle; the right stick tilted down digs it in where it is. | Bores the way it faces, at the right stick's angle. Let go and the buckets go in: it gets on its tunnel's path and rides it (below). Pressed again in a tunnel, it bores on from where it is. |
| Left stick | W A S D | Points where to go, relative to the camera: it turns that way and goes (pulled back, it turns round and comes toward the camera; rolling fast, it brakes first). Standing, it walks and stops where it's let go, even on a slope. Curled, it's a ball: pushed the way the stick points, it rolls any way at all, faster downhill, and slows when let go; turning is pushing against the way it's going, so at speed it swings round wide. On the gyro it's a wheel instead: it turns to face where the stick points and grips across its way. Curled and held into a wall, it climbs it (at the angle it's held), over the top, and drops off when let go. | Boring: up pushes; sideways steers and creeps it on as it turns (slow, it turns quicker: stopped in a tunnel, buckets out, pushed toward a branch, it comes round in about a second and a half and bores off). Rolling in a tunnel (freely, against its walls: there's no track): as on open ground, pushed the way the stick points, from the camera, which looks along the tunnel (not the way the ball rocks across it) and round the bends ahead: up rolls it on, back slows it and rolls it back toward the camera (let go rolling back, the camera comes round behind it), sideways leans it up that side of the wall and holds it there (leaning into a bend's outside wall carves it and gains speed), and let go it swings back down. Held on round a bend, it rides up the outside wall as far as the bend throws it, and back down after; let go, it swings up and settles. On the gyro, leaning takes it further round, toward the roof. Where tunnels meet, the camera keeps to the one it was on. (DEVELOPER's BALL STEER: FACING, as it was: up drives it on the way it faces, sideways is the line it rides, full over about 70°, held back it brakes and stays facing on, stopped, let go and pulled back again, it turns round.) At a fork, the line it rides picks the way on: up a side wall, that side's branch; in the middle, the straightest; hopped at speed, a branch rising out of the roof. A fork coming is told with a chime and a tick in the hands, FORK and its distance on the screen with an arrow the way it would take, and the view looking a little that way. A tunnel's mouth funnels it in when it rolls at it. |
| Right stick up and down, or the gyro | The mouse up and down, or Up and Down | With the buckets out, tilted down, dig in at that angle. | Boring: the digging angle, up or down, as steep as 66° at full tilt; centred, level, so it holds its depth. Dug up through the surface, it comes out. |
| A | Space | Hop, off whatever it's on (standing, a jump; it lands on its feet; on a wall, away from it). | Boring: burst straight up and out, from any depth. In a tunnel: hop. |
| B | C | With the buckets out, dive in: steeply, down under a roof, then at the right stick's angle. | |
| (rolling into a demigod) | | Curled and fast, a ram: over 36 km/h an enemy is shoved and staggered, over 86 km/h knocked down. It bounces off, dazed a moment. Slower, it just stops. | |
| R4, L4, right stick click | E, Shift | Scoop: a bite ahead and down, or straight down standing still. Pressed in rhythm they chain, bigger each time, up to four. | |
| Right stick sideways, or the gyro | The mouse sideways | Swing the camera round; it stays there a moment, then lazily follows the way it's going (not when it's coming back toward it). | Underground and in a tube it looks down from above and behind, through the ground (but steered as the camera faces there, spinning the gyro up or standing, it stays put as it does on the surface). |

Ore lies in the ground in chunks. The arrow and the pings lead to the nearest
one you haven't found, and close by its shape shows through the ground. It
can't be bored: dig round it. Once enough of it is bare it chimes, and your
robots come for it, more of them the more you clear
(`specs/19-ore-and-the-third-body.md`).

A pit or a caved-in tunnel under a demigod knocks it down.

### Up at a city's surgeon (Free Play, CITY: ON)

`specs/13-furnace-and-surgeon.md`. You start up at your first city's
surgeon. (The crane and its hook are gone: the owner, 2026-12-03.)

| Pad | Keys | Does |
|---|---|---|
| Left stick | WASD | The cursor, a ring on the ground, as the view faces (`specs/26-the-cursor.md`). It snaps to a demigod or the digger near it, and stays on it. With something in hand, it snaps to the plots. |
| Right stick | Arrows | Turn the view round the cursor; zoom in and out. |
| Y (hold) | E (hold) | The wheel (`specs/16-city-menus.md`): the left stick (the mouse, WASD or the arrows) points at a slice, HOME, TEMPLE, STEP IN (ORDERS and EMBER dim); let go and it's in hand, or STEP IN steps into the body the cursor is on, or the nearest, a demigod or the digger. The view and the cursor stay put while it's open. |
| A | Space | With something in hand, place it at the cursor: on the nearest free plot, or a storey on the nearest home with room. It stays in hand. |
| B | Tab | With something in hand, drop it. Otherwise, over to your next city's surgeon. |
| X (hold) | R (hold) | The city, all of it: the furnace, what's being made, the robots by job; and what every building is doing, over it. |
| D-pad up | Q | Step into the body the cursor is on, or the nearest, a demigod or the digger. |

The city, small, is always on, top left: its metal, its robots, what's being
made or stuck. A building that's stuck says why, over it, always. The city
sits on the right third of the view; the left two thirds are for the menus.

**In FACTORY TEST** the wheel has PIPE, TRACK, HOME, SHOP, ORE POST and STAY
HERE (docs/specs/27-the-factory-city.md). The surgeon does what you queue, in
your order.

| Pad | Keys | Does |
|---|---|---|
| A | Space | With something in hand, places it, last in the queue (PIPE and TRACK: starts it, then sets a corner). With nothing in hand: queues something broken or a fallen demigod; takes a job off the queue; takes STAY HERE away |
| A (hold) | Space (hold) | Puts that job first |
| B | Tab | Stops pipe or track, then puts down what's in hand |
| B (hold) | Tab (hold) | With nothing in hand: takes away what the cursor is on, for all its metal |
| LB, RB, D-pad sides | F, R | With a shop in hand: leg, body or weapon. With nothing in hand: into the strip of jobs along the bottom, and along it |

In the strip:

| Pad | Keys | Does |
|---|---|---|
| A | Space | Picks the job up, for LB and RB to move along the line; again, puts it down |
| A (hold) | Space (hold) | Does it first |
| B (hold) | Tab (hold) | Cancels it |
| B | Tab | Puts it down, then back to the city |
| Left stick | WASD | Back to the city. With a building picked up that nobody has begun: takes it there, to put somewhere else |

**Embers and raids** (`specs/21-raids.md`) need no buttons. In a demigod,
stand still by your own furnace and you take an ember. Stand by a rival's with
no defender near and you stamp its flame out, then light yours.

In a demigod's cockpit, or in the digger, **D-pad up** (Q) goes back up to the
nearest of your surgeons. In the digger the rest is as in DIGGER (*The digger*,
above).

### In the Hall of Legends (main menu)

You're a tiny robot (`specs/29-legends.md`).

| Control | Does |
|---|---|
| Left stick, right stick | Walk, look round. Keys: W A S D and the mouse. |
| A, Enter | Look closer at the one with the lit edge: it prints again. Again: all at once, or from the top. |
| Left, right | Another legend of the same place, up close. |
| X | Hang that one on the wall instead. |
| Y, E | Cheer. The others cheer back. |
| B, Escape | Back; from the hall, out to the menu. |

### Aim and walk

The owner (2026-12-03): "The range of motion is too restricted, we should
probably move to a traditional fps control scheme where the left stick is
walking direction, right sick is turning and aiming", and then "I think
titanfall is the feel im aiming for", and of side-stepping, "wouldn't mechs
that were able to, twist their legs instead". So the right stick turns the
aim, the same speed for all, and the left walks it any way, a biped's legs
swinging round to walk there under a torso holding the aim; the weight is in
the steps, not slow turning (`specs/14-aim-and-walk.md`). Let go of the left
stick and it stops. The old sticks (the left stick turning the legs and
working the throttle, the right twisting the torso over them) were removed
on 2026-12-04, the owner's call, as were the old smooth drive, the ball as it
was, and the tunnel push.

### The gyro

SDL reads the Deck's gyro directly (rad/s on three axes). Held flat, the
vertical axis turns the aim and the sideways axis pitches it. It is on only
while a finger rests on the right trackpad, which SDL also reports, so the
Deck can be set down or shifted in the hands without the aim wandering. If
Steam Input is set to turn the gyro into mouse motion instead (see
[deck-setup.md](deck-setup.md)), that works too: mouse motion is fine aim.

## Keyboard and mouse (a PC, second)

| Key | Does |
|---|---|
| W, A, S, D | Walk ahead, strafe left, backpedal, strafe right, as the view faces. |
| Mouse | Turn and aim, and pitch (relative mouse, captured while playing). |
| Left button | Energy. Right button: ballistic. Middle button or F: missiles. G: OOPS BUTTON. |
| Space | Jump jets (hold, let go). Knocked down: mash Space to get up. |
| Shift, mouse button 5 | Dash, the way W A S D point (none held: back). |
| E, mouse button 4 | Punch (PURPLE PUNCHER only). |
| C | The legs under the aim. R: next target. Z: zoom. X: full stop. |
| Escape | Pause; back in menus. Enter: pick. |
