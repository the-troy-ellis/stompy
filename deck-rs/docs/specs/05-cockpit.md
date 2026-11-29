# The cockpit: the demigod's head, from inside

| | |
|---|---|
| Status | BARRY's built (2026-11-28); PURPLE PUNCHER's, SKEDADDLE's, SLOWPOKE's, LONG LARRY's and BIG TROUBLE's built (2026-11-29): all six, from the mockups' window shapes. **Deck check: open.** |
| Milestone | P3, the demigods' look and feel (`../parity.md`) |
| Depends on | `../world.md` (robots: there is no pilot), `02-look.md`, `03-anim.md` |

## Summary

The owner (2026-11-28): the cockpits need to be 3D, unique, with personality.
In this world there is no pilot (`world.md`): you see through the demigod's
own eye, so the cockpit is its **head, from inside**. Each demigod's is its
own; the mockups (window shapes for all six) came first.

## Design

- **Built in the view's own space** (`crates/game/src/cockpit.rs`): x to
  the left, y up, z ahead, in metres from the eye, a right-handed frame so
  faces keep their winding. Drawn with the camera after everything else, so
  every kick, bob, shake and lurch moves it with you; lit by the world's
  light in dithered steps like any machine; no fog.
- **No instruments.** The owner (2026-11-28): the first try's dials and
  lamps were a pilot's, and there is no pilot. The head shows its state
  through its own workings (the green HUD is already the robot's readout):
- **BARRY**: a big rounded-square eye (a superellipse 0.95 by 0.57 at a
  metre, nearly the whole screen: the owner, 2026-11-28, found the first
  oval made the battle hard to see) with a lip, a raised faceted ring and
  rivets, the panel round it dished in toward the eye past the screen's
  edge.
- **The iris**: a six-blade aperture just behind the ring, in place of
  eyelids. The owner (2026-11-28): the giant eye means every demigod is a
  cyclops, and the eye can be expressive; then "a full 6 blade aperture
  that can move blades semi independently to allow for expression". Each
  blade is a steel plate with a rolled edge, a rib and the pin it turns
  on, tipped a little in depth along its length so the six overlap each
  other round the circle, each over the next, as an iris's do. Each blade
  has its own pair of springs: how far in (its edge's distance from the
  middle, in proportion to the oval) and how far turned; their stiffnesses
  differ a little, so the blades ripple rather than move as one, and they
  slide along their edges as they close. The opening is what the six
  edges leave: a hexagon, always convex (so there is no V or arch; the
  faces are shapes). The face, by priority:

  The owner (2026-11-28): the faces are subtle, except for pain and being
  close to destroyed. By priority:

  | Face | Iris | When |
  |---|---|---|
  | Pain (strong) | clamps in hard for 0.4 s | a big hit (4% of the whole machine in a frame) |
  | Close to destroyed (strong) | the top blade pulls back and the upper pair close in, a peak that grows as the torso goes, every blade trembling on its own beat | the torso under 35%, starting gently and full at 5% |
  | Pleased (subtle) | the bottom blades rise a little | 0.5 to 3.5 s after the player's kill: the joke after the fact |
  | Glare (subtle) | the top comes down a little, the upper pair a touch toward level | firing in the last 1.2 s, or zoomed in |
  | Locked (subtle) | the whole iris tightens a touch, focusing | a target locked |
  | Sleepy (subtle) | the top droops a little | nothing touched for 8 s |
  | Relaxed | open, the blades all but out of sight | otherwise |

  The subtle faces keep every blade within a fifth of rest (test). Over
  every face the heat squints the eye as it climbs past 55 (the top and
  bottom blades most); shut down (or dead), the iris twists shut. A small
  hit flinches every blade in a little. Hurt below half, one blade sticks:
  it lags and twitches. **No face covers the middle of the view**: every
  edge stays 0.24 clear of it however hot (test).
- **The blink** (the owner liked the blink, and asked for it more like an
  aperture): every 2.5 to 6.5 s the iris twists shut to a point in 0.05 s,
  each blade a hundredth of a second after the last, holds a moment, and
  opens over 0.1 s.
- **Heat coils**: a row of fins across the bottom of the eye: cold steel,
  then dull red, orange, and near white at shutdown, flickering when
  critical, with puffs of steam rising and thinning out. Shut down, they
  cool to a dull red.
- **Jet capacitors**: two small cages of thin bars standing either side of
  the coils at the bottom of the eye, clear of the HUD, each filling with a column of light as the jets
  recharge, humming bright when ready, dark when off.
- **Cracks** spread across the eye in three stages as the torso drops below
  three quarters, a half and a quarter.
- **The maintenance tag** the tiny robots tied on, in BARRY's accent, on
  six links of chain from a hook at the top of the eye, outside the iris,
  so it closes over the tag (which never swings in far enough to touch
  it). It swings on two
  springs, pushed by the head's jolts (sideways, fore and aft), by its turns
  and tips (the head rotates under the hook), and a little by each
  footfall's drop.
- The cockpit's own guns (bug 2's fix) reach in from behind the frame at
  the sides of the view, each barrel aimed down the crosshair's line so
  they meet where your shots go, and fire from their tips. Only the guns
  (or fists) are drawn from inside, and they hang from the head, not the
  torso, so they stay put against the frame while the head bobs; their
  back ends are always behind the frame (the owner, 2026-11-28: the arms
  floated, attached to nothing).
- The green HUD stays on top of it all.

## PURPLE PUNCHER's head

Built 2026-11-29 (the owner: "keep them big, start with purple puncher").
The same workings as BARRY's (the coils, the capacitors, the cracks, the
jolt, the moods and the cues that pick them), round its own eye:

- **A wide slit**: as wide as BARRY's porthole, its corners nearly square,
  about as much of the battle showing (`PUNCHER_WIN`).
- **A heavy brow for an eyelid**, in two halves that meet over the middle
  at a purple knot, each a slab of steel with a rolled edge and a stripe of
  the purple, and a cheek plate that comes up from below. At rest the brow
  hangs a little over the slit: it is never quite unbothered. Its faces:
  a scowl (the middle comes down) when fighting, a narrowing on a lock, smug
  (the middle lifts, the cheeks push up) after a kill, a droop when idle;
  all subtle. Pain slams the brow down and brings the cheek up to meet it;
  close to destroyed, the middle goes up and the sides come right down,
  trembling. Hot, it squints; shut down, the brow slams over the cheek. A
  blink is a brow slam. Hurt, the right half's side sticks and drops in
  twitches. The middle never comes past the crosshair (test).
- **Its fists in the bottom corners** of the slit, held out ahead, wrists
  toward the eye, knuckles up: looking out over your own fists. A punch
  launches the one on that side; it comes back on its chain.
- **A punching bag** the tiny robots hung for it, outside the eye in the
  top corner: red leather, steel bands, three links. It swings away from
  the fist on every punch, and with every turn, jolt and footfall.
- The head is lit by the sun like everything else, so it goes dark when
  the mech faces away from it.

## SKEDADDLE's head

Built 2026-11-29 (the owner: "lets do skedaddle next"). Matches its outside,
a glass dome with a strut over the top:

- **A bubble canopy**: round and big (`SKED_WIN`), the corners of the view
  showing the frame. The canopy's strut comes down the top middle and stops
  well above the crosshair.
- **Jittery lamps** on the strut's tip, three amber lamps each on its own
  stutter. How jumpy they are follows the mood (`nerves`): a slow blink
  dozing, a flicker at rest, a frantic patter fighting, in pain or close
  to destroyed, more when hot. Dark when shut down.
- **Side shutters for its faces**, quick and a little springy, each edge
  set at the top and the bottom. Beady when fighting (narrowed at the top),
  a grin after a kill (narrowed at the bottom), a narrowing on a lock;
  subtle. Pain shuts them in hard to a tall slit; close to destroyed the
  bottoms come right in, a peak, trembling. Hot, they squint; shut down,
  they close. Hurt, the right one's foot sticks and jerks. The middle never
  comes past the crosshair (test).
- **A third eyelid** for the blink: a pale see-through film (dithered) that
  flicks across from the left and back, as a bird's does. Dozing, it creeps
  a third of the way in and drifts.
- **A brass bell** the tiny robots hung outside, top right, that jangles
  about with its bobbing walk.

## SLOWPOKE's head

Built 2026-11-29 (the owner: "go ahead"). Matches its turret, whose eye is a
wide visor between two pillars:

- **A wide visor** (`SLOW_WIN`), square-cornered, between two heavy pillars
  with stripes of the accent and black down their inner edges, like a
  loading dock. The guns peek out from behind them.
- **Roller shutters** over the top, in two halves side by side, slats with a
  striped bottom bar, and a **blast plate** up from below. They move slowly
  (heavy springs): it has seen it all. Half-lidded when fighting, a little
  lower on a lock, one shutter up and the other down after a kill (a raised
  eyebrow), a droop when dozing; subtle. Pain slams everything in; close to
  destroyed the shutters go up wide and the blast plate comes up high,
  braced. Hot, they squint; shut down, they roll right down onto the plate.
  Hurt, the right roller catches and drops in jerks. Never over the
  crosshair (test).
- **Its blink is a slow roll**: both shutters come down to the plate and go
  back up, four times as long as BARRY's blink.
- **A pendulum** outside, a plumb bob in the accent on a long rod: it
  swings slowly and keeps going.

## LONG LARRY's head

Built 2026-11-29 (the owner: "do long larry next"). Its outside's eye is a
tall narrow visor; from inside it is:

- **An arch** (`LARRY_WIN`): square-cornered below, round above, widened
  so the battle shows (a `top` squareness for the upper half of a window).
- **Leaves that focus**, three from each side, telescoping like a camera's
  shutter, the innermost in front with a stripe of the accent; and a **hood**
  down from the arch. On a lock the leaves come in, focusing; fighting, one
  side narrows (a squint down the sights); content after a kill, the hood
  comes down a little; dozing, more. Close to destroyed they close in to a
  narrow slot and tremble; pain clamps everything. Its blink is a shutter's
  click: every leaf snaps to the middle and back. Hurt, the right leaves'
  track catches and they jerk. Never over the crosshair (test).
- **The scope**: zoomed in, a scope drops in front of the eye on its
  bracket with a bounce (a ring with ticks in the accent, the view outside
  it dithered dark), and lifts away when you zoom out.
- **A pennant** outside on a thread, to read the wind by.
- `--cockpit-pose 13` starts zoomed in, for the scope's mockup.

## BIG TROUBLE's head

Built 2026-11-29 (the owner: "do big trouble now"). Its outside's eye is a
small porthole squinting under a heavy cocked lid, on a body patched all
over; from inside, kept big:

- **A big round porthole** (`TROUBLE_WIN`), patched: plates of bare steel,
  rust and dark steel welded round it, one welded over the glass at the top
  right, an old crack taped over in the accent at the bottom left, big hex
  bolts round the ring, one gone (just its hole).
- **One heavy lid, cocked**: even at rest it hangs at a slant, rude. A sneer
  when fighting (lower, more cocked), a little lower on a lock, level and
  high after a kill with the lower lid pushing up (smug), a droop when
  dozing; subtle. Close to destroyed it flies up and cocks hard the other
  way, the lower lid high; pain slams it down level onto the lower lid.
  Hot, it squints; shut down, it drops shut. Its blink drops the lid onto
  the lower lid, levelling as it falls. Hurt, the hinge catches: it sags at
  a slant and jerks. Never over the crosshair (test).
- **Loose bolts** (the three on the glass patch, one on the ring) rattle with
  every jolt: footfalls, shots, hits, a wrecking ball; then settle.
- **A wrench** the tiny robots left tied on outside, swinging.

## Props

Robot things, not a pilot's: BARRY's tag, PURPLE PUNCHER's punching bag,
SKEDADDLE's bell, SLOWPOKE's pendulum, LONG LARRY's pennant, BIG TROUBLE's
wrench. None makes a sound yet.

## Acceptance criteria

1. The iris rests open, squints when hot and shuts when off; the faces
   make their shapes, symmetric, and go by priority; no face covers the
   crosshair, however hot; a blink snaps shut, holds and opens; the coils run from cold steel
   through red and orange to near white. PURPLE PUNCHER's brow rests a
   little down, scowls subtly and clamps plainly, squints when hot, slams
   shut when off, and never covers the crosshair. SKEDADDLE's shutters make
   their faces, subtle and symmetric, close when off and never cover the
   crosshair; its lamps jitter more the more nervous it is. SLOWPOKE's
   shutters are subtle, raise an eyebrow after a kill, roll shut when off,
   never cover the crosshair, and blink slowly. LONG LARRY's leaves focus on
   a lock, narrow one side to aim, shut when off and never cover the
   crosshair; the scope's ring fits the zoomed view; the arch is round above
   and square below. BIG TROUBLE's lid is cocked at rest, sneers, drops shut
   when off and never covers the crosshair (tests: `cockpit::tests`).
2. Screenshots of the states (`--cockpit-pose 0` to `4`: cool, hot,
   critical, shut down, hurt) and the faces (`5` glare, `6` nearly destroyed, `7`
   pleased, `8` sleepy, `9` pain, `10` locked; `11` and `12` a blink
   half and nearly shut; `13` zoomed in, LONG LARRY's scope), and a clip in
   the PR.
3. On the Deck: it feels like being inside BARRY (and inside PURPLE
   PUNCHER, SKEDADDLE, SLOWPOKE, LONG LARRY and BIG TROUBLE), the view is not cramped, and the face reads without getting in
   the way. **Deck check: open.**
