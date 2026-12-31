//! The hopper (32-oride.md): pushed gently it walks, pushed hard it hops; its feet planted never
//! slide; its hull's height never jumps and never changes speed all at once; its springs, not
//! jets, throw it when JUMP is let go.
use super::sticks::{aim, aim_game, at, went};
use super::*;
use std::f32::consts::FRAC_PI_2;
use stompy_sim::hop::{Phase, WALK_V};

fn push(turn: f32, thr: f32) -> Input {
    Input {
        turn,
        thr,
        ..input()
    }
}
fn run(g: &mut Game, i: &Input, s: f32) {
    steps(g, i, (s / DT) as usize);
}
fn hopper() -> Game {
    aim_game(Ch::Hopper)
}
fn hull(g: &Game) -> f32 {
    g.p().y + g.p().bob
}
/// Its planted feet haven't moved since `was`.
fn planted(g: &Game, was: &[Foot; 4], what: &str) {
    for i in 0..2 {
        let (a, b) = (was[i], g.p().feet[i]);
        if !a.lifted && !b.lifted {
            let d = hypot2(a.pos.x - b.pos.x, a.pos.z - b.pos.z);
            assert!(d < 1e-3, "{what}: a planted foot slid {d} m");
        }
    }
}

#[test]
fn pushed_gently_it_walks_and_never_leaves_the_ground() {
    let mut g = hopper();
    let mut steps = 0;
    for n in 0..480 {
        let was = g.p().feet;
        update(&mut g, &push(0., 0.45), DT);
        assert!(!g.p().air, "up at frame {n}");
        assert_eq!(g.p().hop.phase, Phase::Walk);
        planted(&g, &was, "walking");
        steps += (0..2)
            .filter(|&i| was[i].lifted && !g.p().feet[i].lifted)
            .count();
    }
    let v = g.p().speed;
    assert!((WALK_V - 0.5..=WALK_V + 0.3).contains(&v), "walks at {v}");
    assert!((10..=26).contains(&steps), "{steps} steps in 8 s");
}

#[test]
fn pushed_hard_it_hops_about_twice_in_three_seconds_and_fast() {
    let mut g = hopper();
    run(&mut g, &push(0., 1.), 3.);
    let (from, mut ups, mut air) = (at(&g), 0, 0);
    for _ in 0..600 {
        let (was, up) = (g.p().feet, g.p().air);
        update(&mut g, &push(0., 1.), DT);
        planted(&g, &was, "hopping");
        ups += (!up && g.p().air) as usize;
        air += g.p().air as usize;
    }
    let (x, z) = at(&g);
    let v = hypot2(x - from.0, z - from.1) / 10.;
    println!(
        "{ups} hops in 10 s, up {} of it, {v} m/s",
        air as f32 / 600.
    );
    assert!((5..=8).contains(&ups), "{ups} hops in 10 s");
    assert!(v > 0.85 * g.p().max_speed, "only {v} m/s over the ground");
    assert!((200..450).contains(&air), "up {air} frames of 600");
}

#[test]
fn its_hull_never_jumps_nor_changes_speed_all_at_once() {
    // Off from standing, hopping, easing to a walk, stopping, and off again.
    let mut g = hopper();
    let (mut h, mut v) = (hull(&g), 0.);
    let plan = [(0., 40), (1., 420), (0.4, 240), (0., 120), (1., 200)];
    let mut worst = (0f32, 0f32);
    for (k, (thr, n)) in plan.into_iter().enumerate() {
        for f in 0..n {
            let hopping = g.p().hop.phase != Phase::Walk;
            update(&mut g, &push(0., thr), DT);
            let now = hull(&g);
            let nv = (now - h) / DT;
            let a = nv - v;
            worst = (worst.0.max(nv.abs()), worst.1.max(a.abs()));
            assert!(nv.abs() < 11., "part {k} frame {f}: {nv} m/s up or down");
            // (walking, each footfall jolts it, as anyone's does)
            let most = if hopping { 3. } else { 6. };
            assert!(a.abs() < most, "part {k} frame {f}: jolted {a} m/s");
            (h, v) = (now, nv);
        }
    }
    println!(
        "its hull at most {} m/s, changing {} a frame",
        worst.0, worst.1
    );
}

#[test]
fn the_faster_it_goes_the_taller_it_stands_and_it_sways_and_bobs() {
    // How high its eye is over the ground, on average; how far that goes up and down; how far it
    // swings to each side.
    let look = |thr: f32| {
        let mut g = hopper();
        run(&mut g, &push(0., thr), 4.);
        let (mut sum, mut lo, mut hi) = (0., f32::MAX, f32::MIN);
        let (mut left, mut right) = (0f32, 0f32);
        for _ in 0..360 {
            update(&mut g, &push(0., thr), DT);
            let p = g.p();
            let e = stompy_sim::geom::eye_of(p).y - p.y;
            (sum, lo, hi) = (sum + e, lo.min(e), hi.max(e));
            (left, right) = (left.max(p.sway), right.min(p.sway));
        }
        (sum / 360., hi - lo, left, right)
    };
    let (still, walk, hop) = (look(0.), look(0.45), look(1.));
    println!("still {still:?}\nwalking {walk:?}\nhopping {hop:?}");
    assert!(walk.0 > still.0 + 1.2 && hop.0 > walk.0 + 0.8);
    assert!(still.1 < 0.05 && walk.1 > 0.4 && hop.1 > 1.);
    for (what, l) in [("walking", walk), ("hopping", hop)] {
        assert!(l.2 > 0.25 && l.3 < -0.25, "{what}: sways {} {}", l.2, l.3);
    }
}

#[test]
fn eased_off_it_lands_and_walks_on_and_let_go_it_stands() {
    let mut g = hopper();
    run(&mut g, &push(0., 1.), 4.);
    run(&mut g, &push(0., 0.4), 2.);
    assert_eq!(g.p().hop.phase, Phase::Walk);
    let v = g.p().speed;
    assert!(!g.p().air && (2.5..=WALK_V + 0.5).contains(&v), "{v}");
    run(&mut g, &push(0., 1.), 2.);
    run(&mut g, &push(0., 0.), 3.);
    assert!(!g.p().air && g.p().speed.abs() < 0.2);
    assert_eq!(g.p().hop.phase, Phase::Walk);
    // Its legs reach the ground, and its hull is back where it rests.
    assert!(g.p().bob.abs() < 0.3, "its hull rests at {}", g.p().bob);
}

#[test]
fn it_hops_the_way_the_stick_points() {
    for (name, turn, thr, off) in [
        ("left", 1., 0., FRAC_PI_2),
        ("right", -1., 0., -FRAC_PI_2),
        ("back", 0., -1., PI),
    ] {
        let mut g = hopper();
        let (from, a) = (at(&g), aim(&g));
        run(&mut g, &push(turn, thr), 3.);
        assert!(g.p().hop.phase != Phase::Walk, "{name}: it only walked");
        let way = went(&g, from, a);
        assert!(wrap(way - off).abs() < 0.15, "{name}: went {way}");
    }
}

#[test]
fn a_leg_gone_it_cannot_hop() {
    let mut g = hopper();
    g.pm().hp[Sec::LL.i()] = 0.;
    for _ in 0..240 {
        update(&mut g, &push(0., 1.), DT);
        assert!(!g.p().air);
    }
}

#[test]
fn jump_is_its_springs_and_makes_no_fire() {
    let mut g = hopper();
    let hold = Input {
        jets: true,
        ..input()
    };
    run(&mut g, &hold, 1.2);
    assert!(g.p().bob < -0.7, "it doesn't squat: {}", g.p().bob);
    let from = g.p().y;
    update(&mut g, &input(), DT);
    assert!(g.p().air, "it didn't leap");
    let mut top = 0f32;
    for _ in 0..600 {
        update(&mut g, &input(), DT);
        top = top.max(g.p().y - from);
        assert!(!g.parts.iter().any(|p| p.kind == PKind::Fire), "fire");
        if !g.p().air {
            break;
        }
    }
    assert!(!g.p().air && top > 20., "it leapt {top} m");
}

#[test]
fn only_its_test_has_one() {
    assert!(!MECH_ORDER.contains(&Ch::Hopper));
    let mut g = Game::new(1);
    stompy_sim::state::start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        3,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    stompy_sim::state::hop_test(&mut g);
    assert_eq!(g.p().key(), Ch::Hopper);
    assert_eq!(g.cities[0].kind, Ch::Kestrel);
    // It starts past the last shack, in its own eye, facing open ground.
    steps(&mut g, &input(), 1);
    assert!(g.stroll.home.is_none() && !g.stroll.on);
    // Turned round, off it hops, at the city and in among the shacks.
    g.pm().yaw += PI;
    run(&mut g, &push(0., 1.), 14.);
    assert!(g.p().alive);
    assert_eq!(g.mechs.iter().filter(|m| m.key() == Ch::Hopper).count(), 1);
}
#[test]
fn at_home_the_stick_walks_it_and_a_run_hops_it() {
    let mut g = Game::new(1);
    stompy_sim::state::start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        3,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    g.stroll.allow = true;
    stompy_sim::state::hop_test(&mut g);
    g.pm().yaw += PI;
    // Back in through the edge of it, the view comes out by itself.
    run(&mut g, &push(0., 1.), 5.);
    run(&mut g, &push(0., 0.), 3.);
    let (c, p) = (g.cities[0].pos, g.p());
    let far = hypot2(p.x - c.x, p.z - c.z);
    assert!(g.stroll.on, "in at {far} m: {:?}", g.stroll);
    run(&mut g, &push(0., 1.), 2.);
    assert_eq!(g.p().hop.phase, Phase::Walk);
    let go = Input {
        run: true,
        ..push(0., 1.)
    };
    run(&mut g, &go, 1.);
    assert!(g.p().hop.phase != Phase::Walk);
}
