//! A factory city's surgeon on its track (docs/specs/27-the-factory-city.md). The owner,
//! 2026-12-26: "You would need pipe that feeds and then track for the surgeon. If it moves slowly
//! that would affect how you decide to lay out the city since it needs to move to do repairs";
//! "You should be able to queue up jobs for the surgeon. That way we don't have to lean on
//! automatic mode".
//!
//! The track is joints with runs between them, loops and all. The surgeon stands on it (`Spot`),
//! reaches `REACH`, and does what's in its queue (`Job`), in order: it rolls till the first job
//! it can get to is in reach, and its other arms take the next ones in reach from there. A gap in
//! its way it mends as it comes to it. With nothing queued it goes and stands where STAY HERE is,
//! and mends what breaks round there. Nothing else gets mended.
//!
//! Raiders come to break things (`raids`): each picks what's nearest, runs through it, and goes
//! home after a few.
use crate::city::{ARMS, FURNACE_R};
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::print::{self, Building, Kind, Side, HOME_W};
use crate::works::{self, along, flat, on_run, Works, LAY};

/// How far the surgeon reaches (m), and so how far from track anything can be placed. The numbers
/// here are starting values, for the owner to tune.
pub const REACH: f32 = 30.;
/// It stops this much inside its reach, not right on the edge of it (m).
const INSIDE: f32 = 0.3;
/// It works on what's a little further than that, so a job placed at the very edge gets done.
const WORK_R: f32 = REACH + 0.8;
/// While it lays pipe or track it keeps this near the end of it.
const LAY_R: f32 = 24.;
/// Track: metal a metre, how wide the street it runs down is, and how fast it's laid (m/s).
pub const METAL: f32 = 0.3;
pub const WIDE: f32 = 6.;
const LAY_V: f32 = 10.;
/// How fast the surgeon rolls (m/s).
pub const ROLL: f32 = 3.;
/// How long a broken piece takes to mend (s), pipe or track.
pub const MEND_T: f32 = 6.;
/// How near a gap in the track it rolls before that's mended (m).
const GAP: f32 = 3.5;
/// A gap on the way counts as this much further (m): about what mending it takes.
const GAP_FAR: f32 = MEND_T * ROLL;
/// The shortest run of track (m), and how near other track its end joins on.
const RUN_MIN: f32 = 8.;
const JOIN: f32 = 6.;
/// The surgeon on its carriage is this much the size of one on a furnace.
pub const SIZE: f32 = 0.55;
/// Track is a beam up on legs, over demigods' heads: how high its top is (m; about the furnace's rim),
/// how far apart its legs are, about (m), and how wide one is (radius).
pub const HIGH: f32 = 10.5;
const SPAN: f32 = 13.;
pub const LEG_R: f32 = 0.8;
/// How far off a leg going knocks the surgeon out (m), and how long it's out for (s).
const KNOCK_R: f32 = 9.;
/// Legs keep this far off pipe (m).
const LEG_OFF: f32 = 2.4;
pub const KNOCK_T: f32 = 30.;
/// Raiders: the first after this long, then this often (s); one more for every so many demigods
/// It charges from this far off what it's after; by anything else (this near), it creeps (m).
const RUN_UP: f32 = 26.;
const CREEP_R: f32 = 12.;
/// How long one goes round the city between breaks (s).
const RAID_REST: f32 = 7.;
/// standing; each goes home after breaking this many things, or this long about (s).
pub const RAID_FIRST: f32 = 240.;
pub const RAID_EVERY: f32 = 120.;
pub const RAID_PER: usize = 2;
pub const RAID_BREAKS: u32 = 2;
const RAID_T: f32 = 75.;
const RAID_FROM: f32 = 230.;
/// How long after it last said so the cockpit says something else is broken (s).
const SAID: f32 = 6.;

/// A run of track between two joints, laid from the first.
#[derive(Clone, Copy, Debug, Default)]
pub struct Run {
    pub a: usize,
    pub b: usize,
    /// How much of it is laid (m).
    pub laid: f32,
    /// Broken this far along; since when; how far into mending it (s).
    pub broken: Option<f32>,
    pub broke_at: f32,
    pub mend: f32,
    pub gone: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Track {
    pub joints: Vec<V3>,
    pub runs: Vec<Run>,
}
/// A place on the track: a run and how far along it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub run: usize,
    pub t: f32,
}
/// The way from one place to another: how far (a gap counts for more), and each run on it, from
/// how far along to how far along.
#[derive(Clone, Debug, Default)]
pub struct Path {
    pub far: f32,
    pub legs: Vec<(usize, f32, f32)>,
}
impl Track {
    pub fn runs(&self) -> impl Iterator<Item = (usize, V3, V3)> + '_ {
        (0..self.runs.len())
            .filter(|&k| !self.runs[k].gone)
            .map(|k| (k, self.joints[self.runs[k].a], self.joints[self.runs[k].b]))
    }
    pub fn len_of(&self, k: usize) -> f32 {
        flat(self.joints[self.runs[k].a], self.joints[self.runs[k].b])
    }
    /// Laid all the way.
    pub fn done(&self, k: usize) -> bool {
        self.runs[k].laid >= self.len_of(k) - 1e-2
    }
    pub fn at(&self, s: Spot) -> V3 {
        let r = &self.runs[s.run];
        on_run(self.joints[r.a], self.joints[r.b], s.t)
    }
    /// How far laid run `k` has got: where the next of it goes.
    pub fn head(&self, k: usize) -> V3 {
        self.at(Spot {
            run: k,
            t: self.runs[k].laid,
        })
    }
    /// The nearest place on any track to `p`, laid or not, and how far off it is.
    pub fn near(&self, p: V3) -> Option<(Spot, V3, f32)> {
        self.runs()
            .map(|(k, a, b)| (k, along(a, b, p), a, b))
            .min_by(|x, y| x.1 .1.total_cmp(&y.1 .1))
            .map(|(run, (t, off), a, b)| (Spot { run, t }, on_run(a, b, t), off))
    }
    /// Whether the surgeon could reach `p` from track, some of it still to be laid.
    pub fn covers(&self, p: V3) -> bool {
        self.near(p).is_some_and(|n| n.2 <= REACH)
    }
    fn gap(&self, k: usize, from: f32, to: f32) -> f32 {
        let (lo, hi) = (from.min(to), from.max(to));
        match self.runs[k].broken {
            Some(t) if t >= lo && t <= hi => GAP_FAR,
            _ => 0.,
        }
    }
    /// How far every joint is from `from` along track that's laid, and the run and joint before
    /// each on the way there (none: straight along the run it starts on).
    fn far(&self, from: Spot) -> (Vec<f32>, Vec<Option<(usize, usize)>>) {
        let n = self.joints.len();
        let (mut d, mut prev) = (vec![f32::INFINITY; n], vec![None; n]);
        let Some(r) = self.runs.get(from.run).filter(|r| !r.gone) else {
            return (d, prev);
        };
        let len = self.len_of(from.run);
        d[r.a] = from.t + self.gap(from.run, 0., from.t);
        if self.done(from.run) {
            d[r.b] = len - from.t + self.gap(from.run, from.t, len);
        }
        let mut open = vec![true; n];
        while let Some(j) = (0..n)
            .filter(|&j| open[j] && d[j].is_finite())
            .min_by(|&a, &b| d[a].total_cmp(&d[b]))
        {
            open[j] = false;
            for (k, ..) in self.runs().filter(|r| self.done(r.0)) {
                let r = &self.runs[k];
                let o = match j {
                    _ if j == r.a => r.b,
                    _ if j == r.b => r.a,
                    _ => continue,
                };
                let len = self.len_of(k);
                let new = d[j] + len + self.gap(k, 0., len);
                if new < d[o] - 1e-4 {
                    (d[o], prev[o]) = (new, Some((k, j)));
                }
            }
        }
        (d, prev)
    }
    /// The way there on track that's laid; none, if there isn't one.
    pub fn way(&self, from: Spot, to: Spot) -> Option<Path> {
        let (d, prev) = self.far(from);
        self.way_by(&d, &prev, from, to)
    }
    fn way_by(
        &self,
        d: &[f32],
        prev: &[Option<(usize, usize)>],
        from: Spot,
        to: Spot,
    ) -> Option<Path> {
        let r = self.runs.get(to.run).filter(|r| !r.gone)?;
        if to.t > r.laid + 1e-2 {
            return None;
        }
        let len = self.len_of(to.run);
        // Straight along the one it's on; or in by either end of the other.
        let mut best = Path {
            far: f32::INFINITY,
            legs: vec![],
        };
        if from.run == to.run {
            best.far = (from.t - to.t).abs() + self.gap(to.run, from.t, to.t);
            best.legs = vec![(to.run, from.t, to.t)];
        }
        let mut ends = vec![(r.a, 0.)];
        if self.done(to.run) {
            ends.push((r.b, len));
        }
        for (j, t) in ends {
            let far = d[j] + (to.t - t).abs() + self.gap(to.run, t, to.t);
            if far >= best.far - 1e-3 {
                continue;
            }
            let mut legs = vec![(to.run, t, to.t)];
            let mut j = j;
            while let Some((k, was)) = prev[j] {
                let l = self.len_of(k);
                let (s, e) = if self.runs[k].b == j {
                    (0., l)
                } else {
                    (l, 0.)
                };
                legs.push((k, s, e));
                j = was;
            }
            let end = if self.runs[from.run].a == j {
                0.
            } else {
                self.len_of(from.run)
            };
            legs.push((from.run, from.t, end));
            legs.reverse();
            legs.retain(|l| (l.1 - l.2).abs() > 1e-4);
            best = Path { far, legs };
        }
        best.far.is_finite().then_some(best)
    }
    /// The nearest place to `from`, the way it rolls, with `at` within `r`; and the way there.
    pub fn stand(&self, from: Spot, at: V3, r: f32) -> Option<(Spot, Path)> {
        let (d, prev) = self.far(from);
        let mut best: Option<(f32, Spot)> = None;
        for (k, a, b) in self.runs() {
            let (t, off) = along(a, b, at);
            let laid = self.runs[k].laid;
            if off > r || laid <= 0. && k != from.run {
                continue;
            }
            // The stretch of it in reach: its ends are the places to stand.
            let half = (r * r - off * off).max(0.).sqrt();
            let (lo, hi) = ((t - half).max(0.), (t + half).min(laid));
            // (`t` is held to the run, so past its end the stretch is shorter)
            let ok = |t: f32| t >= 0. && t <= laid && flat(on_run(a, b, t), at) <= r + 0.05;
            let mut ts = vec![lo, hi, t.min(laid)];
            if from.run == k {
                ts.push(from.t);
            }
            for t in (0..=(laid / 2.) as usize).map(|i| i as f32 * 2.).chain(ts) {
                if !ok(t) {
                    continue;
                }
                let s = Spot { run: k, t };
                let Some(w) = self.way_by(&d, &prev, from, s) else {
                    continue;
                };
                if best.is_none_or(|x| w.far < x.0 - 1e-3) {
                    best = Some((w.far, s));
                }
            }
        }
        let (_, s) = best?;
        Some((s, self.way_by(&d, &prev, from, s)?))
    }
    /// The first gap on a way.
    pub fn gap_on(&self, p: &Path) -> Option<usize> {
        let hit = |l: &&(usize, f32, f32)| self.gap(l.0, l.1, l.2) > 0.;
        p.legs.iter().find(hit).map(|l| l.0)
    }
    /// `m` metres along a way from its start, no nearer than `GAP` to one in it.
    fn roll(&self, p: &Path, mut m: f32) -> Option<Spot> {
        let mut at = None;
        for &(k, s, e) in &p.legs {
            let dir = if e > s { 1. } else { -1. };
            let mut len = (e - s).abs();
            let gap = self.runs[k].broken.filter(|_| self.gap(k, s, e) > 0.);
            if let Some(t) = gap {
                len = ((t - s).abs() - GAP).max(0.);
            }
            let go = len.min(m);
            at = Some(Spot {
                run: k,
                t: s + dir * go,
            });
            m -= go;
            if m <= 0. || gap.is_some() {
                break;
            }
        }
        at
    }
    /// Whether the rest still joins up, and holds the surgeon at `on`, with run `k` taken up.
    fn spare(&self, k: usize, on: Spot) -> bool {
        if on.run == k {
            return false;
        }
        let rest: Vec<usize> = self.runs().map(|r| r.0).filter(|&r| r != k).collect();
        let mut seen = vec![on.run];
        let mut i = 0;
        while i < seen.len() {
            let r = self.runs[seen[i]];
            for &q in &rest {
                let o = self.runs[q];
                let joins = [r.a, r.b].iter().any(|j| *j == o.a || *j == o.b);
                if joins && !seen.contains(&q) {
                    seen.push(q);
                }
            }
            i += 1;
        }
        seen.len() == rest.len()
    }
    /// How many legs a run this long stands on.
    fn spans(len: f32) -> usize {
        (len / SPAN).round().max(1.) as usize
    }
    /// The top of the beam at `s`: level from one stretch's end to the next, whatever the ground
    /// does between.
    pub fn high(&self, ter: &crate::terrain::Terrain, s: Spot) -> V3 {
        let len = self.len_of(s.run).max(1e-3);
        let n = Self::spans(len) as f32;
        let u = (s.t / len).clamp(0., 1.) * n;
        let i = u.floor().min(n - 1.);
        let y = |i: f32| {
            let p = self.at(Spot {
                run: s.run,
                t: i / n * len,
            });
            ter.height(p.x, p.z)
        };
        let p = self.at(s);
        v3(p.x, y(i) + (y(i + 1.) - y(i)) * (u - i) + HIGH, p.z)
    }
    /// Where pipe crosses a run from `a` to `b` (how far along it).
    fn crossings(w: &Works, a: V3, b: V3) -> Vec<f32> {
        w.runs()
            .filter_map(|(_, p, q)| crossing(a, b, p, q))
            .collect()
    }
}
impl Works {
    /// How far along run `k` its legs stand, all laid: evenly, but clear of any pipe.
    pub fn legs_of(&self, k: usize) -> Vec<f32> {
        let r = &self.track.runs[k];
        self.legs_between(self.track.joints[r.a], self.track.joints[r.b])
    }
    /// The same, for a run from `a` to `b` that needn't be there.
    pub fn legs_between(&self, a: V3, b: V3) -> Vec<f32> {
        let len = flat(a, b);
        let n = Track::spans(len);
        let cross = Track::crossings(self, a, b);
        let clear = |mut t: f32| {
            for &c in &cross {
                if (t - c).abs() < LEG_OFF {
                    t = c + if t < c { -LEG_OFF } else { LEG_OFF };
                }
            }
            t.clamp(1., (len - 1.).max(1.))
        };
        (0..n)
            .map(|i| clear((i as f32 + 0.5) * len / n as f32))
            .collect()
    }
    /// Every leg standing: its run, how far along it, and where on the ground.
    pub fn legs(&self) -> Vec<(usize, f32, V3)> {
        let mut all = vec![];
        for (k, a, b) in self.track.runs() {
            let r = &self.track.runs[k];
            let up = |t: &f32| *t <= r.laid && r.broken.is_none_or(|x| (x - t).abs() > 1.);
            let legs = self.legs_of(k).into_iter().filter(up);
            all.extend(legs.map(|t| (k, t, on_run(a, b, t))));
        }
        all
    }
}
/// How far along `a` to `b` the line from `p` to `q` crosses it.
fn crossing(a: V3, b: V3, p: V3, q: V3) -> Option<f32> {
    let (r, s) = ((b.x - a.x, b.z - a.z), (q.x - p.x, q.z - p.z));
    let den = r.0 * s.1 - r.1 * s.0;
    if den.abs() < 1e-4 {
        return None;
    }
    let (x, z) = (p.x - a.x, p.z - a.z);
    let (t, u) = ((x * s.1 - z * s.0) / den, (x * r.1 - z * r.0) / den);
    let on = |v: f32| (0. ..=1.).contains(&v);
    (on(t) && on(u)).then(|| t * hypot2(r.0, r.1))
}

/// Something for the surgeon to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// Whatever building `.0` wants: printing, its lost storeys back, its plates mended.
    Build(usize),
    /// A run of pipe, or of track, to lay.
    Pipe(usize),
    Track(usize),
    /// A break in one.
    MendPipe(usize),
    MendTrack(usize),
    /// A fallen demigod to cut up (`Wreck::id`).
    Cut(u32),
}
/// What the surgeon is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// On its way to a job, or to where it stays.
    Rolling,
    Working(Job),
    /// At this one, with no metal for it.
    Dry(Job),
    Staying,
    Idle,
    /// Knocked out, for this much longer (s).
    Out(f32),
}
/// What the cursor is on, with nothing in hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Point {
    Surgeon,
    Stay,
    Building(usize),
    Pipe(usize),
    Track(usize),
    Wreck(u32),
}
/// One come to break things: what it's after (and the storeys that had lost, when it picked it),
/// how many it's broken, how long it's been about.
#[derive(Clone, Copy, Debug)]
pub struct Raider {
    pub id: MechId,
    pub quarry: Option<(Quarry, u8)>,
    pub broke: u32,
    pub t: f32,
    /// How much longer it goes round before its next (s).
    pub rest: f32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quarry {
    Pipe(usize),
    Track(usize),
    Building(usize),
    Surgeon,
}

fn works_of(g: &Game, c: usize) -> &Works {
    g.cities[c].works.as_ref().unwrap()
}
fn works_mut(g: &mut Game, c: usize) -> &mut Works {
    g.cities[c].works.as_mut().unwrap()
}
/// Whether building `bd` wants anything of the surgeon: to be printed, or mended.
pub fn wants(bd: &Building) -> bool {
    match bd.kind {
        Kind::Temple if bd.storeys == 0 => true,
        _ => bd.waiting() || bd.lost > 0 || bd.hurt(),
    }
}
/// Whether there's still something to `j`.
fn live(g: &Game, c: usize, j: Job) -> bool {
    let city = &g.cities[c];
    let w = works_of(g, c);
    match j {
        Job::Build(b) => city.buildings.get(b).is_some_and(wants),
        Job::Pipe(k) => !w.nodes[k].gone && w.nodes[k].laid < w.len_of(k) - 1e-2,
        Job::Track(k) => !w.track.runs[k].gone && !w.track.done(k),
        Job::MendPipe(k) => !w.nodes[k].gone && w.nodes[k].broken.is_some(),
        Job::MendTrack(k) => !w.track.runs[k].gone && w.track.runs[k].broken.is_some(),
        Job::Cut(id) => g.wrecks.iter().any(|w| w.id == id),
    }
}
/// Where `j` is: what has to be in reach.
pub fn job_at(g: &Game, c: usize, j: Job) -> V3 {
    let city = &g.cities[c];
    let w = works_of(g, c);
    let pipe = |k: usize, t: f32| on_run(w.nodes[w.nodes[k].up].pos, w.nodes[k].pos, t);
    let p = match j {
        Job::Build(b) => city.buildings[b].pos,
        Job::Pipe(k) => pipe(k, w.nodes[k].laid),
        // (up on the beam)
        Job::Track(k) => {
            let t = w.track.runs[k].laid;
            return w.track.high(&g.ter, Spot { run: k, t });
        }
        Job::MendPipe(k) => pipe(k, w.nodes[k].broken.unwrap_or(0.)),
        Job::MendTrack(k) => {
            let t = w.track.runs[k].broken.unwrap_or(0.);
            return w.track.high(&g.ter, Spot { run: k, t });
        }
        Job::Cut(id) => match g.wrecks.iter().find(|w| w.id == id) {
            Some(w) => v3(w.x, w.y, w.z),
            None => city.pos,
        },
    };
    v3(p.x, g.ter.height(p.x, p.z), p.z)
}
/// Everything broken in city `c`: pipe and track first, then whatever broke first.
pub fn broken(g: &Game, c: usize) -> Vec<Job> {
    let city = &g.cities[c];
    let w = works_of(g, c);
    let gaps = w.track.runs().filter_map(|(k, ..)| {
        let r = &w.track.runs[k];
        r.broken.map(|_| (0, r.broke_at, Job::MendTrack(k)))
    });
    let leaks = w.runs().filter_map(|(k, ..)| {
        let n = &w.nodes[k];
        n.broken.map(|_| (0, n.broke_at, Job::MendPipe(k)))
    });
    let hurt = |b: &usize| {
        let bd = &city.buildings[*b];
        (bd.lost > 0 || bd.hurt()) || (bd.kind == Kind::Temple && bd.storeys == 0)
    };
    let homes = (0..city.buildings.len()).filter(hurt).map(|b| {
        let bd = &city.buildings[b];
        let at = if bd.lost > 0 { bd.lost_at } else { bd.hurt_at };
        (1, at, Job::Build(b))
    });
    let mut all: Vec<(i32, f32, Job)> = gaps.chain(leaks).chain(homes).collect();
    all.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
    all.into_iter().map(|a| a.2).collect()
}

// ---- The queue ----

/// Puts `j` last in the queue, if it isn't in it already.
pub fn push(w: &mut Works, j: Job) {
    if !w.queue.contains(&j) {
        w.queue.push(j);
    }
}
/// Puts `j` first.
pub fn first(g: &mut Game, c: usize, j: Job) {
    let w = works_mut(g, c);
    w.queue.retain(|q| *q != j);
    w.queue.insert(0, j);
}
/// Moves `j` to place `to` in the queue.
pub fn move_to(w: &mut Works, j: Job, to: usize) {
    w.queue.retain(|q| *q != j);
    w.queue.insert(to.min(w.queue.len()), j);
}
/// Takes `j` off the queue. What it hadn't begun is gone, its metal back; what it had stays as far
/// as it got.
pub fn take_off(g: &mut Game, c: usize, j: Job) {
    works_mut(g, c).queue.retain(|q| *q != j);
    match j {
        Job::Build(b) => {
            let bd = &g.cities[c].buildings[b];
            if !bd.waiting() || bd.kind == Kind::Temple {
                return;
            }
            if bd.printed < 1. {
                works::remove(g, c, works::Gone::Building(b));
                return;
            }
            // Down to the storeys it has.
            let bd = &mut g.cities[c].buildings[b];
            let (up, part) = (bd.printed.floor(), bd.printed.fract());
            bd.set_storeys(up as u8);
            if bd.kind != Kind::Home {
                (bd.lost, bd.lost_at) = (bd.kind.storeys() - up as u8, g.time);
            }
            let back = part * g.cities[c].buildings[b].kind.cost();
            g.cities[c].furnace.metal += back;
        }
        Job::Pipe(k) => drop_pipe(g, c, k),
        Job::Track(k) => drop_track(g, c, k),
        _ => {}
    }
}
/// Pipe not laid is taken away, and all that was to go on from it; what's laid of it stays.
fn drop_pipe(g: &mut Game, c: usize, k: usize) {
    let on: Vec<usize> = {
        let w = works_of(g, c);
        let next = |j: &usize| *j != k && !w.nodes[*j].gone && w.nodes[*j].up == k;
        (1..w.nodes.len()).filter(next).collect()
    };
    for j in on {
        drop_pipe(g, c, j);
    }
    let w = works_mut(g, c);
    w.queue.retain(|q| *q != Job::Pipe(k));
    if w.nodes[k].laid < 3. {
        works::remove(g, c, works::Gone::Pipe(k));
    } else if w.nodes[k].laid < w.len_of(k) {
        let end = on_run(w.nodes[w.nodes[k].up].pos, w.nodes[k].pos, w.nodes[k].laid);
        w.nodes[k].pos = end;
        w.nodes[k].laid = w.len_of(k);
    }
}
fn drop_track(g: &mut Game, c: usize, k: usize) {
    let on = works_of(g, c).spot;
    let w = works_mut(g, c);
    w.queue.retain(|q| *q != Job::Track(k));
    let laid = w.track.runs[k].laid;
    if laid >= 3. || on.run == k {
        let end = w.track.head(k);
        w.track.joints.push(end);
        w.track.runs[k].b = w.track.joints.len() - 1;
    } else {
        w.track.runs[k].gone = true;
        g.cities[c].furnace.metal += laid * METAL;
    }
    // What no longer joins on goes too.
    let w = works_mut(g, c);
    let mut seen = vec![on.run];
    let mut i = 0;
    while i < seen.len() {
        let r = w.track.runs[seen[i]];
        for (q, ..) in w.track.runs() {
            let o = w.track.runs[q];
            let joins = [r.a, r.b].iter().any(|j| *j == o.a || *j == o.b);
            if joins && !seen.contains(&q) {
                seen.push(q);
            }
        }
        i += 1;
    }
    let lost: Vec<usize> = w
        .track
        .runs()
        .map(|r| r.0)
        .filter(|r| !seen.contains(r))
        .collect();
    let mut back = 0.;
    for r in lost {
        w.track.runs[r].gone = true;
        back += w.track.runs[r].laid * METAL;
        w.queue.retain(|q| *q != Job::Track(r));
    }
    g.cities[c].furnace.metal += back;
}
/// Whether the surgeon can get to `j` on the track there is.
pub fn stuck(g: &Game, c: usize, j: Job) -> bool {
    let w = works_of(g, c);
    let at = job_at(g, c, j);
    flat(at, g.cities[c].surgeon.base) > WORK_R
        && w.track.stand(w.spot, at, WORK_R - INSIDE).is_none()
}

// ---- Laying track ----

/// Where track would start from, nearest `at`.
pub fn start_at(g: &Game, c: usize, at: V3) -> Option<(usize, f32, V3)> {
    let n = works_of(g, c).track.near(at)?;
    Some((n.0.run, n.0.t, n.1))
}
/// Whether track can lie at `p`: off the furnace, the yard, the temple, buildings and ore.
fn lies(g: &Game, c: usize, p: V3) -> bool {
    let city = &g.cities[c];
    let half = WIDE / 2.;
    let yard = g.crowd.camps[city.camp].pos;
    let up = |b: &&Building| b.storeys > 0 || b.lost > 0;
    flat(p, city.pos) > FURNACE_R + 1.5 + half
        && flat(p, yard) > 3. + half
        && city.buildings.iter().filter(up).all(|b| match b.kind {
            Kind::Temple => works::off_temple(b, p) > half + 0.5,
            _ => {
                let l = crate::homes::local(b, p);
                l.x.abs().max(l.z.abs()) > HOME_W / 2. + half + 0.2
            }
        })
        && !works::on_ore(g, c, p, half)
}
/// Whether a line from `a` to `b` runs along on top of one from `p` to `q` instead of across it:
/// more than `most` metres of it within `wide`.
pub fn on_top(a: V3, b: V3, p: V3, q: V3, wide: f32, most: f32) -> bool {
    let len = flat(a, b);
    let n = len.ceil() as usize + 1;
    let near = |i: &usize| along(p, q, on_run(a, b, len * *i as f32 / n as f32)).1 < wide;
    (0..=n).filter(near).count() as f32 * len / n as f32 > most
}
/// Where a run of track from `from` toward `at` can end; none, it can't. By other track it joins
/// on to it.
pub fn run_to(g: &Game, c: usize, from: V3, at: V3) -> Option<V3> {
    let city = &g.cities[c];
    let w = works_of(g, c);
    let (o, d) = (city.pos, flat(at, city.pos));
    let k = (LAY / d.max(1e-3)).min(1.);
    let mut to = v3(o.x + (at.x - o.x) * k, 0., o.z + (at.z - o.z) * k);
    let joins = w.track.near(to).filter(|n| n.2 < JOIN);
    if let Some(n) = joins.filter(|n| flat(n.1, from) > RUN_MIN) {
        // (to a joint, if there's one there)
        let ends = [0., w.track.len_of(n.0.run)];
        let end = ends.into_iter().find(|e| (e - n.0.t).abs() < JOIN);
        to = end.map_or(n.1, |t| w.track.at(Spot { run: n.0.run, t }));
    }
    let len = flat(from, to);
    if len < RUN_MIN {
        return None;
    }
    let n = len.ceil() as usize;
    if !(0..=n).all(|i| lies(g, c, on_run(from, to, len * i as f32 / n as f32))) {
        return None;
    }
    let half = WIDE / 2.;
    if w.runs()
        .any(|(_, p, q)| on_top(from, to, p, q, half + 1., 16.))
        || w.track
            .runs()
            .any(|(_, p, q)| on_top(from, to, p, q, half, 10.))
    {
        return None;
    }
    Some(v3(to.x, g.ter.height(to.x, to.z), to.z))
}
/// The joint `t` along run `k`: one put in there, if it isn't by an end of it.
fn joint_at(w: &mut Works, k: usize, t: f32) -> usize {
    let len = w.track.len_of(k);
    let r = w.track.runs[k];
    if t < 1. {
        return r.a;
    }
    if t > len - 1. {
        return r.b;
    }
    let at = w.track.at(Spot { run: k, t });
    w.track.joints.push(at);
    let j = w.track.joints.len() - 1;
    let new = w.track.runs.len();
    w.track.runs.push(Run {
        a: j,
        laid: (r.laid - t).max(0.),
        broken: r.broken.filter(|&x| x >= t).map(|x| x - t),
        ..r
    });
    let old = &mut w.track.runs[k];
    (old.b, old.laid) = (j, r.laid.min(t));
    old.broken = r.broken.filter(|&x| x < t);
    if w.spot.run == k && w.spot.t > t {
        w.spot = Spot {
            run: new,
            t: w.spot.t - t,
        };
    }
    // Its jobs are the two halves'.
    if let Some(i) = w.queue.iter().position(|q| *q == Job::Track(k)) {
        w.queue.insert(i + 1, Job::Track(new));
    }
    if w.track.runs[new].broken.is_some() {
        for q in w.queue.iter_mut().filter(|q| **q == Job::MendTrack(k)) {
            *q = Job::MendTrack(new);
        }
    }
    j
}
/// Track from `start` (`start_at`) to `to` (`run_to`), to be laid. Which run it is.
pub fn lay(g: &mut Game, c: usize, start: (usize, f32, V3), to: V3) -> usize {
    let w = works_mut(g, c);
    let a = joint_at(w, start.0, start.1);
    let b = match w.track.near(to).filter(|n| n.2 < 0.5) {
        Some(n) => joint_at(w, n.0.run, n.0.t),
        None => {
            w.track.joints.push(to);
            w.track.joints.len() - 1
        }
    };
    w.track.runs.push(Run {
        a,
        b,
        ..Default::default()
    });
    let k = w.track.runs.len() - 1;
    push(w, Job::Track(k));
    k
}

// ---- What the cursor is on ----

/// How near the cursor takes hold of something (m).
const HOLD_OF: f32 = 7.;
/// What the cursor is on up at factory city `c`, and where that is: something broken or queued
/// before what's only there.
pub fn pointed(g: &Game, c: usize) -> Option<(Point, V3)> {
    let city = &g.cities[c];
    let w = city.works.as_ref()?;
    let at = city.surgeon.cursor;
    let mut best: Option<(f32, Point, V3)> = None;
    let mut take = |off: f32, p: Point, pos: V3| {
        if off < HOLD_OF && best.is_none_or(|b| off < b.0) {
            best = Some((off, p, pos));
        }
    };
    let base = city.surgeon.base;
    take(flat(base, at) - 1.5, Point::Surgeon, base);
    if let Some(s) = w.stay.filter(|s| flat(*s, base) > 4.) {
        take(flat(s, at) - 1., Point::Stay, s);
    }
    for (b, bd) in city.buildings.iter().enumerate() {
        if bd.storeys == 0 && bd.lost == 0 && bd.kind != Kind::Temple {
            continue;
        }
        let l = crate::homes::local(bd, at);
        let (hx, hz) = match bd.kind {
            Kind::Temple => (print::TEMPLE_R, print::TEMPLE_HD),
            _ => (HOME_W / 2., HOME_W / 2.),
        };
        let off = hypot2((l.x.abs() - hx).max(0.), (l.z.abs() - hz).max(0.));
        // (its middle, but the temple's too big to be pulled into)
        let pos = if bd.kind == Kind::Temple { at } else { bd.pos };
        take(off * 2., Point::Building(b), pos);
    }
    for (k, a, b) in w.runs() {
        let n = &w.nodes[k];
        let (t, off) = along(a, b, at);
        if let Some(t) = n.broken {
            let p = on_run(a, b, t);
            take(flat(p, at) - 2., Point::Pipe(k), p);
        } else if n.laid < w.len_of(k) || w.is_end(k) {
            take(off + 2., Point::Pipe(k), on_run(a, b, t));
        }
    }
    for (k, a, b) in w.track.runs() {
        let r = &w.track.runs[k];
        let (t, off) = along(a, b, at);
        if let Some(t) = r.broken {
            let p = on_run(a, b, t);
            take(flat(p, at) - 2., Point::Track(k), p);
        } else if !w.track.done(k) || w.track.spare(k, w.spot) {
            take(off + 2., Point::Track(k), on_run(a, b, t));
        }
    }
    for wr in &g.wrecks {
        let p = v3(wr.x, wr.y, wr.z);
        take(flat(p, at) - 3., Point::Wreck(wr.id), p);
    }
    best.map(|(_, p, pos)| (p, v3(pos.x, g.ter.height(pos.x, pos.z), pos.z)))
}
/// The job there is to do on `p`, queued or not: none if there's nothing.
pub fn job_on(g: &Game, c: usize, p: Point) -> Option<Job> {
    let w = works_of(g, c);
    let j = match p {
        Point::Building(b) => Job::Build(b),
        Point::Pipe(k) if w.nodes[k].broken.is_some() => Job::MendPipe(k),
        Point::Pipe(k) => Job::Pipe(k),
        Point::Track(k) if w.track.runs[k].broken.is_some() => Job::MendTrack(k),
        Point::Track(k) => Job::Track(k),
        Point::Wreck(id) => Job::Cut(id),
        Point::Surgeon | Point::Stay => return None,
    };
    live(g, c, j).then_some(j)
}
/// What `j` is about, as the cursor would be on it.
pub fn point_of(j: Job) -> Point {
    match j {
        Job::Build(b) => Point::Building(b),
        Job::Pipe(k) | Job::MendPipe(k) => Point::Pipe(k),
        Job::Track(k) | Job::MendTrack(k) => Point::Track(k),
        Job::Cut(id) => Point::Wreck(id),
    }
}
/// How far along `j` is, 0 to 1: laid, printed, mended or cut up.
pub fn progress(g: &Game, c: usize, j: Job) -> f32 {
    let city = &g.cities[c];
    let w = works_of(g, c);
    let side = |s: Side| {
        let at = city.surgeon.arms.iter().find(|a| a.side == Some(s));
        at.map_or(0., |a| a.side_t)
    };
    let k = match j {
        Job::Build(b) => {
            let bd = &city.buildings[b];
            if bd.waiting() {
                // (a storey more on a home is only that storey)
                let from = if bd.kind == Kind::Home {
                    (bd.storeys - 1) as f32
                } else {
                    0.
                };
                (bd.printed - from) / (bd.storeys as f32 - from)
            } else if bd.lost > 0 {
                0.
            } else {
                // How whole it is.
                let n = bd.floors.len().max(1) as f32;
                let hp = bd.floors.iter().map(|f| f.hp).sum::<f32>() / (n * bd.most_hp());
                let out = |f: &crate::print::Floor| (f.holes | f.dents).count_ones();
                let out = bd.floors.iter().map(out).sum::<u32>() as f32;
                hp.min(1. - out / (n * 12.))
            }
        }
        Job::Pipe(k) => w.nodes[k].laid / w.len_of(k).max(0.1),
        Job::Track(k) => w.track.runs[k].laid / w.track.len_of(k).max(0.1),
        Job::MendPipe(k) => w.nodes[k].mend / MEND_T,
        Job::MendTrack(k) => w.track.runs[k].mend / MEND_T,
        Job::Cut(id) => match g.wrecks.iter().position(|w| w.id == id) {
            Some(i) => {
                let wr = &g.wrecks[i];
                let on = side(Side::Cut(i)) / print::CUT_T;
                (wr.cut as f32 + on) / print::pieces(wr.ch) as f32
            }
            None => 1.,
        },
    };
    clamp(k, 0., 1.)
}
/// What holding B on `p` takes away for all its metal back, if anything.
pub fn removable(g: &Game, c: usize, p: Point) -> Option<works::Gone> {
    let w = works_of(g, c);
    match p {
        Point::Building(b) if g.cities[c].buildings[b].kind.plated() => {
            Some(works::Gone::Building(b))
        }
        Point::Pipe(k) if w.is_end(k) => Some(works::Gone::Pipe(k)),
        Point::Track(k) if w.track.spare(k, w.spot) => Some(works::Gone::Track(k)),
        _ => None,
    }
}

// ---- The surgeon ----

/// Where arm `k` folds to, and its shoulder: as on a furnace, at its own size.
pub fn rest(base: V3, k: usize) -> V3 {
    base + print::rest(V3::ZERO, k) * SIZE
}
/// What it's about, for the line by it.
pub fn doing(g: &Game, c: usize) -> At {
    let (w, s) = (works_of(g, c), &g.cities[c].surgeon);
    if w.knocked > 0. {
        return At::Out(w.knocked);
    }
    if let Some(a) = w.lead.and_then(|j| s.arms.iter().find(|a| a.on == Some(j))) {
        let j = a.on.unwrap();
        return if a.dry { At::Dry(j) } else { At::Working(j) };
    }
    if w.rolling {
        return At::Rolling;
    }
    if let Some(a) = s.arms.iter().find(|a| a.on.is_some()) {
        let j = a.on.unwrap();
        return if a.dry { At::Dry(j) } else { At::Working(j) };
    }
    if w.stay.is_some() {
        At::Staying
    } else {
        At::Idle
    }
}
/// The jobs in its queue it can get to, in order; then what's broken round where it stays.
fn todo(g: &Game, c: usize) -> Vec<(Job, bool)> {
    let w = works_of(g, c);
    let mut all: Vec<(Job, bool)> = w.queue.iter().map(|&j| (j, false)).collect();
    if let Some(s) = w.stay {
        let near = |j: &Job| flat(job_at(g, c, *j), s) <= REACH && !w.queue.contains(j);
        all.extend(broken(g, c).into_iter().filter(near).map(|j| (j, true)));
    }
    all
}
/// A frame of it: it rolls, and its arms work.
pub fn step(g: &mut Game, c: usize, dt: f32) {
    tidy(g, c);
    knocks(g, c, dt);
    let out = works_of(g, c).knocked > 0.;
    // A run of track with its far end joined up and not its near one is laid from the far one.
    turn_runs(works_mut(g, c));
    let all = if out { vec![] } else { todo(g, c) };
    let w = works_of(g, c);
    let here = g.cities[c].surgeon.base;
    // The first it can get to, and the way there.
    let lead = all.iter().find_map(|&(j, _)| {
        let at = job_at(g, c, j);
        let lays = matches!(j, Job::Pipe(_) | Job::Track(_));
        let d = flat(at, here);
        if d <= if lays { LAY_R } else { WORK_R } {
            return Some((j, true, None));
        }
        let near = lays
            .then(|| w.track.stand(w.spot, at, LAY_R - INSIDE))
            .flatten();
        let (_, way) = near.or_else(|| w.track.stand(w.spot, at, WORK_R - INSIDE))?;
        Some((j, d <= WORK_R, Some(way)))
    });
    let mut way = lead.as_ref().and_then(|l| l.2.clone());
    if let (None, Some(s), false) = (&lead, w.stay, out) {
        way = w.track.near(s).and_then(|n| w.track.way(w.spot, n.0));
    }
    let gap = way.as_ref().and_then(|p| w.track.gap_on(p));
    let gap = gap.map(Job::MendTrack);
    // Its arms: a gap in the way, the job, and those after it it can reach from here.
    let reach = |j: &Job| flat(job_at(g, c, *j), here) <= WORK_R;
    let mut on: Vec<Job> = gap.filter(reach).into_iter().collect();
    if let Some((j, true, _)) = &lead {
        let i = all.iter().position(|a| a.0 == *j).unwrap_or(0);
        for (q, _) in &all[i..] {
            if !on.contains(q) && reach(q) {
                on.push(*q);
            }
        }
    }
    on.truncate(ARMS);
    // It rolls.
    let mut rolling = false;
    if let Some(s) = way.as_ref().and_then(|p| w.track.roll(p, ROLL * dt)) {
        rolling = flat(w.track.at(s), w.track.at(w.spot)) > ROLL * dt * 0.3;
        works_mut(g, c).spot = s;
    }
    let w = works_mut(g, c);
    (w.rolling, w.lead) = (rolling, lead.map(|l| l.0));
    w.way = way.map(|p| p.legs).unwrap_or_default();
    let w = works_of(g, c);
    let base = w.track.high(&g.ter, w.spot);
    g.cities[c].surgeon.base = base;
    // Those still at theirs stay at it; the rest go to the arms with none.
    for k in 0..ARMS {
        let a = &mut g.cities[c].surgeon.arms[k];
        if a.on.is_some_and(|j| !on.contains(&j)) {
            (a.on, a.side_t, a.dry) = (None, 0., false);
        }
    }
    for j in on {
        let arms = &mut g.cities[c].surgeon.arms;
        if arms.iter().all(|a| a.on != Some(j)) {
            if let Some(a) = arms.iter_mut().find(|a| a.on.is_none()) {
                (a.on, a.side_t) = (Some(j), 0.);
            }
        }
    }
    for k in 0..ARMS {
        arm(g, c, k, out, dt);
    }
}
/// Jobs that are done, or that there's nothing left of, leave the queue.
fn tidy(g: &mut Game, c: usize) {
    let keep: Vec<Job> = {
        let q = &works_of(g, c).queue;
        q.iter().copied().filter(|&j| live(g, c, j)).collect()
    };
    works_mut(g, c).queue = keep;
}
fn turn_runs(w: &mut Works) {
    let (d, _) = w.track.far(w.spot);
    for k in 0..w.track.runs.len() {
        let r = &mut w.track.runs[k];
        if !r.gone && r.laid <= 0. && d[r.b] < d[r.a] {
            std::mem::swap(&mut r.a, &mut r.b);
        }
    }
}
/// Arm `k` at its job for a frame; with none, folded; knocked out, hanging.
fn arm(g: &mut Game, c: usize, k: usize, out: bool, dt: f32) {
    let base = g.cities[c].surgeon.base;
    let j = g.cities[c].surgeon.arms[k].on;
    let sweep = g.cities[c].surgeon.arms[k].sweep;
    // What's being mended or cut, for `print.rs`'s hands.
    let side = match j {
        Some(Job::Build(b)) => {
            restore(g, c, b);
            (!g.cities[c].buildings[b].waiting()).then_some(Side::Mend(b))
        }
        Some(Job::Cut(id)) => g.wrecks.iter().position(|w| w.id == id).map(Side::Cut),
        _ => None,
    };
    let job = match j {
        Some(Job::Build(b)) if side.is_none() => Some(b),
        _ => None,
    };
    let to = match j {
        _ if out => {
            let a = print::shoulder_a(k);
            base + v3(a.sin() * 3.5, 1.5, a.cos() * 3.5)
        }
        None => rest(base, k),
        Some(j) => match (side, job) {
            (Some(s), _) => print::side_at(g, c, k, s),
            (_, Some(b)) => print::over(g, c, k, b),
            _ => {
                let wig = v3((sweep * 0.7).sin(), 0., (sweep * 0.9).cos()) * 0.7;
                job_at(g, c, j) + wig + v3(0., 1.4, 0.)
            }
        },
    };
    let a = &mut g.cities[c].surgeon.arms[k];
    if a.side != side {
        a.side_t = 0.;
    }
    (a.job, a.side) = (job, side);
    let near = print::swing(a, to, dt);
    let Some(j) = j.filter(|_| near) else { return };
    match (j, side, job) {
        (_, Some(s), _) => print::side_work(g, c, k, s, dt),
        (_, _, Some(b)) => print::print_on(g, c, k, b, dt),
        _ => pipes_and_track(g, c, k, j, dt),
    }
}
/// A building's lost storeys are to be printed again.
fn restore(g: &mut Game, c: usize, b: usize) {
    let bd = &mut g.cities[c].buildings[b];
    if bd.kind == Kind::Temple {
        if bd.storeys == 0 {
            bd.set_storeys(1);
        }
    } else if bd.lost > 0 {
        let n = (bd.storeys + bd.lost).min(print::most(bd));
        bd.set_storeys(n);
        bd.lost = 0;
    }
}
/// Pipe or track laid on a little, for its metal, or a break in it mended.
fn pipes_and_track(g: &mut Game, c: usize, k: usize, j: Job, dt: f32) {
    let City3 { w, metal, arm } = split(g, c, k);
    let mut done = false;
    match j {
        Job::Pipe(n) => {
            let m = (works::LAY_V * dt).min(w.len_of(n) - w.nodes[n].laid);
            arm.dry = *metal < m * works::PIPE_METAL;
            if !arm.dry {
                *metal -= m * works::PIPE_METAL;
                w.nodes[n].laid += m;
                done = w.nodes[n].laid >= w.len_of(n) - 1e-2;
            }
        }
        Job::Track(r) => {
            let m = (LAY_V * dt).min(w.track.len_of(r) - w.track.runs[r].laid);
            arm.dry = *metal < m * METAL;
            if !arm.dry {
                *metal -= m * METAL;
                w.track.runs[r].laid += m;
                done = w.track.done(r);
            }
        }
        Job::MendPipe(n) => {
            let n = &mut w.nodes[n];
            n.mend += dt;
            if n.mend >= MEND_T {
                (n.broken, n.mend, done) = (None, 0., true);
            }
        }
        Job::MendTrack(r) => {
            let r = &mut w.track.runs[r];
            r.mend += dt;
            if r.mend >= MEND_T {
                (r.broken, r.mend, done) = (None, 0., true);
            }
        }
        _ => {}
    }
    if arm.dry {
        return;
    }
    let beat = |s: f32| (s / 5.) as i32;
    let was = arm.sweep;
    arm.sweep += dt * 9.;
    let (tick, tip) = (beat(arm.sweep) != beat(was), arm.tip);
    if done {
        g.sfx(Sfx::Raise(0.4), Some(tip));
    } else if tick {
        g.sfx(Sfx::Mend, Some(tip));
    }
}
struct City3<'a> {
    w: &'a mut Works,
    metal: &'a mut f32,
    arm: &'a mut print::Arm,
}
fn split(g: &mut Game, c: usize, k: usize) -> City3<'_> {
    let city = &mut g.cities[c];
    City3 {
        w: city.works.as_mut().unwrap(),
        metal: &mut city.furnace.metal,
        arm: &mut city.surgeon.arms[k],
    }
}
/// The metal the surgeon's jobs in hand still want, kept back for them (`works::owed`).
pub fn owed(city: &crate::city::City) -> f32 {
    let w = city.works.as_ref().unwrap();
    let on = city.surgeon.arms.iter().filter_map(|a| a.on);
    let lead = w
        .lead
        .filter(|j| city.surgeon.arms.iter().all(|a| a.on != Some(*j)));
    on.chain(lead)
        .map(|j| match j {
            Job::Build(b) => {
                let bd = &city.buildings[b];
                if bd.waiting() || bd.lost > 0 {
                    (bd.printed.floor() + 1. - bd.printed) * bd.kind.cost()
                } else {
                    1.
                }
            }
            Job::Pipe(k) => (w.len_of(k) - w.nodes[k].laid) * works::PIPE_METAL,
            Job::Track(k) => (w.track.len_of(k) - w.track.runs[k].laid) * METAL,
            _ => 0.,
        })
        .sum()
}
/// A leg going right by it knocks it out for a while: it's never broken.
fn knocks(g: &mut Game, c: usize, dt: f32) {
    let base = g.cities[c].surgeon.base;
    let w = works_of(g, c);
    let by = w.track.runs().any(|(k, a, b)| {
        let r = &w.track.runs[k];
        let near = |t| flat(on_run(a, b, t), base) < KNOCK_R;
        g.time - r.broke_at < 0.2 && r.broken.is_some_and(near)
    });
    let w = works_mut(g, c);
    w.knocked = (w.knocked - dt).max(0.);
    if !by || w.knocked > KNOCK_T - 5. {
        return;
    }
    let new = w.knocked <= 0.;
    w.knocked = KNOCK_T;
    if new {
        let near = 1. - ((base - g.eye).len() / 140.).min(1.);
        feel(g, Feel::StoreyDown, None, near, 0., None, Some(base));
        g.sfx(Sfx::Crunch(1.), Some(base));
        crate::effects::explode(g, base + v3(0., 4., 0.), false);
        tell(g, c, names::SURGEON_OUT);
    }
}
/// The cockpit says what's broken, while you're off in a body.
pub fn tell(g: &mut Game, c: usize, line: &str) {
    if g.surgeon().is_some() || g.time < works_of(g, c).said + SAID {
        return;
    }
    works_mut(g, c).said = g.time;
    g.say(line, true, 0.);
}

// ---- What feet do ----

/// Something big (where it is and how wide, `by`) running into a leg knocks it out, and the beam
/// breaks there. Where.
pub fn barge(w: &mut Works, by: &[(V3, f32)], now: f32) -> Vec<V3> {
    let mut broke = vec![];
    for (k, t, p) in w.legs() {
        let hit = by.iter().any(|(m, r)| flat(*m, p) < r + LEG_R + 0.3);
        if hit && w.track.runs[k].broken.is_none() {
            let r = &mut w.track.runs[k];
            (r.broken, r.broke_at, r.mend) = (Some(t), now, 0.);
            broke.push(p);
        }
    }
    broke
}

// ---- Raiders ----

/// Raiders sent when it's time; each after what's nearest it, and off home when it's done enough.
pub fn raids(g: &mut Game, c: usize, dt: f32) {
    if g.time >= works_of(g, c).raid_next {
        works_mut(g, c).raid_next += RAID_EVERY;
        come(g, c);
    }
    let mut all = std::mem::take(&mut works_mut(g, c).raiders);
    all.retain(|r| g.mechs[r.id].alive);
    let mut home = vec![];
    for r in all.iter_mut() {
        if flat(g.mechs[r.id].pos(), g.cities[c].pos) < LAY + 30. {
            r.t += dt;
        }
        // (between breaks it goes on round the city, for a run at the next)
        r.rest = (r.rest - dt).max(0.);
        if let Some((q, had)) = r.quarry {
            if still(g, c, q, had) {
                continue;
            }
            r.broke += 1;
            r.quarry = None;
            r.rest = RAID_REST;
        }
        if r.rest > 0. && r.broke < RAID_BREAKS && r.t <= RAID_T {
            continue;
        }
        r.quarry = pick(g, c, g.mechs[r.id].pos()).map(|q| (q, lost_of(g, c, q)));
        if r.broke >= RAID_BREAKS || r.t > RAID_T || r.quarry.is_none() {
            home.push(r.id);
        }
    }
    all.retain(|r| {
        let done = home.contains(&r.id) || r.t > RAID_T;
        if done {
            g.mechs[r.id].ai.order = Some(crate::raid::Order::March(c));
            works_mut(g, c).leaving.push(r.id);
        }
        !done
    });
    works_mut(g, c).raiders = all;
}
fn come(g: &mut Game, c: usize) {
    let n = 1 + crate::factory::standing(g, c) / RAID_PER;
    let team = 1 - g.cities[c].team.min(1);
    let o = g.cities[c].pos;
    let w = works_mut(g, c);
    w.raid_n += 1;
    // (each from another side)
    let a = 2.1 + w.raid_n as f32 * 2.4;
    let mut any = false;
    for k in 0..n {
        let a = a + (k as f32 - (n - 1) as f32 / 2.) * 0.08;
        let at = o + v3(a.sin(), 0., a.cos()) * RAID_FROM;
        let at = v3(at.x, g.ter.height(at.x, at.z), at.z);
        let Some(id) = works::fresh(g, Ch::Jackal, team, at, a + PI) else {
            continue;
        };
        g.mechs[id].ai.order = Some(crate::raid::Order::Wreck(c));
        works_mut(g, c).raiders.push(Raider {
            id,
            quarry: None,
            broke: 0,
            rest: 0.,
            t: 0.,
        });
        any = true;
    }
    if any {
        g.sfx(Sfx::Alarm, None);
        g.say(names::RAID, true, 0.);
    }
}
fn lost_of(g: &Game, c: usize, q: Quarry) -> u8 {
    match q {
        Quarry::Building(b) => g.cities[c].buildings[b].lost,
        _ => 0,
    }
}
/// Whether `q` is still there to break.
fn still(g: &Game, c: usize, q: Quarry, had: u8) -> bool {
    let w = works_of(g, c);
    match q {
        Quarry::Pipe(k) => !w.nodes[k].gone && w.nodes[k].broken.is_none(),
        Quarry::Track(k) => !w.track.runs[k].gone && w.track.runs[k].broken.is_none(),
        Quarry::Building(b) => {
            let bd = &g.cities[c].buildings[b];
            bd.standing() > 0 && bd.lost <= had
        }
        Quarry::Surgeon => w.knocked <= 0.,
    }
}
/// Where on `q` is nearest `from`.
fn quarry_at(g: &Game, c: usize, q: Quarry, from: V3) -> V3 {
    let w = works_of(g, c);
    let on = |a: V3, b: V3, laid: f32| {
        let len = flat(a, b);
        // (not right at an end: a foot has to come down on it)
        let t = along(a, b, from).0;
        on_run(a, b, t.clamp(len.min(2.), (laid - 2.).max(len.min(2.))))
    };
    match q {
        Quarry::Pipe(k) => {
            let a = w.nodes[w.nodes[k].up].pos;
            on(a, w.nodes[k].pos, w.nodes[k].laid)
        }
        // (a leg of it)
        Quarry::Track(k) => leg_by(w, from, |r| r == k).unwrap_or(from),
        Quarry::Building(b) => g.cities[c].buildings[b].pos,
        // (the leg it's by)
        Quarry::Surgeon => {
            let at = g.cities[c].surgeon.base;
            leg_by(w, at, |_| true).unwrap_or(at)
        }
    }
}
/// The leg nearest `p`, of the runs `of` says.
fn leg_by(w: &Works, p: V3, of: impl Fn(usize) -> bool) -> Option<V3> {
    let legs = w.legs().into_iter().filter(|l| of(l.0)).map(|l| l.2);
    legs.min_by(|a, b| flat(*a, p).total_cmp(&flat(*b, p)))
}
fn pick(g: &Game, c: usize, from: V3) -> Option<Quarry> {
    let w = works_of(g, c);
    let o = g.cities[c].pos;
    let pipes = w.runs().map(|r| r.0).filter(|&k| w.nodes[k].laid > 6.);
    let track = w.track.runs().map(|r| r.0);
    let track = track.filter(|&k| leg_by(w, from, |r| r == k).is_some());
    let homes = (0..g.cities[c].buildings.len()).filter(|&b| {
        g.cities[c].buildings[b].kind.plated() && g.cities[c].buildings[b].storeys > 0
    });
    let s = g.cities[c].surgeon.base;
    let by_leg = leg_by(w, s, |_| true).is_some_and(|p| flat(p, s) < KNOCK_R);
    pipes
        .map(Quarry::Pipe)
        .chain(track.map(Quarry::Track))
        .chain(homes.map(Quarry::Building))
        .chain([Quarry::Surgeon].into_iter().filter(|_| by_leg))
        .filter(|&q| still(g, c, q, lost_of(g, c, q)))
        .map(|q| (q, quarry_at(g, c, q, from)))
        // (nothing right by the furnace: it's solid)
        .filter(|(_, p)| flat(*p, o) > FURNACE_R + 5.)
        .min_by(|a, b| flat(a.1, from).total_cmp(&flat(b.1, from)))
        .map(|x| x.0)
}
/// Whether raider `id` is picking its way through a city, breaking nothing: by something, and not
/// on its run at what it's after (nor is one on its way home).
pub fn creeps(g: &Game, id: MechId) -> bool {
    let m = &g.mechs[id];
    let c = match m.ai.order {
        Some(crate::raid::Order::Wreck(c) | crate::raid::Order::March(c)) => c,
        _ => return false,
    };
    let Some(w) = &g.cities[c].works else {
        return false;
    };
    let p = m.pos();
    let r = w.raiders.iter().find(|r| r.id == id);
    if let Some((q, _)) = r.and_then(|r| r.quarry) {
        if flat(quarry_at(g, c, q, p), p) < RUN_UP {
            return false;
        }
    }
    let by = |a: V3, b: V3| along(a, b, p).1 < CREEP_R;
    w.runs().any(|(_, a, b)| by(a, b))
        || w.track.runs().any(|(_, a, b)| by(a, b))
        || (g.cities[c].buildings.iter())
            .any(|b| b.standing() > 0 && flat(b.pos, p) < CREEP_R + HOME_W / 2.)
}
/// Where raider `id` is headed: past what it's after, so it runs right over it.
pub fn raider_to(g: &Game, c: usize, id: MechId) -> V3 {
    let (from, o) = (g.mechs[id].pos(), g.cities[c].pos);
    let after = |r: &&Raider| r.id == id;
    let w = g.cities[c].works.as_ref();
    let q = w.and_then(|w| w.raiders.iter().find(after)?.quarry);
    let Some((q, _)) = q else {
        // On round the city, a way out from it.
        let a = (from.x - o.x).atan2(from.z - o.z) + 0.5;
        let far = flat(from, o).clamp(80., 130.);
        return o + v3(a.sin(), 0., a.cos()) * far;
    };
    let at = quarry_at(g, c, q, from);
    at + v3(at.x - from.x, 0., at.z - from.z).norm() * 12.
}
