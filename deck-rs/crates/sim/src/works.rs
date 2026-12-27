//! The factory city (docs/specs/27-the-factory-city.md): a test, on its own in Free Play. The
//! owner, 2026-12-26: "I would like the city to have some factorio elements of trying to optimize
//! producing parts for the demigods to optimize how fast you can make them."
//!
//! Metal runs from the furnace down pipes you lay, and a building must touch one. Each has a small
//! tank, and they fill in order along the pipe, the nearest the furnace first. Shops turn metal
//! into parts; four robots carry each to the temple; with a whole set there, the surgeon bolts a
//! demigod together. Posts take in the ore mined near them and send it home down the pipe.
//!
//! What it's short of is plain to see (`state_of`), and the game is fixing that. `print.rs` prints
//! what's placed, `crowd.rs` walks the robots; this decides who goes where.
use crate::city::{City, FURNACE_R};
use crate::crowd::{Job, Way, WALK};
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::mood::Act;
use crate::print::{self, Building, Kind, Plan, BED_Z, HOME_W, TEMPLE_HD, TEMPLE_R};
use crate::track::{self, Job as Do, Spot, Track};

/// How far from the furnace pipe goes (m), and a shop's or a post's metal. The numbers here are
/// starting values, for the owner to tune.
pub const LAY: f32 = 150.;
pub const SHOP_METAL: f32 = 20.;
/// Pipe: metal a metre, and how fast it's laid (m/s).
pub const PIPE_METAL: f32 = 0.1;
pub const LAY_V: f32 = 14.;
/// The shortest run between two corners (m).
const RUN_MIN: f32 = 5.;
/// A building's middle is this far from the pipe it stands beside, and takes metal from any
/// within `TOUCH`; two of them are at least `APART` from middle to middle.
pub const OFF: f32 = HOME_W / 2. + 1.6;
const TOUCH: f32 = OFF + 1.;
const APART: f32 = HOME_W + 1.4;
/// The most the ground may rise or fall across a building's spot (m).
const STEEP: f32 = 3.5;
/// The parts: how long each takes a shop (s) and the metal in it.
pub const PART_T: [f32; 3] = [30., 60., 30.];
pub const PART_METAL: [f32; 3] = [8., 24., 8.];
/// The finished parts a shop's door has room for, and the sets the temple has.
pub const DOOR: usize = 2;
pub const SETS: u32 = 3;
/// The robots it takes to carry one.
pub const CREW: usize = 4;
/// A post's robots go this far from it for ore (m), and it holds this much with its pipe broken.
pub const POST_R: f32 = 25.;
const POST_HOLDS: f32 = 10.;
/// The pieces of ore a robot brings a post at a time: it isn't far.
pub const HANDFUL: u32 = 2;
/// This many of its demigods stand about; for one more, the oldest marches off over the hills,
/// gone this far out (m).
pub const STAND: usize = 8;
const GONE_R: f32 = 420.;
/// Carriers kept back from mining for each shop, with no metal and with `RICH`; and with
/// `PLENTY`, nobody mines more. So they don't walk back and forth between the two.
const KEPT: [f32; 2] = [2.5, 10.];
const RICH: f32 = 200.;
const PLENTY: f32 = 400.;
/// Who does what is looked at this often (s).
const LOOK: f32 = 0.25;
/// A shop at work thumps this often (s), and smokes from here (off its middle, over its roof).
pub const BEAT: f32 = 1.5;
pub const STACK: V3 = V3 {
    x: -1.9,
    y: 2.4,
    z: -1.7,
};
/// Pipe is this thick (radius), and lies this high.
pub const PIPE_R: f32 = 0.6;
pub const PIPE_Y: f32 = 0.55;

/// What's in hand up at a factory city's surgeon, while something is (`Surgeon::build`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// A building (`Surgeon::choice`).
    #[default]
    Place,
    Pipe,
    /// What the surgeon rolls on, and where on it it stays (`track.rs`).
    Track,
    Stay,
}
/// A part of a demigod: `LEG`, `BODY`, or a weapon (`GUN` and which of its hardpoints).
pub const LEG: u8 = 0;
pub const BODY: u8 = 1;
pub const GUN: u8 = 2;
/// Which kind of shop makes a part (its place in `PART_T`).
fn shop_i(k: Kind) -> Option<usize> {
    match k {
        Kind::Legs => Some(0),
        Kind::Body => Some(1),
        Kind::Guns => Some(2),
        _ => None,
    }
}
/// How many of each part a demigod of kind `ch` is made of.
pub fn set_of(ch: Ch) -> Vec<u32> {
    let mut v = vec![geo_for(ch).n_legs as u32, 1];
    v.resize(2 + chassis(ch).hard.len(), 1);
    v
}

/// A corner or an end of pipe, and the run of it from the one before (`up`). The first is the
/// furnace.
#[derive(Clone, Debug)]
pub struct Node {
    pub pos: V3,
    pub up: usize,
    /// How much of its run is laid (m).
    pub laid: f32,
    /// Broken this far along, and how far into mending it (s).
    pub broken: Option<f32>,
    pub broke_at: f32,
    pub mend: f32,
    /// Taken up.
    pub gone: bool,
}
/// A part on its way to the temple: its robots are those with its number (`Bot::crew`).
#[derive(Clone, Debug)]
pub struct Haul {
    pub id: u32,
    pub part: u8,
    /// The shop it comes from.
    pub from: usize,
    pub at: V3,
    pub yaw: f32,
    /// Off the shop's door; and up on their backs.
    pub taken: bool,
    pub up: bool,
    pub way: Vec<V3>,
}
#[derive(Clone, Debug, Default)]
pub struct Works {
    pub nodes: Vec<Node>,
    /// How far along the pipe from the furnace each building takes its metal, and where it
    /// touches it; None, no metal gets to it.
    pub feed: Vec<Option<(f32, V3)>>,
    /// The parts at the temple.
    pub stock: Vec<u32>,
    pub hauls: Vec<Haul>,
    /// When its demigods were made.
    pub made_at: Vec<f32>,
    /// Those told to march off.
    pub leaving: Vec<MechId>,
    /// The surgeon's (`track.rs`): its track, where on it it stands, what it's to do in order,
    /// where it stays with nothing to do, and how much longer it's knocked out (s).
    pub track: Track,
    pub spot: Spot,
    pub queue: Vec<Do>,
    pub stay: Option<V3>,
    pub knocked: f32,
    /// What it's at or on its way to, the way there, and whether it's rolling.
    pub lead: Option<Do>,
    pub way: Vec<(usize, f32, f32)>,
    pub rolling: bool,
    /// Those come to break things, when the next do, and how many times they have.
    pub raiders: Vec<crate::track::Raider>,
    pub raid_next: f32,
    pub raid_n: u32,
    /// When the cockpit last said something was broken.
    pub said: f32,
    /// How much of the last while the temple has stood waiting for each part, and worked (last),
    /// in seconds that fade: what's holding it up (`short_of`).
    pub waits: Vec<f32>,
    look_t: f32,
    seq: u32,
    ground: Ground,
}

pub(crate) fn flat(a: V3, b: V3) -> f32 {
    hypot2(a.x - b.x, a.z - b.z)
}
/// The nearest point to `p` on the run from `a` to `b`: how far along it (m), and how far off.
pub(crate) fn along(a: V3, b: V3, p: V3) -> (f32, f32) {
    let (dx, dz) = (b.x - a.x, b.z - a.z);
    let len = hypot2(dx, dz).max(1e-3);
    let t = (((p.x - a.x) * dx + (p.z - a.z) * dz) / len).clamp(0., len);
    let k = t / len;
    (t, hypot2(p.x - a.x - dx * k, p.z - a.z - dz * k))
}
pub(crate) fn on_run(a: V3, b: V3, t: f32) -> V3 {
    a + (b - a) * (t / flat(a, b).max(1e-3))
}
impl Works {
    /// The runs of pipe: each one's number, where it starts and ends.
    pub fn runs(&self) -> impl Iterator<Item = (usize, V3, V3)> + '_ {
        (1..self.nodes.len())
            .filter(|&k| !self.nodes[k].gone)
            .map(|k| (k, self.nodes[self.nodes[k].up].pos, self.nodes[k].pos))
    }
    /// Whether nothing goes on from run `k`.
    pub fn is_end(&self, k: usize) -> bool {
        self.runs().all(|(j, ..)| self.nodes[j].up != k)
    }
    pub fn len_of(&self, k: usize) -> f32 {
        flat(self.nodes[self.nodes[k].up].pos, self.nodes[k].pos)
    }
    /// How far along the pipe from the furnace corner `k` is, if metal gets to it.
    pub fn reach(&self, k: usize) -> Option<f32> {
        if k == 0 {
            return Some(0.);
        }
        let n = &self.nodes[k];
        let len = self.len_of(k);
        if n.gone || n.broken.is_some() || n.laid < len - 1e-3 {
            return None;
        }
        Some(self.reach(n.up)? + len)
    }
    /// How far along run `k` metal gets.
    pub fn runs_to(&self, k: usize) -> f32 {
        let n = &self.nodes[k];
        match self.reach(n.up) {
            Some(_) => n.laid.min(n.broken.unwrap_or(f32::INFINITY)),
            None => 0.,
        }
    }
    /// How far along the pipe from the furnace something at `p` would take its metal, and where.
    pub fn feed_at(&self, p: V3) -> Option<(f32, V3)> {
        self.runs()
            .filter_map(|(k, a, b)| {
                let (t, off) = along(a, b, p);
                let ok = off < TOUCH && t <= self.runs_to(k) + 1e-3;
                Some((
                    self.reach(self.nodes[k].up).filter(|_| ok)? + t,
                    on_run(a, b, t),
                ))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }
    /// The nearest place on the pipe to `p` within `r`: its run, how far along, and where.
    pub fn pipe_near(&self, p: V3, r: f32) -> Option<(usize, f32, V3)> {
        self.runs()
            .map(|(k, a, b)| (k, along(a, b, p), a, b))
            .filter(|x| x.1 .1 < r)
            .min_by(|x, y| x.1 .1.total_cmp(&y.1 .1))
            .map(|(k, (t, _), a, b)| (k, t, on_run(a, b, t)))
    }
    /// How high a robot climbs to get over the pipe at `p`.
    pub fn climb(&self, p: V3) -> f32 {
        let top = PIPE_Y + PIPE_R;
        let over = |d: f32| top * (1. - ((d - 0.5).max(0.) / 1.6)).clamp(0., 1.);
        self.runs()
            .map(|(k, a, b)| {
                let (t, off) = along(a, b, p);
                if t > self.nodes[k].laid {
                    0.
                } else {
                    over(off)
                }
            })
            .fold(0., f32::max)
    }
    /// The parts of kind `p` at the temple and on their way there.
    fn coming(&self, p: u8) -> u32 {
        self.stock[p as usize] + self.hauls.iter().filter(|h| h.part == p).count() as u32
    }
}

// ---- Placing ----

/// The ground at a building's spot levelled, to the height of its middle.
pub fn level(g: &mut Game, pos: V3) -> V3 {
    let y = g.ter.height(pos.x, pos.z);
    let (flat_r, out) = (HOME_W * 0.72, HOME_W * 0.72 + 5.);
    g.ter.level(
        (pos.x - out, pos.z - out),
        (pos.x + out, pos.z + out),
        |x, z, undug| {
            let r = hypot2(x - pos.x, z - pos.z);
            let t = smooth(((r - flat_r) / (out - flat_r)).clamp(0., 1.));
            (r < out).then(|| (lerp(y, undug, t), None))
        },
    );
    v3(pos.x, g.ter.height(pos.x, pos.z), pos.z)
}
/// A patch of ore's ground, level enough to build a post in the middle of: flat, and graded back
/// to the land round it.
pub fn shelf(g: &mut Game, at: V3) {
    const FLAT: f32 = 27.;
    const OUT: f32 = 60.;
    let y = g.ter.height(at.x, at.z);
    let (lo, hi) = ((at.x - OUT, at.z - OUT), (at.x + OUT, at.z + OUT));
    g.ter.level(lo, hi, |x, z, undug| {
        let r = hypot2(x - at.x, z - at.z);
        let t = smooth(((r - FLAT) / (OUT - FLAT)).clamp(0., 1.));
        (r < OUT).then(|| (lerp(y, undug, t), None))
    });
}
/// How far `p` is outside the temple's floor (its court and the way out of its gate).
pub(crate) fn off_temple(t: &Building, p: V3) -> f32 {
    let l = crate::homes::local(t, p);
    let (x, z) = (l.x.abs() - TEMPLE_R, (l.z - 5.).abs() - (TEMPLE_HD + 5.));
    if x < 0. && z < 0. {
        x.max(z)
    } else {
        hypot2(x.max(0.), z.max(0.))
    }
}
/// Whether something `r` across can stand at `p`: clear of the furnace, the yard, the temple and
/// the other buildings.
fn clear(g: &Game, c: usize, p: V3, r: f32) -> bool {
    let city = &g.cities[c];
    let yard = g.crowd.camps[city.camp].pos;
    let up = |b: &&Building| b.storeys > 0 || b.lost > 0;
    flat(p, city.pos) > FURNACE_R + 3. + r
        && flat(p, yard) > 4. + r
        && city.buildings.iter().filter(up).all(|b| match b.kind {
            Kind::Temple => off_temple(b, p) > r + 3., // (room to get round it)
            _ => flat(b.pos, p) > r + APART / 2.,
        })
        && !on_ore(g, c, p, r)
}
/// Whether a chunk of ore lying out is within `r` of `p`.
pub(crate) fn on_ore(g: &Game, c: usize, p: V3, r: f32) -> bool {
    let near = |k: &&crate::ore::Chunk| flat(k.pos, g.cities[c].pos) < LAY + 20. && k.left > 0;
    let out = |k: &crate::ore::Chunk| g.ter.height(k.pos.x, k.pos.z) < k.pos.y + k.r();
    let chunks = g.chunks.iter().filter(near);
    chunks
        .filter(|k| out(k))
        .any(|k| flat(k.pos, p) < r + k.r())
}
fn steep(g: &Game, p: V3) -> bool {
    let w = HOME_W * 0.6;
    let h =
        [(-w, -w), (-w, w), (w, -w), (w, w), (0., 0.)].map(|(x, z)| g.ter.height(p.x + x, p.z + z));
    let (lo, hi) = h
        .iter()
        .fold((f32::MAX, f32::MIN), |a, &y| (a.0.min(y), a.1.max(y)));
    hi - lo > STEEP
}
/// Where `kind` would go, nearest `at`: a storey on a home there with room for one, or beside the
/// nearest pipe, clear of what's there.
pub fn plan(g: &Game, c: usize, kind: Kind, at: V3) -> Option<Plan> {
    let city = &g.cities[c];
    let w = city.works.as_ref()?;
    if kind == Kind::Home {
        let room = |b: &Building| b.kind == kind && b.storeys > 0 && b.storeys < print::most(b);
        let near = (0..city.buildings.len())
            .filter(|&b| room(&city.buildings[b]) && flat(city.buildings[b].pos, at) < HOME_W * 0.7)
            .min_by(|&a, &b| {
                let d = |b: usize| flat(city.buildings[b].pos, at);
                d(a).total_cmp(&d(b))
            });
        if let Some(b) = near {
            return Some(Plan::Storey { b });
        }
    }
    let mut best: Option<(f32, V3, f32)> = None;
    for (_, a, b) in w.runs() {
        let len = flat(a, b);
        let d = (b - a) * (1. / len.max(1e-3));
        let (t0, _) = along(a, b, at);
        for side in [-1., 1.] {
            let n = v3(d.z, 0., -d.x) * side;
            // The nearest clear place along it, either way.
            const STEP: f32 = 0.7;
            for k in 0..(len / STEP) as i32 * 2 {
                let t = t0 + STEP * ((k + 1) / 2) as f32 * if k % 2 == 0 { 1. } else { -1. };
                if t < 0. || t > len {
                    continue;
                }
                let p = a + d * t + n * OFF;
                let far = flat(p, at);
                if best.is_some_and(|x| far >= x.0) {
                    if (t - t0).abs() > 40. {
                        break;
                    }
                    continue;
                }
                let on_pipe = |(_, a, b): (usize, V3, V3)| along(a, b, p).1 < OFF - 0.3;
                let by = OFF - PIPE_R + track::WIDE / 2.;
                let on_track = |(_, a, b): (usize, V3, V3)| along(a, b, p).1 < by;
                let free = !w.runs().any(on_pipe) && !w.track.runs().any(on_track);
                if free && w.track.covers(p) && clear(g, c, p, APART / 2.) && !steep(g, p) {
                    best = Some((far, p, n.x.atan2(n.z)));
                }
            }
        }
    }
    best.map(|(_, p, yaw)| Plan::Spot {
        kind,
        pos: v3(p.x, g.ter.height(p.x, p.z), p.z),
        yaw,
    })
}
/// Where pipe would start from, nearest `at`: a place on a run (its number and how far along), or
/// the furnace (0).
pub fn start_at(g: &Game, c: usize, at: V3) -> Option<(usize, f32, V3)> {
    let city = &g.cities[c];
    let w = city.works.as_ref()?;
    let near = w.pipe_near(at, f32::INFINITY);
    let off = (flat(at, city.pos) - FURNACE_R).max(0.);
    match near {
        Some(n) if flat(n.2, at) <= off && flat(n.2, city.pos) > FURNACE_R + 2. => Some(n),
        _ => Some((0, 0., city.pos)),
    }
}
/// Where a run from `from` toward `at` can end: as far as pipe goes, and not through a building;
/// None, it can't.
pub fn run_to(g: &Game, c: usize, from: V3, at: V3) -> Option<V3> {
    let city = &g.cities[c];
    let (o, d) = (city.pos, flat(at, city.pos));
    let k = (LAY / d.max(1e-3)).min(1.);
    let at = v3(o.x + (at.x - o.x) * k, 0., o.z + (at.z - o.z) * k);
    let len = flat(from, at);
    let from_furnace = flat(from, o) < 1.;
    if len < RUN_MIN + if from_furnace { FURNACE_R } else { 0. } {
        return None;
    }
    let up = |b: &&Building| b.storeys > 0 || b.lost > 0;
    let through = |b: &Building| match b.kind {
        Kind::Temple => {
            let n = (len / 2.) as usize + 1;
            (0..=n).any(|i| off_temple(b, from + (at - from) * (i as f32 / n as f32)) < 1.)
        }
        _ => along(from, at, b.pos).1 < HOME_W / 2. + 0.9,
    };
    // (from the furnace it comes out of its foot; from anywhere else it goes round it)
    let furnace = !from_furnace && along(from, at, o).1 < FURNACE_R + 2.;
    // (over ore is all right, or a ring of it would keep a post out)
    if furnace || city.buildings.iter().filter(up).any(through) {
        return None;
    }
    // Where the surgeon can get at all of it, and across its track, not along it.
    let w = city.works.as_ref()?;
    if !w.track.covers(from) {
        return None;
    }
    let n = len.ceil() as usize;
    let step = |i: usize| len * i as f32 / n as f32;
    let short = (0..=n).find(|&i| !w.track.covers(on_run(from, at, step(i))));
    let (at, len) = match short {
        Some(i) => (on_run(from, at, step(i - 1)), step(i - 1)),
        None => (at, len),
    };
    if len < RUN_MIN {
        return None;
    }
    let wide = track::WIDE / 2. + 1.;
    if w.track
        .runs()
        .any(|(_, p, q)| track::on_top(from, at, p, q, wide, 16.))
    {
        return None;
    }
    Some(v3(at.x, g.ter.height(at.x, at.z), at.z))
}
/// Pipe laid from `start` (`start_at`) to `to`. The corner it ends at.
pub fn lay(g: &mut Game, c: usize, start: (usize, f32, V3), to: V3) -> usize {
    let w = g.cities[c].works.as_mut().unwrap();
    let (k, t, at) = start;
    let mut up = 0;
    if k > 0 {
        let len = w.len_of(k);
        up = if t > len - 1. {
            k
        } else if t < 1. {
            w.nodes[k].up
        } else {
            // A corner put in the run there; the rest of it goes on from that.
            let n = w.nodes[k].clone();
            let cut = |x: f32| (x < t).then_some(x);
            w.nodes.push(Node {
                pos: at,
                up: n.up,
                laid: n.laid.min(t),
                broken: n.broken.and_then(cut),
                ..n
            });
            let mid = w.nodes.len() - 1;
            let rest = &mut w.nodes[k];
            rest.up = mid;
            rest.laid = (rest.laid - t).max(0.);
            rest.broken = rest.broken.filter(|&x| x >= t).map(|x| x - t);
            // Its jobs are the two halves'.
            if let Some(i) = w.queue.iter().position(|q| *q == Do::Pipe(k)) {
                w.queue.insert(i, Do::Pipe(mid));
            }
            if w.nodes[mid].broken.is_some() {
                for q in w.queue.iter_mut().filter(|q| **q == Do::MendPipe(k)) {
                    *q = Do::MendPipe(mid);
                }
            }
            mid
        };
    }
    w.nodes.push(Node {
        pos: to,
        up,
        laid: 0.,
        broken: None,
        broke_at: 0.,
        mend: 0.,
        gone: false,
    });
    let k = w.nodes.len() - 1;
    track::push(w, Do::Pipe(k));
    k
}
/// A with pipe in hand: the first starts it, from the pipe there or the furnace; each after lays a
/// run to where you point and goes on from there. Whether it did anything.
pub fn press_pipe(g: &mut Game, c: usize) -> bool {
    let s = &g.cities[c].surgeon;
    let at = s.cursor;
    let next = match s.from {
        None => start_at(g, c, at),
        Some(from) => run_to(g, c, from.2, at).map(|to| {
            let k = lay(g, c, from, to);
            (k, g.cities[c].works.as_ref().unwrap().len_of(k), to)
        }),
    };
    if next.is_none() {
        return false;
    }
    g.cities[c].surgeon.from = next;
    true
}
/// The same with track in hand.
pub fn press_track(g: &mut Game, c: usize) -> bool {
    let s = &g.cities[c].surgeon;
    let at = s.cursor;
    let next = match s.from {
        None => track::start_at(g, c, at),
        Some(from) => track::run_to(g, c, from.2, at).and_then(|to| {
            track::lay(g, c, from, to);
            track::start_at(g, c, to)
        }),
    };
    if next.is_none() {
        return false;
    }
    g.cities[c].surgeon.from = next;
    true
}
/// Something that can be taken away: a building, an end run of pipe, or track the rest does
/// without.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gone {
    Building(usize),
    Pipe(usize),
    Track(usize),
}
/// Takes `what` away and gives back all its metal: trying things is free.
pub fn remove(g: &mut Game, c: usize, what: Gone) {
    let city = &mut g.cities[c];
    let w = city.works.as_mut().unwrap();
    let (back, at) = match what {
        Gone::Pipe(k) => {
            w.nodes[k].gone = true;
            (w.nodes[k].laid * PIPE_METAL, w.nodes[k].pos)
        }
        Gone::Track(k) => {
            w.track.runs[k].gone = true;
            (w.track.runs[k].laid * track::METAL, w.track.head(k))
        }
        Gone::Building(b) => {
            let bd = &mut city.buildings[b];
            let mut m = bd.printed * bd.kind.cost() + bd.tank;
            if let Some(i) = shop_i(bd.kind) {
                m += PART_METAL[i] * (bd.making / PART_T[i] + bd.out.len() as f32);
            }
            bd.set_storeys(0);
            (bd.printed, bd.making, bd.tank, bd.lost) = (0., 0., 0., 0);
            (bd.part, bd.hurt_at) = (None, f32::INFINITY);
            bd.out.clear();
            w.hauls.retain(|h| h.from != b || h.taken);
            (m, bd.pos)
        }
    };
    city.furnace.metal += back;
    g.sfx(Sfx::Cut, Some(at));
}

// ---- Getting about ----

/// Where a robot can walk: squares `CELL` across, round the city, those with a building on them
/// left out. Worked out again when a building goes up or comes down.
#[derive(Clone, Debug, Default)]
struct Ground {
    key: u32,
    shut: Vec<bool>,
}
const CELL: f32 = 2.;
const N: usize = 190;
impl Ground {
    fn at(o: V3, p: V3) -> Option<(usize, usize)> {
        let f = |v: f32| (v / CELL + N as f32 / 2.).floor();
        let (i, k) = (f(p.x - o.x), f(p.z - o.z));
        let ok = |v: f32| v >= 0. && v < N as f32;
        (ok(i) && ok(k)).then_some((i as usize, k as usize))
    }
    fn mid(o: V3, i: usize, k: usize) -> V3 {
        let f = |v: usize| (v as f32 + 0.5 - N as f32 / 2.) * CELL;
        v3(o.x + f(i), 0., o.z + f(k))
    }
}
fn key_of(city: &City) -> u32 {
    city.buildings.iter().fold(1, |h: u32, b| {
        let up = b.printed > 0.;
        (h ^ b.pos.x.to_bits() ^ u32::from(up)).wrapping_mul(0x0100_0193)
    })
}
/// Whether a robot at `p` is in a building's way.
fn in_way(city: &City, p: V3) -> bool {
    if flat(p, city.pos) < crate::city::RAMP_R + 1. {
        return true;
    }
    city.buildings.iter().filter(|b| b.printed > 0.).any(|b| {
        if flat(p, b.pos) > TEMPLE_R * 1.6 {
            return false;
        }
        let l = crate::homes::local(b, p);
        match b.kind {
            Kind::Temple => l.x.abs() < TEMPLE_R + 1. && l.z.abs() < TEMPLE_HD + 1.,
            _ => l.x.abs().max(l.z.abs()) < HOME_W / 2. + 0.8,
        }
    })
}
fn survey(city: &mut City) {
    let key = key_of(city);
    if city.works.as_ref().is_none_or(|w| w.ground.key == key) {
        return;
    }
    let shut = (0..N * N)
        .map(|i| in_way(city, Ground::mid(city.pos, i % N, i / N)))
        .collect();
    let w = city.works.as_mut().unwrap();
    w.ground = Ground { key, shut };
}
/// The way over the ground from `from` to `to`, round the buildings: straight, if nothing's
/// between, else the shortest.
pub fn path(g: &Game, c: usize, from: V3, to: V3) -> Vec<V3> {
    let city = &g.cities[c];
    let Some(w) = city.works.as_ref().filter(|w| !w.ground.shut.is_empty()) else {
        return vec![to];
    };
    let o = city.pos;
    let shut = |p: V3| Ground::at(o, p).is_some_and(|(i, k)| w.ground.shut[k * N + i]);
    // (either end may be up against a building: only what's between them counts)
    let sees = |a: V3, b: V3| {
        let len = flat(a, b);
        let n = (len / 1.) as usize + 1;
        (0..=n).all(|i| {
            let p = a + (b - a) * (i as f32 / n as f32);
            flat(p, from) < 2.5 || flat(p, to) < 2.5 || !shut(p)
        })
    };
    if sees(from, to) {
        return vec![to];
    }
    let (Some(s), Some(e)) = (Ground::at(o, from), Ground::at(o, to)) else {
        return vec![to];
    };
    let id = |p: (usize, usize)| p.1 * N + p.0;
    let far = |p: usize| {
        let (x, z) = ((p % N) as f32 - e.0 as f32, (p / N) as f32 - e.1 as f32);
        hypot2(x, z)
    };
    let mut cost = vec![f32::INFINITY; N * N];
    let mut prev = vec![usize::MAX; N * N];
    let mut open = std::collections::BinaryHeap::new();
    // (the heap's largest first, so the shortest is the largest of the negatives, in whole parts)
    let rank = |f: f32| -((f * 1000.) as i64);
    cost[id(s)] = 0.;
    open.push((rank(far(id(s))), id(s)));
    while let Some((_, p)) = open.pop() {
        if p == id(e) {
            break;
        }
        let (i, k) = ((p % N) as i32, (p / N) as i32);
        for (di, dk) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let (x, z) = (i + di, k + dk);
            if x < 0 || z < 0 || x >= N as i32 || z >= N as i32 {
                continue;
            }
            let q = z as usize * N + x as usize;
            let m = Ground::mid(o, x as usize, z as usize);
            let near = flat(m, from) < 2.5 || flat(m, to) < 2.5;
            if w.ground.shut[q] && !near {
                continue;
            }
            let new = cost[p] + hypot2(di as f32, dk as f32);
            if new < cost[q] - 1e-4 {
                (cost[q], prev[q]) = (new, p);
                open.push((rank(new + far(q)), q));
            }
        }
    }
    if prev[id(e)] == usize::MAX {
        return vec![to]; // shut in: through it, rather than stand there
    }
    let mut back = vec![to];
    let mut p = prev[id(e)];
    while p != usize::MAX && p != id(s) {
        back.push(Ground::mid(o, p % N, p / N));
        p = prev[p];
    }
    back.reverse();
    // Pulled straight: on to the furthest it can see.
    let mut out = vec![];
    let (mut at, mut i) = (from, 0);
    while i < back.len() {
        let mut j = back.len() - 1;
        while j > i && !sees(at, back[j]) {
            j -= 1;
        }
        at = back[j];
        out.push(at);
        i = j + 1;
    }
    out
}
fn ways(g: &Game, c: usize, from: V3, to: V3) -> Vec<Way> {
    let on = |p: V3| v3(p.x, g.ter.height(p.x, p.z), p.z);
    path(g, c, from, to)
        .into_iter()
        .map(|p| Way {
            at: on(p),
            under: false,
        })
        .collect()
}
/// In front of a shop's or a post's door; the `k`th place by it.
pub fn door(bd: &Building, k: usize) -> V3 {
    let x = if k == 0 { -1.7 } else { 1.7 };
    crate::homes::world(bd, v3(x, 0., HOME_W / 2. + 2.))
}
/// Where parts from `from` are put down at the temple: beside it, by the bed, on the nearer side.
/// The gate is the new demigod's.
pub fn dock(bd: &Building, from: V3) -> V3 {
    let side = if crate::homes::local(bd, from).x < 0. {
        -1.
    } else {
        1.
    };
    crate::homes::world(bd, v3(side * (TEMPLE_R + 2.2), 0., BED_Z))
}
/// Where the `k`th of a crew walks, about what they carry.
fn slot(h: &Haul, k: usize) -> V3 {
    let (x, z) = [(-0.8, 1.2), (0.8, 1.2), (-0.8, -1.2), (0.8, -1.2)][k % CREW];
    let (s, c) = (h.yaw.sin(), h.yaw.cos());
    h.at + v3(c * x + s * z, 0., -s * x + c * z)
}

// ---- Running it ----

/// The track a factory city starts with, off its middle: beside its first pipe.
const START: [(f32, f32); 2] = [(8., 13.), (48., 13.)];
/// A factory city's start: the temple, a run of pipe, and four homes beside it, all standing, and
/// the surgeon on its track.
pub fn first(g: &mut Game, c: usize) {
    let kind = g.cities[c].kind;
    let o = g.cities[c].pos;
    g.cities[c].works = Some(Box::new(Works {
        nodes: vec![Node {
            pos: o,
            up: 0,
            laid: 0.,
            broken: None,
            broke_at: 0.,
            mend: 0.,
            gone: false,
        }],
        stock: vec![0; set_of(kind).len()],
        track: Track {
            joints: START.map(|(x, z)| o + v3(x, 0., z)).to_vec(),
            runs: vec![track::Run {
                a: 0,
                b: 1,
                laid: START[1].0 - START[0].0,
                ..Default::default()
            }],
        },
        spot: Spot { run: 0, t: 14. },
        raid_next: f32::INFINITY,
        said: f32::NEG_INFINITY,
        waits: vec![0.; set_of(kind).len() + 1],
        ..Default::default()
    }));
    // The surgeon on it.
    let w = g.cities[c].works.as_ref().unwrap();
    let base = w.track.high(&g.ter, w.spot);
    let s = &mut g.cities[c].surgeon;
    s.base = base;
    for (k, a) in s.arms.iter_mut().enumerate() {
        a.tip = track::rest(base, k);
    }
    if let Some(p) = print::plan(g, c, Kind::Temple, V3::ZERO) {
        print::place(g, c, p);
    }
    let end = o + v3(40., 0., 0.);
    let k = lay(
        g,
        c,
        (0, 0., o),
        v3(end.x, g.ter.height(end.x, end.z), end.z),
    );
    let w = g.cities[c].works.as_mut().unwrap();
    w.nodes[k].laid = w.len_of(k);
    for (x, z) in [(20., -5.), (20., 5.), (29., -5.), (29., 5.)] {
        if let Some(p) = plan(g, c, Kind::Home, o + v3(x, 0., z)) {
            print::place(g, c, p);
        }
    }
    for b in g.cities[c].buildings.iter_mut() {
        b.printed = b.storeys as f32;
    }
    // (all there already: nothing for the surgeon to do)
    if let Some(w) = g.cities[c].works.as_mut() {
        w.queue.clear();
    }
}

/// A frame of a factory city.
pub fn step(g: &mut Game, c: usize, dt: f32) {
    survey(&mut g.cities[c]);
    pipes(g, c);
    feeds(&mut g.cities[c]);
    shops(g, c, dt);
    homes(g, c, dt);
    crews(g, c, dt);
    smoke(g, c, dt);
    waits(&mut g.cities[c], dt);
    track::raids(g, c, dt);
    let w = g.cities[c].works.as_mut().unwrap();
    w.look_t -= dt;
    if w.look_t <= 0. {
        w.look_t = LOOK;
        crew_up(g, c);
        send(g, c);
        mine(g, c);
        gather(g, c);
        march(g, c);
    }
}
/// Feet break pipe, and running into a leg breaks track.
fn pipes(g: &mut Game, c: usize) {
    // Feet coming down on it, going too fast to be careful.
    let mut feet: Vec<V3> = vec![];
    let mut bodies: Vec<(V3, f32)> = vec![];
    for m in g.mechs.iter().filter(|m| m.alive && !m.gone) {
        if !crate::wreck::careful_at(m, m.speed.abs()) {
            let down = m.feet.iter().take(m.geo.n_legs).filter(|f| !f.lifted);
            feet.extend(down.map(|f| f.pos));
            if !m.air {
                bodies.push((m.pos(), m.radius()));
            }
        }
    }
    let o = g.cities[c].pos;
    let now = g.time;
    let w = g.cities[c].works.as_mut().unwrap();
    let mut broke = track::barge(w, &bodies, now);
    let line = if broke.is_empty() {
        names::PIPE_BROKEN
    } else {
        names::TRACK_BROKEN
    };
    for k in 1..w.nodes.len() {
        if w.nodes[k].gone || w.nodes[k].broken.is_some() {
            continue;
        }
        let (a, b) = (w.nodes[w.nodes[k].up].pos, w.nodes[k].pos);
        let n = &mut w.nodes[k];
        for f in &feet {
            let (t, off) = along(a, b, *f);
            // (inside the furnace's foot there's no pipe to step on)
            if off < 1.6 && t < n.laid && flat(*f, o) > FURNACE_R + 1. {
                (n.broken, n.broke_at, n.mend) = (Some(t), now, 0.);
                broke.push(*f);
                break;
            }
        }
    }
    if !broke.is_empty() {
        track::tell(g, c, line);
    }
    for at in broke {
        let near = 1. - ((at - g.eye).len() / 120.).min(1.);
        feel(g, Feel::StoreyDown, None, 0.5 * near, 0., None, Some(at));
        g.sfx(Sfx::Crunch(0.5), Some(at));
        crate::effects::explode(g, at + v3(0., 0.6, 0.), false);
    }
}
fn feeds(city: &mut City) {
    let w = city.works.as_mut().unwrap();
    w.feed = city.buildings.iter().map(|b| w.feed_at(b.pos)).collect();
}
/// Whether a shop, a home or a post is up and whole enough to work.
fn works(bd: &Building) -> bool {
    bd.storeys > 0 && !bd.waiting() && bd.lost == 0
}
/// The metal set aside for what the arms are printing and the pipe being laid: what you place comes
/// before what the shops would take, or a busy city never grows.
fn owed(city: &City) -> f32 {
    track::owed(city)
}
/// Everything's tank filled, the nearest the furnace first; every shop works on its part.
fn shops(g: &mut Game, c: usize, dt: f32) {
    let room = crate::factory::room(g, c) > crate::factory::people(g, c);
    let mut made: Vec<V3> = vec![];
    let mut thumps: Vec<(u8, V3)> = vec![];
    let kept = owed(&g.cities[c]);
    let City {
        buildings,
        works: w,
        furnace,
        flame,
        ..
    } = &mut g.cities[c];
    let w = w.as_mut().unwrap();
    let mut order: Vec<usize> = (0..buildings.len())
        .filter(|&b| w.feed[b].is_some())
        .collect();
    let far = |b: usize| w.feed[b].map_or(0., |f| f.0);
    order.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
    for &b in &order {
        let bd = &mut buildings[b];
        if !works(bd) {
            continue;
        }
        if bd.kind == Kind::Post {
            // Its ore goes home.
            if bd.tank > 0. {
                furnace.metal += bd.tank;
                furnace.fed += bd.tank;
                (furnace.flare, bd.tank) = (furnace.flare.max(0.5), 0.);
            }
            continue;
        }
        let want = match shop_i(bd.kind) {
            Some(i) if bd.part.is_some() || bd.out.len() < DOOR => PART_METAL[i],
            _ if bd.kind == Kind::Home && room => crate::factory::CULTIST_METAL,
            _ => 0.,
        };
        if !flame.out() {
            let m = (want - bd.tank).min(furnace.metal - kept).max(0.);
            bd.tank += m;
            furnace.metal -= m;
        }
    }
    // What a weapon shop makes next: the one the temple will be shortest of.
    let mut on_way: Vec<u32> = (0..w.stock.len() as u8).map(|p| w.coming(p)).collect();
    for (b, bd) in buildings.iter().enumerate() {
        let going = w.hauls.iter().filter(|h| h.from == b && !h.taken).count();
        for &p in bd.out.iter().skip(going).chain(&bd.part) {
            on_way[p as usize] += 1;
        }
    }
    for bd in buildings.iter_mut() {
        let Some(i) = shop_i(bd.kind).filter(|_| works(bd)) else {
            continue;
        };
        if bd.part.is_none() && bd.out.len() < DOOR && bd.tank > 0. {
            let p = match bd.kind {
                Kind::Legs => LEG,
                Kind::Body => BODY,
                _ => (GUN..on_way.len() as u8)
                    .min_by_key(|&p| on_way[p as usize])
                    .unwrap_or(GUN),
            };
            on_way[p as usize] += 1;
            (bd.part, bd.making) = (Some(p), 0.);
        }
        let Some(p) = bd.part else { continue };
        // As fast as its metal lasts.
        let rate = PART_METAL[i] / PART_T[i];
        let t = dt.min(bd.tank / rate);
        bd.tank -= t * rate;
        let beat = |t: f32| (t / BEAT) as u32;
        let was = beat(bd.making);
        bd.making += t;
        if beat(bd.making) != was {
            thumps.push((i as u8, bd.pos));
        }
        if bd.making >= PART_T[i] - 1e-3 {
            (bd.part, bd.making) = (None, 0.);
            bd.out.push(p);
            made.push(bd.pos);
        }
    }
    for (i, at) in thumps {
        g.sfx(Sfx::Shop(i), Some(at));
    }
    for at in made {
        let near = 1. - ((at - g.eye).len() / 90.).min(1.);
        g.sfx(Sfx::Raise(0.5), Some(at));
        feel(g, Feel::Raise, None, 0.4 * near, 0., None, None);
    }
}
/// Smoke from every shop at work; steam and sparks where pipe is broken. Particles only, off no
/// dice of the game's.
fn smoke(g: &mut Game, c: usize, dt: f32) {
    let frame = (g.time / dt.max(1e-4)).round() as usize;
    let eye = g.eye;
    let near = |p: V3| (p - eye).len() < crate::wreck::SMOKE_FAR;
    let city = &g.cities[c];
    let mut out: Vec<(V3, V3, f32, f32, [f32; 3], PKind)> = vec![];
    for (b, bd) in city.buildings.iter().enumerate() {
        let busy = bd.part.is_some() && bd.tank > 1e-3 && works(bd) && bd.kind != Kind::Post;
        if !busy || !(frame + b * 5).is_multiple_of(18) || !near(bd.pos) {
            continue;
        }
        let k = (frame / 18 + b) as f32;
        let at = crate::homes::world(bd, STACK + v3(0., bd.height(), 0.));
        let v = v3((k * 2.4).sin() * 0.4 + 0.5, 2.6, (k * 1.7).cos() * 0.4);
        let grey = 0.42 + 0.08 * (k * 3.1).sin();
        out.push((
            at,
            v,
            2.6,
            0.9,
            [grey, grey * 0.96, grey * 0.94],
            PKind::Smoke,
        ));
    }
    let w = city.works.as_ref().unwrap();
    for (k, a, b) in w.runs() {
        let Some(t) = w.nodes[k].broken else { continue };
        if !(frame + k).is_multiple_of(6) {
            continue;
        }
        let mut p = on_run(a, b, t);
        p.y = g.ter.height(p.x, p.z) + PIPE_Y;
        if !near(p) {
            continue;
        }
        let j = (frame / 6 + k) as f32;
        let v = v3((j * 2.4).sin() * 1.5, 3.4, (j * 2.4).cos() * 1.5);
        out.push((p, v, 1.4, 0.8, [0.8, 0.78, 0.76], PKind::Smoke));
        let v = v3((j * 5.1).sin() * 4., 6., (j * 3.3).cos() * 4.);
        out.push((p, v, 0.7, 0.3, [1., 0.6, 0.15], PKind::Spark));
    }
    for (p, v, life, size, col, kind) in out {
        let grav = if kind == PKind::Spark { 14. } else { 0. };
        crate::effects::particle(g, p, v, life, size, col, kind, grav);
    }
}
/// Homes make robots while there's room for them, as in any city, from the metal in their tanks.
fn homes(g: &mut Game, c: usize, dt: f32) {
    let mut room = crate::factory::room(g, c).saturating_sub(crate::factory::people(g, c));
    let camp = g.cities[c].camp;
    for b in 0..g.cities[c].buildings.len() {
        let bd = &mut g.cities[c].buildings[b];
        if bd.kind != Kind::Home || !works(bd) || room == 0 {
            if bd.kind == Kind::Home {
                bd.making = 0.;
            }
            continue;
        }
        if bd.tank < crate::factory::CULTIST_METAL - 1e-3 {
            continue;
        }
        bd.making += dt;
        if bd.making < crate::factory::CULTIST_T {
            continue;
        }
        (bd.making, bd.tank) = (0., 0.);
        let at = crate::homes::world(bd, v3(0., 0., HOME_W / 2. + 1.));
        crate::crowd::born(g, camp, at);
        let bt = g.crowd.bots.last_mut().unwrap();
        (bt.job, bt.t) = (Job::Idle, 0.5);
        bt.route.clear();
        room -= 1;
    }
}
fn camp_of(g: &Game, c: usize) -> usize {
    g.cities[c].camp
}
/// The nearest idle robot of city `c` to `at`.
fn idle(g: &Game, c: usize, at: V3) -> Option<usize> {
    let camp = camp_of(g, c);
    let free = |b: &crate::crowd::Bot| {
        let spare = b.job == Job::Idle || (b.job == Job::Home && !b.carry && b.post.is_none());
        b.camp == camp && spare && b.crew.is_none() && b.haul.is_none() && b.act.free()
    };
    (0..g.crowd.bots.len())
        .filter(|&k| free(&g.crowd.bots[k]))
        .min_by(|&a, &b| {
            let d = |k: usize| flat(g.crowd.bots[k].pos, at);
            d(a).total_cmp(&d(b))
        })
}
/// The crew of haul `id`, as they stand in it.
fn crew(g: &Game, id: u32) -> Vec<usize> {
    (0..g.crowd.bots.len())
        .filter(|&k| g.crowd.bots[k].crew == Some(id) && g.crowd.bots[k].job == Job::Crew)
        .collect()
}
/// Parts short of a full crew get the nearest idle robots, the oldest first. Whether all have one.
fn crew_up(g: &mut Game, c: usize) -> bool {
    let n = g.cities[c].works.as_ref().unwrap().hauls.len();
    for i in 0..n {
        let h = g.cities[c].works.as_ref().unwrap().hauls[i].clone();
        for k in crew(g, h.id).len()..CREW {
            let Some(b) = idle(g, c, h.at) else {
                return false;
            };
            let way = ways(g, c, g.crowd.bots[b].pos, slot(&h, k));
            let bt = &mut g.crowd.bots[b];
            (bt.crew, bt.job, bt.route, bt.step) = (Some(h.id), Job::Crew, way, 0);
            (bt.spot, bt.post) = (None, None);
        }
    }
    true
}
/// Every part at a door the temple has room for is sent for, one crew at a time.
fn send(g: &mut Game, c: usize) {
    let need = set_of(g.cities[c].kind);
    let Some(t) = print::temple(g, c) else { return };
    // The sets are kept level: the part the temple has the least of (for its set) first.
    loop {
        let city = &g.cities[c];
        let w = city.works.as_ref().unwrap();
        let mut best: Option<(f32, usize, u8, usize)> = None;
        for (b, bd) in city.buildings.iter().enumerate() {
            let going = w.hauls.iter().filter(|h| h.from == b && !h.taken).count();
            let Some(&p) = bd.out.get(going) else {
                continue;
            };
            let (have, set) = (w.coming(p), need[p as usize]);
            let short = have as f32 / set as f32;
            if have < set * SETS && best.is_none_or(|x| short < x.0) {
                best = Some((short, b, p, going));
            }
        }
        let Some((_, b, part, k)) = best else { return };
        if !crew_up(g, c) || idle(g, c, g.cities[c].buildings[b].pos).is_none() {
            return;
        }
        let bd = &g.cities[c].buildings[b];
        let (at, yaw) = (door(bd, k), bd.yaw);
        let way = path(g, c, at, dock(&g.cities[c].buildings[t], at));
        let w = g.cities[c].works.as_mut().unwrap();
        w.seq += 1;
        w.hauls.push(Haul {
            id: w.seq,
            part,
            from: b,
            at,
            yaw,
            taken: false,
            up: false,
            way,
        });
    }
}
/// The way out of the temple's gate is this wide either side, and goes on this far past it (m):
/// nobody stands about there.
const OUT_W: f32 = 11.;
const OUT_L: f32 = 45.;
/// Whether `p` is on the way out of temple `t`'s gate.
fn way_out(t: &Building, p: V3) -> bool {
    let l = crate::homes::local(t, p);
    l.x.abs() < OUT_W && l.z > 0. && l.z < TEMPLE_HD + OUT_L
}
/// Every crew: gathered round its part, they lift it, and carry it to the temple.
fn crews(g: &mut Game, c: usize, dt: f32) {
    let mut done = vec![];
    for i in 0..g.cities[c].works.as_ref().unwrap().hauls.len() {
        let mut h = g.cities[c].works.as_ref().unwrap().hauls[i].clone();
        let who = crew(g, h.id);
        let ready = who.len() >= CREW
            && who.iter().all(|&k| {
                let bt = &g.crowd.bots[k];
                h.up || bt.step >= bt.route.len()
            });
        if !ready {
            if h.up {
                // One of them flattened: they put it down, and wait for another.
                h.up = false;
                g.sfx(Sfx::Dent, Some(h.at));
            }
            g.cities[c].works.as_mut().unwrap().hauls[i] = h;
            continue;
        }
        if !h.up {
            h.up = true;
            if !h.taken {
                h.taken = true;
                let out = &mut g.cities[c].buildings[h.from].out;
                if let Some(k) = out.iter().position(|&p| p == h.part) {
                    out.remove(k);
                }
            }
            g.sfx(Sfx::Pick, Some(h.at));
        }
        // On along its way.
        let mut go = WALK * who.iter().map(|&k| g.crowd.bots[k].pace).fold(1., f32::min) * dt;
        while let Some(&to) = h.way.first() {
            let d = flat(to, h.at);
            if d > go {
                let dir = v3(to.x - h.at.x, 0., to.z - h.at.z) * (1. / d);
                h.at += dir * go;
                let want = dir.x.atan2(dir.z);
                h.yaw += clamp(wrap(want - h.yaw), -2.5 * dt, 2.5 * dt);
                break;
            }
            go -= d;
            (h.at.x, h.at.z) = (to.x, to.z);
            h.way.remove(0);
        }
        let hop = |g: &Game, p: V3| {
            let w = g.cities[c].works.as_ref().unwrap();
            g.ter.height(p.x, p.z) + w.climb(p)
        };
        h.at.y = hop(g, h.at);
        for (k, &b) in who.iter().enumerate() {
            let p = slot(&h, k);
            let y = hop(g, p);
            let bt = &mut g.crowd.bots[b];
            bt.walked += flat(p, bt.pos);
            (bt.pos, bt.heading, bt.act) = (v3(p.x, y, p.z), h.yaw, Act::Calm);
        }
        if h.way.is_empty() {
            done.push(h.id);
            for &b in &who {
                let bt = &mut g.crowd.bots[b];
                (bt.crew, bt.job, bt.t) = (None, Job::Idle, 0.);
                bt.route.clear();
            }
            g.cities[c].works.as_mut().unwrap().stock[h.part as usize] += 1;
            g.sfx(Sfx::Raise(0.35), Some(h.at));
        }
        g.cities[c].works.as_mut().unwrap().hauls[i] = h;
    }
    let w = g.cities[c].works.as_mut().unwrap();
    w.hauls.retain(|h| !done.contains(&h.id));
    // Whose part is gone (its shop taken away) are free again.
    let ids: Vec<u32> = w.hauls.iter().map(|h| h.id).collect();
    let camp = camp_of(g, c);
    for bt in g.crowd.bots.iter_mut().filter(|b| b.camp == camp) {
        if bt.crew.is_some_and(|id| !ids.contains(&id)) {
            bt.crew = None;
            if bt.job == Job::Crew {
                bt.job = Job::Idle;
                bt.route.clear();
            }
        }
    }
}

/// The ore spots a post at `p` has in reach.
pub fn spots(g: &Game, p: V3) -> impl Iterator<Item = usize> + '_ {
    (0..g.crowd.spots.len()).filter(move |&s| {
        let sp = &g.crowd.spots[s];
        sp.left > 0 && flat(sp.pos, p) < POST_R
    })
}
/// The idle sent mining, by the posts that take it: each to the ore nearest it with a place free.
fn mine(g: &mut Game, c: usize) {
    let camp = camp_of(g, c);
    let mut busy = vec![0usize; g.crowd.spots.len()];
    for b in g.crowd.bots.iter().filter(|b| b.job != Job::Flat) {
        if let Some(s) = b.spot {
            busy[s] += 1;
        }
    }
    let posts: Vec<usize> = (0..g.cities[c].buildings.len())
        .filter(|&b| {
            let bd = &g.cities[c].buildings[b];
            bd.kind == Kind::Post && works(bd) && bd.tank < POST_HOLDS
        })
        .collect();
    let city = &g.cities[c];
    let metal = city.furnace.metal;
    let shops = city.buildings.iter().filter(|b| shop_i(b.kind).is_some());
    let each = lerp(KEPT[0], KEPT[1], (metal / RICH).min(1.));
    let kept = shops.filter(|b| works(b)).count() as f32 * each;
    let off = |b: &&crate::crowd::Bot| b.camp == camp && b.post.is_none() && b.job != Job::Flat;
    let mut spare = g.crowd.bots.iter().filter(off).count() as i32 - kept as i32;
    if metal > PLENTY {
        return;
    }
    let mut dug = false; // (a way down a tunnel takes some working out: one a look)
    loop {
        // The post with the fewest at it for the places it has.
        let at_post = |p: usize| {
            let mine = |b: &&crate::crowd::Bot| b.camp == camp && b.post == Some(p);
            g.crowd.bots.iter().filter(mine).count()
        };
        let mut best: Option<(usize, usize, usize)> = None;
        for &p in &posts {
            let at = g.cities[c].buildings[p].pos;
            let free = spots(g, at)
                .filter(|&s| busy[s] < g.crowd.spots[s].places)
                .min_by(|&a, &b| {
                    let d = |s: usize| flat(g.crowd.spots[s].pos, at);
                    d(a).total_cmp(&d(b))
                });
            if let Some(s) = free {
                let n = at_post(p);
                if best.is_none_or(|x| n < x.2) {
                    best = Some((p, s, n));
                }
            }
        }
        let Some((p, s, _)) = best else { return };
        if spare <= 0 {
            return;
        }
        spare -= 1;
        let gate = door(&g.cities[c].buildings[p], 0);
        let Some(b) = idle(g, c, gate) else { return };
        let (from, to) = (g.crowd.bots[b].pos, g.crowd.spots[s].pos);
        busy[s] += 1;
        let mut way = if crate::crowd::open(g, to) {
            ways(g, c, from, to)
        } else if dug {
            return;
        } else {
            dug = true;
            let Some(down) = crate::crowd::route(g, gate, to) else {
                busy[s] = usize::MAX / 2;
                continue;
            };
            let mut w = ways(g, c, from, gate);
            w.extend(down);
            w
        };
        way.extend(crate::crowd::round(g, s));
        let bt = &mut g.crowd.bots[b];
        (bt.job, bt.spot, bt.route, bt.step, bt.post) = (Job::Out, Some(s), way, 0, Some(p));
    }
}
/// Those with nothing to do wait outside the shops, where they'll be wanted: not out at the ore.
fn gather(g: &mut Game, c: usize) {
    let city = &g.cities[c];
    let shops: Vec<&Building> = city
        .buildings
        .iter()
        .filter(|b| shop_i(b.kind).is_some() && works(b))
        .collect();
    if shops.is_empty() {
        return;
    }
    let camp = city.camp;
    let mut going = vec![];
    for (k, bt) in g.crowd.bots.iter().enumerate() {
        let stands = bt.camp == camp && bt.job == Job::Idle && bt.act.free() && bt.t <= 0.;
        if !stands || bt.haul.is_some() || shops.iter().any(|b| flat(b.pos, bt.pos) < 22.) {
            continue;
        }
        let l = v3(
            (k * 7 % 9) as f32 - 4.,
            0.,
            HOME_W / 2. + 5. + (k * 5 % 7) as f32,
        );
        let t = city.buildings.iter().find(|b| b.kind == Kind::Temple);
        let at = (0..shops.len())
            .map(|i| crate::homes::world(shops[(k + i) % shops.len()], l))
            .find(|&p| t.is_none_or(|t| !way_out(t, p)));
        let Some(at) = at else { break };
        going.push((k, at));
        if going.len() == 4 {
            break; // (a few a look: the ways take some working out)
        }
    }
    for (k, to) in going {
        let way = ways(g, c, g.crowd.bots[k].pos, to);
        let bt = &mut g.crowd.bots[k];
        (bt.job, bt.route, bt.step, bt.spot) = (Job::Home, way, 0, None);
    }
}
/// The way from robot `b`, done mining, back to its post's door.
pub fn way_home(g: &Game, b: usize) -> Option<Vec<Way>> {
    let bt = &g.crowd.bots[b];
    let c = g.crowd.camps[bt.camp].furnace?;
    let bd = g.cities[c].buildings.get(bt.post?)?;
    let gate = door(bd, b % 2);
    if crate::crowd::open(g, bt.pos) {
        return Some(ways(g, c, bt.pos, gate));
    }
    let mut w = crate::crowd::back(&bt.route, gate);
    // (no further back than the door it came in by)
    if let Some(k) = w.iter().position(|w| !w.under) {
        w.truncate(k + 1);
        w.push(Way {
            at: gate,
            under: false,
        });
    }
    Some(w)
}
/// Robot `b` at its post's door with ore: in it goes.
pub fn drop_ore(g: &mut Game, b: usize) {
    let bt = &mut g.crowd.bots[b];
    let (camp, post, load) = (bt.camp, bt.post.take(), bt.load);
    let had = std::mem::take(&mut bt.carry);
    (bt.job, bt.spot, bt.t) = (Job::Idle, None, 0.);
    bt.route.clear();
    let at = bt.pos;
    let Some(c) = g.crowd.camps[camp].furnace.filter(|_| had) else {
        return;
    };
    if let Some(bd) = post.and_then(|p| g.cities[c].buildings.get_mut(p)) {
        if bd.kind == Kind::Post && bd.storeys > 0 {
            bd.tank += load.metal() * HANDFUL as f32;
            g.crowd.camps[camp].ore += HANDFUL;
            g.sfx(Sfx::Mined, Some(at));
        }
    }
}

// ---- The temple ----

/// Whether the temple has a whole set of parts.
pub fn whole(city: &City) -> bool {
    let Some(w) = &city.works else { return false };
    set_of(city.kind).iter().zip(&w.stock).all(|(n, h)| h >= n)
}
/// A demigod made in factory city `c`'s temple: its set of parts used up.
pub fn used(g: &mut Game, c: usize) {
    let (set, now) = (set_of(g.cities[c].kind), g.time);
    let w = g.cities[c].works.as_mut().unwrap();
    for (h, n) in w.stock.iter_mut().zip(set) {
        *h = h.saturating_sub(n);
    }
    w.made_at.push(now);
}
/// A new demigod: in the place of one that marched off, if there is one (there are only so many
/// places).
pub fn fresh(g: &mut Game, ch: Ch, team: u8, at: V3, yaw: f32) -> Option<MechId> {
    let free = |m: &Mech| m.gone || !m.alive && m.dying.is_none();
    let old = (0..g.mechs.len()).find(|&id| id != g.player && free(&g.mechs[id]));
    let Some(id) = old else {
        return crate::state::new_mech(g, ch, team, at.x, at.z, yaw);
    };
    crate::stress::revive(g, id, ch, team, at);
    for city in g.cities.iter_mut() {
        city.made.retain(|&m| m != id);
        if let Some(w) = city.works.as_mut() {
            w.leaving.retain(|&m| m != id);
        }
    }
    let m = &mut g.mechs[id];
    (m.x, m.z, m.yaw) = (at.x, at.z, yaw);
    Some(id)
}
/// With `STAND` about, the oldest marches off, and is gone once it's over the hills. Not the one
/// you're in, or were last.
fn march(g: &mut Game, c: usize) {
    let you = g.player;
    let stay: Vec<MechId> = {
        let city = &g.cities[c];
        let w = city.works.as_ref().unwrap();
        let here = |id: &&MechId| g.mechs[**id].alive && !w.leaving.contains(id);
        city.made.iter().filter(here).copied().collect()
    };
    if stay.len() > STAND {
        if let Some(&id) = stay.iter().find(|&&id| id != you) {
            g.mechs[id].ai.order = Some(crate::raid::Order::March(c));
            g.cities[c].works.as_mut().unwrap().leaving.push(id);
        }
    }
    let o = g.cities[c].pos;
    let gone: Vec<MechId> = {
        let w = g.cities[c].works.as_ref().unwrap();
        let out = |id: &&MechId| **id != you && flat(g.mechs[**id].pos(), o) > GONE_R;
        w.leaving.iter().filter(out).copied().collect()
    };
    for id in gone {
        let m = &mut g.mechs[id];
        (m.alive, m.gone) = (false, true);
        g.cities[c]
            .works
            .as_mut()
            .unwrap()
            .leaving
            .retain(|&x| x != id);
    }
}
/// How often city `c` makes a demigod (s), over its last three; longer if it's been longer since
/// the last. None before the second.
pub fn every(g: &Game, c: usize) -> Option<f32> {
    let t = &g.cities[c].works.as_ref()?.made_at;
    let n = t.len().min(4);
    if n < 2 {
        return None;
    }
    let last = t[t.len() - 1];
    let mean = (last - t[t.len() - n]) / (n - 1) as f32;
    Some(mean.max(g.time - last))
}

// ---- What's wrong ----

/// The building under the cursor up at city `c`, with nothing in hand: what the line by it is
/// about, and what glows.
pub fn under(g: &Game, c: usize) -> Option<usize> {
    match crate::city::on(g, c)? {
        (track::Point::Building(b), _) => Some(b),
        _ => None,
    }
}

/// What the temple has waited for most, of late, if it's been waiting enough to matter; or
/// whether it's been hard at it (`Err(true)`).
pub fn short_of(g: &Game, c: usize) -> Result<u8, bool> {
    let Some(w) = &g.cities[c].works else {
        return Err(false);
    };
    let all: f32 = w.waits.iter().sum();
    let n = w.waits.len().saturating_sub(1);
    if all < 5. {
        return Err(false);
    }
    if w.waits[n] > all * 0.85 {
        return Err(true);
    }
    let p = (0..n).max_by(|&a, &b| w.waits[a].total_cmp(&w.waits[b]));
    p.map(|p| p as u8).ok_or(false)
}
/// How long the temple has waited for what, over about the last minute (`Works::waits`).
fn waits(city: &mut City, dt: f32) {
    let set = set_of(city.kind);
    let whole = whole(city);
    let w = city.works.as_mut().unwrap();
    for t in w.waits.iter_mut() {
        *t *= 1. - dt / 60.;
    }
    let short = |p: usize| 1. - (w.stock[p] as f32 / set[p] as f32).min(1.);
    let p = match whole {
        true => set.len(),
        false => (0..set.len())
            .max_by(|&a, &b| short(a).total_cmp(&short(b)))
            .unwrap_or(0),
    };
    w.waits[p] += dt;
}

/// What a building is doing, for the line by the cursor and for how it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    Building,
    /// In the surgeon's queue; or broken, and not in it.
    Queued,
    Broken,
    /// Making its part (or a robot), so far along (0 to 1).
    Making(f32),
    NeedsMetal,
    /// No pipe brings metal to it.
    NoPipe,
    /// Parts at its door: nobody free to carry them; they're on their way; the temple is full of
    /// them.
    NoCrew,
    Fetched,
    Full,
    /// A post: with robots at it, with none, and with no ore left in reach.
    Mining(usize),
    NoOre,
    /// The temple: short of this part, or bolting one together.
    Needs(u8),
    Bolting(f32),
    Resting,
}
impl Doing {
    /// Something to fix.
    pub fn wrong(self) -> bool {
        matches!(
            self,
            Doing::Broken
                | Doing::NeedsMetal
                | Doing::NoPipe
                | Doing::NoCrew
                | Doing::NoOre
                | Doing::Mining(0)
        )
    }
}
pub fn state_of(g: &Game, c: usize, b: usize) -> Doing {
    let city = &g.cities[c];
    let Some(w) = &city.works else {
        return Doing::Resting;
    };
    let bd = &city.buildings[b];
    if !works(bd) {
        let j = Do::Build(b);
        return if city.surgeon.arms.iter().any(|a| a.on == Some(j)) {
            Doing::Building
        } else if w.queue.contains(&j) {
            Doing::Queued
        } else {
            Doing::Broken
        };
    }
    let fed = w.feed.get(b).is_some_and(|f| f.is_some());
    match bd.kind {
        Kind::Temple => {
            if whole(city) {
                let (_, time) = crate::factory::demigod_cost(city.kind);
                return Doing::Bolting(bd.making / time);
            }
            // What it's furthest short of, for its set.
            let set = set_of(city.kind);
            let p = (0..set.len())
                .min_by(|&a, &b| {
                    let k = |i: usize| w.stock[i] as f32 / set[i] as f32;
                    k(a).total_cmp(&k(b))
                })
                .unwrap_or(0);
            Doing::Needs(p as u8)
        }
        _ if !fed => Doing::NoPipe,
        Kind::Post => {
            if spots(g, bd.pos).next().is_none() {
                return Doing::NoOre;
            }
            let at = g.crowd.bots.iter().filter(|x| x.post == Some(b)).count();
            Doing::Mining(at)
        }
        Kind::Home => {
            let full = crate::factory::people(g, c) >= crate::factory::room(g, c);
            match bd.making {
                _ if full => Doing::Resting,
                m if m > 0. => Doing::Making(m / crate::factory::CULTIST_T),
                _ => Doing::NeedsMetal,
            }
        }
        k => {
            let i = shop_i(k).unwrap_or(0);
            if bd.part.is_some() {
                return if bd.tank > 1e-3 {
                    Doing::Making(bd.making / PART_T[i])
                } else {
                    Doing::NeedsMetal
                };
            }
            if bd.out.len() < DOOR {
                return Doing::NeedsMetal;
            }
            if let Some(h) = w.hauls.iter().find(|h| h.from == b && !h.taken) {
                return if crew(g, h.id).len() < CREW {
                    Doing::NoCrew
                } else {
                    Doing::Fetched
                };
            }
            let set = set_of(city.kind);
            let has_room = |&p: &u8| w.coming(p) < set[p as usize] * SETS;
            if bd.out.iter().any(has_room) {
                Doing::NoCrew
            } else {
                Doing::Full
            }
        }
    }
}
