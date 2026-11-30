//! Craters (docs/specs/09-ground.md, part 2). Only big weapons and diggers dig (the owner,
//! docs/specs/04-big-battles.md); everything else scorches. On the old height map nothing digs.
use crate::data::*;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// How big a crater each weapon digs, from the browser version's approved table, for the owner
/// to adjust: none for the rest.
pub fn dig_radius(w: Wpn) -> Option<f32> {
    match w {
        Wpn::Fusion => Some(6.),
        Wpn::Ppc => Some(4.),
        Wpn::Gauss => Some(3.5),
        _ => None,
    }
}
/// A mech's death blast digs by its size: 5 m for a mid-sized one, at most 7.
pub fn death_radius(scale: f32) -> f32 {
    (5. * scale).min(7.)
}
/// Digs a crater of radius `r` at `at` (a blast in the air bites what it reaches), throws clods
/// of the ground it took and lets ground cut free fall; feet over the hole drop onto what's left
/// (straight down: feet never slide), and the mechs over it fall in by themselves.
pub fn crater(g: &mut Game, at: V3, r: f32) {
    let (n, pieces) = g.ter.dig(at, at, r);
    if n == 0 {
        return;
    }
    let col = dust_col(g, 0.7);
    let clods = (r * 3.) as usize;
    for _ in 0..clods {
        let rr = &mut g.rng;
        let a = rr.range(0., TAU);
        let (p, v, life, size) = (
            at + v3(a.cos() * r * 0.5, 0.5, a.sin() * r * 0.5),
            v3(
                a.cos() * rr.range(3., 9.),
                rr.range(6., 16.),
                a.sin() * rr.range(3., 9.),
            ),
            rr.range(1.2, 2.2),
            rr.range(0.5, 1.2),
        );
        particle(g, p, v, life, size, col, PKind::Debris, 22.);
    }
    for (p, s) in &pieces {
        let rr = &mut g.rng;
        let (v, life) = (
            v3(rr.range(-2., 2.), rr.range(-1., 2.), rr.range(-2., 2.)),
            rr.range(1.5, 2.5),
        );
        particle(g, *p, v, life, s * 0.6, col, PKind::Debris, 22.);
    }
    if !pieces.is_empty() {
        feel(g, Feel::Land, None, 0.6, 0., None, Some(at));
    }
    // Feet over the hole drop onto what's left.
    let Game { ter, mechs, .. } = g;
    for m in mechs.iter_mut() {
        for f in m.feet.iter_mut().take(m.geo.n_legs) {
            if hypot2(f.pos.x - at.x, f.pos.z - at.z) < r + 2. {
                let h = ter.height(f.pos.x, f.pos.z);
                if f.pos.y > h + 0.05 {
                    f.pos.y = h;
                }
            }
        }
    }
}
