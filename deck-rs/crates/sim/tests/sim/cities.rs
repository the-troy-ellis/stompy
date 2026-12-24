//! Cities and their surgeons: stepping in, going up, mending, the gaze (13-furnace-and-surgeon.md,
//! and 10-city.md before it).
use super::*;

// --- Cities and their surgeons (docs/specs/13-furnace-and-surgeon.md) --------------------------
use stompy_sim::city::{self, REACH};
use stompy_sim::crowd;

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
    assert!(g.crowd.camps.len() == 3 && !g.chunks.is_empty());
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

/// A city game on the diggable ground, 2 m a corner as it's played.
fn city_ground_game(seed: u32) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        true,
    );
    city_mode(&mut g);
    g
}

#[test]
fn a_citys_streets_are_paving_laid_flat_in_the_ground() {
    use stompy_sim::ground::Mat;
    use stompy_sim::print::{plot_a, plots, spoke_a, street, SPOKES, STREETS};
    let g = city_ground_game(5);
    for city in &g.cities {
        let o = city.pos;
        let at = |a: f32, r: f32| o + v3(a.sin(), 0., a.cos()) * r;
        let made_of = |p: V3| g.ter.material(v3(p.x, g.ter.height(p.x, p.z) - 0.5, p.z));
        // Along every spoke, out past the last ring; round every ring.
        for s in 0..SPOKES {
            for r in [16., 30., 50.] {
                let p = at(spoke_a(s as f32), r);
                assert!(street(o, p.x, p.z));
                assert_eq!(made_of(p), Mat::Paving, "spoke {s} at {r} m");
                assert!((g.ter.height(p.x, p.z) - o.y).abs() < 0.05, "flat");
            }
        }
        for &r in &STREETS {
            for k in 0..16 {
                let p = at(k as f32 * 0.4 + 0.1, r);
                assert_eq!(made_of(p), Mat::Paving, "ring {r}");
            }
        }
        // Not on the plots, nor outside the city.
        for (ring, gap, slot) in plots() {
            let p = at(plot_a(ring, gap, slot), stompy_sim::print::RINGS[ring]);
            assert!(!street(o, p.x, p.z), "plot {ring} {gap} {slot}");
            assert_ne!(made_of(p), Mat::Paving, "plot {ring} {gap} {slot}");
        }
        let far = at(spoke_a(0.5), 80.);
        assert_ne!(made_of(far), Mat::Paving);
    }
}

#[test]
fn the_temples_two_gaps_are_its_precinct_paved_with_no_homes() {
    use stompy_sim::ground::Mat;
    use stompy_sim::print::{self, plots, spoke_a, temples, Kind, TEMPLE_GAP};
    let mut g = city_ground_game(9);
    let o = g.cities[0].pos;
    assert!(plots().all(|(_, gap, _)| !temples(gap)), "no plot in it");
    // Paved all over, from the furnace out past the last ring.
    let made_of = |g: &Game, p: V3| g.ter.material(v3(p.x, g.ter.height(p.x, p.z) - 0.5, p.z));
    for k in 1..8 {
        let a = spoke_a(TEMPLE_GAP as f32 + k as f32 * 0.25);
        for r in [16., 28., 40., 52., 59.] {
            let p = o + v3(a.sin(), 0., a.cos()) * r;
            assert!(print::street(o, p.x, p.z));
            assert_eq!(made_of(&g, p), Mat::Paving, "{k} at {r} m");
        }
    }
    // A home asked for out in it goes on a plot beside it.
    g.build = print::Build::Place;
    let a = spoke_a(TEMPLE_GAP as f32 + 1.);
    let p = print::plan(&g, 0, Kind::Home, o + v3(a.sin(), 0., a.cos()) * 52.).unwrap();
    let print::Plan::New { gap, .. } = p else {
        panic!("{p:?}")
    };
    assert!(!temples(gap), "gap {gap}");
}

#[test]
fn digging_a_street_cuts_through_its_paving() {
    use stompy_sim::ground::Mat;
    use stompy_sim::print::spoke_a;
    let mut g = city_ground_game(6);
    let o = g.cities[0].pos;
    let a = spoke_a(2.);
    let p = o + v3(a.sin(), 0., a.cos()) * 30.;
    let top = g.ter.height(p.x, p.z);
    g.ter.dig(v3(p.x, top, p.z), v3(p.x, top, p.z), 4.);
    let floor = g.ter.height(p.x, p.z);
    assert!(floor < top - 3., "dug: {top} to {floor}");
    assert_ne!(
        g.ter.material(v3(p.x, floor - 0.6, p.z)),
        Mat::Paving,
        "under the paving, the ground's own layers"
    );
}

/// Free Play's CITY TEST on the diggable ground, as the game starts it.
fn city_test_game(seed: u32, foes: usize) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        foes,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    stompy_sim::state::city_test(&mut g);
    g
}

#[test]
fn a_citys_site_is_level_and_graded_back_to_the_land_round_it() {
    use stompy_sim::print::{SITE_GRADE_MAX, SITE_R, SITE_SLOPE};
    // A city on a hillside, the land rising 30 m behind it.
    let mut g = city_test_game(7, 0);
    let (team, kind) = (g.p().team, g.p().key());
    let c = city::found(&mut g, v3(0., 0., 90.), team, kind);
    let o = g.cities[c].pos;
    let fresh = stompy_sim::terrain::Terrain::new(7, false);
    assert!(
        fresh.height(0., 150.) - fresh.height(0., 30.) > 25.,
        "a hillside"
    );
    for k in 0..24 {
        let a = k as f32 * std::f32::consts::TAU / 24.;
        let dir = v3(a.sin(), 0., a.cos());
        let h = |r: f32| {
            let p = o + dir * r;
            g.ter.height(p.x, p.z)
        };
        for r in [5., 20., 35., 50., SITE_R - 1.] {
            assert!((h(r) - o.y).abs() < 0.1, "level at {r} m, bearing {k}");
        }
        // No step anywhere from the site out to the land: a grade no steeper than the land's own
        // slope there and the grade's.
        let mut r = SITE_R - 4.;
        while r < SITE_R + SITE_GRADE_MAX + 4. {
            let rise = (h(r + 2.) - h(r)).abs() / 2.;
            let p = |r: f32| o + dir * r;
            let land =
                (fresh.height(p(r + 2.).x, p(r + 2.).z) - fresh.height(p(r).x, p(r).z)).abs() / 2.;
            assert!(
                rise < land + SITE_SLOPE * 1.5 + 0.05,
                "a grade of {rise} at {r} m, bearing {k} (the land's {land})"
            );
            r += 2.;
        }
    }
}

#[test]
fn the_city_test_is_one_city_built_out_with_you_at_its_edge() {
    use stompy_sim::factory::{people, room};
    use stompy_sim::print::{Kind, MOST, PER_GAP, SPOKES};
    use stompy_sim::state::{TEST_MIDDLE, TEST_TOWER, TEST_TOWERS};
    let g = city_test_game(4, 2);
    assert_eq!(g.cities.len(), 1, "one city, nothing else");
    let city = &g.cities[0];
    assert_eq!(city.team, g.p().team);
    let homes = city.buildings.iter().filter(|b| b.kind == Kind::Home);
    assert_eq!(
        homes.clone().count(),
        PER_GAP.iter().sum::<usize>() * (SPOKES - 2),
        "every plot"
    );
    for b in homes {
        // The mockup's tall city: the middle ring and two towers are taller than play's most.
        let want = match b.ring {
            1 => TEST_MIDDLE,
            2 if b.slot == 1 && TEST_TOWERS.contains(&b.gap) => TEST_TOWER,
            r => MOST[r],
        };
        assert_eq!(b.storeys, want, "built to its height");
        assert!(!b.waiting(), "already standing");
    }
    assert_eq!(
        city.buildings
            .iter()
            .filter(|b| b.kind == Kind::Temple)
            .count(),
        1
    );
    assert_eq!(people(&g, 0), room(&g, 0), "full of its robots");
    // You in your demigod, outside the city, on the ground.
    assert_eq!(g.seat, Seat::Mech);
    let p = g.p();
    let d = hypot2(p.x - city.pos.x, p.z - city.pos.z);
    assert!(d > stompy_sim::print::SITE_R, "outside: {d} m");
    assert!((p.y - g.ter.height(p.x, p.z)).abs() < 0.05, "on the ground");
    // The free play's foes.
    assert_eq!(g.mechs.iter().filter(|m| m.team != p.team).count(), 2);
}

#[test]
fn the_city_test_is_walled_with_a_sprawl_of_shacks_outside() {
    use stompy_sim::factory::{people, room};
    use stompy_sim::print::{spoke_a, SPOKES};
    use stompy_sim::sprawl::{beds, gate_w, on_road, SHACK_BEDS, SPRAWL_MAX, WALL_R, WALL_T};
    let g = city_test_game(0, 3);
    let city = &g.cities[0];
    assert!(city.wall);
    let n = city.shacks.len();
    assert!(n > 400, "a sprawl as big as a city gets, not a few: {n}");
    // Packed by the wall, thinner far out.
    let ring = |a: f32, b: f32| {
        city.shacks
            .iter()
            .filter(|s| (a..b).contains(&hypot2(s.pos.x - city.pos.x, s.pos.z - city.pos.z)))
            .count() as f32
            / (b * b - a * a)
    };
    let (inner, outer) = (
        ring(WALL_R, WALL_R + 30.),
        ring(SPRAWL_MAX - 30., SPRAWL_MAX + 2.),
    );
    assert!(
        inner > outer * 1.5,
        "denser by the wall: {inner} vs {outer}"
    );
    let o = city.pos;
    let p = g.p();
    for (i, s) in city.shacks.iter().enumerate() {
        let (dx, dz) = (s.pos.x - o.x, s.pos.z - o.z);
        let r = hypot2(dx, dz);
        assert!(
            r - s.d.max(s.w) / 2. > WALL_R + WALL_T / 2.,
            "outside the wall: {r}"
        );
        assert!(r < SPRAWL_MAX + 2., "not past the most a city sprawls: {r}");
        assert!(!on_road(r, dx.atan2(dz)), "off the roads out of the gates");
        // On posts: its floor on the highest ground under it, never far over the lowest.
        assert!(s.pos.y >= s.low && s.pos.y - s.low < 3., "on the ground");
        assert!(
            hypot2(s.pos.x - p.x, s.pos.z - p.z) > 9.,
            "none where you stand"
        );
        for t in &city.shacks[i + 1..] {
            let gap = hypot2(t.pos.x - s.pos.x, t.pos.z - s.pos.z);
            assert!(gap > 2., "two shacks in one place");
        }
    }
    // Their robots: room for them, and they live out there.
    assert_eq!(beds(&g, 0), n * SHACK_BEDS);
    assert_eq!(people(&g, 0), room(&g, 0), "full, shacks and all");
    let out = g
        .crowd
        .bots
        .iter()
        .filter(|b| hypot2(b.pos.x - o.x, b.pos.z - o.z) > WALL_R + WALL_T)
        .count();
    assert!(out >= n * SHACK_BEDS, "they live outside: {out}");
    // A gate on every spoke, the great one on the temple's.
    for s in 0..SPOKES {
        let a = spoke_a(s as f32);
        assert!(on_road(WALL_R, a), "a gate on spoke {s}");
    }
    assert!(gate_w(SPOKES / 2) > 10., "a demigod's gate");
}

#[test]
fn a_city_in_play_has_no_wall_and_no_sprawl() {
    let mut g = Game::new(5);
    let c = stompy_sim::city::found(&mut g, v3(0., 0., 0.), 0, Ch::Kestrel);
    assert!(!g.cities[c].wall);
    assert!(g.cities[c].shacks.is_empty());
    assert_eq!(stompy_sim::sprawl::beds(&g, c), 0);
}

#[test]
fn robots_go_round_the_furnace_the_short_way_and_never_stick_behind_it() {
    // Bug 15: with the furnace between the yard and the ore, they were turned round it the long
    // way, and ended up pinned at the back of it for good.
    let mut g = city_game(7);
    let o = g.cities[0].pos;
    g.crowd.spots.clear();
    g.chunks.clear();
    // (The other cities' robots would come for it too.)
    g.crowd.bots.retain(|b| b.camp == 0);
    // Ore straight across the furnace from the yard, and a little to each side of that.
    let yard = city::yard_dir();
    for side in [-12., 0., 12.] {
        let spot = loose_ore(&g, o - yard * 70. + v3(side, 0., 0.), 200);
        g.crowd.spots.push(spot);
    }
    steps(&mut g, &input(), 60 * 20);
    let mut last: Vec<(V3, usize)> = vec![];
    for _ in 0..6 {
        let now: Vec<(V3, usize)> = g.crowd.bots.iter().map(|b| (b.pos, b.camp)).collect();
        for (k, (at, camp)) in now.iter().enumerate() {
            let b = &g.crowd.bots[k];
            let out = matches!(b.job, crowd::Job::Out | crowd::Job::Home);
            if out && *camp == 0 && last.len() == now.len() {
                let went = (*at - last[k].0).len();
                assert!(went > 0.5, "robot {k} stuck at {at:?} ({:?})", b.job);
            }
        }
        last = now;
        steps(&mut g, &input(), 60);
    }
    steps(&mut g, &input(), 60 * 120);
    let fed = g.cities[0].furnace.fed;
    assert!(fed >= 12., "and the ore comes home: {fed}");
}
