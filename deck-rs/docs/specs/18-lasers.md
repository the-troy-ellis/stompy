# Lasers: charge and fire

| | |
|---|---|
| Status | **Built, waiting for the owner to play it** (2026-12-19). The owner: "I think the lasers need to be reworked, they visually clutter the battlefield because they have to stay on to damage the target"; then, of the ways offered: "charge and fire, 2 not applicable anymore. 3 stay as is 4 crack and glow". Reworked 2026-12-27 after the owner played it: "The laser charge needs to be more obvious with more physicality when it fires.  The aiming seems off.  The range of motion for aiming up and down needs to be increased, it feels too restrictive." See "Played: more of it"; waiting for the owner to play that. |
| Milestone | M1 (played, then tuned) |
| Depends on | `00-core.md` (weapons, heat), `01-thunk.md` (two new rows), `beams.rs`, `ai.rs` |

## Summary

A laser was a line held on the target: its damage climbed while it stayed
on (the target's armour melted), so every laser in a fight was a line on
screen, and a big battle was a web of them. Now a laser is **charged and
fired**: hold the trigger and it charges, with a glow at the muzzle and no
beam; let go and it fires one bright lance that's gone in a blink. The
longer it charged, the harder it hits. Where it hits, it cracks, and the
armour glows white, then orange, then dull red, and cools.

The lines on screen go from all the time to a tenth of a second a shot.
What's left to see is on the targets: the glowing spots show who is being
hit, where your eye should be anyway.

## What the owner decided

| Question | Answer | What it means |
|---|---|---|
| 1. Which way? | "charge and fire" | Hold to charge, let go to fire one lance. |
| 2. Should keeping a beam on target still matter? | "not applicable anymore" | Lasers no longer melt armour. Aim matters at the moment you let go. |
| 3. The flamer? | "stay as is" | TOASTER is still a held cone of fire, pouring heat in, with the melt it had. |
| 4. Knock or not? | "crack and glow" | A lance doesn't shove. It cracks, and the spot it hits glows and cools. |

## How it works

- **Hold the energy trigger** (RT, the left mouse button) and every laser
  on the mech charges together.
  - A glow at each muzzle grows with the charge, its colour going white as
    it fills, and it flickers when full.
  - A rising whine, a shiver in the hands that grows with the charge.
  - Heat comes in while it charges, at each laser's heat a second, as it
    did while a beam was on. A full charge held costs no more heat.
- **Let go** and each laser fires one lance from its own muzzle at the aim.
  - Let go before a short minimum (0.15 s) and nothing fires: the charge
    fizzles with a tick, and its heat is spent.
  - The lance is a straight line to whatever it meets first, thick and
    white-hot by the charge, and it thins to nothing in 0.12 s.
  - The shooter: a small kick of the view, a short buzz, the crack.
- **Damage** is the laser's damage a second, times the seconds charged
  (up to its full charge), times 2.25: what a second of beam was worth on
  average over the old three-second melt. So a held second still deals what
  it did on average; the most a shot can deal is a full charge's worth.
- **The hit**: no shove. A crack (a sharp snap with a sizzle in its tail),
  the section's clang, sparks and the body's wobble for the damage, as a
  shell's hit has.
- **The glow**: the spot it hits glows on the armour and moves with it,
  white, then orange, then dull red over 2 s, bigger for a bigger charge.
  A mech shows its four newest.
- **Several lasers** on one mech charge and fire together, each from its
  own muzzle. TOASTER on the same trigger burns while held as it always
  did; the lasers fire when you let go.

## Played: more of it (2026-12-27)

Where this differs from the sections around it, this is what's built.
Damage, charge times and heat are as they were.

- **The charge.** The glow at the muzzles is big from the start, in the
  laser's own colour, and goes white only near full. Sparks are drawn in to
  it. The guns pull back and shiver, the view narrows a little (up to 5%)
  and trembles, the whine is louder. A ring closes round the crosshair from
  below, and beats white when full, with two pips.
- **The fire.** Every arm with a laser slams back; the body rocks and is
  pushed back; the view kicks hard with a blink of white, a deep thump and
  a long buzz. The lance is fatter, white at first and then its own colour,
  and lasts 0.16 s. Your own is drawn thinner, so it doesn't cover what you
  shot. Where it lands it bursts, and throws up ground.
- **Still no shove** on what it hits (answer 4). The push is on the shooter.
- **The cockpit never blinks over a shot**: with a trigger held or just let
  go, the blink waits. It used to shut now and then as you fired.
- **The crosshair is where the shot goes** (bug 19), for every weapon.
- **Looking up and down** goes to 57° up and 52° down (it was 26° and 23°).

## Each laser

Starting values: everything here is for a balance issue after the owner
has played it.

| Laser | Full charge | A full shot | Heat a second charging |
|---|---|---|---|
| BIG ZAPPER | 2 s | 15.8 | 12 |
| LIL ZAPPER | 1.2 s | 5.4 | 6 |
| BLINKY | 1.33 s (its melt was 1.5 times as fast) | 7.8 | 8 |

BLINKY's lance still stutters at 12 Hz while it lasts.

## The AI

The AI charges while it's on target and cool enough, as long as a full
charge takes (shorter on easier difficulties: 50% on EASY to 100% on HARD
as a starting value), and lets go with the aim error it already has. It
lets go early if it loses the target or gets too hot.

## Thunk (`01-thunk.md`)

Two new rows:

- **charge** (a grain every 0.1 s while charging, by how full: no view, a
  shiver in the hands, the rising whine).
- **lance** (firing: a small kick, a light shake, a short bass, a buzz in
  the hands; on the shooter only).

The hit uses **hit** like any shell. Beams no longer "sizzle instead of
jolting": a lance jolts. TOASTER still sizzles.

## Sound

- The charge: a rising saw and sine, from low to high as it fills, through
  a lowpass that opens with it; it holds a steady note when full. It
  replaces the beam's loop for lasers.
- The lance: a crack (a short burst of bright noise and a falling sine),
  smaller for LIL ZAPPER.
- A fizzle: a short tick.

## Not changing

- The melt still belongs to the target; only TOASTER melts now.
- The HUD's MELTING warning stays, for TOASTER.
- The fusion cannon, ANGRY ZAPPER's bolt and the ballistic weapons.

## As built

- **The HUD:** a bar under each laser in the weapons list fills as it
  charges and turns white when full, where shells show their reload.
- **Your own glow** is drawn at the barrels you see in the cockpit, at half
  size, as your beams always were.
- **Mixed triggers:** a mech with lasers and TOASTER on the same trigger
  charges while TOASTER burns. The AI lets go for a frame to fire, which
  pauses TOASTER for that frame. No stock demigod carries both.
- **The stats:** a lance counts as one shot, and a hit as one hit.
- **Measured** in STRESS TEST over the city, 6 s in: the lines across the
  field went from dozens held at once to a few, each for a blink (the
  screenshots in the PR).

## Tests (`crates/sim/tests/sim/lasers.rs`)

1. Holding charges with no lance drawn and no damage; heat comes in while
   charging and stops when full.
2. Letting go fires one lance: damage on the target as the formula says, a
   lance drawn for 0.16 s, the target's glow, no shove.
3. A tap under the minimum fires nothing.
4. A full charge held longer hits no harder.
5. The AI charges and fires at a target in range.
6. Lasers don't melt; TOASTER still does.
7. A lance kicks whoever fires it and doesn't move the target; full is said
   once.
8. On the move, a lance goes where the crosshair is.
9. Something you see over doesn't stop your shot.
10. The aim reaches its limits, up and down.

## Ask

1. Is 2 s to full charge for BIG ZAPPER about right, or should all lasers
   be quicker?
2. Should holding a full charge cost heat, so you can't sit charged
   forever?
3. ~~Should the HUD show the charge (a ring round the crosshair)?~~ Built
   2026-12-27, since the owner asked for a more obvious charge.
4. Is the kick of firing right, or too much with several lasers?
