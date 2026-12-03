//! The cities' furnaces, surgeons and buildings (docs/specs/13-furnace-and-surgeon.md).
//!
//! - **The furnace**: a squat drum of riveted plate with a ramp round half of it up to the mouth
//!   on top, which glows (`mouth`, drawn lit by the metal in it) with a flame in the city's colour.
//! - **The surgeon**: a column out of the furnace, the crane's NECK head on top looking at the
//!   gaze, and three ARM arms (the crane's limb, two bones each) ending in a print nozzle, bent by
//!   two-bone IK to the tips the sim moves (`print::Arm`).
//! - **The temple**: a stepped hall of three tiers, its door on the front.
//! - **A home** of one to three storeys, in its patron's image (`docs/specs/08-buildings.md`):
//!   the bottom storey on stubby legs, the top one its head with a teal eye.
//!
//! In the city's paint, the joints darker. Built once a side.
use crate::gl::{Gl, Mesh};
use crate::mesh::Builder;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use stompy_sim::city::{FURNACE_H, FURNACE_R, MOUTH_R, RAMP_R};
use stompy_sim::math::*;
use stompy_sim::print::{HOME_W, STOREY_H, TEMPLE_R};

/// An arm's two bones (m).
pub const L1: f32 = 36.;
pub const L2: f32 = 30.;
/// The nozzle hangs this far under the arm's end (the sim's tip is the nozzle's point).
pub const NOZZLE: f32 = 2.4;

pub struct CityMeshes {
    /// Per side (0 yours, 1 theirs).
    pub furnace: [Mesh; 2],
    pub column: [Mesh; 2],
    pub head: [Mesh; 2],
    pub upper: [Mesh; 2],
    pub lower: [Mesh; 2],
    pub nozzle: [Mesh; 2],
    pub temple: [Mesh; 2],
    /// A home of 1, 2 and 3 storeys.
    pub home: [[Mesh; 2]; 3],
    /// The mouth's molten pool (drawn glowing), a flame's tongue (a cone), a lit window, a
    /// stake with its flag, and a unit cylinder for the tubes.
    pub mouth: Mesh,
    pub flame: Mesh,
    pub window: Mesh,
    pub stake: [Mesh; 2],
    pub pipe: Mesh,
}

fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(1.))
}
const DARK: [f32; 3] = [0.1, 0.1, 0.12];
const STEEL: [f32; 3] = [0.34, 0.34, 0.37];
const PLATE: [f32; 3] = [0.42, 0.38, 0.34];
/// A joint: a short drum across x at `at`.
fn drum(b: &mut Builder, at: V3, r: f32, w: f32, col: [f32; 3]) {
    b.cyl(
        M4::t(at.x, at.y, at.z) * M4::rz(FRAC_PI_2) * M4::s(r * 2., w, r * 2.),
        col,
        8,
        1.,
    );
}
/// An eye socket on a face at `at`, `r` across.
fn socket(b: &mut Builder, at: V3, rot: M4, r: f32) {
    b.cyl(
        M4::t(at.x, at.y, at.z) * rot * M4::s(r * 2., 0.3, r * 2.),
        DARK,
        8,
        1.,
    );
}

/// The furnace, its foot at 0 (and a skirt below, for slopes): the drum, bands in the city's
/// paint, rivets, the rim, and the ramp round half of it from the yard's side (-z) to the top.
pub fn furnace(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let h = FURNACE_H + 3.;
    b.cyl(
        M4::t(0., FURNACE_H - h * 0.5, 0.) * M4::s(FURNACE_R * 2., h, FURNACE_R * 2.),
        PLATE,
        16,
        1.,
    );
    for y in [2.5, 6.5] {
        b.cyl(
            M4::t(0., y, 0.) * M4::s(FURNACE_R * 2.1, 0.9, FURNACE_R * 2.1),
            paint,
            16,
            1.,
        );
    }
    // Rivets round the bands.
    for k in 0..24 {
        let a = k as f32 / 24. * TAU;
        for y in [3.4, 7.4] {
            let at = v3(a.sin(), 0., a.cos()) * (FURNACE_R + 0.05);
            b.cube1(
                M4::t(at.x, y, at.z) * M4::ry(a) * M4::s1(0.35),
                shade(PLATE, 0.6),
            );
        }
    }
    // The rim, a dark lip round the mouth.
    b.cyl(
        M4::t(0., FURNACE_H + 0.3, 0.) * M4::s(FURNACE_R * 2.1, 0.6, FURNACE_R * 2.1),
        shade(PLATE, 0.7),
        16,
        1.,
    );
    b.cyl(
        M4::t(0., FURNACE_H + 0.35, 0.) * M4::s(MOUTH_R * 2.2, 0.7, MOUTH_R * 2.2),
        DARK,
        12,
        1.,
    );
    // The ramp: half a turn from the yard's side (-z) up to the top, a deck on posts.
    let n = 12;
    let a0 = PI;
    let at = |t: f32, r: f32| {
        let a = a0 + t * PI;
        v3(a.sin() * r, t * FURNACE_H, a.cos() * r)
    };
    let (ri, ro) = (RAMP_R - 1.3, RAMP_R + 1.3);
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let (i0, o0, i1, o1) = (at(t0, ri), at(t0, ro), at(t1, ri), at(t1, ro));
        let down = v3(0., -0.5, 0.);
        let mid = (i0 + o1) * 0.5 + down * 0.5;
        let deck = shade(STEEL, 1.15);
        b.quad(i0, o0, o1, i1, deck, mid);
        b.quad(o0 + down, o1 + down, i1 + down, i0 + down, deck, mid);
        b.quad(o0, o0 + down, o1 + down, o1, shade(STEEL, 0.8), mid);
        // A rail post on the outer edge, and a strut down to the ground.
        b.rod(o0, o0 + v3(0., 1.2, 0.), 0.18, 4, DARK);
        if k % 3 == 1 {
            b.rod(o0 + down, v3(o0.x, -1., o0.z), 0.35, 4, shade(STEEL, 0.7));
        }
    }
    b
}
/// The mouth's pool: a disc to be drawn glowing.
pub fn mouth() -> Builder {
    let mut b = Builder::default();
    b.cyl(
        M4::t(0., FURNACE_H + 0.75, 0.) * M4::s(MOUTH_R * 2., 0.1, MOUTH_R * 2.),
        [1., 1., 1.],
        12,
        1.,
    );
    b
}
/// The column from the furnace's top to the head, collared where the arms' shoulders are.
pub fn column(paint: [f32; 3], mast: f32, shoulder: f32) -> Builder {
    let mut b = Builder::default();
    let h = mast - FURNACE_H;
    b.cyl(
        M4::t(0., FURNACE_H + h * 0.5, 0.) * M4::s(3.2, h, 3.2),
        STEEL,
        10,
        0.85,
    );
    for y in [FURNACE_H + 3., shoulder, mast - 1.] {
        b.cyl(M4::t(0., y, 0.) * M4::s(5.2, 1.6, 5.2), paint, 10, 1.);
    }
    b.cyl(
        M4::t(0., shoulder - 2., 0.) * M4::s(4.4, 2., 4.4),
        shade(paint, 0.55),
        10,
        1.,
    );
    b
}
/// The head (the crane's NECK head): a broad box, a brow over two eyes looking out along +z and
/// down, a jaw; its middle at 0.
pub fn head(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    b.cube(M4::t(0., 0.6, 0.8) * M4::s(6., 3.6, 5.2), paint, 0.85, 0.9);
    b.cube1(M4::t(0., 2.1, 3.1) * M4::s(6.2, 0.7, 1.0), dark);
    b.cube(M4::t(0., -1.2, 0.6) * M4::s(4., 1.2, 4.), dark, 0.8, 0.8);
    b.rod(v3(1.8, 2.4, -0.6), v3(2.6, 5.2, -1.2), 0.25, 4, STEEL);
    for x in [-1.4, 1.4] {
        socket(&mut b, v3(x, 0.7, 3.4), M4::rx(FRAC_PI_2 + 0.35), 0.9);
    }
    b
}
/// Where the head's teal pupils are, in its frame.
pub fn head_pupils() -> Vec<M4> {
    let disc = |x: f32, y: f32, z: f32, tilt: f32, r: f32| {
        let n = v3(0., -(tilt.sin()), tilt.cos());
        M4::t(x + n.x * 0.17, y + n.y * 0.17, z + n.z * 0.17)
            * M4::rx(FRAC_PI_2 + tilt)
            * M4::s(r, 1., r)
    };
    vec![
        disc(-1.4, 0.7, 3.4, 0.35, 0.42),
        disc(1.4, 0.7, 3.4, 0.35, 0.42),
    ]
}
/// A bone along +y, 0 to `len` (the crane's ARM shape): a beam with a piston along its back.
pub fn bone(len: f32, paint: [f32; 3], first: bool) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let w = if first { 1.8 } else { 1.4 };
    b.cube(
        M4::t(0., len * 0.5, 0.) * M4::s(w, len - 1.5, w * 0.85),
        paint,
        0.8,
        0.8,
    );
    b.cube1(
        M4::t(0., len * 0.5, w * 0.45) * M4::s(w * 0.5, len * 0.7, 0.2),
        dark,
    );
    b.rod(
        v3(0., 2., -w * 0.7),
        v3(0., len * 0.62, -w * 0.7),
        0.6,
        6,
        STEEL,
    );
    b.rod(
        v3(0., len * 0.6, -w * 0.7),
        v3(0., len - 2., -w * 0.55),
        0.3,
        6,
        [0.7, 0.7, 0.72],
    );
    drum(&mut b, v3(0., len, 0.), w * 0.55, w + 0.5, DARK);
    if first {
        drum(&mut b, V3::ZERO, w * 0.6, w + 0.6, DARK);
    }
    b
}
/// The print head at an arm's end: a wrist block with one eye, and the nozzle under it, its
/// point at 0 (the wrist `NOZZLE` above).
pub fn nozzle(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    b.cube(
        M4::t(0., NOZZLE + 0.6, 0.) * M4::s(2.2, 1.6, 2.2),
        paint,
        0.8,
        0.8,
    );
    b.cyl(
        M4::t(0., NOZZLE * 0.5, 0.) * M4::s(1.2, NOZZLE, 1.2),
        STEEL,
        6,
        0.3,
    );
    socket(&mut b, v3(0., NOZZLE + 0.6, 1.15), M4::rx(FRAC_PI_2), 0.6);
    b
}
/// The temple: three stepped tiers, its door on the front (+z), banners in the paint, and a
/// gantry over the door; its foot at 0.
pub fn temple(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let r = TEMPLE_R;
    // Tiers: 5, 4 and 3 m high (12 in all).
    let tiers = [
        (r * 2., 5., r * 1.8),
        (r * 1.45, 4., r * 1.3),
        (r * 0.9, 3., r * 0.8),
    ];
    let mut y = -2.;
    for (k, &(w, h, d)) in tiers.iter().enumerate() {
        let hh = if k == 0 { h + 2. } else { h };
        b.cube(
            M4::t(0., y + hh * 0.5, 0.) * M4::s(w, hh, d),
            PLATE,
            0.96,
            0.96,
        );
        b.cube1(
            M4::t(0., y + hh - 0.3, 0.) * M4::s(w + 0.3, 0.6, d + 0.3),
            paint,
        );
        y += hh;
    }
    // The door: a dark hole in the front of the first tier, the gantry over it.
    b.cube1(
        M4::t(0., 2.4, r * 0.9 + 0.02) * M4::s(r * 0.9, 4.8, 0.2),
        DARK,
    );
    b.cube1(
        M4::t(0., 5.4, r * 0.9 + 0.8) * M4::s(r * 1.1, 0.7, 1.6),
        dark,
    );
    for x in [-r * 0.55, r * 0.55] {
        b.cube1(M4::t(x, 2.7, r * 0.9 + 0.8) * M4::s(0.7, 5.4, 0.7), dark);
        // A banner either side of the door.
        b.cube1(
            M4::t(x * 1.45, 6.5, r * 0.65 * 1.0 + 0.1) * M4::s(1.6, 5., 0.15),
            paint,
        );
    }
    // On top, a squat eye: the city's demigod's head, slightly wrong.
    b.cube(
        M4::t(0.4, 12.9, 0.) * M4::ry(0.2) * M4::s(4., 1.8, 3.),
        dark,
        0.8,
        0.9,
    );
    socket(
        &mut b,
        v3(0.6, 13.1, 1.6),
        M4::rx(FRAC_PI_2) * M4::rz(0.2),
        0.8,
    );
    b
}
/// A home of `n` storeys (1 to 3): the bottom one on stubby legs, the middle ones its body, the
/// top one its head with a teal eye; storeys `STOREY_H` each, its foot at 0.
pub fn home(n: usize, paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let w = HOME_W;
    for k in 0..n {
        let y0 = k as f32 * STOREY_H;
        let top = k + 1 == n;
        let col = if k % 2 == 0 {
            PLATE
        } else {
            shade(PLATE, 0.85)
        };
        if k == 0 {
            // Legs: stubby posts with feet, the storey on them.
            for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let at = v3(x * w * 0.36, 0., z * w * 0.36);
                b.cube1(M4::t(at.x, 0.35, at.z) * M4::s(1.2, 0.9, 1.2), dark);
            }
            b.cube(
                M4::t(0., y0 + 0.8 + (STOREY_H - 0.8) * 0.5, 0.)
                    * M4::s(w, STOREY_H - 0.8, w * 0.9),
                col,
                1.,
                1.,
            );
        } else {
            b.cube(
                M4::t(0., y0 + STOREY_H * 0.5, 0.) * M4::s(w * 0.92, STOREY_H, w * 0.85),
                col,
                1.,
                1.,
            );
        }
        // A band of the paint under each storey's top.
        b.cube1(
            M4::t(0., y0 + STOREY_H - 0.25, 0.) * M4::s(w * 0.95, 0.3, w * 0.9),
            paint,
        );
        // A dark window on the front (lit when there's someone in: `window`).
        b.cube1(
            M4::t(0., y0 + STOREY_H * 0.55, w * 0.45) * M4::s(w * 0.3, 0.8, 0.15),
            DARK,
        );
        if top {
            // The head: a sloped roof and an eye on the front.
            b.cube(
                M4::t(0., y0 + STOREY_H + 0.5, 0.) * M4::s(w * 0.9, 1., w * 0.8),
                paint,
                0.7,
                0.6,
            );
            socket(
                &mut b,
                v3(0., y0 + STOREY_H + 0.4, w * 0.38),
                M4::rx(FRAC_PI_2 + 0.3),
                0.5,
            );
        }
    }
    b
}
/// A lit window, for the front of a storey.
pub fn window() -> Builder {
    let mut b = Builder::default();
    b.cube1(M4::s(HOME_W * 0.3, 0.8, 0.2), [1., 1., 1.]);
    b
}
/// A stake with a little flag: a plot waiting for its first storey.
pub fn stake(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    b.rod(v3(0., 0., 0.), v3(0., 2.4, 0.), 0.15, 4, [0.5, 0.42, 0.3]);
    b.cube1(M4::t(0.45, 2.1, 0.) * M4::s(0.8, 0.5, 0.06), paint);
    b
}
/// A flame's tongue: a cone.
pub fn flame() -> Builder {
    let mut b = Builder::default();
    b.cyl(M4::t(0., 0.5, 0.), [1., 1., 1.], 5, 0.);
    b
}
pub fn build(gl: &Gl) -> CityMeshes {
    use stompy_sim::city::MAST_H;
    use stompy_sim::print::SHOULDER_DOWN;
    let p = [0, 1].map(|t| crate::look::paint(t as u8));
    let mut pipe = Builder::default();
    pipe.cyl(M4::ID, [0.36, 0.3, 0.26], 6, 1.);
    let per = |f: &dyn Fn([f32; 3]) -> Builder| p.map(|c| f(c).upload(gl));
    CityMeshes {
        furnace: per(&furnace),
        column: per(&|c| column(c, MAST_H, MAST_H - SHOULDER_DOWN)),
        head: per(&head),
        upper: per(&|c| bone(L1, c, true)),
        lower: per(&|c| bone(L2, c, false)),
        nozzle: per(&nozzle),
        temple: per(&temple),
        home: [1, 2, 3].map(|n| per(&|c| home(n, c))),
        mouth: mouth().upload(gl),
        flame: flame().upload(gl),
        window: window().upload(gl),
        stake: per(&stake),
        pipe: pipe.upload(gl),
    }
}

/// Two-bone IK: the elbow for a shoulder `s` and a tip `t`, bending up (in the upright plane
/// through both).
pub fn elbow(s: V3, t: V3) -> V3 {
    let to = t - s;
    let d = clamp(to.len(), (L1 - L2).abs() + 0.1, L1 + L2 - 0.1);
    let flat = v3(to.x, 0., to.z);
    let out = if flat.len() > 1e-3 {
        flat.norm()
    } else {
        v3(0., 0., 1.)
    };
    // In the plane of `out` and up: the line's angle, then the elbow above it.
    let (h, v) = (flat.len(), to.y);
    let base = v.atan2(h);
    let a = ((L1 * L1 + d * d - L2 * L2) / (2. * L1 * d))
        .clamp(-1., 1.)
        .acos();
    let up = base + a;
    s + out * (up.cos() * L1) + v3(0., up.sin() * L1, 0.)
}
/// A frame at `o` whose +y runs along `dir` and whose x is `across` (both unit).
pub fn along(o: V3, dir: V3, across: V3) -> M4 {
    let z = across.cross(dir).norm();
    let x = dir.cross(z).norm();
    M4([
        x.x, x.y, x.z, 0., dir.x, dir.y, dir.z, 0., z.x, z.y, z.z, 0., o.x, o.y, o.z, 1.,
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
    #[test]
    fn a_city_stays_in_budget() {
        // A few of these, but big and always in view from above.
        let p = crate::look::paint(0);
        let surgeon = furnace(p).tris()
            + column(p, 40., 31.).tris()
            + head(p).tris()
            + 3 * (bone(L1, p, true).tris() + bone(L2, p, false).tris() + nozzle(p).tris());
        assert!(
            surgeon < 4000,
            "the furnace and surgeon: {surgeon} triangles"
        );
        assert!(temple(p).tris() < 1200, "the temple: {}", temple(p).tris());
        // Up to 24 homes a city.
        assert!(home(3, p).tris() < 400, "a home: {}", home(3, p).tris());
    }
    #[test]
    fn an_arm_reaches_every_plot_with_its_elbow_up() {
        use stompy_sim::city::MAST_H;
        use stompy_sim::print::{RINGS, SHOULDER_DOWN};
        let s = v3(2.2, MAST_H - SHOULDER_DOWN, 0.);
        for &r in RINGS.iter() {
            for h in [1.2, 8.5, 14.] {
                let t = v3(r + 7., h + NOZZLE, 0.);
                let e = elbow(s, t);
                assert!(((e - s).len() - L1).abs() < 1e-3);
                assert!(
                    ((t - e).len() - L2).abs() < 0.05,
                    "{r} {h}: {}",
                    (t - e).len()
                );
                // It bends up off the straight line from shoulder to tip, never down.
                let k = (e - s).dot(t - s) / (t - s).dot(t - s);
                let on_line = s + (t - s) * k;
                assert!(e.y > on_line.y, "the elbow bends up");
            }
        }
    }
}
