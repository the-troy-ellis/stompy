# The walk at home

| | |
|---|---|
| Status | **Built** (2026-12-31), a test for the owner to play. The owner: "I want the walking to be different when in the city. The outside walking is combat walking but in the city it should be more animated and expressive." The film they named is a feeling to aim for, never a thing to copy. Deck check: open. |
| Milestone | None yet, as `30-outside-at-home.md`: a test. |
| Depends on | `30-outside-at-home.md` (being out), `03-anim.md` (drawn-only motion), `12-mech-drive.md` (the legs) |

## The idea

In a fight it's a weapon that walks. At home it's somebody. **You should be able to tell what it's
thinking from behind, with no face in view.** Its whole top half is its head, so the head does the talking.

It only happens while you're outside it. In the cockpit, outside the city, and for every demigod with
nobody in it, the walk is the one there is now.

![Before, and now](31-walk/before-and-now.png)

## What changes

1. **Up on its toes.** In a fight it walks low, knees bent. At home it stands tall and picks its feet up:
   shorter, higher, quicker steps, with a spring in them.
2. **It waddles.** Its hips rock over each planted foot and its head follows late. Its arms swing loose.
3. **It feels every start and stop.** Setting off, it dips and its top half gets left behind. Stopping, it
   tips forward over its toes, rocks back, and settles. Drawn only: it sets off as quickly as it did.
4. **It's nosy.** Walking, it turns its head to a robot or a home it's passing, then back to where it's
   going. Standing, it bends down to a robot with its head on one side, then on the other. Or it looks up
   at a home, or at its own two guns, as if somebody else had put them there.
5. **It tiptoes** past robots near its feet: knees up, arms out, softer steps.
6. **You move, it drops everything.** Nothing here ever makes the stick wait.

Each has its own way with it:

| | |
|---|---|
| BARRY | Cheerful. A bounce and a waddle |
| SKEDADDLE | A bird. Quick high steps, quick looks, head right over |
| BIG TROUBLE | Struts. The most bounce, the most swing |
| LONG LARRY | A wader. Very high, careful knees, slow long looks |
| PURPLE PUNCHER | Rolls side to side, big arms swinging |
| SLOWPOKE | Hardly bounces. Rocks like a boat, and takes its time to look |

## What must hold

- Feet never slide, and no leg is drawn past its reach.
- It sets off, turns and stops exactly as quickly as before (`stroll.rs`'s tests).
- Going in, all of it is gone by the time the iris opens in the cockpit.
- The thunk stays: a footfall is still a footfall, except on tiptoe.

## As built

- `crates/sim/src/jaunt.rs`: each demigod's `Jaunt` (all its numbers in one place), what it does to the
  legs (`gait::gait_of`, `stride_of`), what it notices, and tiptoe. `Mech::jaunt` is how far into this walk
  it is: in over 0.4 s once you're out, gone in 0.25 s.
- `crates/sim/src/stroll.rs`: when it looks, and for how long. Setting off, stopping and running drop it.
- `crates/game/src/jaunt.rs`: hips, head and arms, drawn only, on springs. Its hips never go higher than
  its legs reach.
- Its pupils go wide, and to what it's looking at (`pupil.rs`).
- Sound: two short servo notes as it bends to a robot, lower the bigger it is. Footfalls are 55% softer on
  tiptoe, thump and dust too.
- Tools: `--home-walk` with `--city-test --home ROUND DOWN`: a set walk with stops, the view held still.
- Tests: `crates/sim/tests/sim/stroll.rs` (only at home and only yours; it sees a robot, turns to it, and
  drops it when you move; tiptoe) and `jaunt.rs`'s own (legs within reach, some spring and waddle in every
  one, all gone in the cockpit).

All the amounts are first values, for feel.

## Ask the owner

1. Which of the six has the right amount, and which has too much?
2. Does it look about too often, or not enough?
3. Your other demigods, standing about at home with nobody in: this walk too, or stiff as they are?
   (`../vision.md`: one without you is a working machine. Left stiff for now.)
