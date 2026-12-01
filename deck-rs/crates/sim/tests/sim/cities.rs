//! Cities and their cranes (10-city.md).
use super::*;

// --- Cities and their cranes (docs/specs/10-city.md) -------------------------------------------
use stompy_sim::city::{self, REACH};

pub(crate) fn city_game(seed: u32) -> Game {
    let mut g = flat_game(Ch::Kestrel, seed);
    city_mode(&mut g);
    g.events.clear();
    g
}

pub(crate) fn press(f: impl Fn(&mut Input)) -> Input {
    let mut i = input();
    f(&mut i);
    i
}

pub(crate) fn crane(g: &Game) -> &city::Crane {
    &g.cities[g.crane().unwrap()].crane
}

/// The hook brought down onto boulder `b` and A pressed.
pub(crate) fn hook_onto(g: &mut Game, b: usize) {
    let at = g.boulders[b].pos;
    let r = g.boulders[b].r(city::ore_in(g, b));
    let c = g.crane().unwrap();
    let cr = &mut g.cities[c].crane;
    cr.trolley = v3(at.x, cr.top().y, at.z);
    cr.hook = at + v3(0., r + 0.5, 0.);
    (cr.cable, cr.tv, cr.hv) = (cr.trolley.y - cr.hook.y, V3::ZERO, V3::ZERO);
    update(g, &press(|i| i.jets = true), DT);
    update(g, &input(), DT);
}

pub(crate) fn reachable_boulder(g: &Game) -> usize {
    let base = crane(g).base;
    (0..g.boulders.len())
        .find(|&b| {
            let d = hypot2(g.boulders[b].pos.x - base.x, g.boulders[b].pos.z - base.z);
            d < REACH - 2. && d > city::NEAR + 2.
        })
        .expect("a boulder under the jib")
}

#[test]
fn a_city_game_starts_up_at_your_first_crane() {
    let g = city_game(3);
    assert_eq!(g.seat, Seat::Crane(0));
    assert_eq!(g.cities.len(), 3);
    let mine = g.cities.iter().filter(|c| c.team == g.p().team).count();
    assert_eq!(mine, 2, "two of yours and a rival");
    assert_eq!(
        g.cities[0].kind,
        g.p().key(),
        "your first city makes what you picked"
    );
    assert!(g.crowd.camps.len() == 3 && !g.boulders.is_empty());
}

#[test]
fn the_trolley_runs_with_momentum_and_stays_under_the_jib() {
    let mut g = city_game(5);
    let top = crane(&g).top();
    // Full stick for long enough to hit the end stop.
    for _ in 0..600 {
        update(&mut g, &press(|i| i.thr = 1.), DT);
        let t = crane(&g).trolley;
        let d = hypot2(t.x - top.x, t.z - top.z);
        assert!((city::NEAR - 1e-3..=REACH + 1e-3).contains(&d), "{d}");
    }
    // Back the other way, then let go: it coasts on, then stops.
    steps(&mut g, &press(|i| i.thr = -1.), 90);
    let (at, v) = (crane(&g).trolley, crane(&g).tv.len());
    assert!(v > 10., "up to speed: {v}");
    steps(&mut g, &input(), 20);
    assert!((crane(&g).trolley - at).len() > 2., "it coasts");
    steps(&mut g, &input(), 120);
    assert!(crane(&g).tv.len() < 1e-3, "and stops");
}

#[test]
fn the_hook_swings_past_the_trolley_when_it_stops() {
    let mut g = city_game(5);
    steps(&mut g, &input(), 120); // hanging still
    steps(&mut g, &press(|i| i.thr = -1.), 80);
    steps(&mut g, &input(), 60);
    let mut most: f32 = 0.;
    for _ in 0..180 {
        update(&mut g, &input(), DT);
        let (t, h) = (crane(&g).trolley, crane(&g).hook);
        most = most.max(hypot2(h.x - t.x, h.z - t.z));
    }
    assert!(
        most > 1.5,
        "it swings on after the trolley stops: {most} m out"
    );
    let cr = crane(&g);
    assert!(
        (cr.hook - cr.trolley).len() <= cr.cable + 1e-3,
        "never past the cable"
    );
}

#[test]
fn the_crane_lifts_a_boulder_and_drops_it_with_a_thunk() {
    let mut g = city_game(7);
    let b = reachable_boulder(&g);
    let (spot, ore) = (g.boulders[b].spot, city::ore_in(&g, b));
    hook_onto(&mut g, b);
    assert_eq!(crane(&g).load, Some(b));
    assert_eq!(
        g.crowd.spots[spot].left, 0,
        "off the ground its ore goes with it"
    );
    assert_eq!(city::ore_in(&g, b), ore);
    // Up, along, and let go from high.
    steps(&mut g, &press(|i| i.missile = true), 150);
    let lifted = g.boulders[b].pos;
    steps(&mut g, &press(|i| i.thr = 1.), 40);
    steps(&mut g, &input(), 30);
    assert!(g.boulders[b].pos.y > lifted.y - 1. && (g.boulders[b].pos - lifted).len() > 3.);
    g.events.clear();
    update(&mut g, &press(|i| i.jets = true), DT);
    assert_eq!(crane(&g).load, None);
    steps(&mut g, &input(), 240);
    assert!(g.boulders[b].resting, "down");
    assert_eq!(sfx_count(&g, "drop"), 1, "with a thunk");
    assert!(thumps(&g).0 > 0, "felt");
    let s = &g.crowd.spots[spot];
    assert_eq!(s.left, ore, "its ore is a face again where it lies");
    assert!(hypot2(s.pos.x - g.boulders[b].pos.x, s.pos.z - g.boulders[b].pos.z) < 0.1);
}

#[test]
fn a_boulder_dropped_on_tiny_robots_flattens_them() {
    let mut g = city_game(9);
    let b = reachable_boulder(&g);
    hook_onto(&mut g, b);
    steps(&mut g, &press(|i| i.missile = true), 150);
    let at = g.boulders[b].pos;
    let ground = g.ter.height(at.x, at.z);
    let bt = &mut g.crowd.bots[0];
    bt.pos = v3(at.x, ground, at.z);
    bt.job = crowd::Job::Mining;
    bt.t = 100.;
    let honoured = g.crowd.honoured;
    update(&mut g, &press(|i| i.jets = true), DT);
    steps(&mut g, &input(), 240);
    assert_eq!(g.crowd.bots[0].job, crowd::Job::Flat);
    assert!(g.crowd.honoured > honoured, "yours: an honour");
}

#[test]
fn the_robots_mine_a_boulder_set_down_by_the_camp() {
    let mut g = city_game(11);
    let b = reachable_boulder(&g);
    let spot = g.boulders[b].spot;
    let camp = g.cities[0].pos;
    // Carried in right beside the camp, set down gently.
    hook_onto(&mut g, b);
    let c = g.crane().unwrap();
    let cr = &mut g.cities[c].crane;
    let near = camp + v3(5., 0., -5.);
    cr.trolley = v3(near.x, cr.top().y, near.z);
    cr.hook = v3(near.x, g.ter.height(near.x, near.z) + 4., near.z);
    cr.hv = V3::ZERO;
    steps(&mut g, &input(), 10);
    update(&mut g, &press(|i| i.jets = true), DT);
    steps(&mut g, &input(), 60);
    let full = g.crowd.spots[spot].left;
    assert!(full > 0);
    steps(&mut g, &input(), 60 * 30);
    assert!(g.crowd.spots[spot].left < full, "they're mining it");
    assert!(g.crowd.camps[0].ore > 0, "and bringing it home");
}

#[test]
fn you_step_into_a_demigod_only_within_range() {
    let mut g = city_game(13);
    let base = crane(&g).base;
    let team = g.p().team;
    let near = new_mech(&mut g, Ch::Jackal, team, base.x + 40., base.z, 0.).unwrap();
    let far = new_mech(
        &mut g,
        Ch::Jackal,
        team,
        base.x + city::RANGE + 30.,
        base.z,
        0.,
    )
    .unwrap();
    let theirs = new_mech(&mut g, Ch::Jackal, 1 - team, base.x - 40., base.z, 0.).unwrap();
    assert!(city::can_step_in(&g, near));
    assert!(!city::can_step_in(&g, far), "out of range");
    assert!(!city::can_step_in(&g, theirs), "not yours");
    assert!(!city::step_in(&mut g, far));
    assert!(city::step_in(&mut g, near));
    assert_eq!((g.seat, g.player), (Seat::Mech, near));
    assert_eq!(sfx_count(&g, "stepin"), 1);
    // Your controls drive it now.
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!(g.mechs[near].throttle > 0.5);
}

#[test]
fn going_up_takes_you_to_the_nearest_crane() {
    let mut g = city_game(15);
    // Into the demigod by your second city.
    let second = g.cities[1].crane.base;
    g.seat = Seat::Crane(1);
    let by = city::in_range(&g)[0];
    assert!(hypot2(g.mechs[by].x - second.x, g.mechs[by].z - second.z) < city::RANGE);
    assert!(city::step_in(&mut g, by));
    update(&mut g, &press(|i| i.up = true), DT);
    assert_eq!(g.seat, Seat::Crane(1), "the nearest, not the first");
    assert_eq!(sfx_count(&g, "stepout"), 1);
    // And B hops over to the other one.
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert_eq!(g.seat, Seat::Crane(0));
}

#[test]
fn the_demigod_you_left_thinks_for_itself() {
    let mut g = city_game(17);
    let first = g.player;
    // Holding it still (its AI's choice), your stick moves the trolley, not it.
    g.mechs[first].ai.still = true;
    let t0 = crane(&g).trolley;
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!((crane(&g).trolley - t0).len() > 1.);
    assert_eq!(g.mechs[first].throttle, 0., "the stick isn't its");
    // Stepped back in, the stick is its again.
    g.seat = Seat::Crane(0);
    assert!(city::step_in(&mut g, first));
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!(g.mechs[first].throttle > 0.5);
}

#[test]
fn a_demigod_mends_only_near_home() {
    let mut g = city_game(19);
    let home = g.cities[0].pos;
    let team = g.p().team;
    let near = new_mech(&mut g, Ch::Jackal, team, home.x + 20., home.z, 0.).unwrap();
    let away = new_mech(&mut g, Ch::Jackal, team, home.x + 200., home.z + 200., 0.).unwrap();
    for id in [near, away] {
        g.mechs[id].ai.still = true;
        g.mechs[id].hp[0] *= 0.5;
        g.mechs[id].hp[1] = 0.; // a part lost stays lost
    }
    let (n0, a0) = (g.mechs[near].hp[0], g.mechs[away].hp[0]);
    steps(&mut g, &input(), 120);
    assert!(g.mechs[near].hp[0] > n0 && g.mechs[near].mending);
    assert_eq!(g.mechs[away].hp[0], a0);
    assert!(!g.mechs[away].mending);
    assert_eq!(g.mechs[near].hp[1], 0.);
}

#[test]
fn losing_your_demigod_takes_you_back_up_not_out() {
    let mut g = city_game(21);
    let id = city::in_range(&g)[0];
    assert!(city::step_in(&mut g, id));
    stompy_sim::combat::destroy(&mut g, id, None);
    assert_eq!(g.state, State::Play, "a city game doesn't end");
    steps(&mut g, &input(), (city::UP_AFTER * 60.) as usize + 5);
    assert!(g.crane().is_some(), "back up at a crane");
}
