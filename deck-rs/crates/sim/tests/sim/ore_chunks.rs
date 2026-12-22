//! Ore in chunks, dug out of the ground (docs/specs/19-ore-and-the-third-body.md).
use super::digging::*;
use super::*;
use stompy_sim::crowd::Job;
use stompy_sim::digger::Phase;
use stompy_sim::ore::{self, Size};

/// A game with one chunk in it: `deep` m under the ground, `off` m from the camp along +x.
fn one(seed: u32, size: Size, off: f32, deep: f32) -> (Game, V3) {
    let mut g = dig_game(seed);
    let c = g.crowd.camps[0].pos;
    let at = v3(c.x + off, g.ter.undug(c.x + off, c.z) - deep, c.z);
    ore::lay(&mut g, at, size, 5);
    (g, at)
}
/// Most robots seen with a place at it at once (each keeps its own till it's home), over `secs`.
fn most_out(g: &mut Game, secs: usize) -> usize {
    let mut most = 0;
    for _ in 0..secs * 60 {
        update(g, &input(), DT);
        let out = |b: &&stompy_sim::crowd::Bot| b.spot.is_some() && b.job != Job::Flat;
        most = most.max(g.crowd.bots.iter().filter(out).count());
    }
    most
}

#[test]
fn a_buried_chunk_is_worked_by_nobody_and_the_barer_the_more_work_it() {
    let (mut g, at) = one(50, Size::Middling, 24., 12.);
    assert_eq!(g.chunks[0].bare, 0.);
    assert_eq!(most_out(&mut g, 5), 0, "buried, nobody goes");
    assert!(g.crowd.spots.is_empty(), "nor is it known of");
    // A hole down to it, its top bare: a little under half, and not all of them fit.
    let top = v3(at.x, g.ter.height(at.x, at.z) + 2., at.z);
    g.ter.dig(top, at + v3(0., 3., 0.), 4.);
    steps(&mut g, &input(), 90);
    let c = &g.chunks[0];
    assert!(c.found, "bare enough to work: {}", c.bare);
    let some = g.crowd.spots[0].places;
    assert!(c.bare < 0.9 && some < Size::Middling.places(), "{some}");
    assert_eq!(sfx_count(&g, "bare"), 1, "it chimed, once");
    // Dug out all round: its full number.
    g.ter.dig(top, at + v3(0., 1., 0.), 9.);
    steps(&mut g, &input(), 90);
    assert_eq!(g.crowd.spots[0].places, Size::Middling.places());
    let out = most_out(&mut g, 20);
    assert_eq!(out, Size::Middling.places(), "as many as fit");
}

#[test]
fn a_quarter_bare_two_can_work_it() {
    let (mut g, at) = one(51, Size::Big, 30., 20.);
    // A tunnel along its side, deeper and deeper into the ground round it till a quarter's bare.
    for k in 0..20 {
        let z = at.z + 9. - k as f32 * 0.25;
        let y = at.y - 1.;
        g.ter.dig(v3(at.x - 12., y, z), v3(at.x + 12., y, z), 4.);
        steps(&mut g, &input(), 80);
        if g.chunks[0].found {
            break;
        }
        assert!(g.chunks[0].bare < ore::BARE_FROM);
    }
    let bare = g.chunks[0].bare;
    assert!((ore::BARE_FROM..0.45).contains(&bare), "{bare}");
    let places = g.crowd.spots[0].places;
    assert!((2..=7).contains(&places), "a few: {places}");
}

#[test]
fn boring_at_a_chunk_never_takes_any_of_it_and_pushing_on_bares_it() {
    // Head on, and a little off to each side of it.
    for off in [0., 1.5, -2.5] {
        let (mut g, at) = one(52, Size::Big, 30., 22.);
        let dd = g.digger.as_mut().unwrap();
        (dd.heading, dd.cam_yaw) = (0., 0.);
        dd.pos = at - v3(off, 0., 16.);
        (dd.ball, dd.phase, dd.dig) = (true, Phase::Under, true);
        g.events.clear();
        let bore = Input {
            thr: 1.,
            energy: true,
            ..input()
        };
        let mut nearest = f32::INFINITY;
        for _ in 0..60 * 8 {
            update(&mut g, &bore, DT);
            nearest = nearest.min((dg(&g).pos - at).len());
        }
        let c = &g.chunks[0];
        assert_eq!(c.left, Size::Big.ore(), "none of it taken");
        assert_eq!(c.pos, at, "nor moved");
        let r = Size::Big.r();
        assert!(nearest > r + 1.5, "never into it: {nearest}");
        assert!(sfx_count(&g, "clonk") > 0, "it clanged");
        assert!(c.found, "sliding round it bared it: {} ({off})", c.bare);
        let past = dg(&g).pos.z - at.z;
        assert!(past > r, "and on past it: {past} ({off})");
    }
}

#[test]
fn undermined_a_chunk_drops_to_the_floor_and_flattens_whos_there() {
    let (mut g, at) = one(53, Size::Middling, 24., 14.);
    // A cavern dug out round it and 12 m down from it.
    for k in 0..6 {
        let y = at.y + 2. - k as f32 * 2.5;
        for a in 0..6 {
            let a = a as f32 * TAU / 6.;
            let p = v3(at.x + a.cos() * 5., y, at.z + a.sin() * 5.);
            g.ter.dig(p, p, 4.);
        }
        g.ter.dig(v3(at.x, y, at.z), v3(at.x, y, at.z), 4.);
    }
    // One of the robots down on the floor, under it.
    let mut floor = at - v3(0., 6., 0.);
    while !g.ter.solid(floor) {
        floor.y -= 0.2;
    }
    let bt = &mut g.crowd.bots[0];
    (bt.pos, bt.think) = (floor + v3(0.5, 0.2, 0.), 99.);
    g.events.clear();
    steps(&mut g, &input(), 60 * 4);
    let c = &g.chunks[0];
    assert!(c.fall.is_none(), "down");
    let r = Size::Middling.r();
    assert!(c.pos.y < at.y - 5., "it fell: {} to {}", at.y, c.pos.y);
    let lies = c.pos.y - r - floor.y;
    assert!(lies.abs() < 1.2, "on the floor: {lies}");
    assert_eq!((c.pos.x, c.pos.z), (at.x, at.z), "straight down");
    assert_eq!(sfx_count(&g, "drop"), 1);
    assert_eq!(g.crowd.bots[0].job, Job::Flat);
}

#[test]
fn every_piece_of_a_chunk_is_counted_home_and_the_last_leaves_nothing() {
    let (mut g, at) = one(54, Size::Middling, 20., 6.);
    let top = v3(at.x, g.ter.height(at.x, at.z) + 2., at.z);
    // A pit with a slope down into it.
    g.ter.dig(top, at + v3(0., 1., 0.), 8.);
    let whole = Size::Middling.r();
    let mut half = None;
    for f in 0..60 * 60 * 8 {
        update(&mut g, &input(), DT);
        let left = g.crowd.spots.first().map_or(40, |s| s.left);
        let carried = g.crowd.bots.iter().filter(|b| b.carry).count() as u32;
        let home = g.crowd.camps[0].ore;
        assert_eq!(left + carried + home, Size::Middling.ore(), "at {f}");
        if left == 20 && half.is_none() {
            half = g.chunks.first().map(|c| c.r());
        }
        if home == Size::Middling.ore() {
            break;
        }
    }
    assert_eq!(g.crowd.camps[0].ore, Size::Middling.ore(), "all of it home");
    let half = half.expect("half mined, it's still there");
    assert!(half < whole * 0.85, "and smaller: {half}");
    assert!(g.chunks.is_empty(), "nothing left of it");
}

#[test]
fn ore_lies_in_fields_over_the_map_the_same_for_the_same_seed() {
    let laid = |seed: u32| {
        let mut g = dig_game(seed);
        dig_mode(&mut g);
        g
    };
    let (a, b, c) = (laid(60), laid(60), laid(61));
    let at = |g: &Game| g.chunks.iter().map(|c| (c.pos, c.left)).collect::<Vec<_>>();
    assert_eq!(at(&a), at(&b));
    assert_ne!(at(&a), at(&c));
    let of = |s: Size| a.chunks.iter().filter(|c| c.size == s).count();
    assert!(of(Size::Big) > 20, "all over: {}", of(Size::Big));
    assert!(of(Size::Middling) > of(Size::Big) && of(Size::Small) > of(Size::Middling));
    // One near where you start, some of it showing, and none under your feet.
    let from = dg(&a).pos;
    let off = |c: &ore::Chunk| hypot2(c.pos.x - from.x, c.pos.z - from.z);
    let near: Vec<_> = a.chunks.iter().filter(|c| off(c) < 110.).collect();
    let ore: u32 = near.iter().map(|c| c.left).sum();
    assert!((240..=320).contains(&ore), "the first field: {ore}");
    let shows = near.iter().filter(|c| c.found).count();
    assert!((1..=2).contains(&shows), "{shows} showing");
    assert!(near.iter().all(|c| off(c) > 15.));
    // No two run into each other.
    for (i, p) in near.iter().enumerate() {
        for q in &near[i + 1..] {
            assert!((p.pos - q.pos).len() > p.r() + q.r());
        }
    }
}

#[test]
fn rolling_into_a_chunk_on_the_surface_it_clangs_and_bounces_off() {
    let mut g = dig_game(62);
    rolling_at(&mut g, 18.);
    let d = dg(&g).clone();
    let at = d.pos + d.fwd() * 14.;
    let at = v3(at.x, g.ter.height(at.x, at.z) + 0.5, at.z);
    ore::lay(&mut g, at, Size::Small, 3);
    g.events.clear();
    let mut nearest = f32::INFINITY;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        nearest = nearest.min((dg(&g).pos - at).len());
    }
    assert!(sfx_count(&g, "clonk") > 0);
    assert!(nearest > Size::Small.r() + 1.5, "not through it: {nearest}");
}

#[test]
fn bored_to_from_the_surface_the_robots_follow_the_tunnel_to_it_and_carry_it_home() {
    let mut g = dig_game(63);
    let camp = g.crowd.camps[0].pos;
    // Down into the ground from 12 m off the camp, heading away from it.
    let dd = g.digger.as_mut().unwrap();
    (dd.heading, dd.cam_yaw) = (PI / 2., PI / 2.);
    dd.pos = v3(camp.x + 12., dd.pos.y, camp.z);
    let dive = Input {
        thr: 1.,
        energy: true,
        ..input()
    };
    tap(&mut g, b, &dive, 60);
    steps(&mut g, &dive, 120); // levelled out
    assert_eq!(dg(&g).phase, Phase::Under);
    // A big chunk 20 m on, a little to one side of its way; it bores level at it and past it.
    let d = dg(&g).clone();
    let at = d.pos + d.fwd() * 20. + v3(0., -1., 2.);
    ore::lay(&mut g, at, Size::Big, 4);
    steps(&mut g, &dive, 60 * 5);
    assert!(g.chunks[0].found, "bared: {}", g.chunks[0].bare);
    // Out of there, and left to them.
    g.digger.as_mut().unwrap().pos = camp + v3(-60., 30., 0.);
    steps(&mut g, &input(), 60 * 100);
    let (home, spot) = (g.crowd.camps[0].ore, &g.crowd.spots[0]);
    assert!(home >= 2, "brought home: {home}, {} places", spot.places);
    let there = g.ter.height(spot.pos.x, spot.pos.z);
    assert!(there > spot.pos.y + 3., "from under the ground");
}

/// What the ore costs a frame: `cargo test --release -p stompy-sim --test sim ore_cost --
/// --ignored --nocapture`.
#[test]
#[ignore]
fn ore_cost() {
    let mut g = dig_game(64);
    let time = |g: &mut Game| {
        let (t, mut worst) = (std::time::Instant::now(), 0f64);
        for _ in 0..600 {
            let t = std::time::Instant::now();
            update(g, &input(), DT);
            worst = worst.max(t.elapsed().as_secs_f64());
        }
        (t.elapsed().as_secs_f64() / 600. * 1e3, worst * 1e3)
    };
    let none = time(&mut g);
    let t = std::time::Instant::now();
    dig_mode(&mut g);
    let laid = t.elapsed().as_secs_f64() * 1e3;
    let n = g.chunks.len();
    println!("{n} chunks laid in {laid:.1} ms");
    println!(
        "a frame, ms (avg, worst): {none:.3?} without, {:.3?} with",
        time(&mut g)
    );
}
