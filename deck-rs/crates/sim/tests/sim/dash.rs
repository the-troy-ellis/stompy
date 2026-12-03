//! The dash (15-dash.md): a hop on the jets the way the left stick points, as the view faces;
//! half the jets' fuel; the feet up the whole way; walking on at the speed it lands with; an
//! enemy dashed into is shoved.
use super::sticks::{aim, aim_game, at, feet, went};
use super::*;
use std::f32::consts::FRAC_PI_2;
use stompy_sim::dash::{DASH_FUEL, DASH_RECHARGE};

fn press(turn: f32, thr: f32) -> Input {
    Input {
        turn,
        thr,
        dash: true,
        ..input()
    }
}
fn hold(turn: f32, thr: f32) -> Input {
    Input {
        turn,
        thr,
        ..input()
    }
}
/// Dash with the stick held (`turn`, `thr`) from standing; returns how far it went and which way
/// off the aim (left positive) by the time it's down, and the frames that took.
fn dash_from_standing(g: &mut Game, turn: f32, thr: f32) -> (f32, f32, usize) {
    let (from, a) = (at(g), aim(g));
    update(g, &press(turn, thr), DT);
    assert!(g.p().dash.is_some(), "it didn't dash");
    let mut n = 1;
    while g.p().dash.is_some() && n < 120 {
        update(g, &hold(turn, thr), DT);
        n += 1;
    }
    let (x, z) = at(g);
    (hypot2(x - from.0, z - from.1), went(g, from, a), n)
}

#[test]
fn every_demigod_dashes_the_way_the_stick_points_about_12_m() {
    for &ch in Ch::ALL {
        for (name, turn, thr, off) in [
            ("ahead", 0., 1., 0.),
            ("left", 1., 0., FRAC_PI_2),
            ("right", -1., 0., -FRAC_PI_2),
            ("back", 0., -1., PI),
            ("a diagonal", 0.7, 0.7, FRAC_PI_2 / 2.),
            ("let go: back", 0., 0., PI),
        ] {
            let mut g = aim_game(ch);
            let (d, way, n) = dash_from_standing(&mut g, turn, thr);
            assert!((10. ..14.).contains(&d), "{ch:?} {name}: {d} m");
            assert!(wrap(way - off).abs() < 0.08, "{ch:?} {name}: went {way}");
            assert!(n <= 30, "{ch:?} {name}: down after {n} frames");
            assert!(!g.p().air, "{ch:?} {name}: still up");
        }
    }
}

#[test]
fn it_walks_on_with_what_it_carries_and_stops_when_let_go() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        dash_from_standing(&mut g, 1., 0.);
        let top = g.p().max_speed;
        assert!(g.p().speed > top * 0.5, "{ch:?}: landed at {}", g.p().speed);
        steps(&mut g, &hold(1., 0.), 60);
        assert!(
            g.p().speed > top * 0.5,
            "{ch:?}: walking on at {}",
            g.p().speed
        );
        let mut g = aim_game(ch);
        dash_from_standing(&mut g, 1., 0.);
        steps(&mut g, &input(), 60 * 2);
        assert!(g.p().speed.abs() < 0.5, "{ch:?}: let go, {}", g.p().speed);
    }
}

#[test]
fn feet_never_slide_through_a_dash_and_its_landing() {
    for &ch in Ch::ALL {
        for (turn, thr) in [
            (0., 1.),
            (1., 0.),
            (-1., 0.),
            (0., -1.),
            (0., 0.),
            (0.7, -0.7),
        ] {
            let mut g = aim_game(ch);
            // Walking that way, a dash, walking on, and a dash again from walking.
            let (slide, _) = feet(&mut g, 60 * 4, |k| {
                let mut i = hold(turn, thr);
                i.dash = k == 30 || k == 150;
                i
            });
            assert!(
                slide < 1e-3,
                "{ch:?} ({turn}, {thr}): a foot slid {slide} m"
            );
        }
    }
}

#[test]
fn a_dash_spends_half_the_jets_fuel_and_no_heat() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        assert_eq!(g.p().fuel, 1.);
        let heat = g.p().heat;
        dash_from_standing(&mut g, 1., 0.);
        assert!(g.p().heat <= heat + 1e-3, "{ch:?}: heat {}", g.p().heat);
        dash_from_standing(&mut g, -1., 0.);
        // Two, then none.
        update(&mut g, &press(1., 0.), DT);
        assert!(g.p().dash.is_none(), "{ch:?}: a third dash");
        assert!(g.p().fuel < DASH_FUEL);
        // No jump until it's full again.
        assert!(g.p().fuel < 1.);
        // One back in half the recharge, both in all of it (the jets' own, or the dashing tank).
        let full = stompy_sim::data::jets_def(g.p().jets).map_or(DASH_RECHARGE, |t| t.recharge);
        steps(&mut g, &input(), (60. * full * 0.5) as usize);
        assert!(
            g.p().fuel >= DASH_FUEL - 0.02,
            "{ch:?}: fuel {}",
            g.p().fuel
        );
        steps(&mut g, &input(), (60. * full * 0.5) as usize + 10);
        assert!(g.p().fuel >= 1., "{ch:?}: fuel {}", g.p().fuel);
    }
}

#[test]
fn the_aim_turns_and_the_guns_fire_through_a_dash() {
    let mut g = aim_game(Ch::Kestrel);
    let a = aim(&g);
    let mut i = press(1., 0.);
    (i.twist, i.energy, i.ballistic) = (1., true, true);
    update(&mut g, &i, DT);
    i.dash = false;
    let (shots, mut beaming) = (g.stats.shots, false);
    for _ in 0..15 {
        update(&mut g, &i, DT);
        beaming |= g.p().beam_on;
    }
    assert!(g.p().dash.is_some());
    assert!(
        wrap(aim(&g) - a) > 0.5,
        "the aim held: {}",
        wrap(aim(&g) - a)
    );
    assert!(g.stats.shots > shots || beaming, "no shots mid-dash");
}

#[test]
fn no_dash_when_it_cant() {
    type Try = (&'static str, fn(&mut Game));
    let tries: [Try; 6] = [
        ("knocked down", |g| {
            stompy_sim::down::knock_down(g, g.player, [1., 0.])
        }),
        ("shut down", |g| g.pm().shutdown = true),
        ("staggered", |g| g.pm().stagger = 1.),
        ("in the air", |g| {
            g.pm().air = true;
            g.pm().y += 10.;
        }),
        ("charging a jump", |g| {
            update(
                g,
                &Input {
                    jets: true,
                    ..input()
                },
                DT,
            )
        }),
        ("out of fuel", |g| g.pm().fuel = 0.4),
    ];
    for (name, f) in tries {
        let mut g = aim_game(Ch::Kestrel);
        f(&mut g);
        g.events.clear();
        let mut i = press(1., 0.);
        i.jets = name == "charging a jump";
        update(&mut g, &i, DT);
        assert!(g.p().dash.is_none(), "dashed {name}");
    }
    // Out of fuel, a flat tick says so.
    let mut g = aim_game(Ch::Kestrel);
    g.pm().fuel = 0.;
    g.events.clear();
    update(&mut g, &press(1., 0.), DT);
    assert_eq!(sfx_count(&g, "dash"), 1);
    // DEVELOPER's DASH OFF: a press does nothing at all, and it's kept through a reset.
    let mut g = aim_game(Ch::Kestrel);
    g.no_dash = true;
    update(&mut g, &press(1., 0.), DT);
    assert!(g.p().dash.is_none());
    city_mode(&mut g);
    assert!(g.no_dash);
}

#[test]
fn an_enemy_dashed_into_is_shoved_and_staggered_a_friend_stops_it() {
    for team in [1, 0] {
        let mut g = aim_game(Ch::Kestrel);
        let (p, a) = (g.p().clone(), aim(&g));
        let d = 8.;
        let id = new_mech(
            &mut g,
            Ch::Jackal,
            team,
            p.x + a.sin() * d,
            p.z + a.cos() * d,
            a,
        )
        .unwrap();
        g.mechs[id].ai.still = true;
        let o = (g.mechs[id].x, g.mechs[id].z);
        update(&mut g, &press(0., 1.), DT);
        steps(&mut g, &hold(0., 1.), 30);
        let moved = hypot2(g.mechs[id].x - o.0, g.mechs[id].z - o.1);
        let gap = hypot2(g.p().x - g.mechs[id].x, g.p().z - g.mechs[id].z);
        assert!(gap > g.p().radius(), "went through it");
        if team == 1 {
            assert!(moved > 1.5, "the enemy was shoved {moved} m");
            assert!(sfx_count(&g, "ram") >= 1);
        } else {
            assert!(moved < 1.5, "the friend was shoved {moved} m");
        }
    }
}

#[test]
fn only_you_dash() {
    // The AI never presses it: a battle runs without a dash.
    let mut g = flat_game(Ch::Kestrel, 5);
    for k in 0..3 {
        foe(&mut g, Ch::Jackal, 30. + 10. * k as f32, 40., PI);
    }
    for _ in 0..60 * 5 {
        update(&mut g, &input(), DT);
        assert!(g.mechs.iter().skip(1).all(|m| m.dash.is_none()));
    }
}

/// Prints how far and how fast each demigod dashes, for the spec: `cargo test print_dashes --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn print_dashes() {
    for &ch in Ch::ALL {
        let mut g = aim_game(ch);
        let (d, _, n) = dash_from_standing(&mut g, 1., 0.);
        let landed = g.p().speed;
        steps(&mut g, &hold(1., 0.), 60);
        println!(
            "{ch:?}: {d:.1} m in {:.2} s, lands at {:.1} m/s, a second on {:.1} m/s (top {:.1})",
            n as f32 * DT,
            landed,
            g.p().speed,
            g.p().max_speed
        );
    }
}
