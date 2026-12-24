# 21: Raids and embers

**Status:** written and built 2026-12-24 (the owner, asked what comes next for
the cities once homes break and mend: "Rival raids"). Not yet played. Deck
check: open.

## What the owner has said

- "Capturing another city would involve extinguishing their furnace flame and
  lighting your own in it."
- "Yes, devotion as defence, carry the ember."
- "Take a city for good if the right conditions are reached" (2026-12-21).
- A map is won when every furnace on it is yours.

The conditions were proposed in `../vision.md` and are built as proposed. All
the numbers here are starting values.

## Taking a city

1. **Take an ember.** Stand still by your own furnace (within 22 m of its
   middle) for 2 s, its flame at least half up. It costs 10 metal and rides on
   your demigod's back, burning in your colour. If the demigod falls, the
   ember goes out.
2. **Clear the defenders.** While one of the city's demigods is on its feet
   within 60 m of the furnace, the flame can't be hurt.
3. **Stamp the flame out.** Stand by their furnace. Every 2 s your demigod
   stamps, sparks jump out of the mouth and the flame drops by a tenth: 20 s in
   all. A frightened city's drops by 0.15, about 14 s; a
   devoted one's by half as much (`22-moods-that-last.md`). Leave, and it climbs
   back over 40 s.
4. **Light yours.** With an ember, stay 3 s by the cold furnace. It catches
   with a whoomp and the city is yours, in your colour.

**No ember, and the city is only knocked back.** Its furnace is cold: nothing
is printed, made or mended. Once no raider is standing by it, its robots get
the flame going again in 60 s.

**A city just taken starts afraid** (`../vision.md`), and its flame is a third
up. Its homes, robots and metal are all yours. Its demigods aren't: they fight
on for their old side.

## Their raids

- The rival city starts with two demigods at home, and any foes picked in Free
  Play belong to it too.
- **It makes the lightest demigod that isn't yours** (it used to be the
  heaviest), and with fewer than two standing its temple gets the metal before
  its homes. Otherwise it took over 20 minutes to replace one, and there was
  one raid a game. Left alone for 20 minutes, it now raids two or three times
  (`raid_20_minutes`, in `raids.rs`).
- After 4 minutes, then every 5, if at least two are fit (70% whole), at home
  and not in a fight, up to three set out for the nearest city that isn't
  theirs. One takes an ember first, if the furnace has the metal.
- One hurt below 35% goes home to mend. With the flame out and no ember among
  them, they all go home.
- When they're within 220 m of a city of yours: an alarm, "Raiders inbound.",
  and the city is marked on your screen.
- **Defenders come running:** up to three of a city's free demigods, from
  within 500 m, go to it when a foe is within 150 m. Theirs do the same when
  you raid.
- **Demigods with nothing to do walk round their city**, 80 to 120 m out,
  instead of wandering the map. They notice foes within 220 m, give up one they
  haven't seen for 25 s, and turn back 260 m from home. Before this, both
  sides' guards saw each other across the map and had killed each other off
  before the first raid.

**What it does to a city.** Measured again, 24 minutes, a chunk bared every 3,
you only watching, two seeds (`city_24_minutes`): your first city has 14 and 21
robots and 111 and 140 ore home, against 32 and 30, and 211 and 202, before
there were raids. The rival has made 6 demigods to your 0 and 1, since it puts
its temple first when short of guards and yours doesn't. (Ask 6.)

## Your raids

You go yourself, in a demigod. **Taking an ember calls the others:** those of
yours within 100 m that aren't busy follow you, and fight what they meet, till
the ember is lit or lost, or you go back up. Sending a raid from the surgeon
without going is for later (standing orders, M4).

## Winning and losing

- Every furnace yours: "Every flame is yours." Every city cheers, and the game
  goes on.
- Your last flame gone, and nobody of yours carrying an ember: it's over.

## How you see it

No meter. The flame is the meter: a ring of blue tongues for yours, gold for
theirs, that shrinks as it's stamped down. Smoke pours out when it's cold.
Taken, the whole city changes to its new side's colour. In the cockpit a line
at the top says what standing there is doing (STAMPING IT OUT, DEFENDERS NEAR,
LIGHTING IT). The furnaces are on the radar as squares in green or
red, at its rim when far off.

## As built

`raid.rs` is the flames, embers, orders and raids; `ai.rs` walks where the
orders say and fights any foe within 130 m on the way. Feel rows: ember, douse
(each stamp), flameOut, lit. Sounds: those and an alarm. Tests: `raids.rs`.
To look at it: `--raid-look 0`, `1` or `2`. The stress test leaves raids out,
so its city never goes cold.

**NAMING** (placeholders, the owner's to pick): the lines "Raiders inbound.",
"Ember aboard. Do not fall over.", "Ember out.", "Flame out.", "Flame relit.",
"City taken.", "City lost.", "Every flame is yours." and "No flames left."

## Not in this pass

- Cold furnaces lying about the map, and more than one rival.
- Raiding a city's tubes or ore.
- The AI doesn't pick what to break on the way. It breaks what's in its path.

## Ask

1. Is 20 s of stamping right, or should it be something you do (stomps on the
   button, say) rather than standing there?
2. Should the ember cost more than 10 metal?
3. Should losing your last flame end the game?
4. Should a demigod you beat in its own city change sides when you take it?
5. First raid at 4 minutes, then every 5: too soon, too often?
6. Should your temple also get the metal first when a city is short of
   guards, as the rival's does?
