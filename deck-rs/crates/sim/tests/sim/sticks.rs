//! Aim and walk (14-aim-and-walk.md): the right stick turns and aims, the left stick walks that
//! way as the view faces. The old way, the legs and the torso apart, is kept beside it behind
//! DEVELOPER's MECH STICKS.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use stompy_sim::sticks::{Sticks, TWIST_MAX};

fn aim_game(ch: Ch) -> Game {
    let mut g = flat_game(ch, 3);
    g.sticks = Sticks::Aim;
    steps(&mut g, &input(), 30);
    g
}
fn aim(g: &Game) -> f32 {
    g.p().view_yaw()
}
/// Where the player is on the ground.
fn at(g: &Game) -> (f32, f32) {
    (g.p().x, g.p().z)
}
/// Off the aim `a`, which way the player went from `from` (left positive).
fn went(g: &Game, from: (f32, f32), a: f32) -> f32 {
    let (dx, dz) = (g.p().x - from.0, g.p().z - from.1);
    wrap(dx.atan2(dz) - a)
}

#[test]
fn the_old_way_is_the_sims_and_kept_through_a_reset() {
    assert_eq!(Game::new(1).sticks, Sticks::Tank);
    let mut g = flat_game(Ch::Kestrel, 1);
    g.sticks = Sticks::Aim;
    city_mode(&mut g);
    assert_eq!(g.sticks, Sticks::Aim);
}

#[test]
fn the_right_stick_turns_the_aim_all_the_way_round_and_the_legs_follow() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        let mut i = input();
        i.twist = 1.;
        let (mut turned, mut last, mut most) = (0f32, aim(&g), 0f32);
        for _ in 0..60 * 12 {
            update(&mut g, &i, DT);
            turned += wrap(aim(&g) - last);
            last = aim(&g);
            most = most.max(g.p().twist.abs());
        }
        assert!(turned > TAU, "{ch:?}: turned {turned} rad in 12 s");
        assert!(most <= TWIST_MAX + 1e-4, "{ch:?}: twisted {most}");
        // Let go: the legs shuffle round under the aim, and the aim stays put.
        let a = aim(&g);
        steps(&mut g, &input(), 60 * 4);
        assert!(g.p().twist.abs() < 0.05, "{ch:?}: twist {}", g.p().twist);
        assert!(wrap(aim(&g) - a).abs() < 0.01, "{ch:?}: the aim drifted");
    }
}

#[test]
fn the_left_stick_walks_as_the_view_faces_holding_the_aim() {
    // (left stick sideways is a strafe, back a backpedal; the aim held throughout)
    for (turn, thr, want, back) in [
        (0., 1., 0., false),
        (1., 0., FRAC_PI_2, false),
        (-1., 0., -FRAC_PI_2, false),
        (0.7, 0.7, FRAC_PI_4, false),
        (0., -1., PI, true),
    ] {
        let mut g = aim_game(Ch::Kestrel);
        let a = aim(&g);
        let mut i = input();
        (i.turn, i.thr) = (turn, thr);
        steps(&mut g, &i, 60 * 3);
        let from = at(&g);
        steps(&mut g, &i, 60 * 2);
        let off = wrap(went(&g, from, a) - want).abs();
        assert!(off < 0.15, "stick ({turn}, {thr}): went {off} rad off");
        assert!(
            wrap(aim(&g) - a).abs() < 0.01,
            "stick ({turn}, {thr}): aim moved"
        );
        let p = g.p();
        if back {
            assert!(
                p.speed < 0. && p.twist.abs() < 0.05,
                "backpedals facing the aim"
            );
        } else {
            assert!(p.speed > 0.5 * p.max_speed, "{turn},{thr}: {}", p.speed);
        }
    }
}

#[test]
fn aiming_round_while_walking_keeps_walking_where_the_stick_points() {
    // Walking ahead and turning the aim no faster than the legs turn, it walks round with the
    // view, as an FPS does.
    let mut g = aim_game(Ch::Kestrel);
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 60 * 2);
    i.twist = 0.8 * g.p().ch.turn / stompy_sim::sticks::AIM_RATE;
    steps(&mut g, &i, 60 * 3);
    let p = g.p();
    assert!(
        p.twist.abs() < 0.1,
        "the legs keep under the aim: {}",
        p.twist
    );
    assert!(p.speed > 0.5 * p.max_speed);
}

#[test]
fn feet_never_slide_aiming_and_walking() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        let mut i = input();
        let n = g.p().geo.n_legs;
        let mut was: Vec<(V3, bool)> = (0..n)
            .map(|k| (g.p().feet[k].pos, g.p().feet[k].lifted))
            .collect();
        let mut slide = 0f32;
        for f in 0..60 * 10 {
            // ahead, a strafe, still while the aim swings round, a diagonal, ahead turning
            (i.turn, i.thr, i.twist) = match f / 120 {
                0 => (0., 1., 0.),
                1 => (1., 0., 0.),
                2 => (0., 0., 1.),
                3 => (-0.7, 0.7, 0.),
                _ => (0., 1., -0.6),
            };
            update(&mut g, &i, DT);
            let p = g.p();
            for k in 0..n {
                let ft = p.feet[k];
                if !ft.lifted && !was[k].1 {
                    slide = slide.max(hypot2(ft.pos.x - was[k].0.x, ft.pos.z - was[k].0.z));
                }
                was[k] = (ft.pos, ft.lifted);
            }
        }
        assert!(slide < 1e-3, "{ch:?}: a planted foot slid {slide} m");
    }
}

#[test]
fn the_old_way_is_unchanged() {
    // The left stick sideways turns the legs; the right stick twists the torso over them.
    let mut g = flat_game(Ch::Kestrel, 3);
    assert_eq!(g.sticks, Sticks::Tank);
    let (yaw, pos) = (g.p().yaw, at(&g));
    let mut i = input();
    i.turn = 1.;
    steps(&mut g, &i, 60);
    assert!(
        (g.p().yaw - yaw - g.p().ch.turn).abs() < 0.05,
        "the legs turned"
    );
    assert!(
        hypot2(g.p().x - pos.0, g.p().z - pos.1) < 0.01,
        "and it stayed put"
    );
    let mut i = input();
    i.twist = 1.;
    let yaw = g.p().yaw;
    steps(&mut g, &i, 30);
    assert_eq!(g.p().yaw, yaw);
    assert!(g.p().twist > 0.5);
}

#[test]
fn a_jump_steers_the_way_the_stick_points() {
    let mut g = aim_game(Ch::Kestrel);
    let a = aim(&g);
    let mut i = input();
    i.jets = true;
    steps(&mut g, &i, 40);
    i.jets = false;
    i.turn = 1.;
    let mut flew = false;
    let from = at(&g);
    for _ in 0..60 * 3 {
        update(&mut g, &i, DT);
        flew |= g.p().air && g.p().jet.blasted;
    }
    assert!(flew, "it jumped");
    let off = went(&g, from, a);
    assert!(off > 0.5, "steered left of the aim: {off}");
}
