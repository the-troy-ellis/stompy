# The palette look: painted things drawn with a few colours

| | |
|---|---|
| Status | **Specified** (2026-12-25), not built. Prototyped outside the repository and chosen from stills and video. The owner, after the mockups: outlines and big pixels look "too much like borderlands"; light dots on dark buildings look bad; then "Go ahead". |
| Milestone | Alongside (the look), `../roadmap.md` |
| Depends on | `02-look.md` (the dither, the ramps, side paint), `08-buildings.md` |

## Why

The ground and the sky are drawn with nine colours and dots. The demigods,
the robots and the homes aren't: they keep their own smooth colours, a
little dim, and dark ones sink into the dusk. This draws them the way the
ground is drawn, brighter, so they stand out and belong.

## What changes on screen

- **Demigods, robots, homes and everything built** are drawn with a fixed
  set of colours, mixed by dots. Lit sides come out nearly solid, dark sides
  properly dark.
- **Haze** tints a thing's colour first, and the dots draw the result. Now,
  haze punches sky-coloured dots through it, which on a dark building read
  as little lights.

## What doesn't

- The ground and the sky. Smoke, dust and anything glowing (flames, eyes,
  windows, shots): their own colours, as now.
- The cockpit's frame and the readouts. In the mockups a brighter frame
  pulled the eye off the fight.
- Polygon edges: sharp, at the screen's own resolution. No outlines, no big
  pixels. No textures on anything (the lookup below is a table the shader
  reads, not a picture).

## The switch

DEVELOPER, **LOOK**: NOW (the default) or PALETTE. Changes at once, so the
two can be compared standing still. `--look N` for a tools run. The words
are placeholders. With DITHER OFF, PALETTE does nothing.

## The colours

The place's own nine (its ramp, `look.rs`), and these eighteen, the same
everywhere:

| | |
|---|---|
| Blues, dark to light | `161c30` `25324c` `34466e` `6b85ae` `b4c6e4` |
| Golds | `5a4212` `8a6a2a` `c89a2e` `f2dc8a` |
| Rusts | `3a1410` `7a2418` |
| Warm greys | `3a322a` `5e564a` `9c917c` |
| Purples | `4a2270` `9e4cd8` |
| Teal, white | `5ae1d7` `eef2f6` |

First drafts: the owner tunes them on the Deck.

## How a colour becomes dots

For any colour, a **recipe**: sixteen picks from the palette whose average is
that colour, sorted dark to light. The 4x4 dither's sixteen steps choose one.

- **Close colours only.** A pick far from the colour wanted costs extra, so
  walls stay calm instead of mixing blue with gold.
- **Dark colours get no lone dots.** In the darker half, a pick used fewer
  than four times in sixteen joins the main one. One bright dot in sixteen
  is what read as fairy lights.
- **Teal stays in the eyes.** It's drawn solid where a thing is painted teal
  and never mixed into another colour. The prototype still leaves a few teal
  dots on pale blue armour.
- **The light** on these things is brighter and less tinted by the sky, with
  more between lit and unlit, and never falls to black at night.

Recipes are worked out once into a 32 by 32 by 32 table on the graphics chip.
Each pixel then costs a lookup or two.

**Not every frame.** The prototype took 60 to 160 ms to build a table on the
build machine, and it rebuilt whenever the ramp changed. A dusk-to-night
mission changes its ramp all the time. So the tables are built while a match
loads, one for each of its ramps, and while the light blends, the nearer
one's recipes are used with the blended colours.

## Slices

1. **The look, desert first:** the switch, the tables at load, the haze, the
   cockpit left out. The other places work with it but aren't tuned.
   The owner plays it on the Deck. **Nothing further until then.**
2. **If it stays:** calmer dots far off, for the shimmer; night and the
   volcanic plain tuned, both still dark; the ice and the forest looked over.
3. **If it wins:** it becomes the default, and `02-look.md` is rewritten.
   If it loses, it is taken out.

## What it costs

Measured on the prototype before the last three colours were added: how much
of the picture jumps sharply from one frame to the next.

| | Now | Palette |
|---|---|---|
| Flying over a city, dusk | 3.6% | 5.0% |
| The same, night | 0.8% | 1.9% |
| A fight from the cockpit | 1.0% | 1.2% |

So it shimmers more. Whether that bothers anyone on a 7 inch screen is for
the Deck to say. Its speed there isn't known either.

## Acceptance criteria

1. With LOOK on NOW, a tools screenshot of each place is the same, pixel for
   pixel, as before the change.
2. Tests, in `crates/game`: every recipe's average is near its colour; no
   dark recipe holds a pick fewer than four times; no paint but teal has teal
   in its recipe; your paint and theirs
   never share a main colour, lit or unlit, in any place at any time.
3. No table is built during a match (counted in a test or a tools run),
   dusk-to-night included.
4. The cockpit's frame and readouts are the same in both looks.
5. Screenshots of both looks in the PR: a demigod with robots, the city at
   dusk and at night, all four places.
6. STRESS TEST timed in both looks on the build machine. On the Deck: 60
   held in both. **Deck check: open.**

## Ask the owner

1. The haze fix would help the current look too. Only with PALETTE, or in
   both? Taken as only with PALETTE, so NOW stays as it is to compare with.
2. The words on the switch: LOOK, NOW, PALETTE?
