//! The cities' cranes (docs/specs/10-city.md). Not a construction crane (the owner, 2026-12-01:
//! "That crane looks too human like"): a giant robot's limb planted in the city, on a turret
//! that turns to follow the trolley's point, bending at its joints as it reaches out and in
//! (two-bone IK to the point the sim's trolley is at). Two shapes to choose from:
//!
//! - 0, the arm: an upper arm with its piston, a forearm, and a wrist with one teal eye looking
//!   down at the claw;
//! - 1, the neck: a neck of plates and a head at its end, peering down with two teal eyes.
//!
//! Either way the cable drops from the tip to a three-fingered claw (open, or closed on a
//! boulder). In the city's paint, the joints darker. Built once a side.
use crate::gl::{Gl, Mesh};
use crate::mesh::Builder;
use std::f32::consts::{FRAC_PI_2, TAU};
use stompy_sim::city::MAST_H;
use stompy_sim::math::*;

/// The shapes, for `--crane-shape` and DEVELOPER (placeholders: the owner names the one kept).
pub const SHAPES: usize = 2;
pub const SHAPE_NAMES: [&str; SHAPES] = ["ARM", "NECK"];
/// The shoulder's height over the foot, and the two bones' lengths (m).
pub const SHOULDER: f32 = 9.;
pub const L1: f32 = 36.;
pub const L2: f32 = 36.;

pub struct CraneMeshes {
    /// Per side (0 yours, 1 theirs): the plinth (fixed), the turret (turns), and per shape the
    /// upper bone and the lower (each along +y from its joint), and the tip (wrist or head).
    pub plinth: [Mesh; 2],
    pub turret: [Mesh; 2],
    pub upper: [[Mesh; 2]; SHAPES],
    pub lower: [[Mesh; 2]; SHAPES],
    pub tip: [[Mesh; 2]; SHAPES],
    /// The claw, open and closed (its top at 0); and a unit cylinder for the cable.
    pub claw: [Mesh; 2],
    pub cable: Mesh,
}

fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(1.))
}
const DARK: [f32; 3] = [0.1, 0.1, 0.12];
const STEEL: [f32; 3] = [0.34, 0.34, 0.37];
/// A joint: a short drum across x at `at`.
fn drum(b: &mut Builder, at: V3, r: f32, w: f32, col: [f32; 3]) {
    b.cyl(
        M4::t(at.x, at.y, at.z) * M4::rz(FRAC_PI_2) * M4::s(r * 2., w, r * 2.),
        col,
        8,
        1.,
    );
}
/// An eye socket on a face at `at`, facing `dir` (a unit cylinder's axis), `r` across.
fn socket(b: &mut Builder, at: V3, rot: M4, r: f32) {
    b.cyl(
        M4::t(at.x, at.y, at.z) * rot * M4::s(r * 2., 0.3, r * 2.),
        DARK,
        8,
        1.,
    );
}

pub fn plinth() -> Builder {
    let mut b = Builder::default();
    let stone = [0.5, 0.48, 0.45];
    b.cyl(M4::t(0., 1., 0.) * M4::s(13., 2., 13.), stone, 10, 0.9);
    b.cyl(
        M4::t(0., 2.8, 0.) * M4::s(9.5, 1.6, 9.5),
        shade(stone, 0.8),
        10,
        0.95,
    );
    b
}
/// The turret, from the plinth's top (3.6 m) to the shoulder, which it carries; its weight behind.
pub fn turret(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    b.cyl(M4::t(0., 5.2, 0.) * M4::s(7.5, 3.2, 7.5), paint, 10, 0.85);
    b.cube1(M4::t(0., 7.6, -3.6) * M4::s(5.6, 2.6, 3.4), STEEL);
    // The shoulder's yoke: two cheeks either side of the bone.
    for x in [-1.9, 1.9] {
        b.cube(M4::t(x, 8.2, 0.) * M4::s(0.8, 4.2, 4.), dark, 1., 0.7);
    }
    drum(&mut b, v3(0., SHOULDER, 0.), 1.5, 4.6, DARK);
    b
}
/// A bone along +y, 0 to `len`: shape 0 a beam with a piston along its back; shape 1 a stack of
/// plates on a spine, turned a little each, like a neck.
pub fn bone(shape: usize, len: f32, paint: [f32; 3], first: bool) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    if shape == 0 {
        let w = if first { 2.8 } else { 2.2 };
        b.cube(
            M4::t(0., len * 0.5, 0.) * M4::s(w, len - 2., w * 0.85),
            paint,
            0.8,
            0.8,
        );
        // A dark plate down its spine, and the piston that works the joint.
        b.cube1(
            M4::t(0., len * 0.5, w * 0.45) * M4::s(w * 0.5, len * 0.7, 0.2),
            dark,
        );
        b.rod(
            v3(0., 3., -w * 0.7),
            v3(0., len * 0.62, -w * 0.7),
            0.9,
            6,
            STEEL,
        );
        b.rod(
            v3(0., len * 0.6, -w * 0.7),
            v3(0., len - 3., -w * 0.55),
            0.45,
            6,
            [0.7, 0.7, 0.72],
        );
        drum(&mut b, v3(0., len, 0.), w * 0.55, w + 0.6, DARK);
    } else {
        b.rod(v3(0., 0., 0.), v3(0., len, 0.), 0.7, 6, DARK);
        let n = 9;
        for k in 0..n {
            let y = (k as f32 + 0.5) * len / n as f32;
            let s = if first { 2.8 } else { 2.3 } * (1. - 0.15 * k as f32 / n as f32);
            let col = if k % 2 == 0 { paint } else { dark };
            b.cube(
                M4::t(0., y, 0.) * M4::ry(k as f32 * 0.35) * M4::s(s, len / n as f32 * 0.62, s),
                col,
                0.85,
                0.85,
            );
        }
        drum(&mut b, v3(0., len, 0.), 1.1, 2.6, DARK);
    }
    b
}
/// The tip, in the turret's frame (x across, y up, z out along the reach) at the bone's end; the
/// cable drops from its underside at (0, -`HANG`, 0). Shape 0 a wrist with a pulley and one eye
/// looking down at the claw; shape 1 a head peering down.
pub const HANG: f32 = 1.6;
pub fn tip(shape: usize, paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    if shape == 0 {
        b.cube(M4::t(0., 0.2, 0.) * M4::s(3.2, 2.6, 3.4), paint, 0.8, 0.8);
        b.cube1(M4::t(0., -0.9, 0.) * M4::s(2.2, 0.8, 2.6), dark);
        drum(&mut b, v3(0., -HANG + 0.2, 0.), 0.6, 1.2, STEEL);
        socket(&mut b, v3(0., -0.2, 1.75), M4::rx(FRAC_PI_2 + 0.5), 1.);
    } else {
        // A head: a broad box, a brow over the eyes, a jaw the cable comes out of.
        b.cube(M4::t(0., 0.6, 0.8) * M4::s(6., 3.6, 5.2), paint, 0.85, 0.9);
        b.cube1(M4::t(0., 2.1, 3.1) * M4::s(6.2, 0.7, 1.0), dark);
        b.cube(M4::t(0., -1.2, 0.6) * M4::s(4., 1.2, 4.), dark, 0.8, 0.8);
        b.rod(v3(1.8, 2.4, -0.6), v3(2.6, 5.2, -1.2), 0.25, 4, STEEL);
        for x in [-1.4, 1.4] {
            socket(&mut b, v3(x, 0.7, 3.4), M4::rx(FRAC_PI_2 + 0.35), 0.9);
        }
    }
    b
}
/// Where the tip's teal pupils are, in its frame (as `tip` puts the sockets): discs facing the
/// way the sockets do, a little in front of them.
pub fn tip_pupils(shape: usize) -> Vec<M4> {
    let disc = |x: f32, y: f32, z: f32, tilt: f32, r: f32| {
        let n = v3(0., -(tilt.sin()), tilt.cos());
        M4::t(x + n.x * 0.17, y + n.y * 0.17, z + n.z * 0.17)
            * M4::rx(FRAC_PI_2 + tilt)
            * M4::s(r, 1., r)
    };
    if shape == 0 {
        vec![disc(0., -0.2, 1.75, 0.5, 0.55)]
    } else {
        vec![
            disc(-1.4, 0.7, 3.4, 0.35, 0.42),
            disc(1.4, 0.7, 3.4, 0.35, 0.42),
        ]
    }
}
/// Three fingers round a hub, open or closed on something.
pub fn claw(closed: bool, paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    b.cyl(
        M4::t(0., -0.5, 0.) * M4::s(2.4, 1.0, 2.4),
        shade(paint, 0.55),
        8,
        0.8,
    );
    b.rod(v3(0., 0.2, 0.), v3(0., -0.1, 0.), 0.6, 6, STEEL);
    let (knuckle, end) = if closed { (1.9, 0.7) } else { (2.3, 2.0) };
    for k in 0..3 {
        let a = k as f32 / 3. * TAU;
        let (s, c) = (a.sin(), a.cos());
        let p0 = v3(s * 0.9, -0.8, c * 0.9);
        let p1 = v3(s * knuckle, -2.0, c * knuckle);
        let p2 = v3(s * end, -3.4, c * end);
        b.rod(p0, p1, 0.45, 4, paint);
        b.rod(p1, p2, 0.38, 4, paint);
        b.cube1(M4::t(p1.x, p1.y, p1.z) * M4::s1(0.6), DARK);
    }
    b
}
pub fn build(gl: &Gl) -> CraneMeshes {
    let p = [0, 1].map(|t| crate::look::paint(t as u8));
    let mut cable = Builder::default();
    cable.cyl(M4::ID, [0.12, 0.12, 0.13], 4, 1.);
    let per =
        |f: &dyn Fn(usize, [f32; 3]) -> Builder| [0, 1].map(|s| p.map(|c| f(s, c).upload(gl)));
    CraneMeshes {
        plinth: [plinth().upload(gl), plinth().upload(gl)],
        turret: p.map(|c| turret(c).upload(gl)),
        upper: per(&|s, c| bone(s, L1, c, true)),
        lower: per(&|s, c| bone(s, L2, c, false)),
        tip: per(&|s, c| tip(s, c)),
        claw: [false, true].map(|k| claw(k, [0.92, 0.72, 0.12]).upload(gl)),
        cable: cable.upload(gl),
    }
}

/// The limb's pose for a tip `out` m from the foot horizontally and at the crane's height: the
/// elbow (in the turret's plane: out along the reach, up) for the shoulder and tip given.
pub fn elbow(out: f32) -> (V3, V3, V3) {
    let s = v3(0., SHOULDER, 0.);
    let t = v3(0., MAST_H + HANG, out);
    let to = t - s;
    let d = clamp(to.len(), (L1 - L2).abs() + 0.1, L1 + L2 - 0.1);
    let base = to.y.atan2(to.z);
    let a = ((L1 * L1 + d * d - L2 * L2) / (2. * L1 * d))
        .clamp(-1., 1.)
        .acos();
    let up = base + a; // the elbow bends up, over the line from shoulder to tip
    let e = s + v3(0., up.sin() * L1, up.cos() * L1);
    (s, e, t)
}
/// A frame at `o` whose +y runs along `dir` and whose x is `across` (both unit).
pub fn along(o: V3, dir: V3, across: V3) -> M4 {
    let z = across.cross(dir).norm();
    M4([
        across.x, across.y, across.z, 0., dir.x, dir.y, dir.z, 0., z.x, z.y, z.z, 0., o.x, o.y,
        o.z, 1.,
    ])
}
/// A unit cylinder's matrix, `d` across, from `a` to `b` (as `Builder::rod` makes one).
pub fn rod_m(a: V3, b: V3, d: f32) -> M4 {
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
    M4([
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
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use stompy_sim::city::{NEAR, REACH};
    #[test]
    fn a_crane_stays_in_budget() {
        // There are only a few, but they're big and always in view from above.
        let p = crate::look::paint(0);
        for s in 0..SHAPES {
            let t = plinth().tris()
                + turret(p).tris()
                + bone(s, L1, p, true).tris()
                + bone(s, L2, p, false).tris()
                + tip(s, p).tris()
                + claw(false, p).tris();
            assert!(t < 3000, "{}: {t} triangles", SHAPE_NAMES[s]);
        }
    }
    #[test]
    fn the_limb_reaches_the_trolley_everywhere_it_runs() {
        for k in 0..=20 {
            let out = NEAR + (REACH - NEAR) * k as f32 / 20.;
            let (s, e, t) = elbow(out);
            assert!(((e - s).len() - L1).abs() < 1e-3);
            assert!(
                ((t - e).len() - L2).abs() < 0.05,
                "{out}: {}",
                (t - e).len()
            );
            assert!(e.y > s.y, "the elbow is up, not dragging on the ground");
        }
    }
}
