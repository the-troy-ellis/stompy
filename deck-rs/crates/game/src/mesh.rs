//! Flat-shaded triangle soup, hand-built: each chassis's parts (ported from the
//! reference's mesh/mechParts.js), the effect shapes, the terrain chunks, the sky.
use crate::gl::{Gl, Mesh};
use stompy_sim::data::*;
use stompy_sim::math::*;
use stompy_sim::terrain::{Terrain, CELL};

#[derive(Default)]
pub struct Builder {
    pub d: Vec<f32>,
}
const W: [f32; 3] = [1., 1., 1.];
impl Builder {
    fn push(&mut self, p: V3, n: V3, c: [f32; 3]) {
        self.d
            .extend_from_slice(&[p.x, p.y, p.z, n.x, n.y, n.z, c[0], c[1], c[2]]);
    }
    /// A triangle facing away from `inside` (or up, for the ground), wound to match.
    pub fn tri(
        &mut self,
        a: V3,
        mut b: V3,
        mut c: V3,
        col: [f32; 3],
        inside: Option<V3>,
        up: bool,
    ) {
        let mut n = (b - a).cross(c - a).norm();
        if if up {
            n.y < 0.
        } else {
            inside.is_some_and(|r| n.dot(a - r) < 0.)
        } {
            n = -n;
            std::mem::swap(&mut b, &mut c);
        }
        self.push(a, n, col);
        self.push(b, n, col);
        self.push(c, n, col);
    }
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: [f32; 3], inside: V3) {
        self.tri(a, b, c, col, Some(inside), false);
        self.tri(a, c, d, col, Some(inside), false);
    }
    /// A unit cube (-0.5..0.5) through `m`; the top face can taper.
    pub fn cube(&mut self, m: M4, col: [f32; 3], tx: f32, tz: f32) {
        let k = [-0.5, 0.5];
        let c: Vec<V3> = (0..8)
            .map(|i| {
                let y = k[(i >> 1) & 1];
                let top = y > 0.;
                m.apply(v3(
                    k[i & 1] * if top { tx } else { 1. },
                    y,
                    k[(i >> 2) & 1] * if top { tz } else { 1. },
                ))
            })
            .collect();
        let ctr = m.apply(V3::ZERO);
        for f in [
            [0, 2, 6, 4],
            [1, 3, 7, 5],
            [0, 1, 5, 4],
            [2, 3, 7, 6],
            [0, 1, 3, 2],
            [4, 5, 7, 6],
        ] {
            self.quad(c[f[0]], c[f[1]], c[f[2]], c[f[3]], col, ctr);
        }
    }
    /// A box `size` across with its edges cut off `bev` wide (world units, after `m`'s
    /// position and turn, which must not scale), its top face shrunk by `taper`. 44 faces:
    /// the six sides, a strip on each edge, a triangle on each corner.
    pub fn bbox(&mut self, m: M4, size: V3, bev: f32, taper: f32, col: [f32; 3]) {
        let h = size * 0.5;
        let b = bev.min(h.x.min(h.y).min(h.z) * 0.45);
        let tp = |x: f32, y: f32, z: f32| {
            let k = if y > 0. { taper } else { 1. };
            m.apply(v3(x * k, y, z * k))
        };
        let a = |sx: f32, sy: f32, sz: f32| tp(sx * h.x, sy * (h.y - b), sz * (h.z - b));
        let bb = |sx: f32, sy: f32, sz: f32| tp(sx * (h.x - b), sy * h.y, sz * (h.z - b));
        let c = |sx: f32, sy: f32, sz: f32| tp(sx * (h.x - b), sy * (h.y - b), sz * h.z);
        let ctr = m.apply(V3::ZERO);
        const S: [f32; 2] = [1., -1.];
        for s in S {
            self.quad(
                a(s, 1., 1.),
                a(s, 1., -1.),
                a(s, -1., -1.),
                a(s, -1., 1.),
                col,
                ctr,
            );
            self.quad(
                bb(1., s, 1.),
                bb(-1., s, 1.),
                bb(-1., s, -1.),
                bb(1., s, -1.),
                col,
                ctr,
            );
            self.quad(
                c(1., 1., s),
                c(-1., 1., s),
                c(-1., -1., s),
                c(1., -1., s),
                col,
                ctr,
            );
        }
        for p in S {
            for q in S {
                self.quad(
                    a(p, q, 1.),
                    a(p, q, -1.),
                    bb(p, q, -1.),
                    bb(p, q, 1.),
                    col,
                    ctr,
                );
                self.quad(
                    a(p, 1., q),
                    a(p, -1., q),
                    c(p, -1., q),
                    c(p, 1., q),
                    col,
                    ctr,
                );
                self.quad(
                    bb(1., p, q),
                    bb(-1., p, q),
                    c(-1., p, q),
                    c(1., p, q),
                    col,
                    ctr,
                );
                for r in S {
                    self.tri(a(p, q, r), bb(p, q, r), c(p, q, r), col, Some(ctr), false);
                }
            }
        }
    }
    /// A round rod `d` across from `a` to `b`, n sides.
    pub fn rod(&mut self, a: V3, b: V3, d: f32, n: usize, col: [f32; 3]) {
        let ax = b - a;
        let y = ax.norm();
        let up = if y.y.abs() < 0.9 {
            v3(0., 1., 0.)
        } else {
            v3(1., 0., 0.)
        };
        let x = y.cross(up).norm();
        let z = x.cross(y).norm();
        let mid = (a + b) * 0.5;
        let m = M4([
            x.x * d,
            x.y * d,
            x.z * d,
            0.,
            ax.x,
            ax.y,
            ax.z,
            0.,
            z.x * d,
            z.y * d,
            z.z * d,
            0.,
            mid.x,
            mid.y,
            mid.z,
            1.,
        ]);
        self.cyl(m, col, n, 1.);
    }
    /// Triangles so far (for the budget).
    #[cfg(test)]
    pub fn tris(&self) -> usize {
        self.d.len() / (crate::gl::FLOATS * 3)
    }
    pub fn cube1(&mut self, m: M4, col: [f32; 3]) {
        self.cube(m, col, 1., 1.);
    }
    /// A unit cylinder (radius 0.5, -0.5..0.5) of n sides through `m`; `top` scales the top cap (0: a cone).
    pub fn cyl(&mut self, m: M4, col: [f32; 3], n: usize, top: f32) {
        let ring = |y: f32, r: f32| -> Vec<V3> {
            (0..n)
                .map(|i| {
                    let a = i as f32 / n as f32 * TAU;
                    m.apply(v3(a.sin() * 0.5 * r, y, a.cos() * 0.5 * r))
                })
                .collect()
        };
        let (lo, hi) = (ring(-0.5, 1.), ring(0.5, top));
        let (ctr, c_lo, c_hi) = (
            m.apply(V3::ZERO),
            m.apply(v3(0., -0.5, 0.)),
            m.apply(v3(0., 0.5, 0.)),
        );
        for i in 0..n {
            let j = (i + 1) % n;
            if top > 0. {
                self.quad(lo[i], lo[j], hi[j], hi[i], col, ctr);
            } else {
                self.tri(lo[i], lo[j], hi[0], col, Some(ctr), false);
            }
            self.tri(c_lo, lo[i], lo[j], col, Some(ctr), false);
            if top > 0. {
                self.tri(c_hi, hi[i], hi[j], col, Some(ctr), false);
            }
        }
    }
    /// A lump about radius 0.5: an icosahedron, split `splits` times, each corner pushed in or
    /// out by up to `lumpy` (the same corner the same amount, so the faces stay joined), and
    /// stretched by `m`. Smoke, dust, flame and rock are all lumps of different shapes.
    pub fn lump(&mut self, m: M4, col: [f32; 3], splits: usize, lumpy: f32, seed: f32) {
        let t = (1. + 5f32.sqrt()) / 2.;
        let mut vs: Vec<V3> = [
            (-1., t, 0.),
            (1., t, 0.),
            (-1., -t, 0.),
            (1., -t, 0.),
            (0., -1., t),
            (0., 1., t),
            (0., -1., -t),
            (0., 1., -t),
            (t, 0., -1.),
            (t, 0., 1.),
            (-t, 0., -1.),
            (-t, 0., 1.),
        ]
        .iter()
        .map(|&(x, y, z)| v3(x, y, z).norm())
        .collect();
        let mut fs: Vec<[usize; 3]> = vec![
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        for _ in 0..splits {
            let mut mid = std::collections::HashMap::new();
            let mut half = |a: usize, b: usize, vs: &mut Vec<V3>| {
                *mid.entry((a.min(b), a.max(b))).or_insert_with(|| {
                    vs.push(((vs[a] + vs[b]) * 0.5).norm());
                    vs.len() - 1
                })
            };
            let mut next = Vec::with_capacity(fs.len() * 4);
            for [a, b, c] in fs {
                let (ab, bc, ca) = (
                    half(a, b, &mut vs),
                    half(b, c, &mut vs),
                    half(c, a, &mut vs),
                );
                next.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
            }
            fs = next;
        }
        let ps: Vec<V3> = vs
            .iter()
            .map(|&v| {
                let h =
                    (v.x * 12.9898 + v.y * 78.233 + v.z * 37.719 + seed * 4.1).sin() * 43758.547;
                let r = 0.5 * (1. + lumpy * ((h - h.floor()) * 2. - 1.));
                m.apply(v * r)
            })
            .collect();
        let ctr = m.apply(V3::ZERO);
        for [a, b, c] in fs {
            self.tri(ps[a], ps[b], ps[c], col, Some(ctr), false);
        }
    }
    /// A unit sphere (radius 0.5): n sides round, r bands pole to pole, flat-shaded facets.
    pub fn sphere(&mut self, m: M4, col: [f32; 3], n: usize, r: usize) {
        let ctr = m.apply(V3::ZERO);
        let p = |i: usize, j: usize| {
            let (t, a) = (j as f32 / r as f32 * PI, i as f32 / n as f32 * TAU);
            m.apply(v3(
                t.sin() * a.sin() * 0.5,
                t.cos() * 0.5,
                t.sin() * a.cos() * 0.5,
            ))
        };
        for j in 0..r {
            for i in 0..n {
                let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i + 1, j + 1), p(i, j + 1));
                if j == 0 {
                    self.tri(a, c, d, col, Some(ctr), false);
                } else if j == r - 1 {
                    self.tri(a, b, c, col, Some(ctr), false);
                } else {
                    self.quad(a, b, c, d, col, ctr);
                }
            }
        }
    }
    pub fn upload(&mut self, gl: &Gl) -> Mesh {
        let m = gl.upload(&self.d);
        self.d.clear();
        m
    }
}

pub struct MechParts {
    pub hip: Mesh,
    pub uleg: Mesh,
    pub lleg: Mesh,
    pub foot: Mesh,
    pub plate: Mesh,
    pub torso: Mesh,
    pub arm: Mesh,
    pub barrel: Option<Mesh>,
    pub fist: Option<Mesh>,
    pub wreck: Mesh,
    /// Pieces that move on their own (`anim.rs`), and the pistons drawn live.
    pub pods: Option<[Mesh; 2]>,
    pub antenna: Option<Mesh>,
    pub toe1: Option<Mesh>,
    pub toe2: Option<Mesh>,
    /// Where each toe's knuckle sits on the foot and which way it points; the near segment's
    /// length.
    pub toes: &'static [[f32; 4]],
    pub toe_len: f32,
    pub knee: Option<crate::models::Piston>,
    pub ankle: Option<crate::models::Piston>,
    /// How far below the foot's own origin its sole reaches (toes flat included): the foot is
    /// drawn that much above the ground, so it stands on it (bug 3: they sank into it).
    pub sole: f32,
}
/// Where a line along x through (y, z) crosses what's been built: every x.
fn hits(b: &Builder, y: f32, z: f32) -> Vec<f32> {
    let mut out = vec![];
    for t in b.d.chunks(27) {
        let (a, p, c) = (
            v3(t[0], t[1], t[2]),
            v3(t[9], t[10], t[11]),
            v3(t[18], t[19], t[20]),
        );
        let d = (p.y - a.y) * (c.z - a.z) - (c.y - a.y) * (p.z - a.z);
        if d.abs() < 1e-9 {
            continue;
        }
        let u = ((y - a.y) * (c.z - a.z) - (c.y - a.y) * (z - a.z)) / d;
        let v = ((p.y - a.y) * (z - a.z) - (y - a.y) * (p.z - a.z)) / d;
        if u >= 0. && v >= 0. && u + v <= 1. {
            out.push(a.x + u * (p.x - a.x) + v * (c.x - a.x));
        }
    }
    out
}
/// How far a shoulder's joint reaches into the body (negative: a gap), on each side: along the
/// shoulder's line, the arm's inner edge (it hangs at `arm_x` either side) against the body's
/// outer edge.
pub fn shoulder_overlap(torso: &Builder, arm: &Builder, g: &Geo) -> [f32; 2] {
    let reach = |side: f32| {
        hits(torso, g.arm_y, 0.)
            .into_iter()
            .map(|x| x * side)
            .fold(0., f32::max)
    };
    let a = hits(arm, 0., 0.);
    let (lo, hi) = (
        a.iter().cloned().fold(f32::MAX, f32::min),
        a.iter().cloned().fold(f32::MIN, f32::max),
    );
    if a.is_empty() {
        return [0.; 2];
    }
    [reach(1.) - (g.arm_x + lo), reach(-1.) - (g.arm_x - hi)]
}
/// The shoulders sunk into the body (bug 5: on some, the joint only grazed the body or hung
/// clear of it, and read as floating): where a joint reaches less than this far into the body, a
/// socket runs from inside the body out into the joint. Drawing only: the arms hang where the
/// sim has them.
pub const SOCKET_IN: f32 = 0.2;
pub fn socket(torso: &mut Builder, arm: &Builder, g: &Geo, col: [f32; 3]) {
    let over = shoulder_overlap(torso, arm, g);
    for (k, side) in [1f32, -1.].into_iter().enumerate() {
        if over[k] >= SOCKET_IN {
            continue;
        }
        let edge = hits(torso, g.arm_y, 0.)
            .into_iter()
            .map(|x| x * side)
            .fold(0., f32::max);
        let joint = edge - over[k]; // the arm's inner edge
        torso.rod(
            v3(side * (edge - 0.35).max(0.), g.arm_y, 0.),
            v3(side * (joint + 0.3), g.arm_y, 0.),
            0.75,
            10,
            col,
        );
    }
}
/// The lowest point of what's been built (the sole of a foot).
pub fn low(b: &Builder) -> f32 {
    b.d.chunks(9).map(|v| v[1]).fold(0., f32::min)
}
fn t(x: f32, y: f32, z: f32) -> M4 {
    M4::t(x, y, z)
}
fn s(x: f32, y: f32, z: f32) -> M4 {
    M4::s(x, y, z)
}
fn mulc(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}
const GLASS: [f32; 3] = [0.08, 0.1, 0.13];
const TUBE: [f32; 3] = [0.06, 0.06, 0.07];
/// The joints are round, so a limb turning about one never shows a box corner cutting through.
fn hinge(b: &mut Builder, at: V3, d: f32, len: f32, col: [f32; 3]) {
    b.cyl(
        t(at.x, at.y, at.z) * M4::rz(PI / 2.) * s(d, len, d),
        col,
        8,
        1.,
    );
}
fn ball(b: &mut Builder, at: V3, d: f32, col: [f32; 3]) {
    b.sphere(t(at.x, at.y, at.z) * M4::s1(d), col, 8, 4);
}

/// Every part of a chassis: legs from its leg type sized by its body plan, body from its style.
/// `detail` above 0 swaps in the chassis's detailed model (`models.rs`).
/// `team` picks the paint: a mech's colour is its side's (`look::TEAM_PAINT`).
pub fn build_mech_parts(gl: &Gl, ch: Ch, detail: u8, team: u8) -> MechParts {
    let paint = crate::look::paint(team);
    let mut p = build_box_parts(gl, ch, paint);
    // Every chassis has its detailed model; the boxes stay for far away and DETAIL 0.
    let model: fn(u8, [f32; 3]) -> crate::models::Parts = match ch {
        Ch::Kestrel => crate::models::barry,
        Ch::Jackal => crate::models::skedaddle,
        Ch::Puncher => crate::models::puncher,
        Ch::Warden => crate::models::slowpoke,
        Ch::Sniper1 => crate::models::larry,
        Ch::Light1 => crate::models::trouble,
        Ch::Hopper => crate::models::oride,
    };
    if detail > 0 {
        let mut d = model(detail, paint);
        // The shoulders sunk into the body (bug 5).
        socket(&mut d.torso, &d.arm, &geo_for(ch), mulc(paint, 0.55));
        // The sole: the foot's lowest point, or a toe's lying flat at its knuckle.
        p.sole = d
            .toes
            .iter()
            .map(|h| h[1] + low(&d.toe1).min(low(&d.toe2)))
            .fold(low(&d.foot), f32::min);
        for (slot, mut b) in [
            (&mut p.hip, d.hip),
            (&mut p.uleg, d.uleg),
            (&mut p.lleg, d.lleg),
            (&mut p.foot, d.foot),
            (&mut p.torso, d.torso),
            (&mut p.arm, d.arm),
        ] {
            gl.free(std::mem::replace(slot, b.upload(gl)));
        }
        for (slot, part) in [(&mut p.barrel, d.barrel), (&mut p.fist, d.fist)] {
            if let Some(mut b) = part {
                if let Some(old) = slot.replace(b.upload(gl)) {
                    gl.free(old);
                }
            }
        }
        p.pods = d.pods.map(|[mut l, mut r]| [l.upload(gl), r.upload(gl)]);
        p.antenna = d.antenna.map(|mut a| a.upload(gl));
        if !d.toes.is_empty() {
            let (mut t1, mut t2) = (d.toe1, d.toe2);
            p.toe1 = Some(t1.upload(gl));
            p.toe2 = Some(t2.upload(gl));
        }
        (p.toes, p.toe_len, p.knee, p.ankle) = (d.toes, d.toe_len, Some(d.knee), Some(d.ankle));
    }
    p
}
fn build_box_parts(gl: &Gl, ch: Ch, paint: [f32; 3]) -> MechParts {
    let c = chassis(ch);
    let g = geo_for(ch);
    let (col, dark, acc) = (paint, mulc(paint, 0.55), c.acc);
    let mut b = Builder::default();
    let (l1, l2) = (g.l1, g.l2);
    let (hip, uleg, lleg, foot, sole) = match c.legs {
        Legs::Forward => {
            let (k2, w) = (l2 / 2.5, g.girth);
            b.cube1(s(2.6 * w, 0.9 * w, 1.6 * w), dark);
            let hip = b.upload(gl);
            b.cube(
                t(0., -l1 / 2., 0.) * s(0.95 * w, l1 + 0.2, 1.25 * w),
                col,
                0.85,
                0.9,
            );
            ball(&mut b, V3::ZERO, 1.3 * w, dark);
            hinge(&mut b, v3(0., -l1, 0.05), 1.4 * w, 1.15 * w, dark);
            let uleg = b.upload(gl);
            b.cube1(t(0., -l2 / 2., -0.1) * s(0.8 * w, l2, 1.05 * w), col);
            b.cube1(
                t(0., -1.1 * k2, -0.65 * w) * s(0.3 * w, 1.8 * k2, 0.3 * w),
                dark,
            );
            ball(&mut b, v3(0., -l2, -0.05), 1.0 * w, dark);
            let lleg = b.upload(gl);
            b.cube(
                t(0., -0.2, 0.35 * w) * s(1.25 * w, 0.4 * w, 2.3 * w),
                dark,
                0.8,
                0.8,
            );
            let sole = low(&b);
            (hip, uleg, lleg, b.upload(gl), sole)
        }
        // Bird legs: an armoured thigh, a slimmer shin with a ram, a three-toed claw with a spur.
        Legs::Reverse => {
            let k2 = l2 / 2.9;
            b.cube1(s(2.8, 0.9, 1.8), dark);
            b.cube1(t(0., -0.1, -0.9) * s(1.4, 0.6, 0.5), col);
            let hip = b.upload(gl);
            b.cube(
                t(0., -l1 / 2., 0.) * s(1.15, l1 + 0.2, 1.45),
                col,
                0.8,
                0.85,
            );
            ball(&mut b, V3::ZERO, 1.5, dark);
            hinge(&mut b, v3(0., -l1, 0.), 1.6, 1.25, dark);
            let uleg = b.upload(gl);
            b.cube(t(0., -l2 / 2., 0.) * s(0.7, l2, 0.9), col, 1.2, 1.15);
            b.cube1(t(0., -1.3 * k2, 0.55) * s(0.28, 2.2 * k2, 0.28), dark);
            ball(&mut b, v3(0., -l2, 0.), 0.95, dark);
            let lleg = b.upload(gl);
            b.cube1(t(0., -0.15, 0.) * s(0.8, 0.5, 0.8), dark);
            b.cube(t(0., -0.32, 1.0) * s(0.38, 0.34, 1.7), dark, 0.7, 0.8);
            for sx in [1., -1.] {
                b.cube(
                    t(sx * 0.42, -0.32, 0.75) * M4::ry(sx * 0.42) * s(0.34, 0.32, 1.45),
                    dark,
                    0.7,
                    0.8,
                );
            }
            b.cube(t(0., -0.32, -0.6) * s(0.3, 0.3, 0.9), dark, 0.7, 0.8);
            let sole = low(&b);
            (hip, uleg, lleg, b.upload(gl), sole)
        }
        // A low armoured hull on four bowed legs: a thigh, a tapering shin, a broad pad of a foot.
        Legs::Quad => {
            b.cube(s(3.4, 1.3, 4.4), col, 0.85, 0.9);
            b.cube(t(0., -0.1, 2.45) * s(2.4, 0.9, 0.7), dark, 0.8, 0.8);
            b.cube1(t(0., 0.15, -2.35) * s(2.6, 1.0, 0.6), dark);
            for sx in [1., -1.] {
                for sz in [1., -1.] {
                    ball(&mut b, v3(sx * 1.45, 0., sz * 1.6), 1.2, acc);
                }
            }
            let hip = b.upload(gl);
            b.cube1(t(0., -l1 / 2., 0.) * s(0.8, l1, 0.9), col);
            hinge(&mut b, v3(0., -l1, 0.), 1.2, 1.05, dark);
            let uleg = b.upload(gl);
            b.cube(t(0., -l2 / 2., 0.) * s(0.55, l2, 0.6), col, 1.45, 1.4);
            ball(&mut b, v3(0., -l2, 0.), 0.8, dark);
            let lleg = b.upload(gl);
            b.cube(t(0., -0.17, 0.) * s(1.15, 0.35, 1.15), dark, 0.75, 0.75);
            let sole = low(&b);
            (hip, uleg, lleg, b.upload(gl), sole)
        }
        // Two long rods folded up over it, a long flat foot.
        Legs::Hop => {
            b.cube1(t(0., 0., -0.6) * s(3.2, 0.6, 0.6), dark);
            let hip = b.upload(gl);
            b.cube1(t(0., -l1 / 2., 0.) * s(0.9, l1, 0.9), acc);
            hinge(&mut b, v3(0., -l1, 0.), 1.35, 1.1, dark);
            let uleg = b.upload(gl);
            b.cube1(t(0., -l2 / 2., 0.) * s(0.75, l2, 0.8), col);
            let lleg = b.upload(gl);
            b.cube1(t(0., -g.ankle + 0.25, 0.6) * s(1.6, 0.5, 3.5), dark);
            let sole = low(&b);
            (hip, uleg, lleg, b.upload(gl), sole)
        }
    };
    b.cube1(s(0.9, 0.12, 0.7), col);
    let plate = b.upload(gl);
    let (mut barrel, mut fist) = (None, None);
    let mut barrel_part = |b: &mut Builder, at: [f32; 3], w: f32, len: f32| {
        b.cube1(t(at[0], at[1], at[2]) * s(w, w, len), dark);
        barrel = Some(b.upload(gl));
    };
    let (mut torso, arm) = match c.style {
        // The mech from the sketch: square torso, domed cockpit, missile pods on the shoulders.
        Style::Reverse => {
            b.cube(t(0., 1.3, 0.) * s(3.2, 2.6, 2.4), col, 0.95, 0.95);
            b.cube(t(0., 2.95, 0.2) * s(1.6, 0.8, 1.5), col, 0.6, 0.6);
            b.cube(t(0., 3.42, 0.2) * s(0.95, 0.25, 0.9), col, 0.55, 0.55);
            b.cube1(t(0., 3.0, 0.92) * s(0.95, 0.26, 0.12), GLASS);
            for sx in [1., -1.] {
                b.cube1(t(sx * 1.75, 3.0, -0.1) * s(1.25, 1.25, 1.45), acc);
                for i in 0..3 {
                    for j in 0..3 {
                        b.cube1(
                            t(
                                sx * 1.75 + (i as f32 - 1.) * 0.34,
                                3.0 + (j as f32 - 1.) * 0.34,
                                0.64,
                            ) * s(0.2, 0.2, 0.06),
                            TUBE,
                        );
                    }
                }
            }
            b.cube1(t(0., 1.0, -1.35) * s(2., 1.6, 0.5), dark);
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.6, 0.1) * s(0.95, 1.8, 1.15), col);
            hinge(&mut b, v3(0., 0.15, 0.), 1.45, 1.2, dark);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -1.15, 1.45], 0.38, 2.3);
            (torso, arm)
        }
        // The quadruped's turret: cockpit at the front, an ANGRY BEES box on top.
        Style::Quad => {
            b.cube(t(0., 0.7, 0.) * s(2.7, 1.4, 2.5), col, 0.85, 0.85);
            b.cube1(t(0., 0.85, 1.3) * s(1.5, 0.5, 0.25), GLASS);
            b.cube1(t(0., 1.75, -0.3) * s(1.8, 0.75, 1.5), acc);
            for i in 0..4 {
                for j in 0..2 {
                    b.cube1(
                        t((i as f32 - 1.5) * 0.4, 1.6 + j as f32 * 0.3, 0.46) * s(0.22, 0.22, 0.06),
                        TUBE,
                    );
                }
            }
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.35, 0.2) * s(0.8, 1.1, 1.6), col);
            hinge(&mut b, V3::ZERO, 1.1, 0.9, dark);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -0.5, 1.6], 0.36, 2.4);
            (torso, arm)
        }
        // PURPLE PUNCHER: wider than tall, fridge shoulders, a cockpit slit under a flat head, short
        // thick arms, and two oversized yellow fists that read as fists from 400 m.
        Style::Puncher => {
            b.cube(t(0., 1.2, 0.) * s(4.6, 2.4, 3.0), col, 0.92, 0.9);
            for sx in [1., -1.] {
                b.cube(t(sx * 2.45, 1.75, -0.05) * s(1.5, 1.7, 2.3), dark, 0.9, 0.9);
            }
            b.cube(t(0., 2.62, 0.25) * s(1.9, 0.45, 1.6), col, 0.85, 0.85);
            b.cube1(t(0., 1.8, 1.52) * s(2.4, 0.26, 0.08), GLASS);
            b.cube1(t(0., 0.95, -1.75) * s(2.8, 1.6, 0.6), dark);
            b.cube1(t(-0.9, 0.9, 1.75) * s(0.42, 0.42, 1.2), dark);
            b.cube1(t(-1.25, 2.55, 0.1) * s(1.0, 0.7, 1.2), acc);
            for i in 0..3 {
                for j in 0..2 {
                    b.cube1(
                        t(-1.25 + (i as f32 - 1.) * 0.28, 2.42 + j as f32 * 0.28, 0.72)
                            * s(0.18, 0.18, 0.06),
                        TUBE,
                    );
                }
            }
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.55, 0.1) * s(1.35, 1.5, 1.45), col);
            hinge(&mut b, v3(0., 0.15, 0.), 1.8, 1.6, dark);
            let arm = std::mem::take(&mut b);
            b.cube(t(0., -1.75, 0.3) * s(1.65, 1.5, 1.7), acc, 0.95, 0.95);
            for i in 0..4 {
                b.cube1(
                    t((i as f32 - 1.5) * 0.4, -2.55, 0.35) * s(0.34, 0.22, 1.5),
                    mulc(acc, 0.75),
                );
            }
            b.cube1(t(0.95, -1.6, 0.75) * s(0.35, 0.8, 0.6), mulc(acc, 0.85));
            fist = Some(b.upload(gl));
            (torso, arm)
        }
        // BIG TROUBLE: a narrow torso with one eye slit, a little fin, a RATATAT stub, small arms.
        Style::Light1 => {
            b.cube(t(0., 1.1, 0.) * s(2.2, 2.0, 2.0), col, 0.85, 0.8);
            b.cube1(t(0., 1.55, 1.02) * s(1.3, 0.18, 0.06), GLASS);
            b.cube(t(0., 2.3, -0.25) * s(0.28, 0.6, 1.3), acc, 0.6, 0.7);
            b.cube1(t(0., 0.9, -1.15) * s(1.4, 1.2, 0.4), dark);
            b.cube1(t(-0.7, 0.8, 1.2) * s(0.22, 0.22, 0.9), dark);
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.45, 0.05) * s(0.7, 1.2, 0.85), col);
            hinge(&mut b, v3(0., 0.1, 0.), 1.05, 0.9, dark);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -0.85, 1.1], 0.3, 1.6);
            (torso, arm)
        }
        // LONG LARRY: a slim torso with a visor, a tall sensor mast with a dish, slim arms.
        Style::Sniper1 => {
            b.cube(t(0., 1.25, 0.) * s(2.6, 2.3, 2.3), col, 0.85, 0.85);
            b.cube1(t(0., 1.95, 1.17) * s(1.4, 0.45, 0.1), GLASS);
            b.cube1(t(0.7, 3.4, -0.5) * s(0.18, 2.3, 0.18), dark);
            b.cube1(t(0.7, 4.6, -0.5) * s(0.7, 0.22, 0.7), acc);
            b.cube1(t(0.7, 4.0, -0.3) * s(0.55, 0.55, 0.1), acc);
            b.cube1(t(0., 1.0, -1.3) * s(1.8, 1.4, 0.5), dark);
            b.cube1(t(-0.9, 1.3, 1.3) * s(0.25, 0.25, 0.7), dark);
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.55, 0.1) * s(0.8, 1.6, 1.0), col);
            hinge(&mut b, v3(0., 0.15, 0.), 1.3, 1.05, acc);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -1.0, 1.5], 0.34, 2.4);
            (torso, arm)
        }
        // ORIDE: a low tub, a face tipped up at the front of it.
        Style::Hop => {
            b.cube1(s(2.9, 1.5, 3.6), col);
            b.cube1(t(0., 0.4, 1.75) * M4::rx(-0.5) * s(2.1, 1.5, 0.9), col);
            b.cube1(t(0., 1.4, 1.7) * M4::rx(-0.35) * s(2.2, 0.22, 0.9), acc);
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.6, 0.6) * M4::rx(-0.75) * s(0.4, 1.7, 0.4), dark);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -1.2, 1.7], 0.4, 1.4);
            (torso, arm)
        }
        Style::Forward => {
            b.cube(t(0., 1.3, 0.) * s(3.4, 2.6, 2.6), col, 0.85, 0.8);
            b.cube(t(0., 2.15, 1.3) * s(1.6, 0.9, 1.), GLASS, 0.75, 0.6);
            b.cube1(t(1.25, 2.85, -0.2) * s(1.15, 0.7, 1.6), acc);
            b.cube1(t(-1.25, 2.85, -0.2) * s(1.15, 0.7, 1.6), acc);
            b.cube1(t(0., 1.0, -1.5) * s(2., 1.6, 0.6), dark);
            let torso = std::mem::take(&mut b);
            b.cube1(t(0., -0.6, 0.1) * s(0.95, 1.8, 1.15), col);
            hinge(&mut b, v3(0., 0.15, 0.), 1.5, 1.25, acc);
            let arm = std::mem::take(&mut b);
            barrel_part(&mut b, [0., -1.15, 1.45], 0.38, 2.3);
            (torso, arm)
        }
    };
    // The shoulders sunk into the body (bug 5).
    socket(&mut torso, &arm, &g, dark);
    let (torso, mut arm) = (torso.upload(gl), arm);
    let arm = arm.upload(gl);
    // A wreck: a flattened, scorched torso and hip, lying there.
    let (dim, dk) = (mulc(col, 0.5), mulc(col, 0.35));
    b.cube(t(0., 0.9, 0.) * s(3.4, 1.6, 3.0), dim, 0.8, 0.8);
    b.cube1(t(0., 0.5, -1.6) * s(2.8, 1.0, 1.8), dk);
    b.cube1(t(1.2, 0.4, 1.4) * M4::ry(0.5) * s(0.8, 0.8, 1.8), dk);
    let wreck = b.upload(gl);
    MechParts {
        hip,
        uleg,
        lleg,
        foot,
        plate,
        torso,
        arm,
        barrel,
        fist,
        wreck,
        pods: None,
        antenna: None,
        toe1: None,
        toe2: None,
        toes: &[],
        toe_len: 0.,
        knee: None,
        ankle: None,
        sole,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fx {
    Rod,
    Puff,
    DustPuff,
    Shard,
    Rock,
    Cube,
    Tetra,
    Spark,
    Ring,
    Star,
    Chunk,
    Flat,
    Missile,
    Bolt,
    Beam,
    Disc,
}
pub const FX_ALL: [Fx; 16] = [
    Fx::Rod,
    Fx::Puff,
    Fx::DustPuff,
    Fx::Shard,
    Fx::Rock,
    Fx::Cube,
    Fx::Tetra,
    Fx::Spark,
    Fx::Ring,
    Fx::Star,
    Fx::Chunk,
    Fx::Flat,
    Fx::Missile,
    Fx::Bolt,
    Fx::Beam,
    Fx::Disc,
];
/// Effects are solids: each kind has a shape that reads at a glance.
pub fn build_effect(gl: &Gl, k: Fx) -> Mesh {
    let mut b = Builder::default();
    let o = Some(V3::ZERO);
    match k {
        // A unit rod (radius 0.5, -0.5..0.5 along y): the live pistons.
        Fx::Rod => b.cyl(M4::ID, W, 12, 1.),
        // Smoke: a soft lump of faces, more round than not.
        Fx::Puff => b.lump(M4::ID, W, 1, 0.22, 1.),
        // Dust: the same, squashed down onto the ground.
        Fx::DustPuff => b.lump(s(1.7, 0.55, 1.7), W, 1, 0.25, 2.),
        // Flame: a tall jagged tongue, few faces.
        Fx::Shard => b.lump(t(0., 0.25, 0.) * s(0.55, 1.5, 0.55), W, 0, 0.45, 3.),
        // Debris: a craggy rock, a dozen-odd faces.
        Fx::Rock => b.lump(s(1.1, 0.8, 0.95), W, 0, 0.5, 4.),
        Fx::Cube => b.cube1(M4::ID, W),
        Fx::Flat => b.cube1(s(1.6, 0.35, 1.6), W),
        Fx::Chunk => b.cube(M4::ID, W, 0.6, 0.7),
        Fx::Tetra => {
            let (a, p, q, r) = (
                v3(0., 0.6, 0.),
                v3(-0.5, -0.3, 0.45),
                v3(0.5, -0.3, 0.45),
                v3(0., -0.3, -0.55),
            );
            for (x, y, z) in [(a, p, q), (a, q, r), (a, r, p), (p, r, q)] {
                b.tri(x, y, z, W, o, false);
            }
        }
        Fx::Spark => b.cube1(s(0.16, 0.16, 1.), W),
        Fx::Bolt => b.sphere(M4::ID, W, 8, 4),
        Fx::Missile => {
            b.cyl(M4::rx(PI / 2.) * s(0.5, 1.4, 0.5), W, 6, 1.);
            b.cyl(t(0., 0., 1.) * M4::rx(PI / 2.) * s(0.5, 0.6, 0.5), W, 6, 0.);
        }
        Fx::Beam => b.cube1(t(0., 0.5, 0.), W), // a unit box from y 0 to 1: beam_mat lays it from a to b
        Fx::Ring | Fx::Disc => {
            let (n, inner) = (16, if k == Fx::Ring { 0.82 } else { 0. });
            for i in 0..n {
                let (a0, a1) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
                let (p0, p1) = (v3(a0.sin(), 0., a0.cos()), v3(a1.sin(), 0., a1.cos()));
                if inner > 0. {
                    b.tri(p0, p1, p1 * inner, W, None, true);
                    b.tri(p0, p1 * inner, p0 * inner, W, None, true);
                } else {
                    b.tri(p0, p1, V3::ZERO, W, None, true);
                }
            }
        }
        Fx::Star => {
            let n = 7;
            for i in 0..n {
                let f = |k: f32, r: f32| {
                    let a = k / n as f32 * TAU;
                    v3(a.sin() * r, a.cos() * r, 0.)
                };
                let (p, q, r) = (
                    f(i as f32, 0.35),
                    f(i as f32 + 0.5, 1.),
                    f(i as f32 + 1., 0.35),
                );
                b.tri(p, q, r, W, None, false);
                b.tri(r, q, p, W, None, false);
                b.tri(V3::ZERO, p, r, W, None, false);
                b.tri(V3::ZERO, r, p, W, None, false);
            }
        }
    }
    b.upload(gl)
}
pub const TER_CHUNKS: usize = 4;
/// One chunk of the ground: each cell two triangles with the same split `height` samples,
/// coloured by height and slope, with a little grain so flats aren't one slab.
pub fn build_terrain_chunk(gl: &Gl, ter: &Terrain, cx: usize, cz: usize, pal: &PalDef) -> Mesh {
    let mut b = Builder::default();
    let (cw, chh) = (ter.nx / TER_CHUNKS, ter.nz / TER_CHUNKS);
    for j in cz * chh..(cz + 1) * chh {
        for i in cx * cw..(cx + 1) * cw {
            let (x0, z0) = (-ter.hx + i as f32 * CELL, -ter.hz + j as f32 * CELL);
            let (x1, z1) = (x0 + CELL, z0 + CELL);
            let (a, bb, c, d) = (
                v3(x0, ter.at(i, j), z0),
                v3(x1, ter.at(i + 1, j), z0),
                v3(x0, ter.at(i, j + 1), z1),
                v3(x1, ter.at(i + 1, j + 1), z1),
            );
            for (k, tri) in [[a, bb, c], [d, c, bb]].iter().enumerate() {
                let mut n = (tri[1] - tri[0]).cross(tri[2] - tri[0]).norm();
                if n.y < 0. {
                    n = -n;
                }
                let u = clamp((tri[0].y + tri[1].y + tri[2].y) / 3. / 230., 0., 1.);
                let slope = 1. - n.y;
                let h = (i as f32 * 12.9898 + j as f32 * 78.233 + k as f32 * 3.7).sin() * 43758.547;
                let grain = (h - h.floor()) * 0.08 - 0.04;
                let mut col = [0.; 3];
                for q in 0..3 {
                    let base = if u < 0.5 {
                        lerp(pal.low[q], pal.mid[q], u * 2.)
                    } else {
                        lerp(pal.mid[q], pal.high[q], (u - 0.5) * 2.)
                    };
                    col[q] = clamp(
                        lerp(base, pal.rock[q], smooth((slope - 0.25) / 0.3)) * (1. + grain),
                        0.,
                        1.,
                    );
                }
                b.tri(tri[0], tri[1], tri[2], col, None, true);
            }
        }
    }
    b.upload(gl)
}
pub fn build_sky(gl: &Gl) -> Mesh {
    let mut b = Builder::default();
    b.sphere(M4::s1(2.), W, 16, 8);
    b.upload(gl)
}
