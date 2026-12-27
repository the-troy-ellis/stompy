//! Lasers are charged and fired (docs/specs/18-lasers.md): hold to charge, let
//! go for one lance, harder the longer it charged; where it hits glows and
//! cools. TOASTER is still held: a cone of fire whose damage climbs while it
//! stays on, the ramp living in the target (its armour melts), shared by every
//! beam on it, and cooling whenever nothing is on it.
use crate::combat::damage;
use crate::data::*;
use crate::effects::particle;
use crate::feel::feel;
use crate::game::*;
use crate::geom::{gun_at, muzzle_of, ray_hit, torso_frame};
use crate::math::*;

/// Seconds of beam to melt armour fully; the damage multiplier at full melt; melt-seconds lost per second off the beam.
pub const MELT_T: f32 = 3.;
pub const MELT_MAX: f32 = 3.5;
pub const MELT_COOL: f32 = 1.5;
pub fn melt_mult(t: f32) -> f32 {
    let u = (t / MELT_T).min(1.);
    1. + (MELT_MAX - 1.) * (u * u * (3. - 2. * u))
}
pub fn melt_frac(m: &Mech) -> f32 {
    (m.melt / MELT_T).min(1.)
}
pub fn beam_mult(g: &Game, m: &Mech) -> f32 {
    m.beam_mech.map_or(1., |t| melt_mult(g.mechs[t].melt))
}
/// A lance is drawn this long, thinning to nothing; a hot spot glows this long; the least charge
/// that fires (s); a second charged is worth `dps` times this (the old melt's average over its
/// three seconds); the most hot spots a mech shows.
pub const LANCE_LIFE: f32 = 0.16;
/// The burst at the muzzle as it goes (s).
const BURST: f32 = 0.07;
pub const HOT_T: f32 = 2.;
pub const MIN_CHARGE: f32 = 0.15;
pub const LANCE_K: f32 = 2.25;
pub const HOT_MAX: usize = 4;
/// What a lance deals, charged for `held` seconds.
pub fn lance_damage(def: &WeaponDef, held: f32) -> f32 {
    def.dps * held.min(def.charge) * LANCE_K
}
fn is_laser(w: &Weapon) -> bool {
    w.def.kind == WKind::Beam && w.def.charge > 0. && !w.dead
}
/// How full its lasers are, 0 to 1 (by the slowest to charge).
pub fn charge_frac(m: &Mech) -> f32 {
    charge_was(m, m.charge)
}
/// The same, charged for `t` seconds.
fn charge_was(m: &Mech, t: f32) -> f32 {
    let full =
        m.w.iter()
            .filter(|w| is_laser(w))
            .fold(0f32, |f, w| f.max(w.def.charge));
    if full > 0. {
        (t / full).min(1.)
    } else {
        0.
    }
}
fn whiten(c: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(c[0], 1., t), lerp(c[1], 1., t), lerp(c[2], 1., t)]
}
/// The torso's origin and heading: hot spots ride on it.
fn torso_at(m: &Mech) -> (V3, f32) {
    (torso_frame(m).apply(V3::ZERO), m.yaw + m.twist)
}
/// One frame of a mech's lasers: charging while `hold`, firing when let go (docs/specs/18-lasers.md).
/// Shut down, knocked down or dead, the charge is lost.
pub fn laser_tick(g: &mut Game, id: MechId, dt: f32, hold: bool, aim: V3) {
    let m = &g.mechs[id];
    let lasers: Vec<usize> = (0..m.w.len()).filter(|&i| is_laser(&m.w[i])).collect();
    if lasers.is_empty() || m.shutdown || !m.alive || m.down.is_some() {
        g.mechs[id].charge = 0.;
        return;
    }
    if hold {
        let (was, now) = (m.charge, m.charge + dt);
        let mut heat = 0.;
        for &wi in &lasers {
            let def = m.w[wi].def;
            heat += def.hps * (now.min(def.charge) - was.min(def.charge)).max(0.);
        }
        let m = &mut g.mechs[id];
        (m.charge, m.heat) = (now, m.heat + heat);
        let k = charge_frac(m);
        // The glow at each muzzle, whiter as it fills, flickering when full.
        let full = k >= 1.;
        if full && charge_was(m, was) < 1. && id == g.player && !g.away() {
            g.sfx(Sfx::Full, None);
        }
        let flick = if full {
            0.75 + 0.5 * (g.time * 41.).sin().abs()
        } else {
            1.
        };
        let s = g.mechs[id].ch.scale;
        for &wi in &lasers {
            let m = &g.mechs[id];
            let (w, p) = (m.w[wi], muzzle_of(m, &m.w[wi]));
            let kw = (now / w.def.charge).min(1.);
            g.glows.push(Glow {
                p,
                r: (0.4 + 0.4 * kw) * s * flick,
                col: whiten(w.def.col, 0.8 * kw * kw * kw),
                muzzle: true,
                fill: kw,
            });
        }
        let m = &mut g.mechs[id];
        m.charge_grain -= dt;
        if m.charge_grain <= 0. && !full {
            m.charge_grain = 0.1;
            if id == g.player {
                feel(g, Feel::Charge, Some(id), 0.3 + 0.7 * k, 0., None, None);
            }
        }
        return;
    }
    let held = m.charge;
    if held <= 0. {
        return;
    }
    (g.mechs[id].charge, g.mechs[id].charge_grain) = (0., 0.);
    let mz0 = muzzle_of(&g.mechs[id], &g.mechs[id].w[lasers[0]]);
    let at = if id == g.player { None } else { Some(mz0) };
    if held < MIN_CHARGE {
        g.sfx(Sfx::Fizzle, at);
        return;
    }
    let mut small = true;
    let mut kmax = 0f32;
    let mut back = V3::ZERO;
    for wi in lasers {
        let m = &g.mechs[id];
        let w = m.w[wi];
        let def = w.def;
        small &= def.tons < 5.;
        let k = (held / def.charge).min(1.);
        kmax = kmax.max(k);
        // (drawn from its muzzle, wherever it's traced from)
        let (mz, from) = (muzzle_of(m, &w), gun_at(g, id, &w, aim));
        let dir = (aim - from).norm();
        back = dir * -1.;
        let hit = ray_hit(g, from, dir, def.range, Some(id));
        let end = hit.map_or(from + dir * def.range, |h| h.point);
        g.lances.push(Lance {
            a: mz,
            b: end,
            col: def.col,
            w: def.w * (1.4 + 3.8 * k),
            t: 0.,
            stutter: def.stutter,
            k,
        });
        if id == g.player {
            g.stats.shots += 1.;
        }
        let Some(h) = hit else { continue };
        let Some(t) = h.mech else {
            if let Some(what) = h.built {
                crate::bite::strike(g, what, end, dir, lance_damage(def, held), false, id);
            }
            burst(g, end, k, def.col);
            // The ground: clods thrown up.
            let dust = crate::effects::dust_col(g, 0.8);
            for _ in 0..(6. * k) as usize {
                let r = &mut g.rng;
                let v = v3(r.range(-5., 5.), r.range(6., 13.), r.range(-5., 5.));
                let size = r.range(0.25, 0.6);
                particle(g, end, v, 0.9, size, dust, PKind::Debris, 22.);
            }
            continue;
        };
        burst(g, end, k, def.col);
        damage(g, t, end, lance_damage(def, held), Some(id), false, false);
        // The spot glows where it hit, riding on the armour.
        let tm = &mut g.mechs[t];
        let (o, ang) = torso_at(tm);
        let spot = HotSpot {
            at: M4::ry(-ang).apply(end - o),
            t: 0.,
            k,
        };
        if tm.hot.len() >= HOT_MAX {
            tm.hot.remove(0);
        }
        tm.hot.push(spot);
    }
    g.sfx(Sfx::Laser { small }, at);
    g.mechs[id].lanced = (g.frame, kmax);
    // It rocks whoever fires it; the camera only when that's you.
    let size = if small { 0.6 } else { 1. };
    let k = (0.25 + 0.75 * kmax) * size;
    feel(g, Feel::Lance, Some(id), k, 0., Some([back.x, back.z]), at);
}
/// Where a lance lands, by its charge: bits of it thrown off every way, white-hot and its colour.
fn burst(g: &mut Game, p: V3, k: f32, col: [f32; 3]) {
    for i in 0..4 + (12. * k) as usize {
        let r = &mut g.rng;
        let v = v3(r.range(-9., 9.), r.range(-1., 12.), r.range(-9., 9.)) * (0.6 + 0.8 * k);
        let (life, size) = (r.range(0.2, 0.5), r.range(0.25, 0.5) * (0.7 + 0.6 * k));
        let col = whiten(col, if i % 2 == 0 { 0.8 } else { 0.15 });
        particle(g, p, v, life, size, col, PKind::Spark, 16.);
    }
}
/// Lances thin away, and hot spots cool: white, then orange, then dull red.
pub fn laser_glows(g: &mut Game, dt: f32) {
    let time = g.time;
    g.lances.retain_mut(|l| {
        l.t += dt;
        l.t < LANCE_LIFE
    });
    for l in &g.lances {
        let stut = if l.stutter > 0. && (time * TAU * l.stutter).sin() < 0. {
            0.35
        } else {
            1.
        };
        // White and fat as it goes, then its own colour as it thins.
        let u = l.t / LANCE_LIFE;
        g.cbeams.push(CBeam {
            a: l.a,
            b: l.b,
            col: whiten(l.col, 1. - 0.85 * (u * 1.6).min(1.)),
            w: l.w * (1. - u * u) * stut,
        });
        if l.t < BURST {
            g.glows.push(Glow {
                p: l.a,
                r: (0.5 + 1.3 * l.k) * (1. - 0.6 * l.t / BURST),
                col: whiten(l.col, 0.85),
                muzzle: true,
                fill: 0.,
            });
        }
    }
    for i in 0..g.mechs.len() {
        if g.mechs[i].hot.is_empty() {
            continue;
        }
        let m = &mut g.mechs[i];
        m.hot.retain_mut(|h| {
            h.t += dt;
            h.t < HOT_T
        });
        if !m.alive {
            m.hot.clear();
        }
        let m = &g.mechs[i];
        let (o, ang) = torso_at(m);
        let r = M4::ry(ang);
        for h in &m.hot {
            g.glows.push(Glow {
                p: o + r.apply(h.at),
                r: (0.3 + 0.45 * h.k) * (1. - 0.4 * h.t / HOT_T),
                col: hot_col(h.t / HOT_T),
                muzzle: false,
                fill: 0.,
            });
        }
    }
}
/// A hot spot's colour as it cools, 0 to 1: white, orange, dull red.
pub fn hot_col(u: f32) -> [f32; 3] {
    let (white, orange, red) = ([1., 0.97, 0.85], [1., 0.55, 0.15], [0.45, 0.07, 0.04]);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| {
        [
            lerp(a[0], b[0], t),
            lerp(a[1], b[1], t),
            lerp(a[2], b[2], t),
        ]
    };
    if u < 0.2 {
        mix(white, orange, u / 0.2)
    } else {
        mix(orange, red, ((u - 0.2) / 0.8).min(1.))
    }
}
/// A flamer draws no line: a cone of fire puffs from the muzzle.
fn flame_cone(g: &mut Game, a: V3, b: V3, def: &WeaponDef) {
    let (d, life) = (b - a, 0.22);
    for _ in 0..3 {
        let r = &mut g.rng;
        let v = d * (r.range(0.75, 1.05) / life)
            + v3(r.range(-9., 9.), r.range(-3., 7.), r.range(-9., 9.));
        let t = r.next();
        let col = [
            lerp(def.col[0], 1., t),
            lerp(def.col[1], 0.9, t),
            lerp(def.col[2], 0.4, t),
        ];
        let (p, size) = (a + d * r.range(0., 0.15), r.range(0.45, 0.8));
        particle(g, p, v, life, size, col, PKind::Flame, 0.);
    }
}
/// One frame of a mech's held beams (TOASTER) firing at `aim`.
pub fn beam_tick(g: &mut Game, id: MechId, dt: f32, aim: V3) {
    let m = &g.mechs[id];
    let lasers: Vec<usize> = (0..m.w.len())
        .filter(|&i| m.w[i].def.kind == WKind::Beam && m.w[i].def.charge == 0. && !m.w[i].dead)
        .collect();
    if lasers.is_empty() || m.shutdown || !m.alive {
        let m = &mut g.mechs[id];
        m.beaming = false;
        m.beam_mech = None;
        return;
    }
    if !m.beaming {
        let mz = muzzle_of(m, &m.w[lasers[0]]);
        g.sfx(Sfx::Toaster, if id == g.player { None } else { Some(mz) });
    }
    let m = &mut g.mechs[id];
    m.beaming = true;
    m.beam_mech = None;
    for wi in lasers {
        let m = &g.mechs[id];
        let w = m.w[wi];
        let def = w.def;
        let mz = muzzle_of(m, &w);
        let dir = (aim - mz).norm();
        let hit = ray_hit(g, mz, dir, def.range, Some(id));
        let end = hit.map_or(mz + dir * def.range, |h| h.point);
        let t = hit.and_then(|h| h.mech);
        let mult = t.map_or(1., |t| melt_mult(g.mechs[t].melt));
        flame_cone(g, mz, end, def);
        g.mechs[id].heat += def.hps * dt;
        if id == g.player {
            g.stats.shots += dt * 4.; // accuracy counts beam time in quarter-seconds
        }
        if hit.is_none() {
            continue;
        }
        if g.rng.chance(dt * 25.) {
            let r = &mut g.rng;
            let v = v3(r.range(-3., 3.), r.range(1., 5.), r.range(-3., 3.));
            particle(g, end, v, 0.25, 0.3 + 0.1 * mult, def.col, PKind::Fire, 0.);
        }
        if let Some(what) = hit.and_then(|h| h.built) {
            crate::bite::strike(g, what, end, dir, def.dps * dt, true, id);
        }
        let Some(t) = t else { continue };
        g.mechs[id].beam_mech = Some(t);
        damage(g, t, end, def.dps * mult * dt, Some(id), true, false);
        if def.target_heat > 0. {
            g.mechs[t].heat += def.target_heat * dt; // TOASTER pours heat in
        }
        if id == g.player {
            g.stats.hits += dt * 4.;
        }
        // The melt rises once per frame however many beams are on it, at the fastest rate among them.
        let rate = if def.melt_rate > 0. {
            def.melt_rate
        } else {
            1.
        };
        let (frame, time) = (g.frame, g.time);
        let tm = &mut g.mechs[t];
        if tm.melt_frame != frame {
            tm.melt_frame = frame;
            tm.melt_rate = rate;
            tm.melt = (tm.melt + dt * rate).min(MELT_T);
        } else if rate > tm.melt_rate {
            tm.melt = (tm.melt + dt * (rate - tm.melt_rate)).min(MELT_T);
            tm.melt_rate = rate;
        }
        tm.melt_at = time;
    }
}
/// Armour cools whenever no beam touched it this frame.
pub fn cool_armour(g: &mut Game, dt: f32) {
    let t = g.time;
    for m in &mut g.mechs {
        if m.melt > 0. && m.melt_at != t {
            m.melt = (m.melt - MELT_COOL * dt).max(0.);
        }
    }
}
