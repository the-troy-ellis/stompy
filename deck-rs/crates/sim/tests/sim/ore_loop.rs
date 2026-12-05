//! The ore loop's first slice: tiny robots gather the ore the digger cuts (07-crowd.md).
use super::*;
use stompy_sim::digger::Phase;

use stompy_sim::crowd::{self, Job};

/// A pit `d` m from the camp along +x, open to the sky, with a face of ore on its floor.
pub(crate) fn ore_pit(g: &mut Game, d: f32) -> V3 {
    let camp = g.crowd.camps[0].pos;
    let at = camp + v3(d, 0., 0.);
    let top = g.ter.height(at.x, at.z);
    g.ter
        .dig(v3(at.x, top + 1., at.z), v3(at.x, top - 3., at.z), 4.);
    let floor = v3(at.x, g.ter.height(at.x, at.z), at.z);
    crowd::reveal(g, floor);
    floor
}

/// A tunnel from a mouth `mouth` m from the camp (along +x) down to 14 m under it and on 20 m
/// level: its path recorded as a tube, dug out. Returns its far end's floor.
pub(crate) fn ore_tunnel(g: &mut Game, mouth: f32, z: f32) -> V3 {
    use stompy_sim::digger::R;
    let camp = g.crowd.camps[0].pos;
    let m = camp + v3(mouth, 0., z);
    let top = v3(m.x, g.ter.height(m.x, m.z) + 3., m.z);
    let mut path: Vec<V3> = (0..=10)
        .map(|k| top + v3(k as f32 * 1.6, -(k as f32) * 1.4, 0.))
        .collect();
    let low = *path.last().unwrap();
    path.extend((1..=10).map(|k| low + v3(k as f32 * 2., 0., 0.)));
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], R);
    }
    let end = *path.last().unwrap() - v3(0., R - 0.1, 0.);
    g.tubes.list.push(path);
    end
}

#[test]
fn tiny_robots_carry_ore_home_from_a_pit_open_to_the_sky() {
    let mut g = dig_game(40);
    assert_eq!(
        g.crowd.bots.len(),
        crowd::START,
        "a camp of them where the digger starts"
    );
    ore_pit(&mut g, 20.);
    steps(&mut g, &input(), 60 * 60);
    let c = &g.crowd.camps[0];
    assert!(c.ore >= 6, "brought home: {}", c.ore);
    let carrying = g.crowd.bots.iter().filter(|b| b.carry).count() as u32;
    assert_eq!(
        c.ore + carrying + g.crowd.spots[0].left,
        crowd::SPOT_ORE,
        "every piece counted"
    );
    assert!(sfx_count(&g, "mined") > 0);
}

#[test]
fn ore_underground_is_reached_only_through_the_diggers_tunnels() {
    // Sealed in the ground, with no tunnel to it: nobody goes.
    let mut g = dig_game(41);
    let camp = g.crowd.camps[0].pos;
    let deep = camp + v3(30., g.ter.height(camp.x + 30., camp.z) - camp.y - 14., 0.);
    crowd::reveal(&mut g, deep);
    steps(&mut g, &input(), 60 * 20);
    assert_eq!(g.crowd.camps[0].ore, 0);
    assert!(
        g.crowd.bots.iter().all(|b| b.job == Job::Idle),
        "nobody can get there"
    );
    // A tunnel to it: they go in by its mouth, along it, and bring the ore home.
    let mut g = dig_game(41);
    let end = ore_tunnel(&mut g, 8., 0.);
    crowd::reveal(&mut g, end);
    let mut went_in = false;
    for _ in 0..60 * 90 {
        update(&mut g, &input(), DT);
        went_in |= g
            .crowd
            .bots
            .iter()
            .any(|b| g.ter.height(b.pos.x, b.pos.z) > b.pos.y + 3.);
    }
    assert!(went_in, "they walk through the tunnel, under the ground");
    assert!(
        g.crowd.camps[0].ore >= 2,
        "brought home: {}",
        g.crowd.camps[0].ore
    );
}

#[test]
fn a_tunnel_with_its_mouth_near_the_camp_is_the_short_way() {
    let mut g = dig_game(42);
    // Two tunnels to the same place: one opens 8 m from the camp, one 70 m off.
    let end = ore_tunnel(&mut g, 8., 0.);
    let camp = g.crowd.camps[0].pos;
    // The far one comes in from the other side to the same end.
    use stompy_sim::digger::R;
    let far_mouth = v3(end.x + 50., g.ter.height(end.x + 50., end.z) + 3., end.z);
    let far_end = end + v3(0., R - 0.1, 0.);
    let n = 20;
    let path: Vec<V3> = (0..=n)
        .map(|k| far_mouth + (far_end - far_mouth) * (k as f32 / n as f32))
        .collect();
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], R);
    }
    g.tubes.list.push(path);
    crowd::reveal(&mut g, end);
    let r = crowd::route(&g, camp, end).expect("a way there");
    let first = r[0].at;
    // (near its mouth the tunnel's shallow enough to be open to the sky: they walk in along
    // that trench and go under a little way along it)
    assert!(
        hypot2(first.x - camp.x, first.z - camp.z) < 25.,
        "in by the near tunnel, not the one 70 m off: {first:?}"
    );
    let far_way: f32 = r.windows(2).map(|w| (w[1].at - w[0].at).len()).sum::<f32>()
        + hypot2(first.x - camp.x, first.z - camp.z);
    assert!(far_way < 70., "the short way: {far_way} m");
}

#[test]
fn ore_home_grows_the_camp() {
    let mut g = dig_game(43);
    g.crowd.camps[0].ore = 2 * crowd::GROW;
    steps(&mut g, &input(), 10);
    assert_eq!(g.crowd.bots.len(), crowd::START + 2);
    assert_eq!(sfx_count(&g, "grow"), 2);
}

#[test]
fn the_digger_rolling_fast_flattens_tiny_robots_and_slow_nudges_them_aside() {
    let run = |speed: f32| {
        let mut g = dig_game(44);
        g.crowd.bots.truncate(1);
        rolling_at(&mut g, speed);
        // One stood in its way, 10 m ahead.
        let d = dg(&g).clone();
        let at = d.pos + d.fwd() * 10.;
        let bt = &mut g.crowd.bots[0];
        bt.pos = v3(at.x, g.ter.height(at.x, at.z), at.z);
        bt.think = 99.;
        steps(&mut g, &input(), 90);
        g
    };
    let g = run(16.);
    assert_eq!(g.crowd.bots[0].job, Job::Flat);
    assert_eq!(g.crowd.flattened, 1);
    assert!(sfx_count(&g, "squish") > 0);
    let g = run(4.);
    assert_ne!(g.crowd.bots[0].job, Job::Flat, "slow, nudged aside");
    assert_eq!(g.crowd.flattened, 0);
}

#[test]
fn boring_into_ore_cuts_a_face_the_robots_can_mine() {
    let mut g = dig_game(45);
    // Ore somewhere under the camp's ground, 10 to 30 m down.
    let ore = ore_near_start(&g);
    // Boring at it from 8 m off.
    let dd = g.digger.as_mut().unwrap();
    dd.heading = 0.;
    dd.pos = ore - v3(0., 0., 8.);
    (dd.ball, dd.phase, dd.dig) = (true, Phase::Under, true);
    steps(
        &mut g,
        &Input {
            thr: 1.,
            energy: true,
            ..input()
        },
        90,
    );
    assert!(!g.crowd.spots.is_empty(), "a face of ore, cut");
}

/// Ore somewhere 10 to 30 m down near where the digger starts.
pub(crate) fn ore_near_start(g: &Game) -> V3 {
    let start = dg(g).pos;
    for i in 0..40 {
        for k in 0..40 {
            let (x, z) = (start.x + i as f32 * 4. - 80., start.z + k as f32 * 4. - 80.);
            let top = g.ter.undug(x, z);
            for d in [12., 16., 20., 24., 28.] {
                let p = v3(x, top - d, z);
                if g.ter.material(p) == stompy_sim::ground::Mat::Ore {
                    return p;
                }
            }
        }
    }
    panic!("no ore near the start");
}

#[test]
fn the_digger_senses_ore_near_it_and_pings() {
    // Held still at `at` a few seconds: the pings, and what it sensed.
    let held = |g: &mut Game, at: V3| {
        let dd = g.digger.as_mut().unwrap();
        (dd.pos, dd.phase, dd.vel) = (at, Phase::Air, V3::ZERO);
        g.events.clear();
        for _ in 0..180 {
            update(g, &input(), DT);
            let dd = g.digger.as_mut().unwrap();
            (dd.pos, dd.vel) = (at, V3::ZERO);
        }
        (sfx_count(g, "ping"), dg(g).ore_near)
    };
    let mut g = dig_game(46);
    let ore = ore_near_start(&g);
    let at = ore + v3(0., 0., 5.);
    // (held in a hole of its own, not in the rock, which the ball would be pushed out of)
    g.ter.dig(at, at, 2.6);
    let (near, sensed) = held(&mut g, at);
    let sensed = sensed.expect("it senses the ore");
    assert!(
        (sensed - at).len() <= 6.,
        "the nearest, {}",
        (sensed - at).len()
    );
    assert!(near >= 5, "pinging quickly: {near} in 3 s");
    // High over the ground, nothing within reach: silence.
    let top = g.ter.height(ore.x, ore.z);
    let (none, sensed) = held(&mut g, v3(ore.x, top + 15., ore.z));
    assert!(
        sensed.is_none() && none == 0,
        "nothing near, nothing sensed"
    );
}

#[test]
fn idle_tiny_robots_cheer_their_demigod_when_it_comes_near() {
    let mut g = dig_game(47);
    // The digger rolled up to the camp.
    let camp = g.crowd.camps[0].pos;
    let dd = g.digger.as_mut().unwrap();
    dd.pos = camp + v3(10., 3., 0.);
    g.events.clear();
    steps(&mut g, &input(), 30);
    let near: Vec<_> = g
        .crowd
        .bots
        .iter()
        .filter(|b| hypot2(b.pos.x - camp.x - 10., b.pos.z - camp.z) < 20.)
        .collect();
    assert!(
        !near.is_empty() && near.iter().all(|b| b.cheer > 0.),
        "cheering"
    );
    let d = dg(&g).pos;
    for b in near {
        let to = (d.x - b.pos.x).atan2(d.z - b.pos.z);
        assert!(wrap(b.heading - to).abs() < 0.1, "facing it");
    }
    assert!(sfx_count(&g, "chirp") > 0);
}

#[test]
fn a_demigods_foot_flattens_tiny_robots_its_own_an_honour() {
    let stomp = |team: u8| {
        let mut g = dig_game(48);
        g.crowd.bots.truncate(1);
        let camp = g.crowd.camps[0].pos;
        let m = new_mech(&mut g, Ch::Kestrel, team, camp.x + 30., camp.z, 0.).unwrap();
        g.mechs[m].ai.still = true;
        steps(&mut g, &input(), 5);
        // One stood right under its planted foot.
        let f = g.mechs[m].feet[0].pos;
        let bt = &mut g.crowd.bots[0];
        (bt.pos, bt.think) = (f, 99.);
        steps(&mut g, &input(), 2);
        g
    };
    let g = stomp(1);
    assert_eq!(g.crowd.bots[0].job, Job::Flat);
    assert_eq!((g.crowd.stomped, g.crowd.honoured), (1, 0));
    let g = stomp(0);
    assert_eq!(
        (g.crowd.stomped, g.crowd.honoured),
        (0, 1),
        "its own: an honour"
    );
}

#[test]
fn a_burn_lies_on_the_ground_even_from_a_death_in_the_air() {
    // Bug 4: a mech that exploded jumping left its burn floating in the air.
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Kestrel, 0., 40., PI);
    g.mechs[e].y += 12.;
    g.mechs[e].air = true;
    let c = center_of(&g.mechs[e]);
    damage(&mut g, e, c, 500., Some(PLAYER), false, false);
    steps(&mut g, &input(), 400);
    assert!(!g.scorch.is_empty(), "it left a burn");
    for s in &g.scorch {
        let h = g.ter.height(s.x, s.z);
        assert!((s.y - h).abs() < 0.05, "on the ground: {} over {h}", s.y);
    }
    // And a crater dug under a burn takes the burn with it.
    let mut g = grid_game(3);
    let (x, z) = (g.p().x + 40., g.p().z);
    stompy_sim::effects::scorch(&mut g, x, z, 4.);
    assert_eq!(g.scorch.len(), 1);
    let y = g.ter.height(x, z);
    stompy_sim::dig::crater(&mut g, v3(x, y, z), 6.);
    assert!(g.scorch.is_empty(), "gone with its ground");
}

#[test]
fn back_through_a_winding_rising_and_falling_tunnel_it_never_catches() {
    // The owner, 2026-12-01: "How can we smooth out the movement in the tunnels? It still
    // catches a bit in a way that ruins the momentum". A tunnel bored winding left and right and
    // down, up and level, then ridden back through. The old engine caught 4 times, losing
    // 9.5 m/s in all. Rolling, no frame now costs it more than 8% of its speed; flung off a wall
    // and landing on the floor, it keeps most of it (the worst, 2026-12-02, as a true ball: 84%,
    // dropped off where the wall overhangs and across the tube onto the floor); and every sudden
    // drop on the way adds up to less than the old catches. (Measured, 2026-12-02, as a true
    // ball off the gyro: 9.0 m/s in all, nearly all of it landings after short flights round the
    // creases; on the gyro, a wheel rolling the way it goes: 2.0.)
    // (Bored gently, as it is: in 8 m tunnels bored sharply, the ball flies off the sharpest
    // crests and lands hard; measured 2026-12-02, once from 19 to 8 m/s. Kept explicit here.)
    for gyro in [false, true] {
        let mut g = tunnel_game(13);
        g.dig_opts.gentle = true;
        let dig = Input {
            thr: 1.,
            energy: true,
            ..input()
        };
        tap(&mut g, b, &dig, 30);
        for k in 0..8 {
            let turn = if k % 2 == 0 { 0.7 } else { -0.7 };
            let pitch = [-0.6, 0.5, 0.][k % 3];
            steps(&mut g, &Input { turn, pitch, ..dig }, 50);
        }
        steps(&mut g, &input(), 120);
        // Facing back down it, toward its mouth, and off.
        let pts = g.tubes.list[0].clone();
        let back = pts[pts.len() - 4] - pts[pts.len() - 1];
        let dd = g.digger.as_mut().unwrap();
        dd.heading = back.x.atan2(back.z);
        dd.cam_yaw = dd.heading;
        steps(&mut g, &Input { thr: 1., ..input() }, 40);
        let go = Input {
            thr: 1.,
            missile: gyro,
            ..input()
        };
        let (mut prev, mut top, mut frames) = (dg(&g).vel.len(), 0f32, 0);
        let (mut flew, mut lost) = (false, 0.);
        for f in 0..400 {
            update(&mut g, &go, DT);
            let d = dg(&g);
            let v = d.vel.len();
            if !d.roofed(&g) && d.in_tube <= 0. {
                break;
            }
            // (in the tunnel: out at its mouth is the dive's rough crater; a rise slows it by
            // gravity, about 0.3 m/s a frame)
            if d.roofed(&g) && flew {
                assert!(
                    v > prev * 0.82,
                    "landed hard at frame {f}: {prev} to {v} (gyro {gyro})"
                );
            } else if d.roofed(&g) {
                assert!(
                    v > prev * 0.92,
                    "caught at frame {f}: {prev} to {v} (gyro {gyro})"
                );
            }
            if d.roofed(&g) && prev - v > 0.5 {
                lost += prev - v;
            }
            flew = d.phase == Phase::Air;
            (prev, top, frames) = (v, top.max(v), frames + 1);
        }
        assert!(
            frames > 100 && top > 20.,
            "rode it: {frames} frames, {top} m/s"
        );
        assert!(lost < 9.5, "sudden drops: {lost} m/s in all (gyro {gyro})");
    }
}

#[test]
fn without_the_gyro_it_rolls_like_a_ball_and_on_it_like_a_wheel() {
    // The owner, 2026-12-01: "the digger rolling and tumbling when the gyro isn't engaged and
    // when it is it rolls upright or banks along curves"; 2026-12-02, after playing it: "the
    // ball should roll like a ball unless the gyro is engaged, you have it rolling like it has
    // wheels".
    let gyro_in = |gyro: bool| Input {
        missile: gyro,
        ..input()
    };
    // Rolling ahead and shoved sideways: a ball goes on sideways (nothing grips across it); a
    // wheel on the gyro grips and holds its line.
    let shove = |gyro: bool| {
        let mut g = dig_game(7);
        curled(&mut g);
        let dd = g.digger.as_mut().unwrap();
        let (f, side) = (dd.fwd(), v3(dd.fwd().z, 0., -dd.fwd().x));
        dd.vel = f * 15.;
        dd.spin_to(v3(0., 1., 0.), f, 15.);
        dd.rev = if gyro { 1. } else { 0. };
        steps(&mut g, &gyro_in(gyro), 5);
        let o = dg(&g).pos;
        g.digger.as_mut().unwrap().vel += side * 6.;
        steps(&mut g, &gyro_in(gyro), 60);
        (dg(&g).pos - o).dot(side)
    };
    let (ball, wheel) = (shove(false), shove(true));
    assert!(ball > 2., "a ball goes on sideways: {ball} m");
    assert!(
        wheel < ball * 0.5,
        "a wheel holds its line: {wheel} vs {ball} m"
    );
    // Let go over a trench, it drops in: a free ball bounces off the floor; on the gyro it
    // lands and stays down.
    let hit = |gyro: bool| {
        let mut g = dig_game(7);
        curled(&mut g);
        trench(&mut g);
        let dd = g.digger.as_mut().unwrap();
        let f = dd.fwd();
        dd.vel = f * 22.;
        dd.spin_to(v3(0., 1., 0.), f, 22.);
        dd.rev = if gyro { 1. } else { 0. };
        let y0 = dg(&g).pos.y;
        let (mut bounce, mut landed, mut flat) = (0f32, None::<usize>, false);
        for _ in 0..150 {
            update(&mut g, &gyro_in(gyro), DT);
            let d = dg(&g);
            // (a fifth of a second from when it lands in it, coming up off its flat floor: later,
            // rolling on up the trench's round floor, it reaches the far wall, and on the gyro
            // climbs it and flies off its lip, sooner now the gyro builds speed)
            if landed.is_none() && d.floor.is_some() && d.pos.y < y0 - 4. {
                landed = Some(0);
            }
            if let Some(k) = landed.as_mut().filter(|k| **k < 12) {
                *k += 1;
                if d.floor.is_none() && flat {
                    bounce = bounce.max(d.vel.y);
                }
            }
            flat = d.floor.is_some_and(|n| n.y > 0.9);
        }
        bounce
    };
    let (up, held_up) = (hit(false), hit(true));
    assert!(up > 3., "a ball bounces: {up}");
    assert!(held_up < 1., "on the gyro it doesn't: {held_up}");
    // Rolling fast round a curve on the gyro, it leans into it; without, it doesn't.
    let curve = |gyro: bool| {
        let mut g = dig_game(32);
        curled(&mut g);
        steps(&mut g, &Input { thr: 1., ..input() }, 150);
        let mut lean = 0f32;
        for _ in 0..60 {
            update(
                &mut g,
                &Input {
                    thr: 1.,
                    turn: 0.6,
                    missile: gyro,
                    ..input()
                },
                DT,
            );
            lean = lean.max(dg(&g).lean.abs());
        }
        lean
    };
    assert!(curve(true) > 0.1, "leans into it: {}", curve(true));
    assert!(curve(false) < 0.01);
}
