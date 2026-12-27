//! What a city prints of your battle (docs/specs/28-printed-in-dots.md): the biggest thing you
//! did, by the nearest city of yours, as it feels about you.
use super::*;
use crate::cities::city_game;
use stompy_sim::combat::destroy;
use stompy_sim::deeds::{best, feeling, printer, Deed, Did, Feeling};
use stompy_sim::mood::Heart;

fn did(deed: Deed, foe: Ch, at: f32) -> Did {
    Did {
        deed,
        foe: Some(foe),
        at,
    }
}
/// A foe brought down by you, last hit `how`.
fn fell(g: &mut Game, ch: Ch, how: Option<HitBy>) {
    let id = foe(g, ch, 40., 40., 0.);
    g.mechs[id].last_hit = how;
    destroy(g, id, Some(g.player));
}

#[test]
fn how_you_brought_each_down_is_kept() {
    let mut g = flat_game(Ch::Kestrel, 1);
    assert_eq!(best(&g).deed, Deed::Walk);
    fell(&mut g, Ch::Kestrel, None);
    fell(&mut g, Ch::Puncher, Some(HitBy::Punch));
    fell(&mut g, Ch::Kestrel, Some(HitBy::Stomp));
    let all: Vec<_> = g.deeds.iter().map(|d| (d.deed, d.foe)).collect();
    assert_eq!(
        all,
        [
            (Deed::Shot, Some(Ch::Kestrel)),
            (Deed::Punch, Some(Ch::Puncher)),
            (Deed::Stomp, Some(Ch::Kestrel)),
        ]
    );
}
#[test]
fn only_what_you_did_yourself_counts() {
    let mut g = flat_game(Ch::Kestrel, 2);
    let (a, b) = (
        foe(&mut g, Ch::Kestrel, 40., 0., 0.),
        foe(&mut g, Ch::Kestrel, -40., 0., 0.),
    );
    let ally = new_mech(&mut g, Ch::Kestrel, 0, 0., 60., 0.).unwrap();
    destroy(&mut g, a, Some(ally));
    destroy(&mut g, ally, Some(b));
    destroy(&mut g, b, None);
    assert!(g.deeds.is_empty(), "{:?}", g.deeds);
}
#[test]
fn the_oops_button_is_its_own_deed() {
    let mut g = flat_game(Ch::Kestrel, 3);
    let you = g.player;
    let id = foe(&mut g, Ch::Kestrel, 0., 80., 0.);
    let wi = g.p().w.iter().position(|w| w.key == Wpn::Fusion).unwrap();
    // (it can melt less than all of one: one already worn down)
    for hp in &mut g.mechs[id].hp {
        *hp = 1.;
    }
    let mz = center_of(g.p());
    stompy_sim::fusion::fusion_fire(&mut g, you, wi, mz, id);
    steps(&mut g, &input(), 180);
    assert!(!g.mechs[id].alive);
    assert_eq!(best(&g).deed, Deed::Light);
}
#[test]
fn the_biggest_is_printed_and_the_latest_of_two_alike() {
    let mut g = flat_game(Ch::Kestrel, 4);
    g.deeds = vec![
        did(Deed::Shot, Ch::Kestrel, 1.),
        did(Deed::Stomp, Ch::Kestrel, 2.),
        did(Deed::Stomp, Ch::Puncher, 3.),
        did(Deed::Punch, Ch::Kestrel, 4.),
        did(Deed::Light, Ch::Kestrel, 5.),
    ];
    assert_eq!(best(&g), did(Deed::Stomp, Ch::Puncher, 3.));
    g.deeds.retain(|d| d.deed != Deed::Stomp);
    assert_eq!(best(&g).deed, Deed::Light);
    // Lost, they still tell of what you did; of the fall only if there's nothing else.
    let you = g.player;
    destroy(&mut g, you, None);
    assert_eq!(best(&g).deed, Deed::Light);
    g.deeds.clear();
    assert_eq!(best(&g).deed, Deed::Lost);
}
#[test]
fn the_nearest_city_of_yours_prints_as_it_feels() {
    let mut g = city_game(5);
    g.seat = Seat::Mech;
    let c = 1;
    let at = g.cities[c].pos;
    let you = g.pm();
    (you.x, you.z) = (at.x + 900., at.z);
    let near = printer(&g).unwrap();
    let here = g.p().pos();
    for (k, o) in g.cities.iter().enumerate() {
        if o.team == g.p().team {
            assert!(
                (o.pos - here).len() >= (g.cities[near].pos - here).len(),
                "{k}"
            );
        }
    }
    let camp = g.cities[near].camp;
    for (heart, afraid, want) in [
        (Heart::Devoted, false, Feeling::Devoted),
        (Heart::AtEase, false, Feeling::AtEase),
        (Heart::Apathetic, false, Feeling::Apathetic),
        (Heart::Devoted, true, Feeling::Afraid),
    ] {
        let m = &mut g.crowd.camps[camp].mood;
        (m.heart, m.afraid) = (heart, afraid);
        assert_eq!(feeling(&g), want);
    }
}
#[test]
fn with_no_city_its_at_ease_and_a_lost_one_is_remembered() {
    let g = flat_game(Ch::Kestrel, 6);
    assert_eq!((printer(&g), feeling(&g)), (None, Feeling::AtEase));
    let mut g = city_game(6);
    let (mine, them) = (g.p().team, 1);
    for c in 0..g.cities.len() {
        let camp = g.cities[c].camp;
        if g.cities[c].team == mine {
            g.crowd.camps[camp].mood.heart = Heart::Devoted;
            stompy_sim::raid::capture(&mut g, c, them);
        }
    }
    assert_eq!((printer(&g), feeling(&g)), (None, Feeling::Devoted));
}
