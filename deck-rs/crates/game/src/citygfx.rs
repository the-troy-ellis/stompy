//! The cities' cranes (docs/specs/10-city.md): a lattice mast planted beside the camp, a jib that
//! slews to follow its trolley, a counter-jib with its weight, a cab, the trolley, the cable and
//! the hook block. Flat polygons in the city's paint, the lattice darker. Built once a side.
use crate::gl::{Gl, Mesh};
use crate::mesh::Builder;
use stompy_sim::city::{MAST_H, REACH};
use stompy_sim::math::*;

pub struct CraneMeshes {
    /// Per side (0 yours, 1 theirs): the mast (from its foot), the jib with its counter-jib, cab
    /// and head (from the mast's top, pointing along +z).
    pub mast: [Mesh; 2],
    pub jib: [Mesh; 2],
    pub trolley: Mesh,
    pub hook: Mesh,
    /// A unit cylinder, stretched each frame from the trolley to the hook.
    pub cable: Mesh,
}

fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(1.))
}
/// A face of lattice between two posts, `a0`-`a1` and `b0`-`b1`, zigzag braces `step` apart.
fn lattice(b: &mut Builder, a0: V3, a1: V3, b0: V3, b1: V3, n: usize, d: f32, col: [f32; 3]) {
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let (p, q) = (a0 + (a1 - a0) * t0, b0 + (b1 - b0) * t1);
        let (p, q) = if k % 2 == 0 {
            (p, q)
        } else {
            (b0 + (b1 - b0) * t0, a0 + (a1 - a0) * t1)
        };
        b.rod(p, q, d, 3, col);
    }
}
pub fn mast(paint: [f32; 3]) -> Builder {
    let (dark, s) = (shade(paint, 0.55), 1.2);
    let mut b = Builder::default();
    let c = [v3(-s, 0., -s), v3(s, 0., -s), v3(s, 0., s), v3(-s, 0., s)];
    let up = v3(0., MAST_H, 0.);
    for p in c {
        b.rod(p, p + up, 0.35, 4, paint);
    }
    let n = (MAST_H / 4.) as usize;
    for k in 0..4 {
        let (p, q) = (c[k], c[(k + 1) % 4]);
        lattice(&mut b, p, p + up, q, q + up, n, 0.16, dark);
    }
    // A foot of concrete it is planted in.
    b.cube1(M4::t(0., 0.4, 0.) * M4::s(5., 1.2, 5.), [0.5, 0.48, 0.45]);
    b
}
pub fn jib(paint: [f32; 3]) -> Builder {
    let dark = shade(paint, 0.55);
    let mut b = Builder::default();
    let len = REACH + 3.;
    // The jib: a triangular truss out along +z.
    let (l, r, t) = (v3(-0.9, 0., 0.), v3(0.9, 0., 0.), v3(0., 1.8, 0.));
    let out = v3(0., 0., len);
    for p in [l, r, t] {
        b.rod(p, p + out, 0.28, 4, paint);
    }
    let n = (len / 3.) as usize;
    lattice(&mut b, l, l + out, t, t + out, n, 0.12, dark);
    lattice(&mut b, r, r + out, t, t + out, n, 0.12, dark);
    // The counter-jib behind, flat, and its weight.
    let back = v3(0., 0., -16.);
    for p in [l, r] {
        b.rod(p, p + back, 0.28, 4, paint);
    }
    lattice(&mut b, l, l + back, r, r + back, 6, 0.12, dark);
    b.cube1(
        M4::t(0., -0.6, -14.) * M4::s(3.2, 2.6, 3.),
        [0.42, 0.42, 0.4],
    );
    // The head over the mast, and the ties from it to the jib and the counter-jib.
    let head = v3(0., 9., 0.);
    for p in [
        v3(-1.1, 0., -1.1),
        v3(1.1, 0., -1.1),
        v3(1.1, 0., 1.1),
        v3(-1.1, 0., 1.1),
    ] {
        b.rod(p, head, 0.3, 4, paint);
    }
    b.rod(head, t + v3(0., 0., len * 0.62), 0.1, 3, dark);
    b.rod(head, v3(0., 0.3, -15.), 0.1, 3, dark);
    // The cab, under the jib's root, its window dark.
    b.cube1(M4::t(1.9, -1.4, 1.2) * M4::s(2.2, 2.4, 2.6), paint);
    b.cube1(
        M4::t(1.95, -1.1, 2.5) * M4::s(1.8, 1.1, 0.1),
        [0.08, 0.1, 0.14],
    );
    b
}
pub fn trolley() -> Builder {
    let mut b = Builder::default();
    let grey = [0.32, 0.32, 0.34];
    b.cube1(M4::t(0., -0.4, 0.) * M4::s(2.4, 0.7, 2.0), grey);
    for x in [-1.25, 1.25] {
        for z in [-0.6, 0.6] {
            b.cube1(
                M4::t(x, 0.05, z) * M4::s(0.25, 0.5, 0.5),
                [0.15, 0.15, 0.16],
            );
        }
    }
    b
}
/// The hook block (its top at 0, the hook below): yellow and black, so it reads from above.
pub fn hook() -> Builder {
    let mut b = Builder::default();
    let (yel, blk) = ([0.92, 0.72, 0.12], [0.08, 0.08, 0.09]);
    b.cube(M4::t(0., -0.6, 0.) * M4::s(1.5, 1.2, 0.8), yel, 0.7, 1.);
    b.cube1(M4::t(0., -0.75, 0.) * M4::s(1.55, 0.3, 0.85), blk);
    b.rod(
        v3(0., -1.2, 0.),
        v3(0., -1.9, 0.),
        0.25,
        4,
        [0.3, 0.3, 0.32],
    );
    b.rod(
        v3(0., -1.9, 0.),
        v3(0.45, -2.2, 0.),
        0.22,
        4,
        [0.3, 0.3, 0.32],
    );
    b.rod(
        v3(0.45, -2.2, 0.),
        v3(0.4, -1.8, 0.),
        0.2,
        4,
        [0.3, 0.3, 0.32],
    );
    b
}
pub fn build(gl: &Gl) -> CraneMeshes {
    let p = [0, 1].map(|t| crate::look::paint(t as u8));
    let mut cable = Builder::default();
    cable.cyl(M4::ID, [0.12, 0.12, 0.13], 4, 1.);
    CraneMeshes {
        mast: p.map(|c| mast(c).upload(gl)),
        jib: p.map(|c| jib(c).upload(gl)),
        trolley: trolley().upload(gl),
        hook: hook().upload(gl),
        cable: cable.upload(gl),
    }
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
    #[test]
    fn a_crane_stays_in_budget() {
        // There are only a few, but they're big and always in view from above.
        let p = crate::look::paint(0);
        let t = mast(p).tris() + jib(p).tris() + trolley().tris() + hook().tris();
        assert!(t < 3000, "{t} triangles");
    }
}
