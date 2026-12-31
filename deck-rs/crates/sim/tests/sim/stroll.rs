//! Outside your demigod at home (30-outside-at-home.md): when you're out, what puts you back in,
//! and walking it from out there.
use super::sticks::feet;
use super::*;
use std::f32::consts::FRAC_PI_4;
use stompy_sim::stroll::{home_r, AMBLE, IN_T, QUIET};
use stompy_sim::wreck::CAREFUL;

/// A city of yours, nobody else about, and you in `ch` this far from its middle, facing it.
fn at_home(ch: Ch, far: f32) -> Game {
    let mut g = flat_game(ch, 5);
    let team = g.p().team;
    let c = stompy_sim::city::found(&mut g, v3(0., 0., 0.), team, ch);
    let o = g.cities[c].pos;
    put(&mut g, o.x, o.z - far, 0.);
    g.stroll.allow = true;
    g
}
fn put(g: &mut Game, x: f32, z: f32, yaw: f32) {
    let y = g.ter.height(x, z);
    let p = g.pm();
    (p.x, p.y, p.z, p.yaw, p.twist, p.speed) = (x, y, z, yaw, 0., 0.);
    let id = g.player;
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
}
fn run_for(g: &mut Game, i: &Input, secs: f32) {
    for _ in 0..(secs * 60.) as usize {
        update(g, i, DT);
    }
}

#[test]
fn you_come_out_at_your_own_citys_edge_and_go_in_as_you_leave() {
    let mut g = at_home(Ch::Jackal, 0.);
    let (r, o) = (home_r(&g.cities[0]), g.cities[0].pos);
    put(&mut g, o.x, o.z - r - 30., 0.);
    let ahead = Input { thr: 1., ..input() };
    run_for(&mut g, &input(), 1.);
    assert!(!g.stroll.on, "not home yet");
    let mut out_at = None;
    for _ in 0..600 {
        update(&mut g, &ahead, DT);
        if g.stroll.on {
            out_at = Some(hypot2(g.p().x - o.x, g.p().z - o.z));
            break;
        }
    }
    let d = out_at.expect("out at home");
    assert!((d - r).abs() < 2., "at its edge ({r}): {d}");
    assert!(!g.stroll.cut, "you see it come out");
    // Round and away: in again, past the edge.
    run_for(&mut g, &input(), 1.);
    g.stroll.yaw = PI;
    let run = Input { run: true, ..ahead };
    let mut in_at = None;
    for _ in 0..1200 {
        update(&mut g, &run, DT);
        if !g.stroll.on {
            in_at = Some(hypot2(g.p().x - o.x, g.p().z - o.z));
            break;
        }
    }
    assert!(in_at.expect("in as you leave") > r + 10.);
}

#[test]
fn only_when_asked_for_and_only_in_your_own_city() {
    let mut g = at_home(Ch::Jackal, 45.);
    g.stroll.allow = false;
    run_for(&mut g, &input(), 2.);
    assert!(!g.stroll.on, "off");
    g.stroll.allow = true;
    g.cities[0].team = 1;
    run_for(&mut g, &input(), 2.);
    assert!(!g.stroll.on, "somebody else's");
    g.cities[0].team = g.p().team;
    run_for(&mut g, &input(), 1.);
    assert!(g.stroll.on);
}

#[test]
fn a_trigger_takes_you_in_facing_where_you_looked_and_then_fires() {
    let mut g = at_home(Ch::Kestrel, 45.);
    run_for(&mut g, &input(), 1.);
    assert!(g.stroll.on);
    g.stroll.yaw = wrap(g.p().yaw + 1.4);
    let look = g.stroll.yaw;
    let shoot = Input {
        ballistic: true,
        ..input()
    };
    let shots = |g: &Game| g.p().flash.frame;
    let before = shots(&g);
    for _ in 0..(IN_T * 60.) as usize - 2 {
        update(&mut g, &shoot, DT);
        assert!(!g.stroll.on, "in at once");
        assert_eq!(shots(&g), before, "nothing fired on the way in");
    }
    run_for(&mut g, &shoot, 0.3);
    assert!(shots(&g) > before, "then it fires");
    let off = wrap(g.p().view_yaw() - look);
    assert!(off.abs() < 0.05, "facing where you looked: {off}");
    // And in you stay, however quiet, till you ask.
    run_for(&mut g, &input(), QUIET + 5.);
    assert!(!g.stroll.on);
    let ask = Input {
        view: true,
        ..input()
    };
    update(&mut g, &ask, DT);
    assert!(g.stroll.on);
}

#[test]
fn in_by_hand_you_stay_in_till_you_ask() {
    let mut g = at_home(Ch::Jackal, 45.);
    run_for(&mut g, &input(), 1.);
    let ask = Input {
        view: true,
        ..input()
    };
    update(&mut g, &ask, DT);
    assert!(!g.stroll.on);
    run_for(&mut g, &input(), QUIET + 5.);
    assert!(!g.stroll.on, "still in");
    // Up at the surgeon and back, you're as you were.
    stompy_sim::city::go_up(&mut g);
    assert!(g.surgeon().is_some());
    run_for(&mut g, &input(), 1.);
    g.seat = Seat::Mech;
    run_for(&mut g, &input(), QUIET + 1.);
    assert!(!g.stroll.on, "still in, after the surgeon");
    update(&mut g, &ask, DT);
    assert!(g.stroll.on, "out as soon as you ask");
}

#[test]
fn a_foe_near_keeps_you_in_but_doesnt_put_you_in() {
    let mut g = at_home(Ch::Jackal, 45.);
    let (x, z) = (g.p().x, g.p().z);
    let foe = foe(&mut g, Ch::Jackal, x, z - 80., 0.);
    g.mechs[foe].ai.still = true;
    run_for(&mut g, &input(), 3.);
    assert!(!g.stroll.on, "kept in");
    g.mechs[foe].alive = false;
    run_for(&mut g, &input(), QUIET + 0.5);
    assert!(g.stroll.on);
    g.mechs[foe].alive = true;
    run_for(&mut g, &input(), 1.);
    assert!(g.stroll.on, "that's for you to say");
}

#[test]
fn it_walks_the_way_you_look_turned_to_go_carefully_or_at_a_run() {
    for &ch in Ch::ALL {
        for k in 0..8 {
            let mut g = at_home(ch, 0.);
            // (nothing in the way: the city's the one thing it needs)
            g.cities[0].buildings.clear();
            let o = g.cities[0].pos;
            put(&mut g, o.x - 24., o.z - 24., 0.3);
            run_for(&mut g, &input(), 0.5);
            assert!(g.stroll.on, "{ch:?}");
            let look = 2.;
            g.stroll.yaw = look;
            let a = k as f32 * FRAC_PI_4;
            let i = Input {
                thr: a.cos(),
                turn: a.sin(),
                ..input()
            };
            // (the view swings after it once left alone: held where it is)
            let held = |g: &mut Game, i: &Input| {
                g.stroll.yaw = look;
                update(g, i, DT);
            };
            for _ in 0..150 {
                held(&mut g, &i);
            }
            let from = (g.p().x, g.p().z);
            let mut top = 0f32;
            for _ in 0..45 {
                held(&mut g, &i);
                top = top.max(g.p().speed);
            }
            let went = wrap((g.p().x - from.0).atan2(g.p().z - from.1) - look - a);
            assert!(went.abs() < 0.15, "{ch:?} {k}: off by {went}");
            let face = wrap(g.p().yaw - look - a);
            assert!(face.abs() < 0.1, "{ch:?} {k}: turned to go: {face}");
            let max = g.p().max_speed;
            assert!(top <= CAREFUL * max, "{ch:?}: careful: {top} of {max}");
            assert!(top > AMBLE * 0.6 * max, "{ch:?}: but it goes: {top}");
            let run = Input { run: true, ..i };
            let mut top = 0f32;
            for _ in 0..90 {
                held(&mut g, &run);
                top = top.max(g.p().speed);
            }
            assert!(top > CAREFUL * max, "{ch:?}: a run");
        }
    }
}

#[test]
fn its_feet_never_slide_out_here() {
    for &ch in Ch::ALL {
        let mut g = at_home(ch, 0.);
        g.cities[0].buildings.clear();
        let o = g.cities[0].pos;
        put(&mut g, o.x - 24., o.z - 24., 0.);
        run_for(&mut g, &input(), 0.5);
        let (slide, stretch) = feet(&mut g, 900, |k| {
            // Any way, stopping between, and about turns.
            let a = (k / 90) as f32 * 2.3;
            let go = if k % 90 < 70 { 1. } else { 0. };
            Input {
                thr: a.cos() * go,
                turn: a.sin() * go,
                twist: if k % 200 < 60 { 0.8 } else { 0. },
                run: k % 300 > 200,
                ..input()
            }
        });
        assert!(slide < 0.02, "{ch:?}: slid {slide}");
        assert!(stretch < 1.25, "{ch:?}: stretched {stretch}");
    }
}

#[test]
fn ambling_about_breaks_nothing() {
    let mut g = at_home(Ch::Jackal, 45.);
    stompy_sim::print::fill(&mut g, 0);
    let o = g.cities[0].pos;
    let up = |g: &Game| -> usize { g.cities[0].buildings.iter().map(|b| b.standing()).sum() };
    let was = up(&g);
    put(&mut g, o.x + 20., o.z - 60., 0.);
    run_for(&mut g, &input(), 0.5);
    assert!(g.stroll.on);
    let mut far = 0.;
    for k in 0..1800 {
        let i = Input {
            thr: 1.,
            turn: (k as f32 * 0.01).sin(),
            ..input()
        };
        // Round and round among the homes.
        if hypot2(g.p().x - o.x, g.p().z - o.z) > 55. {
            g.stroll.yaw = (o.x - g.p().x).atan2(o.z - g.p().z);
        }
        update(&mut g, &i, DT);
        far += g.p().speed * DT;
    }
    assert!(far > 60., "it got about: {far}");
    assert_eq!(up(&g), was, "every storey standing");
}

#[test]
fn it_sets_off_at_once_and_comes_round_without_stopping() {
    // The owner, 2026-12-29: "The controls and movement feels very wonky". Turning right round it
    // was all but stopped for a second, and took one and a half to get going.
    for &ch in Ch::ALL {
        for (moving, k) in [(true, 2), (true, 4), (false, 0), (false, 2), (false, 4)] {
            let mut g = at_home(ch, 0.);
            g.cities[0].buildings.clear();
            let o = g.cities[0].pos;
            put(&mut g, o.x - 24., o.z - 24., 0.);
            run_for(&mut g, &input(), 1.);
            g.stroll.yaw = 0.;
            if moving {
                let ahead = Input { thr: 1., ..input() };
                run_for(&mut g, &ahead, 2.);
            }
            let walk = AMBLE * g.p().max_speed;
            let a = k as f32 * FRAC_PI_4;
            let i = Input {
                thr: a.cos(),
                turn: a.sin(),
                ..input()
            };
            let (mut going, mut there, mut least) = (None, None, f32::MAX);
            for n in 1..=90 {
                let (x, z) = (g.p().x, g.p().z);
                g.stroll.yaw = 0.;
                update(&mut g, &i, DT);
                let (vx, vz) = ((g.p().x - x) / DT, (g.p().z - z) / DT);
                let along = vx * a.sin() + vz * a.cos();
                let t = n as f32 * DT;
                if along > 0.3 {
                    going.get_or_insert(t);
                }
                if along > walk * 0.85 {
                    there.get_or_insert(t);
                }
                least = least.min(hypot2(vx, vz));
            }
            let at = format!("{ch:?} {k} moving {moving}");
            let first = going.expect(&at);
            assert!(first < if moving { 0.6 } else { 0.35 }, "{at}: {first}");
            let there = there.expect(&at);
            assert!(there < 1.1, "{at}: {there}");
            assert!(!moving || least > walk * 0.5, "{at}: slowed to {least}");
        }
    }
}

#[test]
fn the_view_stays_where_you_put_it() {
    // Walking across it or toward it, it doesn't turn; ahead and to a side, it drifts after.
    for (k, most) in [(2, 0.), (-2, 0.), (4, 0.), (3, 0.), (0, 0.), (1, 0.3)] {
        let mut g = at_home(Ch::Kestrel, 0.);
        g.cities[0].buildings.clear();
        run_for(&mut g, &input(), 1.);
        let (a, mut was) = (k as f32 * FRAC_PI_4, g.stroll.yaw);
        let mut fast = 0f32;
        for _ in 0..300 {
            let i = Input {
                thr: a.cos(),
                turn: a.sin(),
                ..input()
            };
            update(&mut g, &i, DT);
            fast = fast.max(wrap(g.stroll.yaw - was).abs() / DT);
            was = g.stroll.yaw;
        }
        assert!(fast <= most + 0.01, "{k}: {fast} rad/s");
        assert!(k != 1 || fast > 0.1, "after you: {fast}");
    }
}

#[test]
fn it_only_walks_like_that_at_home_with_you_outside_it() {
    // 31-the-walk-at-home.md: in the cockpit, away from home and with nobody in them, demigods
    // walk as they do in a fight.
    for &ch in Ch::ALL {
        let mut g = at_home(ch, 45.);
        let team = g.p().team;
        let (x, z) = (g.p().x + 20., g.p().z);
        let other = new_mech(&mut g, ch, team, x, z, 0.).unwrap();
        g.mechs[other].ai.still = true;
        let gait = |g: &Game, id: usize| {
            let l = stompy_sim::gait::gait_of(&g.mechs[id]);
            (l.lift[0], l.crouch)
        };
        let fight = gait(&g, other);
        assert_eq!(gait(&g, g.player), fight, "{ch:?}: not yet");
        run_for(&mut g, &input(), 1.5);
        assert!(g.stroll.on && g.p().jaunt == 1., "{ch:?}");
        let home = gait(&g, g.player);
        assert!(home.0 > fight.0 * 1.3 && home.1 < fight.1 * 0.5, "{ch:?}");
        assert_eq!(gait(&g, other), fight, "{ch:?}: nobody in it");
        let ask = Input {
            view: true,
            ..input()
        };
        update(&mut g, &ask, DT);
        run_for(&mut g, &input(), IN_T);
        assert_eq!(gait(&g, g.player), fight, "{ch:?}: in the cockpit");
    }
}

#[test]
fn it_looks_at_robots_and_drops_it_when_you_move() {
    use stompy_sim::jaunt::Eye;
    let mut g = at_home(Ch::Kestrel, 45.);
    stompy_sim::print::fill(&mut g, 0);
    // A robot stood off to its left, in front.
    let camp = g.cities[0].camp;
    let at = v3(g.p().x + 12., 0., g.p().z + 12.);
    let at = v3(at.x, g.ter.height(at.x, at.z), at.z);
    stompy_sim::crowd::born(&mut g, camp, at);
    let (mut bot, mut hands, mut twist) = (false, false, 0f32);
    for _ in 0..60 * 40 {
        // (it stays put)
        for b in g.crowd.bots.iter_mut() {
            b.pos = at;
        }
        update(&mut g, &input(), DT);
        match g.stroll.eye {
            Some(Eye::Bot(p)) => {
                bot |= hypot2(p.x - at.x, p.z - at.z) < 2.;
                twist = twist.max(g.p().twist);
            }
            Some(Eye::Hands) => hands = true,
            _ => {}
        }
    }
    assert!(bot, "it saw the robot");
    assert!(twist > 0.5, "and turned to it: {twist}");
    assert!(hands, "and its own guns");
    // Off you go: nothing holds it.
    let ahead = Input { thr: 1., ..input() };
    update(&mut g, &ahead, DT);
    assert_eq!(g.stroll.eye, None);
    // Past the robot, on tiptoe.
    let mut tip = 0f32;
    for _ in 0..90 {
        let p = g.p();
        let near = v3(p.x + p.yaw.sin() * 6., p.y, p.z + p.yaw.cos() * 6.);
        for b in g.crowd.bots.iter_mut() {
            b.pos = near;
        }
        update(&mut g, &ahead, DT);
        tip = tip.max(g.p().tiptoe);
    }
    assert!(tip > 0.8, "tiptoe: {tip}");
}
