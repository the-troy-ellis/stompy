//! Lasers, charged and fired (docs/specs/18-lasers.md).
use super::*;
use stompy_sim::beams::{lance_damage, LANCE_LIFE, MIN_CHARGE};

/// A KESTREL (two BIG ZAPPERs) facing a still WARDEN 60 m ahead.
fn range() -> (Game, MechId) {
    let mut g = flat_game(Ch::Kestrel, 7);
    let e = foe(&mut g, Ch::Warden, 0., 60., PI);
    steps(&mut g, &input(), 2);
    (g, e)
}
fn hold(g: &mut Game, frames: usize) {
    let i = Input {
        energy: true,
        ..input()
    };
    steps(g, &i, frames);
}

/// Holding charges: no lance, no damage; heat comes in while it charges and stops when full.
#[test]
fn holding_charges_without_a_beam() {
    let (mut g, e) = range();
    let hp0 = total_hp(&g.mechs[e]);
    g.pm().heat = 0.;
    hold(&mut g, 60);
    assert!(
        g.lances.is_empty() && g.cbeams.is_empty(),
        "no beam while charging"
    );
    assert_eq!(total_hp(&g.mechs[e]), hp0, "no damage while charging");
    assert!(g.p().heat > 10., "heat while charging: {}", g.p().heat);
    assert!(g.glows.len() >= 2, "a glow at each muzzle");
    hold(&mut g, 70);
    let full = g.p().heat;
    hold(&mut g, 60);
    assert!(
        g.p().heat < full,
        "a full charge held costs no more heat ({} then {})",
        full,
        g.p().heat
    );
}

/// Letting go fires one lance a laser, which thins away; the target takes the formula's damage,
/// glows where it was hit, and isn't shoved.
#[test]
fn letting_go_fires_one_lance() {
    let (mut g, e) = range();
    let hp0 = total_hp(&g.mechs[e]);
    let (x0, z0) = (g.mechs[e].x, g.mechs[e].z);
    hold(&mut g, 60);
    let held = g.p().charge;
    g.events.clear();
    steps(&mut g, &input(), 1);
    assert_eq!(g.lances.len(), 2, "one lance a laser");
    assert_eq!(sfx_count(&g, "laser"), 1, "one crack");
    let dealt = hp0 - total_hp(&g.mechs[e]);
    let want = 2. * lance_damage(weapon(Wpn::Laser), held);
    assert!((dealt - want).abs() < 0.01, "dealt {dealt}, want {want}");
    assert!(!g.mechs[e].hot.is_empty(), "it glows where it was hit");
    steps(&mut g, &input(), (LANCE_LIFE * 60.) as usize + 1);
    assert!(
        g.lances.is_empty() && g.cbeams.is_empty(),
        "the lance is gone"
    );
    let m = &g.mechs[e];
    assert!(hypot2(m.x - x0, m.z - z0) < 0.01, "no shove");
    assert!(g.glows.iter().any(|gl| !gl.muzzle), "the spot still glows");
    steps(&mut g, &input(), 130);
    assert!(g.mechs[e].hot.is_empty(), "and cools in 2 s");
}

/// A tap under the least charge fires nothing.
#[test]
fn a_tap_fires_nothing() {
    let (mut g, e) = range();
    let hp0 = total_hp(&g.mechs[e]);
    hold(&mut g, (MIN_CHARGE * 60.) as usize - 2);
    g.events.clear();
    steps(&mut g, &input(), 2);
    assert!(g.lances.is_empty(), "no lance");
    assert_eq!(total_hp(&g.mechs[e]), hp0, "no damage");
    assert_eq!(sfx_count(&g, "fizzle"), 1, "a fizzle");
}

/// Past a full charge, holding longer hits no harder.
#[test]
fn a_full_charge_is_the_most() {
    let shot = |frames| {
        let (mut g, e) = range();
        let hp0 = total_hp(&g.mechs[e]);
        hold(&mut g, frames);
        steps(&mut g, &input(), 1);
        hp0 - total_hp(&g.mechs[e])
    };
    let (half, full, long) = (shot(60), shot(121), shot(300));
    assert!(full > half * 1.8, "harder for longer: {half} then {full}");
    assert!(
        (long - full).abs() < 0.01,
        "no harder past full: {full} then {long}"
    );
}

/// The AI charges at a target in range and lets go, and lances hurt.
#[test]
fn the_ai_charges_and_fires() {
    let mut g = flat_game(Ch::Warden, 3);
    let e = new_mech(&mut g, Ch::Kestrel, 1, 0., 120., PI).unwrap();
    g.mechs[e].ai.aware = true;
    let hp0 = total_hp(g.p());
    let (mut charged, mut lances) = (false, 0);
    for _ in 0..60 * 12 {
        update(&mut g, &input(), DT);
        charged |= g.mechs[e].charge > 0.5;
        lances += g.lances.iter().filter(|l| l.t < DT * 1.5).count();
    }
    assert!(charged && lances > 0, "charged {charged}, lances {lances}");
    assert!(total_hp(g.p()) < hp0, "and they hit");
}

/// Lances don't melt armour; TOASTER still does.
#[test]
fn lasers_dont_melt() {
    let (mut g, e) = range();
    for _ in 0..4 {
        hold(&mut g, 100);
        steps(&mut g, &input(), 1);
    }
    assert_eq!(g.mechs[e].melt, 0.);
}
