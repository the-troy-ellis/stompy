//! The Hall of Legends' records (docs/specs/29-legends.md).
use super::*;
use stompy_sim::combat::destroy;
use stompy_sim::records::{enter, Feat, Odd, Odds, Record};

/// A battle won against `n`, all of them stood on, in `time`.
fn won(n: usize, time: f32) -> Game {
    let mut g = flat_game(Ch::Kestrel, 1);
    for k in 0..n {
        let id = foe(&mut g, Ch::Jackal, 40. + k as f32 * 30., 0., 0.);
        g.mechs[id].last_hit = Some(HitBy::Stomp);
        let you = g.player;
        destroy(&mut g, id, Some(you));
    }
    (g.won, g.time) = (true, time);
    g
}
fn best(r: &[Record; 6], f: Feat) -> Option<f32> {
    r[f.i()].best
}

#[test]
fn a_better_battle_takes_the_record_and_a_worse_one_doesnt() {
    let mut r = [Record::default(); 6];
    let told = enter(&mut r, &won(3, 90.));
    assert!(told.iter().all(|(_, was)| was.best.is_none()));
    assert_eq!(best(&r, Feat::Stood), Some(3.));
    assert_eq!(best(&r, Feat::Quick), Some(90.));
    assert_eq!(r[Feat::Quick.i()].who, Some(Ch::Kestrel));
    // Slower, and one fewer.
    assert!(enter(&mut r, &won(2, 60.)).is_empty(), "too few to count");
    assert!(enter(&mut r, &won(3, 91.)).is_empty(), "slower");
    let told = enter(&mut r, &won(3, 60.));
    assert_eq!(told.len(), 1, "{told:?}");
    assert_eq!((told[0].0, told[0].1.best), (Feat::Quick, Some(90.)));
    assert_eq!(best(&r, Feat::Quick), Some(60.));
}
#[test]
fn every_fall_is_counted_and_nobody_is_told() {
    let mut r = [Record::default(); 6];
    for k in 1..=3 {
        let mut g = flat_game(Ch::Kestrel, 2);
        let you = g.player;
        destroy(&mut g, you, None);
        assert_eq!(g.fell, 1);
        assert!(enter(&mut r, &g).is_empty());
        assert_eq!(best(&r, Feat::Fell), Some(k as f32));
    }
    assert_eq!(best(&r, Feat::Hurt), None, "only in a win");
}
#[test]
fn only_your_own_shove_counts() {
    let mut g = flat_game(Ch::Puncher, 3);
    // It hits you: that's its shove, not yours.
    let id = foe(&mut g, Ch::Puncher, 0., 9., PI);
    let you = g.player;
    melee_press(&mut g, id);
    steps(&mut g, &input(), 60);
    assert!(sfx_count(&g, "punch") > 0, "it swung");
    assert_eq!(g.mechs[you].last_hit, Some(HitBy::Punch), "and hit");
    assert_eq!(Feat::Shove.of(&g), None);
}
#[test]
fn the_odd_things_are_yours_alone_and_add_up() {
    let mut g = flat_game(Ch::Puncher, 5);
    let id = foe(&mut g, Ch::Puncher, 0., 200., PI);
    let you = g.player;
    // A walk, a punch at nothing, and too much heat: and the foe's own of each aren't yours.
    let walk = Input { thr: 1., ..input() };
    melee_press(&mut g, you);
    melee_press(&mut g, id);
    steps(&mut g, &walk, 240);
    let feet = g.odds.get(Odd::Steps);
    assert!((4. ..40.).contains(&feet), "{feet}");
    assert_eq!(g.odds.get(Odd::Air), 1.);
    assert_eq!(g.odds.get(Odd::Naps), 0.);
    (g.mechs[you].heat, g.mechs[id].heat) = (120., 120.);
    steps(&mut g, &input(), 30);
    assert_eq!(g.odds.get(Odd::Naps), 1.);
    // Put with an older lot: counts add, the longest is the longest.
    let mut all = Odds::default();
    all.note(Odd::Lie, 9.);
    all.note(Odd::Naps, 3.);
    let mut more = g.odds;
    more.note(Odd::Lie, 4.);
    all.bank(more);
    assert_eq!((all.get(Odd::Lie), all.get(Odd::Naps)), (9., 4.));
}
#[test]
fn a_lie_down_lasts_till_you_get_up() {
    let mut g = flat_game(Ch::Kestrel, 6);
    let you = g.player;
    stompy_sim::down::knock_down(&mut g, you, [0., 1.]);
    steps(&mut g, &input(), 240);
    assert_eq!(g.odds.get(Odd::Lie), 0., "still down");
    for k in 0..600 {
        let jets = k % 8 < 4;
        let i = Input { jets, ..input() };
        steps(&mut g, &i, 1);
    }
    assert!(g.p().down.is_none());
    let lay = g.odds.get(Odd::Lie);
    assert!((3. ..14.).contains(&lay), "{lay}");
}
