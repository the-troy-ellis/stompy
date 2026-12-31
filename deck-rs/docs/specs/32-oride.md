# ORIDE: a demigod that hops (a test)

The owner, 2026-12-31, of the clips of it walking and hopping: "Its a good start.  Can oride also
walk?", then "Go ahead and build oride so i can test it".

One of the ten new demigods being thought about (its trait is joy; its sign, NO RIDERS, is worn
down to its name), built far enough to drive. It stands apart from the six: Free Play's ORIDE TEST
is the only way in. No city makes it, nobody else drives one, PICK A MECH doesn't list it.

What the test is for: **is going from a walk to a hop and back under the stick any good?**

## How it goes

- A gentle push on the stick and it **walks**, swinging over each foot,
  up to `hop::WALK_V`. Slow enough that it steps round homes, as every careful demigod does.
- A hard push and it **hops**: it squats, then springs off both feet, and keeps bounding while the
  stick stays hard over. Eased off, it lands, soaks it up and walks on.
- At home, outside it, the stick walks it and holding the dash (run) makes it hop.
- **Stood still it sits low, slung between its knees. The faster it goes, the more it stands up out
  of them** (the owner, 2026-12-31: "as it increases in speed the head would raise up to allow for a
  better gait and would bob and sway"): 2 m up at a walk (`hop::TALL_WALK`), 3.4 m at full speed
  (`TALL_HOP`), its knees swinging back behind it as it does. Stopping, or winding up to JUMP, it
  sinks again.
- It rises over the foot that's down and dips between steps, and swings over that foot; hopping, it
  swings to one side, then the other. The view from inside does too.
- It hops the way the stick points, ahead, sideways or back. Its body doesn't twist over its legs:
  it all faces the aim, as SLOWPOKE does.
- JUMP is its springs, not jets: hold and it squats and shivers, let go and it leaps, landing on
  things as anyone's blast-off does. No fire.
- One leg gone, it can't hop; it hobbles.

## How it's done

`sim/src/hop.rs`. A hop is ground, then air:

- **Down**: it lands with its legs long and its hull sinks onto its springs, as fast as it was
  falling, slowing to a stop at the bottom.
- **Up**: the springs throw the hull up again till it's going at `HOP_V`, and off it goes.
- **Air**: a fall like any other (the same gravity). Its feet are left behind, tuck, and swing
  through to where it's going to come down.

So the hull's height never jumps and never changes speed all at once, and the eye, which rides in
the hull, goes with it. The feet are planted for all of the ground part (feet never slide); its
speed is pushed only from the ground, and hardly changes in the air.

Its shins are a sleeve on a rod (`hop::shin`): they shorten as a leg folds right up, so its knees
stay up over it.

The test starts out past the last shack with open ground ahead, so there's room to hop.

It lands where the ground is, not snapped down to it. Coming down among homes it flattens them, as
anything falling on them does.

## Stand-ins

Its hit points, weight, heat and leap are BARRY's. Its guns are two LIL ZAPPERS.
Its cockpit is BARRY's head. It can't be knocked over yet. None of these are choices.

Two robots ride on its deck, loose, so they leave it at the top of a hop. They're only drawn.

## Ask the owner

1. Is the switch from walking to hopping in the right place on the stick?
2. From inside, is the hopping good, or too much?
3. Stood still its eye is low, about 3 m up, under the homes' roofs, and it rises as it goes. Good,
   or should it stand taller at rest too?
4. Heavy enough, or too floaty?

Deck check: open.
