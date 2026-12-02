//! The digger (09-ground.md, part 4).
use super::*;

// --- the digger (docs/specs/09-ground.md, part 4) ---------------------------------------------
use stompy_sim::digger::{depth_at, Did, Phase, PITCH_MAX};

/// Free play on the fine ground, playing the digger.
/// The digger in free play in the forest, whose ground holds a tunnel (no sand, snow or ash to
/// slump into it): for the tests of rolling through tunnels, not of the ground falling in.
pub(crate) fn tunnel_game(seed: u32) -> Game {
    let mut g = Game::new(seed);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Forest,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        seed,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    dig_mode(&mut g);
    steps(&mut g, &input(), 30); // dropped onto the ground
    g
}
pub(crate) fn dig_game(seed: u32) -> Game {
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
        false,
    );
    dig_mode(&mut g);
    steps(&mut g, &input(), 30); // dropped onto the ground
    g
}

pub(crate) fn dg(g: &Game) -> &stompy_sim::digger::Digger {
    g.digger.as_ref().unwrap()
}

/// One press and release of a button, then `rest` frames of `hold`.
pub(crate) fn tap(g: &mut Game, set: fn(&mut Input), hold: &Input, rest: usize) -> Vec<Did> {
    let mut i = *hold;
    set(&mut i);
    let mut did = vec![];
    update(g, &i, DT);
    did.extend(dg(g).last);
    for _ in 0..rest {
        update(g, hold, DT);
        did.extend(dg(g).last);
    }
    did
}

pub(crate) fn a(i: &mut Input) {
    i.jets = true;
}

pub(crate) fn b(i: &mut Input) {
    i.centre = true;
}

/// X: curl up, or stand up.
pub(crate) fn x(i: &mut Input) {
    i.target = true;
}

/// Curled up in a ball (X), and settled.
pub(crate) fn curled(g: &mut Game) {
    if !dg(g).ball {
        tap(g, x, &input(), 20);
    }
}

/// A scoop: a punch button (R4, L4, the right stick's click).
pub(crate) fn scoop(i: &mut Input) {
    i.punch = true;
}

#[test]
fn the_digger_rolls_on_the_surface_and_hops() {
    let mut g = dig_game(5);
    assert_eq!(dg(&g).phase, Phase::Rolling);
    let did = tap(&mut g, x, &input(), 20);
    assert!(did.contains(&Did::Curl) && dg(&g).ball && dg(&g).open < 0.1);
    let go = Input { thr: 1., ..input() };
    steps(&mut g, &go, 180);
    let d = dg(&g);
    assert!(d.speed() > 10., "it gets rolling: {}", d.speed());
    let h = g.ter.height(d.pos.x, d.pos.z);
    assert!(
        (d.pos.y - stompy_sim::digger::ROLL_R - h).abs() < 0.6,
        "on the ground"
    );
    // A hops it, and it comes down again.
    let did = tap(&mut g, a, &go, 120);
    assert!(did.contains(&Did::Hop));
    assert_eq!(dg(&g).phase, Phase::Rolling);
    // Let go and it rolls to a stop; X and it stands up.
    steps(&mut g, &input(), 400);
    assert!(dg(&g).speed() < 1.5 && dg(&g).open < 0.1);
    let did = tap(&mut g, x, &input(), 40);
    assert!(did.contains(&Did::Uncurl) && dg(&g).open > 0.9);
    // Nobody can target your parked mech, and the sandbox doesn't end.
    assert!(!g.targetable(PLAYER));
    assert_eq!(g.state, State::Play);
}

/// The right stick tilted up (+) or down (-), with the stick full ahead and the buckets out.
pub(crate) fn bore(pitch: f32) -> Input {
    Input {
        thr: 1.,
        energy: true,
        pitch,
        ..input()
    }
}

#[test]
fn the_right_stick_tilts_its_digging_and_centred_it_holds_its_depth() {
    let mut g = dig_game(6);
    let depth = |g: &Game| depth_at(g, dg(g).pos);
    // B with the buckets out dives it in.
    let did = tap(&mut g, b, &bore(0.), 30);
    assert!(did.contains(&Did::Dive));
    assert_eq!(dg(&g).phase, Phase::Under);
    // Tilted down, it digs down.
    let d0 = depth(&g);
    steps(&mut g, &bore(-0.5), 90);
    let d1 = depth(&g);
    assert!(d1 > d0 + 3., "down: {d0} to {d1}");
    // Centred, level: it holds its depth while it bores on.
    steps(&mut g, &bore(0.), 30);
    let d2 = depth(&g);
    steps(&mut g, &bore(0.), 120);
    assert!(
        (depth(&g) - d2).abs() < 0.6,
        "holds its depth: {d2} to {}",
        depth(&g)
    );
    // Full down: as steep as it goes, and a little at a time the way the stick goes (finer
    // than a layer a tap).
    let mut was = dg(&g).pitch;
    for _ in 0..40 {
        update(&mut g, &bore(-1.), DT);
        let p = dg(&g).pitch;
        assert!(p <= was && was - p < 0.06, "eases: {was} to {p}");
        was = p;
    }
    assert!((dg(&g).pitch + PITCH_MAX).abs() < 0.01);
    steps(&mut g, &bore(-1.), 60);
    assert!(depth(&g) > d2 + 6.);
    // It bored a tunnel behind it, under a roof.
    let back = dg(&g).trail[dg(&g).trail.len() - 6];
    assert!(!g.ter.grid.as_deref().unwrap().solid(back));
    assert!(
        g.ter.height(back.x, back.z) > back.y + 4.,
        "under the ground"
    );
    // Tilted up, it digs up and comes out through the surface, and rolls on.
    let mut did = vec![];
    for _ in 0..900 {
        update(&mut g, &bore(1.), DT);
        did.extend(dg(&g).last);
        if did.contains(&Did::Out) {
            break;
        }
    }
    assert!(did.contains(&Did::Out), "out through the top: {did:?}");
    assert!(!did.contains(&Did::Burst));
    steps(&mut g, &Input { thr: 1., ..input() }, 120);
    assert_eq!(dg(&g).phase, Phase::Rolling);
    assert!(!dg(&g).roofed(&g));
    // Back in, deep; A bursts it straight up and out from any depth.
    tap(&mut g, b, &bore(0.), 10);
    steps(&mut g, &bore(-1.), 150);
    assert!(depth(&g) > 12., "{}", depth(&g));
    let mut did = tap(&mut g, a, &bore(0.), 0);
    for _ in 0..300 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
    }
    assert!(did.contains(&Did::Burst), "{did:?}");
    assert!(
        did.contains(&Did::Pop),
        "lands with the biggest thunk: {did:?}"
    );
    assert!(sfx_count(&g, "pop") > 0 && sfx_count(&g, "bore") > 0);
    assert_eq!(dg(&g).phase, Phase::Rolling);
}

#[test]
fn rolling_into_a_bank_with_the_buckets_out_digs_in_and_up_and_out_on_top() {
    let mut g = dig_game(7);
    // A trench across its way, 8 m deep with steep sides: it drops in, rolls across and meets
    // the far side, a bank.
    let d = dg(&g).clone();
    let side = v3(d.fwd().z, 0., -d.fwd().x);
    let y = d.pos.y - stompy_sim::digger::ROLL_R;
    for k in 0..8 {
        for w in -6..=6 {
            let p = d.pos + d.fwd() * (24. + k as f32 * 2.) + side * (w as f32 * 2.);
            g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
        }
    }
    // Full ahead with the buckets out (RT held), the stick tilted up a little.
    let go = bore(0.5);
    let (mut dived, mut out) = (false, false);
    for _ in 0..900 {
        update(&mut g, &go, DT);
        dived |= dg(&g).last == Some(Did::Dive);
        out |= dived && dg(&g).last == Some(Did::Out);
        if out {
            break;
        }
    }
    assert!(dived, "it went in at the far bank");
    assert!(out, "and dug up it and out on top");
}

#[test]
fn scoops_chain_in_rhythm_and_a_pit_under_a_demigod_knocks_it_down() {
    let mut g = dig_game(8);
    let d = dg(&g).clone();
    let at = d.pos + d.fwd() * 2.;
    let f = foe(&mut g, Ch::Kestrel, at.x, at.z, 0.);
    steps(&mut g, &input(), 30);
    assert!(g.mechs[f].down.is_none());
    // Four scoops in rhythm, straight down where it stands: a chain.
    let mut chain = vec![];
    for _ in 0..4 {
        chain.extend(tap(&mut g, scoop, &input(), 20));
    }
    let n: Vec<u32> = chain
        .iter()
        .filter_map(|d| match d {
            Did::Scoop(n) => Some(*n),
            _ => None,
        })
        .collect();
    assert_eq!(n, vec![1, 2, 3, 4]);
    let mut down = false;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        down |= g.mechs[f].down.is_some();
    }
    assert!(down, "the ground gave way under it");
    // Too slow and the chain starts again.
    tap(&mut g, scoop, &input(), 80);
    assert_eq!(dg(&g).chain, 1);
}

#[test]
fn the_bucket_wheel_spins_as_it_digs_and_the_arms_lower_it_to_dig_down_and_raise_it_to_dig_up() {
    let mut g = dig_game(9);
    let go = Input { thr: 1., ..input() };
    steps(&mut g, &go, 30);
    assert!(dg(&g).wheel_v < 0.5, "riding: the wheel is still");
    assert!(dg(&g).lift.x > 0., "and held up off the ground");
    // A scoop kicks it round and drops it into the bite.
    tap(&mut g, scoop, &input(), 6);
    assert!(dg(&g).wheel_v > 5.);
    assert!(dg(&g).lift.x < 0., "lowered to bite");
    steps(&mut g, &input(), 60);
    // Diving and digging down with the buckets out: lowered, spinning.
    let dig = Input { energy: true, ..go };
    tap(&mut g, b, &dig, 10);
    let hold = bore(-1.);
    let mut low: f32 = 0.;
    for _ in 0..40 {
        update(&mut g, &hold, DT);
        low = low.min(dg(&g).lift.x);
    }
    assert!(low < -0.4, "lowered to dig down: {low}");
    assert!(dg(&g).wheel_v > 3., "spinning as it bores");
    steps(&mut g, &dig, 60);
    // Digging up: raised.
    let up = bore(1.);
    let mut high: f32 = -1.;
    for _ in 0..40 {
        update(&mut g, &up, DT);
        high = high.max(dg(&g).lift.x);
    }
    assert!(high > 0.3, "raised to dig up: {high}");
}

#[test]
fn with_the_buckets_in_it_rolls_along_its_tunnel_without_digging() {
    let mut g = tunnel_game(10);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    // Without the buckets out, B doesn't dive it in.
    let did = tap(&mut g, b, &input(), 30);
    assert!(!did.contains(&Did::Dive));
    // Buckets out: dive and bore 60 m or so, down a little and then level.
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.5), 40);
    steps(&mut g, &dig, 160);
    assert_eq!(dg(&g).phase, Phase::Under);
    let end = dg(&g).pos;
    let fwd = dg(&g).fwd();
    // Buckets in: it drops onto the tunnel's floor and stops boring.
    let coast = Input { thr: 1., ..input() };
    g.events.clear();
    steps(&mut g, &coast, 180);
    assert_ne!(dg(&g).phase, Phase::Under);
    assert!(dg(&g).roofed(&g), "still in its tunnel");
    assert_eq!(sfx_count(&g, "bore"), 0, "nothing dug");
    assert!(
        (dg(&g).pos - end).dot(fwd) < 1.5,
        "it stops at the tunnel's end: {}",
        (dg(&g).pos - end).dot(fwd)
    );
    // And sits still on the floor, not bouncing between floor and roof.
    let y0 = dg(&g).pos.y;
    for _ in 0..30 {
        update(&mut g, &input(), DT);
        assert!((dg(&g).pos.y - y0).abs() < 0.3, "{} {y0}", dg(&g).pos.y);
    }
    // Back along it (held back it turns round, then ahead): it rolls the length of its
    // tunnel without cutting into the walls.
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 30);
    steps(&mut g, &coast, 90);
    assert!((dg(&g).pos - end).dot(fwd) < -8., "rolled back down it");
    assert!(dg(&g).roofed(&g), "still in it");
    assert_eq!(sfx_count(&g, "bore"), 0);
    // Buckets out again: it bores on from where it is.
    steps(&mut g, &dig, 30);
    assert_eq!(dg(&g).phase, Phase::Under);
    assert!(sfx_count(&g, "bore") > 0);
}

#[test]
fn dug_straight_down_it_digs_its_way_back_up_and_out() {
    use stompy_sim::digger::ROLL_R;
    let mut g = dig_game(11);
    let o = dg(&g).pos;
    // Two chains of scoops straight down where it stands: a pit deeper than it is tall.
    for _ in 0..2 {
        for _ in 0..4 {
            tap(&mut g, scoop, &input(), 20);
        }
        steps(&mut g, &input(), 60);
    }
    let d = dg(&g).clone();
    assert!(d.pos.y < o.y - 6., "down a pit: {} from {}", d.pos.y, o.y);
    assert!(
        hypot2(d.pos.x - o.x, d.pos.z - o.z) < 3.,
        "straight down, not off sideways"
    );
    assert!(!d.roofed(&g), "open to the sky");
    // Rolling alone can't climb out of it.
    let fw = Input { thr: 1., ..input() };
    steps(&mut g, &fw, 120);
    assert!(dg(&g).pos.y < o.y - 4.);
    // Buckets out, pushing on, the right stick tilted up: it digs up the wall and out.
    let dig = bore(1.);
    let mut out = false;
    for _ in 0..600 {
        update(&mut g, &dig, DT);
        let d = dg(&g);
        let h = g.ter.undug(d.pos.x, d.pos.z);
        if d.pos.y > h + ROLL_R - 1. && hypot2(d.pos.x - o.x, d.pos.z - o.z) > 8. {
            out = true;
            break;
        }
    }
    assert!(out, "out on the surface again");
    assert!(sfx_count(&g, "bore") > 0, "it dug its way");
}

#[test]
fn the_digger_is_slowest_digging_quicker_rolling_and_quickest_in_its_tunnels() {
    // Its top speed over five seconds of the stick full ahead.
    let top = |g: &mut Game, i: &Input| {
        let mut best: f32 = 0.;
        for _ in 0..300 {
            update(g, i, DT);
            best = best.max(dg(g).speed());
        }
        best
    };
    let go = Input { thr: 1., ..input() };
    let dig = Input { energy: true, ..go };
    // Rolling on the surface.
    let mut g = dig_game(12);
    curled(&mut g);
    let surface = top(&mut g, &go);
    // Digging: down into the earth, and boring on level.
    let mut g = dig_game(12);
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.6), 40);
    let digging = top(&mut g, &dig);
    // Rolling through a long straight tunnel of its own, 10 m down, buckets in.
    let mut g = dig_game(12);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 10.;
    let a = v3(d.pos.x, y, d.pos.z);
    g.ter.dig(a, a + d.fwd() * 260., 3.);
    g.digger.as_mut().unwrap().pos = a - v3(0., 0.5, 0.);
    curled(&mut g);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).roofed(&g), "in the tunnel");
    let tunnel = top(&mut g, &go);
    assert!(
        digging < surface && surface < tunnel,
        "digging {digging:.1}, surface {surface:.1}, tunnel {tunnel:.1} m/s"
    );
    assert!(tunnel > surface * 1.4, "the tunnels are much the quickest");
}

#[test]
fn it_rides_its_tubes_round_every_bend_at_speed_and_out_of_the_mouth() {
    let mut g = tunnel_game(13);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    // Dive, down a way, and bore a winding tunnel.
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.5), 30);
    for k in 0..6 {
        let turn = if k % 2 == 0 { 0.6 } else { -0.6 };
        steps(&mut g, &Input { turn, ..dig }, 60);
    }
    assert_eq!(g.tubes.list.len(), 1, "its path, recorded");
    assert!(g.tubes.list[0].len() > 20);
    // Buckets in: it rolls on along its tunnel, against its walls, and comes to rest at the
    // dead end (rocking a moment from the bump).
    steps(&mut g, &input(), 90);
    assert!(dg(&g).in_tube > 0., "in its tube");
    assert!(dg(&g).speed() < 0.5, "stopped at the dead end");
    g.events.clear();
    // Held back: it turns round. Then full ahead, back the way it came.
    steps(
        &mut g,
        &Input {
            thr: -1.,
            ..input()
        },
        30,
    );
    let go = Input { thr: 1., ..input() };
    let (mut top, mut slow_after_1s) = (0f32, f32::MAX);
    let mut out = false;
    for f in 0..400 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        top = top.max(d.vel.len());
        if (60..150).contains(&f) {
            slow_after_1s = slow_after_1s.min(d.vel.len());
        }
        if d.in_tube <= 0. && !d.roofed(&g) {
            out = true;
            break;
        }
    }
    assert!(top > 22., "flat out through the bends: {top}");
    assert!(
        slow_after_1s > 12.,
        "never caught on a wall: {slow_after_1s}"
    );
    assert!(out, "out of the mouth it went in by");
    assert_eq!(sfx_count(&g, "bore"), 0, "the ride digs nothing");
}

#[test]
fn at_a_junction_the_stick_picks_the_way() {
    let ride = |turn: f32| {
        let mut g = tunnel_game(14);
        let d = dg(&g).clone();
        let y = g.ter.undug(d.pos.x, d.pos.z) - 12.;
        let o = v3(d.pos.x, y, d.pos.z);
        // A stem 40 m straight ahead (+z), then straight on, or off to the left (+x).
        let stem: Vec<V3> = (0..=20).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
        let on: Vec<V3> = (20..=45).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
        let off: Vec<V3> = (0..=20)
            .map(|k| {
                let a = k as f32 / 20. * 1.2;
                o + v3(0., 0., 40.) + v3((1. - a.cos()) * 34., 0., a.sin() * 34.)
            })
            .collect();
        for path in [&stem, &on, &off] {
            for w in path.windows(2) {
                g.ter.dig(w[0], w[1], 3.);
            }
            g.tubes.list.push(path.clone());
        }
        let dd = g.digger.as_mut().unwrap();
        (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
        steps(
            &mut g,
            &Input {
                thr: 1.,
                turn,
                ..input()
            },
            240,
        );
        dg(&g).pos - o
    };
    let straight = ride(0.);
    assert!(
        straight.x.abs() < 3. && straight.z > 60.,
        "straight on: {straight:?}"
    );
    let left = ride(1.);
    // (the branch bends away left: 21 m along it, it's 7 m off the straight)
    assert!(left.x > 5. && left.z > 50., "off to the side: {left:?}");
}

#[test]
fn a_tube_through_a_dug_out_cavity_lets_it_go_and_it_rolls_free() {
    // The owner, 2026-11-30: "if you dig out an open space underground, then the pipe becomes an
    // invisible road you roll back and forth around in the pattern you dug it out in".
    let mut g = tunnel_game(15);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 14.;
    let o = v3(d.pos.x, y, d.pos.z);
    // A tunnel 30 m ahead (+z), then a cavity 32 m across, dug out back and forth: one tube
    // the whole way, zigzagging through the cavity.
    let mut path: Vec<V3> = (0..=15).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    path.extend((1..=16).map(|k| o + v3((k as f32 * 0.6).sin() * 10., 0., 30. + k as f32 * 2.)));
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    for x in -8..=8 {
        let x = x as f32 * 2.;
        g.ter.dig(o + v3(x, 0., 30.), o + v3(x, 0., 64.), 3.5);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
    let go = Input { thr: 1., ..input() };
    // No track: the tunnel's walls guide it, and out in the cavity nothing does. It goes on
    // the way it was going, not round the zigzag its tube took.
    // (The rolling engine has no tubes in it at all: only the ground's own shape guides it.)
    let mut widest = 0f32;
    for _ in 0..240 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        let z = d.pos.z - o.z;
        if z > 36. && z < 60. {
            widest = widest.max((d.pos.x - o.x).abs());
        }
        assert_ne!(d.phase, Phase::Under);
    }
    assert!(dg(&g).pos.z - o.z > 60., "on through the cavity");
    assert!(widest < 3., "straight on, not round the zigzag: {widest}");
}

#[test]
fn rolling_across_an_old_tube_in_a_dug_out_space_nothing_pulls_it() {
    // The owner, 2026-12-01: "it still feels like it can lock onto an invisible track when you
    // don't want it to". A tube bored straight through, then the ground round it dug out into
    // a hall: rolled across the tube's line at an angle, it goes straight over it.
    let mut g = tunnel_game(24);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 14.;
    let o = v3(d.pos.x, y, d.pos.z);
    let path: Vec<V3> = (0..=30).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    for x in -10..=10 {
        let x = x as f32 * 2.;
        g.ter.dig(o + v3(x, 0., 4.), o + v3(x, 0., 56.), 3.5);
    }
    let dd = g.digger.as_mut().unwrap();
    let way = v3(1., 0., 1.).norm();
    dd.pos = o + v3(-12., -0.8, 12.);
    dd.heading = way.x.atan2(way.z);
    dd.cam_yaw = dd.heading;
    (dd.ball, dd.vel, dd.roll_w) = (true, way * 12., 12.);
    steps(&mut g, &input(), 10);
    let mut worst = 0f32;
    for _ in 0..120 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        let h = v3(d.vel.x, 0., d.vel.z);
        // (until it's well over, before it reaches the hall's far wall)
        if h.len() > 2. && d.pos.x - o.x < 10. {
            worst = worst.max(h.norm().dot(way).clamp(-1., 1.).acos());
        }
    }
    assert!(worst < 0.1, "straight across: off by {worst} radians");
    assert!(dg(&g).pos.x - o.x > 4., "over the tube's line");
}

#[test]
fn a_mouth_funnels_it_in_from_off_to_the_side_and_it_keeps_its_speed() {
    // The owner, 2026-11-30: "It should feel like a pinball machine where the ball smoothly
    // flys through existing tunnels."
    use stompy_sim::digger::{R, ROLL_R};
    let mut g = tunnel_game(16);
    let d = dg(&g).clone();
    let o = d.pos;
    // A tunnel's mouth 20 m ahead (+z) on the surface, going down into the ground.
    let mouth = o + v3(0., R - ROLL_R, 20.);
    let path: Vec<V3> = (0..=30)
        .map(|k| mouth + v3(0., -0.42, 1.).norm() * (k as f32 * 2.))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    // Rolling at it fast, 2 m off its line and a little across it.
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o + v3(2.2, 0., 0.);
    dd.heading = -0.06;
    dd.vel = dd.fwd() * 16.;
    (dd.ball, dd.roll_w) = (true, 16.);
    let go = Input { thr: 1., ..input() };
    let (mut caught, mut deepest) = (None, f32::MAX);
    for f in 0..180 {
        let (p0, v0) = (dg(&g).pos, dg(&g).vel.len());
        update(&mut g, &go, DT);
        let d = dg(&g);
        assert!(
            (d.pos - p0).len() < 0.8,
            "never snaps: {} at frame {f}",
            (d.pos - p0).len()
        );
        if d.in_tube > 0. {
            deepest = deepest.min(d.pos.y);
        }
        if caught.is_none() && d.in_tube > 0. {
            caught = Some(f);
            assert!(
                d.vel.len() > v0 * 0.8,
                "keeps its speed: {v0} to {}",
                d.vel.len()
            );
        }
    }
    assert!(caught.is_some(), "in it went");
    assert!(deepest < o.y - 3., "in and down it went: {}", deepest - o.y);
}

/// LT held: spinning up.
pub(crate) fn rev_in(i: Input) -> Input {
    Input { missile: true, ..i }
}

/// A trench across its way 24 m ahead, 8 m deep with steep sides, 16 m wide.
pub(crate) fn trench(g: &mut Game) {
    let d = dg(g).clone();
    let side = v3(d.fwd().z, 0., -d.fwd().x);
    let y = d.pos.y - stompy_sim::digger::ROLL_R;
    for k in 0..8 {
        for w in -6..=6 {
            let p = d.pos + d.fwd() * (24. + k as f32 * 2.) + side * (w as f32 * 2.);
            g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
        }
    }
}

#[test]
fn standing_it_walks_on_planted_feet_and_stops_where_its_let_go() {
    use stompy_sim::digger::WALK_MAX;
    // The owner, 2026-12-01: "Lets try out walking as its own thing".
    let mut g = dig_game(17);
    assert!(!dg(&g).ball && dg(&g).open > 0.9, "it starts on its feet");
    let go = Input { thr: 1., ..input() };
    let (mut steps_n, mut top) = (0, 0f32);
    let mut was = dg(&g).clone();
    for _ in 0..240 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        top = top.max(d.speed());
        steps_n += (d.last == Some(Did::Step)) as i32;
        // Feet never slide: a foot planted last frame and this one hasn't moved.
        for k in 0..2 {
            if was.feet_ok && d.feet_ok && !was.feet[k].lifted && !d.feet[k].lifted {
                assert!(
                    (d.feet[k].pos - was.feet[k].pos).len() < 1e-4,
                    "foot {k} slid"
                );
            }
        }
        was = d.clone();
    }
    assert!(
        top > WALK_MAX - 0.5 && top < WALK_MAX + 0.01,
        "walking pace: {top}"
    );
    assert!(steps_n >= 8, "footfalls: {steps_n}");
    assert!(sfx_count(&g, "step") > 0);
    // Let go: it stops at once and stays put.
    steps(&mut g, &input(), 20);
    assert!(dg(&g).speed() < 0.05);
    let at = dg(&g).pos;
    steps(&mut g, &input(), 120);
    assert!((dg(&g).pos - at).len() < 0.05, "stays put");
    // The stick points where to go, relative to the camera: pointed left, it steps round to
    // face that way and walks off that way.
    let c = dg(&g).cam_yaw;
    let left = v3(c.cos(), 0., -c.sin());
    let mut turned_steps = 0;
    for _ in 0..90 {
        update(
            &mut g,
            &Input {
                turn: 1.,
                ..input()
            },
            DT,
        );
        turned_steps += (dg(&g).last == Some(Did::Step)) as i32;
    }
    assert!(turned_steps >= 2, "steps as it turns: {turned_steps}");
    let went = dg(&g).pos - at;
    assert!(went.dot(left) > 2., "off to the left: {went:?}");
    // A hops it, and it lands on its feet.
    let did = tap(&mut g, a, &input(), 90);
    assert!(did.contains(&Did::Hop));
    assert_eq!(dg(&g).phase, Phase::Rolling);
    assert!(dg(&g).feet_ok && !dg(&g).ball);
}

#[test]
fn standing_it_wont_walk_up_a_wall() {
    let mut g = dig_game(7);
    trench(&mut g);
    let y0 = dg(&g).pos.y;
    // It walks off the edge, lands in the trench, and walks into the far side: a wall.
    steps(&mut g, &Input { thr: 1., ..input() }, 900);
    let d = dg(&g);
    assert!(
        d.pos.y < y0 - 4.,
        "still down in the trench: {} from {y0}",
        d.pos.y
    );
    assert!(!d.ball, "on its feet");
}

#[test]
fn x_curls_it_up_and_stands_it_up_braking_first_at_speed() {
    use stompy_sim::digger::WALK_MAX;
    let mut g = dig_game(18);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 240);
    assert!(dg(&g).speed() > 15.);
    // Stand up at speed: it brakes, still a ball, and stands once it's slow.
    let did = tap(&mut g, x, &input(), 0);
    assert!(did.contains(&Did::Uncurl));
    steps(&mut g, &input(), 5);
    assert!(dg(&g).open < 0.5, "still curled while fast");
    steps(&mut g, &input(), 90);
    assert!(dg(&g).speed() <= WALK_MAX + 1.);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).open > 0.9 && dg(&g).feet_ok, "standing");
    assert!(sfx_count(&g, "curl") >= 2);
}

#[test]
fn lt_spins_it_up_in_place_and_letting_go_launches_it() {
    use stompy_sim::digger::{BOOST, REV_T};
    // Standing, LT held: it curls, stays where it is, and spins up.
    let mut g = dig_game(19);
    let at = dg(&g).pos;
    let h0 = dg(&g).heading;
    let rev = rev_in(Input {
        turn: 0.5,
        ..input()
    });
    steps(&mut g, &rev, (REV_T * 60.) as usize + 10);
    let d = dg(&g).clone();
    assert!(d.ball && d.rev == 1., "spun up all the way: {}", d.rev);
    assert!(hypot2(d.pos.x - at.x, d.pos.z - at.z) < 0.5, "in place");
    assert!(d.roll_w > BOOST, "spinning: {}", d.roll_w);
    assert!(wrap(d.heading - h0).abs() > 0.3, "it aims as it revs");
    assert!(sfx_count(&g, "rev") > 3);
    // Let go: launched, skidding and then gripping away.
    let mut did = vec![];
    let mut skid = false;
    let mut top = 0f32;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        let d = dg(&g);
        did.extend(d.last);
        skid |= d.roll_w > d.vel.dot(d.fwd()) + 5.;
        top = top.max(d.speed());
    }
    assert!(did.contains(&Did::Boost));
    assert!(skid, "it skids before it grips");
    assert!(top > BOOST * 0.85, "away at speed: {top}");
    assert!(sfx_count(&g, "boost") == 1);
    // A blip of LT does nothing; half a spin-up goes slower.
    let mut g = dig_game(19);
    curled(&mut g);
    steps(&mut g, &rev_in(input()), 4);
    let did = tap(&mut g, |_| {}, &input(), 60);
    assert!(!did.contains(&Did::Boost) && dg(&g).speed() < 1.);
    steps(&mut g, &rev_in(input()), (REV_T * 30.) as usize);
    let mut half = 0f32;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        half = half.max(dg(&g).speed());
    }
    assert!(half > 12. && half < top - 5., "half: {half}, full: {top}");
}

#[test]
fn spun_up_in_a_tube_it_shoots_off_like_a_plunger() {
    use stompy_sim::digger::REV_T;
    let mut g = tunnel_game(14);
    let d = dg(&g).clone();
    let y = g.ter.undug(d.pos.x, d.pos.z) - 12.;
    let o = v3(d.pos.x, y, d.pos.z);
    let path: Vec<V3> = (0..=40).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (o - v3(0., 0.8, 0.), 0., V3::ZERO, true);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).in_tube > 0.);
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    assert!(dg(&g).speed() < 0.5);
    update(&mut g, &input(), DT);
    update(&mut g, &input(), DT);
    let d = dg(&g);
    assert!(
        d.in_tube > 0. && d.vel.len() > 25.,
        "off at once: {}",
        d.vel.len()
    );
}

#[test]
fn launched_at_a_bank_it_never_passes_into_the_ground() {
    use stompy_sim::digger::REV_T;
    let mut g = dig_game(7);
    trench(&mut g);
    curled(&mut g);
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize + 5);
    for f in 0..240 {
        update(&mut g, &input(), DT);
        let d = dg(&g);
        assert!(!g.ter.solid(d.pos), "inside the ground at frame {f}");
    }
}

#[test]
fn the_stick_steers_relative_to_the_camera_and_the_camera_follows() {
    // The owner, 2026-12-01: "Steering". Pulled back from standing still, it turns round and
    // rolls toward the camera rather than backing up.
    let mut g = dig_game(20);
    curled(&mut g);
    let c = dg(&g).cam_yaw;
    let (ahead, left) = (v3(c.sin(), 0., c.cos()), v3(c.cos(), 0., -c.sin()));
    let at = dg(&g).pos;
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 150);
    let d = dg(&g);
    assert!(
        (d.pos - at).dot(ahead) < -5.,
        "rolled back toward the camera"
    );
    assert!(
        d.vel.dot(d.fwd()) > 3.,
        "facing the way it's going, not backing"
    );
    // Rolling fast, pulled back: it brakes before it turns.
    let mut g = dig_game(20);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 180);
    let (h0, v0) = (dg(&g).heading, dg(&g).speed());
    steps(&mut g, &back, 20);
    assert!(dg(&g).speed() < v0 - 3., "brakes");
    assert!(wrap(dg(&g).heading - h0).abs() < 0.3, "before it turns");
    // Pointed left and held, it goes left, and the camera comes round after it, lazily (held,
    // it makes a wide circle).
    let mut g = dig_game(20);
    curled(&mut g);
    let at = dg(&g).pos;
    steps(
        &mut g,
        &Input {
            turn: 1.,
            ..input()
        },
        120,
    );
    let d = dg(&g);
    assert!((d.pos - at).dot(left) > 10., "went left");
    assert!(
        wrap(d.cam_yaw - c) > 0.6 && wrap(d.cam_yaw - c) < 2.,
        "the camera swings round after it: {}",
        d.cam_yaw
    );
    // Swung round with the right stick, the camera holds there; then up on the stick walks it
    // off the way the camera now looks.
    let mut g = dig_game(20);
    let c0 = dg(&g).cam_yaw;
    steps(
        &mut g,
        &Input {
            twist: 1.,
            ..input()
        },
        20,
    );
    let c1 = dg(&g).cam_yaw;
    assert!(wrap(c1 - c0).abs() > 0.5);
    steps(&mut g, &input(), 90);
    assert!((wrap(dg(&g).cam_yaw - c1)).abs() < 0.01, "holds");
    let at = dg(&g).pos;
    steps(&mut g, &Input { thr: 1., ..input() }, 120);
    let went = dg(&g).pos - at;
    assert!(
        wrap(went.x.atan2(went.z) - c1).abs() < 0.3,
        "off the way the camera looks"
    );
}

/// A tube `path` dug out underground, the digger curled on it at the start, going `speed`
/// along it.
pub(crate) fn on_tube(g: &mut Game, path: Vec<V3>, speed: f32) {
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    let t = (path[1] - path[0]).norm();
    let start = path[0] + t * 2.;
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    dd.pos = start - v3(0., 0.8, 0.);
    dd.heading = t.x.atan2(t.z);
    dd.cam_yaw = dd.heading;
    (dd.ball, dd.vel, dd.roll_w) = (true, t * speed, speed);
}

/// Underground, 12 m down, below where the digger is: a straight stem 30 m ahead (+z) and then
/// a bend to its right (toward -x) round a circle `r` across, `turn` radians of it.
pub(crate) fn bend_path(g: &Game, r: f32, turn: f32) -> Vec<V3> {
    let d = dg(g);
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 12., d.pos.z);
    let mut path: Vec<V3> = (0..15).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    let n = (r * turn / 2.).ceil() as usize;
    path.extend((0..=n).map(|k| {
        let a = k as f32 / n as f32 * turn;
        o + v3(-(1. - a.cos()) * r, 0., 30. + a.sin() * r)
    }));
    path
}

#[test]
fn in_a_tube_it_swings_on_the_wall_like_a_half_pipe() {
    // The owner, 2026-12-01, picked the half-pipe for the tunnels.
    let mut g = tunnel_game(21);
    let path = bend_path(&g, 40., 0.1);
    on_tube(&mut g, path, 0.);
    steps(&mut g, &input(), 20);
    assert!(dg(&g).in_tube > 0.);
    // Leaning left (the stick), it rides up its left wall and holds there.
    steps(
        &mut g,
        &Input {
            turn: 1.,
            ..input()
        },
        150,
    );
    let b = dg(&g).bank;
    assert!(b > 0.5 && b < 1.3, "up the left wall: {b}");
    // Let go, it swings back down and settles at the bottom.
    let mut most = 0f32;
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        most = most.min(dg(&g).bank);
    }
    assert!(most < -0.05, "swings past the bottom: {most}");
    assert!(dg(&g).bank.abs() < 0.15, "and settles: {}", dg(&g).bank);
}

#[test]
fn a_bend_at_speed_flings_it_up_the_outside_wall_and_carving_it_gains() {
    // Through a bend to the right at speed, it rides up the outside (left) wall.
    let ride = |lean: f32| {
        let mut g = tunnel_game(22);
        let path = bend_path(&g, 30., 1.4);
        let n = path.len();
        on_tube(&mut g, path, 26.);
        // Coasting, so the stick's push doesn't hide what the bend does.
        let i = Input {
            turn: lean,
            ..input()
        };
        let end = g.tubes.list[0][n - 3];
        let mut most = 0f32;
        for _ in 0..150 {
            update(&mut g, &i, DT);
            most = most.max(dg(&g).bank);
            // Out of the bend, near the tube's end: how fast now.
            if (dg(&g).pos - end).len() < 6. {
                break;
            }
        }
        (most, dg(&g).vel.len())
    };
    let (up, free) = ride(0.);
    assert!(up > 0.5, "flung up the outside wall: {up}");
    // Leaning into the outside wall (pushing up it where the bend flings it) comes out quicker
    // than leaning against it.
    let (_, with) = ride(1.);
    let (_, against) = ride(-1.);
    assert!(
        with > against,
        "with {with:.1}, free {free:.1}, against {against:.1} m/s"
    );
}

#[test]
fn speed_is_heard_and_felt() {
    let mut g = tunnel_game(23);
    curled(&mut g);
    g.events.clear();
    steps(&mut g, &Input { thr: 1., ..input() }, 240);
    assert!(sfx_count(&g, "roll") > 10, "the rush of rolling");
    let path = bend_path(&g, 40., 0.5);
    on_tube(&mut g, path, 30.);
    g.events.clear();
    steps(&mut g, &Input { thr: 1., ..input() }, 60);
    assert!(sfx_count(&g, "roll") > 8, "the whoosh in a tube");
}

/// Curled, up in the air `h` m over where it is, going `speed` ahead.
pub(crate) fn airborne(g: &mut Game, h: f32, speed: f32) {
    curled(g);
    let dd = g.digger.as_mut().unwrap();
    dd.pos.y += h;
    dd.vel = dd.fwd() * speed;
    dd.phase = Phase::Air;
}

#[test]
fn the_gyro_spins_up_on_the_move_steers_stiffer_and_dumps_into_speed() {
    use stompy_sim::digger::REV_T;
    // Rolling, LT held: it doesn't brake, its middle spins up.
    let run = |gyro: bool| {
        let mut g = dig_game(25);
        curled(&mut g);
        steps(&mut g, &Input { thr: 1., ..input() }, 150);
        let v0 = dg(&g).speed();
        let i = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        steps(&mut g, &i, (REV_T * 60.) as usize + 5);
        let v1 = dg(&g).speed();
        // Steering hard left for half a second.
        let h0 = dg(&g).heading;
        steps(
            &mut g,
            &Input {
                turn: 1.,
                missile: gyro,
                ..input()
            },
            30,
        );
        let turned = wrap(dg(&g).heading - h0).abs();
        (g, v0, v1, turned)
    };
    let (mut g, v0, v1, turned_gyro) = run(true);
    let (_, _, _, turned_free) = run(false);
    assert!(
        dg(&g).rev == 1. && v1 > v0 * 0.9,
        "spun up on the move: {v0} to {v1}"
    );
    assert!(
        turned_gyro < turned_free * 0.8,
        "stiffer: {turned_gyro} vs {turned_free}"
    );
    // Let go: the spin dumps into speed on top of what it had.
    let before = dg(&g).speed();
    let mut did = vec![];
    let mut top = 0f32;
    for _ in 0..40 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        did.extend(dg(&g).last);
        top = top.max(dg(&g).speed());
    }
    assert!(did.contains(&Did::Boost));
    assert!(top > before + 8., "a burst: {before} to {top}");
}

#[test]
fn in_the_air_it_flips_and_a_clean_landing_gains_speed_a_wipe_loses_it() {
    use std::f32::consts::TAU;
    // Flipped forward one whole turn and let go in time: a clean landing, quicker.
    let flip = |until: f32| {
        let mut g = dig_game(26);
        airborne(&mut g, 25., 14.);
        let mut did = vec![];
        let mut holding = true;
        for _ in 0..240 {
            if holding && dg(&g).tumble[0] >= until {
                holding = false;
            }
            let i = Input {
                thr: if holding { 1. } else { 0. },
                ..input()
            };
            let v = dg(&g).speed();
            update(&mut g, &i, DT);
            let d = dg(&g);
            if let Some(x) = d.last {
                did.push((x, v, d.speed()));
            }
            if d.phase == Phase::Rolling && !did.is_empty() {
                break;
            }
        }
        did
    };
    let clean = flip(TAU - 0.75);
    let (x, v, after) = clean[0];
    assert_eq!(x, Did::Trick(1), "{clean:?}");
    assert!(after > v + 3., "quicker: {v} to {after}");
    // Let go half way round: it comes down wrong, and slower.
    let wipe = flip(TAU * 0.5 - 0.75);
    let (x, v, after) = wipe[0];
    assert_eq!(x, Did::Wipe, "{wipe:?}");
    assert!(after < v * 0.7, "slower: {v} to {after}");
}

#[test]
fn in_the_air_the_gyro_dumps_into_one_dash_and_b_slams_it_down() {
    use stompy_sim::digger::REV_T;
    let mut g = dig_game(27);
    airborne(&mut g, 40., 8.);
    // Spun up in the air, let go with the stick pointed left: a dash that way.
    let c = dg(&g).cam_yaw;
    let left = v3(c.cos(), 0., -c.sin());
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    let v0 = dg(&g).vel;
    let did = tap(&mut g, |i| i.turn = 1., &input(), 0);
    assert!(did.contains(&Did::Dash), "{did:?}");
    assert!((dg(&g).vel - v0).dot(left) > 10., "dashed left");
    // Only once a jump.
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    let did = tap(&mut g, |_| {}, &input(), 0);
    assert!(!did.contains(&Did::Dash));
    // B: slammed down, landing with a thunk.
    let did = tap(&mut g, b, &input(), 0);
    assert!(did.is_empty() && dg(&g).vel.y < -25.);
    let mut did = vec![];
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
    }
    assert!(did.contains(&Did::Slam), "{did:?}");
    assert!(sfx_count(&g, "pop") > 0);
    // With the buckets out, a slam digs it straight in.
    let mut g = dig_game(27);
    airborne(&mut g, 20., 6.);
    let dig = Input {
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dig, 120);
    assert_eq!(dg(&g).phase, Phase::Under, "slammed in, digging");
}

#[test]
fn on_the_gyro_it_rides_a_wall_and_a_kicks_it_off() {
    // A trench 8 m deep and 14 m wide running ahead (+z), with steep sides.
    let ride = |gyro: bool, kick: bool| {
        let mut g = dig_game(28);
        let d = dg(&g).clone();
        let y = d.pos.y - stompy_sim::digger::ROLL_R;
        for k in 0..45 {
            for w in -2..=2 {
                let p = d.pos + v3(w as f32 * 2., 0., k as f32 * 2.);
                g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
            }
        }
        // On the trench floor, rolling fast, angled at its left (+x) wall, LT held.
        let dd = g.digger.as_mut().unwrap();
        dd.pos = d.pos + v3(0., -6., 4.);
        (dd.ball, dd.heading, dd.cam_yaw) = (true, 0.4, 0.4);
        dd.vel = dd.fwd() * 22.;
        dd.roll_w = 22.;
        if gyro {
            dd.rev = 1.;
        }
        steps(
            &mut g,
            &Input {
                missile: gyro,
                ..input()
            },
            10,
        );
        // (down on the trench floor first)
        while dg(&g).phase != Phase::Rolling {
            update(
                &mut g,
                &Input {
                    missile: gyro,
                    ..input()
                },
                DT,
            );
        }
        let floor = dg(&g).pos.y;
        let i = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        let (mut high, mut on_wall) = (0f32, 0);
        let mut kicked = None;
        for _ in 0..150 {
            let v0 = dg(&g).vel;
            let a = kick && on_wall == 6 && dg(&g).wall.is_some();
            let n = dg(&g).wall;
            update(&mut g, &Input { jets: a, ..i }, DT);
            high = high.max(dg(&g).pos.y - floor);
            on_wall += dg(&g).wall.is_some() as i32;
            if a {
                kicked = Some((dg(&g).last, (dg(&g).vel - v0).dot(n.unwrap()), dg(&g).phase));
                break;
            }
        }
        (high, on_wall, kicked)
    };
    let (high_free, wall_free, _) = ride(false, false);
    let (high, on_wall, _) = ride(true, false);
    assert!(on_wall > 5, "rides the wall on the gyro: {on_wall} frames");
    assert!(
        high > high_free + 0.3,
        "higher up the wall: {high} vs {high_free}"
    );
    // (Without it, held into the wall, it climbs it slowly instead: it doesn't ride it fast.)
    let _ = wall_free;
    // A kicks it off the wall.
    let (_, _, kicked) = ride(true, true);
    let (did, away, phase) = kicked.expect("on the wall");
    assert_eq!(did, Some(Did::WallJump));
    assert!(away > 6. && phase == Phase::Air, "off it: {away}");
}

#[test]
fn a_tunnels_mouth_flings_it_into_the_air() {
    // A tube coming up out of the ground at 30 degrees, the digger rolling up it fast.
    let mut g = tunnel_game(29);
    let d = dg(&g).clone();
    let top = g.ter.undug(d.pos.x, d.pos.z + 40.);
    let up = v3(0., 0.5, 0.866);
    let end = v3(d.pos.x, top + 0.8, d.pos.z + 40.);
    let path: Vec<V3> = (0..=20).rev().map(|k| end - up * (k as f32 * 2.)).collect();
    on_tube(&mut g, path, 28.);
    let mut did = vec![];
    let mut most = 0f32;
    for _ in 0..150 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        did.extend(d.last);
        most = most.max(d.pos.y - g.ter.height(d.pos.x, d.pos.z));
    }
    assert!(did.contains(&Did::Kick), "{did:?}");
    assert!(most > 5., "airborne: {most} m up");
}

/// A demigod standing still `ahead` m in front of the digger, on `team` (1 the enemy's).
pub(crate) fn stood(g: &mut Game, ahead: f32, team: u8) -> MechId {
    let d = dg(g).clone();
    let at = d.pos + d.fwd() * ahead;
    let id = new_mech(g, Ch::Kestrel, team, at.x, at.z, 0.).unwrap();
    g.mechs[id].ai.still = true;
    steps(g, &input(), 20);
    id
}

/// The digger curled and rolling straight at what's ahead at `speed`.
pub(crate) fn rolling_at(g: &mut Game, speed: f32) {
    curled(g);
    let dd = g.digger.as_mut().unwrap();
    dd.cam_yaw = dd.heading;
    dd.vel = dd.fwd() * speed;
    dd.roll_w = speed;
}

#[test]
fn rammed_fast_a_demigod_goes_down_slower_it_is_shoved_and_the_digger_bounces_off() {
    // The owner, 2026-12-01: momentum hits, "a natural fit".
    struct Ram {
        did: Vec<Did>,
        down: bool,
        shoved: f32,
        /// How near the ball's middle came to the demigod's, and whether it ended past it.
        near: f32,
        past: bool,
        g: Game,
    }
    let ram = |speed: f32, team: u8, thr: f32| {
        let mut g = dig_game(30);
        let f = stood(&mut g, 16., team);
        rolling_at(&mut g, speed);
        let (mut did, mut down, mut shoved, mut near) = (vec![], false, 0f32, f32::MAX);
        for _ in 0..90 {
            update(&mut g, &Input { thr, ..input() }, DT);
            did.extend(dg(&g).last);
            down |= g.mechs[f].down.is_some();
            let p = g.mechs[f].push;
            shoved = shoved.max(hypot2(p[0], p[1]));
            let (m, d) = (&g.mechs[f], dg(&g));
            near = near.min(hypot2(m.x - d.pos.x, m.z - d.pos.z));
        }
        let (m, d) = (&g.mechs[f], dg(&g));
        let past = (m.pos() - d.pos).dot(d.fwd()) < 0.;
        Ram {
            did,
            down,
            shoved,
            near,
            past,
            g,
        }
    };
    // At a launch's speed: down it goes; the digger bounces off with a boom.
    let r = ram(28., 1, 1.);
    assert!(r.did.contains(&Did::Ram(true)), "{:?}", r.did);
    assert!(r.down, "knocked down");
    assert!(sfx_count(&r.g, "ram") > 0);
    // Slower: shoved and staggered, not down.
    let r = ram(15., 1, 1.);
    assert!(r.did.contains(&Did::Ram(false)), "{:?}", r.did);
    assert!(!r.down && r.shoved > 1., "shoved: {}", r.shoved);
    // A friend: nothing happens to it.
    let r = ram(28., 0, 1.);
    assert!(!r.down && r.shoved < 0.1, "a friend is left alone");
    // Coasting slowly into one: it reaches it, is just stopped, and doesn't pass through.
    let r = ram(9.9, 1, 0.);
    assert!(!r.did.iter().any(|x| matches!(x, Did::Ram(_))) && !r.down);
    // (it settles to a stop as it touches: its middle is 6.2 m off the demigod's then)
    assert!(r.near < 7., "it got there: {}", r.near);
    assert!(!r.past, "it doesn't roll through it");
}

#[test]
fn a_slam_beside_a_demigod_digs_a_pit_and_down_it_goes() {
    let mut g = dig_game(31);
    // (4.8 m off: beside it, just clear of it; landing on it is a ram)
    let f = stood(&mut g, 4.8, 1);
    // Up beside it, and slammed down.
    let dd = g.digger.as_mut().unwrap();
    dd.ball = true;
    dd.pos.y += 25.;
    dd.vel = V3::ZERO;
    dd.phase = Phase::Air;
    steps(&mut g, &input(), 10);
    tap(&mut g, b, &input(), 0);
    let (mut did, mut down) = (vec![], false);
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
        down |= g.mechs[f].down.is_some();
    }
    assert!(did.contains(&Did::Slam), "{did:?}");
    assert!(
        !did.iter().any(|x| matches!(x, Did::Ram(_))),
        "not a ram: the pit"
    );
    assert!(down, "the ground gave way under it");
    // Slammed down right onto one: down it goes, from the blow.
    let mut g = dig_game(31);
    let f = stood(&mut g, 1., 1);
    let dd = g.digger.as_mut().unwrap();
    (dd.ball, dd.vel, dd.phase) = (true, V3::ZERO, Phase::Air);
    dd.pos.y += 25.;
    steps(&mut g, &input(), 10);
    let mut did = tap(&mut g, b, &input(), 0);
    let mut down = false;
    for _ in 0..90 {
        update(&mut g, &input(), DT);
        did.extend(dg(&g).last);
        down |= g.mechs[f].down.is_some();
    }
    assert!(did.contains(&Did::Ram(true)) && down, "{did:?}");
}

// --- the ore loop's first slice: tiny robots gather the ore the digger cuts (07-crowd.md) ---

/// On the floor of a trench 8 m deep (running ahead, +z), curled and still, facing its right
/// wall (+x) a few metres off: the floor's y and the top's.
fn at_the_foot_of_a_wall(g: &mut Game) -> (f32, f32) {
    let d = dg(g).clone();
    let y = d.pos.y - stompy_sim::digger::ROLL_R;
    for k in 0..30 {
        for w in -2..=2 {
            let p = d.pos + v3(w as f32 * 2., 0., k as f32 * 2.);
            g.ter.dig(v3(p.x, y + 2., p.z), v3(p.x, y - 5., p.z), 3.);
        }
    }
    let dd = g.digger.as_mut().unwrap();
    dd.pos = d.pos + v3(3., -6., 20.);
    (dd.ball, dd.heading, dd.cam_yaw) = (true, PI / 2., PI / 2.);
    (dd.vel, dd.roll_w) = (V3::ZERO, 0.);
    steps(g, &input(), 60);
    (dg(g).pos.y, d.pos.y)
}

#[test]
fn curled_it_climbs_a_wall_held_into_it() {
    // The owner, 2026-12-02: "I think the digger should be able to roll climb up walls".
    let mut g = dig_game(7);
    let (floor, top) = at_the_foot_of_a_wall(&mut g);
    assert!(floor < top - 5., "down in the trench: {floor} vs {top}");
    let x0 = dg(&g).pos.x;
    // The stick held toward the wall: up it, a bucket biting all the way, at a climb's pace.
    let (mut climbing, mut fastest, mut bites) = (0, 0f32, 0);
    for _ in 0..60 * 6 {
        g.events.clear();
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        if d.wall.is_some() && d.vel.y > 0.5 {
            climbing += 1;
            fastest = fastest.max(d.vel.y);
        }
        bites += sfx_count(&g, "climb");
    }
    let d = dg(&g);
    assert!(climbing > 30, "it climbed the wall: {climbing} frames");
    assert!(fastest < 8., "at a climb's pace, not flung: {fastest} m/s");
    assert!(bites >= 3, "the buckets bit as it climbed: {bites}");
    assert!(d.pos.y > top - 1.5, "over the top: {} vs {top}", d.pos.y);
    assert!(d.pos.x > x0 + 6., "on past the lip");
}

#[test]
fn let_go_on_a_wall_it_drops_off() {
    let mut g = dig_game(7);
    let (floor, _) = at_the_foot_of_a_wall(&mut g);
    // Up the wall a way...
    let mut on = 0;
    for _ in 0..60 * 4 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        if dg(&g).wall.is_some() && dg(&g).pos.y > floor + 2. {
            on += 1;
            if on > 10 {
                break;
            }
        }
    }
    assert!(on > 10, "up on the wall");
    // ...the stick let go: it doesn't hang there.
    let y = dg(&g).pos.y;
    steps(&mut g, &input(), 90);
    let d = dg(&g);
    assert!(d.pos.y < y - 2., "it dropped: {} from {y}", d.pos.y);
    assert!(d.wall.is_none(), "off the wall");
}
