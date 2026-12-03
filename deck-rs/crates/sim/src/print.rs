//! Placing buildings and printing them (docs/specs/13-furnace-and-surgeon.md). The owner,
//! 2026-12-03: "For now lets just have it place and and then print automatically"; placing with
//! Y for BUILD, snapping, A to place: "lets start with this".
//!
//! A city fans out round its furnace in rings and spokes: 8 spokes, and rings of plots across them
//! (`RINGS`), as far as the surgeon reaches. A plot is where a ring crosses the gap between two
//! spokes. The temple stands on the first ring, on the spoke opposite the yard, its door facing
//! out. Homes go on the plots, up to 3 storeys on the inner rings and 2 on the outer
//! (`docs/specs/08-buildings.md`'s mound).
//!
//! In BUILD you pick what to place (HOME, or TEMPLE if the city has none); the plan snaps to the
//! nearest plot it fits, or over a home with room, a storey on it; A places it. Placed, it's a job
//! in the queue. The surgeon's arms take the jobs in turn, swing out over the plot and print it
//! layer by layer, drawing the furnace's metal as they go; with none, they wait over it. Done, the
//! building settles with a little thunk, and the robots near cheer.
//!
//! Or the city builds itself (`Build::Auto`; the owner, 2026-12-03: "Im wondering if there is even
//! a solid gameplay element with the building or if it should just be rts style management with
//! auto printing instead of manually building", then "Add the auto switch"): no BUILD, and each
//! city queues what it needs, one job at a time (`auto`).
use crate::city::{self, ARMS, MAST_H};
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// The rings' radii (m) from the furnace's middle, and the most storeys a home has on each.
pub const RINGS: [f32; 3] = [28., 40., 52.];
pub const MOST: [u8; 3] = [3, 3, 2];
/// Spokes, and so plots a ring.
pub const SPOKES: usize = 8;
/// A home's storey: its height (a cultist is 1.6 m), what it costs and how long it prints
/// (the browser's `buildTime`). The temple likewise (the browser's factory: 60 ore). Balance-
/// relevant: placeholders.
pub const STOREY_H: f32 = 2.4;
pub const STOREY_METAL: f32 = 8.;
pub const STOREY_T: f32 = 6.;
pub const TEMPLE_H: f32 = 12.;
pub const TEMPLE_METAL: f32 = 60.;
pub const TEMPLE_T: f32 = 15.;
/// The temple's footprint, a circle this wide for what walks round it.
pub const TEMPLE_R: f32 = 9.;
/// A home's footprint, square, this wide.
pub const HOME_W: f32 = 7.;
/// Layers a storey prints in (a tick each).
pub const LAYERS: f32 = 8.;
/// An arm's tip: how quickly it gets where it's going (a spring, rad/s), and how near it must be
/// to print.
const ARM_W: f32 = 2.6;
const ARM_NEAR: f32 = 3.;
/// The arms' shoulders on the column, below its top.
pub const SHOULDER_DOWN: f32 = 9.;

/// How a city's buildings come (DEVELOPER's BUILDING, to compare): it prints what it needs by
/// itself, or you place them in BUILD.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Build {
    #[default]
    Auto,
    Place,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Home,
    Temple,
}
impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Home, Kind::Temple];
    pub fn cost(self) -> f32 {
        match self {
            Kind::Home => STOREY_METAL,
            Kind::Temple => TEMPLE_METAL,
        }
    }
    pub fn time(self) -> f32 {
        match self {
            Kind::Home => STOREY_T,
            Kind::Temple => TEMPLE_T,
        }
    }
    /// One storey's (or the temple's) height.
    pub fn storey_h(self) -> f32 {
        match self {
            Kind::Home => STOREY_H,
            Kind::Temple => TEMPLE_H,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Building {
    pub kind: Kind,
    /// Its plot: the ring, and the gap between spokes (the temple: the first of its two).
    pub ring: usize,
    pub gap: usize,
    /// Its middle on the ground, and which way its door faces (out from the furnace).
    pub pos: V3,
    pub yaw: f32,
    /// Storeys it is to have (the temple: 1), and how many are printed (part of one while
    /// printing).
    pub storeys: u8,
    pub printed: f32,
    /// When its waiting storey went in the queue (the arms take the oldest first).
    pub queued: u32,
    /// Seconds since a storey was finished (its settle, the lamp, the cheer); large when long ago.
    pub done_t: f32,
    /// What it's making (`factory.rs`): seconds into it.
    pub making: f32,
}
impl Building {
    pub fn waiting(&self) -> bool {
        self.printed < self.storeys as f32
    }
    /// How tall it is now, printed so far.
    pub fn height(&self) -> f32 {
        self.printed * self.kind.storey_h()
    }
}
/// A surgeon's arm: its tip, and the job (a building) it's printing.
#[derive(Clone, Debug)]
pub struct Arm {
    pub tip: V3,
    pub tv: V3,
    pub job: Option<usize>,
    /// The nozzle's sweep back and forth over the plot (rad), and whether it's waiting for metal.
    pub sweep: f32,
    pub dry: bool,
}
impl Arm {
    /// Folded up against the column, arm `k` of `ARMS`.
    pub fn folded(base: V3, k: usize) -> Arm {
        Arm {
            tip: rest(base, k),
            tv: V3::ZERO,
            job: None,
            sweep: 0.,
            dry: false,
        }
    }
}
/// Where arm `k` folds to: tucked in under its shoulder.
pub fn rest(base: V3, k: usize) -> V3 {
    let a = shoulder_a(k);
    base + v3(a.sin() * 7., MAST_H - SHOULDER_DOWN - 14., a.cos() * 7.)
}
/// Which way round the column arm `k`'s shoulder faces.
pub fn shoulder_a(k: usize) -> f32 {
    k as f32 * TAU / ARMS as f32 + 0.5
}
/// Arm `k`'s shoulder on the column.
pub fn shoulder(base: V3, k: usize) -> V3 {
    let a = shoulder_a(k);
    base + v3(a.sin() * 2.2, MAST_H - SHOULDER_DOWN, a.cos() * 2.2)
}

/// The angle of the gap `gap` (between spoke `gap` and the next), and of spoke `s`.
fn spoke_a(s: f32) -> f32 {
    let d = city::yard_dir();
    d.x.atan2(d.z) + s * TAU / SPOKES as f32
}
/// A plot's middle on the ground.
pub fn plot_pos(g: &Game, c: usize, ring: usize, gap: usize) -> V3 {
    let a = spoke_a(gap as f32 + 0.5);
    let at = g.cities[c].pos + v3(a.sin(), 0., a.cos()) * RINGS[ring];
    v3(at.x, g.ter.height(at.x, at.z), at.z)
}
/// The temple's plot: the first ring, the two gaps either side of the spoke opposite the yard.
pub const TEMPLE_GAP: usize = SPOKES / 2 - 1;
fn temple_pos(g: &Game, c: usize) -> V3 {
    let a = spoke_a((SPOKES / 2) as f32);
    let at = g.cities[c].pos + v3(a.sin(), 0., a.cos()) * (RINGS[0] + 2.);
    v3(at.x, g.ter.height(at.x, at.z), at.z)
}
/// Whether plot (`ring`, `gap`) is taken: a home on it, or the temple across it.
fn taken(g: &Game, c: usize, ring: usize, gap: usize) -> Option<usize> {
    g.cities[c].buildings.iter().position(|b| match b.kind {
        Kind::Home => b.ring == ring && b.gap == gap,
        Kind::Temple => ring == 0 && (gap == TEMPLE_GAP || gap == TEMPLE_GAP + 1),
    })
}
pub fn temple(g: &Game, c: usize) -> Option<usize> {
    g.cities[c]
        .buildings
        .iter()
        .position(|b| b.kind == Kind::Temple)
}

/// What A would place, where: a new building on a plot, or a storey on a home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    New {
        kind: Kind,
        ring: usize,
        gap: usize,
        pos: V3,
    },
    Storey {
        b: usize,
    },
}
/// The plan for `kind` nearest `at` in city `c`: the nearest free plot, or home with room for a
/// storey more; the temple only on its own plot, and only if the city has none.
pub fn plan(g: &Game, c: usize, kind: Kind, at: V3) -> Option<Plan> {
    match kind {
        Kind::Temple => {
            let free = temple(g, c).is_none()
                && taken(g, c, 0, TEMPLE_GAP).is_none()
                && taken(g, c, 0, TEMPLE_GAP + 1).is_none();
            free.then(|| Plan::New {
                kind,
                ring: 0,
                gap: TEMPLE_GAP,
                pos: temple_pos(g, c),
            })
        }
        Kind::Home => {
            let mut best: Option<(Plan, f32)> = None;
            for (ring, &most) in MOST.iter().enumerate() {
                for gap in 0..SPOKES {
                    let pos = plot_pos(g, c, ring, gap);
                    let p = match taken(g, c, ring, gap) {
                        None => Plan::New {
                            kind,
                            ring,
                            gap,
                            pos,
                        },
                        Some(b) => {
                            let bd = &g.cities[c].buildings[b];
                            if bd.kind != Kind::Home || bd.storeys >= most {
                                continue;
                            }
                            Plan::Storey { b }
                        }
                    };
                    let d = hypot2(pos.x - at.x, pos.z - at.z);
                    if best.as_ref().is_none_or(|x| d < x.1) {
                        best = Some((p, d));
                    }
                }
            }
            best.map(|x| x.0)
        }
    }
}
/// Where a plan stands on the ground.
pub fn plan_pos(g: &Game, c: usize, p: Plan) -> V3 {
    match p {
        Plan::New { pos, .. } => pos,
        Plan::Storey { b } => g.cities[c].buildings[b].pos,
    }
}
/// The kinds BUILD offers in city `c` (the temple only if it has none).
pub fn offered(g: &Game, c: usize) -> Vec<Kind> {
    Kind::ALL
        .into_iter()
        .filter(|&k| k != Kind::Temple || temple(g, c).is_none())
        .collect()
}

/// Place plan `p` in city `c`: a new building waiting to print, or a storey more on a home.
pub fn place(g: &mut Game, c: usize, p: Plan) {
    g.print_seq += 1;
    let seq = g.print_seq;
    match p {
        Plan::New {
            kind,
            ring,
            gap,
            pos,
        } => {
            let o = g.cities[c].pos;
            g.cities[c].buildings.push(Building {
                kind,
                ring,
                gap,
                pos,
                yaw: (pos.x - o.x).atan2(pos.z - o.z),
                storeys: 1,
                printed: 0.,
                queued: seq,
                done_t: 1e3,
                making: 0.,
            });
        }
        Plan::Storey { b } => {
            let bd = &mut g.cities[c].buildings[b];
            if !bd.waiting() {
                bd.queued = seq;
            }
            bd.storeys += 1;
        }
    }
}
/// A city's first buildings, already standing: the temple, and four one-storey homes on the first
/// ring either side of the yard's spoke and the temple's (16 robots' room, `crowd::START`).
pub fn first(g: &mut Game, c: usize) {
    let mut plans = vec![plan(g, c, Kind::Temple, V3::ZERO)];
    for gap in [0, SPOKES - 1, 2, SPOKES - 3] {
        plans.push(Some(Plan::New {
            kind: Kind::Home,
            ring: 0,
            gap,
            pos: plot_pos(g, c, 0, gap),
        }));
    }
    for p in plans.into_iter().flatten() {
        place(g, c, p);
    }
    for b in g.cities[c].buildings.iter_mut() {
        b.printed = b.storeys as f32;
    }
}

/// BUILD's presses, up at city `c`'s surgeon: Y on and off; in BUILD, the D-pad's sides pick what,
/// A places, B leaves. Returns whether it took the press (so B doesn't also go to the next city).
pub fn control(g: &mut Game, c: usize, i: &Input) -> bool {
    if g.build == Build::Auto {
        return false; // the city builds itself: no BUILD
    }
    if i.build {
        let on = !g.cities[c].surgeon.build;
        g.cities[c].surgeon.build = on;
        if on && !offered(g, c).contains(&g.cities[c].surgeon.choice) {
            g.cities[c].surgeon.choice = Kind::Home;
        }
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if !g.cities[c].surgeon.build {
        return false;
    }
    if i.next_city {
        g.cities[c].surgeon.build = false;
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if i.prev || i.next {
        let list = offered(g, c);
        let now = list
            .iter()
            .position(|&k| k == g.cities[c].surgeon.choice)
            .unwrap_or(0);
        let n = list.len() as i32;
        let k = (now as i32 + if i.next { 1 } else { -1 }).rem_euclid(n) as usize;
        g.cities[c].surgeon.choice = list[k];
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if i.place {
        let s = &g.cities[c].surgeon;
        let (kind, at) = (s.choice, s.gaze);
        match plan(g, c, kind, at) {
            Some(p) => {
                place(g, c, p);
                let at = plan_pos(g, c, p);
                g.sfx(Sfx::Place(true), Some(at));
                feel(g, Feel::Place, None, 1., 0., None, None);
                // A plan that's now full moves on; a temple placed, back to homes.
                if kind == Kind::Temple {
                    g.cities[c].surgeon.choice = Kind::Home;
                }
            }
            None => g.sfx(Sfx::Place(false), None),
        }
        return true;
    }
    false
}

/// Every surgeon's arms: each takes the oldest job nobody has, swings out over it and prints it,
/// drawing metal as it goes; idle, it folds up. And the buildings' settle after a storey.
pub fn step(g: &mut Game, dt: f32) {
    for c in 0..g.cities.len() {
        for b in g.cities[c].buildings.iter_mut() {
            b.done_t += dt;
        }
        if g.build == Build::Auto {
            g.cities[c].surgeon.build = false;
            auto(g, c);
        }
        for k in 0..ARMS {
            arm(g, c, k, dt);
        }
    }
    crate::factory::step(g, dt);
}
/// The city builds itself (`Build::Auto`): with nothing printing, the temple if it has none, else
/// a storey (on a home with room, or a new home) when its robots are within a storey of filling
/// their room. Nearest the furnace first, so the city grows out from its middle. The room it adds
/// is filled by its homes, which needs more room: the city grows as fast as its metal lets it.
pub fn auto(g: &mut Game, c: usize) {
    use crate::factory::{people, room, PER_STOREY};
    if g.cities[c].buildings.iter().any(|b| b.waiting()) {
        return;
    }
    let o = g.cities[c].pos;
    let p = if temple(g, c).is_none() {
        plan(g, c, Kind::Temple, o)
    } else if room(g, c) < people(g, c) + PER_STOREY {
        plan(g, c, Kind::Home, o)
    } else {
        None
    };
    if let Some(p) = p {
        place(g, c, p);
        let at = plan_pos(g, c, p);
        g.sfx(Sfx::Place(true), Some(at));
    }
}
fn arm(g: &mut Game, c: usize, k: usize, dt: f32) {
    let city = &g.cities[c];
    // A job: the oldest waiting building no other arm has.
    let job = match city.surgeon.arms[k].job {
        Some(b) if city.buildings.get(b).is_some_and(|b| b.waiting()) => Some(b),
        _ => {
            let mine: Vec<usize> = (0..ARMS)
                .filter(|&j| j != k)
                .filter_map(|j| city.surgeon.arms[j].job)
                .collect();
            (0..city.buildings.len())
                .filter(|&b| city.buildings[b].waiting() && !mine.contains(&b))
                .min_by_key(|&b| city.buildings[b].queued)
        }
    };
    let base = city.pos;
    // Where its tip goes: over the plot, sweeping across it just above what's printed; or home.
    let a = &mut g.cities[c].surgeon.arms[k];
    a.job = job;
    let target = match job {
        Some(b) => {
            let bd = &g.cities[c].buildings[b];
            let w = match bd.kind {
                Kind::Home => HOME_W * 0.4,
                Kind::Temple => TEMPLE_R * 0.7,
            };
            let a = &g.cities[c].surgeon.arms[k];
            let (s, co) = (bd.yaw.sin(), bd.yaw.cos());
            let across = v3(co, 0., -s) * (a.sweep.sin() * w);
            let along = v3(s, 0., co) * ((a.sweep * 0.37).cos() * w * 0.6);
            bd.pos + across + along + v3(0., bd.height() + 1.2, 0.)
        }
        None => rest(base, k),
    };
    // A critically damped spring to it.
    let a = &mut g.cities[c].surgeon.arms[k];
    let acc = (target - a.tip) * (ARM_W * ARM_W) - a.tv * (2. * ARM_W);
    a.tv += acc * dt;
    a.tip += a.tv * dt;
    let near = hypot2(target.x - a.tip.x, target.z - a.tip.z) < ARM_NEAR;
    let Some(b) = job else {
        a.dry = false;
        return;
    };
    if !near {
        return;
    }
    // Printing: a share of a storey a frame, and its share of the metal, if the furnace has it.
    let kind = g.cities[c].buildings[b].kind;
    let need = kind.cost() * dt / kind.time();
    let dry = g.cities[c].furnace.metal < need;
    g.cities[c].surgeon.arms[k].dry = dry;
    if dry {
        return;
    }
    g.cities[c].furnace.metal -= need;
    let a = &mut g.cities[c].surgeon.arms[k];
    a.sweep += dt * 9.;
    let bd = &mut g.cities[c].buildings[b];
    let was = bd.printed;
    bd.printed = (bd.printed + dt / kind.time()).min(bd.storeys as f32);
    let (pos, now, done) = (bd.pos, bd.printed, !bd.waiting());
    if (now * LAYERS).floor() > (was * LAYERS).floor() && !done {
        g.sfx(Sfx::Print, Some(pos + v3(0., now * kind.storey_h(), 0.)));
    }
    if (now.floor() > was.floor()) || done {
        finished(g, c, b);
    }
}
/// A storey (or the temple) printed: the arm lifts away, it settles with a little thunk, the lamp
/// comes on and the robots near cheer.
fn finished(g: &mut Game, c: usize, b: usize) {
    let bd = &mut g.cities[c].buildings[b];
    bd.done_t = 0.;
    let (pos, kind) = (bd.pos, bd.kind);
    let big = if kind == Kind::Temple { 1. } else { 0.5 };
    g.sfx(Sfx::Raise(big), Some(pos));
    let near = 1. - ((pos - g.eye).len() / 90.).min(1.);
    feel(g, Feel::Raise, None, big * near, 0., None, None);
    let camp = g.cities[c].camp;
    for bt in g.crowd.bots.iter_mut() {
        let to = pos - bt.pos;
        if bt.camp == camp && bt.job == crate::crowd::Job::Idle && hypot2(to.x, to.z) < 40. {
            bt.heading = to.x.atan2(to.z);
            bt.cheer = 1.5;
        }
    }
}

/// The solid things in city `c` a demigod walks round: the temple (homes are stepped on).
pub fn solid(g: &Game, c: usize) -> Vec<(V3, f32)> {
    g.cities[c]
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Temple && b.printed > 0.2)
        .map(|b| (b.pos, TEMPLE_R))
        .collect()
}
