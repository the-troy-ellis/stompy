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
| 12 | The dust when the ball is rolling on the surface follows the ball and stutters its animation. | The digger, curled, rolling on the surface | 2026-12-03 |

Note on 12 (an agent's look, no code changed): seen here, rolling ahead. Two things. A puff of
dust is thrown up behind the ball every 0.06 to 0.16 s (`digger.rs`, `rush`), 1.4 to 2.4 m
across and growing, drifting back at under a sixth of the ball's speed; the camera rides just
behind the ball, so there is always a fresh one between it and the ball, filling the lower half of
the view and moving along with them. And every puff and clod is drawn turned by its place in the
list of particles (`scene/effects.rs`, `draw_particles`: `i`), not by anything of its own, so each
time one ahead of it in the list goes, every one after it jumps to a new turn: they flicker
shape from frame to frame. That second one touches every puff, spark and chip in the game, but
shows most here, close up and big.

## Fixed

| # | What happened | Fixed in |
|---|---|---|
| 9 | The cockpit's aperture blink stopped working, and the heat and jump jet animations too. Not a fault in the game: DEVELOPER's COCKPIT FACE had been set to a forced face (the D-pad's sides change the picked DEVELOPER row, and it's kept in the prefs), which freezes the face, its readings and the blink. The owner set it back to AS IT IS on the Deck and it all works again. No code changed. | 2026-12-03, on the Deck (a setting) |
| 11 | The digger gets stuck trying to dig in an existing tunnel; "It was when i was stopped and tried to branch out. It wasn't completely stuck but it would dig very slowly". Boring, the stick's side only turned it, as slowly from a stop as at speed (30° a second), and only its ahead pushed, so pushed toward a branch it sat and turned. Now, slow, a bore turns quicker, up to its full turn from a stop, and the stick's side creeps it on as it turns: from a stop it faces a branch in about a second and a half and bores off; at speed it still turns no tighter than a ball can ride. A test bores a tunnel, stops in it and branches off. | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 10 | The digger ball's camera frequently swings around in the tunnels. In a tunnel the camera chased the ball's heading with none of the open ground's guards, and three things threw the heading: braked to a stop with the stick held back, it turned round at once; spinning the gyro up or standing, it steered as the camera faces, so the camera chased a heading that chased the camera (round and round: 3.1 rad in 2 s, stick sideways); and near a mouth, under a thin roof, the same. Now the camera sits behind it only when it steers along its tunnel or its bore, and otherwise follows as on the surface; braked to a stop it stays facing on, and a fresh pull back turns it round. The drawn view (`digcam.rs`) now eases between its tunnel and surface places and along its trail instead of switching. A test checks each. | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 8 | SLOWPOKE's legs stretch longer than they are when it walks backward. Measured again as drawn (from each leg's hip where the body is drawn, its lean, sway and lurch and its walk included, to the ankle), it doesn't: walking backward or stopping and reversing straight after walking, on either drive, its legs reach no further than walking ahead: backward 0.92 (new drive) and 0.99 (old) of their length; stopping and reversing 1.05 and 1.03, the same as walking ahead. The 1.25 and 1.42 found before came from a measurement that wasn't kept; it can't have put each leg's hip where it's drawn. No code changed in the gait; a test now checks every demigod walking backward and reversing, both drives, as drawn (`legs_reach_no_further_walking_backward_than_ahead`: never past the leg, or 2% past walking ahead; PURPLE PUNCHER on the old drive is the nearest, 1.02 against 1.01). | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 7 | Some mechs' teal pupils are too big when far away. Far off, a pupil is drawn as a still dot, widened if it would be under a pixel or two; how much was worked out from its width one way and applied both ways, so a pupil long one way and narrow the other (SLOWPOKE's, along its visor) had its long side blown up many times. Now each way grows on its own, only as far as that way needs (`scene::mechs::dot_grow`); a test checks every demigod's pupils at 100, 300 and 800 m (and fails on the old way). | 2026-12-03, on `claude/adoring-babbage-2p3dxn` |
| 6 | Some triangles not connected to the mesh and see-through, especially in the tunnels. A crack between two drawn chunks of the ground: a chunk's drawing reads one corner before it and two past it, but a dig marked for redrawing only the chunks it changed and their neighbours below, so a bite at a chunk's edge or corner could leave a neighbour (the next one on, or a diagonal one) showing the ground from before. A dig now marks every chunk that reads a corner it changed (`Grid::mark_box`); a test digs small bites on chunk edges and corners, redraws only what was marked, and checks it matches drawing everything. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 5 | Some mechs have floating parts, shoulders not connected to the body. Measured along each shoulder's line: SLOWPOKE's joints hung up to 0.35 m clear of its body, SKEDADDLE's and BIG TROUBLE's only grazed it, LONG LARRY's barely reached in. Now where a shoulder reaches less than 0.2 m into the body, a socket runs from inside the body out into the joint, worked out from each model's shape, detailed and plain (`mesh::socket`; drawing only, the arms hang where the sim has them). A test checks every demigod at both detail levels. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 4 | When mechs explode they leave a circle that floats, e.g. one jumping when it explodes. The burn mark took the height it was given: a death in the air gave the mech's own, and a blast laid its burn before the crater was dug under it. Now a burn always lies on the ground where it is, and one on ground that's dug or slides away goes with it. A test kills a mech in the air and digs a crater under a burn. | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 3 | The feet sink too far into the ground. Every chassis's foot was drawn 0.2 m above the foot's point, but their soles (toes included) reach 0.37 to 0.54 m below their own origin, so the feet sat 0.17 to 0.34 m (times the mech's size) into the ground. Now each model's sole is measured when it's built and the foot drawn so its sole is on the ground, detailed and plain (`MechParts::sole`). | 2026-11-30, on `claude/adoring-babbage-2p3dxn` (PR #447) |
| 2 | The arms in the cockpit view point oddly and don't line up with the lasers. They stood at a fixed tilt and the beams left the real muzzles, below the view. Now each barrel aims at the point under the crosshair and your beams leave the barrel tips you see (drawing only; the sim fires as before). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
| 1 | The start menu pops up and immediately closes. (The pause menu: Start, View or Esc in play.) The press that opened it was read again the same frame as RESUME. Now the press is used up (`controls::take_pause`, test). | 2026-11-28, on `claude/adoring-babbage-2p3dxn` |
