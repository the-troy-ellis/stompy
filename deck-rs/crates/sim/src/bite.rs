//! Weapons against buildings (docs/specs/17-breaking-buildings.md, part 2, "Plate and frame"). The
//! owner, 2026-12-09: "every weapon", "satisfying like the ground but makes sense for buildings
//! being destroyed"; 2026-12-24, fire "stays put" and costs the storey it burns.
//!
//! - **What a ray meets** (`ray`): a storey's box (the storey you see), the temple, a shack, a
//!   panel of the wall, a furnace. Every shot and beam, and every look the AI takes, goes through
//!   it (`geom::ray_hit`, `geom::blocked`). A plate that's out lets it into the room, and out of
//!   the other side if that plate's out too.
//! - **What a blow does** (`strike`): on a home it's spent on the plate it lands on, then the ones
//!   beside it: pushed in, then knocked out (`PLATE_HP`). The storey loses as much, and gives way
//!   with none left or `GONE` plates out. The temple and the wall only lose hit points.
//! - A plate knocked out flies off, sets its storey burning, and drops who was in the room
//!   (`crowd::tumble`). Burning costs the storey a little a second (`burn`).
use crate::data::*;
use crate::effects::particle;
use crate::feel::feel;
use crate::game::*;
use crate::homes::{self, Storey, PANELS};
use crate::math::*;
use crate::print::{Kind, HOME_W};
use crate::sprawl;
use crate::wreck::{self, near, BURN};

/// What a plate takes before it's knocked out, and before it's pushed in. Balance-relevant:
/// starting values, as all of these.
pub const PLATE_HP: f32 = 4.;
pub const DENT_HP: f32 = 1.;
/// This many of a storey's twelve plates out and it gives way.
pub const GONE: u32 = 7;
/// A burning storey loses this much a second.
pub const BURN_DPS: f32 = 0.4;
/// A fist does this many times as much to a building as to armour.
pub const PUNCH_K: f32 = 2.5;
/// The fusion pulse's blast, where it lands: this much, out to this far.
pub const PULSE_DMG: f32 = 60.;
pub const PULSE_R: f32 = 14.;

/// What of a city a ray or a blow met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Struck {
    /// City `c`'s building `b`: storey `k` from the ground, plate `p`.
    Storey {
        c: usize,
        b: usize,
        k: usize,
        p: usize,
    },
    Temple {
        c: usize,
        b: usize,
    },
    Shack {
        c: usize,
        s: usize,
    },
    /// A panel of the wall (`sprawl::panels`).
    Wall {
        c: usize,
        n: usize,
    },
    /// Something nothing hurts: a furnace, a gate's tower.
    Solid,
}

/// Where a ray goes into and out of a box from `lo` to `hi`: how far along, and across which
/// axis (0 x, 1 y, 2 z). In before 0 if it starts inside.
fn slab(o: V3, d: V3, lo: V3, hi: V3) -> Option<((f32, usize), (f32, usize))> {
    let mut a = (f32::NEG_INFINITY, 0);
    let mut b = (f32::INFINITY, 0);
    for (i, (o, d, lo, hi)) in [
        (o.x, d.x, lo.x, hi.x),
        (o.y, d.y, lo.y, hi.y),
        (o.z, d.z, lo.z, hi.z),
    ]
    .into_iter()
    .enumerate()
    {
        if d.abs() < 1e-7 {
            if o < lo || o > hi {
                return None;
            }
            continue;
        }
        let (t0, t1) = ((lo - o) / d, (hi - o) / d);
        let (t0, t1) = (t0.min(t1), t0.max(t1));
        if t0 > a.0 {
            a = (t0, i);
        }
        if t1 < b.0 {
            b = (t1, i);
        }
    }
    (a.0 <= b.0 && b.0 >= 0.).then_some((a, b))
}
/// The first thing solid along a ray in a box, if it isn't open (`solid`): the way in, or, inside
/// or through a hole, the way out.
fn first(o: V3, d: V3, lo: V3, hi: V3, max: f32, solid: impl Fn(V3, usize) -> bool) -> Option<f32> {
    let (a, b) = slab(o, d, lo, hi)?;
    [a, b]
        .into_iter()
        .filter(|(t, _)| *t >= 0. && *t <= max)
        .find(|&(t, axis)| solid(o + d * t, axis))
        .map(|(t, _)| t)
}
/// The plate of storey `s` at `l` on its box's face across `axis` (x or z).
fn plate_on(s: &Storey, l: V3, axis: usize) -> usize {
    let third = |v: f32, w: f32| (((v / w + 0.5) * 3.).floor().clamp(0., 2.)) as usize;
    if axis == 0 {
        (if l.x > s.dx { 3 } else { 9 }) + third(l.z, s.d)
    } else {
        (if l.z > 0. { 0 } else { 6 }) + third(l.x - s.dx, s.w)
    }
}

/// How near the segment from `o`, `max` along `d`, comes to `p`, over the ground.
fn passes(o: V3, d: V3, max: f32, p: V3) -> f32 {
    let dd = d.x * d.x + d.z * d.z;
    let (x, z) = (p.x - o.x, p.z - o.z);
    let t = if dd < 1e-9 {
        0.
    } else {
        ((x * d.x + z * d.z) / dd).clamp(0., max)
    };
    hypot2(x - d.x * t, z - d.z * t)
}

/// The first thing of a city along a ray, within `max`.
pub fn ray(g: &Game, o: V3, d: V3, max: f32) -> Option<(f32, Struck)> {
    let mut best: Option<(f32, Struck)> = None;
    for (c, city) in g.cities.iter().enumerate() {
        let reach = if city.shacks.is_empty() {
            crate::print::SITE_R + 4.
        } else {
            sprawl::SPRAWL_MAX + 6.
        };
        let far = best.map_or(max, |b| b.0);
        let low = o.y.min(o.y + d.y * far);
        if low > city.pos.y + 60. || passes(o, d, far, city.pos) > reach {
            continue;
        }
        let mut take = |t: Option<f32>, what: Struck| {
            if let Some(t) = t.filter(|t| *t <= max) {
                if best.is_none_or(|b| t < b.0) {
                    best = Some((t, what));
                }
            }
        };
        if passes(o, d, max, city.pos) < crate::city::FURNACE_R {
            let (r, h) = (crate::city::FURNACE_R, crate::city::FURNACE_H);
            let p = city.pos;
            take(
                crate::geom::ray_upright(o, d, p.x, p.y, p.z, r, h),
                Struck::Solid,
            );
        }
        for (b, bd) in city.buildings.iter().enumerate() {
            let wide = match bd.kind {
                Kind::Home => HOME_W * 0.75,
                Kind::Temple => crate::print::TEMPLE_R * 1.5,
            };
            if bd.printed <= 0. || passes(o, d, max, bd.pos) > wide {
                continue;
            }
            let (lo, ld) = (homes::local(bd, o), homes::local_dir(bd, d));
            if bd.kind == Kind::Temple {
                let up = bd.printed.min(1.) * crate::print::TEMPLE_H;
                for (mid, size) in homes::temple_boxes() {
                    let half = size * 0.5;
                    let (a, mut z) = (mid - half, mid + half);
                    z.y = z.y.min(up);
                    if z.y > a.y {
                        take(
                            first(lo, ld, a, z, max, |_, _| true),
                            Struck::Temple { c, b },
                        );
                    }
                }
                continue;
            }
            let seed = homes::home_seed(c, bd.ring, bd.gap, bd.slot);
            for k in 0..bd.standing() {
                let f = &bd.floors[k];
                let s = homes::storey(seed, f.id as usize, k);
                let up = (bd.printed - k as f32).clamp(0., 1.);
                let a = v3(s.dx - s.w / 2., s.y0, -s.d / 2.);
                let z = v3(s.dx + s.w / 2., s.y0 + s.h * up, s.d / 2.);
                let t = first(lo, ld, a, z, max, |l, axis| {
                    axis == 1 || f.holes & (1 << plate_on(&s, l, axis)) == 0
                });
                if let Some(t) = t {
                    let p = homes::panel_at(&s, lo + ld * t);
                    take(Some(t), Struck::Storey { c, b, k, p });
                }
            }
        }
        for (s, sh) in city.shacks.iter().enumerate() {
            if passes(o, d, max, sh.pos) > 4.2 {
                continue;
            }
            let (lo, ld) = (homes::turned(o - sh.pos, sh.yaw), homes::turned(d, sh.yaw));
            let h = wreck::shack_h(sh);
            let (a, z) = (v3(-sh.w / 2., 0., -sh.d / 2.), v3(sh.w / 2., h, sh.d / 2.));
            take(
                first(lo, ld, a, z, max, |_, _| true),
                Struck::Shack { c, s },
            );
        }
        if city.wall {
            for (t, n) in sprawl::wall_ray(city.pos, o, d, max) {
                match n {
                    None => take(Some(t), Struck::Solid),
                    Some(n) if city.wall_hp.get(n).is_some_and(|h| *h > 0.) => {
                        take(Some(t), Struck::Wall { c, n })
                    }
                    _ => {}
                }
            }
        }
    }
    best
}

/// A blow of `dmg` from demigod `by` lands on `what` at `at`, going `dir`. `beam`: a frame of a held beam.
pub fn strike(g: &mut Game, what: Struck, at: V3, dir: V3, dmg: f32, beam: bool, by: MechId) {
    let from = at - dir.norm() * 4.;
    match what {
        Struck::Solid => {}
        Struck::Storey { c, b, k, p } => {
            let bd = &g.cities[c].buildings[b];
            // (a dent stays where it was first made)
            if bd.floors.get(k).is_some_and(|f| f.dents & (1 << p) == 0) {
                let (s, _) = wreck::storey_at(g, c, b, k);
                let m = homes::mark(&s, p, homes::local(&g.cities[c].buildings[b], at));
                g.cities[c].buildings[b].floors[k].mark[p] = m;
            }
            if plates(g, c, b, k, p, dmg, Some(from)) {
                crate::mood::wrecked(g, c, by);
            }
        }
        Struck::Temple { c, b } => temple(g, c, b, dmg, from),
        Struck::Shack { c, s } => {
            let Some(sh) = g.cities[c].shacks.get_mut(s) else {
                return;
            };
            sh.hp -= dmg;
            if sh.hp <= 0. {
                wreck::break_shack(g, c, s, Some(from));
            }
        }
        Struck::Wall { c, n } => {
            let hp = &mut g.cities[c].wall_hp[n];
            *hp -= dmg;
            if *hp <= 0. {
                wreck::break_wall(g, c, n, from);
            }
        }
    }
    if !beam && dmg >= 1. {
        chips(g, at, dir, dmg);
    }
}
/// Bits of plate and sparks off what was hit, back the way the blow came.
fn chips(g: &mut Game, at: V3, dir: V3, dmg: f32) {
    if (at - g.eye).len() > 200. {
        return;
    }
    for k in 0..2 + (dmg * 0.4).min(6.) as usize {
        let r = &mut g.rng;
        let v =
            dir.norm() * -r.range(2., 6.) + v3(r.range(-4., 4.), r.range(1., 6.), r.range(-4., 4.));
        let (col, kind, size) = if k % 2 == 0 {
            ([1., 0.75, 0.3], PKind::Fire, 0.25)
        } else {
            ([0.3, 0.28, 0.27], PKind::Debris, 0.35)
        };
        let life = r.range(0.3, 0.8);
        particle(g, at, v, life, size, col, kind, 14.);
    }
}
/// A blow of `dmg` on plate `p` of storey `k` of home `b`: spent on that plate and then the ones
/// nearest it, and taken off the storey. Whether the storey gave way.
pub fn plates(
    g: &mut Game,
    c: usize,
    b: usize,
    k: usize,
    p: usize,
    dmg: f32,
    from: Option<V3>,
) -> bool {
    let (s, _) = wreck::storey_at(g, c, b, k);
    let hit = homes::panel(&s, p).0;
    let now = g.time;
    let mut order: Vec<usize> = (0..PANELS).collect();
    let off = |q: usize| (homes::panel(&s, q).0 - hit).len();
    order.sort_by(|&a, &b| off(a).total_cmp(&off(b)));
    let bd = &mut g.cities[c].buildings[b];
    bd.hurt_at = bd.hurt_at.min(now);
    let Some(f) = bd.floors.get_mut(k) else {
        return false;
    };
    let mut left = dmg;
    let (mut out, mut bent) = (vec![], false);
    for q in order {
        let bit = 1 << q;
        if left <= 0. {
            break;
        }
        if f.holes & bit != 0 {
            continue;
        }
        let take = left.min(PLATE_HP - f.plate[q]);
        f.plate[q] += take;
        left -= take;
        if f.plate[q] >= PLATE_HP - 1e-3 {
            f.holes |= bit;
            f.dents &= !bit;
            out.push(q);
        } else if f.plate[q] >= DENT_HP && f.dents & bit == 0 {
            f.dents |= bit;
            bent = true;
        }
    }
    let caught = !out.is_empty() && f.burn <= 0.;
    if !out.is_empty() {
        f.burn = f.burn.max(BURN);
    }
    f.hp -= dmg;
    let gone = f.hp <= 0. || f.holes.count_ones() >= GONE;
    let at = homes::world(&g.cities[c].buildings[b], hit);
    if gone {
        // The storey goes whole, its plates in its rubble; who was in it is thrown clear.
        if let Some(&q) = out.first() {
            let (l, n, _) = homes::panel(&s, q);
            let bd = &g.cities[c].buildings[b];
            let (at, way) = (homes::world(bd, l), homes::world_dir(bd, n));
            crate::crowd::tumble(g, c, at, way);
        }
        wreck::give_way(g, c, b, k, from);
        return true;
    }
    for &q in &out {
        plate_out(g, c, b, k, q, from);
    }
    if !out.is_empty() {
        let n = (0.4 + 0.2 * out.len() as f32).min(1.);
        g.sfx(Sfx::Plate(n), Some(at));
        feel(
            g,
            Feel::PlateOut,
            None,
            n * near(g, at, 70.),
            0.,
            None,
            Some(at),
        );
        if caught {
            g.sfx(Sfx::Catch, Some(at));
        }
    } else if bent {
        g.sfx(Sfx::Dent, Some(at));
    }
    false
}
/// Plate `q` of storey `k` flies off as a piece of rubble, and a robot that was in the room
/// tumbles out of the hole.
fn plate_out(g: &mut Game, c: usize, b: usize, k: usize, q: usize, from: Option<V3>) {
    let (s, mid) = wreck::storey_at(g, c, b, k);
    let bd = &g.cities[c].buildings[b];
    let (l, n, _) = homes::panel(&s, q);
    let (at, out) = (homes::world(bd, l), homes::world_dir(bd, n));
    let id = bd.floors[k].id;
    // Away from the blow, or straight out of the wall if it came from inside.
    let away = match from {
        Some(f) if (at - f).dot(out) > 0. => out,
        Some(f) => {
            let d = v3(mid.x - f.x, 0., mid.z - f.z);
            out * 0.7 - d.norm() * 0.3
        }
        None => out,
    };
    let r = &mut g.rng;
    let v = away * r.range(3., 7.) + v3(r.range(-1.5, 1.5), r.range(1., 4.), r.range(-1.5, 1.5));
    let piece = wreck::Rubble {
        pos: at + out * 0.3,
        v,
        yaw: r.range(0., TAU),
        tilt: r.range(-0.6, 0.6),
        size: r.range(0.8, 1.1),
        seed: wreck::seed(g, c, b),
        id,
        rest: false,
        metal: wreck::PLATE_METAL,
    };
    wreck::drop_piece(g, piece);
    crate::crowd::tumble(g, c, at, out);
}
/// The temple takes `dmg`: at none left it falls.
pub fn temple(g: &mut Game, c: usize, b: usize, dmg: f32, from: V3) {
    let now = g.time;
    let bd = &mut g.cities[c].buildings[b];
    bd.hurt_at = bd.hurt_at.min(now);
    let Some(f) = bd.floors.first_mut() else {
        return;
    };
    f.hp -= dmg;
    if f.hp <= 0. {
        wreck::temple_down(g, c, b, from);
    }
}

/// A blast at `p`: every storey within `r` takes up to `dmg` on the plates facing it, less the
/// further off, and the temple, the shacks and the wall likewise; not what it hit (`direct`),
/// which has had its share.
pub fn blast(g: &mut Game, p: V3, dmg: f32, r: f32, direct: Option<Struck>, by: MechId) {
    let share = |d: f32| dmg * (1. - d / r);
    let mut hits: Vec<(Struck, V3, f32)> = vec![];
    for (c, city) in g.cities.iter().enumerate() {
        if hypot2(p.x - city.pos.x, p.z - city.pos.z) > sprawl::SPRAWL_MAX + 10. + r {
            continue;
        }
        for (b, bd) in city.buildings.iter().enumerate() {
            if bd.printed <= 0. || hypot2(p.x - bd.pos.x, p.z - bd.pos.z) > r + 22. {
                continue;
            }
            let l = homes::local(bd, p);
            // Out to the nearest of a box.
            let gap = |a: V3, z: V3| {
                let q = v3(
                    l.x.clamp(a.x, z.x),
                    l.y.clamp(a.y, z.y),
                    l.z.clamp(a.z, z.z),
                );
                (q, (l - q).len())
            };
            if bd.kind == Kind::Temple {
                let near = homes::temple_boxes()
                    .into_iter()
                    .map(|(m, s)| gap(m - s * 0.5, m + s * 0.5))
                    .min_by(|a, b| a.1.total_cmp(&b.1));
                if let Some((q, d)) = near.filter(|n| n.1 < r) {
                    hits.push((Struck::Temple { c, b }, homes::world(bd, q), share(d)));
                }
                continue;
            }
            let seed = homes::home_seed(c, bd.ring, bd.gap, bd.slot);
            for k in 0..bd.standing() {
                let s = homes::storey(seed, bd.floors[k].id as usize, k);
                let (q, d) = gap(
                    v3(s.dx - s.w / 2., s.y0, -s.d / 2.),
                    v3(s.dx + s.w / 2., s.y0 + s.h, s.d / 2.),
                );
                if d < r {
                    let pl = homes::panel_at(&s, q);
                    let what = Struck::Storey { c, b, k, p: pl };
                    hits.push((what, homes::world(bd, q), share(d)));
                }
            }
        }
        for (s, sh) in city.shacks.iter().enumerate() {
            let d = ((sh.pos + v3(0., 1.5, 0.) - p).len() - 2.5).max(0.);
            if d < r {
                hits.push((Struck::Shack { c, s }, sh.pos, share(d)));
            }
        }
        for (n, _) in city.wall_hp.iter().enumerate().filter(|(_, h)| **h > 0.) {
            let at = city.pos + sprawl::panel_mid(n);
            let d = ((at - p).len() - 3.).max(0.);
            if d < r {
                hits.push((Struck::Wall { c, n }, at, share(d)));
            }
        }
    }
    // The last first, so a storey or a shack that goes doesn't move the ones still to come.
    for (what, at, dmg) in hits.into_iter().rev() {
        let same = match (what, direct) {
            (
                Struck::Storey { c, b, k, .. },
                Some(Struck::Storey {
                    c: c2,
                    b: b2,
                    k: k2,
                    ..
                }),
            ) => (c, b, k) == (c2, b2, k2),
            (a, Some(b)) => a == b,
            _ => false,
        };
        if !same && dmg > 0.05 {
            let dir = at - p;
            let dir = if dir.len() > 0.1 {
                dir
            } else {
                v3(0., -1., 0.)
            };
            strike(g, what, at, dir, dmg, true, by);
        }
    }
}

/// Every burning storey loses a little (`BURN_DPS`), and gives way under its own fire at none
/// left. The nearest fire to you crackles. (One that burns for good, the tools' and the stress
/// test's, costs nothing.)
pub fn burn(g: &mut Game, dt: f32) {
    let mut fell = vec![];
    let mut close: Option<(f32, V3)> = None;
    let here = g.eye;
    for (c, city) in g.cities.iter_mut().enumerate() {
        for (b, bd) in city.buildings.iter_mut().enumerate() {
            let pos = bd.pos;
            for k in (0..bd.standing()).rev() {
                let f = &mut bd.floors[k];
                if f.burn <= 0. {
                    continue;
                }
                let d = (pos - here).len();
                if d < 60. && close.is_none_or(|(n, _)| d < n) {
                    close = Some((d, pos));
                }
                if bd.kind == Kind::Home && f.burn <= BURN {
                    f.hp -= BURN_DPS * dt;
                    if f.hp <= 0. {
                        fell.push((c, b, k));
                    }
                }
            }
        }
    }
    for (c, b, k) in fell {
        wreck::give_way(g, c, b, k, None);
    }
    g.crackle_t -= dt;
    if let Some((_, at)) = close.filter(|_| g.crackle_t <= 0.) {
        g.crackle_t = g.rng.range(0.05, 0.2);
        g.sfx(Sfx::Crackle, Some(at));
    }
}
