# The glow: this one

| | |
|---|---|
| Status | **Built** (2026-12-26), not yet played. **Deck check: open.** The owner, after playing the demo: "it wasn't always clear what the directions were referring to and there wasn't a ton of visual feedback that things were going right when you were doing the right thing ie lighting the flame"; then: "I think we should have a glowing object feature for indicating. This would be useful in the surgeon view so that we can see what is highlighted." |
| Depends on | `02-look.md` (the dither), `16-city-menus.md`, `21-raids.md`, `23-demo.md` |

One glow, one colour, one meaning: **this one**. A pale teal that is on
nobody's paint and nobody's ground.

## What glows

| When | What | How |
|---|---|---|
| Up at a surgeon | The body you'd step into | Steady |
| Up at a surgeon, something in hand | The plot it would go on, and what would stand there | The pad solid, the building see-through |
| In the demo | Whatever the line is about | A slow pulse |
| Standing at a furnace, taking an ember, stamping a flame out or lighting one | The furnace | It fills from the ground up, a bright line at how far along you are |

- **In the demo**, a walk to a city lights its tower, which shows over a
  hill; standing at a furnace lights the furnace. The ore to dig shows
  through the ground, all of it.
- **The furnace fills in every game with cities**, not only the demo. Up
  close its flame is over the top of the view: this is at eye level. Walk
  off, or have a defender come near, and it's gone.
- It fills once for putting the flame out, and again for lighting yours.

## How it looks

Drawn by the dither like everything else: a thing's edges most, its faces a
little, over the fog so it carries. No outline. Eyes, windows and flames keep
their own light. Nothing else lights up from it.

## As built

- `crates/sim/src/mark.rs`: `marks` says what glows now, from the rules:
  `city::nearest_body`, `tour::thing`, `raid::progress`. A new thing to point
  out goes there.
- `Gl::glow` in `gl.rs`, one uniform for how strong and one for how high.
  `Scene::glow` and `no_glow` round whatever draws the thing.
- `crates/sim/tests/sim/marks.rs`.
- A frame with nothing glowing is the same, pixel for pixel, as before it. The
  STRESS TEST draws in 155 ms against 152 on the build machine, which has no
  graphics chip: within the runs' own spread.

## Not done yet, from the same notes

- The demo's lines: plainer, and saying why.
- A line turning green when it's done, before the next.
- A bigger moment when the flame lights: a tall burst, and the city turning
  from their colour to yours.

## Ask the owner

1. Which of the demo's lines confused you most?
2. Is the pulse too much, too little, too quick?
