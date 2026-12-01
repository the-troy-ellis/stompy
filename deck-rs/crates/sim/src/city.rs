//! Cities and their cranes (docs/specs/10-city.md), the first pass. The owner, 2026-12-01:
//! "The rts is a god crane in the sky"; "The crane is planted in the city so cities become home
//! bases that you have to make it to in order to repair"; "One crane in each city"; stepping into
//! a demigod is a jump to its view, "but maybe being within range to possess is an interesting
//! idea, that makes travel more valuable".
//!
//! A city is a camp of tiny robots (`crowd.rs`) with a crane planted beside it. Up at a crane
//! (`Seat::Crane`) the controls are the crane's: its trolley glides along under the jib with
//! momentum, the hook swings on its cable, and it lifts ore boulders and drops them with a thunk
//! (tiny robots under one are flattened: an honour). A boulder at rest is ore the robots mine like
//! any face the digger cut, so carrying one in near the camp shortens their walk.
//!
//! From the crane you step into any of your demigods within `RANGE` of it; from inside one you go
//! back up to the nearest of your cranes, however far it walked. A demigod mends only near one of
//! its side's cities (`REPAIR_R`), so a hurt one has to walk home. While you're up, the demigod you
//! were in thinks for itself, like any other.
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// The crane: its mast's height above the city's ground, the jib's reach (how far out the trolley
/// runs) and how near the mast it can come.
pub const MAST_H: f32 = 40.;
pub const REACH: f32 = 60.;
pub const NEAR: f32 = 7.;
/// Where the mast stands from the camp's middle (beside the ore pile, not on it).
pub const MAST_OFF: V3 = V3 {
    x: 9.,
    y: 0.,
    z: 6.,
};
/// The trolley's pace: its top speed (m/s), how hard it pulls toward the stick (m/s/s), and how
/// hard it brakes with the stick let go.
pub const TROLLEY_TOP: f32 = 16.;
pub const TROLLEY_ACC: f32 = 22.;
pub const TROLLEY_BRAKE: f32 = 14.;
/// The cable: shortest, longest (m) and how fast it winds (m/s). The hook's swing loses this share
/// of its speed a second.
pub const CABLE_MIN: f32 = 4.;
pub const CABLE_MAX: f32 = MAST_H - 3.;
pub const WINCH: f32 = 10.;
pub const SWING_DAMP: f32 = 0.12;
/// The hook takes a boulder this near it (m, from the boulder's top).
pub const GRAB_R: f32 = 3.;
/// A boulder: its radius for the ore in it (the robots' pieces), and falling faster than this it
/// lands with a thunk and flattens what is under it.
pub const BOULDER_ORE: u32 = 20;
pub const THUNK_SPEED: f32 = 4.;
/// How far from its crane you can step into a demigod (m). Balance-relevant: a placeholder.
pub const RANGE: f32 = 220.;
/// A demigod this near one of its side's cities mends, this share of each part's full strength a
/// second (parts already lost stay lost). Balance-relevant: placeholders.
pub const REPAIR_R: f32 = 70.;
pub const REPAIR_RATE: f32 = 0.03;
/// After your demigod is destroyed, this long until you're back up at a crane.
pub const UP_AFTER: f32 = 3.5;
/// The crane's world falls a little faster than the real one: the swing and the drop read better.
const GRAVITY: f32 = 14.;
/// How fast the right stick turns the view round the crane (rad/s), and zooms it.
pub const LOOK_RATE: f32 = 1.8;
pub const ZOOM_RATE: f32 = 0.9;

#[derive(Clone, Debug)]
pub struct City {
    pub pos: V3,
    pub team: u8,
    /// The demigods its temple makes (world.md: a city makes only its own kind).
    pub kind: Ch,
    /// Its tiny robots' camp (`crowd.camps`).
    pub camp: usize,
    pub crane: Crane,
}
#[derive(Clone, Debug)]
pub struct Crane {
    /// The mast's foot.
    pub base: V3,
    /// The trolley, out along the jib, at the jib's height; and its velocity.
    pub trolley: V3,
    pub tv: V3,
    /// The cable's length, the hook's position and velocity (a weight on a rope).
    pub cable: f32,
    pub hook: V3,
    pub hv: V3,
    /// The boulder on the hook.
    pub load: Option<usize>,
    /// The view: which way round you look (rad) and how far out (0 near .. 1 far).
    pub look: f32,
    pub zoom: f32,
    /// The demigod picked to step into (X cycles), if any.
    pub pick: Option<MechId>,
    /// The grab button held last step (a press grabs or lets go).
    pub held: bool,
}
impl Crane {
    pub fn new(base: V3) -> Crane {
        let top = base + v3(0., MAST_H, 0.);
        // Out to the side of the way the view first faces, so the jib shows side-on.
        let trolley = top + v3(REACH * 0.5, 0., 0.);
        Crane {
            base,
            trolley,
            tv: V3::ZERO,
            cable: 14.,
            hook: trolley - v3(0., 14., 0.),
            hv: V3::ZERO,
            load: None,
            look: 0.,
            zoom: 0.5,
            pick: None,
            held: false,
        }
    }
    pub fn top(&self) -> V3 {
        self.base + v3(0., MAST_H, 0.)
    }
}
/// An ore boulder: a crowd spot (`crowd.spots[spot]`, its ore the spot's `left`) that the crane
/// can carry. Lifted, its spot is empty until it is set down.
#[derive(Clone, Debug)]
pub struct Boulder {
    pub pos: V3,
    pub vel: V3,
    pub spot: usize,
    /// The ore in it while it is off the ground.
    pub carried: u32,
    pub held: bool,
    pub resting: bool,
}
impl Boulder {
    /// Its radius for the ore left in it: a full one 2.2 m, shrinking as it is mined.
    pub fn r(&self, ore: u32) -> f32 {
        0.9 + 1.3 * (ore as f32 / BOULDER_ORE as f32).sqrt()
    }
}

/// A city of `team` at `pos`: a camp of tiny robots and a crane beside it.
pub fn found(g: &mut Game, pos: V3, team: u8, kind: Ch) -> usize {
    let camp = crate::crowd::found_camp(g, pos, team);
    let at = g.crowd.camps[camp].pos + MAST_OFF;
    let base = v3(at.x, g.ter.height(at.x, at.z), at.z);
    g.cities.push(City {
        pos: g.crowd.camps[camp].pos,
        team,
        kind,
        camp,
        crane: Crane::new(base),
    });
    g.cities.len() - 1
}

/// A boulder of ore lying on the ground at `at`.
pub fn boulder(g: &mut Game, at: V3, ore: u32) -> usize {
    let y = g.ter.height(at.x, at.z);
    let b = Boulder {
        pos: V3::ZERO,
        vel: V3::ZERO,
        spot: g.crowd.spots.len(),
        carried: 0,
        held: false,
        resting: true,
    };
    let r = b.r(ore);
    let pos = v3(at.x, y + r * 0.8, at.z);
    g.crowd.spots.push(crate::crowd::Spot {
        pos: v3(at.x, y, at.z),
        left: ore,
    });
    g.boulders.push(Boulder { pos, ..b });
    g.boulders.len() - 1
}
/// The ore in a boulder now.
pub fn ore_in(g: &Game, b: usize) -> u32 {
    let bd = &g.boulders[b];
    if bd.held || !bd.resting {
        bd.carried
    } else {
        g.crowd.spots[bd.spot].left
    }
}

/// The nearest of `team`'s cities to `at`.
pub fn nearest(g: &Game, team: u8, at: V3) -> Option<usize> {
    (0..g.cities.len())
        .filter(|&c| g.cities[c].team == team)
        .min_by(|&a, &b| {
            let d = |c: usize| (g.cities[c].crane.base - at).len();
            d(a).total_cmp(&d(b))
        })
}
/// Whether you can step from the crane you're at into demigod `id`: one of yours, standing,
/// within `RANGE` of the crane.
pub fn can_step_in(g: &Game, id: MechId) -> bool {
    let Some(c) = g.crane() else {
        return false;
    };
    let (city, m) = (&g.cities[c], &g.mechs[id]);
    let flat = v3(m.x - city.crane.base.x, 0., m.z - city.crane.base.z);
    m.alive && m.team == city.team && flat.len() <= RANGE
}
/// Your demigods you can step into from the crane, nearest the hook first.
pub fn in_range(g: &Game) -> Vec<MechId> {
    let Some(c) = g.crane() else {
        return vec![];
    };
    let hook = g.cities[c].crane.hook;
    let mut v: Vec<MechId> = (0..g.mechs.len()).filter(|&i| can_step_in(g, i)).collect();
    let d = |i: MechId| hypot2(g.mechs[i].x - hook.x, g.mechs[i].z - hook.z);
    v.sort_by(|&a, &b| d(a).total_cmp(&d(b)));
    v
}
/// Step into demigod `id` from the crane: its view is yours now, and the one you were in (if any)
/// thinks for itself.
pub fn step_in(g: &mut Game, id: MechId) -> bool {
    if !can_step_in(g, id) {
        return false;
    }
    if let Some(c) = g.crane() {
        g.cities[c].crane.pick = None;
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
/// Up from the demigod you're in to the nearest of your cranes.
pub fn go_up(g: &mut Game) {
    if g.crane().is_some() || !g.city_game() {
        return;
    }
    let p = g.p();
    let (team, at) = (p.team, v3(p.x, p.y, p.z));
    let Some(c) = nearest(g, team, at) else {
        return;
    };
    g.seat = Seat::Crane(c);
    g.up_in = None;
    g.zoom = false;
    let pm = g.pm();
    (pm.beam_on, pm.jetting) = (false, false);
    g.guide = None;
    // The view turns to look from the crane toward the demigod you left.
    let cr = &mut g.cities[c].crane;
    let to = at - cr.base;
    if hypot2(to.x, to.z) > 1. {
        cr.look = to.x.atan2(to.z);
    }
    g.sfx(Sfx::StepOut, None);
}

/// The crane's controls, while you're up at one: the left stick moves the trolley (as the view
/// faces), the right stick turns and zooms the view, RT lowers the hook and LT raises it, A grabs
/// or lets go, X picks the next demigod in range, D-pad up steps into it (or the nearest the hook),
/// B goes over to your next city's crane.
pub fn control(g: &mut Game, i: &Input, dt: f32) {
    let Some(c) = g.crane() else {
        return;
    };
    if i.up {
        let pick = g.cities[c].crane.pick.filter(|&m| can_step_in(g, m));
        if let Some(m) = pick.or_else(|| in_range(g).first().copied()) {
            step_in(g, m);
            return;
        }
    }
    if i.next_city {
        let team = g.cities[c].team;
        let mine: Vec<usize> = (0..g.cities.len())
            .filter(|&k| g.cities[k].team == team)
            .collect();
        if let Some(k) = mine.iter().position(|&k| k == c) {
            let n = mine[(k + 1) % mine.len()];
            if n != c {
                g.seat = Seat::Crane(n);
                g.cities[n].crane.look = g.cities[c].crane.look;
                g.sfx(Sfx::StepOut, None);
                return;
            }
        }
    }
    if i.target {
        let list = in_range(g);
        let cr = &mut g.cities[c].crane;
        cr.pick = match cr.pick.and_then(|p| list.iter().position(|&m| m == p)) {
            Some(k) => list.get(k + 1).copied(),
            None => list.first().copied(),
        };
    }
    let cr = &mut g.cities[c].crane;
    cr.look += i.twist * LOOK_RATE * dt + i.twist_by;
    cr.zoom = clamp(cr.zoom - i.pitch * ZOOM_RATE * dt, 0., 1.);
    // The trolley: toward where the stick points, as the view faces.
    let (f, l) = (
        v3(cr.look.sin(), 0., cr.look.cos()),
        v3(cr.look.cos(), 0., -cr.look.sin()),
    );
    let want = f * i.thr + l * i.turn;
    let push = want.len().min(1.);
    if push > 0.05 {
        cr.tv += want * (TROLLEY_ACC * dt / want.len().max(1.));
    } else {
        let s = cr.tv.len();
        if s > 0. {
            cr.tv = cr.tv * ((s - TROLLEY_BRAKE * dt).max(0.) / s);
        }
    }
    let s = cr.tv.len();
    if s > TROLLEY_TOP {
        cr.tv = cr.tv * (TROLLEY_TOP / s);
    }
    cr.cable = clamp(
        cr.cable + (if i.energy { WINCH } else { 0. } - if i.missile { WINCH } else { 0. }) * dt,
        CABLE_MIN,
        CABLE_MAX,
    );
    // A press of A: grab the boulder by the hook, or let go of the one on it.
    let press = i.jets && !cr.held;
    cr.held = i.jets;
    if press {
        if let Some(b) = cr.load {
            let_go(g, c, b);
        } else {
            grab(g, c);
        }
    }
}

/// Every crane's trolley, cable and hook, every boulder's fall, and mending at home.
pub fn step(g: &mut Game, dt: f32) {
    if !g.city_game() {
        return;
    }
    for c in 0..g.cities.len() {
        swing(g, c, dt);
    }
    fall(g, dt);
    mend(g, dt);
    // Your demigod destroyed: back up at a crane after a moment.
    if let Some(t) = g.up_in.as_mut() {
        *t -= dt;
        if *t <= 0. {
            g.up_in = None;
            go_up(g);
        }
    }
}

fn swing(g: &mut Game, c: usize, dt: f32) {
    let top = g.cities[c].crane.top();
    let manned = g.crane() == Some(c);
    let cr = &mut g.cities[c].crane;
    if !manned {
        // Nobody at it: the trolley coasts to a stop.
        let s = cr.tv.len();
        if s > 0. {
            cr.tv = cr.tv * ((s - TROLLEY_BRAKE * dt).max(0.) / s);
        }
    }
    // The trolley stays under the jib: between NEAR and REACH of the mast, at its top.
    let mut t = cr.trolley + cr.tv * dt;
    let off = v3(t.x - top.x, 0., t.z - top.z);
    let d = off.len();
    if !(NEAR..=REACH).contains(&d) {
        let n = if d > 1e-3 {
            off * (1. / d)
        } else {
            v3(0., 0., 1.)
        };
        t = top + n * clamp(d, NEAR, REACH);
        let out = cr.tv.dot(n);
        if (d > REACH && out > 0.) || (d < NEAR && out < 0.) {
            cr.tv = cr.tv - n * out; // it runs into the end stop and stays
        }
    }
    cr.trolley = v3(t.x, top.y, t.z);
    // The hook: a weight on a rope. Gravity, a little damping, then held to the cable's length.
    let carried = cr.load.map_or(0., |b| g.boulders[b].carried as f32);
    let r = 0.9 + 1.3 * (carried / BOULDER_ORE as f32).sqrt();
    let below = if cr.load.is_some() { r + 0.6 } else { 0.6 };
    cr.hv.y -= GRAVITY * dt;
    cr.hv = cr.hv * (1. - SWING_DAMP * dt).max(0.);
    let mut h = cr.hook + cr.hv * dt;
    let rope = h - cr.trolley;
    let len = rope.len();
    if len > cr.cable {
        let n = rope * (1. / len);
        h = cr.trolley + n * cr.cable;
        let out = cr.hv.dot(n);
        if out > 0. {
            cr.hv = cr.hv - n * out;
        }
    }
    // It rests on the ground (or the boulder under it on the ground) rather than sinking in.
    let floor = g.ter.height(h.x, h.z) + below;
    if h.y < floor {
        h.y = floor;
        if cr.hv.y < 0. {
            cr.hv.y = 0.;
        }
        cr.hv.x *= (1. - 4. * dt).max(0.);
        cr.hv.z *= (1. - 4. * dt).max(0.);
    }
    cr.hook = h;
    if let Some(b) = cr.load {
        let bd = &mut g.boulders[b];
        bd.pos = h - v3(0., below - 0.3, 0.);
        bd.vel = cr.hv;
    }
}

fn grab(g: &mut Game, c: usize) {
    let hook = g.cities[c].crane.hook;
    let taken: Vec<usize> = g.cities.iter().filter_map(|k| k.crane.load).collect();
    let mut best: Option<(usize, f32)> = None;
    for b in 0..g.boulders.len() {
        if taken.contains(&b) || ore_in(g, b) == 0 {
            continue;
        }
        let bd = &g.boulders[b];
        let top = bd.pos + v3(0., bd.r(ore_in(g, b)), 0.);
        let d = (top - hook).len();
        if d < GRAB_R && best.is_none_or(|x| d < x.1) {
            best = Some((b, d));
        }
    }
    let Some((b, _)) = best else {
        g.sfx(Sfx::Grab(false), Some(hook)); // the hook clacks shut on nothing
        return;
    };
    // Off the ground: its ore goes with it, and the robots working it go home.
    let s = g.boulders[b].spot;
    let ore = if g.boulders[b].resting {
        std::mem::take(&mut g.crowd.spots[s].left)
    } else {
        g.boulders[b].carried
    };
    let bd = &mut g.boulders[b];
    (bd.carried, bd.held, bd.resting) = (ore, true, false);
    crate::crowd::abandon(g, s);
    g.cities[c].crane.load = Some(b);
    g.sfx(Sfx::Grab(true), Some(hook));
    feel(g, Feel::Grab, None, 0.6, 0., None, None);
}
fn let_go(g: &mut Game, c: usize, b: usize) {
    g.cities[c].crane.load = None;
    let bd = &mut g.boulders[b];
    bd.held = false;
    let at = bd.pos;
    g.sfx(Sfx::Grab(false), Some(at));
}

/// Boulders let go fall, and land: hard, a thunk, and what is under them flattened.
fn fall(g: &mut Game, dt: f32) {
    for b in 0..g.boulders.len() {
        let bd = &g.boulders[b];
        if bd.held || bd.resting {
            continue;
        }
        let r = bd.r(bd.carried);
        let mut v = bd.vel;
        v.y -= GRAVITY * dt;
        let p = bd.pos + v * dt;
        let ground = g.ter.height(p.x, p.z);
        if p.y - r * 0.8 > ground {
            let bd = &mut g.boulders[b];
            (bd.pos, bd.vel) = (p, v);
            continue;
        }
        // Down. Its ore is a face the robots can work again, where it lies.
        let hit = -v.y;
        let pos = v3(p.x, ground + r * 0.8, p.z);
        let bd = &mut g.boulders[b];
        (bd.pos, bd.vel, bd.resting) = (pos, V3::ZERO, true);
        let (s, ore) = (bd.spot, std::mem::take(&mut bd.carried));
        g.crowd.spots[s] = crate::crowd::Spot {
            pos: v3(p.x, ground, p.z),
            left: ore,
        };
        g.crowd.plan_t = 0.; // the ways to it are new
        if hit > THUNK_SPEED {
            let k = clamp(hit / 20., 0.2, 1.) * (0.5 + 0.5 * r / 2.2);
            crate::crowd::crush(g, pos, r + 0.4);
            g.sfx(Sfx::Drop(k), Some(pos));
            let from = match g.crane() {
                Some(c) => g.cities[c].crane.hook,
                None => g.eye,
            };
            let near = 1. - ((pos - from).len() / 120.).min(1.);
            feel(g, Feel::Drop, None, k * near, 0., None, None);
            let col = crate::effects::dust_col(g, 1.);
            for _ in 0..10 {
                let r2 = &mut g.rng;
                let a = r2.range(0., TAU);
                let vv = v3(a.cos() * 5., r2.range(0.5, 2.), a.sin() * 5.);
                let life = r2.range(0.8, 1.6);
                crate::effects::particle(
                    g,
                    v3(pos.x, ground + 0.3, pos.z),
                    vv,
                    life,
                    r * 0.8,
                    col,
                    PKind::Dust,
                    0.,
                );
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
