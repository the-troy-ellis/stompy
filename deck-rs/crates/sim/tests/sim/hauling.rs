//! What a broken storey costs and gives back (docs/specs/17-breaking-buildings.md, parts 3 and 4;
//! docs/specs/13-furnace-and-surgeon.md, part 4): robots carry the rubble, the flattened and the
//! pieces of fallen demigods to the furnace; the surgeon mends what stands, and on AUTO the city
//! puts back what it lost; breaking your own homes scares your city.
use super::breaking::*;
use super::*;
use stompy_sim::bite::{self, Struck};
use stompy_sim::crowd::Job;
use stompy_sim::haul::{self, Load};
use stompy_sim::print::{self, Build, Kind, STOREY_HP};
use stompy_sim::wreck;

/// A town with you well out of it, its homes to be placed by you, and no metal.
fn quiet(seed: u32) -> (Game, usize) {
    let (mut g, c) = town(seed);
    let at = g.cities[c].pos + v3(0., 0., -260.);
    stand(&mut g, at, PI);
    g.build = Build::Place;
    g.cities[c].furnace.metal = 0.;
    (g, c)
}
/// Runs till `done`, at most `secs`; whether it was.
fn until(g: &mut Game, secs: usize, done: impl Fn(&Game) -> bool) -> bool {
    for _ in 0..secs * 60 {
        if done(g) {
            return true;
        }
        steps(g, &input(), 1);
    }
    done(g)
}

#[test]
fn rubble_and_the_flattened_go_into_the_furnace() {
    let (mut g, c) = quiet(1);
    // (nothing made, so what goes in stays)
    for b in g.cities[c].buildings.iter_mut() {
        b.making = 0.;
    }
    let b = home_on(&g, c, 0);
    let n = stompy_sim::factory::people(&g, c);
    wreck::give_way(&mut g, c, b, 2, None);
    let flat = |g: &Game| {
        let f = |b: &&stompy_sim::crowd::Bot| b.job == Job::Flat;
        g.crowd.bots.iter().filter(f).count()
    };
    assert_eq!(flat(&g), 1, "one was in it");
    assert_eq!(stompy_sim::factory::people(&g, c), n - 1);
    assert_eq!(g.rubble.len(), wreck::RUBBLE);
    let was = g.cities[c].furnace.fed;
    let mut kin = false;
    for _ in 0..60 * 120 {
        steps(&mut g, &input(), 1);
        let has = |b: &stompy_sim::crowd::Bot| b.carry && matches!(b.load, Load::Kin { .. });
        kin |= g.crowd.bots.iter().any(has);
    }
    assert!(g.rubble.is_empty(), "all of it fetched: {}", g.rubble.len());
    assert!(kin, "and the flattened one");
    let fed = g.cities[c].furnace.fed - was;
    let want = wreck::RUBBLE as f32 * wreck::RUBBLE_METAL + haul::KIN_METAL;
    assert!((fed - want).abs() < 0.01, "{fed} metal, not {want}");
    assert_eq!(g.crowd.camps[g.cities[c].camp].ore, 0, "none of it ore");
}

#[test]
fn what_lies_out_of_reach_stays() {
    let (mut g, c) = quiet(2);
    let o = g.cities[c].pos;
    let far = o + v3(stompy_sim::city::REACH + 8., 0., 0.);
    g.rubble.push(wreck::Rubble {
        pos: v3(far.x, g.ter.height(far.x, far.z), far.z),
        v: V3::ZERO,
        yaw: 0.,
        tilt: 0.,
        size: 1.,
        seed: 1,
        id: 0,
        rest: true,
        metal: 2.,
    });
    steps(&mut g, &input(), 60 * 40);
    assert_eq!(g.rubble.len(), 1);
}

#[test]
fn the_surgeon_cuts_up_a_fallen_demigod() {
    let (mut g, c) = quiet(3);
    let at = g.cities[c].pos + stompy_sim::city::yard_dir() * 34.;
    let id = new_mech(&mut g, Ch::Kestrel, 1, at.x, at.z, 0.).unwrap();
    stompy_sim::combat::destroy(&mut g, id, None);
    assert!(until(&mut g, 10, |g| !g.wrecks.is_empty()));
    let was = g.cities[c].furnace.fed;
    assert!(until(&mut g, 60, |g| g.wrecks.is_empty()), "all cut up");
    let want = print::pieces(Ch::Kestrel) as f32 * print::CUT_METAL;
    let fed = |g: &Game| g.cities[c].furnace.fed - was;
    let all = until(&mut g, 180, |g| fed(g) >= want);
    assert!(all, "{} metal of {want}", fed(&g));
}

#[test]
fn the_surgeon_mends_what_stands_for_a_little_metal() {
    let (mut g, c) = quiet(4);
    let b = home_on(&g, c, 1);
    let at = g.cities[c].buildings[b].pos;
    let what = Struck::Storey { c, b, k: 1, p: 4 };
    bite::strike(&mut g, what, at, v3(1., 0., 0.), 14., false, 0);
    let f = g.cities[c].buildings[b].floors[1];
    assert!(f.holes != 0 && f.dents != 0 && f.burn > 0.);
    // With no metal it waits.
    g.rubble.clear();
    steps(&mut g, &input(), 60 * 6);
    assert!(g.cities[c].buildings[b].hurt());
    let n = g.cities[c].buildings[b].floors.len();
    let whole = |g: &Game| !g.cities[c].buildings[b].hurt();
    g.cities[c].furnace.metal = 200.;
    assert!(until(&mut g, 40, whole), "mended");
    let bd = &g.cities[c].buildings[b];
    let f = &bd.floors[1];
    assert!(f.hp == STOREY_HP && f.holes == 0 && f.dents == 0 && f.burn == 0.);
    assert_eq!(bd.floors.len(), n, "mended, not added to");
    let spent = f.plate.iter().sum::<f32>();
    assert_eq!(spent, 0., "as good as new");
}

#[test]
fn a_hurt_temple_is_mended_too() {
    let (mut g, c) = quiet(5);
    let b = print::temple(&g, c).unwrap();
    g.cities[c].buildings[b].making = 0.;
    let what = Struck::Temple { c, b };
    let at = g.cities[c].buildings[b].pos;
    bite::strike(&mut g, what, at, v3(1., 0., 0.), 150., false, 0);
    // (three demigods standing already, or the arm would be printing one)
    for k in 0..stompy_sim::factory::DEMIGODS {
        let id = new_mech(&mut g, Ch::Kestrel, 0, 300. + 20. * k as f32, 300., 0.).unwrap();
        g.mechs[id].ai.still = true;
        g.cities[c].made.push(id);
    }
    g.cities[c].furnace.metal = 400.;
    let whole = |g: &Game| !g.cities[c].buildings[b].hurt();
    assert!(until(&mut g, 60, whole));
}

#[test]
fn on_auto_a_lost_storey_comes_back_and_on_place_it_stays_lost() {
    for (build, back) in [(Build::Auto, true), (Build::Place, false)] {
        let (mut g, c) = quiet(6);
        g.build = build;
        g.cities[c].furnace.metal = 1e4;
        let b = home_on(&g, c, 0);
        let n = g.cities[c].buildings[b].floors.len();
        wreck::crumple(&mut g, c, b);
        assert_eq!(g.cities[c].buildings[b].lost as usize, n);
        steps(&mut g, &input(), 60 * 5);
        assert_eq!(g.cities[c].buildings[b].storeys, 0, "not straight away");
        steps(&mut g, &input(), 60 * 75);
        let bd = &g.cities[c].buildings[b];
        let now = bd.printed.floor() as usize;
        assert_eq!(now, if back { n } else { 0 }, "{build:?}");
        assert_eq!(bd.lost as usize, n - now);
    }
}

#[test]
fn breaking_your_own_homes_scares_your_city() {
    let (mut g, c) = town(7);
    let camp = g.cities[c].camp;
    let b = home_on(&g, c, 1);
    before(&mut g, c, b, 40.);
    let broke = |g: &mut Game, by: MechId| {
        let b = home_on(g, c, 2);
        let what = Struck::Storey { c, b, k: 0, p: 1 };
        let at = g.cities[c].buildings[b].pos;
        bite::strike(g, what, at, v3(0., 0., 1.), STOREY_HP + 1., true, by);
        g.cities[c].buildings.remove(b);
    };
    let foe = new_mech(&mut g, Ch::Kestrel, 1, 400., 400., 0.).unwrap();
    let many = stompy_sim::mood::limit(&g, camp) as usize;
    for _ in 0..many + 1 {
        broke(&mut g, foe);
    }
    assert!(!g.crowd.camps[camp].mood.afraid, "it wasn't you");
    let you = g.player;
    broke(&mut g, you);
    assert!(!g.crowd.camps[camp].mood.afraid, "once is forgiven");
    for _ in 0..many + 1 {
        broke(&mut g, you);
    }
    assert!(g.crowd.camps[camp].mood.afraid);
}
#[test]
fn a_city_never_loses_its_last_robots_to_falling_homes() {
    let (mut g, c) = quiet(8);
    while let Some(b) = (0..g.cities[c].buildings.len()).find(|&b| {
        let bd = &g.cities[c].buildings[b];
        bd.kind == Kind::Home && bd.standing() > 0
    }) {
        wreck::crumple(&mut g, c, b);
    }
    assert!(stompy_sim::factory::people(&g, c) >= 6);
}
