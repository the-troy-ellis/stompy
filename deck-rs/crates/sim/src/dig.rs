//! Craters (docs/specs/09-ground.md, part 2). Only big weapons and diggers dig (the owner,
//! docs/specs/04-big-battles.md); everything else scorches. On the old height map nothing digs.
use crate::data::*;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::game::*;
use crate::ground::{Bite, Mat};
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
/// How often loose ground settles: every this many frames (fifteen times a second).
pub const SETTLE_EVERY: u64 = 4;

/// What a bite at `at`, `r` across, takes: the material most of it is made of, and whether it
/// cuts an ore seam. Sampled before it is dug.
fn bitten(g: &Game, at: V3, r: f32) -> Option<(Mat, bool)> {
    let mut count = [0u16; 12];
    let mut ore = false;
    for k in 0..19 {
        // The middle, then two rings round it, the lower one deeper.
        let (ring, a) = (k.min(1) + (k > 9) as usize, k as f32 * 2.4);
        let rr = r * [0., 0.5, 0.8][ring];
        let p = at + v3(a.cos() * rr, -r * [0.3, 0.2, 0.55][ring], a.sin() * rr);
        let m = g.ter.material(p);
        if m != Mat::Air {
            ore |= m == Mat::Ore;
            count[m as usize] += 1;
        }
    }
    let (best, n) = count
        .iter()
        .enumerate()
        .skip(1)
        .max_by_key(|(_, n)| **n)
        .map(|(i, n)| (Mat::from_u8(i as u8), *n))?;
    (n > 0).then_some((best, ore))
}
/// A material's clods: its colour lit by the time of day, how many a metre of bite, how big.
pub(crate) fn clod(g: &Game, m: Mat) -> ([f32; 3], f32, [f32; 2]) {
    let p = &PALS[g.biome.i()];
    let c = crate::ground::tint(m, p.mid, p.rock, p.mid, 0);
    let col = [0, 1, 2].map(|k| c[k] * 0.85 * g.pal.shade[k]);
    let (n, size) = match m.bite() {
        Bite::Loose => (5., [0.25, 0.6]), // a spray
        Bite::Earth => (3., [0.5, 1.2]),  // clods
        Bite::Rock | Bite::Ore | Bite::Bedrock => (2., [0.6, 1.5]), // chips and slabs
        Bite::Scrap => (2.5, [0.4, 1.1]),
    };
    (col, n, size)
}
/// Its feel row.
pub fn bite_feel(b: Bite) -> Feel {
    match b {
        Bite::Loose => Feel::BiteSand,
        Bite::Earth => Feel::BiteEarth,
        Bite::Rock => Feel::BiteRock,
        Bite::Ore => Feel::BiteOre,
        Bite::Bedrock => Feel::BiteBedrock,
        Bite::Scrap => Feel::BiteScrap,
    }
}
/// How strongly something in the ground at `at` is felt where you stand.
fn felt_at(g: &Game, at: V3) -> f32 {
    clamp(1. - (at - crate::digger::here(g)).len() / 150., 0., 1.)
}

/// Digs a crater of radius `r` at `at` (a blast in the air bites what it reaches), throws clods
/// of the ground it took and lets ground cut free fall; feet over the hole drop onto what's left
/// (straight down: feet never slide), and the mechs over it fall in by themselves. It sounds and
/// feels like what it bit, and cutting an ore seam chimes.
pub fn crater(g: &mut Game, at: V3, r: f32) {
    crater_by(g, at, r, false)
}
/// A crater; `trips` for the digger's own digs: a demigod whose feet drop when the ground under
/// it gives way goes down (`digger::trip`). A big weapon's crater only drops it in.
pub fn crater_by(g: &mut Game, at: V3, r: f32, trips: bool) {
    let took = bitten(g, at, r);
    let (n, pieces) = g.ter.dig(at, at, r);
    if n == 0 {
        return;
    }
    let (mat, ore) = took.unwrap_or((Mat::Earth, false));
    if ore && g.digger.is_some() {
        // Ore cut open: a face the tiny robots can mine, on the pit's floor.
        let floor = g.ter.height(at.x, at.z);
        crate::crowd::reveal(g, v3(at.x, floor, at.z));
    }
    let bite = if ore { Bite::Ore } else { mat.bite() };
    g.sfx(Sfx::Bite(bite), Some(at));
    let k = felt_at(g, at);
    feel(g, bite_feel(bite), None, k, 0., None, Some(at));
    let (col, per, size) = clod(g, mat);
    let clods = (r * per) as usize;
    for _ in 0..clods {
        let rr = &mut g.rng;
        let a = rr.range(0., TAU);
        let (p, v, life, s) = (
            at + v3(a.cos() * r * 0.5, 0.5, a.sin() * r * 0.5),
            v3(
                a.cos() * rr.range(3., 9.),
                rr.range(6., 16.),
                a.sin() * rr.range(3., 9.),
            ),
            rr.range(1.2, 2.2),
            rr.range(size[0], size[1]),
        );
        particle(g, p, v, life, s, col, PKind::Debris, 22.);
    }
    if ore {
        // The reveal: sparks in the ore's own colour thrown up with the clods.
        let c = clod(g, Mat::Ore).0;
        let bright = [0, 1, 2].map(|k| (c[k] * 1.6 + 0.25).min(1.));
        for _ in 0..(r * 2.) as usize {
            let rr = &mut g.rng;
            let a = rr.range(0., TAU);
            let v = v3(
                a.cos() * rr.range(2., 6.),
                rr.range(8., 14.),
                a.sin() * rr.range(2., 6.),
            );
            let life = rr.range(0.6, 1.1);
            particle(g, at, v, life, 0.35, bright, PKind::Spark, 14.);
        }
    }
    let fell = dust_col(g, 0.7);
    for (p, s) in &pieces {
        let rr = &mut g.rng;
        let (v, life) = (
            v3(rr.range(-2., 2.), rr.range(-1., 2.), rr.range(-2., 2.)),
            rr.range(1.5, 2.5),
        );
        particle(g, *p, v, life, s * 0.6, fell, PKind::Debris, 22.);
    }
    if !pieces.is_empty() {
        g.sfx(Sfx::Collapse, Some(at));
        feel(g, Feel::Collapse, None, 0.6 * k, 0., None, Some(at));
    }
    replant(g, at, r + 2., trips);
}
/// Feet over ground that moved go straight onto it again, down or up (feet never slide). With
/// `trips`, a demigod whose planted feet dropped `digger::TRIP` or more goes down.
pub fn replant(g: &mut Game, at: V3, reach: f32, trips: bool) {
    // A burn on ground that was dug away or slid goes with it (bug 4: one laid by a blast was
    // left floating over the crater dug under it).
    let ter = &g.ter;
    g.scorch.retain(|s| {
        hypot2(s.x - at.x, s.z - at.z) > reach + s.r || (ter.height(s.x, s.z) - s.y).abs() < 0.3
    });
    g.scorch_at = g.scorch_at.min(g.scorch.len().saturating_sub(1));
    let mut fell = vec![];
    let Game { ter, mechs, .. } = g;
    for (id, m) in mechs.iter_mut().enumerate() {
        let mut drop: f32 = 0.;
        for f in m.feet.iter_mut().take(m.geo.n_legs) {
            if !f.lifted && hypot2(f.pos.x - at.x, f.pos.z - at.z) < reach {
                let h = ter.height(f.pos.x, f.pos.z);
                drop = drop.max(f.pos.y - h);
                f.pos.y = h;
            }
        }
        if trips && drop >= crate::digger::TRIP {
            fell.push(id);
        }
    }
    for id in fell {
        crate::digger::trip(g, id, at);
    }
}
/// Loose ground settling after digs, a few times a second: a soft hiss as it starts to slide, a
/// little dust where it slides, and feet on it follow it down.
pub fn settle(g: &mut Game) {
    if !g.frame.is_multiple_of(SETTLE_EVERY) {
        return;
    }
    for s in g.ter.settle() {
        let (lo, hi, moved) = (s.lo, s.hi, s.moved);
        let mid = (lo + hi) * 0.5;
        let reach = (hi.x - lo.x).max(hi.z - lo.z) * 0.5;
        replant(g, mid, reach, true);
        if s.first {
            g.sfx(Sfx::Settle, Some(mid));
            let k = felt_at(g, mid) * (moved as f32 / 40.).min(1.);
            feel(g, Feel::Settle, None, k, 0., None, Some(mid));
        }
        let col = dust_col(g, 0.8);
        for _ in 0..(moved / 6).min(6) {
            let rr = &mut g.rng;
            let p = v3(rr.range(lo.x, hi.x), 0., rr.range(lo.z, hi.z));
            let p = v3(p.x, g.ter.height(p.x, p.z) + 0.3, p.z);
            let v = v3(0., g.rng.range(0.5, 1.5), 0.);
            let life = g.rng.range(0.8, 1.4);
            particle(g, p, v, life, 1.2, col, PKind::Dust, -0.5);
        }
    }
}
