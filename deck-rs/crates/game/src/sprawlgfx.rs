//! Drawing the city wall and the sprawl of shacks outside it (`stompy_sim::sprawl`; proposed,
//! only in CITY TEST; `docs/specs/08-buildings.md`, "The wall and the sprawl").
//!
//! The wall is printed, like everything inside it: riveted panels between posts, a paint band,
//! teeth along its top, lamps, and a gate on each spoke between two towers. The temple's spoke has
//! the great gate, tall enough for a demigod, its doors swung open, the city's eye over it.
//!
//! The shacks are the robots' own, built by hand from what was left: on posts, a porch, a body
//! of mismatched panels a little off true, a lean-to roof of plates, a stove pipe, a lean-to on
//! the side, now and then a second storey up a ladder, and on some a can on the roof with an eye
//! painted on it, in their gods' image. Each from its own seed. Merged into one mesh for each
//! 40 m square of ground, near and far, so the whole sprawl is a few dozen draws.
use crate::citygfx::{disc, eye, shade, BRASS, DARK, PLATE, RUST, STEEL, TEAL};
use crate::gl::{Gl, Mesh};
use crate::mesh::Builder;
use std::f32::consts::{FRAC_PI_2, TAU};
use stompy_sim::city::City;
use stompy_sim::math::*;
use stompy_sim::print::{spoke_a, temples, SPOKES, STREETS, STREET_W};
use stompy_sim::sprawl::{self, gate_w, Shack, GREAT_TOWER_W, TOWER_W, WALL_H, WALL_R, WALL_T};

/// A gate's towers: across and high; the great gate's; how high the robots' gates' lintels are
/// and the great one's (a demigod walks under).
const TOWER_H: f32 = WALL_H + 3.5;
const GREAT_TOWER_H: f32 = 19.;
const LINTEL: f32 = WALL_H + 0.4;
const GREAT_LINTEL: f32 = 14.5;
/// The shacks' materials: scrap, rust, ore, moss-green plate, tar, planks.
const SCRAP: [f32; 3] = [0.36, 0.34, 0.31];
const ORE: [f32; 3] = [0.42, 0.31, 0.2];
const MOSS: [f32; 3] = [0.3, 0.33, 0.26];
const TAR: [f32; 3] = [0.2, 0.19, 0.18];
const PLANK: [f32; 3] = [0.38, 0.3, 0.22];

/// A frame on the ring `r` out at angle `a`: x along the ring (the way the angle grows), y up, z
/// out.
fn on_ring(a: f32, r: f32, y: f32) -> M4 {
    M4::t(a.sin() * r, y, a.cos() * r) * M4::ry(a)
}
/// A box `size` across through `m` (sharp edges: cheap, and hand-built anyway).
fn cb(b: &mut Builder, m: M4, size: V3, col: [f32; 3]) {
    b.cube1(m * M4::s(size.x, size.y, size.z), col);
}
fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k)
}

/// The wall, in the city's frame (the furnace's foot at the middle), and its lamps (drawn
/// glowing).
pub fn wall(paint: [f32; 3], hp: &[f32]) -> (Builder, Builder) {
    let (mut b, mut lit) = (Builder::default(), Builder::default());
    let r = WALL_R;
    let mut first = 0;
    for s in 0..SPOKES {
        // The run of wall from this spoke's gate to the next's, its panels knocked in left out.
        let (a0, n, da) = sprawl::run(s);
        let up = |k: usize| hp.get(first + k).is_none_or(|h| *h > 0.);
        let chord = 2. * r * (da / 2.).sin();
        for k in 0..n {
            let am = a0 + (k as f32 + 0.5) * da;
            let rc = r * (da / 2.).cos();
            let col = if k % 2 == 0 { PLATE } else { shade(PLATE, 0.9) };
            if !up(k) {
                stump(&mut b, am, rc, chord);
            } else {
                panel(&mut b, am, rc, chord, col, paint);
            }
            // A post at its far end (the towers are at the run's ends), a lamp on every other.
            if k + 1 < n {
                let a = a0 + (k + 1) as f32 * da;
                b.bbox(
                    on_ring(a, r, (WALL_H + 0.8) / 2.),
                    v3(0.9, WALL_H + 0.8, WALL_T + 0.7),
                    0.08,
                    1.,
                    STEEL,
                );
                if k % 2 == 0 {
                    cb(
                        &mut lit,
                        on_ring(a, r, WALL_H + 1.05) * M4::t(0., 0., WALL_T / 2. + 0.2),
                        v3(0.4, 0.4, 0.4),
                        [1.; 3],
                    );
                }
            }
        }
        gate(&mut b, &mut lit, s, paint);
        first += n;
    }
    (b, lit)
}
/// A panel of it at angle `am`, `chord` long.
fn panel(b: &mut Builder, am: f32, rc: f32, chord: f32, col: [f32; 3], paint: [f32; 3]) {
    b.bbox(
        on_ring(am, rc, WALL_H / 2.),
        v3(chord + 0.1, WALL_H, WALL_T),
        0.08,
        1.,
        col,
    );
    cb(
        b,
        on_ring(am, rc, 0.3),
        v3(chord + 0.1, 0.6, WALL_T + 0.6),
        shade(DARK, 1.6),
    );
    cb(
        b,
        on_ring(am, rc, WALL_H + 0.18),
        v3(chord + 0.2, 0.36, WALL_T + 0.5),
        shade(STEEL, 0.8),
    );
    // The band in the city's colour, outside, and the teeth along the top.
    cb(
        b,
        on_ring(am, rc, WALL_H * 0.72) * M4::t(0., 0., WALL_T / 2. + 0.05),
        v3(chord, 0.55, 0.12),
        paint,
    );
    for i in 0..3 {
        let x = (i as f32 - 1.) * chord / 3.;
        cb(
            b,
            on_ring(am, rc, WALL_H + 0.75) * M4::t(x, 0., WALL_T / 2. - 0.1),
            v3(chord / 3. * 0.55, 0.8, 0.5),
            shade(STEEL, 0.8),
        );
    }
}
/// What's left of one knocked in: its foot, and torn plate standing up out of it.
fn stump(b: &mut Builder, am: f32, rc: f32, chord: f32) {
    cb(
        b,
        on_ring(am, rc, 0.3),
        v3(chord + 0.1, 0.6, WALL_T + 0.6),
        shade(DARK, 1.6),
    );
    for (k, h) in [1.6f32, 0.7, 1.1, 2.2].into_iter().enumerate() {
        let x = (k as f32 / 3. - 0.5) * (chord - 0.8);
        let m = on_ring(am, rc, 0.5 + h / 2.) * M4::t(x, 0., 0.) * M4::rz(0.25 - 0.17 * k as f32);
        cb(b, m, v3(0.9, h, WALL_T * 0.5), shade(PLATE, 0.6));
    }
}

/// Spoke `s`'s gate: two towers, a lintel over the opening; the great gate with its doors open
/// and an eye.
fn gate(b: &mut Builder, lit: &mut Builder, s: usize, paint: [f32; 3]) {
    let great = s == SPOKES / 2;
    let a = spoke_a(s as f32);
    let r = WALL_R;
    let hw = gate_w(s) / 2.;
    let (tw, th, ly) = if great {
        (GREAT_TOWER_W, GREAT_TOWER_H, GREAT_LINTEL)
    } else {
        (TOWER_W, TOWER_H, LINTEL)
    };
    let td = WALL_T + if great { 2.6 } else { 1.6 };
    for side in [-1., 1.] {
        let f = on_ring(a, r, 0.) * M4::t(side * (hw + tw / 2.), 0., 0.);
        b.bbox(f * M4::t(0., th / 2., 0.), v3(tw, th, td), 0.12, 1., PLATE);
        cb(
            b,
            f * M4::t(0., th + 0.25, 0.),
            v3(tw + 0.5, 0.5, td + 0.5),
            STEEL,
        );
        cb(
            b,
            f * M4::t(0., th * 0.8, td / 2. + 0.05),
            v3(tw + 0.05, 0.7, 0.12),
            paint,
        );
        // A slit for looking out of, and a lamp on top.
        cb(
            b,
            f * M4::t(0., th * 0.6, td / 2. + 0.04),
            v3(0.35, 1.5, 0.1),
            DARK,
        );
        cb(
            lit,
            f * M4::t(side * (tw / 2. - 0.3), th + 0.75, td / 2. - 0.2),
            v3(0.5, 0.5, 0.5),
            [1.; 3],
        );
    }
    // The lintel across, the opening under it.
    let lf = on_ring(a, r, ly);
    b.bbox(
        lf * M4::t(0., 0.7, 0.),
        v3(2. * hw + tw, 1.4, td - 0.4),
        0.1,
        1.,
        shade(PLATE, 0.85),
    );
    cb(
        b,
        lf * M4::t(0., 0.7, (td - 0.4) / 2. + 0.05),
        v3(2. * hw, 0.45, 0.12),
        paint,
    );
    if !great {
        return;
    }
    // The great gate: the city's eye over it, looking out, and its two doors swung open.
    let ef = lf * M4::t(0., 2.3, (td - 0.4) / 2. - 0.1);
    b.bbox(
        ef * M4::t(0., 0., -0.6),
        v3(3.6, 3., 1.6),
        0.15,
        1.,
        shade(PLATE, 0.8),
    );
    eye(b, ef * M4::t(0., 0., 0.2), 1.05, 0.3, 12, STEEL);
    disc(b, ef * M4::t(0., 0., 0.2), 0.45, 0.0, 0.08, 10, TEAL);
    for side in [-1f32, 1.] {
        let open = 1.3f32;
        let dir = v3(-side * open.cos(), 0., open.sin());
        let hinge = v3(side * hw, 0., td / 2. + 0.3);
        let at = hinge + dir * (hw / 2.);
        let yaw = (-dir.z).atan2(dir.x);
        let f = on_ring(a, r, 0.) * M4::t(at.x, ly / 2., at.z) * M4::ry(yaw);
        b.bbox(f, v3(hw, ly - 0.4, 0.5), 0.08, 1., shade(PLATE, 0.75));
        for k in 0..4 {
            let y = (k as f32 + 0.5) / 4. * (ly - 0.4) - (ly - 0.4) / 2.;
            cb(b, f * M4::t(0., y, 0.3), v3(hw - 0.4, 0.4, 0.12), STEEL);
        }
    }
}

/// Inside, wealth (`docs/specs/08-buildings.md`): brass lamps along the streets, and two plazas,
/// one either side of the temple in its precinct, each with a statue of the city's demigod on a
/// plinth and a basin of molten metal in front of it. Where the plazas are and how far out, how
/// far either side of the temple's spoke, and how high a plinth stands (the statue on it).
pub const PLAZA_R: f32 = 49.;
pub const PLAZA_A: f32 = 0.44;
pub const PLINTH_H: f32 = 2.6;
/// The plazas: each one's middle in the city's frame, and which way it faces (out).
pub fn plazas() -> [(V3, f32); 2] {
    [-1., 1.].map(|side| {
        let a = spoke_a((SPOKES / 2) as f32) + side * PLAZA_A;
        (v3(a.sin(), 0., a.cos()) * PLAZA_R, a)
    })
}
/// A street lamp in frame `f` (its foot at 0), its arm out along +z: a post on a plinth, a brass
/// collar and finial, the lamp hung from the arm, its light into `lit`.
fn lamp(b: &mut Builder, lit: &mut Builder, f: M4, paint: [f32; 3]) {
    cb(b, f * M4::t(0., 0.25, 0.), v3(0.7, 0.5, 0.7), STEEL);
    b.rod(
        f.apply(v3(0., 0.4, 0.)),
        f.apply(v3(0., 4.7, 0.)),
        0.22,
        6,
        shade(DARK, 1.8),
    );
    cb(b, f * M4::t(0., 2.2, 0.), v3(0.36, 0.3, 0.36), BRASS);
    b.sphere(f * M4::t(0., 4.85, 0.) * M4::s1(0.5), BRASS, 6, 3);
    b.rod(
        f.apply(v3(0., 4.45, 0.)),
        f.apply(v3(0., 4.45, 1.4)),
        0.1,
        4,
        BRASS,
    );
    cb(b, f * M4::t(0., 4.2, 1.4), v3(0.75, 0.35, 0.75), paint);
    cb(lit, f * M4::t(0., 3.95, 1.4), v3(0.55, 0.14, 0.55), [1.; 3]);
}
/// The walled city's finery, in the city's frame: the lamps and plazas, their lights (drawn
/// glowing), and the basins' molten pools (drawn glowing, in the metal's colour).
pub fn finery(paint: [f32; 3]) -> (Builder, Builder, Builder) {
    let (mut b, mut lit, mut pool) = (Builder::default(), Builder::default(), Builder::default());
    let step = TAU / SPOKES as f32;
    let a0 = spoke_a(0.);
    // Along the ring streets' inner kerbs, the lamps leaning out over them; none at a crossing,
    // none in the temple's precinct.
    for &st in &STREETS {
        let r = st - STREET_W / 2. + 0.4;
        let n = (TAU * r / 13.).round() as usize;
        for k in 0..n {
            let a = a0 + (k as f32 + 0.5) / n as f32 * TAU;
            let rel = (a - a0).rem_euclid(TAU);
            let off = rel - (rel / step).round() * step;
            if temples((rel / step) as usize % SPOKES) || (r * off.sin()).abs() < 4. {
                continue;
            }
            lamp(&mut b, &mut lit, on_ring(a, r, 0.), paint);
        }
    }
    // Down the spokes, between the ring streets, a side each in turn, leaning over the spoke.
    for s in 0..SPOKES {
        if s == SPOKES / 2 {
            continue; // the temple's own
        }
        for (j, r) in [30., 40.5, 52.5].into_iter().enumerate() {
            let side = if (j + s) % 2 == 0 { 1. } else { -1. };
            let f = on_ring(spoke_a(s as f32), r, 0.)
                * M4::t(side * 2.2, 0., 0.)
                * M4::ry(-side * FRAC_PI_2);
            lamp(&mut b, &mut lit, f, paint);
        }
    }
    // The plazas: a pale floor with a brass edge, the plinth, a lamp at each corner, the basin.
    let pale = [0.84, 0.81, 0.74];
    for (at, a) in plazas() {
        let f = M4::t(at.x, 0., at.z) * M4::ry(a);
        cb(&mut b, f * M4::t(0., 0.06, 2.), v3(12., 0.12, 15.), pale);
        for (x, z, w, d) in [(0., -5.5, 12.2, 0.3), (0., 9.5, 12.2, 0.3)] {
            cb(&mut b, f * M4::t(x, 0.1, z), v3(w, 0.1, d), BRASS);
        }
        for x in [-6., 6.] {
            cb(&mut b, f * M4::t(x, 0.1, 2.), v3(0.3, 0.1, 15.2), BRASS);
        }
        b.bbox(f * M4::t(0., 0.3, 0.), v3(8., 0.6, 8.), 0.1, 1., PLATE);
        b.bbox(
            f * M4::t(0., 0.6 + (PLINTH_H - 0.9) / 2., 0.),
            v3(6.2, PLINTH_H - 0.9, 6.2),
            0.12,
            1.,
            pale,
        );
        cb(
            &mut b,
            f * M4::t(0., PLINTH_H * 0.62, 3.12),
            v3(3.4, 0.5, 0.1),
            paint,
        );
        b.bbox(
            f * M4::t(0., PLINTH_H - 0.15, 0.),
            v3(6.8, 0.3, 6.8),
            0.06,
            1.,
            BRASS,
        );
        for (x, z) in [(-5.2, -4.6), (5.2, -4.6), (-5.2, 8.6), (5.2, 8.6)] {
            let yaw = if x < 0. { FRAC_PI_2 } else { -FRAC_PI_2 };
            lamp(&mut b, &mut lit, f * M4::t(x, 0., z) * M4::ry(yaw), paint);
        }
        // The basin in front: a low brass-rimmed drum, a pool in it, a bowl on a stem, brimming.
        let bf = f * M4::t(0., 0., 6.6);
        b.cyl(
            bf * M4::t(0., 0.35, 0.) * M4::s(4.6, 0.7, 4.6),
            PLATE,
            14,
            1.,
        );
        b.cyl(
            bf * M4::t(0., 0.74, 0.) * M4::s(4.8, 0.1, 4.8),
            BRASS,
            14,
            1.,
        );
        b.cyl(
            bf * M4::t(0., 0.8, 0.) * M4::s(4.0, 0.06, 4.0),
            DARK,
            14,
            1.,
        );
        pool.cyl(
            bf * M4::t(0., 0.82, 0.) * M4::s(3.9, 0.06, 3.9),
            [1.; 3],
            14,
            1.,
        );
        b.rod(
            bf.apply(v3(0., 0.8, 0.)),
            bf.apply(v3(0., 2.2, 0.)),
            0.4,
            8,
            BRASS,
        );
        b.cyl(
            bf * M4::t(0., 2.35, 0.) * M4::s(1.6, 0.3, 1.6),
            BRASS,
            10,
            1.6,
        );
        pool.cyl(
            bf * M4::t(0., 2.52, 0.) * M4::s(1.9, 0.05, 1.9),
            [1.; 3],
            10,
            1.,
        );
    }
    (b, lit, pool)
}

/// A small seeded dice for a shack's parts.
struct Dice(u32);
impl Dice {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }
    fn sign(&mut self) -> f32 {
        if self.chance(0.5) {
            1.
        } else {
            -1.
        }
    }
    /// One of the scraps it's built of, or now and then a panel of the city's colour, faded.
    fn scrap(&mut self, paint: [f32; 3]) -> [f32; 3] {
        let k = self.next();
        let c = match (k * 7.) as usize {
            0 => SCRAP,
            1 => RUST,
            2 => ORE,
            3 => MOSS,
            4 => PLANK,
            5 => shade(SCRAP, 0.8),
            _ => mix(paint, SCRAP, 0.55),
        };
        shade(c, self.range(0.85, 1.12))
    }
}

/// A shack, near: into `b` in the frame `base` (its floor's middle, door to +z), its windows lit
/// into `lit`.
pub fn shack(b: &mut Builder, lit: &mut Builder, base: M4, s: &Shack, paint: [f32; 3]) {
    let mut d = Dice(s.seed | 1);
    for _ in 0..3 {
        d.next();
    }
    let (w, dp) = (s.w, s.d);
    let drop = s.pos.y - s.low;
    let tilt = |d: &mut Dice, k: f32| M4::rz(d.range(-k, k)) * M4::rx(d.range(-k, k));
    // Posts down to the ground, braced if high.
    let post = if d.chance(0.5) {
        shade(STEEL, 0.7)
    } else {
        RUST
    };
    let fat = drop < 0.6;
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        let (px, pz) = (x * (w / 2. - 0.3), z * (dp / 2. - 0.3));
        let len = drop + 0.4;
        let m = base * M4::t(px, -len / 2., pz) * tilt(&mut d, 0.05);
        let k = if fat { 0.7 } else { 0.36 };
        cb(b, m, v3(k, len, k), if fat { TAR } else { post });
    }
    if drop > 0.8 {
        // Crossed braces front and back, a brace down each side.
        let (x, z) = (w / 2. - 0.3, dp / 2. - 0.3);
        for zz in [-z, z] {
            for xx in [-x, x] {
                b.rod(
                    base.apply(v3(xx, -drop + 0.1, zz)),
                    base.apply(v3(-xx, -0.1, zz)),
                    0.13,
                    4,
                    post,
                );
            }
        }
        for xx in [-x, x] {
            b.rod(
                base.apply(v3(xx, -drop + 0.1, -z)),
                base.apply(v3(xx, -0.1, z)),
                0.13,
                4,
                post,
            );
        }
    }
    // The deck, the porch at the front.
    cb(
        b,
        base * M4::t(0., 0.1, 0.),
        v3(w + 0.3, 0.2, dp + 0.3),
        PLANK,
    );
    // The body: two or three panels of whatever there was, a little off true.
    let h = d.range(2.1, 2.8);
    let porch = 0.8;
    let (bz, bd) = (-porch / 2., dp - porch);
    let fz = bz + bd / 2.;
    let parts = if d.chance(0.5) { 2 } else { 3 };
    let pw = w / parts as f32;
    for i in 0..parts {
        let x = -w / 2. + pw * (i as f32 + 0.5);
        let ph = h + d.range(-0.25, 0.15);
        let col = d.scrap(paint);
        let m = base * M4::t(x, 0.2 + ph / 2., bz) * tilt(&mut d, 0.025);
        cb(b, m, v3(pw + 0.04, ph, bd - d.range(0., 0.25)), col);
    }
    // Patches.
    for _ in 0..(1 + (d.next() * 3.) as usize) {
        let (x, y) = (d.range(-w / 2. + 0.5, w / 2. - 0.5), d.range(0.6, h - 0.3));
        let col = d.scrap(paint);
        let m = base * M4::t(x, y, fz + 0.05) * M4::rz(d.range(-0.3, 0.3));
        cb(b, m, v3(d.range(0.5, 1.1), d.range(0.4, 0.9), 0.06), col);
    }
    // The door, and a window the other side of it, lit if someone's in.
    let side = d.sign();
    let dx = side * d.range(0., w / 2. - 0.9);
    cb(
        b,
        base * M4::t(dx, 1.05, fz + 0.03),
        v3(0.9, 1.7, 0.08),
        DARK,
    );
    if d.chance(0.5) {
        let flap = mix(paint, SCRAP, 0.4);
        let m = base * M4::t(dx, 1.35, fz + 0.09) * M4::rz(d.range(-0.08, 0.08));
        cb(b, m, v3(0.8, 1.1, 0.04), flap);
    }
    let wx = -side * d.range(0.6, (w / 2. - 0.6).max(0.7));
    let wy = d.range(1.4, 1.8);
    cb(
        b,
        base * M4::t(wx, wy, fz + 0.03),
        v3(0.75, 0.6, 0.07),
        DARK,
    );
    cb(
        b,
        base * M4::t(wx, wy + 0.38, fz + 0.08) * M4::rz(d.range(-0.15, 0.15)),
        v3(1.0, 0.14, 0.1),
        PLANK,
    );
    if d.chance(0.3) {
        cb(
            lit,
            base * M4::t(wx, wy, fz + 0.06),
            v3(0.6, 0.45, 0.04),
            [1.; 3],
        );
    }
    // A barrel on the porch, or a heap of ore.
    let bx = side * (w / 2. - 0.45);
    if d.chance(0.5) {
        b.cyl(
            base * M4::t(bx, 0.65, dp / 2. - 0.35) * M4::s(0.6, 0.9, 0.6),
            d.scrap(paint),
            7,
            1.,
        );
    } else if d.chance(0.5) {
        for k in 0..3 {
            let m = base
                * M4::t(bx + k as f32 * 0.25 - 0.25, 0.32, dp / 2. - 0.35)
                * M4::ry(k as f32 * 0.9)
                * M4::rz(0.5);
            cb(b, m, v3(0.4, 0.3, 0.35), ORE);
        }
    }
    // The roof: a lean-to of plates, ribbed, overhanging the porch; a weight on it.
    let slope = d.range(0.1, 0.24) * d.sign();
    let roof = base * M4::t(0., h + 0.3, 0.) * M4::rx(slope);
    let rcol = if d.chance(0.6) { RUST } else { SCRAP };
    cb(b, roof, v3(w + 0.7, 0.14, dp + 0.6), rcol);
    let ribs = 4 + (d.next() * 3.) as usize;
    for i in 0..ribs {
        let x = (i as f32 + 0.5) / ribs as f32 * (w + 0.5) - (w + 0.5) / 2.;
        cb(b, roof * M4::t(x, 0.1, 0.), v3(0.08, 0.07, dp + 0.55), rcol);
    }
    if d.chance(0.6) {
        let m = roof
            * M4::t(d.range(-w / 3., w / 3.), 0.11, d.range(-dp / 4., dp / 4.))
            * M4::ry(d.range(-0.6, 0.6));
        cb(b, m, v3(1.3, 0.05, 1.1), d.scrap(paint));
    }
    if d.chance(0.35) {
        let m = roof * M4::t(d.range(-w / 3., w / 3.), 0.3, d.range(-dp / 4., dp / 4.));
        cb(b, m * M4::ry(0.7), v3(0.45, 0.4, 0.45), TAR);
    }
    // A stove pipe up the back, crooked.
    if d.chance(0.65) {
        let x = d.range(-w / 3., w / 3.);
        let z = bz - bd / 2. - 0.15;
        let top = v3(x + d.range(-0.25, 0.25), h + 1.5, z + d.range(-0.2, 0.1));
        b.rod(
            base.apply(v3(x, 0.9, z)),
            base.apply(top),
            0.22,
            6,
            shade(STEEL, 0.6),
        );
        cb(
            b,
            base * M4::t(top.x, top.y + 0.1, top.z) * M4::ry(0.4),
            v3(0.4, 0.12, 0.4),
            TAR,
        );
    }
    // A lean-to on one side.
    if d.chance(0.45) {
        let sx = d.sign();
        let (aw, ah, ad) = (d.range(1.3, 2.1), h * d.range(0.6, 0.75), bd * 0.8);
        let x = sx * (w / 2. + aw / 2.);
        let ground = -drop.min(0.3);
        let col = d.scrap(paint);
        cb(
            b,
            base * M4::t(x, ground + (ah - ground) / 2., bz - 0.1) * tilt(&mut d, 0.03),
            v3(aw, ah - ground, ad),
            col,
        );
        let rf = base * M4::t(x, ah + 0.1, bz - 0.1) * M4::rz(-sx * 0.28);
        cb(b, rf, v3(aw + 0.4, 0.1, ad + 0.4), d.scrap(paint));
    }
    // A second storey up a ladder.
    let mut top = h + 0.4;
    let mut head_x = d.range(-w / 4., w / 4.);
    if s.up {
        let uw = w * d.range(0.5, 0.68);
        let (uh, ud) = (d.range(1.7, 2.1), bd * 0.75);
        let ux = d.sign() * (w - uw) / 2. * 0.8;
        let col = d.scrap(paint);
        let y0 = h + 0.35;
        cb(
            b,
            base * M4::t(ux, y0 + uh / 2., bz) * tilt(&mut d, 0.03),
            v3(uw, uh, ud),
            col,
        );
        let uf = bz + ud / 2.;
        cb(
            b,
            base * M4::t(ux, y0 + 1.1, uf + 0.03),
            v3(0.6, 0.5, 0.07),
            DARK,
        );
        if d.chance(0.3) {
            cb(
                lit,
                base * M4::t(ux, y0 + 1.1, uf + 0.06),
                v3(0.48, 0.38, 0.04),
                [1.; 3],
            );
        }
        let ur = base * M4::t(ux, y0 + uh + 0.12, bz) * M4::rx(-slope);
        cb(b, ur, v3(uw + 0.5, 0.12, ud + 0.5), d.scrap(paint));
        // The ladder, up the front by the door's far side.
        let lx = -ux.signum() * (w / 2. - 0.4);
        for rail in [-0.22, 0.22] {
            b.rod(
                base.apply(v3(lx + rail, 0.2, fz + 0.35)),
                base.apply(v3(lx + rail, y0 + 0.3, fz + 0.1)),
                0.07,
                4,
                STEEL,
            );
        }
        let rungs = ((y0 + 0.1) / 0.45) as usize;
        for k in 1..rungs {
            let y = k as f32 * 0.45;
            let z = fz + 0.35 - 0.25 * y / (y0 + 0.1);
            cb(b, base * M4::t(lx, y, z), v3(0.44, 0.05, 0.05), STEEL);
        }
        top = y0 + uh + 0.25;
        head_x = ux;
    }
    // A can on the roof with an eye painted on: in their gods' image, from what they have.
    if d.chance(0.4) {
        let can = if d.chance(0.5) {
            shade(STEEL, 0.9)
        } else {
            RUST
        };
        let at = v3(head_x, top + 0.45, 0.);
        b.cyl(
            base * M4::t(at.x, at.y, at.z) * M4::s(0.95, 0.9, 0.95),
            can,
            8,
            1.,
        );
        let painted = mix(TEAL, SCRAP, 0.35);
        let ef = base * M4::t(at.x, at.y + 0.05, at.z + 0.47);
        disc(b, ef, 0.22, 0., 0.03, 8, painted);
        disc(b, ef, 0.09, 0.03, 0.05, 6, DARK);
        b.rod(
            base.apply(at + v3(0.2, 0.4, -0.1)),
            base.apply(at + v3(0.35 + d.range(-0.2, 0.2), 1.5, -0.2)),
            0.05,
            3,
            STEEL,
        );
    }
}

/// A shack, far: its deck, body and roof.
pub fn shack_far(b: &mut Builder, base: M4, s: &Shack, paint: [f32; 3]) {
    let mut d = Dice(s.seed | 1);
    for _ in 0..3 {
        d.next();
    }
    let (w, dp) = (s.w, s.d);
    let drop = s.pos.y - s.low;
    cb(
        b,
        base * M4::t(0., -drop / 2., 0.),
        v3(w + 0.3, drop + 0.4, dp + 0.3),
        TAR,
    );
    let h = 2.45;
    cb(
        b,
        base * M4::t(0., 0.2 + h / 2., -0.4),
        v3(w, h, dp - 0.8),
        d.scrap(paint),
    );
    cb(
        b,
        base * M4::t(0., h + 0.3, 0.),
        v3(w + 0.7, 0.2, dp + 0.6),
        RUST,
    );
    if s.up {
        cb(
            b,
            base * M4::t(0., h + 1.3, -0.4),
            v3(w * 0.6, 1.9, (dp - 0.8) * 0.75),
            d.scrap(paint),
        );
    }
}

/// A city's wall and sprawl, uploaded: the wall and its lamps; the shacks, near and far, and their
/// lit windows, in one mesh for each `CHUNK`-wide square of ground, and each square's middle (the
/// city's frame). `n` is how many shacks it was built for.
pub struct SprawlMeshes {
    pub n: (usize, usize, u8),
    pub wall: Option<(Mesh, Mesh)>,
    /// The finery inside it (`finery`): itself, its lamps, its pools.
    pub finery: Option<(Mesh, Mesh, Mesh)>,
    pub near: Vec<Mesh>,
    pub far: Vec<Mesh>,
    pub lit: Vec<Mesh>,
    pub mid: Vec<V3>,
}
/// The squares the sprawl is cut into, so each is near or far on its own.
pub const CHUNK: f32 = 40.;
type Chunk = (Builder, Builder, Builder);
pub fn sprawl_builders(city: &City, paint: [f32; 3]) -> (Vec<Chunk>, Vec<V3>) {
    let o = city.pos;
    let mut at: std::collections::HashMap<(i32, i32), usize> = Default::default();
    let mut chunks: Vec<Chunk> = vec![];
    let mut sums: Vec<(V3, usize)> = vec![];
    for s in &city.shacks {
        let rel = s.pos - o;
        let key = (
            (rel.x / CHUNK).floor() as i32,
            (rel.z / CHUNK).floor() as i32,
        );
        let k = *at.entry(key).or_insert_with(|| {
            chunks.push(Default::default());
            sums.push((V3::ZERO, 0));
            chunks.len() - 1
        });
        let base = M4::t(rel.x, rel.y, rel.z) * M4::ry(s.yaw);
        let (near, far, lit) = &mut chunks[k];
        shack(near, lit, base, s, paint);
        shack_far(far, base, s, paint);
        sums[k].0 += rel;
        sums[k].1 += 1;
    }
    let mid = sums.iter().map(|&(p, n)| p * (1. / n as f32)).collect();
    (chunks, mid)
}
/// What of it stands: its shacks and its wall's panels (its meshes are built again when one goes).
pub fn standing(city: &City) -> (usize, usize, u8) {
    let up = city.wall_hp.iter().filter(|h| **h > 0.).count();
    (city.shacks.len(), up, city.team)
}
pub fn sprawl_meshes(gl: &Gl, city: &City, paint: [f32; 3]) -> SprawlMeshes {
    let wall = city.wall.then(|| {
        let (mut w, mut l) = wall(paint, &city.wall_hp);
        (w.upload(gl), l.upload(gl))
    });
    let finery = city.wall.then(|| {
        let (mut f, mut l, mut p) = finery(paint);
        (f.upload(gl), l.upload(gl), p.upload(gl))
    });
    let (chunks, mid) = sprawl_builders(city, paint);
    let (mut near, mut far, mut lit) = (vec![], vec![], vec![]);
    for (mut n, mut f, mut l) in chunks {
        near.push(n.upload(gl));
        far.push(f.upload(gl));
        lit.push(l.upload(gl));
    }
    SprawlMeshes {
        n: standing(city),
        wall,
        finery,
        near,
        far,
        lit,
        mid,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_wall_and_a_shack_are_in_budget() {
        let paint = [0.3, 0.5, 0.8];
        let (w, _) = wall(paint, &[]);
        assert!(w.tris() < 12000, "the wall: {}", w.tris());
        let mut most = 0;
        for seed in 1..60u32 {
            let s = Shack {
                pos: v3(0., 1., 0.),
                low: 0.,
                yaw: 0.,
                w: 5.8,
                d: 5.2,
                up: seed % 2 == 0,
                seed: seed.wrapping_mul(0x9E37_79B9) | 1,
                hp: 1.,
            };
            let (mut b, mut l) = (Builder::default(), Builder::default());
            shack(&mut b, &mut l, M4::ID, &s, paint);
            most = most.max(b.tris());
            let mut f = Builder::default();
            shack_far(&mut f, M4::ID, &s, paint);
            assert!(f.tris() <= 48, "far: {}", f.tris());
        }
        assert!(most < 700, "a shack, near: {most}");
        let (f, _, _) = finery(paint);
        assert!(f.tris() < 30000, "the finery: {}", f.tris());
    }
}
