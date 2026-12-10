//! The diggable ground (docs/specs/09-ground.md): measured alone in part 1, played on since part
//! 2 (`terrain.rs` wraps it), its materials and layers in part 3.
//!
//! A grid of corners `cell` metres apart, each with a density (above zero is solid, the surface
//! is where it crosses zero, in 1/64ths of a cell) and a material. Stored in chunks of `CH`
//! corners a side: a chunk wholly solid or wholly empty is only a flag, its materials worked out
//! from where it is when needed, so memory follows what has been dug and what the surface
//! crosses. Bites carve spheres and capsules; a ray steps through the cells; the top of each
//! column is kept for feet. Deterministic, no dependencies.
use crate::data::Biome;
use crate::math::*;
use crate::terrain::Terrain;

/// Corners a chunk side.
pub const CH: usize = 16;
const CH3: usize = CH * CH * CH;
/// Density units a cell: a corner one cell inside the surface is +64.
const UNIT: f32 = 64.;
/// The field's slope is taken this many cells either side: wider smooths over the facets a
/// sloping tunnel's walls come in on the grid (a ball at speed feels them), narrower is sharper.
const FIELD_SPAN: f32 = 0.5;
/// How far under the surface bedrock begins (the owner: start with 60 m).
pub const DIG_DEPTH: f32 = 60.;
/// Loose ground settling (sand, snow, ash): the most corners waiting to be looked at in a step
/// (past that, the rest are left as they are), and how close a dig must be to the last one to
/// count as the same slide (for its sound).
const SETTLE_MAX: usize = 40_000;
const SETTLE_SAME: f32 = 12.;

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
    /// The glacier's top layer, loose like sand.
    Snow = 7,
    /// Under the glacier's snow, hard like rock.
    Ice = 8,
    /// The volcanic plain's top layer, loose like sand.
    Ash = 9,
    /// The volcanic plain's dark rock.
    Basalt = 10,
    /// A layer of old scrap under the forest's earth.
    Scrap = 11,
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
            7 => Mat::Snow,
            8 => Mat::Ice,
            9 => Mat::Ash,
            10 => Mat::Basalt,
            11 => Mat::Scrap,
            _ => Mat::Air,
        }
    }
    /// Loose: slumps back into a hole and won't hold a tunnel's roof.
    pub fn loose(self) -> bool {
        matches!(self, Mat::Sand | Mat::Snow | Mat::Ash)
    }
    /// How a bite into it sounds and feels: loose ground hisses, earth thuds, rock and its kin
    /// crack, ore chimes, bedrock clanks, scrap clangs.
    pub fn bite(self) -> Bite {
        match self {
            Mat::Sand | Mat::Snow | Mat::Ash | Mat::Air => Bite::Loose,
            Mat::Earth => Bite::Earth,
            Mat::Rock | Mat::Ice | Mat::Basalt | Mat::Paving => Bite::Rock,
            Mat::Ore => Bite::Ore,
            Mat::Bedrock => Bite::Bedrock,
            Mat::Scrap => Bite::Scrap,
        }
    }
    /// Cut faces of it show strata: bands along the ramp.
    pub fn banded(self) -> bool {
        matches!(
            self,
            Mat::Earth | Mat::Rock | Mat::Ice | Mat::Basalt | Mat::Scrap
        )
    }
}
/// The kinds of bite, each with its own sound and feel row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bite {
    Loose,
    Earth,
    Rock,
    Ore,
    Bedrock,
    Scrap,
}
/// A material's colour, from the place's ground colours: `top` is the surface's own colour there
/// (by height and slope), `rock` and `mid` the place's. On the place's ramp a material is told by
/// how light or dark it is: loose ground is the surface's own, earth darker, rock darker still,
/// bedrock darkest, ore a little brighter than its rock, paving light. `band` is the stratum it is
/// in, so a cut face shows bands.
pub fn tint(mat: Mat, top: [f32; 3], rock: [f32; 3], mid: [f32; 3], band: i32) -> [f32; 3] {
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| lerp(a[k], b[k], t));
    let c = match mat {
        Mat::Sand | Mat::Snow | Mat::Ash | Mat::Air => top,
        Mat::Earth => mix(top, rock, 0.3).map(|v| v * 0.78),
        Mat::Ice => mix(top, rock, 0.2).map(|v| v * 0.86),
        Mat::Scrap => mix(top, rock, 0.6).map(|v| v * 0.55),
        Mat::Rock => rock.map(|v| v * 0.9),
        Mat::Basalt => rock.map(|v| v * 0.62),
        Mat::Ore => rock.map(|v| v * 1.3),
        Mat::Bedrock => rock.map(|v| v * 0.4),
        Mat::Paving => mix(top, mid, 0.6),
    };
    if mat.banded() {
        let k = if band.rem_euclid(2) == 0 { 1.15 } else { 0.86 };
        c.map(|v| v * k)
    } else {
        c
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
    /// The place, for its layers.
    pub place: Biome,
    /// Loose ground settling after digs: the corners that might move next step, each with the
    /// slide it belongs to.
    loose: Vec<Loose>,
    slides: Vec<Slide>,
    /// Settling steps run, to turn which way loose ground tries first, and to name slides.
    steps: u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Loose {
    // In this order, so sorting goes bottom up.
    j: i32,
    k: i32,
    i: i32,
    slide: u32,
}
/// One dig's ground settling.
#[derive(Clone, Copy, Debug)]
struct Slide {
    id: u32,
    at: V3,
    /// Whether it has moved yet.
    moving: bool,
}
/// A slide of loose ground that moved in a settling step.
#[derive(Clone, Copy, Debug)]
pub struct Settled {
    /// Round what moved: its low and high points.
    pub lo: V3,
    pub hi: V3,
    /// How many corners moved.
    pub moved: usize,
    /// Its first step that moved, since the dig that started it.
    pub first: bool,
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
    /// The grid's first corner, and the job's first corner's index in the grid: a vertex worked
    /// out from them comes out the same, to the bit, in every chunk that draws it (bug 14).
    pub origin: V3,
    pub first: [i32; 3],
    pub cell: f32,
    pub seed: u32,
    pub place: Biome,
    /// Materials laid over the natural layers (fallen sand, paving) at the same corners as `d`, 0
    /// for none; empty when there are none at all.
    pub m: Vec<u8>,
}
impl MeshJob {
    /// The natural layer at a point inside the job's corners, and how deep under the undug
    /// surface it is.
    pub fn layer_at(&self, p: V3) -> (Mat, f32) {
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
        (layer(s - p.y, p, self.seed, self.place), s - p.y)
    }
    /// The material laid over the natural layers at job corner (x, y, z), if any.
    pub fn laid(&self, x: usize, y: usize, z: usize) -> Option<Mat> {
        let n = CH + 3;
        match self.m.get((y * n + z) * n + x) {
            Some(&v) if v != 0 => Some(Mat::from_u8(v)),
            _ => None,
        }
    }
}
/// The natural layer `depth` metres under the undug surface at `p`, by the place's recipe, with
/// bedrock from 60 m down everywhere:
/// - the desert: sand, then earth, then rock, ore seams through the earth and rock;
/// - the glacier: snow, then ice, then rock, fewer seams and only in the rock;
/// - the volcanic plain: ash, then basalt, then rock, rich seams;
/// - the forest: earth, a layer of old scrap, earth again, then rock.
pub fn layer(depth: f32, p: V3, seed: u32, place: Biome) -> Mat {
    if depth >= DIG_DEPTH {
        return Mat::Bedrock;
    }
    let wobble = (noise3(p.x / 37., 0., p.z / 37., seed) - 0.5) * 4.;
    let seam = noise3(p.x / 40., p.y / 11., p.z / 40., seed ^ 0x5eed);
    match place {
        Biome::Dusk => {
            if depth < 3. + wobble * 0.5 {
                Mat::Sand
            } else if depth > 8. && seam > 0.78 {
                Mat::Ore
            } else if depth < 22. + wobble {
                Mat::Earth
            } else {
                Mat::Rock
            }
        }
        Biome::Ice => {
            if depth < 2.5 + wobble * 0.5 {
                Mat::Snow
            } else if depth < 18. + wobble {
                Mat::Ice
            } else if seam > 0.81 {
                Mat::Ore
            } else {
                Mat::Rock
            }
        }
        Biome::Volcanic => {
            if depth < 2. + wobble * 0.4 {
                Mat::Ash
            } else if depth > 5. && seam > 0.72 {
                Mat::Ore
            } else if depth < 30. + wobble {
                Mat::Basalt
            } else {
                Mat::Rock
            }
        }
        Biome::Forest => {
            let scrap = 7. + wobble * 0.7;
            if depth > scrap && depth < scrap + 3. {
                Mat::Scrap
            } else if depth > 10. && seam > 0.78 {
                Mat::Ore
            } else if depth < 22. + wobble {
                Mat::Earth
            } else {
                Mat::Rock
            }
        }
    }
}
/// Which stratum a point `depth` metres down is in: bands about 2.5 m thick that wander a little,
/// so a cut face shows bands.
pub fn band(depth: f32, p: V3, seed: u32) -> i32 {
    let w = (noise3(p.x / 23., 0.5, p.z / 23., seed ^ 0xba2d) - 0.5) * 1.6;
    ((depth + w) / 2.5).floor() as i32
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
            place: Biome::Dusk,
            loose: vec![],
            slides: vec![],
            steps: 0,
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
    /// The same ground in another place's layers.
    pub fn in_place(mut self, place: Biome) -> Grid {
        self.place = place;
        self
    }
    /// The undug ground's material at a corner, by depth under the surface, in the place's
    /// layers (`layer`).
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
        layer(s - p.y, p, self.seed, self.place)
    }
    /// What the ground is made of at `p`: what was laid there (fallen sand, paving) if the nearest
    /// solid corner has it, else the natural layer if `p` is in solid ground, else the nearest
    /// solid corner's; Air if none of the eight round it is solid.
    pub fn material_near(&self, p: V3) -> Mat {
        let q = (p - self.origin) * (1. / self.cell);
        let (i, j, k) = (q.x.floor() as i32, q.y.floor() as i32, q.z.floor() as i32);
        let mut best = (f32::MAX, Mat::Air, 0u8);
        for b in 0..8 {
            let (a, bb, c) = (i + (b & 1), j + ((b >> 2) & 1), k + ((b >> 1) & 1));
            let (d, m) = self.get(a, bb, c);
            let dist = (v3(a as f32, bb as f32, c as f32) - q).len();
            if d > 0 && dist < best.0 {
                best = (dist, m, self.laid(a, bb, c));
            }
        }
        if best.2 == 0 && self.solid(p) {
            return self.material_at_point(p);
        }
        best.1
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
    /// The ground as one smooth field round `p` (docs/specs/11-digger-engine.md): how far `p` is
    /// from the surface (metres, + out in the air, - in the ground) and the surface's normal
    /// (out of the ground). From the same density the drawn surface is made from: its slope over
    /// a cell either side (`FIELD_SPAN`) is the normal, and the density over that slope the distance (the density is a
    /// distance only roughly: the ground's undug top is measured straight up, a bite's from its
    /// middle). Good near the surface (within a cell or so); further off it isn't a distance (in
    /// the middle of a tunnel the grid can't tell how far the walls are), so a ball asks about
    /// its own surface (`Terrain::nearest`), not its middle.
    pub fn field(&self, p: V3) -> (f32, V3) {
        let h = self.cell * FIELD_SPAN;
        let d = |q: V3| self.density(q) * self.cell / UNIT;
        let grad = v3(
            d(p + v3(h, 0., 0.)) - d(p - v3(h, 0., 0.)),
            d(p + v3(0., h, 0.)) - d(p - v3(0., h, 0.)),
            d(p + v3(0., 0., h)) - d(p - v3(0., 0., h)),
        ) * (0.5 / h);
        let g = grad.len();
        if g < 1e-4 {
            // Deep in the ground or far out in the air: no slope to go by.
            return (-d(p), v3(0., 1., 0.));
        }
        (-d(p) / g, grad * (-1. / g))
    }
    /// A ball of radius `r` at `p` against the ground, dug or not, from any side (the floor and
    /// walls of a tunnel as much as the surface): how far to push it out, and the ground's normal
    /// there; none if it's clear. It tests points round the ball for solid ground (what's solid
    /// is what's drawn), takes the normal from the ones inside, and finds how far along it the
    /// ball must go to be clear.
    pub fn contact(&self, p: V3, r: f32) -> Option<(V3, V3)> {
        let mut dirs = [V3::ZERO; 26];
        let mut n = 0;
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if (x, y, z) != (0, 0, 0) {
                        dirs[n] = v3(x as f32, y as f32, z as f32).norm();
                        n += 1;
                    }
                }
            }
        }
        // The ball's shell, and a smaller one inside it for ground deep in.
        let inside = |c: V3| {
            dirs.iter()
                .flat_map(|d| [*d * r, *d * (r * 0.5)])
                .chain([V3::ZERO])
                .any(|d| self.solid(c + d))
        };
        let mut sum = V3::ZERO;
        for d in &dirs {
            for k in [1., 0.5] {
                if self.solid(p + *d * (r * k)) {
                    sum += *d * k;
                }
            }
        }
        let buried = self.solid(p);
        if sum.len() < 1e-5 && !buried {
            return None;
        }
        // Ground all round it (buried: loose ground slid in on top of it) pushes it up and out;
        // otherwise away from the ground it touches.
        let n = if sum.len() < 0.3 * r.max(1.) && buried {
            v3(0., 1., 0.)
        } else {
            sum.norm() * -1.
        };
        // How far out along it: the least push that clears every point, by halves; at most a
        // fifth of the ball a time, so a ball pinched on both sides isn't thrown about.
        let (mut lo, mut hi) = (0., r * 0.2);
        if inside(p + n * hi) {
            return Some((n * hi, n));
        }
        for _ in 0..7 {
            let mid = (lo + hi) * 0.5;
            if inside(p + n * mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some((n * hi, n))
    }
    fn mark(&mut self, id: usize) {
        self.ver[id] = self.ver[id].wrapping_add(1);
        if !self.dirty_flag[id] {
            self.dirty_flag[id] = true;
            self.dirty.push(id);
        }
    }
    /// Marks every chunk whose drawn surface reads a corner in the box from `lo` to `hi`: a
    /// chunk's drawing reads one corner before it and two past it, so its neighbours (diagonal
    /// ones too) are marked when the box reaches their edges.
    fn mark_box(&mut self, lo: [usize; 3], hi: [usize; 3]) {
        let n = [self.ncx, self.ncy, self.ncz];
        let range = |a: usize| {
            // Chunk c reads corners c*CH - 1 to c*CH + CH + 1.
            let first = (lo[a] + 1).saturating_sub(CH + 2).div_ceil(CH);
            let last = ((hi[a] + 1) / CH).min(n[a] - 1);
            first..=last
        };
        for cy in range(1) {
            for cz in range(2) {
                for cx in range(0) {
                    self.mark(self.id(cx, cy, cz));
                }
            }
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
        // Corners that were solid and now are not: what's round them may slide in.
        let mut opened = vec![];
        // The box of corners that changed: every chunk whose drawing reads one is redrawn.
        let (mut clo, mut chi) = ([usize::MAX; 3], [0usize; 3]);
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
                                    if c.d[n] > 0 && carved <= 0 {
                                        opened.push((i as i32, j as i32, k as i32));
                                    }
                                    c.d[n] = carved;
                                    changed += 1;
                                    clo = [clo[0].min(i), clo[1].min(j), clo[2].min(k)];
                                    chi = [chi[0].max(i), chi[1].max(j), chi[2].max(k)];
                                }
                            }
                        }
                    }
                }
            }
        }
        if changed > 0 {
            self.mark_box(clo, chi);
            self.retop(i0, k0, i1.min(nx - 1), k1.min(nz - 1));
            self.wake(&opened, (a + b) * 0.5);
        }
        changed
    }
    /// The corners next to and over `opened` (corners just emptied) may slide in: they are looked
    /// at next step, as part of the slide round `at` (the last one, if it was close).
    fn wake(&mut self, opened: &[(i32, i32, i32)], at: V3) {
        let slide = match self.slides.last_mut() {
            Some(s) if (s.at - at).len() < SETTLE_SAME => {
                s.at = at;
                s.id
            }
            _ => {
                let id = self
                    .steps
                    .wrapping_mul(64)
                    .wrapping_add(self.slides.len() as u32);
                self.slides.push(Slide {
                    id,
                    at,
                    moving: false,
                });
                id
            }
        };
        for &e in opened {
            self.near_hole(e, slide);
        }
        self.tidy();
    }
    /// The corners that could slide into `e` now that it's empty: over it, over its sides, and
    /// beside it (into the corner under `e`).
    fn near_hole(&mut self, e: (i32, i32, i32), slide: u32) {
        const NEAR: [(i32, i32, i32); 9] = [
            (0, 1, 0),
            (1, 1, 0),
            (-1, 1, 0),
            (0, 1, 1),
            (0, 1, -1),
            (1, 0, 0),
            (-1, 0, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];
        if self.loose.len() >= SETTLE_MAX {
            return;
        }
        for (di, dj, dk) in NEAR {
            let (i, j, k) = (e.0 + di, e.1 + dj, e.2 + dk);
            if self.dens(i, j, k) > 0 {
                self.loose.push(Loose { j, k, i, slide });
            }
        }
    }
    /// In order (bottom up), once each, and the slides with nothing left forgotten.
    fn tidy(&mut self) {
        self.loose.sort_unstable();
        self.loose
            .dedup_by(|a, b| (a.i, a.j, a.k) == (b.i, b.j, b.k));
        let loose = &self.loose;
        self.slides
            .retain(|s| loose.iter().any(|l| l.slide == s.id));
    }
    /// How many slides of loose ground are still settling.
    pub fn settling(&self) -> usize {
        self.slides.len()
    }
    /// One step of loose ground settling (sand, snow, ash; run a few times a second): a loose
    /// corner with nothing under it falls a cell, and one with nothing beside and under the side
    /// slides down that way, so holes in loose ground slump to a slope and tunnels through it
    /// cave in. Only the corners round what was dug or moved are looked at, so it costs what
    /// moves. Returns each slide that moved.
    pub fn settle(&mut self) -> Vec<Settled> {
        const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
        self.steps = self.steps.wrapping_add(1);
        let now = std::mem::take(&mut self.loose);
        let (nx, ny, nz) = self.corners();
        let mut out: Vec<(u32, [i32; 3], [i32; 3], usize)> = vec![];
        for l in now {
            let (i, j, k) = (l.i, l.j, l.k);
            if j < 1 || i < 0 || k < 0 || i >= nx as i32 || k >= nz as i32 || j >= ny as i32 {
                continue;
            }
            let d = self.dens(i, j, k);
            if d <= 0 {
                continue;
            }
            let to = if self.dens(i, j - 1, k) <= 0 {
                Some((i, j - 1, k))
            } else {
                let turn = (self.steps as i32 + i + k).rem_euclid(4) as usize;
                (0..4).map(|r| SIDES[(r + turn) % 4]).find_map(|(di, dk)| {
                    let (si, sk) = (i + di, k + dk);
                    let fits = si >= 0 && sk >= 0 && si < nx as i32 && sk < nz as i32;
                    (fits && self.dens(si, j, sk) <= 0 && self.dens(si, j - 1, sk) <= 0)
                        .then_some((si, j - 1, sk))
                })
            };
            let Some(to) = to else {
                continue;
            };
            let m = self.get(i, j, k).1;
            if !m.loose() {
                continue;
            }
            let left = self.dens(to.0, to.1, to.2);
            self.set(to, d.clamp(24, 64), m as u8);
            self.set((i, j, k), left.clamp(-64, -24), 0);
            for c in [(i as usize, k as usize), (to.0 as usize, to.2 as usize)] {
                self.retop(c.0, c.1, c.0, c.1);
            }
            // It may fall further; what was round it may follow.
            if self.loose.len() < SETTLE_MAX {
                self.loose.push(Loose {
                    j: to.1,
                    k: to.2,
                    i: to.0,
                    slide: l.slide,
                });
            }
            self.near_hole((i, j, k), l.slide);
            let p = [i, j, k];
            match out.iter_mut().find(|o| o.0 == l.slide) {
                Some(o) => {
                    o.1 = [0, 1, 2].map(|a| o.1[a].min(p[a] - 1));
                    o.2 = [0, 1, 2].map(|a| o.2[a].max(p[a] + 1));
                    o.3 += 1;
                }
                None => out.push((l.slide, p.map(|v| v - 1), p.map(|v| v + 1), 1)),
            }
        }
        self.tidy();
        let pos = |g: &Grid, c: [i32; 3]| {
            g.pos(
                c[0].max(0) as usize,
                c[1].max(0) as usize,
                c[2].max(0) as usize,
            )
        };
        out.iter()
            .map(|&(id, lo, hi, moved)| {
                let first = match self.slides.iter_mut().find(|s| s.id == id) {
                    Some(s) => !std::mem::replace(&mut s.moving, true),
                    None => false,
                };
                Settled {
                    lo: pos(self, lo),
                    hi: pos(self, hi),
                    moved,
                    first,
                }
            })
            .collect()
    }
    /// Sets one corner's density and laid material (0: the natural layer), and marks every chunk
    /// whose drawn surface reads it.
    fn set(&mut self, c: (i32, i32, i32), d: i8, m: u8) {
        let (i, j, k) = (c.0 as usize, c.1 as usize, c.2 as usize);
        let (cx, cy, cz) = (i / CH, j / CH, k / CH);
        let id = self.id(cx, cy, cz);
        if !matches!(self.chunks[id], Chunk::Mixed(_)) {
            let c = self.make(cx, cy, cz);
            self.chunks[id] = Chunk::Mixed(c);
        }
        let Chunk::Mixed(c) = &mut self.chunks[id] else {
            return;
        };
        let n = ((j % CH) * CH + k % CH) * CH + i % CH;
        c.d[n] = d;
        if m != 0 || c.m.is_some() {
            c.m.get_or_insert_with(|| Box::new([0u8; CH3]))[n] = m;
        }
        // A chunk's drawn surface reads one corner before it and two past it.
        let near = |v: usize, c: usize, n: usize| {
            let lo = if v % CH <= 1 { c.saturating_sub(1) } else { c };
            let hi = if v % CH == CH - 1 {
                (c + 1).min(n - 1)
            } else {
                c
            };
            lo..=hi
        };
        for y in near(j, cy, self.ncy) {
            for z in near(k, cz, self.ncz) {
                for x in near(i, cx, self.ncx) {
                    self.mark(self.id(x, y, z));
                }
            }
        }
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
    /// Levels the ground in the columns of corners between `lo` and `hi` (x, z): `at(x, z,
    /// undug)` gives a column's new height and what to lay on its top (none: the ground's own
    /// layers), or nothing to leave it be (a city's site and streets, `print::lay_site`). The
    /// ground over the new height is cleared and up to it filled, and that's the ground's undug
    /// surface there from then on. Returns the columns levelled.
    pub fn level(
        &mut self,
        lo: (f32, f32),
        hi: (f32, f32),
        at: impl Fn(f32, f32, f32) -> Option<(f32, Option<Mat>)>,
    ) -> usize {
        let (nx, ny, nz) = self.corners();
        let ix = |v: f32, o: f32, n: usize| {
            (((v - o) / self.cell).round().max(0.) as usize).min(n.saturating_sub(1))
        };
        let (i0, k0) = (ix(lo.0, self.origin.x, nx), ix(lo.1, self.origin.z, nz));
        let (i1, k1) = (ix(hi.0, self.origin.x, nx), ix(hi.1, self.origin.z, nz));
        let (oy, cell) = (self.origin.y, self.cell);
        let jy = move |y: f32| (y - oy) / cell;
        let w = nx + 1;
        let mut done = 0;
        for k in k0..=k1 {
            for i in i0..=i1 {
                let p = self.pos(i, 0, k);
                let was = self.surface[k * w + i];
                let Some((h, mat)) = at(p.x, p.z, was) else {
                    continue;
                };
                done += 1;
                self.surface[k * w + i] = h;
                // From three cells under the lower of the old ground and the new, to three over
                // the higher (and what was dug or heaped there since).
                let top = self.top[k * w + i].max(was);
                let (j0, j1) = (
                    (jy(h.min(was)) - 3.).floor().max(0.) as usize,
                    ((jy(h.max(top)) + 3.).ceil().max(0.) as usize).min(ny - 1),
                );
                for j in j0..=j1 {
                    let y = self.pos(i, j, k).y;
                    let d = ((h - y) / self.cell * UNIT).clamp(-127., 127.) as i8;
                    let m = match mat {
                        Some(m) if d > 0 && y > h - self.cell * 1.01 => m as u8,
                        _ => 0,
                    };
                    let c = (i as i32, j as i32, k as i32);
                    if self.dens(c.0, c.1, c.2) != d || self.laid(c.0, c.1, c.2) != m {
                        self.set(c, d, m);
                    }
                }
            }
        }
        if done > 0 {
            self.retop(i0, k0, i1, k1);
        }
        done
    }
    /// Where the ground's surface was before any digging, at (x, z): what depths are measured from.
    pub fn undug(&self, x: f32, z: f32) -> f32 {
        let (nx, _, nz) = self.corners();
        let gx = ((x - self.origin.x) / self.cell).clamp(0., nx as f32 - 1e-3);
        let gz = ((z - self.origin.z) / self.cell).clamp(0., nz as f32 - 1e-3);
        let (i, k) = (gx as usize, gz as usize);
        let (fx, fz) = (gx - i as f32, gz - k as f32);
        lerp(
            lerp(self.surface_at(i, k), self.surface_at(i + 1, k), fx),
            lerp(self.surface_at(i, k + 1), self.surface_at(i + 1, k + 1), fx),
            fz,
        )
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
        let mut m = Vec::with_capacity(n * n * n);
        let mut any = false;
        for y in 0..n {
            for z in 0..n {
                for x in 0..n {
                    let v = self.laid(
                        (cx * CH + x) as i32 - 1,
                        (cy * CH + y) as i32 - 1,
                        (cz * CH + z) as i32 - 1,
                    );
                    any |= v != 0;
                    m.push(v);
                }
            }
        }
        if !any {
            m.clear();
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
            origin: self.origin,
            first: [cx, cy, cz].map(|c| (c * CH) as i32 - 1),
            cell: self.cell,
            seed: self.seed,
            place: self.place,
            m,
        }
    }
    /// The material laid at a corner over the natural layers (fallen sand, paving), 0 for none.
    fn laid(&self, i: i32, j: i32, k: i32) -> u8 {
        let (nx, ny, nz) = self.corners();
        if j < 0 || j >= ny as i32 {
            return 0;
        }
        let (i, j, k) = (
            i.clamp(0, nx as i32 - 1) as usize,
            j as usize,
            k.clamp(0, nz as i32 - 1) as usize,
        );
        match &self.chunks[self.id(i / CH, j / CH, k / CH)] {
            Chunk::Mixed(Corners { m: Some(m), .. }) => m[((j % CH) * CH + k % CH) * CH + i % CH],
            _ => 0,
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
    fn each_place_has_its_own_layers() {
        let ter = Terrain::new(3, false);
        let at = |place: Biome, depth: f32| {
            let g = Grid::from_terrain(&ter, 4., 256., 40.).in_place(place);
            let (i, k) = (32, 32);
            let s = g.surface_at(i, k);
            let j = ((s - depth - g.origin.y) / g.cell).round() as usize;
            g.material_at(i, j, k)
        };
        assert_eq!(at(Biome::Ice, 0.5), Mat::Snow);
        assert_eq!(at(Biome::Ice, 10.), Mat::Ice);
        assert_eq!(at(Biome::Volcanic, 0.5), Mat::Ash);
        assert!(matches!(at(Biome::Volcanic, 14.), Mat::Basalt | Mat::Ore));
        assert_eq!(at(Biome::Forest, 0.5), Mat::Earth);
        for place in [Biome::Dusk, Biome::Ice, Biome::Volcanic, Biome::Forest] {
            assert_eq!(at(place, 62.), Mat::Bedrock);
        }
        // The forest's scrap is a layer somewhere under its earth.
        let g = Grid::from_terrain(&ter, 2., 256., 40.).in_place(Biome::Forest);
        let s = g.surface_at(64, 64);
        let scrap = (0..12).any(|d| {
            let j = ((s - 5. - d as f32 * 0.5 - g.origin.y) / g.cell).round() as usize;
            g.material_at(64, j, 64) == Mat::Scrap
        });
        assert!(scrap);
        // The volcanic plain's seams are richer than the glacier's.
        let ore = |place: Biome| {
            let g = Grid::from_terrain(&ter, 4., 256., 40.).in_place(place);
            let mut n = 0;
            for k in (0..64).step_by(2) {
                for i in (0..64).step_by(2) {
                    let s = g.surface_at(i, k);
                    for d in [20., 26., 32., 38., 44.] {
                        let j = ((s - d - g.origin.y) / g.cell).round() as usize;
                        n += (g.material_at(i, j, k) == Mat::Ore) as usize;
                    }
                }
            }
            n
        };
        assert!(ore(Biome::Volcanic) > ore(Biome::Ice) * 2, "rich seams");
    }
    /// Settles until nothing moves (or `n` steps).
    fn settle_all(g: &mut Grid, n: usize) -> usize {
        let mut moved = 0;
        for _ in 0..n {
            moved += g.settle().iter().map(|b| b.moved).sum::<usize>();
            if g.settling() == 0 {
                break;
            }
        }
        moved
    }
    #[test]
    fn a_hole_in_sand_slumps_and_one_in_rock_stands() {
        let ter = Terrain::new(3, false);
        // A steep shaft in the desert's sand: its rim slides in and fills it part way.
        let mut g = Grid::from_terrain(&ter, 2., 128., 30.);
        let top = g.height(0., 0.);
        g.carve(v3(0., top + 2., 0.), v3(0., top - 2.5, 0.), 5.);
        let rim = g.height(6., 0.);
        assert!(g.settling() > 0);
        let moved = settle_all(&mut g, 200);
        assert!(moved > 0, "sand slid");
        assert!(g.height(6., 0.) < rim - 0.5, "the rim slid in");
        let fallen = (-5..=5).any(|x| {
            let x = x as f32;
            let p = v3(x, g.height(x, 0.) - 0.5, 0.);
            g.material_near(p) == Mat::Sand && p.y < top - 3.5
        });
        assert!(fallen, "sand lies in the hole");
        assert_eq!(g.settling(), 0, "and stops");
        // The same shaft deep in rock: nothing moves.
        let mut g = Grid::from_terrain(&ter, 2., 128., 30.);
        let y = g.height(0., 0.) - 40.;
        g.carve(v3(0., y + 4., 0.), v3(0., y - 4., 0.), 5.);
        g.settle();
        assert_eq!(g.settling(), 0);
    }
    #[test]
    fn a_tunnel_through_sand_caves_in_and_one_through_earth_holds() {
        let ter = Terrain::new(3, false);
        let mut g = Grid::from_terrain(&ter, 2., 128., 30.);
        // Just under the surface, in the sand: the roof falls into a trench.
        let y = |g: &Grid, x: f32| g.height(x, 0.) - 4.;
        let (a, b) = (v3(-20., y(&g, -20.), 0.), v3(20., y(&g, 20.), 0.));
        let top = g.height(0., 0.);
        g.carve(a, b, 1.5);
        assert!(!g.solid(v3(0., top - 4., 0.)), "a hole through");
        assert!(g.solid(v3(0., top - 0.6, 0.)), "under a roof of sand");
        assert!(g.material_near(v3(0., top - 1.5, 0.)).loose());
        settle_all(&mut g, 200);
        assert!(g.height(0., 0.) < top - 1., "the roof fell in: a trench");
        // Deeper, in the earth: a tube that holds.
        let mut g = Grid::from_terrain(&ter, 2., 128., 30.);
        let y = |g: &Grid, x: f32| g.height(x, 0.) - 12.;
        let (a, b) = (v3(-20., y(&g, -20.), 0.), v3(20., y(&g, 20.), 0.));
        let top = g.height(0., 0.);
        g.carve(a, b, 3.);
        settle_all(&mut g, 200);
        assert!(!g.solid(v3(0., y(&g, 0.), 0.)), "still open");
        assert!(
            (g.height(0., 0.) - top).abs() < 0.5,
            "the surface is as it was"
        );
    }
    #[test]
    fn memory_follows_the_surface() {
        let g = small();
        let (mixed, _) = g.memory();
        assert!(mixed < g.chunks() / 2, "most chunks are only a flag");
    }
}
