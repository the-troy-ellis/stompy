# The cursor: up at the surgeon

| | |
|---|---|
| Status | **Built** (2026-12-26), not yet played. **Deck check: open.** The owner: "the surgeon view controls are a bit confusing. First i think it should snap to selected items. The gaze of the surgeon should not hold back cursor movement, its ok it its gaze is lagging the cursor" |
| Depends on | `13-furnace-and-surgeon.md`, `16-city-menus.md`, `25-the-glow.md` |

Until now what you steered was the surgeon's gaze itself, with the old crane
trolley's weight: it built up to 16 m/s and coasted to a stop. Now there are
two things.

## The cursor

- **Quick.** It's at full speed in a fifth of a second and stops when you let
  go. A light push is slow, for lining up. Zoomed out it's faster, so it
  crosses the screen at much the same pace.
- **It snaps.** Near a demigod or the digger, the ring is on that, with a
  tick, and it glows. Let go, and the cursor closes on it and stays on it,
  wherever it walks; somebody else walking by doesn't take it. Push, and it
  comes off.
- **With something in hand it snaps to plots**, a tick for each. Let go, and
  it settles on the one it would go on.
- **On nothing, it rests where you leave it**, a ring on the ground, drawn over
  whatever is in front of it. D-pad up
  still steps into the nearest, and that one glows.
- **It goes out as far as you can step in** (220 m), so anything you could
  step into can be pointed at. With something in hand, as far as the arms
  reach (60 m), as before.

## The head

It comes round to the cursor in its own time, like a big heavy thing looking.
Nothing waits for it. The view follows the cursor, a little quicker than it
followed the gaze.

## As built

`city.rs`: `Surgeon::cursor`, `on` (the body it's on) and `gaze` (the head's);
`steer`, `snapped`, `point_at`, `head`. The numbers are at its top
(`CURSOR_TOP`, `SNAP`, `SETTLE`, `HEAD`). `crates/sim/tests/sim/cursor.rs`.

## Ask the owner

1. Is it too quick, or too sticky?
2. Should the D-pad's sides jump the cursor from one of your bodies to the
   next?
