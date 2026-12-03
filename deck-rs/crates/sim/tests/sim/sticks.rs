//! Aim and walk (14-aim-and-walk.md): the right stick turns the whole demigod, as fast for every
//! one; the left stick walks it any way, as the view faces, still facing the aim. The old way, the
//! legs and the torso apart, is kept beside it behind DEVELOPER's MECH STICKS.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use stompy_sim::sticks::{walk_speed, Sticks, AIM_RATE, BACK, LEG_RATE, STRAFE, TWIST_MAX};

pub(crate) fn aim_game(ch: Ch) -> Game {
    let mut g = flat_game(ch, 3);
    g.sticks = Sticks::Aim;
    steps(&mut g, &input(), 30);
    g
}

pub(crate) fn aim(g: &Game) -> f32 {
    g.p().view_yaw()
}
pub(crate) fn at(g: &Game) -> (f32, f32) {
    (g.p().x, g.p().z)
}
/// Off the aim `a`, which way the player went from `from` (left positive).
pub(crate) fn went(g: &Game, from: (f32, f32), a: f32) -> f32 {
    let (dx, dz) = (g.p().x - from.0, g.p().z - from.1);
    wrap(dx.atan2(dz) - a)
}
/// Planted feet that slid, and legs stretched past their length (worst of each), over `frames`
/// frames of input `f(frame)`.
pub(crate) fn feet(g: &mut Game, frames: usize, f: impl Fn(usize) -> Input) -> (f32, f32) {
    let n = g.p().geo.n_legs;
    let mut was: Vec<(V3, bool)> = (0..n)
        .map(|k| (g.p().feet[k].pos, g.p().feet[k].lifted))
        .collect();
    let (mut slide, mut stretch) = (0f32, 0f32);
    for k in 0..frames {
        update(g, &f(k), DT);
        let p = g.p();
        let (c, sn, s) = (p.yaw.cos(), p.yaw.sin(), p.ch.scale);
        for k in 0..n {
            let l = &p.geo.legs()[k];
            let hip = v3(
                p.x + (c * l.hx + sn * l.hz) * s,
                p.y + (p.geo.hip * s + p.bob),
                p.z + (-sn * l.hx + c * l.hz) * s,
            );
            let ft = p.feet[k];
            if !ft.lifted && !was[k].1 {
                slide = slide.max(hypot2(ft.pos.x - was[k].0.x, ft.pos.z - was[k].0.z));
            }
            let reach = (p.geo.l1 + p.geo.l2) * p.ch.scale;
            stretch = stretch.max((ft.pos - hip).len() / reach);
            was[k] = (ft.pos, ft.lifted);
        }
    }
    (slide, stretch)
}

#[test]
fn the_old_way_is_the_sims_and_both_are_kept_through_a_reset() {
    assert_eq!(Game::new(1).sticks, Sticks::Tank);
    let mut g = flat_game(Ch::Kestrel, 1);
    g.sticks = Sticks::Aim;
    city_mode(&mut g);
    assert_eq!(g.sticks, Sticks::Aim);
}

#[test]
fn every_demigod_turns_as_fast_as_you_aim_the_whole_of_it() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        let a = aim(&g);
        let mut i = input();
        i.twist = 1.;
        let (mut turned, mut last) = (0f32, a);
        for _ in 0..120 {
            update(&mut g, &i, DT);
            turned += wrap(aim(&g) - last);
            last = aim(&g);
            assert!(
                g.p().twist.abs() <= TWIST_MAX + 1e-4,
                "{ch:?}: over-twisted"
            );
        }
        assert!(
            (turned - 2. * AIM_RATE).abs() < 0.05,
            "{ch:?}: turned {turned} rad in 2 s"
        );
        // Let go: the legs come round under the aim, and the aim stays put.
        let a = aim(&g);
        steps(&mut g, &input(), 60 * 2);
        assert!(g.p().twist.abs() < 0.05, "{ch:?}: twist {}", g.p().twist);
        assert!(wrap(aim(&g) - a).abs() < 1e-4, "{ch:?}: the aim drifted");
    }
}

#[test]
fn a_bipeds_legs_swing_round_to_walk_as_fast_for_every_one() {
    // From standing, a full strafe: the legs swing a quarter turn at the same speed on every
    // biped, while the torso holds the aim.
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        if !stompy_sim::sticks::twists(g.p()) {
            continue;
        }
        let a = aim(&g);
        let mut i = input();
        i.turn = 1.;
        let mut t = 0.;
        while g.p().twist > -(FRAC_PI_2 - 0.01) && t < 2. {
            update(&mut g, &i, DT);
            t += DT;
            assert!(wrap(aim(&g) - a).abs() < 1e-4, "{ch:?}: the aim moved");
        }
        let want = (FRAC_PI_2 - 0.01) / LEG_RATE;
        assert!((t - want).abs() < 3. * DT, "{ch:?}: took {t} s, not {want}");
    }
}

#[test]
fn the_left_stick_walks_any_way_as_the_view_faces_still_facing_the_aim() {
    // A biped (its legs swung round to walk ahead, or back for a backpedal) and SLOWPOKE (on four
    // legs it side-steps, facing the aim).
    for ch in [Ch::Kestrel, Ch::Warden] {
        for (turn, thr, want, share) in [
            (0., 1., 0., 1.),
            (1., 0., FRAC_PI_2, STRAFE),
            (-1., 0., -FRAC_PI_2, STRAFE),
            (0.7, 0.7, FRAC_PI_4, walk_speed(FRAC_PI_4)),
            (-0.7, -0.7, -3. * FRAC_PI_4, walk_speed(3. * FRAC_PI_4)),
            (0., -1., PI, BACK),
        ] {
            let mut g = aim_game(ch);
            let a = aim(&g);
            let mut i = input();
            (i.turn, i.thr) = (turn, thr);
            steps(&mut g, &i, 60 * 3);
            let from = at(&g);
            steps(&mut g, &i, 60 * 2);
            let off = wrap(went(&g, from, a) - want).abs();
            assert!(off < 0.1, "stick ({turn}, {thr}): went {off} rad off");
            assert!(
                wrap(aim(&g) - a).abs() < 1e-4,
                "stick ({turn}, {thr}): it turned"
            );
            let p = g.p();
            let top = share.min(stompy_sim::sticks::walk_share(p, want)) * p.max_speed;
            assert!(
                p.speed > 0.9 * top && p.speed < 1.05 * top,
                "{ch:?}, stick ({turn}, {thr}): {} of {top}",
                p.speed
            );
            if stompy_sim::sticks::twists(p) {
                assert!(
                    p.walk.sin().abs() < 0.05,
                    "{ch:?}: still side-stepping, {}",
                    p.walk
                );
                assert!(
                    (p.speed - share * p.max_speed).abs() < 0.05 * p.max_speed,
                    "at the full share"
                );
            } else {
                assert_eq!(p.twist, 0., "{ch:?} faces the aim");
            }
        }
    }
}

#[test]
fn turning_the_aim_while_walking_walks_round_with_it() {
    let mut g = aim_game(Ch::Kestrel);
    let mut i = input();
    i.turn = 1.; // a strafe left, the view turning right
    steps(&mut g, &i, 60 * 2);
    i.twist = -0.5;
    for _ in 0..60 * 2 {
        let from = at(&g);
        update(&mut g, &i, DT);
        let off = wrap(went(&g, from, aim(&g)) - FRAC_PI_2).abs();
        assert!(off < 0.15, "strafing off the view by {off}");
    }
}

#[test]
fn reversing_brakes_before_it_goes_back() {
    let mut g = aim_game(Ch::Kestrel);
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 60 * 3);
    let top = g.p().speed;
    i.thr = -1.;
    let mut least = f32::MAX;
    for _ in 0..60 * 3 {
        update(&mut g, &i, DT);
        least = least.min(g.p().speed);
    }
    assert!(least < 0.25 * top, "it never slowed: {least} of {top}");
    assert!((g.p().walk.abs() - PI).abs() < 0.05, "now backpedalling");
}

#[test]
fn feet_never_slide_and_legs_stretch_no_more_than_walking_ahead() {
    // Each move from standing for 6 s: ahead, a strafe, a spin standing, a diagonal back, a
    // backpedal, a strafe while spinning. The legs stretch past their length a little walking
    // ahead at speed (the stride's reach); no other way stretches them more than a hair beyond.
    for &ch in Ch::ALL {
        let mut ahead = 0.;
        for (name, turn, thr, twist) in [
            ("ahead", 0., 1., 0.),
            ("a strafe", 1., 0., 0.),
            ("a spin", 0., 0., 1.),
            ("a diagonal back", 0.7, -0.7, 0.),
            ("a backpedal", 0., -1., 0.),
            ("a strafe spinning", 1., 0., -1.),
        ] {
            let mut g = aim_game(ch);
            let (slide, stretch) = feet(&mut g, 60 * 6, |_| {
                let mut i = input();
                (i.turn, i.thr, i.twist) = (turn, thr, twist);
                i
            });
            assert!(
                slide < 1e-3,
                "{ch:?}, {name}: a planted foot slid {slide} m"
            );
            if name == "ahead" {
                ahead = stretch;
            }
            assert!(
                stretch <= ahead + 0.06,
                "{ch:?}, {name}: a leg stretched to {stretch} of its length, {ahead} walking ahead"
            );
        }
        // And through all of them one after another, the aim turning between.
        let mut g = aim_game(ch);
        let (slide, _) = feet(&mut g, 60 * 14, |f| {
            let mut i = input();
            (i.turn, i.thr, i.twist) = match f / 100 {
                0 | 1 => (0., 1., 0.),
                2 => (1., 0., 0.5),
                3 => (-1., 0., 0.),
                4 | 5 => (0., 0., 1.),
                6 => (0.7, -0.7, 0.),
                7 | 8 => (0., -1., -0.4),
                9 | 10 => (1., 0., -1.),
                _ => (0., 1., 0.),
            };
            i
        });
        assert!(slide < 1e-3, "{ch:?}: a planted foot slid {slide} m");
    }
}

#[test]
fn the_old_way_is_unchanged() {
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
fn only_the_demigod_you_drive_walks_off_its_heading() {
    let mut g = aim_game(Ch::Warden); // SLOWPOKE side-steps
    let mut i = input();
    i.turn = 1.;
    steps(&mut g, &i, 60 * 2);
    assert!(g.p().walk > 1.);
    // On the old sticks (or left to itself) it swings back to walking ahead.
    g.sticks = Sticks::Tank;
    steps(&mut g, &input(), 60 * 2);
    assert_eq!(g.p().walk, 0.);
    assert!(g.mechs.iter().all(|m| m.walk == 0.));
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

#[test]
fn strafing_steps_quickly_but_not_frantically() {
    // Short side-steps, at most about twice as often as walking ahead; the strafe as fast as that
    // carries it, half its top speed or more.
    for &ch in Ch::ALL {
        let rate = |turn: f32, thr: f32| {
            let mut g = aim_game(ch);
            let mut i = input();
            (i.turn, i.thr) = (turn, thr);
            steps(&mut g, &i, 60 * 3);
            g.events.clear();
            steps(&mut g, &i, 60 * 3);
            (
                sfx_count(&g, "step") as f32 / 3.,
                g.p().speed / g.p().max_speed,
            )
        };
        let (ahead, _) = rate(0., 1.);
        let (side, share) = rate(1., 0.);
        assert!(
            side <= 2.3 * ahead,
            "{ch:?}: {side} steps a second strafing, {ahead} ahead"
        );
        assert!(share >= 0.5, "{ch:?}: strafes at {share} of its top speed");
    }
}

#[test]
fn strafing_the_feet_never_cross() {
    // Sideways each foot keeps to its own side: the left of a pair always left of the right.
    for &ch in Ch::ALL {
        for turn in [1., -1., 0.7] {
            let mut g = aim_game(ch);
            let mut i = input();
            (i.turn, i.thr) = (turn, if turn == 0.7 { -0.7 } else { 0. });
            let mut closest = f32::MAX;
            for _ in 0..60 * 5 {
                update(&mut g, &i, DT);
                let p = g.p();
                let (c, sn) = (p.yaw.cos(), p.yaw.sin());
                let across = |k: usize| {
                    let f = p.feet[k].pos;
                    let (dx, dz) = (f.x - p.x, f.z - p.z);
                    dx * c - dz * sn // the body's own x
                };
                let legs = p.geo.legs();
                for a in 0..p.geo.n_legs {
                    for b in 0..p.geo.n_legs {
                        // a pair: one each side, at the same end
                        if legs[a].fx < 0.
                            && legs[b].fx > 0.
                            && (legs[a].fz - legs[b].fz).abs() < 0.5
                        {
                            closest = closest.min(across(b) - across(a));
                        }
                    }
                }
            }
            assert!(
                closest > 0.,
                "{ch:?}, stick {turn}: the feet crossed ({closest} m)"
            );
        }
    }
}

#[test]
#[ignore]
fn print_steps_a_second() {
    for &ch in Ch::ALL {
        let mut line = format!("{ch:?}:");
        for (name, turn, thr) in [("ahead", 0., 1.), ("strafe", 1., 0.), ("back", 0., -1.)] {
            let mut g = aim_game(ch);
            let mut i = input();
            (i.turn, i.thr) = (turn, thr);
            steps(&mut g, &i, 60 * 3);
            g.events.clear();
            steps(&mut g, &i, 60 * 3);
            let n = sfx_count(&g, "step") as f32 / 3.;
            line += &format!("  {name} {n:.1}/s at {:.1} m/s", g.p().speed);
        }
        eprintln!("{line}");
    }
}
