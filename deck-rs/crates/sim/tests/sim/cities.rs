//! Cities and their surgeons: stepping in, going up, mending, the gaze (13-furnace-and-surgeon.md,
//! and 10-city.md before it).
use super::*;

// --- Cities and their surgeons (docs/specs/13-furnace-and-surgeon.md) --------------------------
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

pub(crate) fn surgeon(g: &Game) -> &city::Surgeon {
    &g.cities[g.surgeon().unwrap()].surgeon
}

#[test]
fn a_city_game_starts_up_at_your_first_surgeon() {
    let g = city_game(3);
    assert_eq!(g.seat, Seat::Surgeon(0));
    assert_eq!(g.cities.len(), 3);
    let mine = g.cities.iter().filter(|c| c.team == g.p().team).count();
    assert_eq!(mine, 2, "two of yours and a rival");
    assert_eq!(
        g.cities[0].kind,
        g.p().key(),
        "your first city makes what you picked"
    );
    assert!(g.crowd.camps.len() == 3 && !g.boulders.is_empty());
    // Each with its temple and first homes standing, and room for its robots.
    for c in 0..3 {
        assert!(stompy_sim::print::temple(&g, c).is_some());
        assert!(g.cities[c].buildings.iter().all(|b| !b.waiting()));
        assert_eq!(
            stompy_sim::factory::room(&g, c),
            stompy_sim::factory::people(&g, c)
        );
    }
}

#[test]
fn the_gaze_glides_with_momentum_and_stays_within_the_reach() {
    let mut g = city_game(5);
    let base = g.cities[0].pos;
    // Pushed, it speeds up over a moment, not at once.
    update(&mut g, &press(|i| i.thr = 1.), DT);
    let v1 = surgeon(&g).gv.len();
    steps(&mut g, &press(|i| i.thr = 1.), 30);
    assert!(surgeon(&g).gv.len() > v1 * 5., "it builds up speed");
    // Let go, it coasts to a stop rather than stopping dead.
    let at = surgeon(&g).gaze;
    steps(&mut g, &input(), 10);
    assert!((surgeon(&g).gaze - at).len() > 0.5, "it coasts");
    steps(&mut g, &input(), 120);
    assert!(surgeon(&g).gv.len() < 1e-3, "and stops");
    // Held out, it stops at the edge of the reach, on the ground.
    steps(&mut g, &press(|i| i.thr = 1.), 60 * 12);
    let s = surgeon(&g);
    let d = hypot2(s.gaze.x - base.x, s.gaze.z - base.z);
    assert!(d <= REACH + 0.01 && d > REACH - 1., "{d}");
    assert!((s.gaze.y - g.ter.height(s.gaze.x, s.gaze.z)).abs() < 0.01);
}

#[test]
fn a_demigod_walks_round_the_furnace_not_through_it() {
    let mut g = city_game(7);
    let o = g.cities[0].pos;
    let id = g.player;
    let m = &mut g.mechs[id];
    (m.x, m.z) = (o.x + 1., o.z + 1.);
    city::solid(&mut g);
    let m = &g.mechs[id];
    let d = hypot2(m.x - o.x, m.z - o.z);
    assert!(d >= city::FURNACE_R + m.radius() - 0.01, "{d}");
}

#[test]
fn you_step_into_a_demigod_only_within_range() {
    let mut g = city_game(13);
    let base = g.cities[0].pos;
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
fn going_up_takes_you_to_the_nearest_surgeon() {
    let mut g = city_game(15);
    // Into the demigod by your second city.
    let second = g.cities[1].pos;
    g.seat = Seat::Surgeon(1);
    let by = city::in_range(&g)[0];
    assert!(hypot2(g.mechs[by].x - second.x, g.mechs[by].z - second.z) < city::RANGE);
    assert!(city::step_in(&mut g, by));
    update(&mut g, &press(|i| i.up = true), DT);
    assert_eq!(g.seat, Seat::Surgeon(1), "the nearest, not the first");
    assert_eq!(sfx_count(&g, "stepout"), 1);
    // And B hops over to the other one.
    update(&mut g, &press(|i| i.next_city = true), DT);
    assert_eq!(g.seat, Seat::Surgeon(0));
}

#[test]
fn the_demigod_you_left_thinks_for_itself() {
    let mut g = city_game(17);
    let first = g.player;
    // Holding it still (its AI's choice), your stick moves the gaze, not it.
    g.mechs[first].ai.still = true;
    let t0 = surgeon(&g).gaze;
    steps(&mut g, &press(|i| i.thr = 1.), 60);
    assert!((surgeon(&g).gaze - t0).len() > 1.);
    assert_eq!(g.mechs[first].throttle, 0., "the stick isn't its");
    // Stepped back in, the stick is its again.
    g.seat = Seat::Surgeon(0);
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
    assert!(g.surgeon().is_some(), "back up at a surgeon");
}
