//! Ore in chunks (docs/specs/19-ore-and-the-third-body.md). The owner, 2026-12-21: "I want the ore
//! to be discrete chunks that you dig out and once they're exposed the cultists can start
//! harvesting".
//!
//! A chunk is a thing in the ground, not a layer of it: a lump with a place, a size and so much
//! ore. Digging takes the ground off it and never bites it (`digger::against_ore`: it clangs, and
//! the ball slides round it). How much of it is bare sets how many tiny robots can work it, from
//! where there's a floor beside it to stand on. Cut free with nothing under it, it drops straight
//! down. It shrinks as it's mined, and the last piece leaves nothing.
//!
//! They lie in fields, each with one or two sticking out of the ground to show where to dig.
use crate::data::Feel;
use crate::effects::{dust_col, particle};
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::rng::Rng;
use crate::terrain::Terrain;

/// How big a chunk is. The numbers are starting values, for the owner to tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    Small,
    Middling,
    Big,
}
impl Size {
    pub const ALL: [Size; 3] = [Size::Small, Size::Middling, Size::Big];
    /// Its radius, whole (m).
    pub fn r(self) -> f32 {
        [2., 3., 4.5][self as usize]
    }
    /// The pieces of ore in it.
    pub fn ore(self) -> u32 {
        [12, 40, 120][self as usize]
    }
    /// How many robots can work it at once, all of it bare.
    pub fn places(self) -> usize {
        [4, 8, 16][self as usize]
    }
    /// How deep its middle lies (m), least and most.
    fn depth(self) -> [f32; 2] {
        [[3.5, 10.], [8., 20.], [15., 40.]][self as usize]
    }
}

/// This much of it bare, and it can be worked.
pub const BARE_FROM: f32 = 0.25;
/// Lying on a floor, all dug out, this much of it is open: counted as all of it.
const BARE_ALL: f32 = 0.65;
/// More than this much of it open, the ground no longer holds it up by its sides.
const LOOSE_FROM: f32 = 0.55;
/// The points on it looked at, and how far off its face.
pub const POINTS: usize = 32;
const OFF: f32 = 0.6;
/// The places round it looked at for a floor to stand on, how far off its face they are, the most
/// a robot steps up or down from one to the next, and how far under it they can reach up from.
const ROUND: usize = 16;
const STAND_OFF: f32 = 0.9;
const STEP: f32 = 1.6;
const REACH_UP: f32 = 2.5;
/// How often one is looked at again (s): near the digger, and elsewhere.
const LOOK_NEAR: f32 = 0.2;
const LOOK_FAR: f32 = 1.;
const NEAR: f32 = 40.;
/// How long its faces flash when it comes bare (s).
pub const FLASH_T: f32 = 0.5;
const GRAV: f32 = 18.;
/// Fields: this far apart, how wide one is, and how clear of where you start.
const APART: f32 = 300.;
const FIELD_R: f32 = 32.;
/// A patch's ore lies this far from its middle, least and most.
const PATCH: [f32; 2] = [11., 23.];
const CLEAR: f32 = 130.;

#[derive(Clone, Debug)]
pub struct Chunk {
    /// Its middle.
    pub pos: V3,
    pub size: Size,
    /// Which way it's turned, and its dice (drawing).
    pub turn: f32,
    pub seed: u32,
    /// The pieces left in it.
    pub left: u32,
    /// How much of it is bare, 0 buried to 1 all dug out.
    pub bare: f32,
    /// It has been bare enough to work: found.
    pub found: bool,
    /// Its faces flashing, having just come bare (seconds left).
    pub flash: f32,
    /// Falling, how fast (None at rest).
    pub fall: Option<f32>,
    /// The face the robots work it from (`crowd.spots`), once it's been found.
    pub spot: Option<usize>,
    look_t: f32,
}
impl Chunk {
    /// Its radius now: it shrinks as it's mined.
    pub fn r(&self) -> f32 {
        self.size.r() * (self.left as f32 / self.size.ore() as f32).cbrt()
    }
}

/// The `k`th of `POINTS` ways out from a chunk's middle, spread evenly.
pub fn way(k: usize) -> V3 {
    let y = 1. - 2. * (k as f32 + 0.5) / POINTS as f32;
    let (rr, a) = ((1. - y * y).max(0.).sqrt(), k as f32 * 2.399_963);
    v3(a.cos() * rr, y, a.sin() * rr)
}
/// Whether a chunk's face out the way `u` is open to the air.
pub fn open_at(ter: &Terrain, c: &Chunk, u: V3) -> bool {
    !ter.solid(c.pos + u * (c.r() + OFF))
}

/// A chunk of ore at `at` (its middle): in the ground, or as much out of it as it is. Quietly: one
/// already bare is just there.
pub fn lay(g: &mut Game, at: V3, size: Size, seed: u32) -> usize {
    g.chunks.push(Chunk {
        pos: at,
        size,
        turn: (seed % 628) as f32 * 0.01,
        seed,
        left: size.ore(),
        bare: 0.,
        found: false,
        flash: 0.,
        fall: None,
        spot: None,
        // (staggered, so they aren't all looked at in one frame)
        look_t: (seed % 97) as f32 / 97. * LOOK_FAR,
    });
    let k = g.chunks.len() - 1;
    look(g, k, true);
    k
}
/// What a field of ore is like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// One big, three middling, five small: about 300 ore.
    Plain,
    /// Two big, five middling, five small: about 500.
    Rich,
    /// As a plain one, all of it lying out on the ground: a city with nobody to dig (the
    /// rival's).
    Bare,
    /// Five big, five middling, four small in a ring, about 850 ore, all of it lying out, with
    /// room in the middle for a post (the factory test's: `works.rs`).
    Patch,
}
/// A field of ore round `at`: one or two small chunks sticking out of the ground, and the rest
/// under them.
pub fn field(g: &mut Game, at: V3, kind: Field, r: &mut Rng) {
    let mut laid: Vec<(V3, f32)> = vec![];
    let tops = 1 + r.int(2);
    let (small, big, middling) = match kind {
        Field::Rich => (5, 2, 5),
        Field::Patch => (4, 5, 5),
        _ => (5, 1, 3),
    };
    let sizes = std::iter::repeat_n(Size::Small, small)
        .chain(std::iter::repeat_n(Size::Big, big))
        .chain(std::iter::repeat_n(Size::Middling, middling));
    for (k, size) in sizes.enumerate() {
        for _ in 0..24 {
            let (a, d) = (r.range(0., TAU), r.next().sqrt() * FIELD_R);
            let shows = k < tops;
            let d = match kind {
                Field::Patch => r.range(PATCH[0], PATCH[1]),
                _ if shows => d * 0.35,
                _ => d,
            };
            let (x, z) = (at.x + a.cos() * d, at.z + a.sin() * d);
            let deep = if shows || matches!(kind, Field::Bare | Field::Patch) {
                -size.r() * 0.2 // out of the ground, a little over half of it
            } else {
                let [lo, hi] = size.depth();
                r.range(lo, hi)
            };
            let p = v3(x, g.ter.undug(x, z) - deep, z);
            if laid
                .iter()
                .any(|(q, qr)| (*q - p).len() < qr + size.r() + 2.)
            {
                continue;
            }
            let seed = (r.next() * 1e6) as u32;
            laid.push((p, size.r()));
            lay(g, p, size, seed);
            break;
        }
    }
}
/// Fields over the whole map, one of them at `first`, none of the others near `start`.
pub fn fields(g: &mut Game, first: V3, start: V3) {
    // (its own dice, off the game's: laying ore changes nothing else that's thrown)
    let mut r = g.rng.clone();
    field(g, first, Field::Plain, &mut r);
    let (bx, bz) = (g.ter.bx - 40., g.ter.bz - 40.);
    let (nx, nz) = ((2. * bx / APART) as i32, (2. * bz / APART) as i32);
    for i in 0..nx {
        for k in 0..nz {
            let at = v3(
                -bx + (i as f32 + r.range(0.2, 0.8)) * (2. * bx / nx as f32),
                0.,
                -bz + (k as f32 + r.range(0.2, 0.8)) * (2. * bz / nz as f32),
            );
            let off = |p: V3| hypot2(at.x - p.x, at.z - p.z);
            if off(start) > CLEAR && off(first) > CLEAR {
                field(g, at, Field::Plain, &mut r);
            }
        }
    }
}

/// The nearest chunk to `at` not found yet, within `reach`.
pub fn hidden_near(g: &Game, at: V3, reach: f32) -> Option<V3> {
    g.chunks
        .iter()
        .filter(|c| !c.found)
        .map(|c| (c.pos, (c.pos - at).len()))
        .filter(|(_, d)| *d < reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

/// The floor beside a chunk to work it from: the longest run of places round it with a floor a
/// robot can step along, in order.
fn stands(ter: &Terrain, c: &Chunk) -> Vec<V3> {
    let r = c.r();
    let at: Vec<Option<V3>> = (0..ROUND)
        .map(|k| {
            let a = k as f32 / ROUND as f32 * TAU;
            let p = |y: f32| {
                let up = (y - c.pos.y).max(0.);
                let out = (r * r - up * up).max(0.).sqrt() + STAND_OFF;
                v3(c.pos.x + a.sin() * out, y, c.pos.z + a.cos() * out)
            };
            // From the bottom up, the first floor with room over it.
            const DY: f32 = 0.4;
            let lo = c.pos.y - r - REACH_UP;
            let n = ((2. * r + REACH_UP + 0.8) / DY) as usize;
            (0..n).map(|j| lo + j as f32 * DY).find_map(|y| {
                let (floor, over) = (p(y), p(y + DY));
                let clear = |q: V3| !ter.solid(q);
                if ter.solid(floor) && clear(over) && clear(over + v3(0., 1.3, 0.)) {
                    // Where it really is, between the two.
                    let (mut a, mut b) = (y, y + DY);
                    for _ in 0..4 {
                        let m = (a + b) / 2.;
                        if ter.solid(p(m)) {
                            a = m;
                        } else {
                            b = m;
                        }
                    }
                    return Some(p(b));
                }
                None
            })
        })
        .collect();
    let joined = |k: usize| {
        let (a, b) = (at[k % ROUND], at[(k + 1) % ROUND]);
        matches!((a, b), (Some(a), Some(b)) if (a.y - b.y).abs() < STEP)
    };
    // Every run starts where the one before it isn't joined on; all the way round, anywhere.
    let mut best: Vec<V3> = vec![];
    for k in 0..ROUND {
        if at[k].is_none() || (joined(k + ROUND - 1) && k != 0) {
            continue;
        }
        let mut run = vec![at[k].unwrap()];
        let mut j = k;
        while joined(j) && run.len() < ROUND {
            j += 1;
            run.push(at[j % ROUND].unwrap());
        }
        if run.len() > best.len() {
            best = run;
        }
    }
    best
}

/// Looks at chunk `k` again: how much of it is bare, whether it's held, and where it can be worked
/// from. `quiet`: it's just been laid.
fn look(g: &mut Game, k: usize, quiet: bool) {
    let c = &g.chunks[k];
    let n = (0..POINTS).filter(|&i| open_at(&g.ter, c, way(i))).count();
    let open = n as f32 / POINTS as f32;
    let bare = (open / BARE_ALL).min(1.);
    // Cut free with nothing under it, it goes.
    let under = (0..5).any(|i| {
        let a = i as f32 * TAU / 4.;
        let u = if i == 4 {
            v3(0., -1., 0.)
        } else {
            v3(a.cos() * 0.5, -0.866, a.sin() * 0.5)
        };
        g.ter.solid(c.pos + u * (c.r() + 0.3))
    });
    let c = &mut g.chunks[k];
    c.bare = bare;
    if c.fall.is_none() && open > LOOSE_FROM && !under {
        c.fall = Some(0.);
    }
    if bare >= BARE_FROM && !c.found {
        c.found = true;
        uncover(g, k, quiet);
    }
    let c = &g.chunks[k];
    let Some(s) = c.spot else {
        return;
    };
    let ring = if bare >= BARE_FROM && c.fall.is_none() {
        stands(&g.ter, c)
    } else {
        vec![]
    };
    let places = if ring.is_empty() {
        0
    } else {
        ((bare * c.size.places() as f32).round() as usize).max(2)
    };
    let sp = &mut g.crowd.spots[s];
    sp.places = places;
    if let Some(&mid) = ring.get(ring.len() / 2) {
        if (mid - sp.pos).len() > 0.5 {
            sp.pos = mid;
        }
    }
    sp.stands = ring;
}
/// Chunk `k` bare enough to work, for the first time: the robots told, a chime and a flash.
fn uncover(g: &mut Game, k: usize, quiet: bool) {
    let c = &g.chunks[k];
    let (at, r, left) = (c.pos, c.r(), c.left);
    g.crowd.spots.push(crate::crowd::Spot {
        pos: at,
        left,
        places: 0,
        stands: vec![],
        face: Some(at),
    });
    let c = &mut g.chunks[k];
    c.spot = Some(g.crowd.spots.len() - 1);
    if quiet {
        return;
    }
    c.flash = FLASH_T;
    if g.digging() {
        crate::mood::bared(g, at);
    }
    g.sfx(Sfx::Bare, Some(at));
    let near = felt(g, at);
    feel(g, Feel::Bare, None, near, 0., None, None);
    let bright = col(g).map(|v| (v * 1.5 + 0.2).min(1.));
    for i in 0..14 {
        let u = way(i * 2);
        if !open_at(&g.ter, &g.chunks[k], u) {
            continue;
        }
        let life = g.rng.range(0.5, 0.9);
        let v = u * g.rng.range(4., 9.) + v3(0., 3., 0.);
        particle(g, at + u * r, v, life, 0.3, bright, PKind::Spark, 14.);
    }
}
/// How strongly something at `at` is felt where you are.
fn felt(g: &Game, at: V3) -> f32 {
    clamp(1. - (at - crate::digger::here(g)).len() / 100., 0., 1.)
}
/// Ore's colour here: brighter than the place's rock.
pub fn col(g: &Game) -> [f32; 3] {
    let rock = crate::data::PALS[g.biome.i()].rock;
    rock.map(|v| (v * 1.4 + 0.12).min(1.))
}

/// One frame of the ore: what's been mined off it, what's been dug from round it, what falls.
pub fn step(g: &mut Game, dt: f32) {
    if g.chunks.is_empty() {
        return;
    }
    let you = crate::digger::here(g);
    for k in 0..g.chunks.len() {
        let c = &mut g.chunks[k];
        if let Some(s) = c.spot {
            let (was, now) = (c.left, g.crowd.spots[s].left);
            if was == c.size.ore() && now < was {
                // The first piece off it: what it sat in is a hollow now, not ground to be left
                // standing where it was as it shrinks.
                let (at, r) = (c.pos, c.r());
                if g.ter.dig(at, at, r * 0.9).0 > 0 {
                    crate::dig::shifted(g, at, r + 2., false);
                    crate::dig::replant(g, at, r + 2., false);
                }
            }
            g.chunks[k].left = now;
        }
        let c = &mut g.chunks[k];
        c.flash = (c.flash - dt).max(0.);
        if c.fall.is_some() {
            fall(g, k, dt);
            continue;
        }
        c.look_t -= dt;
        if c.look_t <= 0. {
            c.look_t = if (c.pos - you).len() < NEAR {
                LOOK_NEAR
            } else {
                LOOK_FAR
            };
            look(g, k, false);
        }
    }
    g.chunks.retain(|c| c.left > 0);
}
/// Chunk `k` falling: straight down, to the first ground under it. It lands with a thunk by its
/// size, and flattens who's there.
fn fall(g: &mut Game, k: usize, dt: f32) {
    let c = &mut g.chunks[k];
    let v = c.fall.unwrap_or(0.) + GRAV * dt;
    let r = c.r();
    let (from, to) = (c.pos.y, c.pos.y - v * dt);
    c.pos.y = to;
    c.fall = Some(v);
    let foot = |y: f32| v3(c.pos.x, y - r * 0.95, c.pos.z);
    if !g.ter.solid(foot(to)) && to > -200. {
        return;
    }
    // Set down on it.
    let (mut lo, mut hi) = (to, from);
    for _ in 0..5 {
        let m = (lo + hi) / 2.;
        if g.ter.solid(foot(m)) {
            lo = m;
        } else {
            hi = m;
        }
    }
    let c = &mut g.chunks[k];
    c.pos.y = hi;
    c.fall = None;
    c.look_t = 0.;
    let (at, size) = (c.pos, c.size);
    if let Some(s) = c.spot {
        g.crowd.spots[s].face = Some(at);
    }
    if v < 2. {
        return; // it only settled
    }
    let k = clamp(r / Size::Big.r(), 0.3, 1.) * clamp(v / 8., 0.4, 1.);
    g.sfx(Sfx::Drop(k), Some(at));
    let near = felt(g, at);
    feel(g, Feel::ChunkDrop, None, k * near, 0., None, None);
    crate::crowd::crush(g, at - v3(0., r * 0.8, 0.), r * 0.8);
    let dust = dust_col(g, 0.8);
    for i in 0..8 + 6 * size as usize {
        let a = i as f32 * 2.4;
        let u = v3(a.cos(), 0., a.sin());
        let v = u * g.rng.range(3., 7.) + v3(0., g.rng.range(0.5, 2.), 0.);
        let (life, s) = (g.rng.range(0.7, 1.3), g.rng.range(0.8, 1.6));
        let from = at - v3(0., r * 0.8, 0.) + u * (r * 0.7);
        particle(g, from, v, life, s, dust, PKind::Dust, -0.2);
    }
}
