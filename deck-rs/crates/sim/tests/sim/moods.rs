//! The tiny robots answering you (docs/specs/20-the-crowd-answers.md).
use super::cities::city_game;
use super::*;
use stompy_sim::city::{self, Body};
use stompy_sim::crowd::{self, Job};
use stompy_sim::mood::{self, Act};

/// Your first city with you in a demigod by it, standing where nobody goes (`off` from the
/// furnace), and nobody else about: no other demigods, no other cities' robots, no ore.
fn in_demigod(seed: u32, off: V3) -> Game {
    let mut g = city_game(seed);
    let id = city::in_range(&g)[0];
    assert!(city::step_in(&mut g, id));
    for (k, m) in g.mechs.iter_mut().enumerate() {
        if k != id {
            (m.alive, m.gone) = (false, true);
        }
    }
    g.chunks.clear();
    g.crowd.spots.clear();
    g.crowd.bots.retain(|b| b.camp == 0);
    let at = g.cities[0].pos + off;
    place(&mut g, at);
    g.events.clear();
    g
}
/// Your demigod put at `at`, standing.
fn place(g: &mut Game, at: V3) {
    let y = g.ter.height(at.x, at.z);
    let id = g.player;
    let m = &mut g.mechs[id];
    (m.x, m.y, m.z, m.speed) = (at.x, y, at.z, 0.);
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
}
fn yard(g: &Game) -> V3 {
    g.crowd.camps[0].pos
}
/// `n` of the first city's robots put under your foot, and stepped on.
fn step_on(g: &mut Game, n: usize) {
    let foot = g.p().feet[0].pos;
    let mut left = n;
    for b in g.crowd.bots.iter_mut().filter(|b| b.job != Job::Flat) {
        if left > 0 {
            b.pos = foot;
            left -= 1;
        }
    }
    update(g, &input(), DT);
}
fn acts(g: &Game, f: impl Fn(Act) -> bool) -> usize {
    g.crowd.bots.iter().filter(|b| f(b.act)).count()
}
fn cheering(g: &Game) -> usize {
    g.crowd.bots.iter().filter(|b| b.cheer > 0.).count()
}

#[test]
fn they_cheer_the_body_youre_in_and_not_one_you_arent() {
    let mut g = in_demigod(3, v3(0., 0., -50.));
    steps(&mut g, &input(), 30);
    assert!(cheering(&g) > 8, "{} cheer you", cheering(&g));
    // Gone up out of it, it's a machine: it stands there and nobody cheers.
    let id = g.player;
    g.mechs[id].ai.still = true;
    city::go_up(&mut g);
    steps(&mut g, &input(), 60);
    assert_eq!(cheering(&g), 0, "nobody's in it");
    // In the digger, it's the digger they cheer.
    let at = yard(&g) + v3(25., 3., 0.);
    g.digger.as_mut().unwrap().pos = at;
    assert!(city::enter(&mut g, Body::Digger));
    steps(&mut g, &input(), 30);
    assert!(cheering(&g) > 8);
    let d = g.digger.as_ref().unwrap().pos;
    for b in g.crowd.bots.iter().filter(|b| b.cheer > 0.) {
        let to = (d.x - b.pos.x).atan2(d.z - b.pos.z);
        assert!(wrap(b.heading - to).abs() < 0.3, "facing it");
    }
}

#[test]
fn a_few_kneel_in_your_path_and_the_rest_keep_off_it() {
    let mut g = in_demigod(5, v3(0., 0., -70.));
    // Walking straight at the yard, from outside.
    let id = g.player;
    (g.mechs[id].yaw, g.mechs[id].twist) = (0., 0.);
    let mut most = 0;
    let mut aside = false;
    for _ in 0..60 * 6 {
        update(&mut g, &press_walk(0.4), DT);
        most = most.max(acts(&g, |a| a == Act::Kneel));
        aside |= acts(&g, |a| matches!(a, Act::Go(_))) > 0;
    }
    assert!((1..=mood::KNEEL_MOST).contains(&most), "{most} knelt");
    assert!(aside, "others step off your line");
    assert!(!g.crowd.camps[0].mood.afraid);
}
fn press_walk(k: f32) -> Input {
    let mut i = input();
    i.thr = k;
    i
}

#[test]
fn two_in_a_city_of_sixteen_are_honours_and_a_third_soon_after_is_fear() {
    let mut g = in_demigod(7, v3(0., 0., -45.));
    assert_eq!(g.crowd.bots.len(), 16);
    for k in 0..2 {
        let was = g.parts.len();
        step_on(&mut g, 1);
        assert!(g.parts.len() >= was + 6, "a puff of ore dust");
        assert_eq!(g.crowd.honoured, k + 1);
        assert!(g.crowd.camps[0].mood.beat > 0., "a beat");
        assert_eq!(sfx_count(&g, "cheer"), k as usize, "not yet");
        steps(&mut g, &input(), 60);
        assert_eq!(sfx_count(&g, "cheer"), k as usize + 1, "then a cheer");
    }
    assert!(!g.crowd.camps[0].mood.afraid);
    step_on(&mut g, 1);
    assert!(g.crowd.camps[0].mood.afraid, "too many");
    assert_eq!(sfx_count(&g, "squeal"), 1);
    steps(&mut g, &input(), 60);
    assert_eq!(sfx_count(&g, "cheer"), 2, "and no cheer");
    assert_eq!(cheering(&g), 0);
    assert_eq!(acts(&g, |a| a == Act::Kneel), 0);
}

#[test]
fn three_spread_over_minutes_are_all_honours() {
    let mut g = in_demigod(9, v3(0., 0., -45.));
    for _ in 0..4 {
        step_on(&mut g, 1);
        steps(&mut g, &input(), 60 * 31);
        assert!(!g.crowd.camps[0].mood.afraid);
    }
    assert_eq!(sfx_count(&g, "cheer"), 4);
}

#[test]
fn charging_the_yard_is_fear_and_a_big_city_puts_up_with_more() {
    let mut g = in_demigod(11, v3(0., 0., -45.));
    step_on(&mut g, 5);
    assert!(g.crowd.camps[0].mood.afraid);
    // Eighty in it, ten are honours.
    let mut g = in_demigod(11, v3(0., 0., -45.));
    let at = yard(&g);
    for _ in 0..75 {
        crowd::settle(&mut g, 0, at);
    }
    step_on(&mut g, 10);
    assert!(!g.crowd.camps[0].mood.afraid, "of {}", g.crowd.bots.len());
}

#[test]
fn afraid_they_scatter_work_faster_near_you_then_slump() {
    let mut g = in_demigod(13, v3(0., 0., -45.));
    step_on(&mut g, 3);
    let me = g.p().pos();
    let near = |g: &Game| {
        g.crowd
            .bots
            .iter()
            .filter(|b| b.job != Job::Flat && hypot2(b.pos.x - me.x, b.pos.z - me.z) < 25.)
            .count()
    };
    steps(&mut g, &input(), 20);
    assert!(acts(&g, Act::fleeing) > 0, "they run");
    steps(&mut g, &input(), 60 * 8);
    assert_eq!(near(&g), 0, "and nobody's left by you");
    // One with ore in hand works half as fast again near you.
    let pace = |g: &mut Game, at: V3| {
        let home = yard(g);
        let b = g
            .crowd
            .bots
            .iter()
            .position(|b| b.job != Job::Flat)
            .unwrap();
        let bt = &mut g.crowd.bots[b];
        (bt.pos, bt.job, bt.act) = (at, Job::Home, Act::Calm);
        (bt.step, bt.wary) = (0, 0.);
        let to = at + (at - home).norm() * 60.;
        bt.route = vec![crowd::Way {
            at: to,
            under: false,
        }];
        steps(g, &input(), 12);
        let was = g.crowd.bots[b].pos;
        steps(g, &input(), 30);
        let now = g.crowd.bots[b].pos;
        hypot2(now.x - was.x, now.z - was.z) / (30. * DT)
    };
    let fast = pace(&mut g, me + v3(42., 0., 0.));
    assert!((fast - crowd::WALK * mood::HARD).abs() < 0.2, "{fast}");
    // Left alone it calms, and slumps for a minute; then it's as it was.
    let far = me + v3(0., 0., -200.);
    place(&mut g, far);
    let mut t = 0;
    while g.crowd.camps[0].mood.afraid && t < 60 * 120 {
        update(&mut g, &input(), DT);
        t += 1;
    }
    assert!(!g.crowd.camps[0].mood.afraid, "calm after a while");
    let slow = pace(&mut g, me + v3(42., 0., 0.));
    assert!((slow - crowd::WALK * mood::SLUMP).abs() < 0.2, "{slow}");
    steps(&mut g, &input(), 60 * 61);
    // (what the fright did to its devotion is `devotion.rs`'s: here, as if it hadn't)
    g.crowd.camps[0].mood.faith = mood::START;
    steps(&mut g, &input(), 10);
    let usual = pace(&mut g, me + v3(42., 0., 0.));
    assert!((usual - crowd::WALK).abs() < 0.2, "{usual}");
}

#[test]
fn they_drop_their_ore_and_run_from_the_other_side() {
    let mut g = in_demigod(15, v3(0., 0., -300.));
    let at = yard(&g);
    let bt = &mut g.crowd.bots[0];
    (bt.job, bt.carry, bt.pos) = (Job::Home, true, at + v3(-60., 0., 0.));
    bt.route = vec![crowd::Way { at, under: false }];
    let from = at + v3(-30., 0., 0.);
    let foe = new_mech(&mut g, Ch::Kestrel, 1, from.x, from.z, 0.).unwrap();
    g.mechs[foe].ai.still = true;
    steps(&mut g, &input(), 30);
    assert!(!g.crowd.bots[0].carry, "dropped");
    assert!(acts(&g, Act::fleeing) > 8, "all of them run");
    steps(&mut g, &input(), 60 * 20);
    for b in g.crowd.bots.iter().filter(|b| b.job != Job::Flat) {
        let d = hypot2(b.pos.x - from.x, b.pos.z - from.z);
        assert!(d > mood::FOE_R - 8., "clear of it: {d}");
    }
    // It goes, and they come back.
    (g.mechs[foe].alive, g.mechs[foe].gone) = (false, true);
    steps(&mut g, &input(), 60 * 40);
    let back = g
        .crowd
        .bots
        .iter()
        .filter(|b| hypot2(b.pos.x - at.x, b.pos.z - at.z) < 12.)
        .count();
    assert!(back > 12, "{back} back in the yard");
}

#[test]
fn a_robot_with_work_never_stops_to_cheer() {
    let mut g = in_demigod(17, v3(0., 0., -45.));
    let me = g.p().pos();
    let from = me + v3(18., 0., -15.);
    let bt = &mut g.crowd.bots[0];
    (bt.job, bt.pos) = (Job::Home, from);
    bt.route = vec![crowd::Way {
        at: from + v3(0., 0., 60.),
        under: false,
    }];
    steps(&mut g, &input(), 60 * 4);
    let b = &g.crowd.bots[0];
    let went = (b.pos.z - from.z) / 4.;
    assert!(
        (went - crowd::WALK).abs() < 0.1,
        "at its usual pace: {went}"
    );
    assert!(b.lift > 0. && b.cheer <= 0., "a tool lifted on its way");
}

#[test]
fn a_foe_you_bring_down_by_the_city_is_cheered() {
    let mut g = in_demigod(19, v3(0., 0., -45.));
    let at = g.cities[0].pos + v3(0., 0., -140.);
    let foe = new_mech(&mut g, Ch::Kestrel, 1, at.x, at.z, 0.).unwrap();
    let you = g.player;
    stompy_sim::combat::destroy(&mut g, foe, Some(you));
    assert_eq!(sfx_count(&g, "cheer"), 1);
    // And not one it had nothing to do with you.
    let foe = new_mech(&mut g, Ch::Kestrel, 1, at.x, at.z, 0.).unwrap();
    stompy_sim::combat::destroy(&mut g, foe, None);
    assert_eq!(sfx_count(&g, "cheer"), 1);
}

#[test]
fn one_of_yours_with_nobody_in_it_is_a_machine() {
    let mut g = in_demigod(21, v3(0., 0., -300.));
    let at = yard(&g);
    let m = new_mech(&mut g, Ch::Kestrel, 0, at.x, at.z, 0.).unwrap();
    g.mechs[m].ai.still = true;
    let flat = g.crowd.honoured;
    steps(&mut g, &input(), 60 * 4);
    let by = g
        .crowd
        .bots
        .iter()
        .filter(|b| b.job == Job::Idle && hypot2(b.pos.x - at.x, b.pos.z - at.z) < 4.)
        .count();
    assert_eq!(by, 0, "they step out of its way");
    assert_eq!(cheering(&g), 0);
    // Stepped on by it: no beat, no count.
    let foot = g.mechs[m].feet[0].pos;
    g.crowd.bots.iter_mut().for_each(|b| b.pos = foot);
    update(&mut g, &input(), DT);
    assert!(g.crowd.honoured > flat);
    assert_eq!(g.crowd.camps[0].mood.count, 0.);
}

#[test]
fn one_with_a_load_gets_out_from_under_a_demigod_with_nobody_in_it() {
    // (they were stepped on by their own side's guards, on the way to the ore)
    let mut g = in_demigod(17, v3(0., 0., -300.));
    let at = yard(&g) + v3(60., 0., 0.);
    let id = new_mech(&mut g, Ch::Kestrel, 0, at.x, at.z - 14., 0.).unwrap();
    g.mechs[id].ai.still = true;
    let bt = &mut g.crowd.bots[0];
    (bt.job, bt.carry, bt.pos, bt.step) = (Job::Home, true, at, 0);
    bt.route = vec![crowd::Way {
        at: at - v3(0., 0., 60.),
        under: false,
    }];
    // Coming straight for it, up the line it's walking down.
    for _ in 0..90 {
        let m = &mut g.mechs[id];
        (m.x, m.yaw, m.walk, m.speed) = (at.x, 0., 0., 8.);
        update(&mut g, &input(), DT);
    }
    let b = &g.crowd.bots[0];
    assert!(b.job != Job::Flat && b.carry);
    assert!((b.pos.x - at.x).abs() > 2.5, "{}", b.pos.x - at.x);
}
