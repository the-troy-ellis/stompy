//! The wrecking ball, knockdowns, mashing up, being thrown (06-knockdown.md).
use super::*;

pub(crate) fn wreck_setup(dist: f32) -> (Game, MechId) {
    let mut g = flat_game(Ch::Puncher, 9);
    let j = foe(&mut g, Ch::Jackal, 0., dist, PI);
    g.mechs[j].hp[Sec::T.i()] = 500.;
    (g, j)
}

#[test]
fn a_wrecking_ball_reaches_far_hits_staggers_and_comes_home() {
    // 35 m: three times the old punch's reach.
    let (mut g, j) = wreck_setup(35.);
    let mut i = input();
    i.punch = true;
    update(&mut g, &i, DT);
    assert!(g.p().melee.is_some());
    let total = |g: &Game| g.mechs[j].hp.iter().sum::<f32>();
    let (t0, mut hit_at, mut out) = (total(&g), None, 0f32);
    for k in 0..300 {
        update(&mut g, &input(), DT);
        if let Some(f) = g.p().flail {
            out = out.max(f.out);
        }
        if hit_at.is_none() && total(&g) < t0 {
            hit_at = Some(k);
            assert!(g.mechs[j].stagger > 0.9, "it staggers");
            assert_eq!(sfx_count(&g, "wreck"), 1);
        }
    }
    let k = hit_at.expect("the ball lands");
    // The wind-up, then a flight you could dodge: not instant.
    assert!(k > 30 && k < 60, "landed at frame {k}");
    assert!(out > 25., "out {out} m on its chain");
    assert!(g.p().flail.is_none() && g.p().melee.is_none(), "home again");
    assert!(
        t0 - total(&g) >= FIST_MELEE.dmg - 0.01,
        "the punch's damage"
    );
}

#[test]
fn a_wrecking_ball_aimed_away_misses_and_reels_in() {
    let (mut g, j) = wreck_setup(30.);
    g.pm().twist = 1.2;
    let t0 = g.mechs[j].hp[Sec::T.i()];
    let mut i = input();
    i.punch = true;
    update(&mut g, &i, DT);
    let mut out = 0f32;
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        if let Some(f) = g.p().flail {
            out = out.max(f.out);
        }
    }
    assert_eq!(g.mechs[j].hp[Sec::T.i()], t0, "a miss");
    assert_eq!(sfx_count(&g, "wreck"), 0);
    assert!(out > 0. && g.p().flail.is_none(), "out and home");
}

#[test]
fn a_staggered_mech_cannot_walk_and_its_legs_buckle() {
    let mut g = flat_game(Ch::Kestrel, 9);
    g.pm().stagger = FIST_CHAIN.stagger;
    let mut i = input();
    i.thr = 1.;
    i.twist = 1.;
    let aim0 = g.p().view_yaw();
    steps(&mut g, &i, 30);
    assert!(g.p().speed.abs() < 0.01, "no walking");
    assert!(g.p().sag.x > 0.2, "the legs buckle: {}", g.p().sag.x);
    let turned = wrap(g.p().view_yaw() - aim0).abs();
    assert!(
        turned < stompy_sim::sticks::AIM_RATE * 0.5 * STAGGER_TURN * 1.1,
        "a slow turn: {turned}"
    );
    steps(&mut g, &i, 60);
    assert!(
        g.p().stagger == 0. && g.p().speed > 0.5,
        "then it walks again"
    );
}

#[test]
fn a_wrecking_ball_on_you_is_the_hardest_feel_there_is() {
    let mut g = flat_game(Ch::Kestrel, 9);
    let e = foe(&mut g, Ch::Puncher, 0., 30., PI);
    g.mechs[e].ai.target = Some(PLAYER);
    g.mechs[e].hp[Sec::T.i()] = 500.;
    assert!(stompy_sim::melee::melee_press(&mut g, e));
    let mut thump = 0f32;
    let mut rang = false;
    for _ in 0..120 {
        g.events.clear();
        update(&mut g, &input(), DT);
        for ev in &g.events {
            if let Event::Thump { haptic, .. } = ev {
                thump = thump.max(*haptic);
            }
        }
        rang |= sfx_count(&g, "ring") > 0;
        if rang {
            break;
        }
    }
    assert!(rang, "your head rings");
    assert!(thump >= 300., "the longest rumble: {thump} ms");
    assert!(g.p().stagger > 0.9 && g.shake > 0.8, "staggered and shaken");
    // Nothing else in the table hits as hard.
    let w = stompy_sim::data::feel_row(Feel::Wrecked);
    for row in stompy_sim::data::FEEL.iter() {
        assert!(row.haptic <= w.haptic && row.kick <= w.kick && row.bass <= w.bass);
    }
}

/// A PURPLE PUNCHER 30 m from the player, its ball thrown at it, run until it lands.
pub(crate) fn wrecked_player(ch: Ch) -> Game {
    let mut g = flat_game(ch, 9);
    let e = foe(&mut g, Ch::Puncher, 0., 30., PI);
    g.mechs[e].ai.target = Some(PLAYER);
    g.mechs[e].ai.still = true; // it throws once and stands
    g.mechs[e].hp[Sec::T.i()] = 500.;
    g.pm().hp[Sec::T.i()] = 500.;
    assert!(stompy_sim::melee::melee_press(&mut g, e));
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        if g.p().stagger > 0. {
            break;
        }
    }
    assert!(g.p().stagger > 0., "the ball lands");
    g
}

#[test]
fn a_wrecking_ball_knocks_two_legs_down_and_slowpoke_stands() {
    let mut g = wrecked_player(Ch::Kestrel);
    assert!(g.p().down.is_some(), "BARRY goes over");
    steps(&mut g, &input(), 60);
    let d = g.p().down.unwrap();
    assert_eq!(d.phase, DownPhase::Lying, "on the ground");
    assert!(stompy_sim::down::lie(g.p()) > 0.9 && g.p().top() < g.p().y + 6.);
    let g = wrecked_player(Ch::Warden);
    assert!(
        g.p().down.is_none() && g.p().stagger > 0.9,
        "SLOWPOKE: staggered, standing"
    );
}

#[test]
fn down_you_are_disabled_and_stay_down_without_mashing() {
    let mut g = wrecked_player(Ch::Kestrel);
    // Thrown, landed, slid to a stop.
    steps(&mut g, &input(), 150);
    let (x, z, yaw) = (g.p().x, g.p().z, g.p().yaw);
    let mut i = input();
    (i.thr, i.turn, i.energy, i.ballistic, i.missile) = (1., 1., true, true, true);
    g.events.clear();
    steps(&mut g, &i, 300);
    let p = g.p();
    assert!(p.down.is_some(), "five seconds and still down");
    assert!((p.yaw - yaw).abs() < 1e-4, "no turning");
    // The knockback's slide settles; five seconds of a full stick would be 50 m and more.
    assert!(hypot2(p.x - x, p.z - z) < 3., "no walking");
    for k in ["laser", "cannon", "missile"] {
        assert_eq!(sfx_count(&g, k), 0, "no {k}");
    }
}

#[test]
fn a_steady_mash_gets_you_up_and_a_slow_one_does_not() {
    let mash = |every: usize, frames: usize| {
        let mut g = wrecked_player(Ch::Kestrel);
        // Mashing too early does nothing: the body is still tumbling.
        let mut i = input();
        for f in 0..30 {
            i.jets = f % 10 < 5;
            update(&mut g, &i, DT);
        }
        assert_eq!(
            g.p().down.unwrap().up,
            0.,
            "presses before it lands and settles don't count"
        );
        while !stompy_sim::down::can_mash(&g.p().down.unwrap()) {
            update(&mut g, &input(), DT);
        }
        for f in 0..frames {
            let mut i = input();
            i.jets = f % every < every / 2;
            update(&mut g, &i, DT);
            if g.p().down.is_none() {
                return Some(f);
            }
        }
        None
    };
    // Six presses a second: up in a couple of seconds.
    let fast = mash(10, 300).expect("a steady mash gets up");
    assert!(fast < 180, "up after {fast} frames");
    // One press a second: three seconds of it, and still down.
    assert!(mash(60, 180).is_none(), "a slow mash barely does");
    // Holding A is one press.
    let mut g = wrecked_player(Ch::Kestrel);
    steps(&mut g, &input(), 60);
    let mut i = input();
    i.jets = true;
    steps(&mut g, &i, 120);
    assert!(g.p().down.unwrap().up <= 1. / MASH_PRESSES + 1e-4);
}

#[test]
fn up_again_the_feet_plant_where_it_stands_and_it_walks() {
    let mut g = wrecked_player(Ch::Kestrel);
    steps(&mut g, &input(), 60);
    for f in 0..300 {
        let mut i = input();
        i.jets = f % 8 < 4;
        update(&mut g, &i, DT);
        if g.p().down.is_none() {
            break;
        }
    }
    assert!(g.p().down.is_none(), "up");
    let p = g.p();
    for (k, f) in p.feet.iter().enumerate().take(p.geo.n_legs) {
        assert!(
            !f.lifted && hypot2(f.pos.x - p.x, f.pos.z - p.z) < 4. * p.ch.scale,
            "foot {k}"
        );
    }
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 90);
    assert!(g.p().speed > 1., "walking again");
}

#[test]
fn a_knocked_down_ai_mashes_itself_up() {
    let mut g = flat_game(Ch::Puncher, 9);
    let j = foe(&mut g, Ch::Kestrel, 0., 30., PI);
    g.mechs[j].hp[Sec::T.i()] = 500.;
    g.mechs[j].ai.aware = true;
    stompy_sim::down::knock_down(&mut g, j, [0., 1.]);
    let mut up = None;
    for f in 0..600 {
        update(&mut g, &input(), DT);
        if g.mechs[j].down.is_none() {
            up = Some(f);
            break;
        }
    }
    assert!(up.is_some(), "it gets itself up");
}

#[test]
fn a_wrecking_ball_throws_you_off_the_ground_and_you_land_and_slide() {
    let mut g = wrecked_player(Ch::Kestrel);
    let (ground, x0, z0) = (g.p().y, g.p().x, g.p().z);
    let (mut peak, mut landed_at, mut slammed_in_air) = (0f32, None, false);
    for f in 0..240 {
        update(&mut g, &input(), DT);
        let p = g.p();
        peak = peak.max(p.y - ground);
        if p.air && p.down.is_some_and(|d| d.phase == DownPhase::Lying) {
            slammed_in_air = true;
        }
        if landed_at.is_none() && !p.air && f > 2 {
            landed_at = Some((f, p.x, p.z));
        }
    }
    assert!(peak > 1., "lifted off the ground: {peak} m");
    assert!(!slammed_in_air, "the slam waits for the ground");
    let (f, lx, lz) = landed_at.expect("it lands");
    assert!(f > 20, "a flight, not a hop: landed at frame {f}");
    assert!(hypot2(lx - x0, lz - z0) > 2., "thrown back");
    let p = g.p();
    assert!(hypot2(p.x - lx, p.z - lz) > 1., "and slides on");
    assert!(!p.thrown && p.skid <= 0. && p.down.is_some());
}

#[test]
fn slowpoke_is_lifted_less_lands_on_its_feet_and_its_feet_slide_with_it() {
    let barry_peak = {
        let mut g = wrecked_player(Ch::Kestrel);
        let ground = g.p().y;
        let mut peak = 0f32;
        for _ in 0..120 {
            update(&mut g, &input(), DT);
            peak = peak.max(g.p().y - ground);
        }
        peak
    };
    let mut g = wrecked_player(Ch::Warden);
    let ground = g.p().y;
    let mut peak = 0f32;
    let mut skidding = None;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        let p = g.p();
        peak = peak.max(p.y - ground);
        if p.skid > 0. && skidding.is_none() {
            skidding = Some((p.x, p.z, p.feet[0].pos));
        }
    }
    assert!(
        peak > 0.3 && peak < barry_peak,
        "a hop: {peak} m to BARRY's {barry_peak}"
    );
    assert!(g.p().down.is_none(), "on its feet");
    let (x, z, f) = skidding.expect("it skids on landing");
    // The skid carried the feet as far as the body.
    let p = g.p();
    let (body, foot) = (
        hypot2(p.x - x, p.z - z),
        hypot2(p.feet[0].pos.x - f.x, p.feet[0].pos.z - f.z),
    );
    assert!(body > 0.5, "it slid: {body} m");
    assert!(
        foot > body * 0.5,
        "its feet slid with it: {foot} m to {body} m"
    );
}
