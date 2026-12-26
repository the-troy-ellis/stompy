# The demo

The owner (2026-12-24): "Can you make a demo level that shows off the
gameplay".

One guided match, about five minutes, that shows the whole loop once: you
guard a city, it feeds you a bigger body, and you take the next city with
it. Somebody who has never seen the game can finish it. DEMO is the first
line of the main menu, developer mode or not (a placeholder name).

## The story

| Goal | What you do | What it shows |
|---|---|---|
| 1 Walk | You start in BARRY, 130 m from your city. Walk home. | Walking, the footfalls, tiny robots cheering you |
| 2 Shoot | A SKEDADDLE comes at the city. Shoot it. | Charged lasers, the cannon, parts coming off |
| 3 Dig | Go up to the surgeon, step into the digger, dig a chunk of ore bare. | Hopping bodies, tunnels, robots coming for the ore |
| 4 The big one | The surgeon finishes printing a PURPLE PUNCHER. Step into it. | The furnace, the printing, a demigod walking out |
| 5 Ember | Stand still by your furnace. | What a flame is |
| 6 Raid | Walk to the rival's city, BARRY behind you, punch the guards, put its flame out, light yours. | The wrecking ball, homes breaking, taking a city |

Then every flame is yours, the robots cheer, and it's over.

## Rules

- **The game's own rules.** Nothing is scripted that play doesn't do: the
  demo only sets the place out and says what's next. Every number is play's
  except those under *Set out for it*.
- **You can't get stuck.** The line on the screen comes from where you are,
  not from a list: in the wrong body, it says how to get to the right one.
  Lose your demigod and you're up at the surgeon; with no other in reach the
  temple makes one, and the line says to wait.
- **No clock.** The rival sends no raids.
- **One line at a time,** low in the view, with the buttons for it under it
  (the pad's or the keys'), and how far and which way it is. A goal done is a
  chime and a thump.

## Set out for it

Starting values, all in `crates/sim/src/tour.rs`:

- One place, always the same: the dusk desert, one seed, EASY.
- Your city 130 m ahead of you, the rival's 330 m past it.
- One chunk of ore by your city with its top showing, not bare enough to work
  yet; a small one beside it, and a big one deeper.
- Your temple makes nothing until you go for the digger. It then prints up to
  the last third, and finishes once the ore is bare, so you see it done. The
  one you're waiting for prints quicker than play's.
- Your furnace never drops below what the next thing needs.
- The rival has a SLOWPOKE, slow enough to catch, and a SKEDADDLE. They stand
  until you come for the city. The line points only at one still by its
  furnace: one that has run off isn't worth chasing. And it has a city
  nobody visits: apathetic, so its flame burns low (spec 22).

## As built

`Game::tour` (none outside the demo): the goal you're on. `tour::step` runs
after the cities; `tour::tip` is what to say now, and where. The lines are in
`data/names.rs`, the buttons in the HUD. "Tour" in the code, because "demo"
was already the tools' pilot.

- `crates/sim/tests/sim/tour.rs` plays it from start to end with the sticks
  and buttons only, and checks losing your demigod, and that the temple waits.
- `--tour` starts it for the tools; `--tour-at K` starts it at goal K
  (0 to 5; 6 is the end).

Played by the owner on the Deck, 2026-12-26: "ok, it wasn't always clear what
the directions were referring to and there wasn't a ton of visual feedback
that things were going right when you were doing the right thing ie lighting
the flame". What the line is about now glows, and a furnace fills as you work
at it (`25-the-glow.md`). The rest of what those notes ask for is listed there.

## Ask the owner

1. What is it called?
2. Is it the right length? A scripted player that never looks round takes
   about three minutes; somebody new, I'd guess five or six.
3. Should it end on the city taken, or go on into CITY with both cities yours?
4. Every line in it is a draft: which would you word differently?
