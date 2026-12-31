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
- **In, you stay in**, till you press D-pad right or leave the city, even up at the surgeon and back. (It
  came out again by itself after 5 quiet seconds, till 2026-12-29.) Coming home with a foe within 130 m, you
  come out once it's been quiet for 5 seconds.
- **D-pad right** goes in and out by hand, at home.
- **Out there**, the left stick walks it the way you look. It sets off at once and comes round in a curve,
  its head first, leaning into it. The right stick swings the view, all the way round, and the view stays
  where you put it. Walking ahead and to a side, it drifts after you, slowly.
- **It goes carefully**, stepping round homes. **Hold the dash to run**, and it goes through them.
- **Its guns hang down, and it walks another way** than in a fight: `31-the-walk-at-home.md`. Stood still, it
  looks at robots near its feet, and at you if you swing round to its face.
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

The demo stays in the cockpit: its lines say what to do from there. So does AUTOPILOT. DEVELOPER's
HOME VIEW turns it off, to compare.

## As built

- `crates/sim/src/stroll.rs`: `Stroll` (`Game::stroll`): whether you're out, which way you look, what
  puts you in, and `walk`. `Input::run` and `Input::view` are new. The triggers wait on
  `Stroll::armed`.
- `crates/game/src/homecam.rs`: the camera, and how far open the iris is. `hud.rs` draws it.
- `Scene::see_through`: `Gl::cut`, the digger's way of seeing through the ground, on what's built.
- It walks at 45% of its top speed (as the AI does among its own homes). The way it goes comes round at
  3.4 rad/s, its legs at 4, its head at 5; from standing it goes the way it's asked and its legs swing round
  under it (`Mech::walk`, as in a fight). It leans up to 0.11 rad into a curve. All starting values, for
  feel. How its body moves while it walks is `31-the-walk-at-home.md`.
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

**Reworked** the same day (the owner: "Go ahead"): DEVELOPER's CAMERA is gone, in you stay in, the view
stays put, and it curves. BARRY, about turn: 0.77 s, and never under half its walk (it was 1.55 s, 0.95 of
them under half). From standing, any way: moving within 0.3 s. Deck check: open.

## Ask the owner

1. Is it nice just being there?
2. Is the walk too slow, too heavy, or right?
3. Is the view too far off, or too near?
4. Coming out by itself at the edge: good, or would you sooner press something?
