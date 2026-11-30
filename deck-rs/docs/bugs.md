# Bugs

The owner's list. Bugs go in as they're found, in the owner's words, and
**nobody fixes one until the owner picks it** ("fix 3", "fix the walking
ones"). Then it moves to Fixed with the commit or PR that fixed it.

Each entry: what happened, where (screen, mission, place, mech), and how
often if known. An agent may add a line of what it found when it looked,
under the entry, marked as a note, but changes no code for it.

## Open

| # | What happened | Where | Found |
|---|---|---|---|
| 3 | The feet sink too far into the ground. | The Deck | 2026-11-28, build d05813d |
| 4 | When mechs explode they leave a circle that floats. For instance, if a mech is jumping when it explodes, a floating circle is left in the air. | The Deck, in a battle | 2026-11-30 |
| 5 | Some of the mechs have floating parts that aren't fully connected, i.e. shoulders not connected to the body. | The Deck | 2026-11-30 |
| 6 | There are some triangles that are not connected to the mesh and are see-through; you can particularly see them in the tunnels. | The digger, in its tunnels | 2026-11-30 |

Note on 4 (an agent's look, no code changed): the circle is likely the
burn mark (`effects::scorch`, a flat disc). A death puts one at the mech's
own height when it falls (`combat::step_dying`, `scorch(g, x, z, 5. * s,
y)` with `y` the mech's), so a mech in the air leaves it in the air. On
the diggable ground a blast's burn is also laid at the ground's height
before the crater is dug under it, so it can hang over the hole.

Note on 5 (an agent's look on the turntable, no code changed): the
shoulder drums hang at the chassis's arm spacing (`geo.arm_x` in the
data, unchanged since before the remodels), while some remodelled bodies
are narrower than that. BIG TROUBLE's small barrel body leaves a clear
gap to its drums; LONG LARRY's narrow torso looks close to it too. The
plain far models (`--detail 0`) are to check as well.

Note on 6 (an agent's look): a crack where one drawn chunk of the ground
was left showing the ground before a dig while its neighbour showed it
after. A chunk's drawing reads its corners and one more before and two past
them, but a dig marked for redrawing only the chunks it changed and their
neighbours below (not the next ones on, nor the diagonal ones), so a bite
at a chunk's edge or corner could leave a neighbour stale for good. A test
that digs small bites on chunk edges and corners, redraws only what was
marked and compares it with drawing everything found one stale chunk. **A
fix is on the branch, waiting for the owner's pick** (the owner sent the
report while the digger was being worked on, and the fix came with the
look): the dig now marks every chunk that reads a corner it changed. The
test passes with it, and fewer chunks are redrawn a frame while boring (2
instead of 3.8), as the marking is exact rather than generous. Not merged
until the owner says.

## Fixed

| # | What happened | Fixed in |
|---|---|---|
| 2 | The arms in the cockpit view point oddly and don't line up with the lasers. They stood at a fixed tilt and the beams left the real muzzles, below the view. Now each barrel aims at the point under the crosshair and your beams leave the barrel tips you see (drawing only; the sim fires as before). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
| 1 | The start menu pops up and immediately closes. (The pause menu: Start, View or Esc in play.) The press that opened it was read again the same frame as RESUME. Now the press is used up (`controls::take_pause`, test). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
