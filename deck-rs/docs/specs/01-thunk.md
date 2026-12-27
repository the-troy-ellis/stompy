# Thunk: what Stompy feels like

| | |
|---|---|
| Status | shipped for M0 (the table, the springs, every event wired); M1 tunes it on the Deck |
| Milestone | M0, then every milestone adds rows |

## Summary

The top pillar made concrete: one table of feedback tunables (`FEEL` in
`crates/sim/src/data/mod.rs`), one spring helper (`crates/sim/src/spring.rs`), and a pass over
every action and impact so that each has a camera response, a body response,
a sound with low end and a buzz in the hands. The numbers are the reference's.

## The table

One row per event; columns, each multiplied by the event's intensity `k`:

| Column | What it moves |
|---|---|
| kick | the eye drops at once (`G->kick`, the max of the current value) |
| bob | the same drop through two critically damped springs in series: eases in, dips, comes back; footsteps use it so a quick cadence reads as a sway, not a judder |
| shake | camera jitter, added, capped |
| flash | the red damage sheet (dithered, never blended) |
| white | the white-out (the fusion discharge) |
| squash | the body's scale pulse on a spring (y down, xz up) |
| wobble | the torso's angular spring, pitch and roll (`roll` leans it toward the blow) |
| bass | the sub-bass thump's weight: heavier is lower, longer, louder |
| duck | how far the loops dip for a moment |
| dust | the particle burst multiplier |
| haptic | the pad's rumble, in milliseconds |
| push | a horizontal impulse on the mech (recoil, knockback), decaying over about a second |

Rows: step (k = 0.35 + 0.65 × pace, × scale², × 1 + 1.5 × the push it gives with the new
drive, `12-mech-drive.md`), nearStep (a heavy's footfall
felt through the ground within 40 m), blastoff, land (k = the landing force),
fireAc, fireGauss, fireMg, fireBolt, bolt, fireLrm, hit (k = damage / 10 by
section: legs 1.2, torso 1, arms 0.7), shutdown (the sag), restart (the
overshoot), sectionLost, death, explosion (by distance), punch, punched,
stomp, whiff, blast (the push), fusionFire, wrecked, knocked (the slam of a
knockdown), heave (a press of the mash), up (on its feet again), and the
ground's (`09-ground.md`, felt by distance, gone at 150 m): biteSand,
biteEarth, biteRock, biteOre, biteBedrock, biteScrap, collapse (ground cut
free coming down), settle (sand starting to slide); and the digger's: pop
(landing after bursting out, the biggest thunk it makes), layer (the clunk
of digging in; quieter, a tube catching it), burst (up through the roof),
curl (the shields closing into a ball, or opening as it stands), rev (spinning
up: a rising grind and buzz, a grain every 0.09 s), boost (let go, launched),
roll (the rush of speed: a buzz in the hands quicker and stronger the faster,
more carving a bend; heard as one smooth rumble rising with its speed, deeper
over the ground and airier in a tunnel, not a tick a grain: the owner,
2026-12-02, "it sounds too much like a roller coaster"); a dump in the air uses boost, a knock that sets a free ball tumbling
uses land, a ram uses punch (with its own boom, and the clang on the demigod
it hits); its footfalls use step; and climbing a
wall, climb (a bucket biting every 0.12 s: a small jolt and a tick in the
hands, with a gritty scrape); boring, bore (each bucket's bite, many a second,
by how hard the ground is: a thud in the seat and the hands and a little shake,
its own row since 2026-12-05 because the ground's bite rows shook too much at
that rate); and a fork in its tunnel coming into sight, fork
(a firm tick in the hands with two rising notes, nothing in the view). The cities'
(`13-furnace-and-surgeon.md`): stepIn (into a demigod from the surgeon, or the digger, heard lower: a dip
into the seat and a thump), smelt (something big tipped into a furnace, by how
big, less the further away: a deep glug in the hands; a piece of ore is only
heard), place (a building placed: a tick of the view, a short tap), raise (a
storey or the temple printed and settling, by how big, less the further away:
a nudge, a soft thump, a puff of dust; the building squashes and wobbles as it
settles), birth (a demigod walking out of its temple, less the further away:
the ground shaken, a long low pulse). The crane's grab and drop went with the
hook. Lasers (`18-lasers.md`): charge (a laser charging, a grain every
0.1 s by how full: a shiver in the hands, the rising whine, a tremble of the
view), lance (let go, by its charge and size, on the shooter: a hard kick, a
blink of white, the body rocked and pushed back, a deep thump, a long buzz, the crack). Ore in
chunks (`19-ore-and-the-third-body.md`): clonk (the digger hitting a chunk, by
how fast: a hard jolt, the ball squashed, sparks, a clang that rings over a deep
thump, a strong buzz; sliding round it uses climb), bare (a chunk dug out enough
to work, less the further away: a chime, a glint of white, its faces flashing, a
tick in the hands), chunkDrop (one cut free landing, by its size and its fall,
less the further away: the ground shaken, a deep thump, dust all round it, a
long rumble). The crowd (`20-the-crowd-answers.md`): squish is felt inside your
demigod's footfall too, not only under the ball; fear (a camp turning afraid of
you: the loops drop away under one squeal, a tick in the hands, nothing in the
view). A camp's cheer is only heard. Breaking buildings (`17-breaking-buildings.md`, part 1): storeyDown (a
storey giving way, by what drops on it, less the further away: a kick, a crack
and a crunch, the stack's thud in the sub-bass, a heavy pulse near; the home
squashes and wobbles harder than a print's settle, dust out of every side),
crumple (a foot from the air flattening a home, by how tall it was: a bigger
kick than the landing's, a long crunch with clanks in it, a deep thump, a big
ring of dust, a long rumble), wade (your body breaking a storey at speed: a
bump of the view, the body jolted, a short thud in the hands, and a hitch in
the stride: a third of its speed for a quarter of a second), and from part 2 plateOut (plates
knocked out of a home, by how many, less the further away: a tap of the view, a
bang and a tear, the plate ringing off, a tick in the hands) and templeDown (a
temple falling: the longest, deepest shake there is, a long heavy rumble). A
plate pushed in only clanks; a storey catching fire whoomps, and the nearest
fire crackles. The surgeon's arm mending hisses and clanks, and grinds as it
cuts up a wreck. Raids (`21-raids.md`): ember (one taken onto your back: the
body dips, a warm thump and a rising hum), douse (a raider's stamp by a
furnace: a drop of the eye, the body squashed, a hard thud, sparks out of the
mouth and a hiss), flameOut (the last stamp, less the further away: the loops
drop away under one long low note), lit (a flame catching, less the further
away: a whoomp, the ground shaken). The dash's (`15-dash.md`): dash (off on the jets: a drop
of the eye, a sharp shake, the body crouching and springing, the torso rolling
away from the way it goes, a short low cough, a puff, a strong buzz in the
hands; it comes down with land, light; into a demigod, punch, with the
digger's ram boom), dashBack (fuel enough to dash again: a light tick in the
hands and a soft click).

## The rumble

`App::events` in `crates/game/src/app/mod.rs`: the low motor from the bass column, the high
motor from the haptic column, for the haptic column's milliseconds; the
strongest buzz in progress wins until it runs out. Charging the jets hums the
pad. REDUCED MOTION turns the haptic column off and scales the camera
columns to 30%; the mech still wobbles.

## The pass, action by action (as built)

- **Footfalls.** The bob and the bass, scaled by scale²; dust at the foot in
  the ground's colour; a heavy's steps felt within 40 m (`nearStep`). With
  the new drive (`12-mech-drive.md`) each footfall pushes the speed, and a
  step that pushes thumps harder, louder and in the hands, by the size of
  its push: the first step from standing and a braking stamp most.
- **Landing.** Squash and a ring of dust; the landing digs the feet in (the
  speed drops, the legs hold for a beat).
- **Recoil.** BIG BOOMER and BIG BONKER rock the torso back and nudge the
  mech; BIG BONKER rocks any shooter a step back.
- **Hits taken.** The wobble spring toward the blow; the section's clang
  (arms ring, legs thud, the torso is dull); TOASTER sizzles instead of
  jolting. A laser's lance jolts like a shell, with no shove, and the spot
  glows (`18-lasers.md`).
- **Knockback.** Mass-scaled (scale³); the feet shuffle because the gait is
  distance-driven; dust streaks while the push is strong; the aim jolts.
- **Wrecked** (2026-11-28; the owner: "it should feel like a debilitating hit
  from inside the cockpit"). A PURPLE PUNCHER's wrecking ball, on the mech it
  hits, is the hardest feel there is (test: no row beats it on kick, bass or
  rumble):
  - The row (`wrecked`): the eye slammed down (1.8), the view shaken to its
    cap, red and white, the body crushed and rocked toward the blow, the
    deepest thump, the music ducked right out, dust, 320 ms of rumble.
  - A stagger for a second, in the sim: the legs buckle (the hips sag 0.6 m
    by scale), it can't walk, it turns at 30%, and the knock throws its aim.
  - From inside, drawn: BARRY's head is knocked about the eye on loose
    springs and rattles back, shaking while the stagger lasts; the iris
    clamps in pain; the HUD jumps about, drops out on some frames and runs
    with bars of static, fading with the stagger.
  - Heard: the wreck (a deep thump, a crunch, metal ringing) and, in your
    own head, a thin high ring and static fading over two seconds.
  - The thrower: a heave as the ball goes and the chain rattles out, a yank
    when it lands, a hit-stop of two beats; the chain rattles back.
- **Shutdown.** The hips sag 0.4 m, the HUD goes dark, the power-down whine,
  the voice. The restart snaps up with an overshoot.
- **Section loss.** The part comes off as debris (an arm whole; a leg as
  thigh, shin and foot); one leg gone leans 8° and limps; both gone sits the
  mech down, still firing.
- **Death.** A quarter-second beat with a rising whine, the torso blows (arms
  and plates fly), the legs buckle, the body topples over 0.8 s, then a
  wreck that pops and burns. The player's eye goes down with it.
- **Punch and stomp.** The wind-up pose, the crunch, the shove, the camera
  kick on both ends; a stomp from a high blast-off is an insta-stomp.
- **A page printing** (`28-printed-in-dots.md`). Each line a tick in the hands
  and a short buzz; the last a thunk, and the page kicks up a dot. With REDUCED
  MOTION, neither the kick nor anything in the hands.

## Acceptance criteria

1. Every row is wired: a hit on the player changes kick, shake, flash and
   the wobble spring by the table's numbers (test).
2. Springs converge: no NaN, no runaway, settled within 2 s for any kick
   under 3 (test).
3. A mech with both legs destroyed sits and keeps firing; one leg gone limps
   (test).
4. Death has the beat: 0.25 s between the torso at zero and the blast (test).
5. REDUCED MOTION cuts the camera columns to 30% and the haptics to nothing
   (test).
6. The Deck playtest: three words, two of them heavy, chunky, thunky or
   satisfying or their synonyms.
