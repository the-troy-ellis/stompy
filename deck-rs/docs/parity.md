# The plan: the order of work, and what comes across

Stompy is a base builder in a world of robots (`vision.md`, `world.md`):
cities of tiny robots worship the demigods that guard them, and feel
devotion, fear or apathy about them; you are the god in those machines.
Everything a city gets goes into its furnace, and molten metal feeds its
factories. A city is whoever's flame burns in its furnace. This is the order
it gets built in.

The browser version (the rest of this repository) is **deprecated**
(2026-11-28) and kept as a reference: about 20,000 lines, 40 specs and a lot
of the owner's playtest notes. This game takes what it needs from it **one
feature at a time, on purpose**. The aim isn't
a copy. Each feature comes across once, gets checked against what playing on
the Deck has taught us, and is kept, changed or dropped on the owner's call.

## How a feature comes across

1. **Read the old one.** Its spec in `../docs/specs/`, its code in `../src/`,
   its tests in `../test/`, and the issues and notes where the owner played it.
2. **Write the port spec** in `docs/specs/`, short, with three lists:
   - **Kept:** what comes over as it was, numbers included.
   - **Changed:** what the Deck, Rust or an earlier decision here makes
     better, each with a reason in one line.
   - **Ask:** the questions only the owner can answer.
3. **The owner answers the asks.** "Same as before" is always a fine answer.
   The answers go into the spec and the decision log below.
4. **Build it**, with the old headless tests ported to `cargo test` first, so
   whatever we keep behaves as it did.
5. **Merge, which puts it on the Deck.** The owner plays it and writes notes.
   Notes become tuning issues. The next feature waits for them (no new system
   before the last one has been played).

A feature is at parity when its port spec is marked shipped and the owner
has played it. "Changed" is still parity: the goal is the same game, made
better on the way, not the same code.

## Where things stand

| Area | Browser version | Rust | Phase |
|---|---|---|---|
| Walking, torso twist, feet that never slide, gaits by body plan | specs 13, 16 | **built** | P1 (tune) |
| Heat, sections, the four weapon kinds, OOPS BUTTON, missile locks | spec 06 | **built** | P1 (tune) |
| Punch (PURPLE PUNCHER's wrecking balls, theirs alone), stomp; blast-off jets, the insta-stomp | specs 12, 26 | **built** | P1 (tune) |
| Knockdown: falling over and getting up (the wrecking ball; mash A to get up) | (new) | **built** (specs/06-knockdown.md) | P1 (tune) |
| AI profiles, three difficulties; sides fight sides | spec 05 | **built** | P1 (tune) |
| Thunk: feel table, camera, body, sub-bass, rumble | spec 13 | **built**, not yet tuned on the Deck | P1 |
| Six combat demigods, eleven weapons | spec 06 | **built** | P1 |
| The look: dither, ramps, side paint, lumps for effects | spec 14 | **built** (specs/02-look.md) | P3 (more) |
| BARRY remodelled and animated (layer 1, toes, pods); All six remodelled and animated (BARRY, SKEDADDLE, PURPLE PUNCHER, SLOWPOKE, LONG LARRY, BIG TROUBLE) | (new) | **built** (specs/02-look.md, 03-anim.md) | P3 (trim colours) |
| Big battles: batches, distance detail, readout, WATCH | spec 34 | **built**, the number to measure on the Deck (specs/04-big-battles.md) | P2 |
| Debug page, test range, cheats, live tuning | spec 19 | a readout (View + Y) | P1 |
| The crowd: tiny robots by the thousand, honoured underfoot | (new) | **first slice built** (specs/07-crowd.md): camps, gathering through the digger's tunnels, carrying ore home, cheering, squished underfoot | P2 |
| Voxel ground: canyons, caves, craters (big weapons and diggers only), falling ground; the cities' streets (the owner, 2026-11-29: streets are part of the ground and digging work) | specs 18, 27, 29 | **parts 1 to 4 built** (specs/09-ground.md): the game plays on the diggable ground, big weapons dig craters, cut-free ground falls; each place has its own layers, ore glints, sand slumps, each bite feels like what it bit; the digger, a placeholder, rolls, dives, holds a layer, bursts out, bores and scoops, and its pits knock demigods down; tubes and streets to come | P2 |
| Bigger maps | spec 35 | not yet | P2 |
| Buildings at two scales: the tiny robots' (stompable) and the demigods' (temples, dead towers) | specs 36, 38 | **proposed** (specs/08-buildings.md: the cultists' homes, proportional to their count, and the temple factory), waiting on the owner's answers | P2 |
| Cockpits: each demigod's head, from inside, in 3D | spec 17 (portrait, parked) | **all six built** (specs/05-cockpit.md) | P3 (refine after the Deck; prop sounds) |
| Digging: BIG SCOOPER | specs 20, 25, 28, 30 | **built** (specs/09-ground.md part 4, 11-digger-engine.md): one rolling ball, boring, riding its 8 m tunnels, riding your line at forks | P1 (tune) |
| The demigods' drive: the steps push it | (new) | **built** (specs/12-mech-drive.md), NEW by default, OLD in DEVELOPER | P1 (tune) |
| Aim and walk: the right stick turns and aims, the left walks any way | (new) | **step 1 built and played** (specs/14-aim-and-walk.md; "This feels much better"): the Titanfall feel, turning as fast as you aim, a biped's legs twisting round to walk any way (SLOWPOKE side-steps); NEW by default, OLD in DEVELOPER's MECH STICKS; the dash (step 2) built, waiting for the owner to play it (specs/15-dash.md) | P1 (tune) |
| Tiny robots gathering ore and carrying it home | (the hauler, spec 20) | **first slice built** (specs/07-crowd.md): faces the digger cuts and boulders the crane sets down | P4 |
| The furnace and the 3D-printing surgeon: cultists throw everything in, tubes of molten metal feed the factories; you place a building and it prints; homes make cultists, the temple makes demigods (replaces the builder demigod and the temple's hoppers) | specs 20, 23, 31, 33, 36 | **parts 1 to 3 built** (specs/13-furnace-and-surgeon.md): the furnace, the surgeon printing what you place, homes making robots, the temple making demigods; the rest into the furnace waits | **P4, next** |
| The cities' moods: devotion, fear and apathy, moved by the god in the machine; shown in the crowd; setting how the city works | (new) | not yet | P4 |
| A save: a league put down and picked up | (new) | not yet | P4 |
| Descending into any of your demigods (was SWAP) | spec 20 | **first pass built** (specs/10-city.md): a jump to its view, only within a crane's range; up to the nearest crane | P4 |
| The god above, at the surgeon: standing orders; leading from inside (the demigods near you follow you) | specs 22, 32 | **crane first pass built** (specs/10-city.md): a crane planted in each city, its trolley, hook and boulders; mending near home; no orders yet. To become the surgeon. | P4 to P5 |
| Flames and embers: a city is whoever's flame burns in its furnace; carry an ember to light a cold furnace or one you've put out; devotion is defence | (new) | not yet | P5 |
| Rival leagues running the same loop, racing for the map's furnaces; raids; salvage; a map won when every furnace is yours | specs 20, 32, 33 | not yet | P5 |
| Tunnelling, territory, stealing | specs 33, 37 | not yet | P5 |
| Weapons: no ammo, cooldowns and heat instead (the owner, 2026-12-03) | spec 06 | not yet: ammo still in | a balance spec, when the owner wants it |
| The places: desert, glacier, volcanic plain, forest; the dead cities, relics | specs 07, 38, 39 | palettes only | P6 |
| Night, headlights, weather (sprites considered), props | spec 07 | weather keys, no drawing | P6 |
| Mechlab-lite (FIT) | spec 02 | not built | **dropped** (2026-12-03): variety is which cities you hold |
| Campaign: missions, objectives, tutorial, acts | specs 03, 04, 11 | Act I missions 1 and 4 (old) | **retired** (2026-12-03); missions, if they return, are situations in this world |
| Ambience, CC0 samples, the voice (deadpan, and the rite) | spec 07 | synthesis only | later |
| Mission editor | spec 15 | not yet | **owner decides** |
| LAN arena, co-op, internet play | specs 08, 09, 10 | not yet | **owner decides** |
| Phones, portrait cockpit, touch, PWA, app store | specs 11, 17, 24 | not planned | out |

## The phases

The world first decides what the engine must carry: **many giants, a crowd
of thousands, ground that is dug, buildings at two scales**. So the engine
comes before the base builder's loop, and the loop before the wider world.
Each phase starts with its asks and ends with the owner playing it on the
Deck; no new system before the last one has been played.

- **P1: Play and tune** (ongoing). The owner's notes from the Deck, bug 3
  (feet sink too far), the battle numbers (16, 32, 64, 128 a side, from
  the readout), then the tuning they ask for. A test range and live FEEL
  tuning on the debug page when the tuning needs them.
- **P2: The engine for this world.**
  1. **Big battles** (built): measure on the Deck, then part 4 (a grid of
     the mechs, far ones thinking less often) if the number wants more.
  2. **The crowd**: tiny robots as simple agents, not mechs, drawn in
     batches from a few shapes, thousands of them. They cheer and kneel for
     their own demigods, scatter from the other city's, and are squished
     back into ore underfoot with a crunch you feel. Measured like the
     battles.
  3. **Voxel ground** on a 4 m grid: sight through the grid, a top-surface
     height map for feet, chunks remeshed off the sim's core, craters from
     big weapons and diggers only, falling ground capped a frame, memory
     that follows what was dug. Sized for big maps from the start.
  4. **Buildings at two scales**: the tiny robots' (a storey a little over
     a tiny robot; a demigod stands three storeys over them, steps on them,
     knocks them down) and the demigods' (temples; the dead cities' towers,
     8 m storeys).
- **P3: The demigods' look and feel** (alongside P2, piece by piece as the
  owner wants). Each demigod's **cockpit as its head, from inside, in 3D**
  (BARRY first, from the mockups' window shapes); animation layers 2 and 3
  on BARRY (states, then personality); then the other five remodelled and
  animated; their trim colours.
- **P4: The loop, closed** (in Free Play, a sandbox, a city to grow; the
  vision walk-through, 2026-12-03). In order, each played before the next:
  1. **The furnace and the surgeon** (replacing the crane): the cultists
     throw ore, rubble, parts and the flattened into the furnace; molten
     metal runs in tubes to the factories; you place a home or the temple
     and it prints itself; homes make cultists, the temple makes the city's
     demigods.
  2. **The moods**: devotion, fear and apathy, per city, moved by the
     demigod you're in (its presence, its deeds, its stomps), shown in the
     crowd, setting how fast and how steadily the city works.
  3. **A save**, so a league survives the Deck being put down.
- **P5: The league and its rivals.** Flames and embers (lighting cold
  furnaces, putting out theirs, carrying the ember), rival leagues running
  the same loop and racing for the map's furnaces, raids, salvage, standing
  orders at the surgeon, the demigods near you following you into battle,
  and a map won when every furnace is yours; then tunnelling and territory.
- **P6: The world.** The four places with their own ore and hazards; the
  dead cities (demigod-scale ruins: salvage, cover, relics that teach the
  temple new demigods); night and weather; statues, shrines and murals.
- **Later:** the ambience and the voice (deadpan, and the rite: "Ore to
  ore." "Smelt me into thy image."). The old campaign is retired and the
  mechlab dropped (2026-12-03); missions, if they return, are situations in
  this world.

The editor and multiplayer slot in wherever the owner wants them, or
nowhere.

## Decision log

Choices that differ from the browser version, and why. Add a row whenever a
port spec's "Changed" list is approved.

| Date | What | Browser version | Here | Why |
|---|---|---|---|---|
| 2026-11-10 | Platform | web, phones, desktop | the Steam Deck (mouse and keyboard second) | the game's home is the Deck |
| 2026-11-10 | Weapon groups | none (one control per kind) | the same | kept on purpose |
| 2026-11-27 | The look | smooth shading, a PIXELS setting (240 lines) | an ordered dither onto a ramp per place and time; full-resolution edges; DITHER in SETTINGS (off, fine, chunky, chunkier), chunky by default | the owner: dithering is the style, more distinct palettes |
| 2026-11-27 | Order | the campaign before the second arm | the core and the engine first, the campaign later | the owner's call: get the game's core and engine right first |
| 2026-11-28 | The browser version | the game | deprecated: a reference for specs, code and numbers, never changed | the owner |
| 2026-11-28 | What Stompy is | a mech sim; construction later, if it earned it | a mech base builder; construction is the heart of it | the owner |
| 2026-11-28 | Paint | a colour per chassis | a colour per side: yours slate blue, theirs mustard (specs/02-look.md) | the owner: chassis colours indicate teams |
| 2026-11-28 | Craters | most hits dig (BIG BOOMER 2.5 m, every missile of a volley) | only big weapons and diggers dig; the rest scorch (specs/04-big-battles.md) | the owner: big battles on deformable ground |
| 2026-11-28 | Mechs on a map | up to about 20 (MAX_MECHS 24) | the sim allows 256; the playable number is what the Deck holds at 60 | the owner: eight is not enough |
| 2026-11-28 | The world | (none: a mech sim) | robots, no humans; demigods (the mechs) fight demigods; cities of tiny robots gather ore and are stomped (an honour, at a cost); temples are factories (world.md) | the owner |
| 2026-11-28 | The order | P2 engine, P3 base builder by hand, P4 from above, P5 world | P2 engine for this world (battles, crowd, voxel ground, two-scale buildings), P3 the demigods' look and feel, P4 the loop by hand, P5 the god above, P6 the world | the world sets what the engine must carry |
| 2026-11-28 | Throttle and twist | the throttle is a setting the stick nudges; the torso stays twisted | the stick is the throttle (back to zero when let go); walking forward, a torso left alone swings back over the legs (docs/controls.md) | the owner |
| 2026-11-28 | Punching | everyone shoves, PURPLE PUNCHER punches | only PURPLE PUNCHER punches; everyone stomps (specs/00-core.md) | the owner: punching is a mechanic unique to PURPLE PUNCHER |
| 2026-11-28 | PURPLE PUNCHER's punch | a fist at 18 m, instant | a wrecking ball on a chain to 44 m, a flight you can dodge; a hit staggers, and is the hardest feel there is (specs/00-core.md, 01-thunk.md) | the owner: wrecking balls launched on chains; a debilitating hit from inside the cockpit |
| 2026-12-02 | The demigods' drive | speed eased at 7 m/s² up, 11 down, whatever the weight | each footfall pushes; a step starts when the stick asks; NEW by default, OLD in DEVELOPER (specs/12-mech-drive.md) | the owner: the throttle "doesn't feel responsive in a way that's satisfying" |
| 2026-12-03 | The vision | a mech base builder; thunk as "mechs speed up slowly, turn slowly" | the cities' moods (devotion, fear, apathy) as the heart; you are the god in the machine; thunk is "heavy, not slow", then flow; the furnace, its tubes and the 3D-printing surgeon; flames and embers; a map won by holding every furnace (vision.md, world.md) | the owner's vision walk-through |
| 2026-12-03 | The sticks | the left stick turns the legs and is the throttle, the right twists the torso | the right stick turns the whole demigod, the same speed for all; the left walks it any way, a biped's legs twisting round under a torso holding the aim; the old sticks in DEVELOPER (specs/14-aim-and-walk.md) | the owner: "The range of motion is too restricted, we should probably move to a traditional fps control scheme", then "I think titanfall is the feel im aiming for" |
| 2026-12-03 | The dash; the punch off L4 | no dash; R4, L4 and the right stick's click punch | a hop on the jets the way the left stick points (its click, L4, Shift), half the jets' fuel, a shove into an enemy; PURPLE PUNCHER punches with R4 and the right stick's click (specs/15-dash.md) | the owner: "I think titanfall is the feel im aiming for", then "1 hop 2 sure 3 it should spend jump jet fuel 4 move its punch to r4 5 shove" |
| 2026-12-03 | Mechlab, campaign, ammo | mechlab-lite, a mission campaign, ammo for shells and missiles | no mechlab, the campaign retired, no ammo (cooldowns and heat instead; a balance spec to come) | the owner: "Keep the fighting, drop the mechlab, retire the campaign. No more ammo, we will use cooldown instead to limit firing" |
| 2026-11-27 | Rust version | (n/a) | pinned in `rust-toolchain.toml` | fmt and clippy don't drift between builds |
| 2026-12-21 | Ore, and the digger in the city game | (n/a: this build had seams in the ground, and the digger only in its own mode) | ore is discrete chunks you dig out, harvested once they're bare; the digger is a third body to hop into (specs/19-ore-and-the-third-body.md, not built) | the owner: "I want the ore to be discrete chunks that you dig out and once they're exposed the cultists can start harvesting" |
| 2026-12-21 | Stepping on your own robots | (n/a) | an honour when it's rare, fear when it's too often (specs/20-the-crowd-answers.md, not built) | the owner: "Too often and it shifts to fear" |
| 2026-12-22 | Ore in chunks, part 1 | (n/a) | built in Free Play's DIGGER; the seams are gone from the ground in every place (specs/19-ore-and-the-third-body.md) | the owner: "Go ahead" |
| 2026-12-24 | Ore in chunks, parts 2 and 3 | (n/a) | the digger is a third body in CITY, and ore fields replace its boulders (specs/19-ore-and-the-third-body.md) | the owner: "I haven't been able to test the changes yet on the deck but i want you to keep working" |
| 2026-12-24 | The crowd answers the body you're in | (n/a) | they cheer and kneel; stepped on, an honour, and too often fear; everyone runs from the other side (specs/20-the-crowd-answers.md) | the owner: "Too often and it shifts to fear"; "i want you to keep working" |
| 2026-12-24 | Homes mended, rubble into the furnace, raids and embers | the arena had no cities to take | robots haul rubble and the arms mend (specs/17-breaking-buildings.md); a city is taken by stamping its flame out and lighting yours (specs/21-raids.md) | the owner: "Rival raids" |
| 2026-12-24 | The demo | (n/a) | one guided match through the whole loop, first in the main menu (specs/23-demo.md) | the owner: "Can you make a demo level that shows off the gameplay" |
