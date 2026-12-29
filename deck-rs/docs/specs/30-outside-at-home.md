# Outside at home

| | |
|---|---|
| Status | **Built** (2026-12-28), a test. The owner, 2026-12-27: "First person for combat third person for city life", and 2026-12-28: "go ahead and build the outside view so i can test it". Deck check: open. |
| Milestone | None yet: it's the first thing to try from the draft of the whole game (`../drafts/a-gentle-giant.md`), which isn't decided. `../vision.md` is unchanged. |
| Depends on | `14-aim-and-walk.md` (the sticks), `17-breaking-buildings.md` (careful, or through it), `05-cockpit.md` |

## What it's for

One question, before anything else is built on it: **is walking round your own city nice in itself?**

![Outside the gate](30-outside/gate.png)

## How it goes

- **Walk into one of your own cities and the view comes out.** An iris shuts in the cockpit, opens behind
  your demigod's head, and the view slides back off it.
- **Walk out, or pull any trigger, and it goes back in.** Going in takes a third of a second. It turns to
  where you were looking on the way, and the gun you're holding fires as soon as you're in.
- **After a fight it comes out again** once it's been quiet for 5 seconds: no trigger, no hit, no foe within
  130 m. Foes alone never take you in. A line says one is near.
- **D-pad right** goes in and out by hand, at home. In by hand, you stay in till you press it again or
  leave.
- **Out there**, the left stick walks it the way you look. It turns round to go, its head first, so it
  never walks backward. The right stick swings the view, all the way round. Leave the view alone and it
  drifts round after you.
- **It goes carefully**, stepping round homes. **Hold the dash to run**, and it goes through them.
- **Its guns hang down.** Stood still, it looks at robots near its feet, and at you if you swing round
  to its face.
- **What's between you and it fades away**, so the view never jumps to dodge a wall.
- **The HUD goes**, all but one small line, and trouble if there is any.

A city's edge is its last building and a bit, or the end of its shacks.

## Controls, at home

| Pad | Keys | |
|---|---|---|
| Left stick | W A S D | Walk, the way you look |
| Right stick, gyro | Mouse, arrows | Swing the view |
| L4 or left stick click, held | Shift | Run |
| Y | Z | Nearer |
| RT, RB, LT, LB | As in the cockpit | Back in, and shoot |
| D-pad right | V | In or out |
| A | Space | Jets, as in the cockpit |
| D-pad up | Q | Up to the surgeon |

## Where it isn't

The demo stays in the cockpit: its lines say what to do from there. So does AUTOPILOT. DEVELOPER, VIEW,
HOME VIEW turns it off, to compare.

## As built

- `crates/sim/src/stroll.rs`: `Stroll` (`Game::stroll`): whether you're out, which way you look, what
  puts you in, and `walk`. `Input::run` and `Input::view` are new. The triggers wait on
  `Stroll::armed`.
- `crates/game/src/homecam.rs`: the camera, and how far open the iris is. `hud.rs` draws it.
- `Scene::see_through`: `Gl::cut`, the digger's way of seeing through the ground, on what's built.
- It walks at 45% of its top speed (as the AI does among its own homes), looks round at 3.4 rad/s, and
  its legs come after at 2.4. All starting values, for feel.
- Sound, rumble: the ones for stepping in and out of a demigod, softer.
- Tools: `--home ROUND DOWN` with `--city-test`, the view held that far round from behind and looking
  down that much (radians).

Tests, `crates/sim/tests/sim/stroll.rs`: out at the edge and in as you leave; only in your own city; a
trigger takes you in facing where you looked, and fires only then; by hand; a foe; every demigod walks
all eight ways, turned to go, carefully or at a run; feet never slide; 30 seconds of ambling among homes
breaks nothing.

## Played (2026-12-29)

The owner: "So the third person view has potential.  It will need work but with the right feel and the
right detail in the city i think it can work". Then: "The controls and movement feels very wonky.
Switching back and forthe between first person and third person is also broken and it would stay in third
person after switching" (`../bugs.md`, 21).

Measured, BARRY and two others, in the outside view alone:

- The stick held to a side and the view left alone, the view turns 46 degrees a second, and the way it
  walks turns with it: a full circle in 8 s.
- Asked to turn right round, it's under half its walk for 0.8 to 1 s, and 1.5 to 1.7 s till it's going the new way.
- The shacks aren't it: walked straight at them it's off its line for 1 to 3 s of 9 to 20.

## Ask the owner

1. Is it nice just being there?
2. Is the walk too slow, too heavy, or right?
3. Is the view too far off, or too near?
4. Coming out by itself at the edge: good, or would you sooner press something?
