//! The cities' furnaces, surgeons and buildings (docs/specs/13-furnace-and-surgeon.md), built
//! like the demigods (`models/`): bevelled plate, capped joints, pistons, vents, rivets, and eyes
//! in raised rings.
//!
//! - **The furnace**: a squat drum of riveted plate on a plinth, seamed, banded in the city's
//!   paint, buttressed on the side away from its ramp, with a firebox hatch whose grate glows
//!   with the metal in it (`mouth`), two short stacks, flanged outlets on its top for the tubes, and the
//!   ramp round half of it (treads, a handrail, brackets) up to the mouth on top, which glows
//!   with a flame in the city's colour.
//! - **The surgeon**: a tapered column out of the furnace (gussets at its foot, collars, a ladder,
//!   cable runs, the shoulder hub), the crane's NECK head on top looking at the gaze (two eyes in
//!   rings, a brow, a vented jaw, ears, aerials), and three ARM arms (the crane's limb, two bones
//!   each: armoured beams with a piston and a hose) ending in a print head (a wrist with one eye,
//!   cooling rings, the nozzle's cone), bent by two-bone IK to the tips the sim moves
//!   (`print::Arm`).
//! - **The temple**, where the surgeon prints the demigods: a court open to the sky with the
//!   print bed in it, walled either side with gantry rails on top; a gate in front (two pylons,
//!   banners, a lintel with teeth) the demigod walks out of; the sanctum behind, three stepped
//!   tiers, ribbed, vented, with two stacks, the tubes' sockets and four bay lamps, and the
//!   patron's head on top at demigod scale looking out over the bed: one great eye with a
//!   six-blade iris round a teal pupil, the brow, coil fins, teal capacitors on its shoulders,
//!   ringed stacks for ears, an aerial with a pennant, a tag.
//! - **A home**, in its patron's image (`docs/specs/08-buildings.md`), each its own from its
//!   seed, "copied a little wrong": legs (four jointed, two thick, or a plinth), riveted storeys
//!   narrowing as they rise each a little off true, portholes, a big one, three small or a slit
//!   (lit when someone's in, one sometimes boarded over), balconies and boxes stuck on, a door
//!   with a canopy or a hood, a pipe or two down the back, a tank, dish, stack, crates or a flag
//!   on the roof, and the head: one eye of three sizes with a teal pupil, a brow cocked or not,
//!   fins or not, ears or a stack, an aerial, a tag.
//! - **The pads** under the plots: a kerbed slab for a home; for the temple, two steps and a
//!   forecourt out to the city's edge.
//!
//! In the city's paint as trim, the joints darker. Built once a side.
use crate::gl::{Gl, Mesh};
use crate::mesh::Builder;
use crate::models::{drum, vent};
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
    /// What glows in the temple (`temple_glow`).
    pub temple_glow: Mesh,
    /// The mouth's molten pool and the firebox's grate (drawn glowing), a flame's tongue (a
    /// cone), a stake with its flag, a unit cylinder for the tubes and one for their flanges.
    /// (The homes are each their own, `HomeMeshes`.)
    pub mouth: Mesh,
    pub flame: Mesh,
    pub stake: [Mesh; 2],
    pub pipe: Mesh,
    pub flange: Mesh,
    /// A plot's pad and the temple's (`pad`, `temple_pad`), pale, tinted with the ground's colour.
    pub pad: Mesh,
    pub temple_pad: Mesh,
    /// Weapons a demigod carries in its body, as parts: a cannon and a rack of missiles.
    pub cannon: Mesh,
    pub rack: Mesh,
}

pub(crate) fn shade(c: [f32; 3], k: f32) -> [f32; 3] {
    c.map(|v| (v * k).min(1.))
}
pub(crate) const DARK: [f32; 3] = [0.1, 0.1, 0.12];
/// How far out from the furnace's middle its tubes' outlets stand on its top.
pub const OUTLET_R: f32 = FURNACE_R - 1.;
pub(crate) const STEEL: [f32; 3] = [0.34, 0.34, 0.37];
pub(crate) const PLATE: [f32; 3] = [0.42, 0.38, 0.34];
/// Light steel (an iris's blades, a piston's rod), BARRY's teal (capacitors), an old patch.
const BRIGHT: [f32; 3] = [0.55, 0.57, 0.62];
pub(crate) const TEAL: [f32; 3] = [0.3, 0.75, 0.66];
/// The walled city's finish (`docs/specs/08-buildings.md`, "Inside, wealth"): brass trim, and
/// the pale plates its homes are printed in.
pub(crate) const BRASS: [f32; 3] = [0.8, 0.62, 0.3];
const RICH: [[f32; 3]; 4] = [
    [0.82, 0.79, 0.71],
    [0.76, 0.74, 0.68],
    [0.86, 0.84, 0.78],
    [0.7, 0.71, 0.72],
];
/// Who lives in a home (`docs/specs/08-buildings.md`, "Inside, who lives where"): in play, the
/// plain cultists of a city with no wall; inside a wall, a class to each ring. The keepers of the
/// flame by the furnace, the priests round the temple, the overseers of the miners by the wall.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Class {
    Plain,
    Keeper,
    Priest,
    Overseer,
    /// Not a home at all: a factory city's part shops, and its ore posts
    /// (docs/specs/27-the-factory-city.md).
    Shop,
    Post,
}
impl Class {
    /// Who lives on ring `ring` of a city, walled or not.
    pub fn of(wall: bool, ring: usize) -> Class {
        match (wall, ring) {
            (false, _) => Class::Plain,
            (true, 0) => Class::Keeper,
            (true, 1) => Class::Priest,
            _ => Class::Overseer,
        }
    }
    pub fn rich(self) -> bool {
        matches!(self, Class::Keeper | Class::Priest | Class::Overseer)
    }
    /// A place of work: a flat roof with what it's for on it, and no head.
    pub fn works(self) -> bool {
        matches!(self, Class::Shop | Class::Post)
    }
    /// The plates its storeys are printed in.
    fn plates(self) -> &'static [[f32; 3]] {
        match self {
            Class::Plain => &[],
            Class::Keeper => &KEEPER,
            Class::Priest => &PRIEST,
            Class::Overseer => &RICH,
            Class::Shop => &SHOP,
            Class::Post => &POST,
        }
    }
    /// The colour its windows glow (times the lit colour): hot at the keepers'.
    fn glow(self) -> [f32; 3] {
        match self {
            Class::Keeper => [1., 0.62, 0.4],
            _ => [1.; 3],
        }
    }
}
/// The shops' blue steel, the ore posts' rust.
const SHOP: [[f32; 3]; 3] = [[0.27, 0.31, 0.37], [0.31, 0.35, 0.41], [0.24, 0.28, 0.34]];
const POST: [[f32; 3]; 2] = [[0.5, 0.3, 0.17], [0.45, 0.28, 0.18]];
/// The keepers' dark iron and copper, the priests' bone.
const KEEPER: [[f32; 3]; 4] = [
    [0.3, 0.28, 0.27],
    [0.36, 0.31, 0.27],
    [0.5, 0.34, 0.24],
    [0.27, 0.28, 0.3],
];
const PRIEST: [[f32; 3]; 3] = [[0.88, 0.85, 0.78], [0.82, 0.8, 0.74], [0.9, 0.88, 0.84]];
/// Molten, for what glows (times the lit colour).
const HOT: [f32; 3] = [1., 0.5, 0.22];
pub(crate) const RUST: [f32; 3] = [0.42, 0.26, 0.17];
/// The flanges on the tubes.
pub const FLANGE: [f32; 3] = [0.24, 0.23, 0.25];

fn t(x: f32, y: f32, z: f32) -> M4 {
    M4::t(x, y, z)
}
/// Outward from the middle at angle `a` (0 is +z), and across it.
fn out(a: f32) -> V3 {
    v3(a.sin(), 0., a.cos())
}
/// A ring facing +z in `f`'s frame (no scale in it), `r0` to `r1` across and `d` proud of the
/// face it sits on: its face and both walls. An eye's or a porthole's frame.
fn rim(b: &mut Builder, f: M4, r0: f32, r1: f32, d: f32, n: usize, col: [f32; 3]) {
    let p = |a: f32, r: f32, z: f32| f.apply(v3(a.sin() * r, a.cos() * r, z));
    for i in 0..n {
        let (a0, a1) = (i as f32 / n as f32 * TAU, (i + 1) as f32 / n as f32 * TAU);
        let mid = p((a0 + a1) * 0.5, (r0 + r1) * 0.5, d * 0.5);
        b.quad(
            p(a0, r0, d),
            p(a1, r0, d),
            p(a1, r1, d),
            p(a0, r1, d),
            col,
            mid,
        );
        b.quad(
            p(a0, r1, 0.),
            p(a1, r1, 0.),
            p(a1, r1, d),
            p(a0, r1, d),
            col,
            mid,
        );
        b.quad(
            p(a0, r0, 0.),
            p(a1, r0, 0.),
            p(a1, r0, d),
            p(a0, r0, d),
            col,
            mid,
        );
    }
}
/// A disc facing +z in `f`'s frame, `r` across, from `z0` to `z1` along its face's normal.
pub(crate) fn disc(b: &mut Builder, f: M4, r: f32, z0: f32, z1: f32, n: usize, col: [f32; 3]) {
    b.cyl(
        f * t(0., 0., (z0 + z1) * 0.5) * M4::rx(FRAC_PI_2) * M4::s(r * 2., z1 - z0, r * 2.),
        col,
        n,
        1.,
    );
}
/// An eye on a face (`f`, facing +z): a dark lens in a raised ring, `r` the lens across.
pub(crate) fn eye(b: &mut Builder, f: M4, r: f32, ring: f32, n: usize, col: [f32; 3]) {
    disc(b, f, r * 1.02, -0.1, 0.03, n, DARK);
    rim(b, f, r, r + ring, ring * 0.7, n, col);
}
/// Six iris blades over an eye's lens (as BARRY's): between the ring's inner edge `r` and a
/// hexagonal opening `open` across its flats, at `z`.
fn iris(b: &mut Builder, f: M4, r: f32, open: f32, z: f32) {
    let behind = f.apply(v3(0., 0., z - 5.));
    let m = 3;
    for k in 0..6 {
        let a = (90. + 60. * k as f32).to_radians();
        let corner = |da: f32| {
            let c = a + da.to_radians();
            v3(c.cos(), c.sin(), 0.) * (open / 30f32.to_radians().cos())
        };
        let (h0, h1) = (corner(-30.), corner(30.));
        let col = if k % 2 == 0 {
            BRIGHT
        } else {
            shade(BRIGHT, 0.82)
        };
        for i in 0..m {
            let (u0, u1) = (i as f32 / m as f32, (i + 1) as f32 / m as f32);
            let e = |u: f32| {
                let c = a + (-30. + 60. * u).to_radians();
                v3(c.cos() * r, c.sin() * r, z)
            };
            let i0 = h0 + (h1 - h0) * u0 + v3(0., 0., z);
            let i1 = h0 + (h1 - h0) * u1 + v3(0., 0., z);
            b.quad(
                f.apply(i0),
                f.apply(i1),
                f.apply(e(u1)),
                f.apply(e(u0)),
                col,
                behind,
            );
        }
    }
}
/// Coil fins: `k` thin upright fins on a bar, `w` wide in all, centred at `at` in `f`'s frame.
fn fins(b: &mut Builder, f: M4, w: f32, h: f32, k: usize) {
    b.bbox(
        f * t(0., -h * 0.55, 0.),
        v3(w * 1.1, h * 0.25, h * 0.6),
        h * 0.05,
        1.,
        DARK,
    );
    for i in 0..k {
        let x = -w * 0.5 + w * (i as f32 + 0.5) / k as f32;
        b.cube1(
            f * t(x, 0., 0.05) * M4::s(w / k as f32 * 0.35, h, h * 0.55),
            STEEL,
        );
    }
}
/// A tag tied on with two links, hanging from `at` in `f`'s frame, `s` its size.
fn tag(b: &mut Builder, f: M4, s: f32, col: [f32; 3]) {
    for k in 0..2 {
        b.cube1(
            f * t(0., -s * (0.25 + 0.45 * k as f32), 0.) * M4::s(s * 0.13, s * 0.38, s * 0.2),
            STEEL,
        );
    }
    b.bbox(
        f * t(0., -s * 1.5, 0.),
        v3(s * 0.8, s, s * 0.12),
        s * 0.06,
        1.,
        col,
    );
}
/// A box of eight corners, each `c[x | y << 1 | z << 2]` (a wedge, a fin).
fn hexa(b: &mut Builder, c: [V3; 8], col: [f32; 3]) {
    let ctr = c.iter().fold(V3::ZERO, |s, &p| s + p) * 0.125;
    for f in [
        [0, 2, 6, 4],
        [1, 3, 7, 5],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 1, 3, 2],
        [4, 5, 7, 6],
    ] {
        b.quad(c[f[0]], c[f[1]], c[f[2]], c[f[3]], col, ctr);
    }
}
/// A fin standing out from a round wall at angle `a`: `th` thick, from `r0` out to `r1` at its
/// foot (`y0`) and `r2` at its top (`y1`).
#[allow(clippy::too_many_arguments)]
fn fin(
    b: &mut Builder,
    a: f32,
    r0: f32,
    r1: f32,
    r2: f32,
    y0: f32,
    y1: f32,
    th: f32,
    col: [f32; 3],
) {
    let (u, v) = (out(a), out(a + FRAC_PI_2) * (th * 0.5));
    let c = std::array::from_fn(|i| {
        let side = if i & 1 == 0 { -1. } else { 1. };
        let top = i & 2 != 0;
        let r = if i & 4 == 0 {
            r0
        } else if top {
            r2
        } else {
            r1
        };
        u * r + v * side + v3(0., if top { y1 } else { y0 }, 0.)
    });
    hexa(b, c, col);
}

/// The furnace, its foot at 0 (and a skirt below, for slopes).
pub fn furnace(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let (r, hh, n) = (FURNACE_R, FURNACE_H, 24);
    let dark = shade(PLATE, 0.7);
    b.cyl(
        t(0., (hh - 3.) * 0.5, 0.) * M4::s(r * 2., hh + 3., r * 2.),
        PLATE,
        n,
        1.,
    );
    // The plinth it stands on.
    b.cyl(
        t(0., -1.35, 0.) * M4::s(r * 2.25, 3.3, r * 2.25),
        shade(STEEL, 0.75),
        n,
        1.,
    );
    // Seams between the plates, and the bands in the paint with a bead either side and rivets.
    for k in 0..12 {
        let a = (k as f32 + 0.5) / 12. * TAU;
        let at = out(a) * (r + 0.03);
        b.bbox(
            t(at.x, hh * 0.5, at.z) * M4::ry(a),
            v3(0.24, hh - 0.6, 0.14),
            0.05,
            1.,
            shade(PLATE, 0.78),
        );
    }
    for y in [2.5, 6.5] {
        b.cyl(t(0., y, 0.) * M4::s(r * 2.1, 0.9, r * 2.1), paint, n, 1.);
        for dy in [-0.52, 0.52] {
            b.cyl(
                t(0., y + dy, 0.) * M4::s(r * 2.06, 0.14, r * 2.06),
                DARK,
                n,
                1.,
            );
        }
        for k in 0..32 {
            let a = k as f32 / 32. * TAU;
            let at = out(a) * (r * 1.05);
            b.cube1(
                t(at.x, y, at.z) * M4::ry(a) * M4::s1(0.3),
                shade(paint, 0.6),
            );
        }
    }
    // Buttresses on the side away from the ramp (+x), between the tubes' spokes.
    for k in 0..4 {
        let a = (1. + 2. * k as f32) * PI / 8.;
        fin(
            &mut b,
            a,
            r - 0.3,
            r + 2.4,
            r + 0.4,
            -0.5,
            6.,
            0.9,
            shade(STEEL, 0.85),
        );
        let f = out(a) * (r + 2.2);
        b.bbox(
            t(f.x, 0.2, f.z) * M4::ry(a),
            v3(1.6, 0.4, 1.),
            0.08,
            1.,
            DARK,
        );
    }
    // The firebox hatch on that side: a dark door in a frame, its grate glowing (`mouth`),
    // hinges on one side and dogs on the other.
    let ha = FRAC_PI_2;
    let hf = {
        let at = out(ha) * (r + 0.15);
        t(at.x, 3.1, at.z) * M4::ry(ha)
    };
    b.bbox(hf, v3(3.4, 2.8, 0.9), 0.08, 1., DARK);
    for (x, y, w, h) in [
        (0., 1.5, 3.9, 0.3),
        (0., -1.5, 3.9, 0.3),
        (-1.85, 0., 0.3, 3.3),
        (1.85, 0., 0.3, 3.3),
    ] {
        b.bbox(hf * t(x, y, 0.35), v3(w, h, 0.4), 0.06, 1., STEEL);
    }
    for y in [-0.8, 0.8] {
        b.rod(
            hf.apply(v3(-2.1, y - 0.35, 0.55)),
            hf.apply(v3(-2.1, y + 0.35, 0.55)),
            0.32,
            8,
            STEEL,
        );
        b.bbox(
            hf * t(1.75, y, 0.62),
            v3(0.5, 0.25, 0.2),
            0.04,
            1.,
            shade(STEEL, 1.4),
        );
    }
    // Two short stacks on top, that side.
    for a in [0.35 * PI, 0.65 * PI] {
        let at = out(a) * 6.6;
        let (lo, hi) = (hh + 0.5, hh + 4.6);
        b.rod(
            v3(at.x, lo, at.z),
            v3(at.x, hi, at.z),
            1.3,
            10,
            shade(STEEL, 0.7),
        );
        for y in [lo + 0.8, hi - 1.2] {
            b.rod(v3(at.x, y, at.z), v3(at.x, y + 0.3, at.z), 1.6, 10, DARK);
        }
        b.cyl(
            t(at.x, hi + 0.3, at.z) * M4::s(1.7, 0.6, 1.7),
            DARK,
            10,
            0.7,
        );
    }
    // A flanged outlet on the top over each gap between the spokes, where the tubes leave, up
    // over the city (`scene/cities.rs`).
    for s in 0..8 {
        let u = out(PI + (s as f32 + 0.5) * PI / 4.) * OUTLET_R;
        b.rod(
            u + v3(0., hh + 0.5, 0.),
            u + v3(0., hh + 1.4, 0.),
            1.1,
            8,
            DARK,
        );
        b.rod(
            u + v3(0., hh + 1.3, 0.),
            u + v3(0., hh + 1.5, 0.),
            1.5,
            8,
            STEEL,
        );
    }
    // The top: the plate, a raised lip round the mouth (the pool sits down in it), and a chute
    // where the ramp comes in.
    rim(
        &mut b,
        t(0., hh, 0.) * M4::rx(-FRAC_PI_2),
        MOUTH_R * 1.1,
        r + 0.35,
        0.9,
        n,
        dark,
    );
    b.cyl(
        t(0., hh + 0.35, 0.) * M4::s(MOUTH_R * 2.2, 0.7, MOUTH_R * 2.2),
        DARK,
        n,
        1.,
    );
    b.bbox(
        t(0., hh + 1.05, r - 1.6) * M4::rx(0.35),
        v3(3.2, 0.25, 2.6),
        0.06,
        1.,
        STEEL,
    );
    for x in [-1.7, 1.7] {
        b.bbox(
            t(x, hh + 1.3, r - 1.6) * M4::rx(0.35),
            v3(0.25, 0.7, 2.6),
            0.05,
            1.,
            DARK,
        );
    }
    // The ramp: half a turn from the yard's side (-z) up to the top, a deck with treads, a
    // handrail on its outer edge, legs down to the ground low and brackets to the wall higher up.
    let k_n = 18;
    let a0 = PI;
    let at = |t: f32, r: f32| {
        let a = a0 + t * PI;
        v3(a.sin() * r, t * hh, a.cos() * r)
    };
    let (ri, ro) = (RAMP_R - 1.3, RAMP_R + 1.3);
    let deck = shade(STEEL, 1.15);
    let up = v3(0., 1.15, 0.);
    for k in 0..k_n {
        let (t0, t1) = (k as f32 / k_n as f32, (k + 1) as f32 / k_n as f32);
        let (i0, o0, i1, o1) = (at(t0, ri), at(t0, ro), at(t1, ri), at(t1, ro));
        let down = v3(0., -0.5, 0.);
        let mid = (i0 + o1) * 0.5 + down * 0.5;
        b.quad(i0, o0, o1, i1, deck, mid);
        b.quad(o0 + down, o1 + down, i1 + down, i0 + down, deck, mid);
        b.quad(o0, o0 + down, o1 + down, o1, shade(STEEL, 0.75), mid);
        b.quad(i0, i0 + down, i1 + down, i1, shade(STEEL, 0.75), mid);
        // Treads across it, two a segment.
        for u in [0.25, 0.75] {
            let tt = t0 + (t1 - t0) * u;
            b.rod(
                at(tt, ri + 0.1) + v3(0., 0.05, 0.),
                at(tt, ro - 0.1) + v3(0., 0.05, 0.),
                0.14,
                4,
                DARK,
            );
        }
        // The handrail: a post, the rail and a mid-rail on to the next.
        b.rod(o0 - v3(0., 0.2, 0.), o0 + up, 0.16, 4, DARK);
        b.rod(o0 + up, o1 + up, 0.13, 4, shade(paint, 0.8));
        b.rod(o0 + up * 0.5, o1 + up * 0.5, 0.09, 4, DARK);
        // Underneath: a leg to the ground while it's low, a bracket to the wall once it's up.
        if k % 2 == 1 {
            if o0.y < 3.5 {
                b.rod(o0 + down, v3(o0.x, -1., o0.z), 0.35, 6, shade(STEEL, 0.7));
            } else {
                let wall = at(t0, r - 0.1) - v3(0., 2.6, 0.);
                b.rod(o0 + down, wall, 0.3, 6, shade(STEEL, 0.7));
            }
        }
    }
    let last = at(1., ro);
    b.rod(last - v3(0., 0.2, 0.), last + up, 0.16, 4, DARK);
    b
}
/// The mouth's pool, and the firebox's grate: drawn glowing, with the metal in it.
pub fn mouth() -> Builder {
    let mut b = Builder::default();
    b.cyl(
        t(0., FURNACE_H + 0.75, 0.) * M4::s(MOUTH_R * 2., 0.1, MOUTH_R * 2.),
        [1., 1., 1.],
        16,
        1.,
    );
    let at = out(FRAC_PI_2) * (FURNACE_R + 0.15);
    let hf = t(at.x, 3.1, at.z) * M4::ry(FRAC_PI_2);
    for y in [-0.9, -0.3, 0.3, 0.9] {
        b.cube1(hf * t(0., y, 0.48) * M4::s(2.7, 0.26, 0.06), [1., 1., 1.]);
    }
    b
}
/// The column from the furnace's top to the head: gussets at its foot, collars, a ladder up the
/// yard's side, two cable runs, the shoulder hub where the arms hang, the head's bearing on top.
pub fn column(paint: [f32; 3], mast: f32, shoulder: f32) -> Builder {
    use stompy_sim::print::shoulder_a;
    let mut b = Builder::default();
    let base = FURNACE_H + 0.7;
    let h = mast - base;
    let rad = |y: f32| 1.6 * (1. - 0.15 * (y - base) / h);
    b.cyl(
        t(0., base + h * 0.5, 0.) * M4::s(3.2, h, 3.2),
        STEEL,
        12,
        0.85,
    );
    // The foot: a flange and six gussets.
    b.cyl(t(0., base + 0.25, 0.) * M4::s(5.6, 0.5, 5.6), DARK, 12, 1.);
    for k in 0..6 {
        let a = k as f32 / 6. * TAU + 0.26;
        fin(
            &mut b,
            a,
            1.4,
            2.7,
            1.65,
            base + 0.4,
            base + 3.2,
            0.35,
            shade(STEEL, 0.8),
        );
    }
    // Collars: the paint low and at the top, dark ones between with their bolts.
    for y in [FURNACE_H + 4., mast - 1.] {
        b.cyl(
            t(0., y, 0.) * M4::s(rad(y) * 2. + 1.6, 1.4, rad(y) * 2. + 1.6),
            paint,
            12,
            1.,
        );
        b.cyl(
            t(0., y, 0.) * M4::s(rad(y) * 2. + 1.75, 0.3, rad(y) * 2. + 1.75),
            DARK,
            12,
            1.,
        );
    }
    for y in [FURNACE_H + 10., FURNACE_H + 16.] {
        let d = rad(y) * 2. + 0.5;
        b.cyl(t(0., y, 0.) * M4::s(d, 0.6, d), DARK, 12, 1.);
        for k in 0..8 {
            let a = k as f32 / 8. * TAU;
            let at = out(a) * (d * 0.5 + 0.05);
            b.cube1(t(at.x, y, at.z) * M4::ry(a) * M4::s1(0.22), STEEL);
        }
    }
    // The shoulder hub: a turret drum in the paint, dark rings, bolts round its top, a skirt.
    b.cyl(t(0., shoulder, 0.) * M4::s(5.2, 2.4, 5.2), paint, 16, 1.);
    for dy in [-1.3, 1.3] {
        b.cyl(
            t(0., shoulder + dy, 0.) * M4::s(5.5, 0.35, 5.5),
            DARK,
            16,
            1.,
        );
    }
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16. * TAU;
        let at = out(a) * 2.62;
        b.cube1(
            t(at.x, shoulder + 0.85, at.z) * M4::ry(a) * M4::s1(0.26),
            shade(paint, 0.6),
        );
    }
    b.cyl(
        t(0., shoulder - 2.4, 0.) * M4::s(4.4, 2.2, 4.4),
        shade(paint, 0.55),
        12,
        1.25,
    );
    // Two cable runs, between the arms, on stand-offs.
    for k in 0..2 {
        let a = shoulder_a(k) + PI / 3.;
        let r = 2.0;
        let (lo, hi) = (base + 4.5, shoulder - 3.6);
        b.rod(
            out(a) * r + v3(0., lo, 0.),
            out(a) * r + v3(0., hi, 0.),
            0.32,
            6,
            DARK,
        );
        let mut y = lo + 1.;
        while y < hi {
            b.rod(
                out(a) * rad(y) + v3(0., y, 0.),
                out(a) * (r + 0.2) + v3(0., y, 0.),
                0.22,
                4,
                STEEL,
            );
            y += 4.;
        }
    }
    // A ladder up the yard's side (-z), from the furnace's top to under the hub.
    let a = PI;
    let (lo, hi) = (base + 0.6, shoulder - 3.8);
    let side = out(a + FRAC_PI_2) * 0.38;
    let r = 2.6;
    for s in [-1., 1.] {
        b.rod(
            out(a) * r + side * s + v3(0., lo, 0.),
            out(a) * r + side * s + v3(0., hi, 0.),
            0.1,
            4,
            DARK,
        );
    }
    let mut y = lo + 0.4;
    let mut k = 0;
    while y < hi {
        b.rod(
            out(a) * r - side + v3(0., y, 0.),
            out(a) * r + side + v3(0., y, 0.),
            0.07,
            4,
            STEEL,
        );
        if k % 5 == 0 {
            b.rod(
                out(a) * rad(y) + v3(0., y, 0.),
                out(a) * r + v3(0., y, 0.),
                0.12,
                4,
                DARK,
            );
        }
        y += 0.7;
        k += 1;
    }
    // The head's bearing.
    b.cyl(t(0., mast + 0.35, 0.) * M4::s(2.8, 0.7, 2.8), DARK, 12, 0.9);
    b
}
/// The head (the crane's NECK head): a bevelled box, two eyes in rings looking out along +z and
/// down, a brow, cheek plates, a vented jaw, ears, two aerials, a vent behind; its middle at 0.
pub fn head(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    b.bbox(t(0., 0.6, 0.8), v3(6., 3.6, 5.2), 0.4, 1., paint);
    // The eyes (their teal pupils, `head_pupils`, are drawn on the lens).
    for x in [-1.4, 1.4] {
        eye(&mut b, t(x, 0.7, 3.4) * M4::rx(0.35), 0.9, 0.36, 14, STEEL);
    }
    b.bbox(
        t(0., 2.35, 3.25) * M4::rx(-0.25),
        v3(6.3, 0.55, 1.3),
        0.12,
        1.,
        dark,
    );
    // Cheek plates, a little proud and angled back.
    for s in [-1., 1.] {
        b.bbox(
            t(s * 3.1, 0.3, 1.6) * M4::ry(s * 0.12),
            v3(0.35, 2.6, 3.2),
            0.08,
            1.,
            shade(paint, 0.85),
        );
        drum(&mut b, v3(s * 3.45, 0.9, -0.6), 1.7, 0.5, 12, DARK, STEEL);
    }
    // The jaw, vented.
    b.bbox(t(0., -1.35, 0.9), v3(4.4, 1.3, 4.6), 0.2, 1., dark);
    vent(&mut b, t(0., -1.35, 3.24), 3.4, 0.9, 4, dark);
    // Behind: a vent block; on top, two aerials.
    b.bbox(t(0., 0.5, -1.95), v3(4., 2.4, 0.6), 0.12, 1., dark);
    vent(&mut b, t(0., 0.5, -2.3) * M4::ry(PI), 3., 1.6, 4, dark);
    b.rod(v3(1.8, 2.3, -0.6), v3(2.6, 5.2, -1.2), 0.25, 6, STEEL);
    b.sphere(t(2.6, 5.2, -1.2) * M4::s1(0.45), DARK, 8, 4);
    b.rod(v3(-1.9, 2.3, -1.), v3(-2.2, 3.8, -1.2), 0.18, 6, STEEL);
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
/// A bone along +y, 0 to `len` (the crane's ARM shape): an armoured beam, a spine plate, side
/// plates with bolts, a piston along its back on lugs, a hose in clamps, the joints capped.
pub fn bone(len: f32, paint: [f32; 3], first: bool) -> Builder {
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let w = if first { 1.8 } else { 1.4 };
    b.bbox(
        t(0., len * 0.5, 0.),
        v3(w, len - 1.5, w * 0.85),
        w * 0.14,
        0.82,
        paint,
    );
    b.bbox(
        t(0., len * 0.5, w * 0.43),
        v3(w * 0.5, len * 0.7, 0.22),
        0.06,
        1.,
        dark,
    );
    // Side plates, each with a row of bolts.
    for s in [-1., 1.] {
        b.bbox(
            t(s * (w * 0.5 + 0.06), len * 0.45, 0.),
            v3(0.14, len * 0.55, w * 0.62),
            0.04,
            1.,
            shade(paint, 0.82),
        );
        for k in 0..5 {
            let y = len * 0.45 + len * 0.5 * (k as f32 / 4. - 0.5);
            b.rod(
                v3(s * (w * 0.5 + 0.1), y, 0.),
                v3(s * (w * 0.5 + 0.22), y, 0.),
                0.22,
                6,
                STEEL,
            );
        }
    }
    // The piston: lugs, the fat cylinder with a band, the bright rod.
    let z = -w * 0.72;
    b.bbox(t(0., 2., z * 0.75), v3(0.7, 0.9, w * 0.45), 0.08, 1., DARK);
    b.bbox(
        t(0., len - 2., z * 0.72),
        v3(0.55, 0.8, w * 0.4),
        0.08,
        1.,
        DARK,
    );
    b.rod(v3(0., 2., z), v3(0., len * 0.62, z), 0.64, 10, STEEL);
    b.rod(
        v3(0., len * 0.6, z),
        v3(0., len * 0.62 + 0.4, z),
        0.8,
        10,
        DARK,
    );
    b.rod(
        v3(0., len * 0.62, z),
        v3(0., len - 2., z * 0.78),
        0.3,
        8,
        BRIGHT,
    );
    // A hose along one side in its clamps.
    let hx = w * 0.5 + 0.3;
    b.rod(
        v3(hx, 1.5, z * 0.4),
        v3(hx, len - 1.5, z * 0.4),
        0.22,
        6,
        DARK,
    );
    for k in 1..4 {
        let y = len * k as f32 / 4.;
        b.bbox(t(hx - 0.1, y, z * 0.4), v3(0.5, 0.3, 0.42), 0.05, 1., STEEL);
    }
    drum(&mut b, v3(0., len, 0.), w * 1.1, w + 0.5, 12, DARK, STEEL);
    if first {
        drum(&mut b, V3::ZERO, w * 1.2, w + 0.6, 12, DARK, STEEL);
    }
    b
}
/// The print head at an arm's end: a wrist block with one eye and a hose, cooling rings round the
/// barrel, and the nozzle's cone under it, its point at 0 (the wrist `NOZZLE` above).
pub fn nozzle(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let wy = NOZZLE + 0.6;
    b.bbox(t(0., wy, 0.), v3(2.2, 1.6, 2.2), 0.2, 0.85, paint);
    eye(&mut b, t(0., wy, 1.05), 0.45, 0.2, 10, STEEL);
    b.bbox(t(0., wy + 0.95, 0.), v3(1.4, 0.3, 1.4), 0.06, 1., DARK);
    b.rod(
        v3(-0.9, wy + 0.4, -0.9),
        v3(-1.3, wy + 1.8, -1.2),
        0.3,
        6,
        DARK,
    );
    // The barrel and its rings, then the cone to the point.
    b.cyl(
        t(0., NOZZLE - 0.05, 0.) * M4::s(1.5, 0.5, 1.5),
        DARK,
        10,
        1.,
    );
    b.rod(v3(0., 0.8, 0.), v3(0., NOZZLE - 0.2, 0.), 0.85, 10, STEEL);
    for k in 0..3 {
        let y = 1.1 + k as f32 * 0.32;
        b.rod(
            v3(0., y, 0.),
            v3(0., y + 0.12, 0.),
            1.2,
            10,
            shade(STEEL, 0.75),
        );
    }
    b.cyl(
        t(0., 0.45, 0.) * M4::rx(PI) * M4::s(0.9, 0.9, 0.9),
        BRIGHT,
        10,
        0.,
    );
    b
}

use stompy_sim::homes::{COURT_H, COURT_X, COURT_Z, GATE_H, GATE_X, GATE_Z, SANCTUM};
/// The patron's head sits on the sanctum's top, this far up and back from where the old
/// temple's did (its features are placed as they were, then moved).
const HEAD_UP: f32 = 3.5;
const HEAD_BACK: f32 = 9.9;
fn ht(x: f32, y: f32, z: f32) -> M4 {
    t(x, y + HEAD_UP, z - HEAD_BACK)
}
fn hv(x: f32, y: f32, z: f32) -> V3 {
    v3(x, y + HEAD_UP, z - HEAD_BACK)
}
/// The temple's great eye: where it is, facing +z, over the court and the bed.
fn temple_eye() -> M4 {
    ht(0., 14.15, 3.1)
}
/// The temple's teal pupil, in its frame.
pub fn temple_pupil() -> M4 {
    temple_eye() * t(0., 0., 0.06) * M4::rx(FRAC_PI_2) * M4::s(0.62, 1., 0.62)
}
/// The four bay lamps on the sanctum's front, over the bed, facing +z: lit one by one as the
/// demigod's legs, body, core and arms are printed.
pub fn temple_lamps() -> [V3; 4] {
    let z = SANCTUM[0].3 + SANCTUM[0].2 * 0.5 + 0.35;
    [-4.5, -1.5, 1.5, 4.5].map(|x| v3(x, 6.3, z))
}
/// Where the tubes go into the temple: sockets on the sanctum's first roof either side, open
/// at the top.
pub fn temple_intakes() -> [V3; 2] {
    let z = SANCTUM[1].3;
    let x = (SANCTUM[0].0 + SANCTUM[1].0) * 0.25;
    [v3(-x, SANCTUM[0].1 + 1.4, z), v3(x, SANCTUM[0].1 + 1.4, z)]
}
/// The temple, where the surgeon prints the demigods (`print::TEMPLE_R`; the owner, 2026-12-07):
/// a court open to the sky with the print bed in it, walled either side, gantry rails along the
/// walls' tops; a gate in front, two pylons and a lintel with teeth, banners on the pylons, for
/// the demigod to walk out of; behind, the sanctum of three stepped tiers, ribbed, vented, two
/// stacks at its back and the tubes' sockets on its first roof, the bay lamps on its front, and
/// the patron's head on top looking out over the bed. Its foot at 0, the gate to +z. What glows
/// (the bed's ring, the slits in the walls) is `temple_glow`.
pub fn temple(paint: [f32; 3]) -> Builder {
    use stompy_sim::print::{BED_H, BED_R, BED_Z, TEMPLE_HD};
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let (cz0, cz1) = COURT_Z;
    let (cl, cm) = (cz1 - cz0, (cz0 + cz1) * 0.5);
    // The court's floor: dark plate with seams.
    b.bbox(
        t(0., 0.25, cm),
        v3(COURT_X * 2., 1.1, cl),
        0.1,
        1.,
        shade(STEEL, 0.7),
    );
    for k in 0..6 {
        let x = -COURT_X + COURT_X * 2. * (k as f32 + 0.5) / 6.;
        b.cube1(t(x, 0.82, cm) * M4::s(0.12, 0.06, cl), DARK);
    }
    // The bed: a drum of steel on a dark foot, a rail round its edge.
    b.cyl(
        t(0., 0.85, BED_Z) * M4::s(BED_R * 2. + 1., 0.3, BED_R * 2. + 1.),
        DARK,
        20,
        1.,
    );
    b.cyl(
        t(0., (BED_H + 0.7) * 0.5, BED_Z) * M4::s(BED_R * 2., BED_H - 0.7, BED_R * 2.),
        BRIGHT,
        20,
        1.,
    );
    for k in 0..8 {
        let a = k as f32 * TAU / 8. + 0.2;
        let at = v3(
            a.sin() * (BED_R + 0.25),
            0.,
            BED_Z + a.cos() * (BED_R + 0.25),
        );
        b.rod(
            at + v3(0., 0.9, 0.),
            at + v3(0., BED_H + 1.2, 0.),
            0.18,
            4,
            DARK,
        );
    }
    // The walls either side of the court, a paint band and gantry rails on top, buttresses out.
    let wx = COURT_X + 1.2;
    for s in [-1., 1.] {
        b.bbox(
            t(s * wx, COURT_H * 0.5 - 0.5, cm),
            v3(2.4, COURT_H + 1., cl),
            0.2,
            1.,
            PLATE,
        );
        b.bbox(
            t(s * wx, COURT_H - 0.2, cm),
            v3(2.7, 0.6, cl + 0.2),
            0.08,
            1.,
            paint,
        );
        b.bbox(
            t(s * wx, COURT_H - 0.75, cm),
            v3(2.5, 0.2, cl + 0.1),
            0.04,
            1.,
            DARK,
        );
        for dx in [-0.6, 0.6] {
            b.rod(
                v3(s * wx + dx, COURT_H + 0.25, cz0),
                v3(s * wx + dx, COURT_H + 0.25, cz1),
                0.22,
                4,
                STEEL,
            );
        }
        for z in [cz0 + 2., cm, cz1 - 2.] {
            b.bbox(
                t(s * (wx + 1.5), (COURT_H - 1.) * 0.5 - 0.3, z),
                v3(0.9, COURT_H - 1., 1.4),
                0.1,
                0.7,
                shade(STEEL, 0.8),
            );
        }
        // A trolley parked on each wall's rails, a hook hanging into the court.
        let tz = cz0 + 1.6;
        b.bbox(
            t(s * wx, COURT_H + 0.75, tz),
            v3(2.2, 0.8, 1.6),
            0.1,
            1.,
            dark,
        );
        b.rod(
            v3(s * (wx - 0.9), COURT_H + 0.6, tz),
            v3(s * (wx - 2.2), COURT_H - 2.4, tz),
            0.1,
            4,
            DARK,
        );
    }
    // The gate: two pylons, ribbed, banded, a banner on each; the lintel across with its teeth.
    let pw = TEMPLE_R_GFX - GATE_X;
    let px = GATE_X + pw * 0.5;
    for s in [-1., 1.] {
        b.bbox(
            t(s * px, GATE_H * 0.5 - 0.5, GATE_Z),
            v3(pw, GATE_H + 1., 3.),
            0.25,
            0.86,
            PLATE,
        );
        for y in [GATE_H - 1.2, 5.] {
            b.bbox(
                t(s * px, y, GATE_Z),
                v3(pw * (1. - 0.14 * y / GATE_H) + 0.3, 0.6, 3.3),
                0.08,
                1.,
                paint,
            );
        }
        for dx in [-1.4, 1.4] {
            b.bbox(
                t(s * px + dx, 6.5, GATE_Z + 1.6),
                v3(0.4, 10., 0.4),
                0.06,
                1.,
                shade(STEEL, 0.8),
            );
        }
        let bz = GATE_Z + 1.65;
        b.rod(
            v3(s * px - 1.1, 13.2, bz),
            v3(s * px + 1.1, 13.2, bz),
            0.16,
            4,
            DARK,
        );
        b.bbox(t(s * px, 10.9, bz), v3(1.9, 4.4, 0.1), 0.03, 1., paint);
        b.bbox(t(s * px, 8.8, bz), v3(1.9, 0.3, 0.14), 0.03, 1., dark);
        // A lamp on the pylon's top.
        b.cyl(
            t(s * px, GATE_H + 0.9, GATE_Z) * M4::s(1.2, 1.2, 1.2),
            STEEL,
            8,
            0.6,
        );
    }
    b.bbox(
        t(0., GATE_H - 1.2, GATE_Z),
        v3(GATE_X * 2. + 1., 2.2, 2.6),
        0.15,
        1.,
        dark,
    );
    b.bbox(
        t(0., GATE_H - 0.1, GATE_Z),
        v3(GATE_X * 2. + 1.4, 0.4, 2.9),
        0.06,
        1.,
        paint,
    );
    for k in 0..9 {
        let x = -GATE_X + 1. + k as f32 * (GATE_X * 2. - 2.) / 8.;
        b.bbox(
            t(x, GATE_H - 2.9, GATE_Z + 0.6),
            v3(0.5, 1.3, 0.5),
            0.06,
            0.6,
            STEEL,
        );
    }
    tag(&mut b, t(0., GATE_H - 2.4, GATE_Z + 1.4), 0.9, paint);
    // The sanctum: stepped tiers, banded, ribbed down the first's sides and back.
    let mut y = -1.;
    for (k, &(w, h, d, z)) in SANCTUM.iter().enumerate() {
        let col = if k == 1 { shade(PLATE, 0.92) } else { PLATE };
        b.bbox(t(0., y + h * 0.5, z), v3(w, h, d), 0.3, 1., col);
        b.bbox(
            t(0., y + h - 0.3, z),
            v3(w + 0.3, 0.6, d + 0.3),
            0.1,
            1.,
            paint,
        );
        b.bbox(
            t(0., y + h - 0.7, z),
            v3(w + 0.1, 0.2, d + 0.1),
            0.04,
            1.,
            DARK,
        );
        y += h;
    }
    let (w1, h1, d1, z1) = SANCTUM[0];
    for k in 0..4 {
        let z = z1 - d1 * 0.5 + 1.4 + k as f32 * (d1 - 2.8) / 3.;
        for s in [-1., 1.] {
            b.bbox(
                t(s * (w1 * 0.5 + 0.15), -1. + h1 * 0.5 - 0.3, z),
                v3(0.5, h1 - 0.6, 0.7),
                0.08,
                1.,
                shade(STEEL, 0.8),
            );
        }
    }
    for k in 0..5 {
        let x = -w1 * 0.5 + 2. + k as f32 * (w1 - 4.) / 4.;
        b.bbox(
            t(x, -1. + h1 * 0.5 - 0.3, z1 - d1 * 0.5 - 0.15),
            v3(0.7, h1 - 0.6, 0.5),
            0.08,
            1.,
            shade(STEEL, 0.8),
        );
    }
    // Vents on the second tier's sides; a grille on the first's front, under the lamps, with a
    // frame for the lamps.
    let (w2, _, _, z2) = SANCTUM[1];
    for s in [-1., 1.] {
        for dz in [-2., 2.] {
            vent(
                &mut b,
                t(s * (w2 * 0.5 + 0.02), h1 + 1.5, z2 + dz) * M4::ry(s * FRAC_PI_2),
                2.4,
                1.6,
                4,
                dark,
            );
        }
    }
    let fz = z1 + d1 * 0.5;
    vent(&mut b, t(0., 2.6, fz + 0.02), 8., 3.6, 6, dark);
    b.bbox(t(0., 6.3, fz + 0.1), v3(11.4, 1.6, 0.3), 0.06, 1., DARK);
    for l in temple_lamps() {
        rim(&mut b, t(l.x, l.y, fz + 0.2), 0.55, 0.75, 0.2, 10, STEEL);
    }
    // The stacks at its back, ringed, capped.
    for s in [-1., 1.] {
        let (x, z) = (s * 5., z1 - d1 * 0.5 + 0.9);
        b.rod(
            v3(x, h1 - 1., z),
            v3(x, 23.2, z),
            1.7,
            10,
            shade(STEEL, 0.85),
        );
        for yy in [12., 16.5, 21.] {
            b.rod(v3(x, yy, z), v3(x, yy + 0.35, z), 2.05, 10, DARK);
        }
        b.cyl(t(x, 23.6, z) * M4::s(2.2, 0.8, 2.2), DARK, 10, 0.75);
    }
    // The tubes' sockets on the first roof.
    for i in temple_intakes() {
        b.rod(i - v3(0., 1.4, 0.), i, 1.1, 8, FLANGE);
        b.rod(i - v3(0., 0.3, 0.), i + v3(0., 0.05, 0.), 1.4, 8, FLANGE);
    }
    // A step down from the court to the gate's sill, and the sill.
    b.bbox(
        t(0., 0.25, GATE_Z),
        v3(GATE_X * 2., 1.1, 3.),
        0.1,
        1.,
        shade(STEEL, 0.8),
    );
    let _ = TEMPLE_HD;
    // The patron's head on the sanctum's top: the shell, the great eye with its iris, the brow, coil
    // fins under it, teal capacitors on its shoulders, ringed stacks for ears, an aerial with a
    // pennant, and the tag.
    b.bbox(ht(0., 13.9, 0.4), v3(6.4, 3.8, 5.4), 0.35, 1., paint);
    let e = temple_eye();
    disc(&mut b, e, 1.12, -0.1, 0.03, 20, DARK);
    rim(&mut b, e, 1.1, 1.45, 0.3, 20, STEEL);
    rim(&mut b, e, 1.45, 1.58, 0.18, 20, shade(STEEL, 0.75));
    iris(&mut b, e, 1.1, 0.42, 0.1);
    b.bbox(
        ht(0., 15.95, 3.25) * M4::rx(-0.3),
        v3(5.4, 0.42, 1.3),
        0.08,
        1.,
        dark,
    );
    fins(&mut b, ht(0., 12.38, 3.2), 2.6, 0.35, 9);
    for s in [-1., 1.] {
        let (x, z) = (s * 3.65, 1.5);
        b.rod(hv(x, 12., z), hv(x, 14.2, z), 0.8, 10, TEAL);
        for y in [12.4, 13.8] {
            b.rod(hv(x, y, z), hv(x, y + 0.2, z), 0.95, 10, STEEL);
        }
        b.cyl(ht(x, 14.3, z) * M4::s(0.6, 0.25, 0.6), STEEL, 10, 0.6);
        // An ear: a stack with rings.
        let (ex, ez) = (s * 3.55, -1.3);
        b.rod(
            hv(ex, 12., ez),
            hv(ex, 17.6, ez),
            0.95,
            10,
            shade(STEEL, 0.75),
        );
        for y in [14., 15.5, 17.] {
            b.rod(hv(ex, y, ez), hv(ex, y + 0.25, ez), 1.25, 10, DARK);
        }
    }
    b.rod(hv(1.6, 15.7, -1.5), hv(2.1, 21.5, -1.8), 0.18, 6, STEEL);
    b.bbox(ht(2.95, 20.7, -1.75), v3(1.6, 0.9, 0.06), 0.02, 1., paint);
    tag(&mut b, ht(1.1, 15.75, 3.75), 0.55, paint);
    b
}
/// The temple's half width, as drawn (`print::TEMPLE_R`).
const TEMPLE_R_GFX: f32 = TEMPLE_R;
/// What glows in the temple, to draw over it in the molten colour (white here): the ring on the
/// bed, and slits down the court's walls outside.
pub fn temple_glow() -> Builder {
    use stompy_sim::print::{BED_H, BED_R, BED_Z};
    let mut b = Builder::default();
    let w = [1.; 3];
    rim(
        &mut b,
        t(0., BED_H + 0.01, BED_Z) * M4::rx(-FRAC_PI_2),
        BED_R - 0.9,
        BED_R - 0.4,
        0.05,
        20,
        w,
    );
    let (cz0, cz1) = COURT_Z;
    let x = COURT_X + 2.42;
    for s in [-1., 1.] {
        for k in 0..4 {
            let z = cz0 + 1. + (cz1 - cz0 - 2.) * (k as f32 + 0.5) / 4.;
            b.bbox(t(s * x, 4.2, z), v3(0.08, 4.4, 0.5), 0.02, 1., w);
        }
    }
    b
}

/// A home's look, from its seed (`home_seed`): the owner, 2026-12-07, "make the buildings more
/// varied looking", then "lets also try option 1". The cultists build in their god's image,
/// "copied a little wrong" (`docs/specs/08-buildings.md`): every home is the same idea, legs,
/// riveted storeys, a roof and the head, but each picks its parts from a kit. Each storey is
/// decided on its own (its dice from the seed and its number), so a home keeps the storeys it
/// has as it grows; the legs, roof and head from the seed alone.
pub use stompy_sim::homes::home_seed;
use stompy_sim::homes::Dice;
#[cfg(test)]
use stompy_sim::homes::WHOLE;
/// How a storey's front is lit: portholes (where, how big) and slits (where, how big).
#[derive(Clone, Copy, PartialEq)]
enum Win {
    Two,
    One(f32),
    Three,
    Slit,
}
/// Storey `k` of a home: its size, floor, how far it sits off true, its plate, its windows and
/// one of them boarded, and what's stuck to it.
#[derive(Clone, Copy)]
pub struct Storey {
    pub w: f32,
    pub h: f32,
    pub d: f32,
    pub y0: f32,
    pub dx: f32,
    col: [f32; 3],
    win: Win,
    boarded: Option<usize>,
    door: f32,
    rust: Option<f32>,
    balcony: bool,
    side_box: Option<f32>,
}
/// Storey `k` from the ground of a home with seed `seed` whose storeys are numbered `ids` (from
/// the ground up). Its size is the sim's (`stompy_sim::homes::storey`: the box a foot or a shot
/// meets), its looks its own number's, so a storey that drops onto what's left looks as it did.
/// They narrow as they rise, a step in every fourth.
pub fn storey(seed: u32, ids: &[u8], k: usize) -> Storey {
    let at = k;
    let k = ids[at] as usize;
    let size = stompy_sim::homes::storey(seed, k, at);
    let mut d = Dice::new(seed, 100 + k as u32);
    if k > 0 {
        d.next(); // its narrowing (the sim's)
    }
    let cols = [
        PLATE,
        shade(PLATE, 0.86),
        shade(STEEL, 1.2),
        [0.45, 0.35, 0.29],
        shade(PLATE, 1.1),
    ];
    let door = if k == 0 && d.chance(0.45) {
        d.sign() * 1.55
    } else {
        0.
    };
    let win = if k == 0 {
        if door == 0. {
            Win::Two
        } else {
            Win::One(-door.signum() * 1.55)
        }
    } else {
        match d.pick(5) {
            0 | 1 => Win::Two,
            2 => Win::One(d.sign() * 1.2),
            3 => Win::Three,
            _ => Win::Slit,
        }
    };
    let n_win = match win {
        Win::Two => 2,
        Win::One(_) | Win::Slit => 1,
        Win::Three => 3,
    };
    if k > 0 {
        d.next(); // its offset (the sim's)
    }
    Storey {
        w: size.w,
        h: size.h,
        d: size.d,
        y0: size.y0,
        dx: size.dx,
        col: cols[d.pick(cols.len())],
        win,
        boarded: (k > 0 && n_win > 1 && d.chance(0.2)).then(|| d.pick(n_win)),
        door,
        rust: d.chance(0.35).then(|| d.sign()),
        balcony: k > 0 && d.chance(0.22),
        side_box: (k > 0 && d.chance(0.25)).then(|| d.sign()),
    }
}
/// The plate of rubble from storey number `id` of a home with seed `seed` (or a shack's,
/// `stompy_sim::wreck::SHACK`: scrap and rust).
pub fn rubble_col(seed: u32, id: u8) -> [f32; 3] {
    if id == stompy_sim::wreck::PART {
        // Off a fallen demigod: its side's paint, scorched.
        return shade(crate::look::paint(seed as u8), 0.55);
    }
    if id == stompy_sim::wreck::SHACK {
        return if seed.is_multiple_of(3) {
            RUST
        } else {
            shade(STEEL, 0.85)
        };
    }
    storey(seed, &[id], 0).col
}
/// Storey `k` as it's finished: a rich home's (inside a wall) in pale plate, none of its windows
/// boarded, no rust and nothing hung on its sides; the same size and place either way, so its
/// head and its tube are where they'd be.
/// Each class its own windows over the ground floor: the keepers' slits (as their furnace's),
/// the priests' one big eye a storey (as their god's), the overseers' three to watch from. None has a balcony: the
/// priests hang banners, the overseers have galleries.
fn finish(seed: u32, ids: &[u8], k: usize, class: Class) -> Storey {
    let mut s = storey(seed, ids, k);
    let k = ids[k] as usize;
    if class.works() {
        let p = class.plates();
        s.col = p[Dice::new(seed, 200 + k as u32).pick(p.len())];
        (s.boarded, s.rust, s.side_box) = (None, None, None);
        s.balcony = false;
    }
    if class.rich() {
        let p = class.plates();
        s.col = p[Dice::new(seed, 200 + k as u32).pick(p.len())];
        (s.boarded, s.rust, s.side_box) = (None, None, None);
        s.balcony = false;
        if k > 0 {
            s.win = match class {
                Class::Keeper => Win::Slit,
                Class::Priest => Win::One(0.),
                _ => Win::Three,
            };
        }
    }
    s
}
/// A storey's windows: middle and radius each (a slit's half width as its radius, `true`).
/// The panel (`homes::panel`) a window at `c` sits in: the door's side, a third across.
fn window_panel(s: &Storey, c: V3) -> usize {
    (((c.x - s.dx) / s.w + 0.5) * 3.).clamp(0., 2.) as usize
}
/// A storey's box, as the sim's `homes::panel` takes it.
fn body_box(s: &Storey) -> stompy_sim::homes::Storey {
    stompy_sim::homes::Storey {
        w: s.w,
        h: s.h,
        d: s.d,
        y0: s.y0,
        dx: s.dx,
    }
}
/// What's been done to a storey (`print::Floor`): its panels knocked out and pushed in, and where
/// on each the blow landed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Hurt {
    pub holes: u16,
    pub dents: u16,
    pub mark: [u8; stompy_sim::homes::PANELS],
}
/// Where plate `p` of storey number `id` was hit and pushed in: one to three dimples, each its
/// middle across and up from the plate's middle, how deep and how wide. The first is where the
/// blow landed (`mark`), if that's known.
fn dimples(seed: u32, id: u8, p: usize, mark: u8, pw: f32, ph: f32) -> Vec<[f32; 4]> {
    let mut d = Dice::new(seed, 2000 + id as u32 * 16 + p as u32);
    let n = 1 + d.pick(3);
    (0..n)
        .map(|i| {
            let k = if i == 0 { 1. } else { 0.6 };
            let (x, y) = (d.range(-0.3, 0.3), d.range(-0.3, 0.3));
            let hit = stompy_sim::homes::marked(mark).filter(|_| i == 0);
            let (x, y) = hit.map_or((x, y), |(x, y)| {
                (x.clamp(-0.36, 0.36), y.clamp(-0.36, 0.36))
            });
            [
                x * pw,
                y * ph,
                d.range(0.28, 0.5) * k,
                d.range(0.5, 0.85) * k.sqrt(),
            ]
        })
        .collect()
}
/// How far in a pushed-in plate is at `x`, `y` from its middle: each dimple's dip, held at the
/// plate's edges where it's riveted to the frame.
fn dent_at(dd: &[[f32; 4]], x: f32, y: f32, pw: f32, ph: f32) -> f32 {
    let edge = |u: f32, l: f32| (1. - (2. * u / l).abs().powi(4)).max(0.);
    let sum: f32 = dd
        .iter()
        .map(|&[cx, cy, depth, r]| {
            let q = ((x - cx).powi(2) + (y - cy).powi(2)) / (r * r);
            depth * (-q).exp()
        })
        .sum();
    sum.min(0.65) * edge(x, pw) * edge(y, ph)
}
/// A plate `pw` by `ph` through `m` (its face at z 0, out to +z), crumpled in at `dd`
/// (`dimples`) like a kicked can: a grid bent round each dent, creased where the metal buckled.
fn crumpled(b: &mut Builder, m: M4, pw: f32, ph: f32, dd: &[[f32; 4]], col: [f32; 3]) {
    const N: usize = 6;
    let mut crease = Dice::new(dd.len() as u32, (dd[0][0] * 997.) as u32);
    let mut v = [[V3::ZERO; N + 1]; N + 1];
    for (i, row) in v.iter_mut().enumerate() {
        for (j, p) in row.iter_mut().enumerate() {
            let (x, y) = (
                (i as f32 / N as f32 - 0.5) * pw,
                (j as f32 / N as f32 - 0.5) * ph,
            );
            let mut z = dent_at(dd, x, y, pw, ph);
            if (1..N).contains(&i) && (1..N).contains(&j) {
                z *= crease.range(0.7, 1.3);
            }
            *p = m.apply(v3(x, y, -z));
        }
    }
    let inside = m.apply(v3(0., 0., -3.));
    for i in 0..N {
        for j in 0..N {
            b.quad(
                v[i][j],
                v[i + 1][j],
                v[i + 1][j + 1],
                v[i][j + 1],
                col,
                inside,
            );
        }
    }
}
/// Inside a storey: the walls of its room, its floor, the bunk the robots sleep on.
const ROOM: [f32; 3] = [0.36, 0.28, 0.22];
/// A storey's body. Whole, one box. Hurt (docs/specs/17-breaking-buildings.md, "Plate and
/// frame"): a frame (a slab under and over, a post at each corner) with its twelve plates hung on
/// it (`homes::panel`). A plate pushed in folds at its middle, darker; one knocked out is gone,
/// torn plate round the hole and the rods that held it bent out, and the room behind it shows.
/// `id` is the storey's own number, so its tears are its own.
fn storey_body(b: &mut Builder, s: &Storey, hurt: &Hurt, seed: u32, id: u8) {
    let &Hurt { holes, dents, mark } = hurt;
    let (sw, sh, sd, y0, dx) = (s.w, s.h, s.d, s.y0, s.dx);
    if holes | dents == 0 {
        b.bbox(t(dx, y0 + sh * 0.5, 0.), v3(sw, sh, sd), 0.2, 1., s.col);
        return;
    }
    let mut d = Dice::new(seed, 900 + id as u32);
    let frame = shade(s.col, 0.7);
    let slab = 0.3;
    for y in [y0 + slab * 0.5, y0 + sh - slab * 0.5] {
        b.bbox(
            t(dx, y, 0.),
            v3(sw + 0.08, slab, sd + 0.08),
            0.06,
            1.,
            frame,
        );
    }
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        b.cube(
            t(
                dx + x * (sw * 0.5 - 0.2),
                y0 + sh * 0.5,
                z * (sd * 0.5 - 0.2),
            ) * M4::s(0.46, sh - 0.04, 0.46),
            frame,
            1.,
            1.,
        );
    }
    let open = holes != 0;
    if open {
        // The room: its floor, and a bunk against the back.
        b.cube(
            t(dx, y0 + slab + 0.02, 0.) * M4::s(sw - 0.6, 0.04, sd - 0.6),
            shade(STEEL, 0.55),
            1.,
            1.,
        );
        b.rod(
            v3(dx, y0 + sh - slab, 0.),
            v3(dx, y0 + sh - 0.7, 0.),
            0.04,
            3,
            DARK,
        );
        let bz = -sd * 0.5 + 1.1;
        for y in [0.55, 1.35] {
            b.cube(
                t(dx - sw * 0.12, y0 + y, bz) * M4::s(sw * 0.42, 0.14, 1.1),
                shade(STEEL, 0.7),
                1.,
                1.,
            );
        }
        for x in [-1., 1.] {
            b.rod(
                v3(dx - sw * 0.12 + x * sw * 0.2, y0 + slab, bz + 0.45),
                v3(dx - sw * 0.12 + x * sw * 0.2, y0 + 1.45, bz + 0.45),
                0.06,
                4,
                DARK,
            );
        }
    }
    let hs = body_box(s);
    let inner = sh - slab * 2.;
    for p in 0..stompy_sim::homes::PANELS {
        let (c, out, pw) = stompy_sim::homes::panel(&hs, p);
        let m = t(c.x, c.y, c.z) * M4::ry(out.x.atan2(out.z));
        let bit = 1 << p;
        if holes & bit != 0 {
            // Torn plate round the hole, hanging off the slabs and the posts.
            for _ in 0..3 {
                let e = d.sign();
                let y = if d.chance(0.6) {
                    inner * 0.5 - d.range(0.1, 0.35)
                } else {
                    -inner * 0.5 + d.range(0.1, 0.3)
                };
                b.cube(
                    m * t(e * (pw * 0.5 - d.range(0.2, 0.45)), y, -0.08)
                        * M4::rz(d.range(-0.9, 0.9))
                        * M4::rx(d.range(-0.4, 0.7))
                        * M4::s(d.range(0.4, 0.8), d.range(0.35, 0.7), 0.08),
                    shade(s.col, 1.25),
                    0.6,
                    0.6,
                );
            }
            // The rods that held it, bent out of the slab over it.
            for _ in 0..2 {
                let x = d.range(-0.35, 0.35) * pw;
                let top = v3(x, inner * 0.5, -0.1);
                let knee = v3(
                    x + d.range(-0.25, 0.25),
                    inner * 0.5 - d.range(0.4, 0.8),
                    0.05,
                );
                let end = knee + v3(d.range(-0.2, 0.2), d.range(-0.3, 0.1), d.range(0.4, 0.8));
                b.rod(m.apply(top), m.apply(knee), 0.05, 4, RUST);
                b.rod(m.apply(knee), m.apply(end), 0.05, 4, RUST);
            }
            continue;
        }
        if dents & bit != 0 {
            crumpled(
                b,
                m,
                pw,
                sh - 0.04,
                &dimples(seed, id, p, mark[p], pw, sh),
                s.col,
            );
        } else {
            b.cube(
                m * t(0., 0., -0.09) * M4::s(pw - 0.02, sh - 0.04, 0.18),
                s.col,
                1.,
                1.,
            );
        }
        if open {
            // Its inside, the room's wall.
            b.cube(m * t(0., 0., -0.7) * M4::s(pw, inner, 0.06), ROOM, 1., 1.);
        }
    }
}
fn windows(s: &Storey) -> Vec<(V3, f32, bool)> {
    let (y, z) = (s.y0 + s.h * 0.55, s.d * 0.5);
    let at = |x: f32, r: f32, slit: bool| (v3(s.dx + x, y, z), r, slit);
    match s.win {
        Win::Two => vec![at(-1.45, 0.42, false), at(1.45, 0.42, false)],
        Win::One(x) => vec![at(x, 0.58, false)],
        Win::Three => vec![
            at(-1.8, 0.3, false),
            at(0., 0.3, false),
            at(1.8, 0.3, false),
        ],
        Win::Slit => vec![at(0., s.w * 0.3, true)],
    }
}
/// The head on top of a home of `n` storeys with seed `seed`: its frame (its middle, turned a
/// little), its size, and its eye's radius.
pub fn home_head(seed: u32, ids: &[u8]) -> (M4, V3, f32) {
    let n = ids.len();
    let mut d = Dice::new(seed, 7);
    let top = storey(seed, ids, n - 1);
    let k = d.range(0.85, 1.15);
    let size = v3(
        (HOME_W * 0.55 * k).min(top.w - 0.4),
        1.7 * k,
        (HOME_W * 0.5 * k).min(top.d - 0.3),
    );
    let x = top.dx
        + d.range(-0.5, 0.5)
            .clamp(-(top.w - size.x) * 0.5, (top.w - size.x) * 0.5);
    let yaw = d.range(-0.3, 0.3);
    let eye = [0.34, 0.42, 0.52][d.pick(3)];
    (
        t(x, n as f32 * STOREY_H + 0.25 + size.y * 0.5, 0.2) * M4::ry(yaw),
        size,
        eye,
    )
}
/// How far over a home's top storey its head reaches.
pub fn home_head_top(seed: u32, ids: &[u8]) -> f32 {
    let (_, s, _) = home_head(seed, ids);
    0.25 + s.y
}
/// The head's eye, facing out of its face.
fn home_eye(seed: u32, ids: &[u8]) -> M4 {
    let (f, s, _) = home_head(seed, ids);
    f * t(0., 0.08, s.z * 0.5)
}
/// The teal pupil of a home of `n` storeys, in its frame.
pub fn home_pupil(seed: u32, ids: &[u8]) -> M4 {
    let (_, _, r) = home_head(seed, ids);
    home_eye(seed, ids) * t(0., 0., 0.06) * M4::rx(FRAC_PI_2) * M4::s(r * 0.62, 1., r * 0.62)
}
/// A home of `n` storeys with seed `seed`: on legs (four jointed ones, two thick ones, or a
/// plinth of sleepers), riveted storeys narrowing as they rise each a little off true, the
/// windows of each, the door, a pipe or two, balconies and boxes stuck on, the roof and what's on
/// it, and the head; storeys `STOREY_H` each, its foot at 0. A `rich` one (inside a wall) is
/// finished as `finish` says, its trim in brass, a rail all round its roof, no crates, and a
/// brass spire on its head. Each `class` inside adds its own (`class_storey`, `class_roof`,
/// `class_head`).
#[cfg(test)]
pub fn home(seed: u32, ids: &[u8], paint: [f32; 3], class: Class) -> Builder {
    home_parts(seed, ids, &[], paint, class).0
}
/// A home and what glows on it besides its windows (the keepers' molten, the priests' flames, the
/// overseers' lamp), white, to draw lit with the windows.
///
/// `hurt` is each storey's panels knocked out and pushed in (`print::Floor`), from the ground up;
/// a storey past its end is whole.
fn home_parts(
    seed: u32,
    ids: &[u8],
    hurt: &[Hurt],
    paint: [f32; 3],
    class: Class,
) -> (Builder, Builder) {
    let n = ids.len();
    let mut b = Builder::default();
    let mut g = Builder::default();
    let rich = class.rich();
    let trim = if rich { BRASS } else { STEEL };
    let dark = shade(paint, 0.55);
    let w = HOME_W;
    let mut d = Dice::new(seed, 1);
    // The legs: a keeper's two thick ones, a priest's plinth, an overseer's four.
    let legs = d.pick(5);
    match match class {
        Class::Plain => legs,
        Class::Keeper => 3,
        Class::Priest | Class::Shop => 4,
        Class::Overseer | Class::Post => 0,
    } {
        0..=2 => {
            for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                let at = v3(x * w * 0.36, 0., z * w * 0.33);
                b.bbox(t(at.x, 0.62, at.z), v3(0.75, 0.6, 0.75), 0.08, 1., dark);
                drum(&mut b, at + v3(0., 0.5, 0.), 0.72, 0.95, 6, DARK, STEEL);
                b.bbox(
                    t(at.x, 0.13, at.z + 0.12),
                    v3(1.2, 0.26, 1.35),
                    0.07,
                    0.85,
                    DARK,
                );
                if z > 0. {
                    for s in [-1., 0., 1.] {
                        b.cube1(
                            t(at.x + s * 0.38, 0.09, at.z + 0.9)
                                * M4::ry(s * 0.3)
                                * M4::s(0.24, 0.18, 0.5),
                            STEEL,
                        );
                    }
                }
            }
        }
        3 => {
            // Two thick legs, a big foot each.
            for x in [-1., 1.] {
                let at = v3(x * w * 0.3, 0., 0.);
                b.bbox(t(at.x, 0.55, 0.), v3(1.5, 0.6, w * 0.6), 0.1, 1., dark);
                drum(&mut b, at + v3(0., 0.45, 0.), 1.1, 1.5, 8, DARK, STEEL);
                b.bbox(t(at.x, 0.14, 0.4), v3(2.1, 0.28, w * 0.8), 0.08, 0.8, DARK);
            }
        }
        _ => {
            // A plinth of sleepers, crossed.
            for (k, y) in [0.14, 0.42, 0.7].into_iter().enumerate() {
                for i in 0..3 {
                    let o = (i as f32 - 1.) * w * 0.32;
                    let m = if k % 2 == 0 {
                        t(o, y, 0.) * M4::s(0.9, 0.28, w * 0.86)
                    } else {
                        t(0., y, o) * M4::s(w * 0.9, 0.28, 0.9)
                    };
                    let (worn, mid) = match class {
                        Class::Plain => (RUST, shade(STEEL, 0.8)),
                        Class::Priest => (shade(PRIEST[1], 0.85), BRASS),
                        _ => (shade(STEEL, 0.9), shade(STEEL, 0.8)),
                    };
                    b.cube1(m, if i == 1 { mid } else { worn });
                }
            }
        }
    }
    let pipe_x = d.sign() * w * 0.3;
    let two_pipes = d.chance(0.3);
    for k in 0..n {
        let s = finish(seed, ids, k, class);
        let (sw, sh, sd, y0, dx) = (s.w, s.h, s.d, s.y0, s.dx);
        let shot = hurt.get(k).copied().unwrap_or_default();
        let Hurt { holes, dents, mark } = shot;
        storey_body(&mut b, &s, &shot, seed, ids[k]);
        class_storey(&mut b, &mut g, &s, k, n, class, paint, seed);
        if let Some(side) = s
            .rust
            .filter(|&x| holes & (7 << if x > 0. { 3 } else { 9 }) == 0)
        {
            b.bbox(
                t(dx + side * (sw * 0.5 + 0.03), y0 + sh * 0.45, -sd * 0.15),
                v3(0.1, sh * 0.6, sd * 0.4),
                0.03,
                1.,
                RUST,
            );
        }
        // A band of the paint under its top, riveted front and back.
        b.bbox(
            t(dx, y0 + sh - 0.22, 0.),
            v3(sw + 0.16, 0.3, sd + 0.16),
            0.06,
            1.,
            paint,
        );
        for z in [-1., 1.] {
            for i in 0..4 {
                let x = dx + sw * (i as f32 / 3. - 0.5) * 0.8;
                b.cube1(
                    t(x, y0 + sh - 0.22, z * (sd * 0.5 + 0.1)) * M4::s1(0.14),
                    shade(paint, 0.6),
                );
            }
        }
        // The windows, framed (lit when someone's in: `home_lit`); one boarded over.
        for (i, (c, r, slit)) in windows(&s).into_iter().enumerate() {
            let p = 1 << window_panel(&s, c);
            if holes & p != 0 {
                continue;
            }
            // Pushed in with its plate, its glass gone dark.
            let c = if dents & p != 0 {
                let q = window_panel(&s, c);
                let (mid, _, pw) = stompy_sim::homes::panel(&body_box(&s), q);
                let dd = dimples(seed, ids[k], q, mark[q], pw, sh);
                c - v3(0., 0., dent_at(&dd, c.x - mid.x, c.y - mid.y, pw, sh))
            } else {
                c
            };
            if slit {
                b.bbox(
                    t(c.x, c.y, c.z + 0.04),
                    v3(r * 2. + 0.3, 0.7, 0.12),
                    0.04,
                    1.,
                    trim,
                );
                b.bbox(
                    t(c.x, c.y, c.z + 0.08),
                    v3(r * 2., 0.42, 0.08),
                    0.02,
                    1.,
                    DARK,
                );
            } else {
                eye(&mut b, t(c.x, c.y, c.z), r, 0.2, 8, trim);
            }
            if s.boarded == Some(i) {
                b.bbox(
                    t(c.x, c.y, c.z + 0.25) * M4::rz(0.25),
                    v3(r * 2.6, r * 0.9, 0.08),
                    0.02,
                    1.,
                    [0.5, 0.4, 0.3],
                );
            }
        }
        // A balcony: a ledge out front with a rail.
        if s.balcony {
            let (bw, z) = (sw * 0.7, sd * 0.5 + 0.45);
            b.bbox(
                t(dx, y0 + 0.1, z),
                v3(bw, 0.18, 0.9),
                0.04,
                1.,
                shade(STEEL, 0.85),
            );
            for x in [-1., 1.] {
                b.rod(
                    v3(dx + x * bw * 0.5, y0 + 0.2, z + 0.4),
                    v3(dx + x * bw * 0.5, y0 + 1.0, z + 0.4),
                    0.07,
                    4,
                    DARK,
                );
            }
            b.rod(
                v3(dx - bw * 0.5, y0 + 1.0, z + 0.4),
                v3(dx + bw * 0.5, y0 + 1.0, z + 0.4),
                0.07,
                4,
                if rich { BRASS } else { shade(paint, 0.8) },
            );
        }
        // A box hung on a side: a tank or a vent unit.
        if let Some(side) = s.side_box {
            let x = dx + side * (sw * 0.5 + 0.45);
            b.bbox(
                t(x, y0 + sh * 0.5, sd * 0.1),
                v3(0.9, sh * 0.6, 1.4),
                0.08,
                1.,
                shade(STEEL, 0.9),
            );
            vent(
                &mut b,
                t(x + side * 0.46, y0 + sh * 0.5, sd * 0.1) * M4::ry(side * FRAC_PI_2),
                1.,
                0.9,
                3,
                DARK,
            );
        }
        // The pipe down the back (and one down the other corner), clamped to each storey.
        for (i, px) in [pipe_x, -pipe_x].into_iter().enumerate() {
            if i == 1 && !two_pipes {
                continue;
            }
            let pz = -(w * 0.45 + 0.3);
            b.bbox(
                t(px, y0 + sh * 0.5, (pz - sd * 0.5) * 0.5),
                v3(0.3, 0.2, -pz - sd * 0.5 + 0.1),
                0.04,
                1.,
                DARK,
            );
            if k + 1 == n {
                let hi = y0 + sh;
                let c = shade(STEEL, 0.8);
                b.rod(v3(px, 0.25, pz), v3(px, hi + 0.5, pz), 0.34, 6, c);
                b.rod(v3(px, 0.25, pz), v3(px, 0.25, pz - 0.6), 0.34, 6, c);
                b.rod(v3(px, hi + 0.5, pz), v3(px, hi + 0.5, -sd * 0.3), 0.3, 6, c);
            }
        }
        if k == 0 {
            // The door, under a canopy in the paint (or a hood), a step up to it.
            let (fz, x) = (sd * 0.5, s.door);
            b.bbox(
                t(x, y0 + 0.62, fz + 0.02),
                v3(1.3, 1.25, 0.12),
                0.03,
                1.,
                DARK,
            );
            if Dice::new(seed, 3).chance(0.5) {
                b.bbox(
                    t(x, y0 + 1.35, fz + 0.4),
                    v3(1.9, 0.14, 0.85),
                    0.04,
                    1.,
                    paint,
                );
            } else {
                b.bbox(
                    t(x, y0 + 1.42, fz + 0.3) * M4::rx(0.45),
                    v3(1.7, 0.12, 0.8),
                    0.04,
                    1.,
                    shade(STEEL, 0.8),
                );
                for sx in [-1., 1.] {
                    b.rod(
                        v3(x + sx * 0.8, y0 + 1.45, fz + 0.65),
                        v3(x + sx * 0.8, y0 + 1.1, fz + 0.05),
                        0.06,
                        4,
                        DARK,
                    );
                }
            }
            for (y, z, dd) in [(0.3, 0.3, 0.6), (0.58, 0.12, 0.3)] {
                b.bbox(
                    t(x, y, fz + z),
                    v3(1.3, 0.25, dd),
                    0.04,
                    1.,
                    shade(STEEL, 0.9),
                );
            }
        }
    }
    class_mass(&mut b, &mut g, seed, ids, class, paint);
    // The roof: a slab overhanging the top storey, a rail round it (mostly), what's on it.
    let top = storey(seed, ids, n - 1);
    let (tw, td, tx) = (top.w, top.d, top.dx);
    let roof = top.y0 + top.h;
    b.bbox(
        t(tx, roof + 0.12, 0.),
        v3(tw + 0.5, 0.25, td + 0.5),
        0.05,
        1.,
        shade(STEEL, 0.75),
    );
    let mut d = Dice::new(seed, 5);
    if d.chance(0.7) || rich {
        let (rx, rz) = (tw * 0.5 + 0.1, td * 0.5 + 0.1);
        let corners = [
            v3(tx - rx, 0., -rz),
            v3(tx + rx, 0., -rz),
            v3(tx + rx, 0., rz),
            v3(tx - rx, 0., rz),
        ];
        for i in 0..4 {
            let (a, c) = (corners[i], corners[(i + 1) % 4]);
            let y = v3(0., roof + 0.25, 0.);
            b.rod(a + y, a + y + v3(0., 0.55, 0.), 0.08, 4, DARK);
            b.rod(
                a + y + v3(0., 0.55, 0.),
                c + y + v3(0., 0.55, 0.),
                0.07,
                4,
                if rich { BRASS } else { shade(paint, 0.8) },
            );
        }
    }
    if class.works() {
        works_roof(&mut b, class, roof + 0.25, paint);
        return (b, g);
    }
    // One or two things at the back corners of the roof; the rich have their own.
    let side = d.sign();
    if rich {
        class_roof(&mut b, &mut g, class, v3(tx, roof + 0.25, 0.), tw, td, side);
    }
    for i in 0..(1 + d.chance(0.5) as usize) * (!rich) as usize {
        let x = tx + side * if i == 0 { 1. } else { -1. } * tw * 0.3;
        let at = v3(x, roof + 0.25, -td * 0.3);
        match d.pick(5) {
            0 => {
                // A tank on legs.
                for (lx, lz) in [(-0.4, -0.4), (0.4, -0.4), (-0.4, 0.4), (0.4, 0.4)] {
                    b.rod(at + v3(lx, 0., lz), at + v3(lx, 0.8, lz), 0.08, 4, DARK);
                }
                b.cyl(
                    t(at.x, at.y + 1.35, at.z) * M4::s(1.3, 1.1, 1.3),
                    shade(STEEL, 1.05),
                    8,
                    1.,
                );
            }
            1 => {
                // A dish on a post, tipped up.
                b.rod(at, at + v3(0., 0.9, 0.), 0.12, 4, DARK);
                b.cyl(
                    t(at.x, at.y + 1.15, at.z) * M4::rx(-0.7) * M4::s(1.2, 0.3, 1.2),
                    BRIGHT,
                    10,
                    0.25,
                );
            }
            2 => {
                // A short stack, ringed, capped.
                b.rod(at, at + v3(0., 1.8, 0.), 0.55, 8, shade(STEEL, 0.8));
                b.rod(at + v3(0., 1.2, 0.), at + v3(0., 1.35, 0.), 0.7, 8, DARK);
                b.cyl(
                    t(at.x, at.y + 1.95, at.z) * M4::s(0.8, 0.3, 0.8),
                    DARK,
                    8,
                    0.6,
                );
            }
            3 => {
                // Crates, stacked.
                b.bbox(
                    t(at.x, at.y + 0.35, at.z),
                    v3(0.9, 0.7, 0.9),
                    0.05,
                    1.,
                    RUST,
                );
                b.bbox(
                    t(at.x + 0.1, at.y + 0.95, at.z - 0.05) * M4::ry(0.4),
                    v3(0.7, 0.5, 0.7),
                    0.05,
                    1.,
                    shade(PLATE, 0.9),
                );
            }
            _ => {
                // A flagpole in the paint.
                b.rod(at, at + v3(0., 3.2, 0.), 0.08, 4, STEEL);
                b.bbox(
                    t(at.x + 0.45, at.y + 2.85, at.z),
                    v3(0.9, 0.5, 0.04),
                    0.01,
                    1.,
                    paint,
                );
            }
        }
    }
    // The head: its shell, the eye, a brow (cocked or not), fins, ears or a stack, an aerial,
    // the tag.
    let (hf, hs, er) = home_head(seed, ids);
    let mut d = Dice::new(seed, 9);
    b.bbox(hf, hs, 0.2, 1., paint);
    let e = home_eye(seed, ids);
    eye(&mut b, e, er, 0.18, 12, trim);
    class_head(&mut b, class, hf, hs, e, er);
    b.bbox(
        e * t(0., er + 0.3, 0.12) * M4::rz(d.range(-0.22, 0.22)) * M4::rx(-0.3),
        v3(hs.x * 0.6, 0.18, 0.55),
        0.04,
        1.,
        dark,
    );
    if d.chance(0.65) {
        fins(&mut b, e * t(0., -er - 0.3, 0.02), 1.1, 0.22, 5);
    }
    if d.chance(0.7) {
        for s in [-1., 1.] {
            drum(
                &mut b,
                hf.apply(v3(s * (hs.x * 0.5 + 0.05), 0.1, -0.2)),
                0.6,
                0.3,
                8,
                DARK,
                STEEL,
            );
        }
    } else {
        let s = d.sign();
        let at = hf.apply(v3(s * hs.x * 0.35, hs.y * 0.5, -hs.z * 0.25));
        b.rod(at, at + v3(0., 1.1, 0.), 0.4, 8, shade(STEEL, 0.75));
        b.rod(at + v3(0., 0.7, 0.), at + v3(0., 0.85, 0.), 0.55, 8, DARK);
    }
    if d.chance(0.8) {
        let base = hf.apply(v3(d.sign() * 1.1, hs.y * 0.5 - 0.05, -0.9));
        let tip = base + v3(0.35, d.range(1.4, 2.6), -0.2);
        b.rod(base, tip, 0.08, 4, STEEL);
        b.bbox(
            t(tip.x + 0.32, tip.y - 0.25, tip.z),
            v3(0.6, 0.35, 0.04),
            0.01,
            1.,
            paint,
        );
    }
    if d.chance(0.5) {
        tag(&mut b, e * t(er + 0.13, er + 0.23, 0.3), 0.22, paint);
    }
    (b, g)
}
/// What's on the roof (its top at `y`) of a shop, a stack and the cradle its sign stands in (the
/// part it makes, `scene/works.rs`); and of an ore post, a hopper heaped with ore and its chute.
fn works_roof(b: &mut Builder, class: Class, y: f32, paint: [f32; 3]) {
    if class == Class::Shop {
        let s = stompy_sim::works::STACK;
        let (foot, top) = (v3(s.x, y, s.z), v3(s.x, y + s.y - 0.25, s.z));
        b.rod(foot, top, 1.0, 8, shade(DARK, 1.6));
        for k in [0.35, 0.75] {
            let p = foot + (top - foot) * k;
            b.rod(p, p + v3(0., 0.22, 0.), 1.2, 8, paint);
        }
        b.rod(top, top + v3(0., 0.25, 0.), 1.25, 8, DARK);
        // The cradle.
        b.bbox(t(0.6, y + 0.15, 0.4), v3(3.4, 0.3, 3.4), 0.06, 1., paint);
        b.bbox(t(0.6, y + 0.35, 0.4), v3(2.6, 0.2, 2.6), 0.05, 1., DARK);
        return;
    }
    // The hopper, wide at the top, on four legs.
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        b.rod(
            v3(x * 1.7, y, z * 1.7),
            v3(x * 2.1, y + 2.6, z * 2.1),
            0.3,
            6,
            DARK,
        );
    }
    let wall = |b: &mut Builder, m: M4| b.bbox(m, v3(5.4, 2.2, 0.3), 0.05, 0.62, SHOP[1]);
    for k in 0..4 {
        // (its walls lean out, narrow end down)
        let f = M4::ry(k as f32 * FRAC_PI_2) * t(0., 0., 0.);
        wall(
            b,
            t(0., y + 2.3, 0.) * f * t(0., 0., 2.15) * M4::rx(0.42) * M4::rz(PI),
        );
    }
    b.bbox(t(0., y + 1.15, 0.), v3(2.6, 0.5, 2.6), 0.05, 1., DARK);
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2;
        let rim = t(0., y + 3.35, 0.) * M4::ry(a) * t(0., 0., 2.75);
        b.bbox(rim, v3(5.9, 0.35, 0.35), 0.05, 1., paint);
    }
    for k in 0..9 {
        let a = k as f32 * 2.4;
        let r = 0.62 * (k as f32).sqrt();
        let m = t(a.sin() * r, y + 3.35 - r * 0.25, a.cos() * r) * M4::ry(a) * M4::s1(1.35);
        b.lump(m, shade(RUST, 0.8 + 0.1 * (k % 3) as f32), 0, 0.5, k as f32);
    }
}
/// Copper, for the keepers' pipes.
const COPPER: [f32; 3] = [0.62, 0.36, 0.22];
/// What a class adds to storey `s` (number `k` of `n`) of its home; what glows, into `g`.
#[allow(clippy::too_many_arguments)]
fn class_storey(
    b: &mut Builder,
    g: &mut Builder,
    s: &Storey,
    k: usize,
    n: usize,
    class: Class,
    paint: [f32; 3],
    seed: u32,
) {
    let (sw, sh, sd, y0, dx) = (s.w, s.h, s.d, s.y0, s.dx);
    let fz = sd * 0.5;
    match class {
        Class::Plain | Class::Shop | Class::Post => {}
        Class::Keeper => {
            // Iron straps up its front corners, and a seam glowing at its foot.
            for x in [-1., 1.] {
                b.bbox(
                    t(dx + x * (sw * 0.5 - 0.1), y0 + sh * 0.5, fz - 0.1),
                    v3(0.5, sh - 0.05, 0.5),
                    0.05,
                    1.,
                    shade(DARK, 1.7),
                );
            }
            g.cube1(
                t(dx, y0 + 0.12, fz + 0.03) * M4::s(sw * 0.78, 0.1, 0.06),
                HOT,
            );
            if k == 0 {
                // Its own tap off the city's metal: a copper pipe up its front, a wheel on it,
                // a spout over a basin glowing by the door.
                let side = if s.door != 0. {
                    -s.door.signum()
                } else {
                    Dice::new(seed, 11).sign()
                };
                let px = side * 2.75;
                b.bbox(t(px, 0.35, fz + 0.65), v3(1.1, 0.7, 1.0), 0.06, 1., DARK);
                g.cube1(t(px, 0.71, fz + 0.65) * M4::s(0.85, 0.04, 0.75), HOT);
                let (lo, hi, out) = (v3(px, 0.2, fz + 0.2), 2.4, fz + 0.8);
                b.rod(lo, v3(px, hi, lo.z), 0.32, 6, COPPER);
                b.rod(v3(px, hi, lo.z), v3(px, hi, out), 0.3, 6, COPPER);
                b.rod(v3(px, hi, out), v3(px, 1.55, out), 0.26, 6, COPPER);
                rim(b, t(px, 1.5, lo.z + 0.16), 0.22, 0.34, 0.07, 8, BRASS);
                g.rod(v3(px, 1.5, out), v3(px, 0.72, out), 0.08, 4, HOT);
            }
        }
        Class::Priest => {
            // Two banners in the paint down its front, one over the other storey to storey, an
            // eye in brass on each; a brass rod they hang from under the roof.
            for x in [-1., 1.] {
                let bx = dx + x * (sw * 0.5 - 0.8);
                b.bbox(
                    t(bx, y0 + sh * 0.5, fz + 0.12),
                    v3(1.0, sh, 0.05),
                    0.01,
                    1.,
                    shade(paint, 0.85),
                );
                rim(
                    b,
                    t(bx, y0 + sh * 0.5, fz + 0.15),
                    0.12,
                    0.26,
                    0.05,
                    8,
                    BRASS,
                );
                if k + 1 == n {
                    let y = y0 + sh - 0.05;
                    b.rod(
                        v3(bx - 0.65, y, fz + 0.16),
                        v3(bx + 0.65, y, fz + 0.16),
                        0.08,
                        4,
                        BRASS,
                    );
                }
                if k == 0 {
                    // A notched tail.
                    for e in [-1., 1.] {
                        b.cube1(
                            t(bx + e * 0.3, y0 - 0.2, fz + 0.12) * M4::s(0.4, 0.4, 0.05),
                            shade(paint, 0.85),
                        );
                    }
                }
            }
        }
        Class::Overseer => {
            // Awnings in the paint over its windows.
            for (c, r, _) in windows(s) {
                let hw = r + 0.3;
                b.bbox(
                    t(c.x, c.y + r + 0.42, c.z + 0.32) * M4::rx(0.5),
                    v3(hw * 2., 0.08, 0.8),
                    0.02,
                    1.,
                    paint,
                );
            }
            // A gallery round its front and sides every other storey, railed in brass, on
            // struts: to look out over the wall from.
            if k % 2 == 1 {
                let (ox, oz, y) = (sw * 0.5 + 0.75, fz + 0.9, y0 + 0.05);
                let floor = shade(STEEL, 0.85);
                b.cube1(t(dx, y, fz + 0.45) * M4::s(ox * 2., 0.18, 0.9), floor);
                for x in [-1., 1.] {
                    b.cube1(
                        t(dx + x * (sw * 0.5 + 0.375), y, 0.) * M4::s(0.75, 0.18, sd),
                        floor,
                    );
                    b.rod(
                        v3(dx + x * sw * 0.3, y - 0.9, fz),
                        v3(dx + x * sw * 0.3, y, oz - 0.1),
                        0.1,
                        4,
                        DARK,
                    );
                }
                let rail = |p: V3| v3(dx + p.x, y + 0.95, p.z);
                let corners = [
                    v3(-ox, 0., -fz),
                    v3(-ox, 0., oz),
                    v3(ox, 0., oz),
                    v3(ox, 0., -fz),
                ];
                for i in 0..3 {
                    b.rod(rail(corners[i]), rail(corners[i + 1]), 0.08, 4, BRASS);
                }
                for c in corners {
                    b.rod(rail(c) - v3(0., 0.9, 0.), rail(c), 0.08, 4, DARK);
                }
            }
        }
    }
}
/// Which front corner of the roof the telescope (or a plain home's clutter) takes.
fn roof_side(seed: u32) -> f32 {
    let mut d = Dice::new(seed, 5);
    let _ = d.chance(0.7);
    d.sign()
}
/// Stone for the priests' columns and buttresses.
fn stone() -> [f32; 3] {
    shade(PRIEST[1], 0.92)
}
/// A wedge from `x0` to `x1` across, from `za` to `zb` deep: its foot at `y0`, rising to `y1`
/// along the `za` edge and to `y2` along the `zb` one.
#[allow(clippy::too_many_arguments)]
fn wedge(
    b: &mut Builder,
    x0: f32,
    x1: f32,
    za: f32,
    zb: f32,
    y0: f32,
    y1: f32,
    y2: f32,
    col: [f32; 3],
) {
    hexa(
        b,
        [
            v3(x0, y0, za),
            v3(x1, y0, za),
            v3(x0, y1, za),
            v3(x1, y1, za),
            v3(x0, y0, zb),
            v3(x1, y0, zb),
            v3(x0, y2, zb),
            v3(x1, y2, zb),
        ],
        col,
    );
}
/// What a rich class builds round its home's storeys, so its shape is its own (the owner,
/// 2026-12-08: "Can we make the shapes of the buildings more architecturally interesting?").
/// The storeys stay as they are, so the tubes and the head find them where they were. The keepers
/// a works: a round tank tower on one side, a shed with a sawtooth roof on the other. The priests
/// a temple: a portico of columns before the door, flying buttresses up the sides, pointed arches
/// over the eyes, pinnacles. The overseers a watch house: a round turret on a front corner with a
/// lantern under a cone, an arcade along the ground floor the first gallery stands on.
fn class_mass(
    b: &mut Builder,
    g: &mut Builder,
    seed: u32,
    ids: &[u8],
    class: Class,
    paint: [f32; 3],
) {
    let n = ids.len();
    let h = n as f32 * STOREY_H;
    let s0 = finish(seed, ids, 0, class);
    let fz = s0.d * 0.5;
    match class {
        Class::Shop | Class::Post => {}
        Class::Plain => plain_mass(b, seed, ids),
        Class::Keeper => {
            let side = Dice::new(seed, 21).sign();
            // The tank tower, hooped in brass, a cone on it, a pipe across to the house.
            let (x, z, top) = (side * 5.0, -0.6, h + 2.2);
            b.cyl(
                t(x, top * 0.5, z) * M4::s(3.2, top, 3.2),
                shade(DARK, 1.6),
                10,
                1.,
            );
            for y in [top * 0.3, top * 0.62, top - 0.3] {
                b.cyl(t(x, y, z) * M4::s(3.4, 0.22, 3.4), BRASS, 10, 1.);
            }
            b.cyl(t(x, top + 0.6, z) * M4::s(3.3, 1.2, 3.3), DARK, 10, 0.);
            b.rod(
                v3(x, h - 0.8, z),
                v3(side * 3.3, h - 0.8, z),
                0.45,
                6,
                COPPER,
            );
            // The shed: one high storey, a door glowing, its roof three teeth with their lights
            // lit, facing the street.
            let (sx, sw, sh, sd, sz) = (-side * 5.6, 4.2, 3.0, 5.6, 0.2);
            b.bbox(t(sx, sh * 0.5, sz), v3(sw, sh, sd), 0.1, 1., KEEPER[1]);
            b.bbox(
                t(sx, 1.15, sz + sd * 0.5 + 0.03),
                v3(2.4, 2.3, 0.1),
                0.02,
                1.,
                DARK,
            );
            g.cube1(
                t(sx, 0.75, sz + sd * 0.5 + 0.09) * M4::s(1.9, 1.2, 0.04),
                HOT,
            );
            for i in 0..3 {
                let z0 = sz - sd * 0.5 + sd * i as f32 / 3.;
                let z1 = z0 + sd / 3.;
                let (x0, x1) = (sx - sw * 0.5, sx + sw * 0.5);
                wedge(
                    b,
                    x0,
                    x1,
                    z0,
                    z1,
                    sh,
                    sh + 0.05,
                    sh + 1.2,
                    shade(STEEL, 0.7),
                );
                g.cube1(
                    t(sx, sh + 0.6, z1 + 0.03) * M4::s(sw * 0.86, 0.9, 0.04),
                    HOT,
                );
            }
        }
        Class::Priest => {
            let stone = stone();
            // The portico: four columns, a beam, a low pediment edged in brass, a step.
            let (pz, ph) = (fz + 1.5, 2.25);
            for x in [-2.7, -0.9, 0.9, 2.7] {
                b.cube1(t(x, 0.15, pz) * M4::s(0.6, 0.3, 0.6), stone);
                b.rod(v3(x, 0.3, pz), v3(x, ph - 0.2, pz), 0.38, 8, stone);
                b.cube1(t(x, ph - 0.1, pz) * M4::s(0.6, 0.2, 0.6), BRASS);
            }
            b.bbox(
                t(0., ph + 0.15, fz + 0.9),
                v3(6.4, 0.3, 1.9),
                0.03,
                1.,
                stone,
            );
            let (y0, y1, zb) = (ph + 0.3, ph + 0.85, fz + 1.85);
            hexa(
                b,
                [
                    v3(-3.2, y0, fz),
                    v3(3.2, y0, fz),
                    v3(0., y1, fz),
                    v3(0., y1, fz),
                    v3(-3.2, y0, zb),
                    v3(3.2, y0, zb),
                    v3(0., y1, zb),
                    v3(0., y1, zb),
                ],
                stone,
            );
            for x in [-1., 1.] {
                b.rod(
                    v3(x * 3.25, y0, zb + 0.06),
                    v3(0., y1 + 0.05, zb + 0.06),
                    0.1,
                    4,
                    BRASS,
                );
            }
            b.cube1(t(0., 0.08, fz + 2.3) * M4::s(6.6, 0.16, 0.6), stone);
            // Flying buttresses: a stepped pier each side, a pinnacle on it, arms flying up to
            // the wall.
            let ph = if n >= 4 { 8. } else { (h - 1.5).max(2.) };
            for x in [-1., 1.] {
                let px = x * 5.0;
                b.bbox(
                    t(px, ph * 0.25, 0.),
                    v3(1.3, ph * 0.5, 1.6),
                    0.05,
                    1.,
                    stone,
                );
                b.bbox(
                    t(px, ph * 0.75, 0.),
                    v3(0.9, ph * 0.5, 1.2),
                    0.05,
                    1.,
                    stone,
                );
                b.cyl(t(px, ph + 0.9, 0.) * M4::s(0.9, 1.8, 0.9), stone, 4, 0.);
                b.sphere(t(px, ph + 1.85, 0.) * M4::s1(0.28), BRASS, 4, 2);
                for (k, y) in [(2, 5.6), (3, 8.0)] {
                    if k >= n {
                        continue;
                    }
                    let s = finish(seed, ids, k, class);
                    let wall = s.dx + x * s.w * 0.5;
                    b.rod(
                        v3(px - x * 0.4, y - 1.6, 0.),
                        v3(wall, y, 0.),
                        0.42,
                        6,
                        stone,
                    );
                }
            }
            // A pointed arch over each eye.
            for k in 1..n {
                for (c, r, _) in windows(&finish(seed, ids, k, class)) {
                    for x in [-1., 1.] {
                        b.rod(
                            v3(c.x + x * (r + 0.32), c.y - 0.15, c.z + 0.1),
                            v3(c.x, c.y + r + 0.75, c.z + 0.1),
                            0.16,
                            4,
                            shade(stone, 0.78),
                        );
                    }
                }
            }
            // Pinnacles at the roof's back corners.
            let top = finish(seed, ids, n - 1, class);
            for x in [-1., 1.] {
                b.cyl(
                    t(
                        top.dx + x * (top.w * 0.5 - 0.35),
                        h + 1.05,
                        -(top.d * 0.5 - 0.35),
                    ) * M4::s(0.6, 1.6, 0.6),
                    stone,
                    4,
                    0.,
                );
            }
        }
        Class::Overseer => {
            let top = finish(seed, ids, n - 1, class);
            let side = -roof_side(seed);
            let (tx, tz, r) = (top.dx + side * top.w * 0.5, top.d * 0.5, 1.35);
            let tt = h + 0.3;
            // The turret, banded in the paint each storey, a lit slit in each looking out.
            b.cyl(
                t(tx, (0.3 + tt) * 0.5, tz) * M4::s(r * 2., tt - 0.3, r * 2.),
                RICH[0],
                10,
                1.,
            );
            let out = v3(side, 0., 1.).norm();
            let yaw = out.x.atan2(out.z);
            for k in 0..n {
                if k > 0 {
                    b.cyl(
                        t(tx, k as f32 * STOREY_H - 0.22, tz)
                            * M4::s(r * 2. + 0.15, 0.28, r * 2. + 0.15),
                        paint,
                        10,
                        1.,
                    );
                }
                let y = if k == 0 {
                    1.6
                } else {
                    k as f32 * STOREY_H + 1.2
                };
                let p = v3(tx, y, tz) + out * (r - 0.02);
                b.bbox(
                    t(p.x, p.y, p.z) * M4::ry(yaw),
                    v3(0.5, 1.0, 0.12),
                    0.02,
                    1.,
                    BRASS,
                );
                g.cube1(
                    t(p.x, p.y, p.z) * M4::ry(yaw) * t(0., 0., 0.07) * M4::s(0.3, 0.78, 0.04),
                    [1.; 3],
                );
            }
            // The lantern: a brass ledge, the lamp room lit all round, a cone in the paint, a ball.
            b.cyl(
                t(tx, tt + 0.08, tz) * M4::s(r * 2. + 0.35, 0.16, r * 2. + 0.35),
                BRASS,
                10,
                1.,
            );
            g.cyl(t(tx, tt + 0.62, tz) * M4::s(1.8, 0.95, 1.8), [1.; 3], 8, 1.);
            for i in 0..4 {
                let a = (i as f32 + 0.5) / 4. * TAU;
                let q = v3(tx + a.sin() * 1.0, tt + 0.1, tz + a.cos() * 1.0);
                b.rod(q, q + v3(0., 1.05, 0.), 0.12, 4, BRASS);
            }
            b.cyl(
                t(tx, tt + 2.25, tz) * M4::s(r * 2. + 0.5, 2.3, r * 2. + 0.5),
                shade(paint, 0.8),
                10,
                0.,
            );
            b.sphere(t(tx, tt + 3.5, tz) * M4::s1(0.35), BRASS, 6, 3);
            // The arcade along the ground floor's front: four piers, arches between, a roof the
            // first gallery stands on.
            let az = fz + 0.85;
            let xs = [-3.3, -1.1, 1.1, 3.3];
            for x in xs {
                b.bbox(t(x, 1.2, az), v3(0.45, 2.4, 0.45), 0.04, 1., RICH[2]);
            }
            for w in xs.windows(2) {
                let (x0, x1) = (w[0] + 0.2, w[1] - 0.2);
                let pts = [
                    v3(x0, 1.7, az),
                    v3(x0 + 0.4, 2.15, az),
                    v3(x1 - 0.4, 2.15, az),
                    v3(x1, 1.7, az),
                ];
                for i in 0..3 {
                    b.rod(pts[i], pts[i + 1], 0.16, 4, BRASS);
                }
            }
            b.cube1(
                t(0., 2.38, fz + 0.45) * M4::s(7.2, 0.14, 0.95),
                shade(STEEL, 0.85),
            );
        }
    }
}
/// What a plain cultists' home has had built on (the owner, 2026-12-08, asked whether homes in
/// play get shapes too: "yes"): modest and hand-built, not grand.
#[derive(Clone, Copy, PartialEq)]
enum Add {
    /// A lean-to against a side, its roof sloping off the house.
    LeanTo,
    /// A tank on legs beside it, piped in.
    Tank,
    /// A stair up the outside, a flight a storey, to the roof.
    Stair,
    /// A chimney up the side, tied on at each storey.
    Chimney,
}
/// The one or two things built onto a plain home, each on its own side. From the seed alone, so a
/// home keeps them as it grows.
fn plain_adds(seed: u32) -> Vec<(Add, f32)> {
    let mut d = Dice::new(seed, 31);
    let all = [Add::LeanTo, Add::Tank, Add::Stair, Add::Chimney];
    let side = d.sign();
    let first = all[d.pick(all.len())];
    let mut v = vec![(first, side)];
    let second = all[d.pick(all.len())];
    if d.chance(0.4) && second != first {
        v.push((second, -side));
    }
    v
}
/// Where storey `k`'s side wall is across (`x`), on side `s`.
fn wall_x(seed: u32, ids: &[u8], k: usize, s: f32) -> f32 {
    let st = storey(seed, ids, k);
    st.dx + s * st.w * 0.5
}
fn plain_mass(b: &mut Builder, seed: u32, ids: &[u8]) {
    let n = ids.len();
    let h = n as f32 * STOREY_H;
    let mut d = Dice::new(seed, 37);
    for (add, s) in plain_adds(seed) {
        match add {
            Add::LeanTo => {
                let (x0, x1, za, zb) = (s * 3.45, s * 6.0, -1.8, 2.4);
                let wall = [shade(PLATE, 0.8), [0.45, 0.35, 0.29], shade(STEEL, 1.1)][d.pick(3)];
                let mid = (x0 + x1) * 0.5;
                b.bbox(
                    t(mid, 0.85, (za + zb) * 0.5),
                    v3(2.55, 1.7, zb - za),
                    0.05,
                    1.,
                    wall,
                );
                hexa(
                    b,
                    [
                        v3(x0, 1.7, za),
                        v3(x1, 1.7, za),
                        v3(x0, 2.45, za),
                        v3(x1, 1.7, za),
                        v3(x0, 1.7, zb),
                        v3(x1, 1.7, zb),
                        v3(x0, 2.45, zb),
                        v3(x1, 1.7, zb),
                    ],
                    wall,
                );
                let (xr, zr0, zr1) = (x1 + s * 0.3, za - 0.25, zb + 0.25);
                hexa(
                    b,
                    [
                        v3(x0, 2.45, zr0),
                        v3(xr, 1.62, zr0),
                        v3(x0, 2.6, zr0),
                        v3(xr, 1.77, zr0),
                        v3(x0, 2.45, zr1),
                        v3(xr, 1.62, zr1),
                        v3(x0, 2.6, zr1),
                        v3(xr, 1.77, zr1),
                    ],
                    RUST,
                );
                b.bbox(t(mid, 0.65, zb + 0.03), v3(0.9, 1.2, 0.1), 0.02, 1., DARK);
                eye(
                    b,
                    t(x1 + s * 0.02, 1.0, 0.3) * M4::ry(s * FRAC_PI_2),
                    0.28,
                    0.12,
                    8,
                    STEEL,
                );
            }
            Add::Tank => {
                let (x, z) = (s * 4.75, -1.2);
                for (lx, lz) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] {
                    b.rod(
                        v3(x + lx, 0., z + lz),
                        v3(x + lx, 1.3, z + lz),
                        0.12,
                        4,
                        DARK,
                    );
                }
                b.cyl(
                    t(x, 2.35, z) * M4::s(2.0, 2.2, 2.0),
                    shade(STEEL, 1.05),
                    10,
                    1.,
                );
                b.cyl(t(x, 2.1, z) * M4::s(2.08, 0.3, 2.08), RUST, 10, 1.);
                b.cyl(
                    t(x, 3.75, z) * M4::s(2.1, 0.6, 2.1),
                    shade(STEEL, 0.8),
                    10,
                    0.,
                );
                b.rod(
                    v3(x - s * 0.95, 1.6, z),
                    v3(s * 3.45, 1.6, z),
                    0.22,
                    6,
                    DARK,
                );
                for e in [-0.25, 0.25] {
                    b.rod(
                        v3(x + e, 0., z + 1.05),
                        v3(x + e, 3.5, z + 1.05),
                        0.06,
                        3,
                        DARK,
                    );
                }
                for y in [0.8, 1.6, 2.4, 3.2] {
                    b.cube1(t(x, y, z + 1.05) * M4::s(0.5, 0.06, 0.06), DARK);
                }
            }
            Add::Stair => {
                let (x, rail) = (s * 5.0, shade(STEEL, 0.75));
                for k in 1..=n {
                    let (ya, yb) = ((k - 1) as f32 * STOREY_H, k as f32 * STOREY_H);
                    let (za, zb) = if k % 2 == 1 { (2.1, -1.3) } else { (-1.3, 2.1) };
                    let m = 6;
                    for i in 0..m {
                        let f = (i as f32 + 0.5) / m as f32;
                        let y = ya + (yb - ya) * (i + 1) as f32 / m as f32 - 0.08;
                        b.cube1(t(x, y, za + (zb - za) * f) * M4::s(1.1, 0.12, 0.6), DARK);
                    }
                    let o = s * 0.6;
                    b.rod(v3(x + o, ya, za), v3(x + o, yb, zb), 0.12, 4, rail);
                    b.rod(
                        v3(x + o, ya + 0.9, za),
                        v3(x + o, yb + 0.9, zb),
                        0.07,
                        4,
                        rail,
                    );
                    // The landing, across to the wall, a post under it, a door in the wall.
                    let wx = if k < n {
                        wall_x(seed, ids, k, s)
                    } else {
                        wall_x(seed, ids, n - 1, s)
                    };
                    let lz = zb + (zb - za).signum() * 0.6;
                    let (lx0, lx1) = (wx, x + o);
                    b.cube1(
                        t((lx0 + lx1) * 0.5, yb - 0.06, lz)
                            * M4::s((lx1 - lx0).abs() + 0.1, 0.12, 1.3),
                        DARK,
                    );
                    b.rod(v3(x + o, 0., lz), v3(x + o, yb, lz), 0.1, 4, rail);
                    if k < n {
                        b.bbox(
                            t(wx + s * 0.04, yb + 0.7, lz),
                            v3(0.1, 1.35, 0.9),
                            0.02,
                            1.,
                            DARK,
                        );
                    }
                }
            }
            Add::Chimney => {
                let (x, z, top) = (s * 3.95, -2.0, h + 1.4);
                let brick = shade(RUST, 1.15);
                b.bbox(t(x, top * 0.5, z), v3(0.9, top, 0.9), 0.05, 1., brick);
                for k in 1..n {
                    let wx = wall_x(seed, ids, k, s);
                    let y = k as f32 * STOREY_H + 1.2;
                    b.cube1(
                        t((wx + x) * 0.5, y, z) * M4::s((x - wx).abs() + 0.2, 0.18, 0.3),
                        DARK,
                    );
                }
                b.cube1(t(x, top + 0.08, z) * M4::s(1.2, 0.16, 1.2), DARK);
                b.cyl(t(x, top + 0.45, z) * M4::s(0.5, 0.6, 0.5), DARK, 6, 0.8);
            }
        }
    }
}
fn plain_mass_far(b: &mut Builder, seed: u32, ids: &[u8]) {
    let n = ids.len();
    let h = n as f32 * STOREY_H;
    for (add, s) in plain_adds(seed) {
        match add {
            Add::LeanTo => b.cube1(t(s * 4.75, 1.05, 0.3) * M4::s(2.6, 2.1, 4.4), RUST),
            Add::Tank => {
                b.cyl(
                    t(s * 4.75, 2.35, -1.2) * M4::s(2.0, 2.2, 2.0),
                    shade(STEEL, 1.05),
                    6,
                    1.,
                );
                b.cyl(
                    t(s * 4.75, 3.75, -1.2) * M4::s(2.1, 0.6, 2.1),
                    shade(STEEL, 0.8),
                    6,
                    0.,
                );
            }
            Add::Stair => b.cube1(t(s * 5.0, h * 0.5, 0.4) * M4::s(1.3, h, 3.6), DARK),
            Add::Chimney => b.cube1(
                t(s * 3.95, (h + 1.4) * 0.5, -2.0) * M4::s(0.9, h + 1.4, 0.9),
                shade(RUST, 1.15),
            ),
        }
    }
}
/// `class_mass` from afar: its big shapes as plain boxes, cones and drums.
fn class_mass_far(b: &mut Builder, seed: u32, ids: &[u8], class: Class, paint: [f32; 3]) {
    let n = ids.len();
    let h = n as f32 * STOREY_H;
    let fz = finish(seed, ids, 0, class).d * 0.5;
    match class {
        Class::Shop | Class::Post => {}
        Class::Plain => plain_mass_far(b, seed, ids),
        Class::Keeper => {
            let side = Dice::new(seed, 21).sign();
            let (x, z, top) = (side * 5.0, -0.6, h + 2.2);
            b.cyl(
                t(x, top * 0.5, z) * M4::s(3.2, top, 3.2),
                shade(DARK, 1.6),
                6,
                1.,
            );
            b.cyl(t(x, top + 0.6, z) * M4::s(3.3, 1.2, 3.3), DARK, 6, 0.);
            let sx = -side * 5.6;
            b.cube1(t(sx, 1.5, 0.2) * M4::s(4.2, 3.0, 5.6), KEEPER[1]);
            b.cube1(t(sx, 3.6, 0.2) * M4::s(4.2, 1.2, 5.6), shade(STEEL, 0.7));
        }
        Class::Priest => {
            let stone = stone();
            b.cube1(t(0., 1.4, fz + 1.2) * M4::s(6.4, 2.8, 2.0), stone);
            let ph = if n >= 4 { 8. } else { (h - 1.5).max(2.) };
            for x in [-1., 1.] {
                b.cube1(t(x * 5.0, ph * 0.5, 0.) * M4::s(1.1, ph, 1.4), stone);
                b.cyl(
                    t(x * 5.0, ph + 0.9, 0.) * M4::s(0.9, 1.8, 0.9),
                    stone,
                    4,
                    0.,
                );
            }
        }
        Class::Overseer => {
            let top = finish(seed, ids, n - 1, class);
            let side = -roof_side(seed);
            let (tx, tz) = (top.dx + side * top.w * 0.5, top.d * 0.5);
            let tt = h + 0.3;
            b.cyl(
                t(tx, (0.3 + tt) * 0.5, tz) * M4::s(2.7, tt - 0.3, 2.7),
                RICH[0],
                6,
                1.,
            );
            b.cyl(
                t(tx, tt + 0.62, tz) * M4::s(1.8, 0.95, 1.8),
                shade(BRASS, 1.2),
                6,
                1.,
            );
            b.cyl(
                t(tx, tt + 2.25, tz) * M4::s(3.2, 2.3, 3.2),
                shade(paint, 0.8),
                6,
                0.,
            );
            b.cube1(t(0., 1.25, fz + 0.65) * M4::s(7.2, 2.5, 0.6), RICH[2]);
        }
    }
}
/// What a rich class keeps on its roof (`at` the roof's middle, `tw` by `td`, `side` the corner
/// picked): the keepers' stacks and crucible, the priests' braziers, the overseers' telescope
/// (its lamp is up its turret, `class_mass`).
fn class_roof(b: &mut Builder, g: &mut Builder, class: Class, at: V3, tw: f32, td: f32, side: f32) {
    let corner = |x: f32, z: f32, k: f32| at + v3(x * (tw * 0.5 - k), 0., z * (td * 0.5 - k));
    match class {
        Class::Plain | Class::Shop | Class::Post => {}
        Class::Keeper => {
            // Two tall stacks at the back, hooped in brass, embers at their mouths.
            for x in [-1., 1.] {
                let p = corner(x, -1., 0.6);
                b.rod(p, p + v3(0., 3.9, 0.), 0.8, 8, shade(DARK, 1.5));
                for y in [1.2, 2.7] {
                    b.rod(p + v3(0., y, 0.), p + v3(0., y + 0.2, 0.), 0.95, 8, BRASS);
                }
                b.rod(p + v3(0., 3.9, 0.), p + v3(0., 4.1, 0.), 1.0, 8, DARK);
                g.cyl(t(p.x, p.y + 4.05, p.z) * M4::s(0.6, 0.05, 0.6), HOT, 8, 1.);
            }
            // The crucible on a front corner, in a cradle, full.
            let p = corner(side, 1., 0.9);
            for z in [-1., 1.] {
                b.bbox(
                    t(p.x, p.y + 0.3, p.z + z * 0.5),
                    v3(1.5, 0.6, 0.15),
                    0.03,
                    1.,
                    DARK,
                );
            }
            b.cyl(
                t(p.x, p.y + 0.95, p.z) * M4::s(1.4, 0.9, 1.4),
                shade(DARK, 1.4),
                8,
                1.2,
            );
            b.rod(
                v3(p.x, p.y + 1.3, p.z + 0.75),
                v3(p.x, p.y + 1.3, p.z + 1.05),
                0.3,
                4,
                shade(DARK, 1.4),
            );
            g.cyl(
                t(p.x, p.y + 1.43, p.z) * M4::s(1.45, 0.04, 1.45),
                HOT,
                8,
                1.,
            );
        }
        Class::Priest => {
            // A brass brazier on each front corner, a flame in it.
            for x in [-1., 1.] {
                let p = corner(x, 1., 0.55);
                b.rod(p, p + v3(0., 1.5, 0.), 0.14, 6, BRASS);
                b.cyl(
                    t(p.x, p.y + 1.6, p.z) * M4::s(0.55, 0.3, 0.55),
                    BRASS,
                    8,
                    1.8,
                );
                g.cyl(
                    t(p.x, p.y + 2.05, p.z) * M4::s(0.8, 0.7, 0.8),
                    [1., 0.85, 0.55],
                    6,
                    0.,
                );
            }
        }
        Class::Overseer => {
            // A brass telescope on a tripod on a front corner, looking out and up.
            let p = corner(side, 1., 0.8);
            for k in 0..3 {
                let a = k as f32 * TAU / 3.;
                b.rod(
                    p + v3(a.sin() * 0.55, 0., a.cos() * 0.55),
                    p + v3(0., 1.3, 0.),
                    0.08,
                    4,
                    DARK,
                );
            }
            let piv = p + v3(0., 1.35, 0.);
            let dir = v3(side * 0.25, 0.35, 1.).norm();
            b.rod(piv - dir * 0.9, piv + dir * 1.6, 0.34, 8, BRASS);
            b.rod(piv + dir * 1.4, piv + dir * 1.9, 0.5, 8, BRASS);
            b.rod(piv - dir * 1.15, piv - dir * 0.9, 0.18, 6, DARK);
        }
    }
}
/// What a rich class wears on its head (`hf` its frame, `hs` its size, `e` its eye's frame, `er`
/// the eye): a keeper's blinkers, a priest's halo, an overseer's spire and monocle.
fn class_head(b: &mut Builder, class: Class, hf: M4, hs: V3, e: M4, er: f32) {
    match class {
        Class::Plain | Class::Shop | Class::Post => {}
        Class::Keeper => {
            // Blinkers either side of its eye, and a visor over it, sooty.
            for x in [-1., 1.] {
                b.bbox(
                    e * t(x * (er + 0.4), 0., 0.3),
                    v3(0.1, er * 2.4, 0.6),
                    0.02,
                    1.,
                    shade(DARK, 1.3),
                );
            }
            b.bbox(
                e * t(0., er + 0.18, 0.4) * M4::rx(0.25),
                v3(er * 2. + 1., 0.1, 0.7),
                0.02,
                1.,
                shade(DARK, 1.3),
            );
        }
        Class::Priest => {
            // A brass halo behind its head, rayed, as its god's would be.
            let r = (hs.x * 0.62).max(1.6);
            let f = hf * t(0., hs.y * 0.5, -hs.z * 0.5 - 0.3);
            rim(b, f, r - 0.28, r, 0.16, 16, BRASS);
            rim(b, f * M4::ry(PI), r - 0.28, r, 0.16, 16, BRASS);
            for k in 0..8 {
                let a = (k as f32 + 0.5) / 8. * TAU;
                let d = v3(a.sin(), a.cos(), 0.);
                if d.y < -0.3 {
                    continue;
                }
                b.rod(f.apply(d * r), f.apply(d * (r + 0.7)), 0.12, 4, BRASS);
            }
        }
        Class::Overseer => {
            // A brass spire on its crown, a ball on top; a monocle on its eye.
            let at = hf.apply(v3(0., hs.y * 0.5, -0.2));
            b.rod(at, at + v3(0., 1.0, 0.), 0.14, 6, BRASS);
            b.sphere(t(at.x, at.y + 1.1, at.z) * M4::s1(0.5), BRASS, 6, 3);
            rim(
                b,
                e * t(0.08, 0.05, 0.3),
                er + 0.12,
                er + 0.26,
                0.08,
                12,
                BRASS,
            );
            b.rod(
                e.apply(v3(er + 0.2, -er * 0.3, 0.33)),
                e.apply(v3(er + 0.5, -er - 0.6, 0.1)),
                0.04,
                3,
                BRASS,
            );
        }
    }
}
/// Past this far (m) a home is drawn plain (`home_far`): its rivets and portholes would be a
/// pixel or two, and a city has dozens of them.
pub const HOME_NEAR: f32 = 110.;
/// A home as seen from afar: the same storeys, legs, roof and head as plain boxes, the windows
/// dark, and its roof clutter as a box, so its outline is still its own.
pub fn home_far(seed: u32, ids: &[u8], paint: [f32; 3], class: Class) -> Builder {
    let n = ids.len();
    let mut b = Builder::default();
    let dark = shade(paint, 0.55);
    let w = HOME_W;
    b.cube1(t(0., 0.45, 0.) * M4::s(w * 0.85, 0.9, w * 0.75), dark);
    for k in 0..n {
        let s = finish(seed, ids, k, class);
        b.cube1(t(s.dx, s.y0 + s.h * 0.5, 0.) * M4::s(s.w, s.h, s.d), s.col);
        if class == Class::Overseer && k % 2 == 1 {
            b.cube1(
                t(s.dx, s.y0 + 0.05, 0.45) * M4::s(s.w + 1.5, 0.18, s.d + 0.9),
                shade(STEEL, 0.85),
            );
        }
        b.cube1(
            t(s.dx, s.y0 + s.h - 0.22, 0.) * M4::s(s.w + 0.16, 0.3, s.d + 0.16),
            paint,
        );
        for (c, r, slit) in windows(&s) {
            let h = if slit { 0.42 } else { r * 2. };
            b.cube1(t(c.x, c.y, c.z) * M4::s(r * 2., h, 0.1), DARK);
        }
        if s.balcony {
            b.cube1(
                t(s.dx, s.y0 + 0.5, s.d * 0.5 + 0.45) * M4::s(s.w * 0.7, 0.9, 0.9),
                shade(STEEL, 0.85),
            );
        }
    }
    let top = storey(seed, ids, n - 1);
    let roof = top.y0 + top.h;
    b.cube1(
        t(top.dx, roof + 0.12, 0.) * M4::s(top.w + 0.5, 0.25, top.d + 0.5),
        shade(STEEL, 0.75),
    );
    if class.works() {
        works_roof(&mut b, class, roof + 0.25, paint);
        return b;
    }
    let mut d = Dice::new(seed, 5);
    let _ = d.chance(0.7);
    let side = d.sign();
    let (hf, hs, er) = home_head(seed, ids);
    let at = v3(top.dx, roof + 0.25, 0.);
    let corner = |x: f32, z: f32, k: f32| at + v3(x * (top.w * 0.5 - k), 0., z * (top.d * 0.5 - k));
    match class {
        Class::Shop | Class::Post => {}
        Class::Plain => b.cube1(
            t(top.dx + side * top.w * 0.3, roof + 1.1, -top.d * 0.3) * M4::s(1.2, 1.7, 1.2),
            shade(STEEL, 0.9),
        ),
        Class::Keeper => {
            for x in [-1., 1.] {
                let p = corner(x, -1., 0.6);
                b.cube1(
                    t(p.x, p.y + 2.05, p.z) * M4::s(0.8, 4.1, 0.8),
                    shade(DARK, 1.5),
                );
            }
            let p = corner(side, 1., 0.9);
            b.cube1(
                t(p.x, p.y + 0.7, p.z) * M4::s(1.5, 1.4, 1.5),
                shade(DARK, 1.4),
            );
        }
        Class::Priest => {
            for x in [-1., 1.] {
                let p = corner(x, 1., 0.55);
                b.cube1(t(p.x, p.y + 0.9, p.z) * M4::s(0.5, 1.8, 0.5), BRASS);
            }
            let r = (hs.x * 0.62).max(1.6);
            disc(
                &mut b,
                hf * t(0., hs.y * 0.5, -hs.z * 0.5 - 0.3),
                r + 0.3,
                -0.08,
                0.08,
                8,
                BRASS,
            );
        }
        Class::Overseer => {
            let p = corner(side, 1., 0.8);
            b.cube1(
                t(p.x, p.y + 1.4, p.z + 0.3) * M4::rx(-0.35) * M4::s(0.4, 0.4, 2.6),
                BRASS,
            );
        }
    }
    class_mass_far(&mut b, seed, ids, class, paint);
    b.cube1(hf * M4::s(hs.x, hs.y, hs.z), paint);
    b.cube1(home_eye(seed, ids) * M4::s(er * 2.6, er * 2.6, 0.2), DARK);
    b
}
/// The lenses of storey `k` of the home with seed `seed` (the windows not boarded over), white,
/// to draw glowing when someone's in.
pub fn home_lit(seed: u32, ids: &[u8], hurt: &[Hurt], k: usize, class: Class) -> Builder {
    let mut b = Builder::default();
    let s = finish(seed, ids, k, class);
    let lens = class.glow();
    let Hurt { holes, dents, .. } = hurt.get(k).copied().unwrap_or_default();
    if holes != 0 {
        // The room's lamp, hanging in the middle: a hole glows like a window.
        b.bbox(
            t(s.dx, s.y0 + s.h - 0.85, 0.),
            v3(0.55, 0.3, 0.55),
            0.06,
            0.7,
            lens,
        );
    }
    for (i, (c, r, slit)) in windows(&s).into_iter().enumerate() {
        if s.boarded == Some(i) || (holes | dents) & (1 << window_panel(&s, c)) != 0 {
            continue;
        }
        if slit {
            b.bbox(
                t(c.x, c.y, c.z + 0.1),
                v3(r * 2. - 0.1, 0.32, 0.06),
                0.01,
                1.,
                lens,
            );
        } else {
            disc(&mut b, t(c.x, c.y, c.z), r, 0.02, 0.08, 8, lens);
        }
    }
    b
}
/// How high a pad's top is over the ground, and its kerb's.
pub const PAD_TOP: f32 = 0.15;
const KERB_TOP: f32 = 0.34;
/// A plot's pad (`print::PAD_W` square, door to +z): a low slab with a kerb round its edge, a gap
/// in the kerb at the front for the door. Pale, to tint with the ground's colour.
pub fn pad() -> Builder {
    let mut b = Builder::default();
    let w = stompy_sim::print::PAD_W;
    let (slab, kerb) = ([0.8; 3], [1.; 3]);
    let deep = 0.6;
    b.bbox(
        t(0., PAD_TOP - deep * 0.5, 0.),
        v3(w, deep, w),
        0.08,
        1.,
        slab,
    );
    let (kw, kh) = (0.4, KERB_TOP + 0.3);
    let ky = KERB_TOP - kh * 0.5;
    let e = w * 0.5 - kw * 0.5;
    // The back, the sides, and the front either side of the way in.
    b.bbox(t(0., ky, -e), v3(w, kh, kw), 0.06, 1., kerb);
    for x in [-e, e] {
        b.bbox(t(x, ky, 0.), v3(kw, kh, w - kw * 2.), 0.06, 1., kerb);
    }
    let gap = 2.4;
    let fw = (w - gap) * 0.5;
    for x in [-1., 1.] {
        b.bbox(
            t(x * (gap * 0.5 + fw * 0.5), ky, e),
            v3(fw, kh, kw),
            0.06,
            1.,
            kerb,
        );
    }
    b
}
/// The temple's pad (the gate to +z): a lower step round it reaching out in front of the gate
/// to the city's edge as a forecourt, kerbed along its back and sides and open at the front, a
/// darker way down its middle from the gate; and an upper step under the temple.
pub fn temple_pad() -> Builder {
    use stompy_sim::print::{SITE_R, TEMPLE_AT, TEMPLE_HD};
    let mut b = Builder::default();
    let (w, d) = (TEMPLE_R * 2., TEMPLE_HD * 2.);
    let deep = 0.8;
    let (lw, front, back) = (w + 3., SITE_R - TEMPLE_AT - 0.5, d * 0.5 + 1.5);
    let lz = (front - back) * 0.5;
    b.bbox(
        t(0., PAD_TOP - deep * 0.5, lz),
        v3(lw, deep, front + back),
        0.08,
        1.,
        [0.8; 3],
    );
    let (kw, kh) = (0.45, KERB_TOP + 0.3);
    let ky = KERB_TOP - kh * 0.5;
    let ex = lw * 0.5 - kw * 0.5;
    b.bbox(
        t(0., ky, -back + kw * 0.5),
        v3(lw, kh, kw),
        0.06,
        1.,
        [1.; 3],
    );
    for x in [-ex, ex] {
        b.bbox(
            t(x, ky, lz),
            v3(kw, kh, front + back - kw),
            0.06,
            1.,
            [1.; 3],
        );
    }
    // The way out from the gate: darker plates.
    let from = d * 0.5 + 0.6;
    let n = ((front - from) / 3.).floor() as usize;
    for k in 0..n {
        let z = from + 1.5 + k as f32 * 3.;
        b.bbox(
            t(0., PAD_TOP + 0.03, z),
            v3(GATE_X * 2. - 1., 0.1, 2.7),
            0.03,
            1.,
            [0.62; 3],
        );
    }
    // The upper step, under the temple.
    let up = 0.5;
    b.bbox(
        t(0., PAD_TOP + up - deep * 0.5, 0.),
        v3(w + 1., deep, d + 1.),
        0.1,
        1.,
        [0.9; 3],
    );
    b
}
/// A stake with a little flag, and pegs at the plot's corners with a line between them: a plot
/// waiting for its first storey.
pub fn stake(paint: [f32; 3]) -> Builder {
    let mut b = Builder::default();
    let wood = [0.5, 0.42, 0.3];
    b.rod(v3(0., 0., 0.), v3(0., 2.4, 0.), 0.15, 4, wood);
    b.bbox(t(0.45, 2.1, 0.), v3(0.8, 0.5, 0.06), 0.02, 1., paint);
    let (x, z) = (HOME_W * 0.45, HOME_W * 0.42);
    let c = [v3(-x, 0., -z), v3(x, 0., -z), v3(x, 0., z), v3(-x, 0., z)];
    for i in 0..4 {
        b.rod(
            c[i] - v3(0., 0.3, 0.),
            c[i] + v3(0., 0.6, 0.),
            0.12,
            4,
            wood,
        );
        b.cube1(t(c[i].x, 0.62, c[i].z) * M4::s1(0.18), paint);
        let j = (i + 1) % 4;
        b.rod(
            c[i] + v3(0., 0.4, 0.),
            c[j] + v3(0., 0.4, 0.),
            0.03,
            3,
            shade(paint, 0.8),
        );
    }
    b
}
/// A flame's tongue: a cone.
pub fn flame() -> Builder {
    let mut b = Builder::default();
    b.cyl(t(0., 0.5, 0.), [1., 1., 1.], 5, 0.);
    b
}
/// One home's meshes, built the first time it's drawn with so many storeys (`home`,
/// `home_far`, and each storey's lit lenses, `home_lit`).
/// A home's meshes: near, far, each storey's lit windows (while it's printing), and all of them
/// at once (one draw when it's standing).
pub struct HomeMeshes {
    pub near: Mesh,
    pub far: Mesh,
    pub lit: Vec<Mesh>,
    pub lit_all: Mesh,
}
impl HomeMeshes {
    pub fn free(self, gl: &Gl) {
        let HomeMeshes {
            near,
            far,
            lit,
            lit_all,
        } = self;
        for m in [near, far, lit_all].into_iter().chain(lit) {
            gl.free(m);
        }
    }
}
pub fn home_meshes(
    gl: &Gl,
    seed: u32,
    ids: &[u8],
    hurt: &[Hurt],
    paint: [f32; 3],
    class: Class,
) -> HomeMeshes {
    let n = ids.len();
    let (mut near, glow) = home_parts(seed, ids, hurt, paint, class);
    let mut all = glow;
    for k in 0..n {
        all.d
            .extend_from_slice(&home_lit(seed, ids, hurt, k, class).d);
    }
    HomeMeshes {
        near: near.upload(gl),
        far: home_far(seed, ids, paint, class).upload(gl),
        lit: (0..n)
            .map(|k| home_lit(seed, ids, hurt, k, class).upload(gl))
            .collect(),
        lit_all: all.upload(gl),
    }
}
/// A cannon on its own, lying along z, its middle at 0: what goes in a demigod's body.
fn cannon() -> Builder {
    let mut b = Builder::default();
    b.bbox(t(0., 0., -1.), v3(1.5, 1.3, 1.9), 0.12, 1., BRASS);
    b.rod(v3(0., 0., -0.2), v3(0., 0., 2.4), 0.8, 10, STEEL);
    b.rod(v3(0., 0., 2.0), v3(0., 0., 2.6), 1.05, 10, DARK);
    b.rod(v3(0., 0., 0.5), v3(0., 0., 0.8), 0.95, 10, DARK);
    b.rod(v3(0.95, 0., -1.), v3(-0.95, 0., -1.), 0.8, 8, DARK);
    b
}
/// A rack of missiles, six tubes facing +z.
fn rack() -> Builder {
    let mut b = Builder::default();
    b.bbox(
        t(0., 0., 0.),
        v3(2.4, 1.7, 2.6),
        0.12,
        1.,
        shade(PLATE, 1.2),
    );
    for x in [-0.72, 0., 0.72] {
        for y in [-0.38, 0.38] {
            disc(&mut b, t(x, y, 1.3), 0.29, 0., 0.06, 8, DARK);
            b.cyl(
                t(x, y, 1.32) * M4::rx(FRAC_PI_2) * M4::s(0.34, 0.5, 0.34),
                [0.8, 0.25, 0.15],
                6,
                0.2,
            );
        }
    }
    b
}
pub fn build(gl: &Gl) -> CityMeshes {
    use stompy_sim::city::MAST_H;
    use stompy_sim::print::SHOULDER_DOWN;
    let p = [0, 1].map(|t| crate::look::paint(t as u8));
    let mut pipe = Builder::default();
    pipe.cyl(M4::ID, [0.36, 0.3, 0.26], 8, 1.);
    let mut flange = Builder::default();
    flange.cyl(M4::ID, [1., 1., 1.], 8, 1.);
    let per = |f: &dyn Fn([f32; 3]) -> Builder| p.map(|c| f(c).upload(gl));
    CityMeshes {
        furnace: per(&furnace),
        column: per(&|c| column(c, MAST_H, MAST_H - SHOULDER_DOWN)),
        head: per(&head),
        upper: per(&|c| bone(L1, c, true)),
        lower: per(&|c| bone(L2, c, false)),
        nozzle: per(&nozzle),
        temple: per(&temple),
        temple_glow: temple_glow().upload(gl),
        mouth: mouth().upload(gl),
        flame: flame().upload(gl),
        stake: per(&stake),
        pipe: pipe.upload(gl),
        flange: flange.upload(gl),
        pad: pad().upload(gl),
        temple_pad: temple_pad().upload(gl),
        cannon: cannon().upload(gl),
        rack: rack().upload(gl),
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
            surgeon < 18000,
            "the furnace and surgeon: {surgeon} triangles"
        );
        assert!(temple(p).tris() < 9000, "the temple: {}", temple(p).tris());
        // Dozens of homes a city, each its own: detailed near, plain past `HOME_NEAR`.
        for seed in (0..40).map(|k| home_seed(k % 3, k % 3, k, k % 2)) {
            let (near, far) = (
                home(seed, &WHOLE[..3], p, Class::Plain).tris(),
                home_far(seed, &WHOLE[..3], p, Class::Plain).tris(),
            );
            assert!(near < 4200, "a home: {near}");
            assert!(far < 320, "a far home: {far}");
            for class in [Class::Keeper, Class::Priest, Class::Overseer] {
                let (rich, far) = (
                    home(seed, &WHOLE[..3], p, class).tris(),
                    home_far(seed, &WHOLE[..3], p, class).tris(),
                );
                assert!(rich < 5000, "a {class:?} home, near: {rich}");
                assert!(far < 360, "a {class:?} home, far: {far}");
            }
            let tall = home(seed, &WHOLE[..10], p, Class::Overseer).tris();
            assert!(tall < 13000, "a tower: {tall}");
        }
    }
    #[test]
    fn a_hurt_home_stays_in_budget() {
        // Every storey shot up: its frame, its plates, its room, the tears.
        let p = crate::look::paint(0);
        let hurt = [Hurt {
            holes: 0b0000_0101_0010_0010,
            dents: 0b0000_0010_0100_0101,
            ..Default::default()
        }; 3];
        for seed in (0..20).map(|k| home_seed(0, k % 3, k, 0)) {
            let whole = home(seed, &WHOLE[..3], p, Class::Plain).tris();
            let shot = home_parts(seed, &WHOLE[..3], &hurt, p, Class::Plain)
                .0
                .tris();
            assert!(shot > whole, "a hurt home shows it");
            assert!(shot < 7000, "a hurt home: {shot} (whole, {whole})");
        }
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
