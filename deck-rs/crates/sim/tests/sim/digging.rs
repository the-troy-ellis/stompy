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

/// Curled up in a ball (X), and settled: it leaps as it curls, so landed and rolled to a stop.
pub(crate) fn curled(g: &mut Game) {
    if !dg(g).ball {
        tap(g, x, &input(), 20);
        for _ in 0..600 {
            if dg(g).phase == Phase::Rolling && dg(g).speed() < 0.3 {
                break;
            }
            update(g, &input(), DT);
        }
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
    // X: it leaps forward as it curls (in under half a second: long enough to see it transform)
    // and comes down rolling.
    let did = tap(&mut g, x, &input(), 30);
    assert!(did.contains(&Did::Leap) && dg(&g).ball && dg(&g).open < 0.1);
    steps(&mut g, &input(), 60);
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
    // Centred, level: it holds its depth while it bores on (once it's levelled out: it turns
    // gently, about a second from that tilt).
    steps(&mut g, &bore(0.), 90);
    let d2 = depth(&g);
    steps(&mut g, &bore(0.), 120);
    assert!(
        (depth(&g) - d2).abs() < 0.6,
        "holds its depth: {d2} to {}",
        depth(&g)
    );
    // Full down: as steep as it goes, and a little at a time the way the stick goes (finer
    // than a layer a tap; bored gently, it takes about 3 s from level).
    let mut was = dg(&g).pitch;
    for _ in 0..200 {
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
    // (a free ball: it may roll back down its own shaft and bounce a while before it settles)
    steps(&mut g, &input(), 300);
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
    g.dig_opts.free = false; // (as it was: facing)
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
    // And sits on the floor, not bouncing between floor and roof. (Held on at the dead end, it
    // had climbed the end wall a little; let go, it rolls back down onto the floor first.)
    steps(&mut g, &input(), 60);
    let y0 = dg(&g).pos.y;
    for _ in 0..30 {
        update(&mut g, &input(), DT);
        assert!((dg(&g).pos.y - y0).abs() < 0.5, "{} {y0}", dg(&g).pos.y);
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
    g.dig_opts.free = false; // (as it was: facing)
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
    // dead end (rocking a moment from the bump; in an 8 m tunnel it drops further onto the floor
    // from the middle where it bored, and rolls back down it a little first: about 5 m/s,
    // stopped in under 3 s).
    steps(&mut g, &input(), 200);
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
        if d.roofed(&g) {
            top = top.max(d.vel.len());
        }
        if (60..150).contains(&f) {
            slow_after_1s = slow_after_1s.min(d.vel.len());
        }
        if d.in_tube <= 0. && !d.roofed(&g) {
            out = true;
            break;
        }
    }
    // (in the tunnel, from a standstill, 70 m of bends: 21.9 m/s measured, 2026-12-02; the old
    // 22 counted the kicker's fling at the mouth, gone with the tricks)
    assert!(top > 20., "flat out through the bends: {top}");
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
                g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
            }
            g.tubes.list.push(path.clone());
        }
        let dd = g.digger.as_mut().unwrap();
        (dd.pos, dd.heading, dd.vel, dd.ball) = (
            o - v3(0., g.dig_opts.tunnel_r - stompy_sim::digger::ROLL_R, 0.),
            0.,
            V3::ZERO,
            true,
        );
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
    // In the branch: nearer its line than the straight's (the branch bends away left round a
    // circle 34 m across from 40 m on; 21 m along it, it's 7 m off the straight).
    let a = ((left.z - 40.) / 34.).clamp(-1., 1.).asin();
    let branch_x = (1. - a.cos()) * 34.;
    assert!(
        left.z > 50. && (left.x - branch_x).abs() < left.x.abs(),
        "off to the side: {left:?} (the branch is at x {branch_x})"
    );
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
        g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
    }
    for x in -8..=8 {
        let x = x as f32 * 2.;
        g.ter.dig(o + v3(x, 0., 30.), o + v3(x, 0., 64.), 3.5);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (
        o - v3(0., g.dig_opts.tunnel_r - stompy_sim::digger::ROLL_R, 0.),
        0.,
        V3::ZERO,
        true,
    );
    let go = Input { thr: 1., ..input() };
    // No track: the tunnel's walls guide it, and out in the cavity nothing does. It goes on
    // the way it was going, not round the zigzag its tube took.
    // (The rolling engine has no tubes in it at all: only the ground's own shape guides it.)
    let (mut widest, mut far) = (0f32, 0f32);
    for _ in 0..240 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        let z = d.pos.z - o.z;
        if z > 36. && z < 60. {
            widest = widest.max((d.pos.x - o.x).abs());
        }
        far = far.max(z);
        assert_ne!(d.phase, Phase::Under);
    }
    // (a ball: at the cavity's far wall it rolls up it and back)
    assert!(far > 60., "on through the cavity: {far}");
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
        g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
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
    (dd.ball, dd.vel) = (true, way * 12.);
    dd.spin_to(v3(0., 1., 0.), way, 12.);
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
    use stompy_sim::digger::ROLL_R;
    let mut g = tunnel_game(16);
    let d = dg(&g).clone();
    let o = d.pos;
    // A tunnel's mouth 20 m ahead (+z) on the surface, going down into the ground.
    let mouth = o + v3(0., g.dig_opts.tunnel_r - ROLL_R, 20.);
    let path: Vec<V3> = (0..=30)
        .map(|k| mouth + v3(0., -0.42, 1.).norm() * (k as f32 * 2.))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
    }
    g.tubes.list.push(path);
    // Rolling at it fast, 2 m off its line and a little across it.
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o + v3(2.2, 0., 0.);
    dd.heading = -0.06;
    dd.vel = dd.fwd() * 16.;
    dd.ball = true;
    let f = dd.fwd();
    dd.spin_to(v3(0., 1., 0.), f, 16.);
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
    assert!(d.roll_w() > BOOST, "spinning: {}", d.roll_w());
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
        skid |= d.roll_w() > d.vel.dot(d.fwd()) + 5.;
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
        g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    (dd.pos, dd.heading, dd.vel, dd.ball) = (
        o - v3(0., g.dig_opts.tunnel_r - stompy_sim::digger::ROLL_R, 0.),
        0.,
        V3::ZERO,
        true,
    );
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
    curled(&mut g);
    trench(&mut g);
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
        g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
    }
    let t = (path[1] - path[0]).norm();
    let start = path[0] + t * 2.;
    let r = g.dig_opts.tunnel_r;
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    dd.pos = start - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    dd.heading = t.x.atan2(t.z);
    dd.cam_yaw = dd.heading;
    (dd.ball, dd.vel) = (true, t * speed);
    dd.spin_to(v3(0., 1., 0.), t, speed);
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
    g.dig_opts.free = false; // (as it was: facing)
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
    // (full over, its line is 1.2 radians up: about 70°)
    assert!(b > 0.5 && b < 1.45, "up the left wall: {b}");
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
        g.dig_opts.free = false; // (as it was: facing)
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
    // Heard as one smooth rumble rising with its speed (the game's loop, from `roll_sound`), not
    // a tick a grain (the owner, 2026-12-02: "it sounds too much like a roller coaster").
    let mut g = tunnel_game(23);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 240);
    let (k, tube) = dg(&g).roll_sound().expect("heard rolling");
    assert!(k > 0.5 && !tube, "the rush of rolling: {k}");
    let path = bend_path(&g, 40., 0.5);
    on_tube(&mut g, path, 30.);
    steps(&mut g, &Input { thr: 1., ..input() }, 60);
    let (k, tube) = dg(&g).roll_sound().expect("heard in a tube");
    assert!(k > 0.5 && tube, "the whoosh in a tube: {k}");
    // Standing, it isn't heard rolling.
    let mut g = tunnel_game(23);
    steps(&mut g, &input(), 30);
    assert!(dg(&g).roll_sound().is_none());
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
    // On the gyro it's a wheel whose heading turns (ROLL_TURN, 2.3 rad/s at speed), and at full
    // spin 0.55 slower: half a second turns it about 0.52 rad, not 1.15. A free ball has no
    // heading to turn: it goes where it's pushed, its way swinging round as the push turns it.
    assert!(turned_gyro < 0.8, "stiffer: {turned_gyro}");
    assert!(
        turned_free > 0.2,
        "a free ball goes where it's pushed: {turned_free}"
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
fn in_the_air_the_gyro_dumps_into_a_launch_on_landing_and_b_does_nothing() {
    use stompy_sim::digger::REV_T;
    // The owner, 2026-12-02, of the tricks: "lets start fresh". Spun up in the air and let go:
    // no dash; the spin is held in its wheel, and it launches off when it lands.
    let mut g = dig_game(27);
    airborne(&mut g, 12., 8.);
    steps(&mut g, &rev_in(input()), (REV_T * 60.) as usize);
    let did = tap(&mut g, |_| {}, &input(), 0);
    assert!(did.contains(&Did::Boost), "{did:?}");
    assert!(dg(&g).dumped > 10., "held: {}", dg(&g).dumped);
    assert!(dg(&g).speed() < 9., "no dash: {}", dg(&g).speed());
    // B in the air: nothing.
    let vy = dg(&g).vel.y;
    tap(&mut g, b, &input(), 0);
    assert!(dg(&g).vel.y > vy - 1., "no slam");
    let mut top = 0f32;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        if dg(&g).phase == Phase::Rolling {
            top = top.max(dg(&g).speed());
        }
    }
    assert!(top > 14., "off it goes on landing: {top}");
}

#[test]
fn on_the_gyro_it_rides_a_wall() {
    // A trench 8 m deep and 14 m wide running ahead (+z), with steep sides.
    let ride = |gyro: bool| {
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
        let f = dd.fwd();
        dd.spin_to(v3(0., 1., 0.), f, 22.);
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
        for _ in 0..150 {
            update(&mut g, &i, DT);
            high = high.max(dg(&g).pos.y - floor);
            on_wall += dg(&g).wall.is_some() as i32;
        }
        (high, on_wall)
    };
    let (high_free, _) = ride(false);
    let (high, on_wall) = ride(true);
    assert!(on_wall > 5, "rides the wall on the gyro: {on_wall} frames");
    // (a free ball driving climbs it nearly as well now, its buckets gripping either way; the
    // gyro's more grip takes it at least as high)
    assert!(
        high >= high_free,
        "as high up the wall: {high} vs {high_free}"
    );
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
    let f = dd.fwd();
    dd.spin_to(v3(0., 1., 0.), f, speed);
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
    (dd.vel, dd.w) = (V3::ZERO, V3::ZERO);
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
    // Up the wall a way (well short of its top: let go near it, it coasts up over the lip; it
    // climbs at up to 8 m/s, which coasts it on up about 3 m)...
    let mut on = 0;
    for _ in 0..60 * 4 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        if dg(&g).wall.is_some() && dg(&g).pos.y > floor + 1.5 {
            on += 1;
            if on > 4 {
                break;
            }
        }
    }
    assert!(on > 4, "up on the wall");
    // ...the stick let go: it doesn't hang there (it coasts on up a moment, then back down).
    let y = dg(&g).pos.y;
    steps(&mut g, &input(), 150);
    let d = dg(&g);
    assert!(d.pos.y < y - 2., "it dropped: {} from {y}", d.pos.y);
    assert!(d.wall.is_none(), "off the wall");
}

/// A straight tube 80 m ahead (+z), 14 m down, `r` in radius, and the digger curled on its floor
/// at its start going `speed` along it; the tube's middle at the start.
fn wide_tube(g: &mut Game, r: f32, speed: f32) -> V3 {
    g.dig_opts.tunnel_r = r;
    let d = dg(g).clone();
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 14., d.pos.z);
    let path: Vec<V3> = (0..=40).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], r);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o + v3(0., 0., 4.) - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (dd.heading, dd.cam_yaw, dd.ball) = (0., 0., true);
    dd.vel = v3(0., 0., speed);
    dd.spin_to(v3(0., 1., 0.), v3(0., 0., 1.), speed);
    o
}

#[test]
fn in_a_wider_tunnel_it_rides_higher_up_the_walls() {
    // The owner, 2026-12-02, of the tunnels: "maybe its the way the tunnels are structured?";
    // "Lets try those options". A 6 m tunnel leaves the 4.4 m ball 0.8 m of room: leaning hard
    // it barely rises. A 10 m one is a half-pipe.
    let lean = |r: f32| {
        let mut g = tunnel_game(14);
        g.dig_opts.free = false; // (as it was: facing)
        wide_tube(&mut g, r, 16.);
        let y0 = dg(&g).pos.y;
        let mut high = 0f32;
        for _ in 0..90 {
            let i = Input {
                thr: 1.,
                turn: 1.,
                ..input()
            };
            update(&mut g, &i, DT);
            high = high.max(dg(&g).pos.y - y0);
        }
        high
    };
    let (narrow, wide) = (lean(3.), lean(5.));
    assert!(narrow < 1., "a 6 m tunnel: {narrow} m up its wall");
    assert!(
        wide > narrow + 1.,
        "a 10 m one: {wide} m up, against {narrow}"
    );
}

#[test]
fn bored_gently_it_turns_and_pitches_no_tighter_than_a_ball_can_ride() {
    let bore_turning = |gentle: bool| {
        let mut g = tunnel_game(10);
        g.dig_opts.gentle = gentle;
        let dig = Input {
            thr: 1.,
            energy: true,
            ..input()
        };
        tap(&mut g, b, &dig, 30);
        steps(&mut g, &bore(-0.3), 40);
        steps(&mut g, &dig, 40);
        let h0 = dg(&g).heading;
        steps(&mut g, &Input { turn: 1., ..dig }, 30);
        let turned = wrap(dg(&g).heading - h0).abs();
        let p0 = dg(&g).pitch;
        steps(&mut g, &bore(0.8), 15);
        let pitched = (dg(&g).pitch - p0).abs();
        assert_eq!(dg(&g).phase, Phase::Under);
        (turned, pitched, dg(&g).vel.len())
    };
    let (sharp_t, sharp_p, _) = bore_turning(false);
    let (turned, pitched, sp) = bore_turning(true);
    // Half a second's turn and a quarter second's pitch, at the most a ball can ride.
    assert!(
        turned <= sp / 18. * 0.5 + 0.02,
        "turned {turned} at {sp} m/s"
    );
    assert!(
        pitched <= sp / 24. * 0.25 + 0.02,
        "pitched {pitched} at {sp} m/s"
    );
    assert!(
        sharp_t > turned * 1.5 && sharp_p > pitched * 1.5,
        "{sharp_t} {sharp_p}"
    );
}

/// A stem 40 m ahead (+z), 14 m down, then on straight, and a branch from its end going `branch`
/// (a way, eased in over 20 m); tunnels at the size in force. The digger curled at the stem's
/// start going 14 m/s. The stem's start.
fn forked(g: &mut Game, branch: V3) -> V3 {
    let r = g.dig_opts.tunnel_r;
    let d = dg(g).clone();
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 14., d.pos.z);
    let stem: Vec<V3> = (0..=20).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    let on: Vec<V3> = (20..=45).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    let off: Vec<V3> = (0..=20)
        .map(|k| {
            let t = k as f32 * 2.;
            let ease = (t / 20.).min(1.);
            o + v3(0., 0., 40.) + (v3(0., 0., 1.) * (1. - ease) + branch * ease).norm() * t
        })
        .collect();
    for path in [&stem, &on, &off] {
        for w in path.windows(2) {
            g.ter.dig(w[0], w[1], r);
        }
        g.tubes.list.push(path.clone());
    }
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (dd.heading, dd.cam_yaw, dd.ball) = (0., 0., true);
    dd.vel = v3(0., 0., 14.);
    dd.spin_to(v3(0., 1., 0.), v3(0., 0., 1.), 14.);
    o
}

#[test]
fn riding_your_line_picks_the_branch_and_a_fork_is_told_before_it_comes() {
    // The owner, 2026-12-02: "How should navigating tunnel branches be handled"; then "Yes,
    // build ride your line". (Leaning onto a side wall takes that side's branch: the junction
    // test above.)
    // Centred, with a branch off to the left: told of the fork well before it, with a chime, and
    // on it goes straight.
    let mut g = tunnel_game(14);
    let o = forked(&mut g, v3(0.5, 0., 1.).norm());
    g.events.clear();
    let mut first = None;
    for _ in 0..200 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        let d = dg(&g);
        if first.is_none() {
            first = d.fork.map(|f| (d.pos.z - o.z, f.dist));
        }
    }
    let (at, dist) = first.expect("a fork ahead, seen");
    assert!(dist > 20. && at < 20., "seen {dist} m ahead, at {at} m");
    assert_eq!(sfx_count(&g, "fork"), 1, "one chime for one fork");
    let end = dg(&g).pos - o;
    assert!(
        end.x.abs() < 2. && end.z > 70.,
        "centred, straight on: {end:?}"
    );
    // A branch rising out of the roof: on the floor it goes on under it; hopped at speed near
    // the fork, it's carried up and in. (Under: where it is 2 s on, short of the straight's end.)
    let ride = |hop: bool, frames: usize| {
        let mut g = tunnel_game(14);
        let o = forked(&mut g, v3(0., 0.45, 1.).norm());
        let dd = g.digger.as_mut().unwrap();
        dd.vel = v3(0., 0., 22.);
        dd.spin_to(v3(0., 1., 0.), v3(0., 0., 1.), 22.);
        let mut hopped = false;
        for _ in 0..frames {
            let a = hop && !hopped && dg(&g).pos.z - o.z > 30.;
            hopped |= a;
            update(
                &mut g,
                &Input {
                    thr: 1.,
                    jets: a,
                    ..input()
                },
                DT,
            );
        }
        dg(&g).pos - o
    };
    let (under, up) = (ride(false, 120), ride(true, 200));
    assert!(under.y < -1. && under.z > 45., "on under it: {under:?}");
    assert!(up.y > 4., "hopped, up into it: {up:?}");
}

/// Bored a straight tunnel, buckets in, rolled along it and let go: stopped on its floor.
fn rolled_to_a_stop_in_its_tunnel() -> Game {
    let mut g = tunnel_game(10);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.3), 30);
    steps(&mut g, &dig, 120);
    steps(&mut g, &input(), 400);
    assert!(dg(&g).roofed(&g) && dg(&g).speed() < 1., "stopped in it");
    g
}

#[test]
fn stopped_in_its_tunnel_it_turns_toward_a_branch_and_bores_off() {
    // Bug 11, the owner, 2026-12-03: "the digger gets stuck trying to dig in an existing
    // tunnel"; "It was when i was stopped and tried to branch out. It wasn't completely stuck but
    // it would dig very slowly". (The stick's side only turned it, as slowly as at speed, and
    // only its ahead pushed: sideways it sat and turned, 30° a second.)
    let mut g = rolled_to_a_stop_in_its_tunnel();
    let (p0, h0) = (dg(&g).pos, dg(&g).heading);
    let ax = v3(h0.sin(), 0., h0.cos());
    let off = |g: &Game| {
        let o = dg(g).pos - p0;
        (o - ax * o.dot(ax)).len()
    };
    // RT and the stick toward the branch: it comes round, creeping on as it turns.
    let side = Input {
        turn: 1.,
        energy: true,
        ..input()
    };
    steps(&mut g, &side, 90);
    let d = dg(&g);
    assert_eq!(d.phase, Phase::Under);
    let turned = wrap(d.heading - h0).abs();
    assert!(turned > 1.3, "faced the branch in 1.5 s: {turned}");
    assert!(d.vel.len() > 2., "creeping on: {}", d.vel.len());
    // Then ahead: off at its full boring speed.
    steps(&mut g, &bore(0.), 90);
    assert!(dg(&g).vel.len() > 9., "{}", dg(&g).vel.len());
    assert!(off(&g) > 10., "off the old tunnel: {}", off(&g));
    // Bored at speed, it still turns no tighter than a ball can ride
    // (`bored_gently_it_turns_and_pitches_no_tighter_than_a_ball_can_ride`).
}

#[test]
fn in_its_tunnel_the_camera_only_swings_round_when_it_turns_round() {
    // Bug 10, the owner, 2026-12-03: "The camera frequently swings around".
    let mut g = rolled_to_a_stop_in_its_tunnel();
    g.dig_opts.free = false; // (as it was: facing)
    let h = dg(&g).heading;
    g.digger.as_mut().unwrap().cam_yaw = h; // (the camera behind it, as facing has it)
    let back = Input {
        thr: -1.,
        ..input()
    };
    // Stopped at its tunnel's end, pulled back: it turns round, and the camera comes round
    // behind it.
    let (h0, c0) = (dg(&g).heading, dg(&g).cam_yaw);
    steps(&mut g, &back, 60);
    assert!(wrap(dg(&g).heading - h0).abs() > 3., "turned round");
    assert!(wrap(dg(&g).cam_yaw - c0).abs() > 2.5, "the camera after it");
    // Back along it, then braked to a stop with the stick held back: it stays facing on, and so
    // does the camera (it used to turn round the moment it stopped, and the camera with it).
    steps(&mut g, &Input { thr: 1., ..input() }, 50);
    assert!(dg(&g).speed() > 4., "rolling: {}", dg(&g).speed());
    assert!(dg(&g).roofed(&g), "still under its roof");
    let (h0, c0) = (dg(&g).heading, dg(&g).cam_yaw);
    steps(&mut g, &back, 50);
    assert!(dg(&g).speed() < 1., "braked to a stop");
    steps(&mut g, &back, 60); // (and held there, on its tunnel's slope)
    assert!(wrap(dg(&g).heading - h0).abs() < 0.3, "still facing on");
    assert!(wrap(dg(&g).cam_yaw - c0).abs() < 0.3, "the camera stayed");
    // Let go and pulled back again: now it turns round.
    steps(&mut g, &input(), 10);
    steps(&mut g, &back, 30);
    assert!(wrap(dg(&g).heading - h0).abs() > 3., "turned round");
    let mut g = rolled_to_a_stop_in_its_tunnel();
    g.dig_opts.free = false; // (as it was: facing)
    let h = dg(&g).heading;
    g.digger.as_mut().unwrap().cam_yaw = h; // (the camera behind it, as facing has it)
                                            // Stopped, spinning the gyro up (LT) with the stick to a side: it turns on the spot as the
                                            // stick points from the camera, and the camera doesn't chase it round and round.
    let c0 = dg(&g).cam_yaw;
    let spin = Input {
        missile: true,
        turn: 1.,
        ..input()
    };
    let mut most = 0f32;
    for _ in 0..120 {
        update(&mut g, &spin, DT);
        most = most.max(wrap(dg(&g).cam_yaw - c0).abs());
    }
    assert!(most < 0.3, "the camera swung {most}");
}

#[test]
fn agile_the_ball_gets_going_quicker_and_carves_round_keeping_its_speed() {
    // The owner, 2026-12-03: "Can we make the ball feel more agile? Rolling on the surface feels
    // tedious". (As it was, before: 18 m/s never reached in 5 s; held sideways at speed, 2 s to
    // come round 90°.)
    let run = || {
        let mut g = dig_game(20);
        curled(&mut g);
        let go = Input { thr: 1., ..input() };
        let mut to18 = None;
        for f in 0..300 {
            update(&mut g, &go, DT);
            if dg(&g).speed() > 18. && to18.is_none() {
                to18 = Some(f);
            }
        }
        // Held sideways at speed: how long it takes to come round 90°, and what it keeps.
        let (v0, sp0) = (dg(&g).vel, dg(&g).speed());
        let a0 = v0.x.atan2(v0.z);
        let side = Input {
            turn: 1.,
            ..input()
        };
        let mut round = None;
        for f in 0..300 {
            update(&mut g, &side, DT);
            let v = dg(&g).vel;
            if wrap(v.x.atan2(v.z) - a0).abs() > PI / 2. && round.is_none() {
                round = Some((f, dg(&g).speed() / sp0));
            }
        }
        // Pulled back at speed: still a brake, then round.
        let mut g = dig_game(20);
        curled(&mut g);
        steps(&mut g, &go, 300);
        let mut stopped = None;
        for f in 0..120 {
            update(
                &mut g,
                &Input {
                    thr: -1.,
                    ..input()
                },
                DT,
            );
            if dg(&g).speed() < 1. && stopped.is_none() {
                stopped = Some(f);
            }
        }
        (to18, round.unwrap(), stopped.unwrap())
    };
    let (to18, (round, kept), stop) = run();
    assert!(to18.unwrap() < 150, "18 m/s in {to18:?} frames");
    assert!(round < 50, "round in {round} frames");
    assert!(kept > 0.85, "kept {kept} of its speed");
    // (pulled back at speed it still brakes to a stop first, in under two seconds)
    assert!(stop < 110, "stopped in {stop} frames");
}

#[test]
fn curling_up_from_standing_it_leaps_and_lands_rolling() {
    // The owner, 2026-12-03: "I think he should leap forward when transforming so the ball starts
    // out with some momentum".
    let leap = |hold: Input| {
        let mut g = dig_game(5);
        let (at, c) = (dg(&g).pos, dg(&g).cam_yaw);
        let did = tap(&mut g, x, &hold, 0);
        assert!(did.contains(&Did::Leap));
        let (mut high, mut landed) = (0f32, None);
        for f in 0..120 {
            update(&mut g, &hold, DT);
            let d = dg(&g);
            high = high.max(d.pos.y - at.y);
            if landed.is_none() && f > 5 && d.phase == Phase::Rolling {
                landed = Some(d.pos);
            }
        }
        let landed = landed.expect("down again");
        let d = dg(&g);
        let (ahead, left) = (v3(c.sin(), 0., c.cos()), v3(c.cos(), 0., -c.sin()));
        (high, landed - at, d.vel, d.roll_w(), ahead, left, d.open)
    };
    // Let go: off the way it faces (here, the way the camera looks), up and over, and down a
    // ball, rolling on.
    let (high, went, vel, roll, ahead, _, open) = leap(input());
    assert!(high > 0.8, "up off the ground: {high}");
    let along = went.dot(ahead);
    assert!((4. ..10.).contains(&along), "landed {along} m on");
    assert!(open < 0.05, "curled up by then");
    assert!(vel.dot(ahead) > 5., "rolling on: {}", vel.dot(ahead));
    assert!(
        (roll - vel.len()).abs() < 3.,
        "rolling, not skidding: {roll} at {}",
        vel.len()
    );
    // The stick held left: off to the left.
    let (_, went, _, _, ahead, left, _) = leap(Input {
        turn: 1.,
        ..input()
    });
    assert!(
        went.dot(left) > 4. && went.dot(ahead).abs() < 2.,
        "{went:?}"
    );
    // Curled, X stands it up: no leap.
    let mut g = dig_game(5);
    curled(&mut g);
    let did = tap(&mut g, x, &input(), 0);
    assert!(did.contains(&Did::Uncurl) && !did.contains(&Did::Leap));
}

#[test]
fn boring_its_buckets_throw_what_they_cut_back_into_its_tunnel() {
    // The owner, 2026-12-03: "the digging looks like its just pushing the walls out of the way
    // instead of carving into the soil".
    let mut g = tunnel_game(10);
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.3), 40);
    steps(&mut g, &dig, 60);
    assert_eq!(dg(&g).phase, Phase::Under);
    let (pos, fwd) = (dg(&g).pos, dg(&g).fwd());
    let clods: Vec<_> = g
        .parts
        .iter()
        .filter(|p| p.kind == PKind::Debris)
        .map(|p| p.p)
        .collect();
    assert!(clods.len() > 10, "clods: {}", clods.len());
    let behind = clods.iter().filter(|p| (**p - pos).dot(fwd) < -2.).count();
    assert!(
        behind * 2 > clods.len(),
        "thrown back past it: {behind} of {}",
        clods.len()
    );
    // Down in what it cut, not up on the ground over it, and not inside the walls.
    for p in &clods {
        assert!(
            p.y < g.ter.undug(p.x, p.z) - 3.,
            "up on the ground at {p:?}"
        );
        assert!(!g.ter.solid(*p), "in the ground at {p:?}");
    }
    assert!(g.parts.iter().any(|p| p.kind == PKind::Dust), "and dust");
}

#[test]
fn rolling_its_dust_kicks_out_to_its_sides_and_stays_behind() {
    // Bug 12 (the owner, 2026-12-03): "There is a visual bug with the dust when the ball is
    // rolling on the surface where the dust follows the ball and stutters its animation".
    let mut g = dig_game(20);
    curled(&mut g);
    let go = Input { thr: 1., ..input() };
    steps(&mut g, &go, 180);
    g.parts.clear();
    steps(&mut g, &go, 40);
    let d = dg(&g);
    assert!(d.speed() > 10., "rolling at speed: {}", d.speed());
    let ahead = v3(d.vel.x, 0., d.vel.z).norm();
    let side = v3(ahead.z, 0., -ahead.x);
    let dust: Vec<_> = g.parts.iter().filter(|p| p.kind == PKind::Dust).collect();
    assert!(dust.len() >= 4, "dust: {}", dust.len());
    let (mut left, mut right) = (0, 0);
    for p in &dust {
        let off = p.p - d.pos;
        // Out to its sides, never in the lane behind it where the camera looks along.
        let lat = off.dot(side);
        assert!(lat.abs() > 1.2, "in its wake, {lat} m off its line");
        if lat > 0. {
            left += 1;
        } else {
            right += 1;
        }
        // Left where it was kicked up: it doesn't go along with the ball.
        assert!(p.v.dot(ahead) < d.speed() * 0.2, "keeping up with it");
        assert!(p.size < 1.4, "a small puff, not a cloud: {}", p.size);
    }
    assert!(left > 0 && right > 0, "both sides: {left} and {right}");
    // A stream, not puffs (the owner, 2026-12-03: "More dust when its rolling so its a stream of
    // dust instead of puffs"): along each side, behind it, no gap wider than a puff.
    assert!(
        dust.len() >= 40,
        "dust: {} at {} m/s",
        dust.len(),
        d.speed()
    );
    for flank in [1., -1.] {
        let mut along: Vec<f32> = dust
            .iter()
            .map(|p| p.p - d.pos)
            .filter(|o| o.dot(side) * flank > 0.)
            .map(|o| -o.dot(ahead))
            .filter(|a| *a > 0. && *a < 10.)
            .collect();
        along.sort_by(f32::total_cmp);
        let gap = along.windows(2).map(|w| w[1] - w[0]).fold(0., f32::max);
        assert!(
            along.len() > 10 && gap < 1.2,
            "side {flank}: {} puffs, gap {gap} m",
            along.len()
        );
    }
}

#[test]
fn a_particle_keeps_its_own_turn_whatever_goes_before_it() {
    // Bug 12: puffs were drawn turned by their place in the list, so each time one before them
    // went they all jumped to a new turn.
    let mut g = dig_game(21);
    g.parts.clear();
    for k in 0..6 {
        let life = if k % 2 == 0 { 0.05 } else { 2. };
        let p = v3(k as f32, 5., 0.);
        stompy_sim::effects::particle(
            &mut g,
            p,
            v3(0., 1., 0.),
            life,
            1.,
            [0.5; 3],
            PKind::Dust,
            0.,
        );
    }
    let before: Vec<f32> = g
        .parts
        .iter()
        .filter(|p| p.life > 1.)
        .map(|p| p.turn)
        .collect();
    assert!(
        before.windows(2).all(|w| (w[0] - w[1]).abs() > 1e-3),
        "each its own"
    );
    stompy_sim::effects::step_particles(&mut g, 0.1);
    let after: Vec<f32> = g.parts.iter().map(|p| p.turn).collect();
    assert_eq!(after, before);
}

#[test]
fn on_the_gyro_it_climbs_a_wall_and_hangs_on_with_the_stick_let_go() {
    // The owner, 2026-12-04: "if the gyro is engaged it should be able to climb walls".
    let mut g = dig_game(7);
    let (floor, top) = at_the_foot_of_a_wall(&mut g);
    let lt = |thr: f32| Input {
        thr,
        missile: true,
        ..input()
    };
    // LT held and the stick into the wall: up it.
    let mut on = 0;
    for _ in 0..60 * 4 {
        update(&mut g, &lt(1.), DT);
        if dg(&g).wall.is_some() && dg(&g).pos.y > floor + 1.5 {
            on += 1;
            if on > 2 {
                break;
            }
        }
    }
    assert!(on > 2, "up on the wall on the gyro");
    // The stick let go, LT still held: it coasts on up a little and stays up there, on the wall
    // (without the gyro it drops: `let_go_on_a_wall_it_drops_off`).
    let y = dg(&g).pos.y;
    steps(&mut g, &lt(0.), 120);
    let d = dg(&g);
    assert!(d.wall.is_some(), "still on the wall");
    assert!(d.pos.y > y - 1., "it hung on: {} from {y}", d.pos.y);
    // Let go of LT too: the spin dumps and it's off up the wall and over the top.
    steps(&mut g, &input(), 90);
    assert!(
        dg(&g).pos.y > top - 1.,
        "launched up and over: {}",
        dg(&g).pos.y
    );
}

#[test]
fn on_the_gyro_leaning_in_a_tunnel_takes_it_up_round_toward_the_roof() {
    let lean = |gyro: bool| {
        let mut g = tunnel_game(14);
        g.dig_opts.free = false; // (as it was: facing)
        let o = wide_tube(&mut g, 5., 16.);
        if gyro {
            g.digger.as_mut().unwrap().rev = 1.;
        }
        let mut high = f32::MIN;
        for _ in 0..150 {
            let i = Input {
                thr: 1.,
                turn: 1.,
                missile: gyro,
                ..input()
            };
            update(&mut g, &i, DT);
            high = high.max(dg(&g).pos.y - o.y);
        }
        high
    };
    let (free, gyro) = (lean(false), lean(true));
    // (the ball's middle starts 2.8 m under the tube's; level with it is halfway up the wall)
    assert!(
        gyro > 0.5,
        "on the gyro, past halfway up: {gyro} m over the middle"
    );
    assert!(
        gyro > free + 1.5,
        "higher than without: {gyro} against {free}"
    );
}

#[test]
fn pushed_freely_it_rides_its_tubes_round_every_bend_and_back_out() {
    // The owner, 2026-12-04: "there is a 'direction' the ball is supposed to face to move instead
    // of just rolling freely. It becomes confusing which way to point the joystick".
    let mut g = tunnel_game(13);
    assert!(g.dig_opts.free, "free by default");
    let dig = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dig, 30);
    steps(&mut g, &bore(-0.5), 30);
    for k in 0..6 {
        let turn = if k % 2 == 0 { 0.6 } else { -0.6 };
        steps(&mut g, &Input { turn, ..dig }, 60);
    }
    steps(&mut g, &input(), 160);
    assert!(dg(&g).in_tube > 0., "in its tube");
    // Pulled back: it simply rolls back, toward the camera (no turning round first).
    let x0 = dg(&g).pos;
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 40);
    let moved = dg(&g).pos - x0;
    assert!(moved.len() > 2., "rolled back: {}", moved.len());
    // Let go a moment: the camera comes round behind it. Then held ahead, round every bend.
    steps(&mut g, &input(), 40);
    let go = Input { thr: 1., ..input() };
    let (mut top, mut out) = (0f32, false);
    for _ in 0..500 {
        update(&mut g, &go, DT);
        let d = dg(&g);
        if d.roofed(&g) {
            top = top.max(d.vel.len());
        }
        if d.in_tube <= 0. && !d.roofed(&g) {
            out = true;
            break;
        }
    }
    assert!(top > 15., "quick through the bends: {top}");
    assert!(out, "out of the mouth it went in by");
}

#[test]
fn pushed_freely_in_a_tunnel_sideways_takes_it_up_that_side_and_back_brings_it_back() {
    let side = |turn: f32, gyro: bool| {
        let mut g = tunnel_game(14);
        let o = wide_tube(&mut g, 4., 12.);
        if gyro {
            g.digger.as_mut().unwrap().rev = 1.;
        }
        let (mut high, mut x) = (f32::MIN, 0f32);
        for _ in 0..90 {
            let i = Input {
                thr: 0.4,
                turn,
                missile: gyro,
                ..input()
            };
            update(&mut g, &i, DT);
            if dg(&g).pos.y - o.y > high {
                high = dg(&g).pos.y - o.y;
                x = dg(&g).pos.x - o.x; // (where it was when highest)
            }
        }
        (high, x)
    };
    let (high, x) = side(1., false);
    let (high_l, x_l) = side(-1., false);
    // (the camera behind it looking along +z: the stick's right is +x)
    assert!(
        x > 0.5 && x_l < -0.5,
        "up the side it was pushed to: {x} and {x_l}"
    );
    assert!(
        high > -1.5 && high_l > -1.5,
        "up the wall: {high}, {high_l}"
    );
    // Pulled back, rolling ahead: it slows and comes back the way it came.
    let mut g = tunnel_game(14);
    wide_tube(&mut g, 4., 12.);
    steps(
        &mut g,
        &Input {
            thr: -1.,
            ..input()
        },
        80,
    );
    // (stopped in half a second, back at 13 m/s a second later, short of the tube's start)
    assert!(dg(&g).vel.z < -8., "coming back: {}", dg(&g).vel.z);
}

#[test]
fn on_the_gyro_pushed_freely_in_a_tunnel_sideways_rides_it_up_that_side_and_on() {
    // A wheel in a tunnel rolls the way it goes and slides across: pushed freely, the push across
    // the tunnel leans it up that side (round toward the roof), the push along drives it on.
    let mut g = tunnel_game(14);
    let o = wide_tube(&mut g, 5., 16.);
    g.digger.as_mut().unwrap().rev = 1.;
    let i = Input {
        thr: 1.,
        turn: 1.,
        missile: true,
        ..input()
    };
    let mut high = f32::MIN;
    for _ in 0..120 {
        update(&mut g, &i, DT);
        high = high.max(dg(&g).pos.y - o.y);
    }
    let d = dg(&g);
    // (the ball's middle starts 2.8 m under the tube's; level with it is halfway up the wall)
    assert!(high > 0.3, "past halfway up: {high} m over the middle");
    assert!(d.pos.x - o.x > 2., "up the right side: {}", d.pos.x - o.x);
    assert!(d.floor.is_some(), "held on the wall");
    assert!(d.vel.z > 20., "on along it: {}", d.vel.z);
}

#[test]
fn with_gyro_climbing_off_the_gyro_braces_at_a_wall_and_doesnt_cling() {
    // DEVELOPER's GYRO CLIMB: OFF, the gyro as it was before it climbed walls.
    let mut g = dig_game(7);
    assert!(g.dig_opts.climb, "on by default");
    g.dig_opts.climb = false;
    let (floor, _) = at_the_foot_of_a_wall(&mut g);
    let lt = Input {
        thr: 1.,
        missile: true,
        ..input()
    };
    let mut high = f32::MIN;
    for _ in 0..60 * 3 {
        update(&mut g, &lt, DT);
        high = high.max(dg(&g).pos.y);
    }
    assert!(
        high < floor + 1.5,
        "braced at the foot of the wall: {} over the floor",
        high - floor
    );
}

/// Bug 13 (the owner, 2026-12-04: "Why does the camera swing around so much in the tunnels?"):
/// in its tunnel the camera looks along the tunnel, not the way the ball rolls across and up its
/// walls, and turns round only when the ball has rolled back along it a moment.
#[test]
fn in_its_tunnel_the_camera_looks_along_it_not_the_way_the_ball_rocks() {
    // The camera against the tunnel's line (either way along it): its worst, and how much it
    // turned in all.
    fn off_line(g: &Game) -> f32 {
        let c = dg(g).cam_yaw;
        // (these tunnels run along +z)
        wrap(c).abs().min(wrap(c - PI).abs())
    }
    let run = |speed: f32, frames: usize, i: &dyn Fn(usize) -> Input| {
        let mut g = tunnel_game(14);
        wide_tube(&mut g, 4., speed);
        let (mut worst, mut turned, mut c0) = (0f32, 0f32, dg(&g).cam_yaw);
        for f in 0..frames {
            update(&mut g, &i(f), DT);
            worst = worst.max(off_line(&g));
            turned += wrap(dg(&g).cam_yaw - c0).abs();
            c0 = dg(&g).cam_yaw;
        }
        (worst, turned, g)
    };
    let deg = |r: f32| r.to_degrees();
    // (as it was: 40° off for over 2 s and 163° turned in all; 26° and 76°; 5° and 16°)
    let nudged = run(8., 300, &|f| {
        if (20..40).contains(&f) {
            Input {
                turn: 1.,
                ..input()
            }
        } else {
            input()
        }
    });
    let slow = run(5., 240, &|f| {
        if f < 60 {
            Input {
                thr: 0.3,
                turn: 1.,
                ..input()
            }
        } else {
            input()
        }
    });
    let thumb = run(12., 180, &|_| Input {
        thr: 1.,
        turn: 0.27,
        ..input()
    });
    for (name, (worst, turned, _)) in [
        ("coasting to a stop after a nudge", &nudged),
        ("slow, up a side wall and let go", &slow),
        ("held a little off straight ahead", &thumb),
    ] {
        assert!(
            *worst < 0.05 && *turned < 0.1,
            "{name}: {:.0}° off the line, {:.0}° turned",
            deg(*worst),
            deg(*turned)
        );
    }
    // Pulled back, it rolls back toward the camera, which stays put; let go, rolling back, it
    // comes round behind it.
    let mut g = tunnel_game(14);
    wide_tube(&mut g, 4., 10.);
    steps(&mut g, &Input { thr: 1., ..input() }, 60);
    let back = Input {
        thr: -1.,
        ..input()
    };
    steps(&mut g, &back, 120);
    assert!(dg(&g).vel.z < -5., "rolling back: {}", dg(&g).vel.z);
    assert!(wrap(dg(&g).cam_yaw).abs() < 0.05, "the camera stayed put");
    steps(&mut g, &input(), 90);
    assert!(
        wrap(dg(&g).cam_yaw - PI).abs() < 0.2,
        "let go, it came round: {}",
        dg(&g).cam_yaw
    );
}

/// The tunnels' review (2026-12-04): a tube 14 m down, from where the digger is, `len` points 2 m
/// apart along `yaw` (and `pitch` up), the digger curled on its floor at its start going `speed`.
fn line_tube(g: &mut Game, yaw: f32, pitch: f32, len: usize, speed: f32) {
    let d = dg(g);
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 14., d.pos.z);
    let t = v3(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        yaw.cos() * pitch.cos(),
    );
    on_tube(
        g,
        (0..=len).map(|k| o + t * (k as f32 * 2.)).collect(),
        speed,
    );
}

/// A tube 28 m straight ahead (+z), a quarter turn right round a circle `rb` across, and 40 m on;
/// the digger on its floor at its start going `speed`. Returns the floor's height at the start.
fn quarter_bend(g: &mut Game, rb: f32, speed: f32) -> f32 {
    let d = dg(g);
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 14., d.pos.z);
    let mut path: Vec<V3> = (0..15).map(|k| o + v3(0., 0., k as f32 * 2.)).collect();
    let n = (rb * std::f32::consts::FRAC_PI_2 / 2.).ceil() as usize;
    path.extend((1..=n).map(|k| {
        let a = k as f32 / n as f32 * std::f32::consts::FRAC_PI_2;
        o + v3(-(1. - a.cos()) * rb, 0., 28. + a.sin() * rb)
    }));
    let e = *path.last().unwrap();
    path.extend((1..=20).map(|k| e + v3(-2. * k as f32, 0., 0.)));
    on_tube(g, path, speed);
    o.y - (g.dig_opts.tunnel_r - stompy_sim::digger::ROLL_R)
}

/// Its run along a tunnel: how often it was off the ground (frames), the furthest it rode up the
/// walls (radians from the bottom), and the highest its middle went over its floor (m).
fn ride(g: &mut Game, frames: usize, i: Input, floor: f32) -> (usize, f32, f32) {
    let (mut air, mut bank, mut up) = (0, 0f32, 0f32);
    for _ in 0..frames {
        update(g, &i, DT);
        let d = dg(g);
        air += (d.phase == Phase::Air) as usize;
        bank = bank.max(d.bank.abs());
        up = up.max(d.pos.y - floor);
    }
    (air, bank, up)
}

#[test]
fn in_its_tunnel_it_gets_to_its_top_speed_and_coasts_on() {
    // The tunnels' review, 2026-12-04: every touch of the ground took 15% of how hard it met it
    // off its speed, its weight and its buckets' grip too, a steady brake: flat out it got to
    // 30.5 m/s (of 34) in 5 s, and let go from 30 it stopped in 10.
    let mut g = tunnel_game(14);
    line_tube(&mut g, 0., 0., 150, 0.);
    let mut t30 = None;
    for f in 0..240 {
        update(&mut g, &Input { thr: 1., ..input() }, DT);
        if t30.is_none() && dg(&g).vel.len() >= 30. {
            t30 = Some(f as f32 * DT);
        }
    }
    let t30 = t30.expect("30 m/s");
    assert!(t30 < 3., "30 m/s in {t30} s");
    assert!(dg(&g).vel.len() > 33.5, "its top: {}", dg(&g).vel.len());
    // Let go: it coasts on, slowing steadily (`COAST`), and still settles from a crawl.
    let mut g = tunnel_game(14);
    line_tube(&mut g, 0., 0., 200, 30.);
    steps(&mut g, &input(), 180);
    let after_3 = dg(&g).vel.len();
    assert!(after_3 > 18., "3 s on: {after_3}");
    let mut g = tunnel_game(14);
    line_tube(&mut g, 0., 0., 100, 5.);
    steps(&mut g, &input(), 180);
    assert!(
        dg(&g).speed() < 0.1,
        "from 5 m/s, stopped: {}",
        dg(&g).speed()
    );
}

#[test]
fn pushed_freely_across_its_tunnel_it_leans_up_that_side_and_holds_there() {
    // The tunnels' review: pushed straight at its wall, the free ball drove up it and over the
    // top, off the ground a third of the time and spinning round. The push across now leans it up
    // to a line it holds, as the stick's sideways did before.
    let mut g = tunnel_game(14);
    line_tube(&mut g, 0., 0., 100, 0.);
    let floor = dg(&g).pos.y;
    let (air, bank, up) = ride(
        &mut g,
        300,
        Input {
            turn: 1.,
            ..input()
        },
        floor,
    );
    assert!(air <= 2, "off the ground {air} frames");
    assert!(bank > 1.1 && bank < 1.5, "up the wall to its line: {bank}");
    assert!(up < 1.6, "not up over the roof: {up} m");
    assert!(
        (dg(&g).bank - bank).abs() < 0.1,
        "and held there: {}",
        dg(&g).bank
    );
}

#[test]
fn round_a_bend_it_rides_up_the_outside_and_down_again_never_off_the_roof() {
    // The tunnels' review: at 30 m/s round an 18 m bend (the gentle bore's tightest) it swung
    // up the outside wall to its roof (2.3 radians round, 3 m up) and fell off it, 4 to 7 times
    // a bend, both pushed on and let go. Pushed on, it rides the line where the bend's pull and
    // its weight balance (`BEND_LEAN`); let go, it swings up, and its climb dies away.
    for (rb, sp) in [(18., 30.), (12., 20.), (30., 30.)] {
        for push in [true, false] {
            let mut g = tunnel_game(14);
            let floor = quarter_bend(&mut g, rb, sp);
            let i = Input {
                thr: if push { 1. } else { 0. },
                ..input()
            };
            let (_, bank, up) = ride(&mut g, 150, i, floor);
            let most = if push { 1.5 } else { 1.7 };
            assert!(
                bank < most && up < 2.1,
                "{rb} m bend at {sp} m/s, pushed {push}: {bank} radians round, {up} m up"
            );
            if push {
                assert!(
                    dg(&g).vel.len() > 28.,
                    "and on at speed: {}",
                    dg(&g).vel.len()
                );
            }
        }
    }
}

#[test]
fn a_tunnel_across_the_grounds_grid_doesnt_hold_it_back() {
    // The tunnels' review: along a tunnel at 45° to the ground's 2 m grid it skips a hand's
    // width off each facet; each skip was a frame the stick did nothing (`COYOTE`), and each
    // facet jolted its grip (`SOFT`). Flat out it got to 29.4 m/s.
    let mut g = tunnel_game(14);
    line_tube(&mut g, std::f32::consts::FRAC_PI_4, 0., 80, 0.);
    steps(&mut g, &Input { thr: 1., ..input() }, 300);
    assert!(dg(&g).vel.len() > 33., "flat out: {}", dg(&g).vel.len());
}

#[test]
fn through_a_crossing_the_camera_keeps_to_its_tunnel() {
    // Where another tunnel crosses its own, the camera keeps looking along its own (the one it
    // was looking along, of those about as near), through the gap in its walls too.
    for sp in [8., 20., 32.] {
        let mut g = tunnel_game(14);
        line_tube(&mut g, 0., 0., 50, sp);
        let o = g.tubes.list[0][0];
        let c = o + v3(-40., 0., 40.);
        let across: Vec<V3> = (0..=40).map(|k| c + v3(k as f32 * 2., 0., 0.)).collect();
        for w in across.windows(2) {
            g.ter.dig(w[0], w[1], g.dig_opts.tunnel_r);
        }
        g.tubes.list.push(across);
        g.tubes.rebound();
        let mut worst = 0f32;
        for _ in 0..240 {
            update(&mut g, &Input { thr: 1., ..input() }, DT);
            let d = dg(&g);
            if d.pos.z > o.z + 90. {
                break;
            }
            assert!(
                d.cam_line.is_some(),
                "{sp} m/s: lost its line at {:?}",
                d.pos - o
            );
            worst = worst.max(wrap(d.cam_yaw).abs());
        }
        assert!(dg(&g).pos.z > o.z + 50., "{sp} m/s: through the crossing");
        assert!(worst < 0.05, "{sp} m/s: the camera turned {worst}");
    }
}

/// A straight tunnel `len` m long, 4 m in radius, the digger in it at its start, rolling along it
/// at `speed`.
fn long_tube(g: &mut Game, len: f32, speed: f32) -> V3 {
    let d = dg(g).clone();
    let r = g.dig_opts.tunnel_r;
    let o = v3(d.pos.x, g.ter.undug(d.pos.x, d.pos.z) - 14., d.pos.z);
    let path: Vec<V3> = (0..=(len / 2.) as usize)
        .map(|k| o + v3(0., 0., k as f32 * 2.))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], r);
    }
    g.tubes.list.push(path);
    let dd = g.digger.as_mut().unwrap();
    dd.pos = o + v3(0., 0., 4.) - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (dd.heading, dd.cam_yaw, dd.ball) = (0., 0., true);
    dd.vel = v3(0., 0., speed);
    dd.spin_to(v3(0., 1., 0.), v3(0., 0., 1.), speed);
    o
}

#[test]
fn held_on_the_move_the_gyro_builds_speed_past_its_top_and_let_go_it_eases_back() {
    use stompy_sim::digger::{overspeed, top_speed, GYRO_TOP};
    // The owner, 2026-12-05: "if you hold down the gyro the speed will slowly accelerate as if
    // the gyro is adding speed".
    let mut g = tunnel_game(31);
    long_tube(&mut g, 700., 30.);
    let top = top_speed(&g, dg(&g));
    // Driven on without it: no faster than its top.
    steps(&mut g, &Input { thr: 1., ..input() }, 60 * 2);
    assert!(dg(&g).speed() <= top + 0.5, "{}", dg(&g).speed());
    assert_eq!(overspeed(&g, dg(&g)), 0.);
    // LT held, no stick: slowly faster, a second at a time.
    let gyro = Input {
        missile: true,
        ..input()
    };
    let mut at = vec![];
    for _ in 0..8 {
        steps(&mut g, &gyro, 60);
        at.push(dg(&g).speed());
    }
    // (spun up in its first second; about 3.5 m/s faster a second after)
    assert!(at[0] < top, "slowly, not a launch: {at:?}");
    assert!(at[3] > top + 3., "past its top in 4 s: {at:?}");
    assert!(at.windows(2).all(|w| w[1] > w[0] + 2.), "{at:?}");
    let most = top * GYRO_TOP;
    assert!(
        at[7] > most - 4. && at[7] < most + 1.,
        "near the gyro's top: {at:?}"
    );
    assert!(overspeed(&g, dg(&g)) > 0.7);
    assert!(dg(&g).roofed(&g), "still in its tunnel");
    // Let go: the dump, then it eases back down to its top.
    steps(&mut g, &Input { thr: 1., ..input() }, 60 * 4);
    assert!(dg(&g).speed() < top + 2., "{}", dg(&g).speed());
}

#[test]
fn out_in_the_open_the_gyro_builds_speed_too_but_less_than_in_a_tunnel() {
    use stompy_sim::digger::{gyro_top, top_speed, GYRO_TOP, GYRO_TOP_OPEN};
    // The owner, 2026-12-05: "Build in the open too, but not as much as the tunnels".
    let mut g = dig_game(3);
    curled(&mut g);
    steps(&mut g, &Input { thr: 1., ..input() }, 150);
    let top = top_speed(&g, dg(&g));
    assert!(!dg(&g).roofed(&g), "out in the open");
    assert!((gyro_top(&g, dg(&g)) - top * GYRO_TOP_OPEN).abs() < 0.01);
    const { assert!(GYRO_TOP_OPEN < GYRO_TOP) };
    let v0 = dg(&g).speed();
    let gyro = Input {
        thr: 1.,
        missile: true,
        ..input()
    };
    let mut most = 0f32;
    let mut at = vec![];
    for _ in 0..8 {
        for _ in 0..60 {
            update(&mut g, &gyro, DT);
            most = most.max(dg(&g).speed());
        }
        at.push(dg(&g).speed());
    }
    // (about 3 m/s faster a second, less than in a tunnel; to its top in about 6 s)
    assert!(at[3] > v0 + 8., "it builds: {v0} {at:?}");
    assert!(most > top + 4., "past its top: {v0} {at:?}");
    assert!(
        most < top * GYRO_TOP_OPEN + 1.5,
        "but not a tunnel's: {most}"
    );
}
