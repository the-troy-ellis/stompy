//! Detailed models, chassis by chassis, built on the same joints as `mesh.rs`'s boxes: every
//! pivot, the legs' lengths and the gun's muzzle stay where the sim expects them. Every face is
//! still one colour; detail comes from bevels, round joints, pistons, plates and vents.
//! `level` 1 is about 1,500 triangles a mech, 2 about 4,000 (`docs/specs/02-look.md`).
//!
//! A file each: the demigods (`mechs.rs`), the digger (`digger.rs`), the tiny robots
//! (`robots.rs`); the colours and little helpers they share are here.
use crate::mesh::Builder;
use stompy_sim::data::*;
use stompy_sim::math::*;

const GLASS: [f32; 3] = [0.08, 0.1, 0.13];
/// BIG TROUBLE's patches: bare metal, and an old rusty plate.
const STEEL_BARE: [f32; 3] = [0.52, 0.53, 0.55];
const RUST: [f32; 3] = [0.42, 0.26, 0.17];
const TUBE: [f32; 3] = [0.06, 0.06, 0.07];
const STEEL: [f32; 3] = [0.3, 0.31, 0.34];

fn t(x: f32, y: f32, z: f32) -> M4 {
    M4::t(x, y, z)
}
fn mulc(c: [f32; 3], k: f32) -> [f32; 3] {
    [c[0] * k, c[1] * k, c[2] * k]
}
/// A joint across x: a drum with a cap on each end.
pub(crate) fn drum(
    b: &mut Builder,
    at: V3,
    d: f32,
    len: f32,
    n: usize,
    col: [f32; 3],
    cap: [f32; 3],
) {
    let x = v3(len * 0.5, 0., 0.);
    b.rod(at - x, at + x, d, n, col);
    for s in [1., -1.] {
        let e = at + x * s;
        b.rod(e, e + x * (0.12 * s), d * 0.6, n, cap);
    }
}
/// Slats across a vent: `k` thin bars in a frame.
pub(crate) fn vent(b: &mut Builder, m: M4, w: f32, h: f32, k: usize, col: [f32; 3]) {
    b.bbox(m, v3(w, h, 0.08), 0.03, 1., mulc(col, 0.6));
    for i in 0..k {
        let y = -h * 0.5 + h * (i as f32 + 0.5) / k as f32;
        b.bbox(
            m * t(0., y, 0.07) * M4::rx(-0.5),
            v3(w * 0.92, h / k as f32 * 0.55, 0.06),
            0.01,
            1.,
            col,
        );
    }
}

mod digger;
mod mechs;
mod oride;
mod robots;
pub use digger::*;
pub use mechs::*;
pub use oride::oride;
pub use robots::*;
