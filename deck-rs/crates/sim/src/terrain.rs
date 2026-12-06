//! The ground: a grid of 24 m cells with value-noise heights and a flat
//! landing zone round the start. `height` samples the same triangle split as
//! the mesh, so mechs stand exactly on what is drawn (an invariant).
//!
//! With a grid (`with_grid`, docs/specs/09-ground.md) the height map is only where the ground
//! starts: the grid answers every question about it from then on, and can be dug.
use crate::data::Biome;
use crate::ground::{Grid, Mat};
use crate::math::*;

pub const CELL: f32 = 24.;
pub const EDGE: f32 = 90.;
pub const NX: usize = 96;
pub const NZ: usize = 96;

#[derive(Clone, Debug)]
pub struct Terrain {
    pub nx: usize,
    pub nz: usize,
    /// Half sizes, and how far out anyone can walk.
    pub hx: f32,
    pub hz: f32,
    pub bx: f32,
    pub bz: f32,
    pub hs: Vec<f32>,
    pub seed: u32,
    /// The diggable ground, when the game plays on it.
    pub grid: Option<Box<Grid>>,
}
fn hashf(i: i32, j: i32, seed: u32) -> f32 {
    let s = (i as f32 * 127.1 + j as f32 * 311.7 + seed as f32 * 74.7).sin() * 43758.547;
    s - s.floor()
}
fn vn(x: f32, z: f32, seed: u32) -> f32 {
    let (fi, fj) = (x.floor(), z.floor());
    let (i, j, fx, fz) = (fi as i32, fj as i32, x - fi, z - fj);
    let (u, w) = (fx * fx * (3. - 2. * fx), fz * fz * (3. - 2. * fz));
    lerp(
        lerp(hashf(i, j, seed), hashf(i + 1, j, seed), u),
        lerp(hashf(i, j + 1, seed), hashf(i + 1, j + 1, seed), u),
        w,
    )
}
impl Terrain {
    pub fn new(seed: u32, flat: bool) -> Terrain {
        let (hx, hz) = (NX as f32 * CELL / 2., NZ as f32 * CELL / 2.);
        let mut t = Terrain {
            nx: NX,
            nz: NZ,
            hx,
            hz,
            bx: hx - EDGE,
            bz: hz - EDGE,
            hs: vec![0.; (NX + 1) * (NZ + 1)],
            seed,
            grid: None,
        };
        if !flat {
            for j in 0..=NZ {
                for i in 0..=NX {
                    let (x, z) = (-hx + i as f32 * CELL, -hz + j as f32 * CELL);
                    let f = vn(x / 380. + 40., z / 380. + 40., seed) * 0.6
                        + vn(x / 140., z / 140., seed) * 0.3
                        + vn(x / 55., z / 55., seed) * 0.1;
                    let h = (f - 0.36).max(0.) * 230. * clamp((hypot2(x, z) - 70.) / 200., 0., 1.);
                    t.hs[j * (NX + 1) + i] = h;
                }
            }
        }
        t
    }
    #[inline]
    pub fn at(&self, i: usize, j: usize) -> f32 {
        self.hs[j * (self.nx + 1) + i]
    }
    pub fn set(&mut self, i: usize, j: usize, h: f32) {
        let w = self.nx + 1;
        self.hs[j * w + i] = h;
    }
    /// The diggable ground made from this height map (`cell` metres a corner over the whole map:
    /// 4, or 2 for the fine ground), in the place's layers, to play on.
    pub fn with_grid(mut self, cell: f32, place: Biome) -> Terrain {
        let g = Grid::from_terrain(&self, cell, self.hx * 2., 24.).in_place(place);
        self.grid = Some(Box::new(g));
        self
    }
    /// One step of loose ground settling after digs (`Grid::settle`).
    pub fn settle(&mut self) -> Vec<crate::ground::Settled> {
        self.grid.as_mut().map_or(vec![], |g| g.settle())
    }
    /// A ball of radius `r` at `p` against the ground: how far to push it out and the ground's
    /// normal, if it's in (`Grid::contact`; on the old height map, against the top only).
    pub fn contact(&self, p: V3, r: f32) -> Option<(V3, V3)> {
        if let Some(g) = &self.grid {
            return g.contact(p, r);
        }
        let h = self.height(p.x, p.z);
        if p.y - r >= h {
            return None;
        }
        let k = |x: f32, z: f32| self.height(x, z);
        let n = v3(
            k(p.x - 1., p.z) - k(p.x + 1., p.z),
            2.,
            k(p.x, p.z - 1.) - k(p.x, p.z + 1.),
        )
        .norm();
        Some((v3(0., h + r - p.y, 0.), n))
    }
    /// The ground as one smooth field round `p`: how far from the surface (+ in the air) and its
    /// normal (`Grid::field`; off the diggable ground, from the height map, measured straight
    /// up and corrected by the slope).
    pub fn field(&self, p: V3) -> (f32, V3) {
        if let Some(g) = &self.grid {
            return g.field(p);
        }
        let h = self.height(p.x, p.z);
        let k = |x: f32, z: f32| self.height(x, z);
        let n = v3(
            k(p.x - 1., p.z) - k(p.x + 1., p.z),
            2.,
            k(p.x, p.z - 1.) - k(p.x, p.z + 1.),
        )
        .norm();
        ((p.y - h) * n.y, n)
    }
    /// A ball of radius `r` at `c` and the ground nearest it (docs/specs/11-digger-engine.md): the
    /// gap between them (metres, - into the ground) and the ground's normal there, if the ground
    /// is within `reach` of the ball. The nearest point of the ball's surface is found coarsely
    /// (26 ways round it), then followed to where the field's normal points straight back at the
    /// middle: the closest point, its normal smooth however the ball moves over the ground.
    pub fn nearest(&self, c: V3, r: f32, reach: f32) -> Option<(f32, V3)> {
        // The way round the ball whose point is deepest in (or nearest) the ground.
        let mut best: Option<(f32, V3)> = None;
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if (x, y, z) == (0, 0, 0) {
                        continue;
                    }
                    let u = v3(x as f32, y as f32, z as f32).norm();
                    let d = self.field(c + u * r).0;
                    if best.is_none_or(|b| d < b.0) {
                        best = Some((d, u));
                    }
                }
            }
        }
        let (d0, mut u) = best?;
        if d0 > reach + 1. {
            return None;
        }
        // Followed round to the closest point: where the normal points back at the middle.
        let mut out = self.field(c + u * r);
        for _ in 0..5 {
            let next = out.1 * -1.;
            if (next - u).len() < 1e-3 {
                break;
            }
            u = (u + next).norm(); // half way each time: it settles rather than flips
            out = self.field(c + u * r);
        }
        (out.0 < reach).then_some(out)
    }
    /// Whether `p` is in solid ground.
    pub fn solid(&self, p: V3) -> bool {
        match &self.grid {
            Some(g) => g.solid(p),
            None => p.y < self.height(p.x, p.z),
        }
    }
    /// Where the surface was before any digging (the height map's own off the diggable ground).
    pub fn undug(&self, x: f32, z: f32) -> f32 {
        match &self.grid {
            Some(g) => g.undug(x, z),
            None => self.height(x, z),
        }
    }
    /// What the ground is made of at `p` (Air off the diggable ground, or where nothing is solid).
    pub fn material(&self, p: V3) -> Mat {
        self.grid.as_ref().map_or(Mat::Air, |g| g.material_near(p))
    }
    /// Lays `mat` flat at height `h` where `on(x, z)`, between `lo` and `hi` (`Grid::pave`), if
    /// the ground can be dug. Returns the columns laid.
    pub fn pave(
        &mut self,
        lo: (f32, f32),
        hi: (f32, f32),
        h: f32,
        mat: Mat,
        on: impl Fn(f32, f32) -> bool,
    ) -> usize {
        self.grid.as_mut().map_or(0, |g| g.pave(lo, hi, h, mat, on))
    }
    /// Digs out everything within `r` of the segment from `a` to `b`, if the ground can be dug,
    /// and lets what that cut free fall. Returns the corners changed and the pieces that fell.
    pub fn dig(&mut self, a: V3, b: V3, r: f32) -> (usize, Vec<(V3, f32)>) {
        let Some(g) = &mut self.grid else {
            return (0, vec![]);
        };
        let n = g.carve(a, b, r);
        if n == 0 {
            return (0, vec![]);
        }
        let (lo, hi) = (
            v3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)) - v3(r, r, r),
            v3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)) + v3(r, r, r),
        );
        (n, g.drop_islands(lo, hi))
    }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        if let Some(g) = &self.grid {
            return g.height(x, z);
        }
        let gx = clamp((x + self.hx) / CELL, 0., self.nx as f32 - 1e-4);
        let gz = clamp((z + self.hz) / CELL, 0., self.nz as f32 - 1e-4);
        let (i, j) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - j as f32);
        let (h00, h10, h01, h11) = (
            self.at(i, j),
            self.at(i + 1, j),
            self.at(i, j + 1),
            self.at(i + 1, j + 1),
        );
        if fx + fz < 1. {
            h00 + (h10 - h00) * fx + (h01 - h00) * fz
        } else {
            h11 + (h01 - h11) * (1. - fx) + (h10 - h11) * (1. - fz)
        }
    }
    /// Where a ray first meets the ground: the distance along it. Marches, then bisects.
    pub fn ray(&self, o: V3, d: V3, max_t: f32) -> Option<f32> {
        if let Some(g) = &self.grid {
            return g.ray(o, d, max_t);
        }
        if !(max_t > 0.) || !o.is_finite() || !d.is_finite() {
            return None;
        }
        if o.y < self.height(o.x, o.z) {
            return Some(0.);
        }
        let (step, mut prev, mut s) = (6., 0., 6.);
        loop {
            let tt = if s < max_t { s } else { max_t };
            let p = o + d * tt;
            if p.y < self.height(p.x, p.z) {
                let (mut lo, mut hi) = (prev, tt);
                for _ in 0..8 {
                    let mid = (lo + hi) / 2.;
                    let q = o + d * mid;
                    if q.y < self.height(q.x, q.z) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Some(hi);
            }
            if tt >= max_t || (p.y > 400. && d.y > 0.) {
                return None;
            }
            prev = tt;
            s += step;
        }
    }
}
