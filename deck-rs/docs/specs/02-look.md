# The look: dither, ramps, more faces

| | |
|---|---|
| Status | part 1 built (2026-11-27): the dither and the ramps. Part 2 (more faces) next. **Deck check: open.** A second look to compare with it, painted things drawn from a palette, is specified in `24-palette-look.md`. |
| Milestone | P2, the engine (`../parity.md`) |
| Depends on | the browser version's `specs/14-look-and-performance.md` for what it kept and dropped |

## Summary

The owner, after mockups (2026-11-27): dithering is the style, more faces on
the assets but still flat-shaded, and palettes that look unlike each other.

## Design

### Part 1: the dither and the ramps (built)

- Every place has a **ramp** of nine colours for each time of day (native,
  night, dawn), dark to light, in `crates/game/src/look.rs`. The desert runs
  indigo to peach through magenta and orange; the glacier navy, teal and
  white; the volcanic plain black, blood and lava; the forest deep green up
  into grey mist.
- **The ground, the sky and the fog** are shaded as before (one light, the
  sky's gradient, the fog's curve) and their brightness then lands on the
  ramp between two neighbouring colours, picked by the 4x4 ordered dither.
  So a shadow or the distance walks the ramp's hues, not just darker or
  greyer.
- The **tone range** that spreads a place over its ramp comes from its own
  light: from the shadow on the darkest rock (or the zenith) to the lit top
  of the highest ground (or the horizon). A gamma per ramp lifts dark places.
- **Mechs and effects** keep their own colours: a chassis is still told by its
  paint. Their light comes in fifths, dithered between steps. The fog tints
  them in eighths, dithered between steps, toward its own ramp colour. (It was
  dots of the bare fog colour, which on dark buildings read as little lights:
  bug 18, 2026-12-26.)
- **A dusk-to-night mission** blends its two ramps along the same clock as
  its light.
- **The dither's cell** is DITHER in SETTINGS: OFF (smooth, the old look, for
  comparing), FINE (1 px), CHUNKY (2 px, the default), CHUNKIER (3 px).
  Polygon edges stay at the screen's full resolution. `--dither N` sets it
  for a tools run.
- **The dither's pattern** is the 4x4 ordered (Bayer) one. Others to compare
  it against (the owner asked, 2026-12-01; not a decision): DITHER PATTERN in
  DEVELOPER steps through BAYER 2X2, BAYER 8X8, DOTS (a halftone), LINES
  (diagonal hatching), BLUE NOISE (void and cluster, no grid) and WHITE NOISE
  (a new pattern every frame). The tables are in `crates/game/src/dither.rs`,
  read by the shader from one uniform. `--pattern N` sets it for a tools run,
  and `--dither-look` frames a scene with everything the dither touches: the
  sky, the ground, the fog, demigods from 25 m out to 420 m, tiny robots, a
  crater and a row of smoke puffs each further through dissolving. Error
  diffusion (Floyd-Steinberg, Atkinson) is left out: each pixel depends on the
  ones before it, which a shader can't do, and it crawls when anything moves.
- **HUD text** has a dark drop shadow, so the green reads on any ramp.

### Effects as lumps (prototype, built)

Smoke, dust, flame and debris were cubes, slabs and tetrahedra. Now they are
lumps (`Builder::lump`): an icosahedron, split, each corner pushed in or out
a little, stretched per kind. Smoke is a round lump that swells as it rises;
dust the same squashed flat; flame a tall jagged tongue; debris a craggy
rock. A smoke or dust puff dissolves pixel by pixel through the dither (an
instance carries how much of it is still drawn), instead of shrinking.
First pass: the smoke still reads a little like boulders.

### Part 2: more faces (BARRY built at two levels, the owner picks)

The boxes were about 700 triangles a mech. `models.rs` builds BARRY on the
same joints (every pivot, the legs' lengths and the gun's muzzle where the
sim expects them) from bevelled boxes (`Builder::bbox`, 44 faces), rods
between two points (`Builder::rod`), pistons, drums, vents and lumps.
Counted for a whole mech, both legs and arms (test: `models::tests`):

- **Level 1, about 4,300:** bevelled armour, chest plates, round knee and
  shoulder drums, pistons behind the thighs and shins, three clawed toes and
  a heel spur, a domed cockpit with a framed canopy, hollow missile tubes, a
  ringed gun barrel with a muzzle, an antenna. Round things have 8 sides.
- **Level 2, about 9,200:** all that with 16 sides, plus vents, bolts on
  the thighs, rails on the pods, exhausts, side plates, claw tips, an
  antenna light and a coolant line on the gun.

`--detail N` (0 the boxes, 1, 2) picks for a tools run. **The owner picked
level 2** (2026-11-27), the default.

**BARRY's head matches its eye** (2026-11-29; the owner: BARRY has the
aperture eye, and its head didn't match). The old domed cockpit with a glass
canopy slit is gone: the head is a helm with BARRY's one eye on its face, as
it is from inside (`cockpit.rs`): a wide rounded-square window (the
cockpit's proportions) in a faceted, riveted ring, a six-blade iris in light
steel round a hexagonal opening onto a dark lens, a brow over it, the heat
coils' fins under it with a teal jet capacitor either side, and the tiny
robots' maintenance tag hanging off the brow in BARRY's accent. The antenna
moved up onto the helm. About 10,500 triangles at level 2.

**A glow behind the iris** (2026-11-29; the owner: "what about a glow behind
the iris?"). A glowing disc between the lens and the blades, so it shows as
a hexagon of light (`scene::eye_glow`): pale cool teal at rest, through
orange to red as the heat climbs (as the coils do inside), breathing slowly
and a little faster as it heats, flickering while staggered or down, dark
when shut down, dying or dead. Drawn per mech with the full model, not the
far boxes.

**BIG TROUBLE** (2026-11-29, `models::trouble`; the last of the six): small
and rude, a scrapper. A squat barrel of a body hunched forward and covered
in mismatched riveted patches (bare steel, faded paint, a darker plate, a
rusty one) from old fights, as the cockpit mockup had it; a small cramped
eye, a porthole squinting under a heavy lid; a mohawk of a fin crest in its
orange; a jaw of a chin guard; the RATATAT a stubby gatling in the chest;
two jet nozzles on its back; short chunky bird legs with an orange coil
spring down each shin, on big stubby three-toed feet; short arms with
stubby quad-barrel blasters; a bent aerial with a pennant. Level 1 about
4,500 triangles, level 2 about 7,300.

**Every chassis now has its detailed model**; the boxes stay for far away
(past 120 m) and DETAIL 0.

**LONG LARRY** (2026-11-29, `models::larry`; the owner: "lets do long larry
next"): a sniper on stilts, a heron with a rail gun. Long slender legs
with long pistons behind the forward knees, slim three-toed feet with a
spur; a narrow torso with a keel, and a prow of a head whose eye is a tall
narrow visor under a brow (as the cockpit mockup had it); the LIL ZAPPER
under the chin; a rangefinder mast on the shoulder with the scope's head in
its blue; long rail guns on slim arms, a capacitor bank behind the shoulder,
twin rails with blue coil rings out to a muzzle block where the sim fires
from. Level 1 about 4,400 triangles, level 2 about 6,800.

**SLOWPOKE** (2026-11-29, `models::slowpoke`; the owner: "lets work on
slowpoke now"): a siege tortoise. A low plated carapace with a sloped
glacis, side skirts and a row of lapped shell plates, big hip drums at the
four corners, an engine block with twin stacks behind; four arched,
armoured legs (knee drums, plated shins, pistons under each knee and ankle)
on broad elephant pads with claw ridges; a squat turret on a ring, its eye a
wide visor between two heavy pillars under a brow (as the cockpit mockup
had it); the ANGRY BEES box on the turret's back; the guns in sponsons
either side, long barrels with muzzle brakes; a short whip antenna. No
toes. Level 1 about 5,000 triangles, level 2 about 9,700.

**SKEDADDLE** (2026-11-28, `models::skedaddle`): a lean sprinter on bird
legs. A forward-leaning hull, a glass canopy dome with a frame over it,
gulping side intakes, raked cooling fins; a counterweight behind the
pelvis (it had a raptor's tail; the owner: too much); thick armoured thighs over slim open-frame shins; long
three-toed claws, splayed wide, and a spur behind; slim strut arms with the
LIL ZAPPERs (a lens at the muzzle); two ears in a V. Level 1 about 4,300
triangles, level 2 about 8,400 (a little under BARRY).

**PURPLE PUNCHER** (2026-11-28, `models::puncher`): a heavyweight, wider
than tall. A barrel chest with pectoral plates, shoulders like fridges
capped in its purple, a low flat head with an eye slit under a brow, a belt
with a big purple buckle, exhaust stacks behind; the BIG BOOMER low in the
chest and the FIRECRACKERS on the right shoulder; thick legs on broad flat
feet with three stubby toes; short thick arms with elbow pistons; and two
big purple fists bigger than the arms, a row of knuckles across the front,
four fingers curled down it, the thumb tucked under; then, the owner
asking for wrecking balls on chains, two big purple wrecking balls with
knuckle studs across the face, a bolted steel band and a shackle, docked in
a socket at each wrist. Out on its chain, the ball faces the way it flies
and the links (alternately fat and thin) run back to the wrist. No arm
guns, no antenna. Level 1 about 4,900 triangles, level 2 about 9,700.

Then the other three, and the ground's faces come with
the voxel ground (P2).

### Paint shows the side (built)

The owner (2026-11-28): chassis colours indicate teams. A mech's paint is its
side's, `look::TEAM_PAINT`: yours slate blue, theirs mustard yellow; a
chassis is told by its shape, and its trim (BARRY's pods, PURPLE PUNCHER's
fists) keeps its accent. Wrecks and debris keep their side's paint. Each
chassis's models are built once a side. Rust red was tried for theirs
first: it sank into the red and orange ground of the desert and the
volcanic plain. Blue and yellow stand off all four ramps and stay apart for
the common colour blindnesses. PURPLE PUNCHER keeps purple fists and
accents over its side's paint (the owner, 2026-11-28). Open: BARRY's,
SLOWPOKE's and BIG TROUBLE's accents are yellows and oranges near their
side's mustard, and LONG LARRY's is a blue near yours.

### Sprites (agreed in principle, not built)

The owner (2026-11-27) is open to sprites where they earn it, used
judiciously. Candidates: weather (to be talked through with a weather
engine), explosion fireballs and muzzle flashes, the sky (sun, moon,
stars). Not on mechs, the ground or anything walked round. Sprites would be
cut out (no blending), drawn in the place's ramp. Building them needs the
"no textures" rule narrowed, which is the owner's call when it comes up.

## Kept, changed, asked

- **Kept:** one shader, no textures, no blending; the HUD's green; each
  chassis's paint.
- **Changed:** the browser version's PIXELS setting (a 240-line render) is
  not ported; edges stay sharp and the dither carries the retro look.
- **Asked, and answered:** the direction (yes); the dither's size (chunky by
  default, a setting); mechs on the place's ramp or their own paint (their
  own, for now).
- **Open:** the ramps themselves are first drafts. The owner tunes them on
  the Deck; a ramp is nine hex colours in `look.rs`.

## Acceptance criteria

1. Every ramp runs dark to light (test: `look::tests`).
2. Every place at every time of day spreads over a real tone range (test).
3. Screenshots of the four places at dusk, before and after, in the PR.
4. On the Deck: 60 held in Free Play with eight foes, DITHER on CHUNKY.
   **Deck check: open.**

## The demigods' pupils

The owner (2026-11-30): "I want the mechs to have the teal pupil that barry
has, its going to be the signature look, but the style can differ from mech
to mech", and "some might have more than one pupil if it works with the
design". So every demigod's eye has a glowing teal pupil, in its own style
(`models::pupils`):

| Demigod | Pupils |
|---|---|
| BARRY | One: a hexagon of light behind his iris (the blades in front make the shape). |
| PURPLE PUNCHER | Two small round ones close together in its wide slit, under the brow. |
| SKEDADDLE | Two in its glass dome that dart about, each on its own, nervy as its lamps. |
| SLOWPOKE | One wide letterbox across its visor, drifting slowly side to side. |
| LONG LARRY | One tall narrow slit in its tall visor, a marksman's. |
| BIG TROUBLE | One, low and off-centre in its porthole under the cocked lid, twitching now and then. |
| The digger | Two, under its domed head. |

All glow as BARRY's does: teal at rest, through orange to red with the heat,
breathing slowly, flickering when struck, dark when shut down or dead (the
digger's stay teal). An effect, so its own light. A test keeps each on its
face.

### Expressive (the owner, 2026-11-30)

"Can we animate the pupils to make them expressive since we have a bit of
mood for each mech?" Each demigod's face (`crates/game/src/pupil.rs`) works
out its mood the way its cockpit does (`cockpit::mood_for`), from what can be
read of it from outside: firing in the last half second, a target it's
watching, a kill a beat ago (the sim now keeps each mech's `kill_t`), a big
hit (its armour dropped, or it's staggered), standing still and quiet, how
much torso is left, knocked down. Its pupils show it:

| Mood | The pupils |
|---|---|
| At rest | Open, their own size; they wander (SKEDADDLE's dart, SLOWPOKE's drift, BIG TROUBLE's twitch). |
| Fighting | A squint, a little narrowed. |
| A lock | Focusing: smaller. |
| A beat after a kill | Squeezed up from below, wide: a smile in the eyes. |
| Standing about | Heavy-lidded, drooping, wide. |
| Close to destroyed | Wide open, pinpricks, looking up, trembling. |
| A big hit | Clamped nearly shut, shaking. |

- **The heat squints them,** as it does the cockpit's eye.
- **They look at what it's fighting:** across and up or down within each eye,
  far along PURPLE PUNCHER's slit and SLOWPOKE's visor, up and down LONG
  LARRY's.
- **They blink** every few seconds, each demigod on its own beat (not in
  pain).
- **Each eases to a new look at its own pace:** SLOWPOKE's slowly,
  SKEDADDLE's quickly.
- `--cockpit-pose 5` to `10` force a mood on every face, for the tools'
  mockups.

Subtle, but for pain and being close to destroyed, as the cockpits are. A
test runs a mech through a target to its side, a big hit, nearly destroyed,
a kill and standing about, and checks its face each time.

**By distance** (the owner: "mechs far enough away can just be unanimated
teal dots. But the eyes should be animated and expressive when close enough
to see"):
- **within 60 m** (times the demigod's size), expressive as above;
- **further off,** still teal dots at their rest places: no mood worked out
  (a big battle's distant mechs cost nothing), no wandering, breathing or
  heat colour. Drawn at least about a pixel and a half across, so the
  glint carries even on the plain far models past 120 m;
- shut down or dead, dark at any distance.

