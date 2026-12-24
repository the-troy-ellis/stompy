//! Moods that last (docs/specs/22-moods-that-last.md): company and deeds make a city devoted,
//! being left alone apathetic, fear indifferent; and what each does to its work and its flame.
use super::*;
use crate::cities::city_game;
use stompy_sim::mood::{self, Act, Heart};
use stompy_sim::raid;

/// You in a demigod of your first city's own kind, `off` m out from its yard, no foes about.
fn at_home(seed: u32, off: f32) -> Game {
    let mut g = city_game(seed);
    let you = g.player;
    for id in 0..g.mechs.len() {
        if id != you {
            (g.mechs[id].alive, g.mechs[id].gone) = (false, true);
        }
    }
    g.seat = Seat::Mech;
    g.raid_next = f32::INFINITY;
    g.build = stompy_sim::print::Build::Place;
    let at = g.crowd.camps[g.cities[0].camp].pos - v3(0., 0., off);
    let m = &mut g.mechs[you];
    (m.x, m.y, m.z, m.speed) = (at.x, g.ter.height(at.x, at.z), at.z, 0.);
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[you]);
    g
}
fn faith(g: &mut Game, c: usize) -> &mut f32 {
    let camp = g.cities[c].camp;
    &mut g.crowd.camps[camp].mood.faith
}
fn act_count(g: &Game, c: usize, f: impl Fn(Act) -> bool) -> usize {
    let camp = g.cities[c].camp;
    let bots = g.crowd.bots.iter();
    bots.filter(|b| b.camp == camp && f(b.act)).count()
}

#[test]
fn company_wins_a_city_over_so_far_and_the_other_is_forgotten() {
    let mut g = at_home(1, 40.);
    assert_eq!(g.cities[0].team, g.cities[1].team);
    *faith(&mut g, 1) = mood::APATHY + 0.01;
    steps(&mut g, &input(), 60 * 30);
    let near = *faith(&mut g, 0);
    assert!(near > mood::START + 0.05, "{near}");
    assert_eq!(mood::heart(&g, 1), Heart::Apathetic);
    // Company alone never makes it devoted.
    *faith(&mut g, 0) = mood::COMPANY - 0.001;
    steps(&mut g, &input(), 600);
    assert!(*faith(&mut g, 0) <= mood::COMPANY);
    assert_eq!(mood::heart(&g, 0), Heart::AtEase);
}

#[test]
fn deeds_make_it_devoted_and_its_flame_jumps() {
    let mut g = at_home(2, 40.);
    *faith(&mut g, 0) = mood::DEVOTED - 0.1;
    let at = g.cities[0].pos;
    g.events.clear();
    mood::victory(&mut g, at);
    steps(&mut g, &input(), 2);
    assert_eq!(mood::heart(&g, 0), Heart::Devoted);
    assert_eq!(sfx_count(&g, "lit"), 1);
    // It stays so a while once you've gone, and is told once.
    let you = g.player;
    g.mechs[you].x += 400.;
    steps(&mut g, &input(), 60 * 60);
    assert_eq!(mood::heart(&g, 0), Heart::Devoted);
    assert_eq!(sfx_count(&g, "lit"), 1);
    // With you gone, some of the idle bow to the furnace.
    assert!(act_count(&g, 0, |a| a == Act::Pray) > 0);
}

#[test]
fn an_apathetic_city_sits_about_and_doesnt_look_up() {
    let mut g = at_home(3, 30.);
    *faith(&mut g, 0) = 0.;
    steps(&mut g, &input(), 90);
    let camp = g.cities[0].camp;
    assert!(act_count(&g, 0, |a| a == Act::Sit) > 0);
    let bots = g.crowd.bots.iter().filter(|b| b.camp == camp);
    for b in bots {
        assert!(b.cheer <= 0.);
        assert_eq!(b.pace, mood::APATHY_PACE);
    }
}

#[test]
fn a_terrorised_city_ends_up_indifferent() {
    let mut g = at_home(4, 40.);
    let camp = g.cities[0].camp;
    mood::felled(&mut g, camp, 5);
    assert!(g.crowd.camps[camp].mood.afraid);
    // You leave, and it gets over it.
    let you = g.player;
    g.mechs[you].x += 500.;
    let mut t = 0;
    while g.crowd.camps[camp].mood.afraid && t < 60 * 300 {
        steps(&mut g, &input(), 60);
        t += 60;
    }
    assert!(!g.crowd.camps[camp].mood.afraid);
    assert_eq!(mood::heart(&g, 0), Heart::Apathetic);
}

#[test]
fn devotion_holds_a_flame_and_apathy_lets_it_sink() {
    // A foe stood at your furnace, and how much of the flame ten seconds costs.
    let cost = |devoted: f32| {
        let mut g = at_home(5, 300.);
        *faith(&mut g, 0) = devoted;
        steps(&mut g, &input(), 2);
        let (o, foe) = (g.cities[0].pos, g.cities[2].team);
        let at = o + stompy_sim::city::yard_dir() * 18.;
        let id = new_mech(&mut g, Ch::Kestrel, foe, at.x, at.z, 0.).unwrap();
        g.mechs[id].ai.still = true;
        steps(&mut g, &input(), 60 * 10 + 5);
        1. - g.cities[0].flame.heat
    };
    let (devoted, ease) = (cost(1.), cost(0.5));
    assert!(devoted > 0.1 && devoted < ease * 0.6, "{devoted} {ease}");
    let mut g = at_home(6, 300.);
    *faith(&mut g, 0) = 0.;
    steps(&mut g, &input(), 60 * 30);
    assert!((g.cities[0].flame.heat - raid::LOW).abs() < 0.01);
}

#[test]
fn the_idle_of_a_devoted_city_still_go_to_work() {
    // Bowing or sitting, they can be sent for rubble.
    for f in [1., 0.] {
        let mut g = at_home(7, 300.);
        *faith(&mut g, 0) = f;
        steps(&mut g, &input(), 60);
        let b = (g.cities[0].buildings.iter())
            .position(|b| b.kind == stompy_sim::print::Kind::Home)
            .unwrap();
        stompy_sim::wreck::crumple(&mut g, 0, b);
        let had = g.rubble.len();
        *faith(&mut g, 0) = f;
        steps(&mut g, &input(), 60 * 60);
        assert!(had > 0 && g.rubble.len() < had, "{had}");
    }
}
