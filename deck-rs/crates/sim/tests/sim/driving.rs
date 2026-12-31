//! The demigods' drive: the steps push it (12-mech-drive.md).
use super::*;
use stompy_sim::drive::measure;

/// How heavy a chassis is: 0 light (25 t), 1 middle (45–50 t), 2 heavy (80–90 t).
fn class(ch: Ch) -> usize {
    match chassis(ch).tons {
        t if t < 35. => 0,
        t if t < 65. => 1,
        _ => 2,
    }
}

/// The first footfall's loudness from standing, the stick pushed `thr`.
fn first_step_vol(thr: f32) -> f32 {
    let mut g = flat_game(Ch::Kestrel, 3);
    let mut i = input();
    steps(&mut g, &i, 60);
    i.thr = thr;
    for _ in 0..120 {
        update(&mut g, &i, DT);
        if let Some(v) = g.events.iter().find_map(|e| match e {
            Event::Sfx {
                sfx: Sfx::Step { vol, .. },
                ..
            } => Some(*vol),
            _ => None,
        }) {
            return v;
        }
    }
    panic!("{thr}: no footfall in 2 s");
}

/// The spec's targets, every chassis: the stick answered at once, the first footfall soon and
/// pushing, top speed quickly (the heavies no slower than the old drive was: the owner, "they
/// should stay as quick as now"), stops in a few stamps, the speed gained in pulses at the feet.
#[test]
fn the_steps_push_it_every_chassis_meets_its_targets() {
    let mut most = [(f32::MAX, 0f32); 3];
    // (the hopper springs off instead: `hopping.rs`)
    for &ch in Ch::ALL.iter().filter(|&&c| c != Ch::Hopper) {
        let new = measure(ch);
        let c = class(ch);
        assert!(
            new.lean > 0.,
            "{ch:?}: the hull leans into it on the next frame"
        );
        assert!(
            new.lift.unwrap() <= 0.05,
            "{ch:?}: a foot lifts at once: {new:?}"
        );
        let first = [0.30, 0.35, 0.40][c];
        assert!(
            new.first_down.unwrap() <= first,
            "{ch:?}: first footfall: {new:?}"
        );
        let to_most = new.most.unwrap();
        // (the old smooth ramp took 1.9 s to 90% and 1.35 s to stop, a medium mech)
        assert!(
            to_most <= [0.9, 1.0, 1.1][c],
            "{ch:?}: 90% of top in {to_most} s"
        );
        let stop = new.stop.unwrap();
        assert!(stop <= 0.65, "{ch:?}: stops in {stop} s");
        assert!(new.pulsed >= 0.7, "{ch:?}: pushed at its feet: {new:?}");
        most[c] = (most[c].0.min(to_most), most[c].1.max(to_most));
    }
    assert!(
        most[0].1 < most[1].0 && most[1].1 < most[2].0,
        "a lighter class is quicker to top speed: {most:?}"
    );
}

/// Feet never slide, at full stick and through stop-and-go.
#[test]
fn feet_never_slide() {
    {
        for &ch in Ch::ALL {
            let mut g = flat_game(ch, 3);
            let mut i = input();
            let n = g.p().geo.n_legs;
            let mut was: Vec<(V3, bool)> = (0..n)
                .map(|k| (g.p().feet[k].pos, g.p().feet[k].lifted))
                .collect();
            let mut slide = 0f32;
            for f in 0..60 * 10 {
                // full, let go, back, full again, turning a little
                i.thr = match f / 60 {
                    0..=2 => 1.,
                    3 => 0.,
                    4 => -1.,
                    5 => 0.3,
                    _ => 1.,
                };
                i.turn = if f / 60 == 7 { 0.5 } else { 0. };
                update(&mut g, &i, DT);
                let p = g.p();
                for k in 0..n {
                    let ft = p.feet[k];
                    if !ft.lifted && !was[k].1 {
                        slide = slide.max(hypot2(ft.pos.x - was[k].0.x, ft.pos.z - was[k].0.z));
                    }
                    was[k] = (ft.pos, ft.lifted);
                }
                // (how far the legs reach walking backward: bug 8, checked as drawn
                // in the game's `legs_reach_no_further_walking_backward_than_ahead`)
            }
            assert!(slide < 1e-3, "{ch:?}: a planted foot slid {slide} m");
        }
    }
}

/// The steps push, and a pushing step thumps harder: from standing, the first step at full stick
/// (a big push) is louder than at a touch of it (a small one), at about the same pace.
#[test]
fn a_pushing_step_thumps_harder() {
    let (full, touch) = (first_step_vol(1.), first_step_vol(0.2));
    assert!(
        full > touch * 1.15,
        "the first step pushing hard is louder: {full} vs {touch}"
    );
}

/// Turning snaps (the owner, "lets try snapping"): walking ahead, turned with the aim, its legs come
/// round with it and it goes the way they face, at once, with no slide out wide.
#[test]
fn turning_it_goes_the_way_its_legs_face() {
    let mut g = flat_game(Ch::Kestrel, 3);
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 60 * 3);
    let a0 = g.p().view_yaw();
    i.twist = 1.;
    steps(&mut g, &i, 30);
    i.twist = 0.;
    steps(&mut g, &i, 60);
    let p = g.p();
    assert!(
        wrap(p.view_yaw() - a0) > 1.,
        "turned: {}",
        p.view_yaw() - a0
    );
    assert!(
        wrap(p.yaw - p.view_yaw()).abs() < 0.05,
        "its legs under the aim"
    );
    let (x0, z0, yaw) = (p.x, p.z, p.yaw);
    update(&mut g, &i, DT);
    let way = (g.p().x - x0).atan2(g.p().z - z0);
    assert!(
        wrap(way - yaw).abs() < 0.05,
        "it goes the way its legs face"
    );
}

/// With one leg it still gets going (in pulses from the one foot), and with none, or knocked
/// down, the old ease brings it to a stop: nothing waits for a step that can't come.
#[test]
fn lame_legless_and_downed_mechs_still_drive() {
    let mut g = flat_game(Ch::Kestrel, 3);
    g.pm().hp[Sec::LL.i()] = 0.;
    let mut i = input();
    i.thr = 1.;
    steps(&mut g, &i, 60 * 3);
    let top = g.p().max_speed * 0.45;
    assert!(g.p().speed > 0.9 * top, "one leg: {} of {top}", g.p().speed);
    g.pm().hp[Sec::RL.i()] = 0.;
    steps(&mut g, &i, 60 * 2);
    assert!(g.p().speed.abs() < 0.05, "no legs: sat down");

    let mut g = flat_game(Ch::Kestrel, 3);
    steps(&mut g, &i, 60 * 3);
    g.pm().stagger = 2.;
    steps(&mut g, &i, 90);
    assert!(
        g.p().speed.abs() < 0.3,
        "a stagger stops it: {}",
        g.p().speed
    );
}

/// The AI walks with the same drive and still gets where it's going.
#[test]
fn the_ai_drives_with_the_new_drive() {
    let mut g = flat_game(Ch::Kestrel, 3);
    let id = new_mech(&mut g, Ch::Jackal, 1, 0., 120., PI).unwrap();
    let i = input();
    let z0 = g.mechs[id].z;
    let mut quickest = 0f32;
    for _ in 0..60 * 6 {
        update(&mut g, &i, DT);
        quickest = quickest.max(g.mechs[id].speed);
    }
    assert!(
        quickest > 5. && (g.mechs[id].z - z0).abs() > 10.,
        "the foe walked: {quickest} m/s, {} m",
        (g.mechs[id].z - z0).abs()
    );
}
