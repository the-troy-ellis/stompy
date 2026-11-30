//! The diggable ground (docs/specs/09-ground.md), part 1: standing alone, to be measured before
//! anything is built on it. Not yet the ground the game plays on (`terrain.rs` still is).
//!
//! A grid of corners `cell` metres apart, each with a density (above zero is solid, the surface
//! is where it crosses zero, in 1/64ths of a cell) and a material. Stored in chunks of `CH`
//! corners a side: a chunk wholly solid or wholly empty is only a flag, its materials worked out
//! from where it is when needed, so memory follows what has been dug and what the surface
//! crosses. Bites carve spheres and capsules; a ray steps through the cells; the top of each
//! column is kept for feet. Deterministic, no dependencies.
use crate::math::*;
use crate::terrain::Terrain;

/// Corners a chunk side.
pub const CH: usize = 16;
const CH3: usize = CH * CH * CH;
/// Density units a cell: a corner one cell inside the surface is +64.
const UNIT: f32 = 64.;
/// How far under the surface bedrock begins (the owner: start with 60 m).
pub const DIG_DEPTH: f32 = 60.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mat {
    Air = 0,
    Sand = 1,
    Earth = 2,
    Rock = 3,
    Ore = 4,
    Bedrock = 5,
    Paving = 6,
}
impl Mat {
    pub fn from_u8(v: u8) -> Mat {
        match v {
            1 => Mat::Sand,
            2 => Mat::Earth,
            3 => Mat::Rock,
            4 => Mat::Ore,
            5 => Mat::Bedrock,
            6 => Mat::Paving,
            _ => Mat::Air,
        }
    }
}

/// A chunk's corners: densities, and materials laid down over the natural layers (paving), if any.
/// The natural layers are worked out from where a corner is, so they cost nothing to store.
#[derive(Clone, Debug)]
pub struct Corners {
    pub d: Box<[i8; CH3]>,
    pub m: Option<Box<[u8; CH3]>>,
}
#[derive(Clone, Debug)]
pub enum Chunk {
    Empty,
    Solid,
    Mixed(Corners),
}

#[derive(Clone, Debug)]
pub struct Grid {
    pub cell: f32,
    /// Where corner (0, 0, 0) is.
    pub origin: V3,
    /// Chunks along each axis.
    pub ncx: usize,
    pub ncy: usize,
    pub ncz: usize,
    chunks: Vec<Chunk>,
    /// The ground's surface before any digging, a height per column of corners (for materials and
    /// for working out a solid chunk's corners when it is first dug).
    surface: Vec<f32>,
    /// The top of the solid ground per column of corners, for feet: kept as the ground changes.
    pub top: Vec<f32>,
    /// Chunks whose drawn surface needs rebuilding.
    pub dirty: Vec<usize>,
    dirty_flag: Vec<bool>,
    /// Each chunk's version: it goes up every time the chunk changes, so whatever draws it can
    /// tell what is out of date without asking the sim to keep a list for it.
    pub ver: Vec<u32>,
    pub seed: u32,
}
/// What a chunk's drawn surface is made from, copied out so it can be drawn on another thread:
/// its corners' densities and one more each side (and one more past the far side), (CH + 3)³
/// from one corner before the chunk, and the undug surface's height over those columns.
#[derive(Clone, Debug)]
pub struct MeshJob {
    pub id: usize,
    pub ver: u32,
    pub d: Vec<i8>,
    pub surf: Vec<f32>,
    /// Where its first corner is (one before the chunk's own).
    pub base: V3,
    pub cell: f32,
    pub seed: u32,
}
impl MeshJob {
    /// The natural layer at a point inside the job's corners.
    pub fn layer_at(&self, p: V3) -> Mat {
        let n = CH + 3;
        let gx = ((p.x - self.base.x) / self.cell).clamp(0., n as f32 - 1.001);
        let gz = ((p.z - self.base.z) / self.cell).clamp(0., n as f32 - 1.001);
        let (i, k) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - k as f32);
        let t = |i: usize, k: usize| self.surf[k * n + i];
        let s = lerp(
            lerp(t(i, k), t(i + 1, k), fx),
            lerp(t(i, k + 1), t(i + 1, k + 1), fx),
            fz,
        );
        layer(s - p.y, p, self.seed)
    }
}
/// The natural layer `depth` metres under the undug surface at `p`: sand, then earth, then rock,
/// with ore seams through the earth and rock, and bedrock from 60 m down.
pub fn layer(depth: f32, p: V3, seed: u32) -> Mat {
    if depth >= DIG_DEPTH {
        return Mat::Bedrock;
    }
    let wobble = (noise3(p.x / 37., 0., p.z / 37., seed) - 0.5) * 4.;
    if depth < 3. + wobble * 0.5 {
        return Mat::Sand;
    }
    let seam = noise3(p.x / 40., p.y / 11., p.z / 40., seed ^ 0x5eed);
    if depth > 8. && seam > 0.78 {
        return Mat::Ore;
    }
    if depth < 22. + wobble {
        Mat::Earth
    } else {
        Mat::Rock
    }
}

fn hash3(i: i32, j: i32, k: i32, seed: u32) -> f32 {
    let s = (i as f32 * 127.1 + j as f32 * 311.7 + k as f32 * 74.7 + seed as f32 * 19.3).sin()
        * 43758.547;
    s - s.floor()
}
/// Smooth value noise in three dimensions, 0 to 1.
fn noise3(x: f32, y: f32, z: f32, seed: u32) -> f32 {
    let (fi, fj, fk) = (x.floor(), y.floor(), z.floor());
    let (i, j, k) = (fi as i32, fj as i32, fk as i32);
    let s = |t: f32| t * t * (3. - 2. * t);
    let (u, v, w) = (s(x - fi), s(y - fj), s(z - fk));
    let c = |a: i32, b: i32, d: i32| hash3(i + a, j + b, k + d, seed);
    let x00 = lerp(c(0, 0, 0), c(1, 0, 0), u);
    let x10 = lerp(c(0, 1, 0), c(1, 1, 0), u);
    let x01 = lerp(c(0, 0, 1), c(1, 0, 1), u);
    let x11 = lerp(c(0, 1, 1), c(1, 1, 1), u);
    lerp(lerp(x00, x10, v), lerp(x01, x11, v), w)
}

impl Grid {
    /// The ground of a height map, `cell` metres a corner, over `size` metres square centred on
    /// the middle of the map (the whole map if `size` is its width or more), from 64 m below the
    /// lowest ground to `above` metres over the highest.
    pub fn from_terrain(ter: &Terrain, cell: f32, size: f32, above: f32) -> Grid {
        let half = (size.min(ter.hx * 2.)) / 2.;
        let span = half * 2.;
        let n_side = ((span / cell).ceil() as usize).div_ceil(CH) * CH;
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for h in &ter.hs {
            lo = lo.min(*h);
            hi = hi.max(*h);
        }
        let y0 = (lo - DIG_DEPTH - 8.).floor();
        let ny = (((hi + above - y0) / cell).ceil() as usize).div_ceil(CH) * CH;
        let (ncx, ncz, ncy) = (n_side / CH, n_side / CH, ny / CH);
        let origin = v3(-half, y0, -half);
        let w = n_side + 1;
        let mut surface = vec![0.; w * w];
        for k in 0..w {
            for i in 0..w {
                surface[k * w + i] =
                    ter.height(origin.x + i as f32 * cell, origin.z + k as f32 * cell);
            }
        }
        let mut g = Grid {
            cell,
            origin,
            ncx,
            ncy,
            ncz,
            chunks: vec![Chunk::Empty; ncx * ncy * ncz],
            top: surface.clone(),
            surface,
            dirty: vec![],
            dirty_flag: vec![false; ncx * ncy * ncz],
            ver: vec![0; ncx * ncy * ncz],
            seed: ter.seed,
        };
        // A chunk is empty above the highest surface in its columns, solid below the lowest, and
        // made of corners where the surface crosses it.
        for cz in 0..ncz {
            for cx in 0..ncx {
                let (mut s_lo, mut s_hi) = (f32::MAX, f32::MIN);
                for k in 0..=CH {
                    for i in 0..=CH {
                        let s = g.surface_at(cx * CH + i, cz * CH + k);
                        s_lo = s_lo.min(s);
                        s_hi = s_hi.max(s);
                    }
                }
                for cy in 0..ncy {
                    let (y_lo, y_hi) = (
                        origin.y + (cy * CH) as f32 * cell,
                        origin.y + ((cy + 1) * CH) as f32 * cell,
                    );
                    let id = g.id(cx, cy, cz);
                    g.chunks[id] = if y_lo > s_hi + cell {
                        Chunk::Empty
                    } else if y_hi < s_lo - cell {
                        Chunk::Solid
                    } else {
                        Chunk::Mixed(g.make(cx, cy, cz))
                    };
                }
            }
        }
        g
    }
    #[inline]
    fn id(&self, cx: usize, cy: usize, cz: usize) -> usize {
        (cy * self.ncz + cz) * self.ncx + cx
    }
    /// Corners along each axis.
    pub fn corners(&self) -> (usize, usize, usize) {
        (self.ncx * CH, self.ncy * CH, self.ncz * CH)
    }
    fn surface_at(&self, i: usize, k: usize) -> f32 {
        let w = self.ncx * CH + 1;
        self.surface[k.min(w - 1) * w + i.min(w - 1)]
    }
    /// The undug ground's material at a corner, by depth under the surface: sand, then earth,
    /// then rock, with ore seams through the earth and rock, and bedrock from 60 m down.
    pub fn material_at(&self, i: usize, j: usize, k: usize) -> Mat {
        self.material_at_point(self.pos(i, j, k))
    }
    /// The undug ground's material at any point (not just a corner): what a face of the drawn
    /// surface shows, taken just inside it, so a layer thinner than a cell still reads.
    pub fn material_at_point(&self, p: V3) -> Mat {
        let (nx, _, nz) = self.corners();
        let gx = ((p.x - self.origin.x) / self.cell).clamp(0., nx as f32 - 1e-3);
        let gz = ((p.z - self.origin.z) / self.cell).clamp(0., nz as f32 - 1e-3);
        let (i, k) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - k as f32);
        let s = lerp(
            lerp(self.surface_at(i, k), self.surface_at(i + 1, k), fx),
            lerp(self.surface_at(i, k + 1), self.surface_at(i + 1, k + 1), fx),
            fz,
        );
        layer(s - p.y, p, self.seed)
    }
    /// The undug ground's density at a corner: how far under the surface, in density units.
    fn density_at(&self, i: usize, j: usize, k: usize) -> i8 {
        let p = self.pos(i, j, k);
        let d = (self.surface_at(i, k) - p.y) / self.cell * UNIT;
        d.clamp(-127., 127.) as i8
    }
    fn make(&self, cx: usize, cy: usize, cz: usize) -> Corners {
        let mut d = Box::new([0i8; CH3]);
        for y in 0..CH {
            for z in 0..CH {
                for x in 0..CH {
                    let (i, j, k) = (cx * CH + x, cy * CH + y, cz * CH + z);
                    d[(y * CH + z) * CH + x] = self.density_at(i, j, k);
                }
            }
        }
        Corners { d, m: None }
    }
    pub fn pos(&self, i: usize, j: usize, k: usize) -> V3 {
        self.origin + v3(i as f32, j as f32, k as f32) * self.cell
    }
    /// A corner's density alone (cheap: no material worked out); outside the grid, solid below and
    /// empty above.
    #[inline]
    pub fn dens(&self, i: i32, j: i32, k: i32) -> i8 {
        let (nx, ny, nz) = self.corners();
        if j < 0 {
            return 127;
        }
        if j >= ny as i32 {
            return -127;
        }
        let (i, j, k) = (
            i.clamp(0, nx as i32 - 1) as usize,
            j as usize,
            k.clamp(0, nz as i32 - 1) as usize,
        );
        match &self.chunks[self.id(i / CH, j / CH, k / CH)] {
            Chunk::Empty => -127,
            Chunk::Solid => 127,
            Chunk::Mixed(c) => c.d[((j % CH) * CH + k % CH) * CH + i % CH],
        }
    }
    /// A corner's density and material; outside the grid, solid below and empty above.
    pub fn get(&self, i: i32, j: i32, k: i32) -> (i8, Mat) {
        let (nx, ny, nz) = self.corners();
        if j < 0 {
            return (127, Mat::Bedrock);
        }
        if j >= ny as i32 {
            return (-127, Mat::Air);
        }
        let (i, k) = (
            i.clamp(0, nx as i32 - 1) as usize,
            k.clamp(0, nz as i32 - 1) as usize,
        );
        let j = j as usize;
        let id = self.id(i / CH, j / CH, k / CH);
        match &self.chunks[id] {
            Chunk::Empty => (-127, Mat::Air),
            Chunk::Solid => (127, self.material_at(i, j, k)),
            Chunk::Mixed(c) => {
                let n = ((j % CH) * CH + k % CH) * CH + i % CH;
                let m = match &c.m {
                    Some(m) if m[n] != 0 => Mat::from_u8(m[n]),
                    _ => self.material_at(i, j, k),
                };
                (c.d[n], m)
            }
        }
    }
    /// The density at any point, blended from the eight corners round it (as the drawn surface
    /// is), so what is solid matches what is drawn.
    pub fn density(&self, p: V3) -> f32 {
        let q = (p - self.origin) * (1. / self.cell);
        let (fi, fj, fk) = (q.x.floor(), q.y.floor(), q.z.floor());
        let (i, j, k) = (fi as i32, fj as i32, fk as i32);
        let (u, v, w) = (q.x - fi, q.y - fj, q.z - fk);
        let d = |a: i32, b: i32, c: i32| self.dens(i + a, j + b, k + c) as f32;
        let x00 = lerp(d(0, 0, 0), d(1, 0, 0), u);
        let x10 = lerp(d(0, 1, 0), d(1, 1, 0), u);
        let x01 = lerp(d(0, 0, 1), d(1, 0, 1), u);
        let x11 = lerp(d(0, 1, 1), d(1, 1, 1), u);
        lerp(lerp(x00, x10, v), lerp(x01, x11, v), w)
    }
    pub fn solid(&self, p: V3) -> bool {
        self.density(p) > 0.
    }
    fn mark(&mut self, id: usize) {
        self.ver[id] = self.ver[id].wrapping_add(1);
        if !self.dirty_flag[id] {
            self.dirty_flag[id] = true;
            self.dirty.push(id);
        }
    }
    /// The chunks to rebuild, nearest first, and forgets them.
    pub fn take_dirty(&mut self, near: V3) -> Vec<usize> {
        let mut v = std::mem::take(&mut self.dirty);
        for id in &v {
            self.dirty_flag[*id] = false;
        }
        let c = |id: usize| (self.chunk_centre(id) - near).len();
        v.sort_by(|a, b| c(*a).total_cmp(&c(*b)));
        v
    }
    pub fn chunk_of(&self, id: usize) -> (usize, usize, usize) {
        let cx = id % self.ncx;
        let cz = (id / self.ncx) % self.ncz;
        (cx, id / (self.ncx * self.ncz), cz)
    }
    pub fn chunk_centre(&self, id: usize) -> V3 {
        let (cx, cy, cz) = self.chunk_of(id);
        let h = CH as f32 * 0.5;
        self.pos(cx * CH, cy * CH, cz * CH) + v3(h, h, h) * self.cell
    }
    /// Carves out everything within `r` of the segment from `a` to `b` (a sphere when they're the
    /// same point). Bedrock holds. Returns how many corners changed.
    pub fn carve(&mut self, a: V3, b: V3, r: f32) -> usize {
        let lo =
            v3(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z)) - v3(r, r, r) - v3(1., 1., 1.) * self.cell;
        let hi =
            v3(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z)) + v3(r, r, r) + v3(1., 1., 1.) * self.cell;
        let (nx, ny, nz) = self.corners();
        let ix = |v: f32, n: usize| ((v / self.cell).floor().max(0.) as usize).min(n - 1);
        let (i0, j0, k0) = (
            ix(lo.x - self.origin.x, nx),
            ix(lo.y - self.origin.y, ny),
            ix(lo.z - self.origin.z, nz),
        );
        let (i1, j1, k1) = (
            ix(hi.x - self.origin.x, nx) + 1,
            ix(hi.y - self.origin.y, ny) + 1,
            ix(hi.z - self.origin.z, nz) + 1,
        );
        let ab = b - a;
        let l2 = ab.dot(ab).max(1e-9);
        let mut changed = 0;
        for cy in j0 / CH..=(j1.min(ny - 1)) / CH {
            for cz in k0 / CH..=(k1.min(nz - 1)) / CH {
                for cx in i0 / CH..=(i1.min(nx - 1)) / CH {
                    let id = self.id(cx, cy, cz);
                    if matches!(self.chunks[id], Chunk::Empty) {
                        continue;
                    }
                    if matches!(self.chunks[id], Chunk::Solid) {
                        let c = self.make(cx, cy, cz);
                        self.chunks[id] = Chunk::Mixed(c);
                    }
                    let (origin, cell, w) = (self.origin, self.cell, nx + 1);
                    let surface = &self.surface;
                    let Chunk::Mixed(c) = &mut self.chunks[id] else {
                        continue;
                    };
                    let mut touched = false;
                    for y in 0..CH {
                        let j = cy * CH + y;
                        if j < j0 || j > j1 {
                            continue;
                        }
                        for z in 0..CH {
                            let k = cz * CH + z;
                            if k < k0 || k > k1 {
                                continue;
                            }
                            for x in 0..CH {
                                let i = cx * CH + x;
                                if i < i0 || i > i1 {
                                    continue;
                                }
                                let n = (y * CH + z) * CH + x;
                                let p = origin + v3(i as f32, j as f32, k as f32) * cell;
                                // Bedrock holds.
                                if surface[k.min(w - 1) * w + i.min(w - 1)] - p.y >= DIG_DEPTH {
                                    continue;
                                }
                                let t = ((p - a).dot(ab) / l2).clamp(0., 1.);
                                let dist = (p - (a + ab * t)).len();
                                // Inside the bite is empty, by how far inside.
                                let carved = ((dist - r) / cell * UNIT).clamp(-127., 127.) as i8;
                                if carved < c.d[n] {
                                    c.d[n] = carved;
                                    changed += 1;
                                    touched = true;
                                }
                            }
                        }
                    }
                    if touched {
                        self.mark(id);
                        // A chunk's drawn surface also reads its neighbours' first corners.
                        if cx > 0 {
                            self.mark(self.id(cx - 1, cy, cz));
                        }
                        if cy > 0 {
                            self.mark(self.id(cx, cy - 1, cz));
                        }
                        if cz > 0 {
                            self.mark(self.id(cx, cy, cz - 1));
                        }
                    }
                }
            }
        }
        if changed > 0 {
            self.retop(i0, k0, i1.min(nx - 1), k1.min(nz - 1));
        }
        changed
    }
    /// The top of the solid ground in the columns from (i0, k0) to (i1, k1): the highest corner
    /// with solid under it, where the density crosses zero.
    fn retop(&mut self, i0: usize, k0: usize, i1: usize, k1: usize) {
        let (nx, ny, _) = self.corners();
        let w = nx + 1;
        for k in k0..=k1 {
            for i in i0..=i1 {
                let mut h = self.origin.y;
                for j in (0..ny).rev() {
                    let d = self.dens(i as i32, j as i32, k as i32);
                    if d > 0 {
                        let d1 = self.dens(i as i32, j as i32 + 1, k as i32);
                        let t = d as f32 / (d as f32 - d1 as f32).max(1e-3);
                        h = self.origin.y + (j as f32 + t.clamp(0., 1.)) * self.cell;
                        break;
                    }
                }
                self.top[k * w + i] = h;
            }
        }
    }
    /// The top of the solid ground at (x, z), for feet.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (nx, _, nz) = self.corners();
        let gx = ((x - self.origin.x) / self.cell).clamp(0., nx as f32 - 1e-3);
        let gz = ((z - self.origin.z) / self.cell).clamp(0., nz as f32 - 1e-3);
        let (i, k) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - k as f32);
        let w = nx + 1;
        let t = |i: usize, k: usize| self.top[k * w + i];
        lerp(
            lerp(t(i, k), t(i + 1, k), fx),
            lerp(t(i, k + 1), t(i + 1, k + 1), fx),
            fz,
        )
    }
    /// Where a ray first meets solid ground (sight, shots). Nothing solid is ever above the top of
    /// the ground, so while the ray is well over it, it strides ahead by half its height over the
    /// top; under it, it steps half a cell at a time through the corners.
    pub fn ray(&self, o: V3, d: V3, max_t: f32) -> Option<f32> {
        if !(max_t > 0.) || !o.is_finite() || !d.is_finite() {
            return None;
        }
        let fine = self.cell * 0.5;
        let mut t = 0.;
        while t <= max_t {
            let p = o + d * t;
            let over = p.y - self.height(p.x, p.z);
            if over > self.cell {
                if d.y > 0. && p.y > self.origin.y + (self.corners().1 as f32) * self.cell {
                    return None; // climbing out over everything
                }
                t += (over * 0.5).max(fine);
                continue;
            }
            if self.solid(p) {
                // Back up to the last empty point and bisect for the surface.
                let (mut lo, mut hi) = ((t - fine).max(0.), t);
                for _ in 0..6 {
                    let mid = (lo + hi) * 0.5;
                    if self.solid(o + d * mid) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                return Some(hi);
            }
            t += fine;
        }
        None
    }
    /// A chunk's corners and the surface over them, copied out for drawing on another thread.
    pub fn job(&self, id: usize) -> MeshJob {
        let (cx, cy, cz) = self.chunk_of(id);
        let n = CH + 3;
        let mut d = Vec::with_capacity(n * n * n);
        for y in 0..n {
            for z in 0..n {
                for x in 0..n {
                    d.push(self.dens(
                        (cx * CH + x) as i32 - 1,
                        (cy * CH + y) as i32 - 1,
                        (cz * CH + z) as i32 - 1,
                    ));
                }
            }
        }
        let mut surf = Vec::with_capacity(n * n);
        for z in 0..n {
            for x in 0..n {
                let (i, k) = (
                    (cx * CH + x).saturating_sub(1),
                    (cz * CH + z).saturating_sub(1),
                );
                surf.push(self.surface_at(i, k));
            }
        }
        MeshJob {
            id,
            ver: self.ver[id],
            d,
            surf,
            base: self.pos(cx * CH, cy * CH, cz * CH) - v3(1., 1., 1.) * self.cell,
            cell: self.cell,
            seed: self.seed,
        }
    }
    /// Ground cut free from the land, round a dig between `lo` and `hi`: any solid corner inside
    /// that box (grown by two cells) that can't be reached from the box's sides or floor through
    /// solid corners. Removed, and returned as pieces (where, how big) to fall as debris. Bounded
    /// by the box, so it costs little; a box too big to check is skipped.
    pub fn drop_islands(&mut self, lo: V3, hi: V3) -> Vec<(V3, f32)> {
        let (nx, ny, nz) = self.corners();
        let ix =
            |v: f32, o: f32, n: usize| (((v - o) / self.cell).floor().max(0.) as usize).min(n - 1);
        let (i0, j0, k0) = (
            ix(lo.x, self.origin.x, nx).saturating_sub(2),
            ix(lo.y, self.origin.y, ny).saturating_sub(2),
            ix(lo.z, self.origin.z, nz).saturating_sub(2),
        );
        let (i1, j1, k1) = (
            (ix(hi.x, self.origin.x, nx) + 2).min(nx - 1),
            (ix(hi.y, self.origin.y, ny) + 2).min(ny - 1),
            (ix(hi.z, self.origin.z, nz) + 2).min(nz - 1),
        );
        let (w, h, dd) = (i1 - i0 + 1, j1 - j0 + 1, k1 - k0 + 1);
        if w * h * dd > 48 * 48 * 48 {
            return vec![];
        }
        let at = |x: usize, y: usize, z: usize| (y * dd + z) * w + x;
        let solid: Vec<bool> = (0..w * h * dd)
            .map(|n| {
                let (x, z, y) = (n % w, (n / w) % dd, n / (w * dd));
                self.dens((i0 + x) as i32, (j0 + y) as i32, (k0 + z) as i32) > 0
            })
            .collect();
        // Flood from the box's sides and floor (not its top: ground there is above the dig).
        let mut held = vec![false; w * h * dd];
        let mut stack = vec![];
        for y in 0..h {
            for z in 0..dd {
                for x in 0..w {
                    let edge = x == 0 || z == 0 || y == 0 || x == w - 1 || z == dd - 1;
                    let n = at(x, y, z);
                    if edge && solid[n] {
                        held[n] = true;
                        stack.push((x, y, z));
                    }
                }
            }
        }
        while let Some((x, y, z)) = stack.pop() {
            let mut go = |x: usize, y: usize, z: usize| {
                let n = at(x, y, z);
                if solid[n] && !held[n] {
                    held[n] = true;
                    stack.push((x, y, z));
                }
            };
            if x > 0 {
                go(x - 1, y, z);
            }
            if x + 1 < w {
                go(x + 1, y, z);
            }
            if y > 0 {
                go(x, y - 1, z);
            }
            if y + 1 < h {
                go(x, y + 1, z);
            }
            if z > 0 {
                go(x, y, z - 1);
            }
            if z + 1 < dd {
                go(x, y, z + 1);
            }
        }
        // What wasn't reached is loose: carve it out, a corner at a time, as pieces.
        let mut pieces = vec![];
        for y in 0..h {
            for z in 0..dd {
                for x in 0..w {
                    let n = at(x, y, z);
                    if solid[n] && !held[n] {
                        let p = self.pos(i0 + x, j0 + y, k0 + z);
                        self.carve(p, p, self.cell * 0.75);
                        pieces.push((p, self.cell));
                    }
                }
            }
        }
        pieces
    }
    /// What is stored: chunks of corners, and their bytes.
    pub fn memory(&self) -> (usize, usize) {
        let mixed = self
            .chunks
            .iter()
            .filter(|c| matches!(c, Chunk::Mixed(_)))
            .count();
        (
            mixed,
            mixed * CH3 * 2 + self.chunks.len() * std::mem::size_of::<Chunk>(),
        )
    }
    pub fn chunks(&self) -> usize {
        self.chunks.len()
    }
    pub fn is_mixed(&self, id: usize) -> bool {
        matches!(self.chunks[id], Chunk::Mixed(_))
    }
    /// The densities and materials of a chunk's corners and one more each side (and one more past
    /// the far side), for drawing: (CH + 3)³, starting one corner before the chunk.
    pub fn gather(&self, id: usize, d: &mut Vec<i8>, m: &mut Vec<u8>) {
        let (cx, cy, cz) = self.chunk_of(id);
        let n = CH + 3;
        d.clear();
        m.clear();
        d.reserve(n * n * n);
        m.reserve(n * n * n);
        for y in 0..n {
            for z in 0..n {
                for x in 0..n {
                    let (dd, mm) = self.get(
                        (cx * CH + x) as i32 - 1,
                        (cy * CH + y) as i32 - 1,
                        (cz * CH + z) as i32 - 1,
                    );
                    d.push(dd);
                    m.push(mm as u8);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn small() -> Grid {
        let ter = Terrain::new(3, false);
        Grid::from_terrain(&ter, 4., 256., 40.)
    }
    #[test]
    fn the_ground_is_the_terrain_until_dug() {
        let g = small();
        let ter = Terrain::new(3, false);
        for (x, z) in [(0., 0.), (40., -60.), (-100., 90.)] {
            assert!((g.height(x, z) - ter.height(x, z)).abs() < 1.5, "{x},{z}");
            assert!(g.solid(v3(x, ter.height(x, z) - 3., z)));
            assert!(!g.solid(v3(x, ter.height(x, z) + 5., z)));
        }
        // The same seed, the same ground.
        let h = small();
        assert_eq!(g.top, h.top);
    }
    #[test]
    fn layers_run_sand_earth_rock_to_bedrock_at_60_m() {
        let g = small();
        let (i, k) = (32, 32);
        let s = g.surface_at(i, k);
        let at = |depth: f32| {
            let j = ((s - depth - g.origin.y) / g.cell).round() as usize;
            g.material_at(i, j, k)
        };
        assert_eq!(at(0.5), Mat::Sand);
        assert!(matches!(at(14.), Mat::Earth | Mat::Ore));
        assert!(matches!(at(40.), Mat::Rock | Mat::Ore));
        assert_eq!(at(62.), Mat::Bedrock);
    }
    #[test]
    fn a_bite_digs_a_hole_and_bedrock_holds() {
        let mut g = small();
        let (x, z) = (0., 0.);
        let top = g.height(x, z);
        let n = g.carve(v3(x, top, z), v3(x, top, z), 8.);
        assert!(n > 0);
        assert!(!g.solid(v3(x, top - 4., z)), "dug out");
        assert!(g.height(x, z) < top - 6., "feet go down into it");
        assert!(!g.dirty.is_empty(), "to be redrawn");
        // Bore down to bedrock: it stays.
        g.carve(v3(x, top, z), v3(x, top - 90., z), 6.);
        assert!(g.solid(v3(x, top - DIG_DEPTH - 6., z)));
    }
    #[test]
    fn a_tunnel_runs_under_the_surface_and_a_ray_stops_at_the_ground() {
        let mut g = small();
        let y = g.height(-60., 0.).min(g.height(60., 0.)) - 16.;
        g.carve(v3(-60., y, 0.), v3(60., y, 0.), 3.);
        assert!(!g.solid(v3(0., y, 0.)), "a hole through");
        assert!(g.solid(v3(0., y + 8., 0.)), "the roof holds");
        // Looking straight down from above, a ray meets the top.
        let top = g.height(0., 0.);
        let t = g.ray(v3(0., top + 50., 0.), v3(0., -1., 0.), 200.).unwrap();
        assert!((t - 50.).abs() < 3., "{t}");
    }
    #[test]
    fn ground_cut_free_falls() {
        let mut g = small();
        let top = g.height(0., 0.);
        // A ring trench round a column, then a slab cut under it: the column is loose.
        for k in 0..24 {
            let a = k as f32 / 24. * TAU;
            let (x, z) = (a.cos() * 9., a.sin() * 9.);
            g.carve(v3(x, top + 2., z), v3(x, top - 16., z), 2.5);
        }
        for z in -4..=4 {
            let z = z as f32 * 2.;
            g.carve(v3(-10., top - 15., z), v3(10., top - 15., z), 2.5);
        }
        assert!(g.solid(v3(0., top - 6., 0.)), "standing, until checked");
        let pieces = g.drop_islands(v3(-12., top - 20., -12.), v3(12., top + 2., 12.));
        assert!(!pieces.is_empty());
        assert!(!g.solid(v3(0., top - 6., 0.)), "fallen");
        // Ground still joined to the land stays.
        assert!(g.solid(v3(20., top - 6., 0.)));
        assert!(g
            .drop_islands(v3(-12., top - 20., -12.), v3(12., top + 2., 12.))
            .is_empty());
    }
    #[test]
    fn a_ray_strides_over_open_ground_and_finds_a_hill() {
        let g = Grid::from_terrain(&Terrain::new(3, false), 4., 2304., 40.);
        let ter = Terrain::new(3, false);
        // Rays the old ground and the new agree on, near enough.
        let mut agree = 0;
        for k in 0..40 {
            let a = k as f32 / 40. * TAU;
            let o = v3(
                a.cos() * 300.,
                ter.height(a.cos() * 300., a.sin() * 300.) + 10.,
                a.sin() * 300.,
            );
            let d = v3(-a.cos(), -0.03, -a.sin()).norm();
            let (old, new) = (ter.ray(o, d, 800.), g.ray(o, d, 800.));
            match (old, new) {
                (Some(x), Some(y)) if (x - y).abs() < 12. => agree += 1,
                (None, None) => agree += 1,
                _ => {}
            }
        }
        assert!(agree >= 36, "{agree} of 40");
    }
    #[test]
    fn memory_follows_the_surface() {
        let g = small();
        let (mixed, _) = g.memory();
        assert!(mixed < g.chunks() / 2, "most chunks are only a flag");
    }
}
