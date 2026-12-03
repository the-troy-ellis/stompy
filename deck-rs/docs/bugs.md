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
| 9 | The cockpit's aperture blink stopped working, and the heat and jump jet animations too. | In a demigod's cockpit, on the Deck (what's on `main`: aim and walk, #462) | 2026-12-03 |
| 10 | The digger ball's camera frequently swings around in the tunnels. | The digger, curled up, in its tunnels | 2026-12-03 |
| 11 | The digger gets stuck trying to dig in an existing tunnel. The owner: "It was when i was stopped and tried to branch out. It wasn't completely stuck but it would dig very slowly". | The digger, stopped in its own tunnel, boring off it | 2026-12-03 |

Note on 9 (an agent's look, no code changed): the blink, the heat coils and the jets' glow all
stop together in one case: DEVELOPER's COCKPIT FACE set to anything but AS IT IS. A forced face
fixes the reading (heat, the jets' fuel) and the mood, and the blink only plays on the two blink
faces (`cockpit.rs`, `draw`'s `pose`). DEVELOPER is on by default, and the D-pad's sides change a
row there, so a visit for MECH STICKS or BUILDING could have bumped it. The setting is kept in the
prefs. Run here (free play, the city's free play, the cockpit 3 s in), the blink comes on time and
nothing in the cockpit, its readings or how the face is picked changed in #459 to #462. Not yet
checked on the Deck.

Note on 10 (an agent's look, no code changed): in a tunnel the camera has none of the open
ground's guards. It chases the ball's heading at 8/s (`digger.rs`, `camera`), and three things
throw it. Holding the stick back when stopped turns it round, a half turn at once,
so the view swings right round. Off the floor (a bump, a bounce, up a wall), the tunnel's
steering stops and the open ground's takes over, which turns it toward the stick as the camera
faces, so the camera chases its own push. And at a mouth or a crossing the camera goes back and
forth between the tunnel's way and the open ground's as "roofed" comes and goes. The drawn view
(`digcam.rs`) has a hard switch too: it sits back along the ball's trail, or straight behind it
when the trail bends more than 60°. Headless, riding a winding tunnel without touching the right
stick, it never swung more than 1.2 rad in half a second; the swings need a stop, a bounce or a
mouth.

Note on 11 (an agent's look, no code changed): seen headless, stopped in a straight tunnel,
RT pressed and the stick held toward a branch. RT digs it in facing along the old tunnel.
Underground the left stick isn't as the camera faces: its side turns it and only its ahead pushes
it. Turning is held to what a ball can ride at the speed it's boring (DEVELOPER's gentle bore, on
by default), and from a stop that's the slowest turn there is, 0.5 rad a second: 3 s to face
sideways. So the stick full sideways turns it on the spot and doesn't move it at all; at 45° it
bores at 7.6 m/s but takes 3 s to swing 60° and is 11 m off the old line by then; mostly sideways,
4.3 m/s and 7.5 m off in 3 s. With the gentle bore off it turns three times as fast, but the
stick's side still pushes nothing. Fixes to weigh: a quick turn from a stop (a ball can turn on
the spot; the gentle cap is for turning at speed), and the stick's whole push driving it, not only
its ahead.

## Fixed

| # | What happened | Fixed in |
|---|---|---|
| 8 | SLOWPOKE's legs stretch longer than they are when it walks backward. Measured again as drawn (from each leg's hip where the body is drawn, its lean, sway and lurch and its walk included, to the ankle), it doesn't: walking backward or stopping and reversing straight after walking, on either drive, its legs reach no further than walking ahead: backward 0.92 (new drive) and 0.99 (old) of their length; stopping and reversing 1.05 and 1.03, the same as walking ahead. The 1.25 and 1.42 found before came from a measurement that wasn't kept; it can't have put each leg's hip where it's drawn. No code changed in the gait; a test now checks every demigod walking backward and reversing, both drives, as drawn (`legs_reach_no_further_walking_backward_than_ahead`: never past the leg, or 2% past walking ahead; PURPLE PUNCHER on the old drive is the nearest, 1.02 against 1.01). | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 7 | Some mechs' teal pupils are too big when far away. Far off, a pupil is drawn as a still dot, widened if it would be under a pixel or two; how much was worked out from its width one way and applied both ways, so a pupil long one way and narrow the other (SLOWPOKE's, along its visor) had its long side blown up many times. Now each way grows on its own, only as far as that way needs (`scene::mechs::dot_grow`); a test checks every demigod's pupils at 100, 300 and 800 m (and fails on the old way). | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 6 | Some triangles not connected to the mesh and see-through, especially in the tunnels. A crack between two drawn chunks of the ground: a chunk's drawing reads one corner before it and two past it, but a dig marked for redrawing only the chunks it changed and their neighbours below, so a bite at a chunk's edge or corner could leave a neighbour (the next one on, or a diagonal one) showing the ground from before. A dig now marks every chunk that reads a corner it changed (`Grid::mark_box`); a test digs small bites on chunk edges and corners, redraws only what was marked, and checks it matches drawing everything. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 5 | Some mechs have floating parts, shoulders not connected to the body. Measured along each shoulder's line: SLOWPOKE's joints hung up to 0.35 m clear of its body, SKEDADDLE's and BIG TROUBLE's only grazed it, LONG LARRY's barely reached in. Now where a shoulder reaches less than 0.2 m into the body, a socket runs from inside the body out into the joint, worked out from each model's shape, detailed and plain (`mesh::socket`; drawing only, the arms hang where the sim has them). A test checks every demigod at both detail levels. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 4 | When mechs explode they leave a circle that floats, e.g. one jumping when it explodes. The burn mark took the height it was given: a death in the air gave the mech's own, and a blast laid its burn before the crater was dug under it. Now a burn always lies on the ground where it is, and one on ground that's dug or slides away goes with it. A test kills a mech in the air and digs a crater under a burn. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 3 | The feet sink too far into the ground. Every chassis's foot was drawn 0.2 m above the foot's point, but their soles (toes included) reach 0.37 to 0.54 m below their own origin, so the feet sat 0.17 to 0.34 m (times the mech's size) into the ground. Now each model's sole is measured when it's built and the foot drawn so its sole is on the ground, detailed and plain (`MechParts::sole`). | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 2 | The arms in the cockpit view point oddly and don't line up with the lasers. They stood at a fixed tilt and the beams left the real muzzles, below the view. Now each barrel aims at the point under the crosshair and your beams leave the barrel tips you see (drawing only; the sim fires as before). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
| 1 | The start menu pops up and immediately closes. (The pause menu: Start, View or Esc in play.) The press that opened it was read again the same frame as RESUME. Now the press is used up (`controls::take_pause`, test). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
