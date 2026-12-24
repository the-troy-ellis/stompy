//! Cities, their furnaces and their surgeons (docs/specs/13-furnace-and-surgeon.md; the first
//! pass with a crane was docs/specs/10-city.md). The owner, 2026-12-03: "The central robot surgeon
//! works like a 3d printer it has a smelting furnace at its base to create the raw metal it uses
//! to build the city"; "The cultists throw everything in"; "The hook needs to go, it wasn't
//! satisfying".
//!
//! A city is a furnace at its middle, the surgeon's column standing on it, and a camp of tiny
//! robots (`crowd.rs`) in its yard. The robots carry what they get up the furnace's ramp and tip
//! it into its mouth: the city's metal (`Furnace::metal`). Up at a surgeon (`Seat::Surgeon`) you
//! steer its gaze, a ring on the ground that glides with momentum (the old trolley's), and the
//! view follows it; placing buildings and printing them is `print.rs`.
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
/// The gaze's pace: its top speed (m/s), how hard it pulls toward the stick (m/s/s), and how hard
/// it brakes with the stick let go (the crane's trolley's).
pub const GAZE_TOP: f32 = 16.;
pub const GAZE_ACC: f32 = 22.;
pub const GAZE_BRAKE: f32 = 14.;
/// How far from its surgeon you can step into a demigod (m). Balance-relevant: a placeholder.
pub const RANGE: f32 = 220.;
/// A demigod this near one of its side's cities mends, this share of each part's full strength a
/// second (parts already lost stay lost). Balance-relevant: placeholders.
pub const REPAIR_R: f32 = 70.;
pub const REPAIR_RATE: f32 = 0.03;
/// After your demigod is destroyed, this long until you're back up at a surgeon.
pub const UP_AFTER: f32 = 3.5;
/// How fast the right stick turns the view round the gaze (rad/s), and zooms it.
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
    /// Its gaze: a point on the ground, gliding where the stick points; and its velocity.
    pub gaze: V3,
    pub gv: V3,
    /// The view: which way round you look (rad) and how far out (0 near .. 1 far).
    pub look: f32,
    pub zoom: f32,
    /// Something in hand from the wheel (`wheel.rs`), and what it is: the plan stands at the gaze.
    pub build: bool,
    pub choice: crate::print::Kind,
    /// Its arms (`print.rs`).
    pub arms: [crate::print::Arm; ARMS],
    /// The wheel (`wheel.rs`): open, the slice picked, and the mouse's pointer (x right, y up).
    pub wheel: bool,
    pub slice: usize,
    pub point: (f32, f32),
}
impl Surgeon {
    pub fn new(base: V3) -> Surgeon {
        let gaze = base + v3(0., 0., REACH * 0.4);
        let arms = std::array::from_fn(|k| crate::print::Arm::folded(base, k));
        Surgeon {
            base,
            gaze,
            gv: V3::ZERO,
            look: 0.,
            zoom: 0.5,
            build: false,
            choice: crate::print::Kind::Home,
            arms,
            wheel: false,
            slice: 0,
            point: (0., 0.),
        }
    }
    pub fn top(&self) -> V3 {
        self.base + v3(0., MAST_H, 0.)
    }
}
/// A city of `team` with its furnace at `pos`: the furnace, the surgeon on it, the robots' yard
/// beside it, and its first buildings (`print::first`).
pub fn found(g: &mut Game, pos: V3, team: u8, kind: Ch) -> usize {
    let base = v3(pos.x, crate::print::site_height(g, pos), pos.z);
    crate::print::lay_site(g, base);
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
    });
    crate::print::first(g, c);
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
/// Your demigods you can step into from the surgeon, nearest the gaze first.
pub fn in_range(g: &Game) -> Vec<MechId> {
    let Some(c) = g.surgeon() else {
        return vec![];
    };
    let gaze = g.cities[c].surgeon.gaze;
    let mut v: Vec<MechId> = (0..g.mechs.len()).filter(|&i| can_step_in(g, i)).collect();
    let d = |i: MechId| hypot2(g.mechs[i].x - gaze.x, g.mechs[i].z - gaze.z);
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
/// The body you'd step into from the surgeon: the one nearest its gaze, of those in range.
pub fn nearest_body(g: &Game) -> Option<Body> {
    let gaze = g.cities[g.surgeon()?].surgeon.gaze;
    let off = |x: f32, z: f32| hypot2(x - gaze.x, z - gaze.z);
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
    let to = at - s.base;
    if hypot2(to.x, to.z) > 1. {
        s.look = to.x.atan2(to.z);
    }
    g.sfx(Sfx::StepOut, None);
}

/// The surgeon's controls, while you're up at one: the left stick moves the gaze (as the view
/// faces), the right stick turns and zooms the view, D-pad up steps into the body nearest the
/// gaze, B goes over to your next city's surgeon; Y held is the wheel, and A and B place and drop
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
    if crate::wheel::control(g, c, i) {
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
        // (While the wheel is open the right stick points at it instead.)
        s.look += i.twist * LOOK_RATE * dt + i.twist_by;
        s.zoom = clamp(s.zoom - i.pitch * ZOOM_RATE * dt, 0., 1.);
    }
    // The gaze: toward where the stick points, as the view faces.
    let (f, l) = (
        v3(s.look.sin(), 0., s.look.cos()),
        v3(s.look.cos(), 0., -s.look.sin()),
    );
    let want = f * i.thr + l * i.turn;
    if want.len() > 0.05 {
        s.gv += want * (GAZE_ACC * dt / want.len().max(1.));
    } else {
        brake(&mut s.gv, dt);
    }
    let sp = s.gv.len();
    if sp > GAZE_TOP {
        s.gv = s.gv * (GAZE_TOP / sp);
    }
}
fn brake(v: &mut V3, dt: f32) {
    let s = v.len();
    if s > 0. {
        *v = *v * ((s - GAZE_BRAKE * dt).max(0.) / s);
    }
}

/// Every surgeon's gaze and arms, every furnace, mending at home, and going back up after your
/// demigod is lost.
pub fn step(g: &mut Game, dt: f32) {
    if !g.city_game() {
        return;
    }
    for c in 0..g.cities.len() {
        gaze(g, c, dt);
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

/// The gaze glides on, stays within the reach, and keeps to the ground.
fn gaze(g: &mut Game, c: usize, dt: f32) {
    let manned = g.surgeon() == Some(c);
    let s = &mut g.cities[c].surgeon;
    if !manned {
        brake(&mut s.gv, dt);
    }
    let mut t = s.gaze + s.gv * dt;
    let off = v3(t.x - s.base.x, 0., t.z - s.base.z);
    let d = off.len();
    if d > REACH {
        let n = off * (1. / d);
        t = s.base + n * REACH;
        let out = s.gv.dot(n);
        if out > 0. {
            s.gv = s.gv - n * out; // it runs to the edge of the reach and stays
        }
    }
    s.gaze = v3(t.x, g.ter.height(t.x, t.z), t.z);
}

/// What in city `c` stops everything that walks or rolls: posts, each a middle and a radius.
pub fn posts(g: &Game, c: usize) -> Vec<(V3, f32)> {
    let mut posts = vec![(g.cities[c].pos, FURNACE_R)];
    posts.extend(crate::print::solid(g, c));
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
