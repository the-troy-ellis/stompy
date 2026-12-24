//! A home's shape, as the sim knows it (docs/specs/17-breaking-buildings.md, "The sim knows a
//! home's shape"): its seed, and a box for each storey. The look (`game/citygfx.rs`) takes each
//! storey's size from here, so the box a foot or a shot meets is the storey you see.
//!
//! A home remembers which of its storeys still stand (`print::Floor`): each storey keeps its own
//! number, and its looks and size come from that, so a storey that drops onto what's left looks
//! as it did. Where it stands in the stack (its place, from the ground up) says only how high it
//! is.
use crate::math::*;
use crate::print::{Building, HOME_W, STOREY_H};

/// A small seeded dice for a home's parts: the same numbers every time, and none taken from the
/// game's dice.
#[derive(Clone, Copy, Debug)]
pub struct Dice(u32);
impl Dice {
    pub fn new(seed: u32, salt: u32) -> Dice {
        let mut d = Dice((seed ^ salt.wrapping_mul(0x9E37_79B9)) | 1);
        for _ in 0..3 {
            d.next();
        }
        d
    }
    pub fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }
    pub fn pick(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.next() < p
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
    pub fn sign(&mut self) -> f32 {
        if self.chance(0.5) {
            1.
        } else {
            -1.
        }
    }
}

/// A home's seed: its city and its plot.
pub fn home_seed(city: usize, ring: usize, gap: usize, slot: usize) -> u32 {
    let mut h = 0x9E37_79B9u32 ^ (city as u32 + 1).wrapping_mul(0x85EB_CA6B);
    for v in [ring, gap, slot] {
        h = (h ^ (v as u32 + 7)).wrapping_mul(0x27D4_EB2D);
        h ^= h >> 15;
    }
    h | 1
}

/// A storey's box in its home's frame: x across, y up from the home's foot, z out of its door.
/// Its width, height and depth, its floor, and how far across it sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storey {
    pub w: f32,
    pub h: f32,
    pub d: f32,
    pub y0: f32,
    pub dx: f32,
}
/// Storey number `id`, at place `at` in its stack (0 on the ground: it stands on the home's legs,
/// 0.8 up). The higher a storey's number, the narrower it is, each a little off true.
pub fn storey(seed: u32, id: usize, at: usize) -> Storey {
    let mut d = Dice::new(seed, 100 + id as u32);
    let narrow = if id == 0 {
        1.
    } else {
        (0.93 - 0.022 * (id - 1) as f32 - 0.03 * (id / 4) as f32).max(0.66) + d.range(-0.03, 0.03)
    };
    // The look's next throws (its door and its windows, `citygfx::storey`), so its offset comes
    // off the same dice it always has.
    let dx = if id == 0 {
        0.
    } else {
        if d.pick(5) == 2 {
            d.sign();
        }
        d.range(-0.3, 0.3)
    };
    let (h, y0) = if at == 0 {
        (STOREY_H - 0.8, 0.8)
    } else {
        (STOREY_H, at as f32 * STOREY_H)
    };
    Storey {
        w: HOME_W * narrow,
        h,
        d: HOME_W * if id == 0 { 0.9 } else { narrow * 0.92 },
        y0,
        dx,
    }
}
/// A storey's walls are twelve panels, three a side (docs/specs/17-breaking-buildings.md, "Plate
/// and frame"): panel `side * 3 + i`, the sides the door's (+z), the right (+x), the back (-z)
/// and the left (-x), and `i` counted from -x or -z.
pub const PANELS: usize = 12;
/// Panel `p` of storey `s`: its middle on the wall's face (halfway up), the way out of the wall,
/// and its width.
pub fn panel(s: &Storey, p: usize) -> (V3, V3, f32) {
    let (side, i) = (p / 3, (p % 3) as f32 - 1.);
    let y = s.y0 + s.h * 0.5;
    match side {
        0 => (
            v3(s.dx + i * s.w / 3., y, s.d * 0.5),
            v3(0., 0., 1.),
            s.w / 3.,
        ),
        1 => (
            v3(s.dx + s.w * 0.5, y, i * s.d / 3.),
            v3(1., 0., 0.),
            s.d / 3.,
        ),
        2 => (
            v3(s.dx + i * s.w / 3., y, -s.d * 0.5),
            v3(0., 0., -1.),
            s.w / 3.,
        ),
        _ => (
            v3(s.dx - s.w * 0.5, y, i * s.d / 3.),
            v3(-1., 0., 0.),
            s.d / 3.,
        ),
    }
}
/// The panel of storey `s` nearest point `l` (in the home's frame).
pub fn panel_at(s: &Storey, l: V3) -> usize {
    (0..PANELS)
        .min_by(|&a, &b| {
            let d = |p| {
                let (c, _, _) = panel(s, p);
                hypot2(l.x - c.x, l.z - c.z)
            };
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(0)
}

/// Where `l` is on panel `p` of storey `s`, to an eighth of it each way, in a byte (never 0); and
/// back: across and up from its middle, as shares of its width and height.
pub fn mark(s: &Storey, p: usize, l: V3) -> u8 {
    let (c, out, w) = panel(s, p);
    let to = l - c;
    let x = (to.x * out.z - to.z * out.x) / w;
    let cell = |u: f32| (((u + 0.5) * 8.).floor().clamp(0., 7.)) as u8;
    1 + cell(x) * 8 + cell(to.y / s.h)
}
pub fn marked(m: u8) -> Option<(f32, f32)> {
    let m = m.checked_sub(1)?;
    let at = |i: u8| (i as f32 + 0.5) / 8. - 0.5;
    Some((at(m / 8), at(m % 8)))
}

/// The storeys a home has had in order, numbered from the ground: what an unbroken home of `n`
/// storeys stands on.
pub const WHOLE: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// A point `p` in building `bd`'s frame (x across, y up from its foot, z out of its door).
pub fn local(bd: &Building, p: V3) -> V3 {
    let q = p - bd.pos;
    let (s, c) = (bd.yaw.sin(), bd.yaw.cos());
    v3(q.x * c - q.z * s, q.y, q.x * s + q.z * c)
}
/// A direction in a frame turned `yaw`, from the world's.
pub fn turned(d: V3, yaw: f32) -> V3 {
    let (s, c) = (yaw.sin(), yaw.cos());
    v3(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
}
/// A direction in building `bd`'s frame, from the world's.
pub fn local_dir(bd: &Building, d: V3) -> V3 {
    turned(d, bd.yaw)
}

/// The temple's shape (docs/specs/08-buildings.md), in its frame, its gate to +z: the sanctum's
/// tiers from the bottom (width, height, depth and the middle's z); the court's walls (their
/// inner faces, height, and from where to where they run); the gate's pylons (their inner faces,
/// height and middle). The look is built on these (`game/citygfx.rs`).
pub const SANCTUM: [(f32, f32, f32, f32); 3] = [
    (20., 8., 11., -8.5),
    (15., 5., 8.5, -9.),
    (10., 3.5, 6., -9.5),
];
pub const COURT_X: f32 = 11.6;
pub const COURT_H: f32 = 9.;
pub const COURT_Z: (f32, f32) = (-3., 11.);
pub const GATE_X: f32 = 8.5;
pub const GATE_H: f32 = 16.;
pub const GATE_Z: f32 = 12.5;
/// What of the temple stops a shot: boxes, each its middle and its size.
pub fn temple_boxes() -> [(V3, V3); 7] {
    let mut out = [(V3::ZERO, V3::ZERO); 7];
    let mut y = 0.;
    for (k, (w, h, d, z)) in SANCTUM.into_iter().enumerate() {
        out[k] = (v3(0., y + h / 2., z), v3(w, h, d));
        y += h;
    }
    let edge = crate::print::TEMPLE_R;
    for (k, side) in [-1f32, 1.].into_iter().enumerate() {
        let (x, w) = ((COURT_X + edge) / 2., edge - COURT_X);
        let (z, d) = ((COURT_Z.0 + COURT_Z.1) / 2., COURT_Z.1 - COURT_Z.0);
        out[3 + k] = (v3(side * x, COURT_H / 2., z), v3(w, COURT_H, d));
        let (x, w) = ((GATE_X + edge) / 2., edge - GATE_X);
        out[5 + k] = (v3(side * x, GATE_H / 2., GATE_Z), v3(w, GATE_H, 3.));
    }
    out
}

/// A direction in building `bd`'s frame back in the world's.
pub fn world_dir(bd: &Building, l: V3) -> V3 {
    let (s, c) = (bd.yaw.sin(), bd.yaw.cos());
    v3(l.x * c + l.z * s, l.y, -l.x * s + l.z * c)
}
/// A point in building `bd`'s frame back in the world.
pub fn world(bd: &Building, l: V3) -> V3 {
    bd.pos + world_dir(bd, l)
}

/// A circle (`r` round `p`, on the ground) against a box `hw` by `hd` across in a frame turned
/// `yaw` round `at`: how deep it's in, and which way is out (in the world), if it touches.
pub fn circle_box(p: V3, r: f32, at: V3, yaw: f32, hw: f32, hd: f32) -> Option<(f32, V3)> {
    let (s, c) = (yaw.sin(), yaw.cos());
    let (qx, qz) = (p.x - at.x, p.z - at.z);
    let (lx, lz) = (qx * c - qz * s, qx * s + qz * c);
    let (cx, cz) = (lx.clamp(-hw, hw), lz.clamp(-hd, hd));
    let (ox, oz) = (lx - cx, lz - cz);
    let d = hypot2(ox, oz);
    let (depth, nx, nz) = if d > 1e-4 {
        (r - d, ox / d, oz / d)
    } else {
        // The middle inside the box: out the nearest side.
        let (ex, ez) = (hw - lx.abs(), hd - lz.abs());
        if ex < ez {
            (r + ex, if lx < 0. { -1. } else { 1. }, 0.)
        } else {
            (r + ez, 0., if lz < 0. { -1. } else { 1. })
        }
    };
    if depth <= 0. {
        return None;
    }
    Some((depth, v3(nx * c + nz * s, 0., -nx * s + nz * c)))
}
