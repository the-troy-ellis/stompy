//! Cities, their furnaces and their surgeons (docs/specs/13-furnace-and-surgeon.md; the first
//! pass with a crane was docs/specs/10-city.md). The owner, 2026-12-03: "The central robot surgeon
//! works like a 3d printer it has a smelting furnace at its base to create the raw metal it uses
//! to build the city"; "The cultists throw everything in"; "The hook needs to go, it wasn't
//! satisfying".
//!
//! A city is a furnace at its middle, the surgeon's column standing on it, and a camp of tiny
//! robots (`crowd.rs`) in its yard. The robots carry what they get up the furnace's ramp and tip
//! it into its mouth: the city's metal (`Furnace::metal`). Up at a surgeon (`Seat::Surgeon`) you
//! steer the cursor, a ring on the ground, quick, that snaps to what it's by
//! (docs/specs/26-the-cursor.md); the view follows it, and the surgeon's head in its own time; placing buildings and printing them is `print.rs`.
//!
//! From the surgeon you step into any of your demigods within `RANGE` of it; from inside one you
//! go back up to the nearest of your surgeons, however far it walked. A demigod mends only near
//! one of its side's cities (`REPAIR_R`), so a hurt one has to walk home. While you're up, the
//! demigod you were in thinks for itself, like any other.
use crate::crowd::Way;
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// The furnace: a drum this wide (radius) and high, its glowing mouth on top this wide.
pub const FURNACE_R: f32 = 8.;
pub const FURNACE_H: f32 = 10.;
pub const MOUTH_R: f32 = 5.;
/// The ramp the robots climb to the mouth: round the outside, half a turn, this far out.
pub const RAMP_R: f32 = FURNACE_R + 1.3;
/// The surgeon's column: its top over the furnace's foot (the crane's mast).
pub const MAST_H: f32 = 40.;
/// How far the surgeon reaches: the city's edge (spec 13: three rings to begin with; the
/// furnace's upgrades, later, reach further).
pub const REACH: f32 = 60.;
/// Its arms (spec 13: three, the owner: "That sounds good").
pub const ARMS: usize = 3;
/// Where the robots' yard is (their camp's middle), out from the furnace's middle.
pub const YARD: f32 = 19.;
/// The cursor's top speed zoomed in and out (m/s), so it crosses the screen as quickly either way;
/// how soon it has it, and how soon it stops with the stick let go (a share a second).
pub const CURSOR_TOP: [f32; 2] = [35., 90.];
const CURSOR_UP: f32 = 14.;
const CURSOR_STOP: f32 = 30.;
/// It snaps to what's this near it, zoomed in and out (m); and, the stick let go, it closes on
/// that this fast (a share a second).
pub const SNAP: [f32; 2] = [9., 20.];
const SETTLE: f32 = 14.;
/// After the wheel, the stick is let go once it leans less than this.
const SPENT: f32 = 0.2;
/// The head comes round to the cursor in its own time: a share a second, and at most this fast
/// (rad/s).
const HEAD: f32 = 3.;
const HEAD_TOP: f32 = 2.2;
/// How far from its surgeon you can step into a demigod (m). Balance-relevant: a placeholder.
pub const RANGE: f32 = 220.;
/// A demigod this near one of its side's cities mends, this share of each part's full strength a
/// second (parts already lost stay lost). Balance-relevant: placeholders.
pub const REPAIR_R: f32 = 70.;
pub const REPAIR_RATE: f32 = 0.03;
/// After your demigod is destroyed, this long until you're back up at a surgeon.
pub const UP_AFTER: f32 = 3.5;
/// How fast the right stick turns the view round the cursor (rad/s), and zooms it.
pub const LOOK_RATE: f32 = 1.8;
pub const ZOOM_RATE: f32 = 0.9;
/// The metal a city starts with (the browser's `startOre`). Balance-relevant: a placeholder.
pub const START_METAL: f32 = 20.;
/// The mouth's flare when something goes in fades over this long (s).
const FLARE_T: f32 = 0.6;

#[derive(Clone, Debug)]
pub struct City {
    /// The furnace's middle, on the ground.
    pub pos: V3,
    pub team: u8,
    /// The demigods its temple makes (world.md: a city makes only its own kind).
    pub kind: Ch,
    /// Its tiny robots' camp (`crowd.camps`), in the yard.
    pub camp: usize,
    pub furnace: Furnace,
    /// Its flame: whose city it is (`raid.rs`).
    pub flame: crate::raid::Flame,
    pub surgeon: Surgeon,
    /// Its buildings, placed and printed or waiting to be (`print.rs`).
    pub buildings: Vec<crate::print::Building>,
    /// The demigods its temple has made (`factory.rs`).
    pub made: Vec<MechId>,
    /// Its wall, and the robots' shacks outside it (`sprawl.rs`): only CITY TEST's has them.
    pub wall: bool,
    /// What each of its wall's panels can still take (`sprawl::panels`).
    pub wall_hp: Vec<f32>,
    pub shacks: Vec<crate::sprawl::Shack>,
    /// A factory city's pipes, parts and what carries them (`works.rs`).
    pub works: Option<Box<crate::works::Works>>,
}
impl City {
    /// How far from its middle anything of it stands (m).
    pub fn edge(&self) -> f32 {
        if self.shacks.is_empty() && self.works.is_none() {
            crate::print::SITE_R
        } else {
            crate::sprawl::SPRAWL_MAX + 10.
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Furnace {
    /// The city's metal, molten in it.
    pub metal: f32,
    /// Something just went in: the mouth flares (1 down to 0), and how big it was.
    pub flare: f32,
    pub flare_k: f32,
    /// All that has gone in, all told.
    pub fed: f32,
    /// How fast it's coming in, metal a minute, over about the last minute (`RATE_T`); and `fed`
    /// as it was last frame.
    pub rate: f32,
    pub fed_was: f32,
    /// Whose turn it is at the metal while it's short, and what they've had of it
    /// (`factory::draw`).
    pub turn: crate::factory::For,
    pub had: f32,
}
/// The time over which the furnace's rate is taken (s).
const RATE_T: f32 = 30.;
#[derive(Clone, Debug)]
pub struct Surgeon {
    /// The column's foot (the furnace's middle, on the ground).
    pub base: V3,
    /// The cursor: a point on the ground, going where the stick points; and its velocity.
    pub cursor: V3,
    pub cv: V3,
    /// The body it's on, and stays on while the stick is let go, wherever that walks.
    pub on: Option<Body>,
    /// Where its head looks: after the cursor, in its own time.
    pub gaze: V3,
    /// The view: which way round you look (rad) and how far out (0 near .. 1 far).
    pub look: f32,
    pub zoom: f32,
    /// Something in hand from the wheel (`wheel.rs`), and what it is: the plan stands at the cursor.
    pub build: bool,
    pub choice: crate::print::Kind,
    /// In a factory city (`works.rs`): whether that's a building, pipe or REMOVE; and where the
    /// pipe goes on from, once it's started.
    pub tool: crate::works::Tool,
    pub from: Option<(usize, f32, V3)>,
    /// The shop SHOP puts in hand (the bumpers flick through them).
    pub shop: crate::print::Kind,
    /// A held down: the job it's on, whether letting go takes it off the queue, and for how long
    /// (s); and B held on something to take away.
    pub press: Option<(crate::track::Job, bool)>,
    pub press_t: f32,
    pub drop_t: f32,
    /// Going through its jobs in the strip (`strip.rs`); and one of them in hand, to go elsewhere.
    pub strip: Option<crate::strip::Strip>,
    pub carry: Option<crate::strip::Carry>,
    /// Its arms (`print.rs`).
    pub arms: [crate::print::Arm; ARMS],
    /// The wheel (`wheel.rs`): open, the slice picked, and the mouse's pointer (x right, y up).
    pub wheel: bool,
    pub slice: usize,
    pub point: (f32, f32),
    /// How the stick leant as the wheel opened: till it's moved from there it points at nothing.
    pub leant: Option<(f32, f32)>,
    /// The wheel had the stick: the cursor doesn't move till it's been let go.
    pub spent: bool,
}
impl Surgeon {
    pub fn new(base: V3) -> Surgeon {
        let gaze = base + v3(0., 0., REACH * 0.4);
        let arms = std::array::from_fn(|k| crate::print::Arm::folded(base, k));
        Surgeon {
            base,
            cursor: gaze,
            cv: V3::ZERO,
            on: None,
            gaze,
            look: 0.,
            zoom: 0.5,
            build: false,
            choice: crate::print::Kind::Home,
            tool: Default::default(),
            from: None,
            shop: crate::print::Kind::Legs,
            press: None,
            press_t: 0.,
            strip: None,
            carry: None,
            drop_t: 0.,
            arms,
            wheel: false,
            slice: 0,
            point: (0., 0.),
            leant: None,
            spent: false,
        }
    }
    pub fn top(&self) -> V3 {
        self.base + v3(0., MAST_H, 0.)
    }
}
/// A city of `team` with its furnace at `pos`: the furnace, the surgeon on it, the robots' yard
/// beside it, and its first buildings (`print::first`).
pub fn found(g: &mut Game, pos: V3, team: u8, kind: Ch) -> usize {
    found_as(g, pos, team, kind, false)
}
/// The same, laid out by pipe if `works` (`works.rs`): no streets and no plots.
pub fn found_as(g: &mut Game, pos: V3, team: u8, kind: Ch, works: bool) -> usize {
    let base = v3(pos.x, crate::print::site_height(g, pos), pos.z);
    crate::print::lay_site(g, base, !works);
    let c = g.cities.len();
    let yard = base + yard_dir() * YARD;
    let camp = crate::crowd::found_camp(g, yard, team);
    g.crowd.camps[camp].furnace = Some(c);
    g.cities.push(City {
        pos: base,
        team,
        kind,
        camp,
        furnace: Furnace {
            metal: START_METAL,
            ..Default::default()
        },
        flame: Default::default(),
        surgeon: Surgeon::new(base),
        buildings: vec![],
        made: vec![],
        wall: false,
        wall_hp: vec![],
        shacks: vec![],
        works: None,
    });
    if works {
        crate::works::first(g, c);
    } else {
        crate::print::first(g, c);
    }
    c
}
/// Which way the yard is from the furnace: down the city's first spoke.
pub fn yard_dir() -> V3 {
    v3(0., 0., -1.)
}

/// The ramp up city `c`'s furnace, from its foot (by the yard) round half a turn to the mouth's
/// rim: ways along its surface (`under`: not on the ground, so they follow the ways' heights).
pub fn ramp(g: &Game, c: usize) -> Vec<Way> {
    let city = &g.cities[c];
    let d = yard_dir();
    let a0 = d.x.atan2(d.z);
    let foot = city.pos + d * RAMP_R;
    let mut w = vec![Way {
        at: v3(foot.x, g.ter.height(foot.x, foot.z), foot.z),
        under: false,
    }];
    const N: usize = 8;
    for k in 1..=N {
        let t = k as f32 / N as f32;
        let a = a0 + t * PI;
        let at = city.pos + v3(a.sin(), 0., a.cos()) * RAMP_R;
        let y = lerp(w[0].at.y, city.pos.y + FURNACE_H, t);
        w.push(Way {
            at: v3(at.x, y, at.z),
            under: true,
        });
    }
    let a = a0 + PI;
    let rim = city.pos + v3(a.sin(), 0., a.cos()) * (MOUTH_R + 1.);
    w.push(Way {
        at: v3(rim.x, city.pos.y + FURNACE_H, rim.z),
        under: true,
    });
    w
}
/// Something tipped into city `c`'s furnace: `metal` more, the mouth flaring and a glug, bigger
/// for bigger things.
pub fn smelt(g: &mut Game, c: usize, metal: f32) {
    let f = &mut g.cities[c].furnace;
    f.metal += metal;
    f.fed += metal;
    let k = clamp(metal / 4., 0.25, 1.);
    f.flare = 1.;
    f.flare_k = f.flare_k.max(k);
    let at = g.cities[c].pos + v3(0., FURNACE_H, 0.);
    g.sfx(Sfx::Smelt(k), Some(at));
    if metal >= 2. {
        let near = 1. - ((at - g.eye).len() / 80.).min(1.);
        feel(g, Feel::Smelt, None, k * near, 0., None, None);
    }
}

/// The nearest of `team`'s cities to `at`.
pub fn nearest(g: &Game, team: u8, at: V3) -> Option<usize> {
    (0..g.cities.len())
        .filter(|&c| g.cities[c].team == team)
        .min_by(|&a, &b| {
            let d = |c: usize| (g.cities[c].pos - at).len();
            d(a).total_cmp(&d(b))
        })
}
/// The city whose reach `at` is in, if any.
pub fn city_at(g: &Game, at: V3) -> Option<usize> {
    (0..g.cities.len()).find(|&c| {
        let p = g.cities[c].pos;
        hypot2(at.x - p.x, at.z - p.z) <= REACH
    })
}
/// Whether you can step from the surgeon you're at into demigod `id`: one of yours, standing,
/// within `RANGE` of it.
pub fn can_step_in(g: &Game, id: MechId) -> bool {
    let Some(c) = g.surgeon() else {
        return false;
    };
    let (city, m) = (&g.cities[c], &g.mechs[id]);
    let flat = v3(m.x - city.pos.x, 0., m.z - city.pos.z);
    m.alive && m.team == city.team && flat.len() <= RANGE
}
/// Your demigods you can step into from the surgeon, nearest the cursor first.
pub fn in_range(g: &Game) -> Vec<MechId> {
    let Some(c) = g.surgeon() else {
        return vec![];
    };
    let at = g.cities[c].surgeon.cursor;
    let mut v: Vec<MechId> = (0..g.mechs.len()).filter(|&i| can_step_in(g, i)).collect();
    let d = |i: MechId| hypot2(g.mechs[i].x - at.x, g.mechs[i].z - at.z);
    v.sort_by(|&a, &b| d(a).total_cmp(&d(b)));
    v
}
/// A body you can step into: a demigod, or the digger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Body {
    Mech(MechId),
    Digger,
}
/// Whether the digger is near enough to the surgeon you're at to step into.
pub fn digger_in_range(g: &Game) -> bool {
    let (Some(c), Some(d)) = (g.surgeon(), &g.digger) else {
        return false;
    };
    let o = g.cities[c].pos;
    hypot2(d.pos.x - o.x, d.pos.z - o.z) <= RANGE
}
/// Where `b` is, if you can step into it.
fn body_at(g: &Game, b: Body) -> Option<V3> {
    match b {
        Body::Mech(id) => can_step_in(g, id).then(|| g.mechs[id].pos()),
        Body::Digger => g
            .digger
            .as_ref()
            .filter(|_| digger_in_range(g))
            .map(|d| d.pos),
    }
}
/// How near the cursor snaps, as far out as the view is.
fn snap_r(s: &Surgeon) -> f32 {
    lerp(SNAP[0], SNAP[1], s.zoom)
}
fn flat(a: V3, b: V3) -> f32 {
    hypot2(a.x - b.x, a.z - b.z)
}
/// Where the plan in hand would go in city `c`.
fn plan_at(g: &Game, c: usize) -> Option<V3> {
    let s = &g.cities[c].surgeon;
    if !s.build {
        return None;
    }
    match s.tool {
        crate::works::Tool::Place => {}
        crate::works::Tool::Pipe if s.from.is_some() => return None, // it goes where you point
        crate::works::Tool::Pipe => return crate::works::start_at(g, c, s.cursor).map(|p| p.2),
        crate::works::Tool::Track if s.from.is_some() => return None,
        crate::works::Tool::Track | crate::works::Tool::Stay => {
            return crate::track::start_at(g, c, s.cursor).map(|p| p.2)
        }
    }
    let p = crate::print::plan(g, c, s.choice, s.cursor)?;
    Some(crate::print::plan_pos(g, c, p))
}
/// What the cursor is snapped to, and where: the plot for what's in hand, or the body it's on.
/// The ring is on that then, not on the cursor.
pub fn snapped(g: &Game, c: usize) -> Option<V3> {
    let s = &g.cities[c].surgeon;
    if s.build {
        return plan_at(g, c).filter(|&at| flat(at, s.cursor) < snap_r(s));
    }
    let body = s.on.and_then(|b| body_at(g, b));
    body.or_else(|| on(g, c).map(|p| p.1))
}
/// What of factory city `c` the cursor is on, with nothing in hand (`track::pointed`), and where.
pub fn on(g: &Game, c: usize) -> Option<(crate::track::Point, V3)> {
    let s = &g.cities[c].surgeon;
    if s.build || s.wheel || s.on.is_some() {
        return None;
    }
    if let Some(t) = s.strip {
        return crate::strip::point(g, c, t.at);
    }
    crate::track::pointed(g, c)
}
/// Puts city `c`'s cursor at `at` (as near as it goes), on the body there if there is one.
pub fn point_at(g: &mut Game, c: usize, at: V3) {
    let (r, o) = (cursor_reach(&g.cities[c]), g.cities[c].pos);
    let s = &mut g.cities[c].surgeon;
    (s.cursor, s.cv, s.on) = (within(o, at, r), V3::ZERO, None);
    s.cursor.y = g.ter.height(s.cursor.x, s.cursor.z);
    let on = body_under(g, c);
    g.cities[c].surgeon.on = on;
}
/// The body the cursor is by, near enough to snap to.
fn body_under(g: &Game, c: usize) -> Option<Body> {
    let s = &g.cities[c].surgeon;
    let b = nearest_to(g, s.cursor)?;
    let off = flat(body_at(g, b)?, s.cursor);
    if g.cities[c].works.is_some() {
        // (in a factory city there's plenty else to be on: only if it's the nearest)
        let other = crate::track::pointed(g, c).map(|p| flat(p.1, s.cursor));
        return (off < SNAP[0] && other.is_none_or(|o| off < o + 1.)).then_some(b);
    }
    (off < snap_r(s)).then_some(b)
}
/// How far out the cursor goes: to anything you could step into; with something in hand, only as
/// far as the arms reach.
fn cursor_reach(city: &City) -> f32 {
    if city.surgeon.build && city.works.is_some() {
        crate::works::LAY + 6.
    } else if city.surgeon.build {
        REACH
    } else {
        RANGE
    }
}
fn within(o: V3, at: V3, r: f32) -> V3 {
    let k = (r / flat(at, o).max(1e-3)).min(1.);
    v3(o.x + (at.x - o.x) * k, at.y, o.z + (at.z - o.z) * k)
}
/// The body you'd step into from the surgeon: the one the cursor is on, or else the nearest to
/// it of those in range.
pub fn nearest_body(g: &Game) -> Option<Body> {
    let s = &g.cities[g.surgeon()?].surgeon;
    let on = s.on.filter(|&b| body_at(g, b).is_some());
    on.or_else(|| nearest_to(g, s.cursor))
}
fn nearest_to(g: &Game, at: V3) -> Option<Body> {
    let off = |x: f32, z: f32| hypot2(x - at.x, z - at.z);
    let mech = in_range(g).first().copied();
    let digger = g.digger.as_ref().filter(|_| digger_in_range(g));
    match (mech, digger) {
        (Some(m), Some(d)) if off(d.pos.x, d.pos.z) >= off(g.mechs[m].x, g.mechs[m].z) => {
            Some(Body::Mech(m))
        }
        (_, Some(_)) => Some(Body::Digger),
        (m, None) => m.map(Body::Mech),
    }
}
/// Step into a body from the surgeon.
pub fn enter(g: &mut Game, b: Body) -> bool {
    match b {
        Body::Mech(id) => step_in(g, id),
        Body::Digger => step_in_digger(g),
    }
}
/// Step into the digger from the surgeon (docs/specs/19-ore-and-the-third-body.md): the demigod
/// you were last in goes on thinking for itself.
pub fn step_in_digger(g: &mut Game) -> bool {
    let Some(c) = g.surgeon().filter(|_| digger_in_range(g)) else {
        return false;
    };
    g.cities[c].surgeon.build = false;
    g.seat = Seat::Digger;
    (g.target, g.guide, g.up_in) = (None, None, None);
    if let Some(d) = g.digger.as_mut() {
        d.cam_yaw = d.heading;
        d.squash.kick(3.);
    }
    g.sfx(Sfx::StepDig, None);
    feel(g, Feel::StepIn, None, 1., 0., None, None);
    true
}
/// Step into demigod `id` from the surgeon: its view is yours now, and the one you were in (if
/// any) thinks for itself.
pub fn step_in(g: &mut Game, id: MechId) -> bool {
    if !can_step_in(g, id) {
        return false;
    }
    if let Some(c) = g.surgeon() {
        g.cities[c].surgeon.build = false;
    }
    g.seat = Seat::Mech;
    g.player = id;
    g.target = None;
    g.guide = None;
    g.up_in = None;
    let m = &mut g.mechs[id];
    (m.ai.still, m.beam_on, m.centring) = (false, false, true);
    g.sfx(Sfx::StepIn, None);
    feel(g, Feel::StepIn, Some(id), 1., 0., None, None);
    true
}
/// Up from the demigod or the digger you're in to the nearest of your surgeons.
pub fn go_up(g: &mut Game) {
    if g.surgeon().is_some() || !g.city_game() {
        return;
    }
    let (team, at) = (g.p().team, crate::digger::here(g));
    let Some(c) = nearest(g, team, at) else {
        return;
    };
    if g.digging() {
        crate::digger::leave(g);
    }
    g.seat = Seat::Surgeon(c);
    g.up_in = None;
    g.zoom = false;
    let pm = g.pm();
    (pm.beam_on, pm.jetting) = (false, false);
    g.guide = None;
    // The view turns to look from the surgeon toward the body you left.
    let s = &mut g.cities[c].surgeon;
    s.strip = None;
    let to = at - s.base;
    if hypot2(to.x, to.z) > 1. {
        s.look = to.x.atan2(to.z);
    }
    g.sfx(Sfx::StepOut, None);
}

/// The surgeon's controls, while you're up at one: the left stick moves the cursor (as the view
/// faces), the right stick turns and zooms the view, D-pad up steps into the body it's on (or
/// nearest), B goes over to your next city's surgeon; Y held is the wheel, and A and B place and drop
/// what it put in hand (`wheel::control`). X held is the HUD's (the city, all of it).
pub fn control(g: &mut Game, i: &Input, dt: f32) {
    let Some(c) = g.surgeon() else {
        return;
    };
    if i.up && !g.cities[c].surgeon.build {
        if let Some(b) = nearest_body(g) {
            enter(g, b);
            return;
        }
    }
    if crate::wheel::control(g, c, i, dt) {
        // The wheel took it.
    } else if i.next_city {
        let team = g.cities[c].team;
        let mine: Vec<usize> = (0..g.cities.len())
            .filter(|&k| g.cities[k].team == team)
            .collect();
        if let Some(k) = mine.iter().position(|&k| k == c) {
            let n = mine[(k + 1) % mine.len()];
            if n != c {
                g.seat = Seat::Surgeon(n);
                g.cities[n].surgeon.look = g.cities[c].surgeon.look;
                g.sfx(Sfx::StepOut, None);
                return;
            }
        }
    }
    let s = &mut g.cities[c].surgeon;
    if !s.wheel {
        s.look += i.twist * LOOK_RATE * dt + i.twist_by;
        s.zoom = clamp(s.zoom - i.pitch * ZOOM_RATE * dt, 0., 1.);
    }
    steer(g, c, i, dt);
}
/// The cursor: where the stick points, as the view faces, at once. By something it can pick it
/// snaps to it; let go, it closes on that and stays on it.
fn steer(g: &mut Game, c: usize, i: &Input, dt: f32) {
    let was = snapped(g, c);
    let was_on = g.cities[c].surgeon.on;
    let s = &mut g.cities[c].surgeon;
    let (thr, turn) = if s.spent { (0., 0.) } else { (i.thr, i.turn) };
    s.spent &= s.wheel || hypot2(i.thr, i.turn) > SPENT;
    let (f, l) = (
        v3(s.look.sin(), 0., s.look.cos()),
        v3(s.look.cos(), 0., -s.look.sin()),
    );
    let lean = f * thr + l * turn;
    let k = lean.len().min(1.);
    let pushed = k > 0.05;
    let (want, rate) = if pushed {
        let top = lerp(CURSOR_TOP[0], CURSOR_TOP[1], s.zoom);
        (lean.norm() * (top * k.powf(1.5)), CURSOR_UP)
    } else {
        (V3::ZERO, CURSOR_STOP)
    };
    s.cv = s.cv + (want - s.cv) * (rate * dt).min(1.);
    s.cursor += s.cv * dt;
    if s.build {
        s.on = None;
    } else if pushed {
        let on = body_under(g, c);
        g.cities[c].surgeon.on = on;
    } else if s.on.is_some_and(|b| body_at(g, b).is_none()) {
        g.cities[c].surgeon.on = None; // gone, or walked off out of range
    }
    if !pushed {
        let s = &g.cities[c].surgeon;
        let to = if s.build {
            plan_at(g, c)
        } else {
            let body = s.on.and_then(|b| body_at(g, b));
            body.or_else(|| on(g, c).map(|p| p.1))
        };
        if let Some(to) = to {
            let s = &mut g.cities[c].surgeon;
            s.cursor = s.cursor + (to - s.cursor) * (SETTLE * dt).min(1.);
        }
    }
    let (r, o) = (cursor_reach(&g.cities[c]), g.cities[c].pos);
    let s = &mut g.cities[c].surgeon;
    s.cursor = within(o, s.cursor, r);
    s.cursor.y = g.ter.height(s.cursor.x, s.cursor.z);
    // A tick as it snaps to something else.
    let s = &g.cities[c].surgeon;
    let new = if s.build {
        let now = snapped(g, c);
        now.is_some_and(|n| was.is_none_or(|w| flat(n, w) > 1.))
    } else {
        s.on.is_some() && s.on != was_on
    };
    if new && pushed {
        g.sfx(Sfx::Pick, None);
    }
}

/// Every surgeon's head and arms, every furnace, mending at home, and going back up after your
/// demigod is lost.
pub fn step(g: &mut Game, dt: f32) {
    if !g.city_game() {
        return;
    }
    for c in 0..g.cities.len() {
        head(g, c, dt);
        let f = &mut g.cities[c].furnace;
        f.flare = (f.flare - dt / FLARE_T).max(0.);
        let now = (f.fed - f.fed_was) / dt * 60.;
        f.fed_was = f.fed;
        f.rate += (now - f.rate) * (dt / RATE_T).min(1.);
        if f.flare == 0. {
            f.flare_k = 0.;
        }
    }
    crate::raid::step(g, dt);
    crate::print::step(g, dt);
    mend(g, dt);
    // Your demigod destroyed: back up at a surgeon after a moment.
    if let Some(t) = g.up_in.as_mut() {
        *t -= dt;
        if *t <= 0. {
            g.up_in = None;
            go_up(g);
        }
    }
}

/// The surgeon's head comes round to the cursor in its own time: nothing waits for it.
fn head(g: &mut Game, c: usize, dt: f32) {
    let manned = g.surgeon() == Some(c);
    let s = &mut g.cities[c].surgeon;
    if !manned {
        (s.cv, s.on) = (V3::ZERO, None);
        (s.press, s.drop_t) = (None, 0.);
    }
    let (to, from) = (s.cursor - s.base, s.gaze - s.base);
    let (d, was) = (hypot2(to.x, to.z), hypot2(from.x, from.z));
    let mut yaw = from.x.atan2(from.z);
    // (the cursor by the column's own foot: down, not round)
    if d > 3. {
        let k = (HEAD * dt).min(1.);
        let by = wrap(to.x.atan2(to.z) - yaw) * k;
        yaw += clamp(by, -HEAD_TOP * dt, HEAD_TOP * dt);
    }
    let r = (was + (d - was) * (HEAD * dt).min(1.)).max(0.1);
    let at = s.base + v3(yaw.sin() * r, 0., yaw.cos() * r);
    s.gaze = v3(at.x, g.ter.height(at.x, at.z), at.z);
}

/// What in city `c` stops everything that walks or rolls: posts, each a middle and a radius.
pub fn posts(g: &Game, c: usize) -> Vec<(V3, f32)> {
    let mut posts = vec![(g.cities[c].pos, FURNACE_R)];
    posts.extend(crate::print::solid(g, c));
    if let Some(w) = &g.cities[c].works {
        // (the surgeon's up on its beam: only the legs are in the way)
        let legs = w.legs().into_iter();
        posts.extend(legs.map(|l| (l.2, crate::track::LEG_R)));
    }
    posts
}
/// Demigods don't walk through a furnace, the temple (`print::solid`) or the wall
/// (`sprawl::wall_push`).
pub fn solid(g: &mut Game) {
    for c in 0..g.cities.len() {
        let posts = posts(g, c);
        let Game { cities, mechs, .. } = g;
        let (o, wall) = (cities[c].pos, cities[c].wall);
        for m in mechs.iter_mut().filter(|m| m.alive) {
            if wall {
                let hp = &cities[c].wall_hp;
                (m.x, m.z) = crate::sprawl::wall_push(o, hp, m.x, m.z, m.radius());
            }
            for &(at, r) in &posts {
                let (dx, dz) = (m.x - at.x, m.z - at.z);
                let d = hypot2(dx, dz);
                let rr = r + m.radius();
                if d < rr && d > 0.01 {
                    m.x = at.x + dx / d * rr;
                    m.z = at.z + dz / d * rr;
                }
            }
        }
    }
}

/// Demigods near one of their side's cities mend: every part not lost, a share a second.
fn mend(g: &mut Game, dt: f32) {
    for m in g.mechs.iter_mut() {
        if !m.alive {
            continue;
        }
        let home = g
            .cities
            .iter()
            .any(|c| c.team == m.team && hypot2(m.x - c.pos.x, m.z - c.pos.z) <= REPAIR_R);
        m.mending = home && (0..Sec::N).any(|s| m.hp[s] > 0. && m.hp[s] < m.max[s]);
        if !m.mending {
            continue;
        }
        for s in 0..Sec::N {
            if m.hp[s] > 0. {
                m.hp[s] = (m.hp[s] + m.max[s] * REPAIR_RATE * dt).min(m.max[s]);
            }
        }
    }
}
