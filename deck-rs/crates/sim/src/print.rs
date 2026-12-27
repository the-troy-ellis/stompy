//! Placing buildings and printing them (docs/specs/13-furnace-and-surgeon.md). The owner,
//! 2026-12-03: "For now lets just have it place and and then print automatically"; placing with
//! Y for BUILD, snapping, A to place: "lets start with this".
//!
//! A city fans out round its furnace in rings and spokes: 8 spokes, and rings of plots across them
//! (`RINGS`), as far as the surgeon reaches. The plots are where a ring crosses the gap between two
//! spokes: one in each gap on the first ring, two on the second, three on the third (`PER_GAP`).
//! The temple stands on the first ring, on the spoke opposite the yard, its door facing
//! out. Homes go on the plots, up to 3 storeys on the inner rings and 2 on the outer
//! (`docs/specs/08-buildings.md`'s mound).
//!
//! From the surgeon's wheel (`wheel.rs`) you take what to place (HOME, or TEMPLE if the city has
//! none); the plan snaps to the nearest plot it fits, or over a home with room, a storey on it; A
//! places it. Placed, it's a job
//! in the queue. The surgeon's arms take the jobs in turn, swing out over the plot and print it
//! layer by layer, drawing the furnace's metal as they go; with none, they wait over it. Done, the
//! building settles with a little thunk, and the robots near cheer.
//!
//! Or the city builds itself (`Build::Auto`; the owner, 2026-12-03: "Im wondering if there is even
//! a solid gameplay element with the building or if it should just be rts style management with
//! auto printing instead of manually building", then "Add the auto switch"): each city queues
//! what it needs, one job at a time (`auto`), after anything you've placed from the wheel.
use crate::city::{self, ARMS, MAST_H};
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// The rings' radii (m) from the furnace's middle, and the most storeys a home has on each.
pub const RINGS: [f32; 3] = [28., 40., 52.];
pub const MOST: [u8; 3] = [3, 3, 2];
/// Spokes, and the plots on each ring in each gap between two: more further out, where the gap is
/// wider (the owner, 2026-12-06: "There should be more buildings in each spoke as we get to the
/// outer rings").
pub const SPOKES: usize = 8;
pub const PER_GAP: [usize; 3] = [1, 2, 3];
/// A home's storey: its height (a cultist is 1.6 m), what it costs and how long it prints
/// (the browser's `buildTime`). The temple likewise (the browser's factory: 60 ore). Balance-
/// relevant: placeholders.
pub const STOREY_H: f32 = 2.4;
pub const STOREY_METAL: f32 = 8.;
pub const STOREY_T: f32 = 6.;
pub const TEMPLE_METAL: f32 = 60.;
pub const TEMPLE_T: f32 = 15.;
/// The temple is where the surgeon prints the demigods (the owner, 2026-12-07: "the 3d printer
/// robot will be printing the demigods in the temple so design the temple around that concept"):
/// a court open to the sky with the print bed in it, a sanctum behind with the patron's head
/// looking over the bed, and a gate in front the new demigod walks out of. Its half width and
/// half depth, its height as printed (its stacks' tops), how far its middle stands from the
/// furnace's, and where the bed is (its middle, this far in front of the temple's, and its top).
pub const TEMPLE_R: f32 = 14.;
pub const TEMPLE_HD: f32 = 14.;
pub const TEMPLE_H: f32 = 25.;
pub const TEMPLE_AT: f32 = 38.;
pub const BED_Z: f32 = 4.;
pub const BED_R: f32 = 5.5;
pub const BED_H: f32 = 1.3;
/// The sanctum: what a demigod walks round (a circle this far behind the temple's middle, this
/// wide). The court's walls are not solid: they're only waist high to a demigod.
pub const SANCTUM_Z: f32 = -8.;
pub const SANCTUM_R: f32 = 8.;
/// A home's footprint, square, this wide.
pub const HOME_W: f32 = 7.;
/// What a storey takes before it gives way (docs/specs/17-breaking-buildings.md: about a light
/// demigod's torso), and the temple (many storeys' worth). Balance-relevant: starting values.
pub const STOREY_HP: f32 = 30.;
pub const TEMPLE_HP: f32 = 400.;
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
    /// A factory city's (`works.rs`): the shops that make a demigod's parts, and the post that
    /// robots drop the ore near it at.
    Legs,
    Body,
    Guns,
    Post,
}
impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Home, Kind::Temple];
    /// Whether it's built of storeys with plates, as homes are: everything but the temple.
    pub fn plated(self) -> bool {
        self != Kind::Temple
    }
    /// The storeys it's placed with.
    pub fn storeys(self) -> u8 {
        match self {
            Kind::Legs | Kind::Body | Kind::Guns => 2,
            _ => 1,
        }
    }
    /// What a storey (or the temple) costs.
    pub fn cost(self) -> f32 {
        match self {
            Kind::Home => STOREY_METAL,
            Kind::Temple => TEMPLE_METAL,
            k => crate::works::SHOP_METAL / k.storeys() as f32,
        }
    }
    pub fn time(self) -> f32 {
        match self {
            Kind::Temple => TEMPLE_T,
            _ => STOREY_T,
        }
    }
    /// One storey's (or the temple's) height.
    pub fn storey_h(self) -> f32 {
        match self {
            Kind::Temple => TEMPLE_H,
            _ => STOREY_H,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Building {
    pub kind: Kind,
    /// Its plot: the ring, the gap between spokes (the temple: the first of its two), and which
    /// of the gap's plots on that ring, from the gap's spoke round.
    pub ring: usize,
    pub gap: usize,
    pub slot: usize,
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
    /// Its storeys from the ground up, each with its own number (its looks) and what it can
    /// still take (docs/specs/17-breaking-buildings.md): as many as `storeys`, the printed ones
    /// and those still to print. The temple has one.
    pub floors: Vec<Floor>,
    /// Seconds since its stack last dropped onto what's left (a storey under it gave way),
    /// large when long ago, and how far it dropped (storeys).
    pub drop_t: f32,
    pub dropped: f32,
    /// Storeys it has lost and not had back, which the city puts back on AUTO (`auto`); and when
    /// it was first damaged since it was last whole (the arms mend the oldest first).
    pub lost: u8,
    pub lost_at: f32,
    pub hurt_at: f32,
    /// Coming down with the ground gone from under it (`under.rs`).
    pub falling: Option<crate::under::Falling>,
    /// A factory city's (`works.rs`): the metal it has taken off its pipe, the part it's making,
    /// and the finished ones at its door.
    pub tank: f32,
    pub part: Option<u8>,
    pub out: Vec<u8>,
}
/// A storey: its number (its looks: `homes::storey`), and what it can still take.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub id: u8,
    pub hp: f32,
    /// Its wall panels knocked out and pushed in, a bit each (`homes::panel`).
    pub holes: u16,
    pub dents: u16,
    /// What each has taken (`bite::PLATE_HP` and it's out).
    pub plate: [f32; crate::homes::PANELS],
    /// Where on each the last blow landed, for its dent (`homes::mark`; 0, nowhere yet).
    pub mark: [u8; crate::homes::PANELS],
    /// How much longer it burns (s): flames and thick smoke out of its holes; after, it
    /// smoulders (`wreck::smoulder`).
    pub burn: f32,
}
impl Building {
    /// A new building on a plot, waiting for its first storey.
    pub fn new(kind: Kind, ring: usize, gap: usize, slot: usize, pos: V3, yaw: f32) -> Building {
        let mut b = Building {
            kind,
            ring,
            gap,
            slot,
            pos,
            yaw,
            storeys: 0,
            printed: 0.,
            queued: 0,
            done_t: 1e3,
            making: 0.,
            floors: vec![],
            drop_t: 1e3,
            dropped: 0.,
            lost: 0,
            lost_at: 0.,
            hurt_at: f32::INFINITY,
            falling: None,
            tank: 0.,
            part: None,
            out: vec![],
        };
        b.set_storeys(kind.storeys());
        b
    }
    /// It's to have `n` storeys: new ones on top (numbered after the highest it has had), or
    /// those over `n` gone.
    pub fn set_storeys(&mut self, n: u8) {
        let hp = self.most_hp();
        self.floors.truncate(n as usize);
        while self.floors.len() < n as usize {
            let id = self.floors.iter().map(|f| f.id + 1).max().unwrap_or(0);
            self.floors.push(Floor {
                id,
                hp,
                holes: 0,
                dents: 0,
                plate: [0.; crate::homes::PANELS],
                mark: [0; crate::homes::PANELS],
                burn: 0.,
            });
        }
        self.storeys = n;
        self.printed = self.printed.min(n as f32);
    }
    /// Its storeys' numbers from the ground up, as many as are printed or printing.
    pub fn ids(&self) -> Vec<u8> {
        let shown = (self.printed.ceil() as usize).min(self.floors.len());
        self.floors[..shown].iter().map(|f| f.id).collect()
    }
    /// The storeys that stand: those printed, or partly.
    pub fn standing(&self) -> usize {
        (self.printed.ceil() as usize).min(self.floors.len())
    }
    pub fn waiting(&self) -> bool {
        self.printed < self.storeys as f32
    }
    /// Whether anything on it wants mending: a plate, or hit points gone.
    pub fn hurt(&self) -> bool {
        let hp = self.most_hp();
        let up = (self.printed.floor() as usize).min(self.floors.len());
        self.floors[..up]
            .iter()
            .any(|f| f.hp < hp - 0.01 || (f.holes | f.dents) != 0)
    }
    /// What one of its storeys (or the temple) can take, whole.
    pub fn most_hp(&self) -> f32 {
        match self.kind {
            Kind::Temple => TEMPLE_HP,
            _ => STOREY_HP,
        }
    }
    /// How tall it is now, printed so far.
    pub fn height(&self) -> f32 {
        self.printed * self.kind.storey_h()
    }
}
/// What an arm with nothing to print does: mends a building, or cuts up a fallen demigod
/// (`Game::wrecks`), this one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Mend(usize),
    Cut(usize),
}
/// A surgeon's arm: its tip, and the job (a building) it's printing.
#[derive(Clone, Debug)]
pub struct Arm {
    pub tip: V3,
    pub tv: V3,
    pub job: Option<usize>,
    /// Else what it's doing, and how far into the next plate or piece (s).
    pub side: Option<Side>,
    pub side_t: f32,
    /// A factory city's (`track.rs`): the job in its surgeon's queue it's at.
    pub on: Option<crate::track::Job>,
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
            side: None,
            side_t: 0.,
            on: None,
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

/// The streets (docs/specs/08-buildings.md, "Streets"): paving laid in the ground along the
/// spokes and in rings between the plots' rings, in front of each ring's doors, this wide.
pub const STREETS: [f32; 3] = [34., 46., 58.];
pub const STREET_W: f32 = 4.;
/// A plot's pad (drawn round it): square, this wide. The temple's is stepped, round its plot.
pub const PAD_W: f32 = 8.;
/// The angle of the gap `gap` (between spoke `gap` and the next), and of spoke `s`.
pub fn spoke_a(s: f32) -> f32 {
    let d = city::yard_dir();
    d.x.atan2(d.z) + s * TAU / SPOKES as f32
}
/// Every plot: (ring, gap, slot). None in the temple's two gaps: that wedge is all the temple's.
pub fn plots() -> impl Iterator<Item = (usize, usize, usize)> {
    (0..RINGS.len()).flat_map(|ring| {
        (0..SPOKES)
            .filter(|&gap| !temples(gap))
            .flat_map(move |gap| (0..PER_GAP[ring]).map(move |slot| (ring, gap, slot)))
    })
}
/// The angle of plot (`ring`, `gap`, `slot`): the gap shared out evenly between its plots.
pub fn plot_a(ring: usize, gap: usize, slot: usize) -> f32 {
    spoke_a(gap as f32 + (slot as f32 + 0.5) / PER_GAP[ring] as f32)
}
/// A plot's middle on the ground.
pub fn plot_pos(g: &Game, c: usize, ring: usize, gap: usize, slot: usize) -> V3 {
    let a = plot_a(ring, gap, slot);
    let at = g.cities[c].pos + v3(a.sin(), 0., a.cos()) * RINGS[ring];
    v3(at.x, g.ter.height(at.x, at.z), at.z)
}
/// The temple's plot: the first ring, the two gaps either side of the spoke opposite the yard.
/// Those two gaps are its precinct, out to the edge (the owner, 2026-12-07: "This section that I
/// outlined in blue should just be the temple"): no homes, paved all over.
pub const TEMPLE_GAP: usize = SPOKES / 2 - 1;
/// Whether gap `gap` is the temple's.
pub fn temples(gap: usize) -> bool {
    gap == TEMPLE_GAP || gap == TEMPLE_GAP + 1
}
pub fn temple_pos(g: &Game, c: usize) -> V3 {
    let a = spoke_a((SPOKES / 2) as f32);
    let at = g.cities[c].pos + v3(a.sin(), 0., a.cos()) * TEMPLE_AT;
    v3(at.x, g.ter.height(at.x, at.z), at.z)
}
/// The top of the temple `bd`'s print bed, in its middle: where a demigod is printed.
pub fn bed(bd: &Building) -> V3 {
    bd.pos + v3(bd.yaw.sin(), 0., bd.yaw.cos()) * BED_Z + v3(0., BED_H, 0.)
}
/// Whether plot (`ring`, `gap`, `slot`) has a home on it.
fn taken(g: &Game, c: usize, ring: usize, gap: usize, slot: usize) -> Option<usize> {
    g.cities[c]
        .buildings
        .iter()
        .position(|b| b.kind == Kind::Home && (b.ring, b.gap, b.slot) == (ring, gap, slot))
}
pub fn temple(g: &Game, c: usize) -> Option<usize> {
    temple_of(&g.cities[c])
}
/// The temple in `city`, if it has one (one that fell, `wreck::temple_down`, isn't).
pub fn temple_of(city: &crate::city::City) -> Option<usize> {
    city.buildings
        .iter()
        .position(|b| b.kind == Kind::Temple && b.storeys > 0)
}

/// What A would place, where: a new building on a plot, or a storey on a home.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plan {
    New {
        kind: Kind,
        ring: usize,
        gap: usize,
        slot: usize,
        pos: V3,
    },
    Storey {
        b: usize,
    },
    /// Beside a pipe, in a factory city (`works.rs`).
    Spot {
        kind: Kind,
        pos: V3,
        yaw: f32,
    },
}
/// The plan for `kind` nearest `at` in city `c`: the nearest free plot, or home with room for a
/// storey more; the temple only on its own plot, and only if the city has none.
pub fn plan(g: &Game, c: usize, kind: Kind, at: V3) -> Option<Plan> {
    if g.cities[c].works.is_some() && kind != Kind::Temple {
        return crate::works::plan(g, c, kind, at);
    }
    match kind {
        Kind::Temple => temple(g, c).is_none().then(|| Plan::New {
            kind,
            ring: 0,
            gap: TEMPLE_GAP,
            slot: 0,
            pos: temple_pos(g, c),
        }),
        Kind::Home => {
            let mut best: Option<(Plan, f32)> = None;
            for (ring, gap, slot) in plots() {
                let pos = plot_pos(g, c, ring, gap, slot);
                let p = match taken(g, c, ring, gap, slot) {
                    None => Plan::New {
                        kind,
                        ring,
                        gap,
                        slot,
                        pos,
                    },
                    Some(b) => {
                        let bd = &g.cities[c].buildings[b];
                        if bd.kind != Kind::Home || bd.storeys >= MOST[ring] {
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
            best.map(|x| x.0)
        }
        _ => None, // only a factory city has the rest
    }
}
/// Where a plan stands on the ground.
pub fn plan_pos(g: &Game, c: usize, p: Plan) -> V3 {
    match p {
        Plan::New { pos, .. } | Plan::Spot { pos, .. } => pos,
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
            slot,
            pos,
        } => {
            // One that fell stands again on its own ruin.
            let ruin = |b: &Building| b.kind == Kind::Temple && b.storeys == 0;
            if kind == Kind::Temple {
                if let Some(bd) = g.cities[c].buildings.iter_mut().find(|b| ruin(b)) {
                    bd.set_storeys(1);
                    bd.queued = seq;
                    return;
                }
            }
            let o = g.cities[c].pos;
            let mut b = Building::new(kind, ring, gap, slot, pos, (pos.x - o.x).atan2(pos.z - o.z));
            b.queued = seq;
            g.cities[c].buildings.push(b);
        }
        Plan::Spot { kind, pos, yaw } => {
            // (its number is its looks, as a plot is a home's)
            let n = g.cities[c].buildings.len();
            let pos = crate::works::level(g, pos);
            let mut b = Building::new(kind, 0, n, 0, pos, yaw);
            b.queued = seq;
            g.cities[c].buildings.push(b);
            queue(g, c, n);
        }
        Plan::Storey { b } => {
            let bd = &mut g.cities[c].buildings[b];
            if !bd.waiting() {
                bd.queued = seq;
            }
            bd.set_storeys(bd.storeys + 1);
            bd.lost = bd.lost.saturating_sub(1);
            queue(g, c, b);
        }
    }
}
/// Building `b` is a job for a factory city's surgeon.
fn queue(g: &mut Game, c: usize, b: usize) {
    if let Some(w) = g.cities[c].works.as_mut() {
        crate::track::push(w, crate::track::Job::Build(b));
    }
}
/// Whether (`x`, `z`) is on a street of the city round `o`: along a spoke from the furnace out
/// past the last ring, on a ring, or in the temple's precinct.
pub fn street(o: V3, x: f32, z: f32) -> bool {
    let (dx, dz) = (x - o.x, z - o.z);
    let r = hypot2(dx, dz);
    let half = STREET_W / 2.;
    let out = STREETS[STREETS.len() - 1] + half;
    if r < city::FURNACE_R + 1. || r > out {
        return false;
    }
    if STREETS.iter().any(|&s| (r - s).abs() < half) {
        return true;
    }
    // In the temple's gaps, or across from the nearest spoke.
    let step = TAU / SPOKES as f32;
    let a = dx.atan2(dz) - spoke_a(0.);
    if temples((a.rem_euclid(TAU) / step) as usize % SPOKES) {
        return true;
    }
    let off = a - (a / step).round() * step;
    (r * off.sin()).abs() < half
}
/// A city's site: level out to this far from the furnace's middle (past the last street), then
/// graded back to the ground round it over at least this far, further where the land is higher or
/// lower, so the grade is never steeper than `SITE_SLOPE` (a smooth grade is steepest halfway, at
/// one and a half times that), and at most `SITE_GRADE_MAX`.
pub const SITE_R: f32 = 62.;
pub const SITE_GRADE: f32 = 30.;
pub const SITE_SLOPE: f32 = 0.3;
pub const SITE_GRADE_MAX: f32 = 120.;
/// How high a city's site is levelled, at `at`: the land's height on average over it, so as much
/// is cut as is filled.
pub fn site_height(g: &Game, at: V3) -> f32 {
    let (mut sum, mut n) = (0., 0.);
    for k in 0..8 {
        let r = SITE_R * (k as f32 + 0.5) / 8.;
        let m = 6 + k * 4;
        for j in 0..m {
            let a = j as f32 * TAU / m as f32;
            // Weighted by the ring's share of the site.
            sum += g.ter.undug(at.x + a.sin() * r, at.z + a.cos() * r) * r / m as f32;
            n += r / m as f32;
        }
    }
    sum / n
}
/// Levels the site of a city whose furnace stands at `o` in the ground (`Terrain::level`), flat at
/// the furnace's foot and graded back to the land round it, and lays its streets in paving.
pub fn lay_site(g: &mut Game, o: V3, streets: bool) {
    let out = SITE_R + SITE_GRADE_MAX;
    g.ter.level(
        (o.x - out, o.z - out),
        (o.x + out, o.z + out),
        |x, z, undug| {
            let r = hypot2(x - o.x, z - o.z);
            let grade = ((undug - o.y).abs() / SITE_SLOPE).clamp(SITE_GRADE, SITE_GRADE_MAX);
            if r > SITE_R + grade {
                return None;
            }
            let t = smooth(((r - SITE_R) / grade).clamp(0., 1.));
            let paving = (streets && street(o, x, z)).then_some(crate::ground::Mat::Paving);
            Some((lerp(o.y, undug, t), paving))
        },
    );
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
            slot: 0,
            pos: plot_pos(g, c, 0, gap, 0),
        }));
    }
    for p in plans.into_iter().flatten() {
        place(g, c, p);
    }
    for b in g.cities[c].buildings.iter_mut() {
        b.printed = b.storeys as f32;
    }
}

/// City `c` built out, already standing: the temple, and a home on every plot at its ring's most
/// storeys (the city test, `state::city_test`).
pub fn fill(g: &mut Game, c: usize) {
    if let Some(p) = plan(g, c, Kind::Temple, V3::ZERO) {
        place(g, c, p);
    }
    for (ring, gap, slot) in plots() {
        if taken(g, c, ring, gap, slot).is_none() {
            let pos = plot_pos(g, c, ring, gap, slot);
            let p = Plan::New {
                kind: Kind::Home,
                ring,
                gap,
                slot,
                pos,
            };
            place(g, c, p);
        }
        if let Some(b) = taken(g, c, ring, gap, slot) {
            let bd = &mut g.cities[c].buildings[b];
            if bd.kind == Kind::Home {
                bd.set_storeys(MOST[ring]);
            }
        }
    }
    for b in g.cities[c].buildings.iter_mut() {
        b.printed = b.storeys as f32;
    }
}

/// Every surgeon's arms: each takes the oldest job nobody has, swings out over it and prints it,
/// drawing metal as it goes; idle, it folds up. And the buildings' settle after a storey.
pub fn step(g: &mut Game, dt: f32) {
    for c in 0..g.cities.len() {
        for b in g.cities[c].buildings.iter_mut() {
            b.done_t += dt;
            b.drop_t += dt;
        }
        if g.cities[c].works.is_some() {
            // (it does what you queue, and nothing by itself)
            crate::track::step(g, c, dt);
            continue;
        }
        if g.build == Build::Auto {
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
    } else if let Some(b) = lost(g, c) {
        Some(Plan::Storey { b })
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
/// It waits this long after the last storey went before putting any back, and while the other
/// side's demigods are this near its middle (m).
const QUIET_T: f32 = 10.;
const QUIET_R: f32 = 110.;
/// The most storeys building `bd` has.
pub fn most(bd: &Building) -> u8 {
    match bd.kind {
        Kind::Home => MOST[bd.ring],
        k => k.storeys(),
    }
}
/// The home of city `c` nearest its furnace that has lost a storey and not had it back (the
/// owner, 2026-12-09: "on auto it rebuilds"), once it's quiet.
fn lost(g: &Game, c: usize) -> Option<usize> {
    let city = &g.cities[c];
    let off = |b: &Building| hypot2(b.pos.x - city.pos.x, b.pos.z - city.pos.z);
    let owed = |b: &&Building| b.lost > 0;
    let last = city.buildings.iter().filter(owed).map(|b| b.lost_at);
    let last = last.reduce(f32::max)?;
    let foe = |m: &Mech| {
        let d = hypot2(m.x - city.pos.x, m.z - city.pos.z);
        m.alive && !m.gone && m.team != city.team && d < QUIET_R
    };
    if g.time - last < QUIET_T || g.mechs.iter().any(foe) {
        return None;
    }
    (0..city.buildings.len())
        .filter(|&b| {
            let bd = &city.buildings[b];
            bd.kind.plated() && bd.lost > 0 && bd.storeys < most(bd)
        })
        .min_by(|&a, &b| off(&city.buildings[a]).total_cmp(&off(&city.buildings[b])))
}
/// Mending (docs/specs/17-breaking-buildings.md; the owner, 2026-12-09: "repair yes reprint no"):
/// an arm puts a plate back in this long for this share of a storey's metal, or, with every plate
/// in, gives back this many hit points; the temple gets as many times more as it's tougher.
/// Starting values.
pub const MEND_T: f32 = 1.;
pub const MEND_METAL: f32 = STOREY_METAL / 50.;
pub const MEND_HP: f32 = 4.;
/// A fallen demigod in reach: an arm cuts a piece off it this often, once it has burnt a while,
/// one for this many of its tons, each worth this much metal. Starting values.
pub const CUT_T: f32 = 1.5;
pub const CUT_AFTER: f32 = 6.;
pub const CUT_TONS: f32 = 6.;
pub const CUT_METAL: f32 = 4.;
/// What an arm with nothing to print turns to: the oldest damage, then the nearest wreck in
/// reach, one arm each.
fn side_job(g: &Game, c: usize, k: usize) -> Option<Side> {
    let city = &g.cities[c];
    let theirs = |s: Side| (0..ARMS).any(|j| j != k && city.surgeon.arms[j].side == Some(s));
    let mend = (0..city.buildings.len())
        .filter(|&b| city.buildings[b].hurt() && !theirs(Side::Mend(b)))
        .min_by(|&a, &b| {
            let at = |b: usize| city.buildings[b].hurt_at;
            at(a).total_cmp(&at(b))
        });
    let off = |w: usize| hypot2(g.wrecks[w].x - city.pos.x, g.wrecks[w].z - city.pos.z);
    mend.map(Side::Mend).or_else(|| {
        (0..g.wrecks.len())
            .filter(|&w| g.wrecks[w].t > CUT_AFTER && off(w) < city::REACH)
            .filter(|&w| !theirs(Side::Cut(w)))
            .min_by(|&a, &b| off(a).total_cmp(&off(b)))
            .map(Side::Cut)
    })
}
/// Where arm `k`'s tip goes for its side job.
pub(crate) fn side_at(g: &Game, c: usize, k: usize, s: Side) -> V3 {
    let sweep = g.cities[c].surgeon.arms[k].sweep;
    match s {
        Side::Mend(b) => {
            let bd = &g.cities[c].buildings[b];
            if bd.kind == Kind::Temple {
                let a = sweep * 0.2;
                return bd.pos + v3(a.sin() * 8., TEMPLE_H * 0.7, a.cos() * 8.);
            }
            let (f, p) = plate_to_mend(bd);
            let (st, _) = crate::wreck::storey_at(g, c, b, f);
            let (l, out, _) = crate::homes::panel(&st, p);
            let l = l + out * 0.9 + v3(sweep.sin() * 0.6, (sweep * 0.7).cos() * 0.5, 0.);
            crate::homes::world(bd, l)
        }
        Side::Cut(w) => {
            let w = &g.wrecks[w];
            let r = 1.6 * w.scale;
            v3(
                w.x + sweep.sin() * r,
                w.y + 3. * w.scale,
                w.z + (sweep * 0.6).cos() * r,
            )
        }
    }
}
/// The storey and plate of home `bd` to mend next: a hole before a dent, the lowest first; with
/// every plate in, any plate of the storey most in want.
fn plate_to_mend(bd: &Building) -> (usize, usize) {
    let up = (bd.printed.floor() as usize).min(bd.floors.len());
    let first = |of: fn(&Floor) -> u16| {
        let k = (0..up).find(|&k| of(&bd.floors[k]) != 0)?;
        Some((k, of(&bd.floors[k]).trailing_zeros() as usize))
    };
    first(|f| f.holes)
        .or_else(|| first(|f| f.dents))
        .unwrap_or_else(|| {
            let k = (0..up).min_by(|&a, &b| bd.floors[a].hp.total_cmp(&bd.floors[b].hp));
            (k.unwrap_or(0), 1)
        })
}
/// Arm `k` at its side job for a frame: plates put back, or pieces cut off.
pub(crate) fn side_work(g: &mut Game, c: usize, k: usize, s: Side, dt: f32) {
    let a = &mut g.cities[c].surgeon.arms[k];
    a.sweep += dt * 9.;
    a.side_t += dt;
    let (t, tip) = (a.side_t, a.tip);
    match s {
        Side::Mend(b) => {
            // (its metal first: none, and it waits over it)
            let need = MEND_METAL * dt / MEND_T;
            let dry = !crate::factory::draw(g, c, crate::factory::For::Homes, need);
            let a = &mut g.cities[c].surgeon.arms[k];
            a.dry = dry;
            if dry {
                a.side_t -= dt;
                return;
            }
            if t < MEND_T {
                return;
            }
            a.side_t = 0.;
            mend_plate(&mut g.cities[c].buildings[b]);
            g.sfx(Sfx::Mend, Some(tip));
        }
        Side::Cut(w) => {
            if (tip - g.eye).len() < 200. && g.rng.chance(30. * dt) {
                let r = &mut g.rng;
                let v = v3(r.range(-4., 4.), r.range(0., 5.), r.range(-4., 4.));
                let at = tip - v3(0., 0.6, 0.);
                crate::effects::particle(g, at, v, 0.4, 0.2, [1., 0.8, 0.35], PKind::Fire, 14.);
            }
            if t < CUT_T {
                return;
            }
            g.cities[c].surgeon.arms[k].side_t = 0.;
            let wr = &mut g.wrecks[w];
            wr.cut += 1;
            let (at, sc) = (v3(wr.x, wr.y + 1.5 * wr.scale, wr.z), wr.scale);
            let (team, done) = (wr.team, wr.cut >= pieces(wr.ch));
            let (a, r) = (g.rng.range(0., TAU), &mut g.rng);
            let out = v3(a.sin(), 0., a.cos());
            let piece = crate::wreck::Rubble {
                pos: at + out * sc,
                v: out * r.range(3., 6.) + v3(0., r.range(2., 5.), 0.),
                yaw: r.range(0., TAU),
                tilt: r.range(-0.5, 0.5),
                size: r.range(0.9, 1.3) * sc,
                seed: team as u32,
                id: crate::wreck::PART,
                rest: false,
                metal: CUT_METAL,
            };
            crate::wreck::drop_piece(g, piece);
            g.sfx(Sfx::Cut, Some(at));
            if done {
                g.wrecks.remove(w);
            }
        }
    }
}
/// How many pieces a fallen demigod of kind `ch` cuts up into.
pub fn pieces(ch: Ch) -> u32 {
    (chassis(ch).tons / CUT_TONS).ceil() as u32
}
/// One plate of `bd` put back, or straightened, and its share of what the storey has lost; with no
/// holes left the storey's fire is out. The temple, or a storey with every plate in, some hit points.
fn mend_plate(bd: &mut Building) {
    let most = bd.most_hp();
    let (k, p) = plate_to_mend(bd);
    let give = MEND_HP * most / STOREY_HP;
    let Some(f) = bd.floors.get_mut(k) else {
        return;
    };
    let bad = (f.holes | f.dents).count_ones();
    if bad > 0 {
        let bit = !(1 << p);
        (f.holes, f.dents) = (f.holes & bit, f.dents & bit);
        (f.plate[p], f.mark[p]) = (0., 0);
        f.hp += (most - f.hp) / bad as f32;
        if f.holes == 0 {
            f.burn = 0.;
        }
    } else {
        f.hp = (f.hp + give).min(most);
        if f.hp >= most - 0.02 {
            (f.hp, f.plate) = (most, [0.; crate::homes::PANELS]);
        }
    }
    if !bd.hurt() {
        bd.hurt_at = f32::INFINITY;
    }
}
fn arm(g: &mut Game, c: usize, k: usize, dt: f32) {
    // The temple, if it wants a demigod printed.
    let demigod = temple(g, c).filter(|&t| crate::factory::wants(g, c, t));
    let city = &g.cities[c];
    // A job: a demigod in the temple first, if no other arm is on it; else the oldest waiting
    // building no other arm has.
    let job = match city.surgeon.arms[k].job {
        Some(b) if city.buildings.get(b).is_some_and(|b| b.waiting()) || Some(b) == demigod => {
            Some(b)
        }
        _ => {
            let mine: Vec<usize> = (0..ARMS)
                .filter(|&j| j != k)
                .filter_map(|j| city.surgeon.arms[j].job)
                .collect();
            demigod.filter(|t| !mine.contains(t)).or_else(|| {
                (0..city.buildings.len())
                    .filter(|&b| city.buildings[b].waiting() && !mine.contains(&b))
                    .min_by_key(|&b| city.buildings[b].queued)
            })
        }
    };
    let base = city.pos;
    let side = if job.is_none() {
        side_job(g, c, k)
    } else {
        None
    };
    // Where its tip goes: over the plot, sweeping across it just above what's printed; or home.
    let a = &mut g.cities[c].surgeon.arms[k];
    a.job = job;
    if a.side != side {
        (a.side, a.side_t) = (side, 0.);
    }
    let kind = g.cities[c].kind;
    let target = match job {
        // A demigod on the temple's bed: across it, just above what's printed of it.
        Some(b) if Some(b) == demigod => {
            let bd = &g.cities[c].buildings[b];
            let (h, w) = crate::factory::demigod_size(kind);
            let (_, time) = crate::factory::demigod_cost(kind);
            let a = &g.cities[c].surgeon.arms[k];
            let (s, co) = (bd.yaw.sin(), bd.yaw.cos());
            let across = v3(co, 0., -s) * (a.sweep.sin() * w);
            let along = v3(s, 0., co) * ((a.sweep * 0.37).cos() * w * 0.5);
            bed(bd) + across + along + v3(0., bd.making / time * h + 1.2, 0.)
        }
        Some(b) => over(g, c, k, b),
        None => side.map_or_else(|| rest(base, k), |s| side_at(g, c, k, s)),
    };
    let near = swing(&mut g.cities[c].surgeon.arms[k], target, dt);
    let Some(b) = job else {
        g.cities[c].surgeon.arms[k].dry = false;
        if let Some(s) = side.filter(|_| near) {
            side_work(g, c, k, s, dt);
        }
        return;
    };
    if !near {
        return;
    }
    if Some(b) == demigod {
        let dry = crate::factory::print_demigod(g, c, b, dt);
        let a = &mut g.cities[c].surgeon.arms[k];
        a.dry = dry;
        if !dry {
            a.sweep += dt * 9.;
        }
        return;
    }
    print_on(g, c, k, b, dt);
}
/// Where arm `k`'s tip goes to print building `b`: over it, back and forth.
pub(crate) fn over(g: &Game, c: usize, k: usize, b: usize) -> V3 {
    let bd = &g.cities[c].buildings[b];
    let w = match bd.kind {
        Kind::Temple => TEMPLE_R * 0.7,
        _ => HOME_W * 0.4,
    };
    let a = &g.cities[c].surgeon.arms[k];
    let (s, co) = (bd.yaw.sin(), bd.yaw.cos());
    let across = v3(co, 0., -s) * (a.sweep.sin() * w);
    let along = v3(s, 0., co) * ((a.sweep * 0.37).cos() * w * 0.6);
    bd.pos + across + along + v3(0., bd.height() + 1.2, 0.)
}
/// Arm `a`'s tip swung toward `to`, a critically damped spring. Whether it's near enough to work.
pub(crate) fn swing(a: &mut Arm, to: V3, dt: f32) -> bool {
    let acc = (to - a.tip) * (ARM_W * ARM_W) - a.tv * (2. * ARM_W);
    a.tv += acc * dt;
    a.tip += a.tv * dt;
    hypot2(to.x - a.tip.x, to.z - a.tip.z) < ARM_NEAR
}
/// Arm `k` prints building `b` for a frame: a share of a storey, and its share of the metal, if
/// the furnace has it.
pub(crate) fn print_on(g: &mut Game, c: usize, k: usize, b: usize, dt: f32) {
    let kind = g.cities[c].buildings[b].kind;
    let need = kind.cost() * dt / kind.time();
    let dry = !crate::factory::draw(g, c, crate::factory::For::Homes, need);
    g.cities[c].surgeon.arms[k].dry = dry;
    if dry {
        return;
    }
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

/// The solid things in city `c` a demigod walks round: the temple's sanctum (homes are stepped
/// on, and the court's walls stepped over).
pub fn solid(g: &Game, c: usize) -> Vec<(V3, f32)> {
    g.cities[c]
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Temple && b.printed > 0.2)
        .map(|b| {
            let f = v3(b.yaw.sin(), 0., b.yaw.cos());
            (b.pos + f * SANCTUM_Z, SANCTUM_R)
        })
        .collect()
}
