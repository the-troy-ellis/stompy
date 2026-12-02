//! The diggable ground: feet on it, craters, bites, layers, slumping sand (09-ground.md, parts 1 to 3).
use super::*;

/// A game on the diggable ground (docs/specs/09-ground.md), hilly, the player in BARRY.
pub(crate) fn grid_game(seed: u32) -> Game {
    let mut g = Game::new(seed);
    g.grid_ground = true;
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
    g
}

#[test]
fn on_the_diggable_ground_feet_stand_on_it_and_never_slide() {
    let mut g = grid_game(8);
    assert!(g.ter.grid.is_some(), "kept across the start");
    let walk = Input {
        thr: 1.,
        turn: 0.3,
        ..input()
    };
    let mut planted: Vec<Option<V3>> = vec![None; 2];
    for _ in 0..60 * 8 {
        update(&mut g, &walk, DT);
        let p = g.p();
        for (i, f) in p.feet.iter().take(2).enumerate() {
            if f.lifted {
                planted[i] = None;
                continue;
            }
            // A planted foot is on the ground, and stays put.
            let h = g.ter.height(f.pos.x, f.pos.z);
            assert!(
                (f.pos.y - h).abs() < 0.6,
                "foot {i} at {} over {h}",
                f.pos.y
            );
            if let Some(was) = planted[i] {
                assert!((f.pos - was).len() < 1e-3, "foot {i} slid");
            }
            planted[i] = Some(f.pos);
        }
    }
    assert!(hypot2(g.p().x, g.p().z) > 40., "it walked");
}

#[test]
fn the_fine_ground_is_2_m_and_digs_rounder() {
    let mut g = Game::new(8);
    g.grid_ground = true;
    g.grid_fine = true;
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        8,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    assert_eq!(g.ter.grid.as_ref().unwrap().cell, 2.);
    let walk = Input { thr: 1., ..input() };
    for _ in 0..60 * 4 {
        update(&mut g, &walk, DT);
        for f in g.p().feet.iter().take(2).filter(|f| !f.lifted) {
            assert!((f.pos.y - g.ter.height(f.pos.x, f.pos.z)).abs() < 0.4);
        }
    }
    // A crater's middle is deep, its rim near the old surface.
    let at = v3(70., 0., 70.);
    let top = g.ter.height(at.x, at.z);
    stompy_sim::dig::crater(&mut g, v3(at.x, top, at.z), 6.);
    assert!(top - g.ter.height(at.x, at.z) > 4.5);
    assert!((top - g.ter.height(at.x + 7.5, at.z)).abs() < 1.5);
}

#[test]
fn only_the_big_guns_dig() {
    use stompy_sim::dig::dig_radius;
    for w in [Wpn::Fusion, Wpn::Ppc, Wpn::Gauss] {
        assert!(dig_radius(w).is_some(), "{w:?} digs");
    }
    for w in [
        Wpn::Laser,
        Wpn::Mlaser,
        Wpn::Ac,
        Wpn::Lrm,
        Wpn::Srm,
        Wpn::Mg,
        Wpn::Flamer,
        Wpn::Plaser,
    ] {
        assert!(dig_radius(w).is_none(), "{w:?} scorches");
    }
    // A slug into the ground leaves a hole; a cannon shell doesn't.
    let shoot = |w: Wpn| {
        let mut g = grid_game(9);
        let at = v3(60., 0., 60.);
        let top = g.ter.height(at.x, at.z);
        g.shots.push(Shot {
            kind: WKind::Shell,
            wpn: w,
            p: v3(at.x, top + 30., at.z),
            v: v3(0., -400., 0.),
            owner: PLAYER,
            target: None,
            dmg: 1.,
            life: 2.,
            smoke: 0.,
            age: 0.,
            vid: 0,
            guided: false,
        });
        steps(&mut g, &input(), 20);
        top - g.ter.height(at.x, at.z)
    };
    assert!(shoot(Wpn::Gauss) > 2., "a crater");
    assert!(shoot(Wpn::Ac).abs() < 0.01, "a scorch");
}

#[test]
fn a_mech_over_a_new_crater_falls_in() {
    let mut g = grid_game(10);
    let j = new_mech(&mut g, Ch::Kestrel, 1, 80., 80., 0.).unwrap();
    g.mechs[j].ai.still = true;
    steps(&mut g, &input(), 30);
    let y0 = g.mechs[j].y;
    stompy_sim::dig::crater(&mut g, v3(80., y0, 80.), 7.);
    let mut low: f32 = y0;
    for _ in 0..120 {
        update(&mut g, &input(), DT);
        low = low.min(g.mechs[j].y);
    }
    assert!(low < y0 - 4., "it fell in: {y0} to {low}");
    let m = &g.mechs[j];
    assert!(!m.air, "and landed");
    assert!((m.y - g.ter.height(m.x, m.z)).abs() < 0.3);
    // On the old ground nothing digs.
    let mut old = flat_game(Ch::Kestrel, 10);
    let h = old.ter.height(5., 5.);
    stompy_sim::dig::crater(&mut old, v3(5., h, 5.), 7.);
    assert_eq!(old.ter.height(5., 5.), h);
}

pub(crate) fn bites(g: &Game) -> Vec<stompy_sim::ground::Bite> {
    g.events
        .iter()
        .filter_map(|e| match e {
            Event::Sfx {
                sfx: Sfx::Bite(b), ..
            } => Some(*b),
            _ => None,
        })
        .collect()
}

#[test]
fn a_crater_sounds_and_feels_like_what_it_bit() {
    use stompy_sim::ground::Bite;
    let mut g = grid_game(10);
    g.events.clear();
    let (x, z) = (g.p().x + 30., g.p().z);
    let top = g.ter.height(x, z);
    stompy_sim::dig::crater(&mut g, v3(x, top, z), 4.);
    assert_eq!(bites(&g), vec![Bite::Loose], "the desert's sand hisses");
    assert!(g.shake > 0., "felt from 30 m");
    // Deep down it's rock (or a seam in it).
    g.events.clear();
    stompy_sim::dig::crater(&mut g, v3(x, top - 36., z), 4.);
    assert!(matches!(bites(&g)[..], [Bite::Rock | Bite::Ore]));
    // Far off, heard but not felt.
    let mut g = grid_game(10);
    g.shake = 0.;
    let (fx, fz) = (g.p().x + 400., g.p().z);
    let ftop = g.ter.height(fx, fz);
    stompy_sim::dig::crater(&mut g, v3(fx, ftop, fz), 4.);
    assert_eq!(bites(&g).len(), 1);
    assert_eq!(g.shake, 0.);
}

#[test]
fn each_place_digs_its_own_layers() {
    use stompy_sim::ground::{Bite, Mat};
    for (place, top, under) in [
        (Biome::Ice, Mat::Snow, Mat::Ice),
        (Biome::Volcanic, Mat::Ash, Mat::Basalt),
        (Biome::Forest, Mat::Earth, Mat::Earth),
    ] {
        let mut g = Game::new(4);
        g.grid_ground = true;
        start_free_play(
            &mut g,
            place,
            TimeOfDay::Day,
            Weather::Clear,
            0,
            4,
            Ch::Kestrel,
            Diff::Normal,
            false,
        );
        let (x, z) = (g.p().x + 30., g.p().z);
        let h = g.ter.height(x, z);
        assert_eq!(g.ter.material(v3(x, h - 0.6, z)), top, "{place:?}");
        assert_eq!(g.ter.material(v3(x, h - 4.5, z)), under, "{place:?}");
        g.events.clear();
        stompy_sim::dig::crater(&mut g, v3(x, h, z), 4.);
        let loose = top.loose();
        assert_eq!(bites(&g) == vec![Bite::Loose], loose, "{place:?}");
    }
}

#[test]
fn sand_slumps_into_a_crater_and_feet_on_it_follow_it_down() {
    // On the fine ground (the game's own), where the sand is a cell or two deep.
    let mut g = Game::new(10);
    (g.grid_ground, g.grid_fine) = (true, true);
    start_free_play(
        &mut g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        10,
        Ch::Kestrel,
        Diff::Normal,
        false,
    );
    let j = new_mech(&mut g, Ch::Kestrel, 1, 80., 80., 0.).unwrap();
    g.mechs[j].ai.still = true;
    steps(&mut g, &input(), 30);
    // A crater beside it, its rim under the mech's feet.
    let (mx, mz) = (g.mechs[j].x, g.mechs[j].z);
    let at = v3(mx + 6.5, g.ter.height(mx + 6.5, mz), mz);
    stompy_sim::dig::crater(&mut g, at, 5.);
    let grid = |g: &Game| g.ter.grid.as_deref().unwrap().settling();
    assert!(grid(&g) > 0, "the sand starts to slide");
    g.events.clear();
    for _ in 0..240 {
        update(&mut g, &input(), DT);
        for f in g.mechs[j].feet.iter().filter(|f| !f.lifted) {
            let h = g.ter.height(f.pos.x, f.pos.z);
            assert!(
                (f.pos.y - h).abs() < 0.05,
                "a planted foot on the ground: {} {h}",
                f.pos.y
            );
        }
    }
    assert!(sfx_count(&g, "settle") > 0, "it hissed");
    assert_eq!(grid(&g), 0, "and settled");
}

// --- the ground as one smooth field (docs/specs/11-digger-engine.md) ----------------------------

/// The diggable ground at 2 m, as played (`grid_game`'s is 4 m).
fn fine_game(seed: u32) -> Game {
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
    g
}

#[test]
fn the_field_agrees_with_what_is_solid() {
    let mut g = fine_game(3);
    let p = g.p().pos();
    g.ter.dig(p + v3(10., -2., 0.), p + v3(30., -6., 0.), 3.);
    let (mut checked, mut wrong) = (0, 0);
    for i in 0..40 {
        for j in 0..20 {
            for k in 0..10 {
                let q = p + v3(i as f32 - 5., j as f32 * 0.5 - 8., k as f32 * 0.7 - 3.);
                let (dist, n) = g.ter.field(q);
                assert!((n.len() - 1.).abs() < 1e-3);
                if dist.abs() < 0.3 {
                    continue; // right at the surface: either
                }
                checked += 1;
                if (dist < 0.) != g.ter.solid(q) {
                    wrong += 1;
                }
            }
        }
    }
    assert!(
        checked > 3000 && wrong == 0,
        "{wrong} of {checked} on the wrong side"
    );
}

#[test]
fn a_ball_meets_the_ground_smoothly_round_a_tunnel_and_over_a_lip() {
    const BALL: f32 = 2.2;
    let mut g = fine_game(3);
    let p = g.p().pos();
    let top = g.ter.height(p.x, p.z);
    // A straight tunnel 3 m round, 10 m down. A 2.2 m ball 0.9 m off its middle, all round:
    // 0.1 m into the wall, pushed back toward the middle, the normal turning smoothly.
    let (a, b) = (v3(p.x, top - 10., p.z - 20.), v3(p.x, top - 10., p.z + 20.));
    g.ter.dig(a, b, 3.);
    let mid = (a + b) * 0.5;
    let mut last: Option<V3> = None;
    let mut worst: f32 = 0.;
    for k in 0..=72 {
        let t = k as f32 / 72. * TAU;
        let out = v3(t.sin(), t.cos(), 0.);
        let (gap, n) = g
            .ter
            .nearest(mid + out * 0.9, BALL, 0.5)
            .expect("touching the wall");
        assert!(gap < 0.15 && gap > -0.45, "{gap} m at {k}");
        assert!(
            n.dot(out * -1.) > 0.85,
            "pushed back toward the middle at {k}: {n:?}"
        );
        if let Some(l) = last {
            worst = worst.max(l.dot(n).clamp(-1., 1.).acos());
        }
        last = Some(n);
    }
    assert!(
        worst < 0.35,
        "the normal jumps {worst} rad in 5 degrees round the bore"
    );
    // A pit 6 m round: a ball resting on the ground, moved a quarter metre at a time out over
    // its lip: the normal never jumps.
    let c = v3(p.x + 40., g.ter.height(p.x + 40., p.z), p.z);
    g.ter.dig(c + v3(0., 2., 0.), c - v3(0., 6., 0.), 6.);
    let (mut last, mut worst) = (None::<V3>, 0f32);
    for k in 0..60 {
        let x = c.x - 14. + k as f32 * 0.25;
        // Down until it just touches.
        let mut q = v3(x, c.y + 6., c.z);
        while g.ter.nearest(q, BALL, 0.).is_none() && q.y > c.y - 12. {
            q.y -= 0.05;
        }
        let Some((_, n)) = g.ter.nearest(q, BALL, 0.) else {
            continue;
        };
        if let Some(l) = last {
            worst = worst.max(l.dot(n).clamp(-1., 1.).acos());
        }
        last = Some(n);
    }
    assert!(
        worst < 0.5,
        "the normal jumps {worst} rad in a quarter metre over the lip"
    );
}
