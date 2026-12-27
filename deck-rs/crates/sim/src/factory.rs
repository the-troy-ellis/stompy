//! Every building is a factory (docs/specs/13-furnace-and-surgeon.md; the owner, 2026-12-03:
//! "the buildings that arent temples are factories that produce the population of cultists for
//! the city"). A home makes cultists while the city has room for them (four a storey) and the
//! furnace has the metal; in the temple, the surgeon prints the city's kind of demigod on the
//! bed, bottom up, a bay at a time (legs, body, core, arms), drawing its metal as it goes, up to
//! `DEMIGODS` a city. A new one steps off the bed and walks out of the gate on its city's side,
//! and thinks for itself.
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::print::Kind;

/// A storey houses this many (`docs/specs/08-buildings.md`).
pub const PER_STOREY: usize = 4;
/// A cultist: what it costs and how long a home takes to make one. Balance-relevant: placeholders
/// (the crowd's old "every five ore grows one").
pub const CULTIST_METAL: f32 = 5.;
pub const CULTIST_T: f32 = 8.;
/// A demigod: metal for each of its tons (BARRY at 50 t: 80, the browser's 50 ore and 30
/// salvage), seconds for every 50 t (the browser's `mechTime`), and the most a city keeps.
/// Balance-relevant: placeholders (the owner: "this is a balancing decision that will need
/// gameplay time to determine").
pub const DEMIGOD_METAL_T: f32 = 1.6;
pub const DEMIGOD_T: f32 = 30.;
pub const DEMIGODS: usize = 3;
/// The bays it's made in, in order: legs, body, core, arms.
pub const BAYS: usize = 4;

/// Who a city's metal is for: its homes (their storeys and the robots they make), or the temple's
/// demigods. The owner, 2026-12-24, asked who gets it first: half each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum For {
    #[default]
    Homes,
    Temple,
}
/// A turn at the metal: a robot's worth.
const TURN: f32 = CULTIST_METAL;
/// Whether `who` in city `c` has something waiting on metal.
fn wanting(g: &Game, c: usize, who: For) -> bool {
    let city = &g.cities[c];
    match who {
        For::Temple => crate::print::temple(g, c).is_some_and(|b| wants(g, c, b)),
        For::Homes => {
            city.buildings.iter().any(|b| b.waiting() || b.hurt())
                || (city
                    .buildings
                    .iter()
                    .any(|b| b.kind == Kind::Home && b.making >= CULTIST_T)
                    && room(g, c) > people(g, c))
        }
    }
}
/// Takes `need` metal out of city `c`'s furnace for `who`, if it's there and theirs to take. With
/// both wanting it and little there, they take turns at it (`TURN` each), so each gets half; with
/// plenty, nobody waits. None from a cold furnace (`raid.rs`). Whether it did.
pub fn draw(g: &mut Game, c: usize, who: For, need: f32) -> bool {
    let metal = g.cities[c].furnace.metal;
    if metal < need || g.cities[c].flame.out() {
        return false;
    }
    if g.cities[c].works.is_some() {
        g.cities[c].furnace.metal -= need; // (its temple takes parts, not metal)
        return true;
    }
    let other = match who {
        For::Homes => For::Temple,
        For::Temple => For::Homes,
    };
    let short = metal < need + 2. * TURN;
    let both = wanting(g, c, other);
    // A rival short of guards arms itself first (docs/specs/21-raids.md).
    let bare = g.cities[c].team != g.p().team && standing(g, c) < crate::raid::LEAST;
    if short && both && bare {
        if who == For::Homes {
            return false;
        }
        g.cities[c].furnace.metal -= need;
        return true;
    }
    let f = &mut g.cities[c].furnace;
    if short && both {
        if f.turn != who {
            return false;
        }
        f.had += need;
        if f.had >= TURN - 1e-3 {
            (f.turn, f.had) = (other, f.had - TURN);
        }
    }
    f.metal -= need;
    true
}

/// What a demigod of kind `ch` costs and takes.
pub fn demigod_cost(ch: Ch) -> (f32, f32) {
    let t = chassis(ch).tons;
    (t * DEMIGOD_METAL_T, DEMIGOD_T * t / 50.)
}
/// The room city `c` has: four a printed storey of its homes, and its shacks' beds (`sprawl.rs`).
pub fn room(g: &Game, c: usize) -> usize {
    g.cities[c]
        .buildings
        .iter()
        .filter(|b| b.kind == Kind::Home)
        .map(|b| b.printed.floor() as usize * PER_STOREY)
        .sum::<usize>()
        + crate::sprawl::beds(g, c)
}
/// City `c`'s robots, standing.
pub fn people(g: &Game, c: usize) -> usize {
    let camp = g.cities[c].camp;
    g.crowd
        .bots
        .iter()
        .filter(|b| b.camp == camp && b.job != crate::crowd::Job::Flat)
        .count()
}
/// City `c`'s demigods made in its temple and still standing.
pub fn standing(g: &Game, c: usize) -> usize {
    g.cities[c]
        .made
        .iter()
        .filter(|&&id| g.mechs[id].alive)
        .count()
}
/// How tall a demigod of kind `ch` stands, and how wide it is (its radius).
pub fn demigod_size(ch: Ch) -> (f32, f32) {
    let (geo, sc) = (geo_for(ch), chassis(ch).scale);
    (geo.height * sc, geo.radius * sc)
}
/// Where a new demigod stands in the temple (the bed's middle, on the ground), and which way it
/// faces: out of the gate.
pub fn door(g: &Game, c: usize, b: usize) -> (V3, f32) {
    let bd = &g.cities[c].buildings[b];
    let at = crate::print::bed(bd);
    (v3(at.x, bd.pos.y, at.z), bd.yaw)
}
/// Whether the temple `b` wants a demigod printed: it's finished, and the city has fewer than
/// `DEMIGODS` standing.
pub fn wants(g: &Game, c: usize, b: usize) -> bool {
    if g.cities[c].works.is_some() {
        return !g.cities[c].buildings[b].waiting() && crate::works::whole(&g.cities[c]);
    }
    let room = standing(g, c) < DEMIGODS && crate::tour::may_make(g, c);
    !g.cities[c].buildings[b].waiting() && room
}
/// An arm over the temple's bed prints a frame's share of its demigod, if the furnace has the
/// metal: a tick each layer, a thunk as each bay's part is done. Whether it waits for metal.
pub fn print_demigod(g: &mut Game, c: usize, b: usize, dt: f32) -> bool {
    let kind = g.cities[c].kind;
    let (cost, time) = demigod_cost(kind);
    let need = cost * dt / time;
    let parts = g.cities[c].works.is_some(); // (what it's made of is there already)
    if !parts && !draw(g, c, For::Temple, need) {
        return true; // it waits, half made
    }
    let bd = &mut g.cities[c].buildings[b];
    let was = bd.making;
    bd.making = (bd.making + dt).min(time);
    let (now, at) = (bd.making, crate::print::bed(bd));
    let h = demigod_size(kind).0;
    let step = |t: f32, n: f32| (t / time * n).floor();
    if step(now, BAYS as f32) > step(was, BAYS as f32) && now < time {
        g.sfx(Sfx::Raise(0.7), Some(at + v3(0., now / time * h, 0.)));
    } else if step(now, 24.) > step(was, 24.) {
        g.sfx(Sfx::Print, Some(at + v3(0., now / time * h, 0.)));
    }
    false
}

pub fn step(g: &mut Game, dt: f32) {
    for c in 0..g.cities.len() {
        if g.cities[c].works.is_some() {
            crate::works::step(g, c, dt);
        } else {
            homes(g, c, dt);
        }
        temple(g, c, dt);
    }
}

/// Each home with a printed storey works on its next cultist while the city has room; done, if
/// the furnace has the metal, one comes out of its door and walks to the yard.
fn homes(g: &mut Game, c: usize, dt: f32) {
    let mut room = room(g, c).saturating_sub(people(g, c));
    for b in 0..g.cities[c].buildings.len() {
        let bd = &mut g.cities[c].buildings[b];
        if bd.kind != Kind::Home {
            continue;
        }
        if bd.printed < 1. || room == 0 {
            bd.making = 0.;
            continue;
        }
        bd.making = (bd.making + dt).min(CULTIST_T);
        if bd.making < CULTIST_T || !draw(g, c, For::Homes, CULTIST_METAL) {
            continue;
        }
        let bd = &mut g.cities[c].buildings[b];
        bd.making = 0.;
        let f = v3(bd.yaw.sin(), 0., bd.yaw.cos());
        let at = bd.pos - f * (crate::print::HOME_W * 0.6);
        let camp = g.cities[c].camp;
        crate::crowd::born(g, camp, at);
        room -= 1;
    }
}

/// The temple's demigod, printed by the surgeon (`print_demigod`) while the city has fewer than
/// `DEMIGODS` standing; done, it steps off the bed and walks out of the gate.
fn temple(g: &mut Game, c: usize, dt: f32) {
    let Some(b) = crate::print::temple(g, c) else {
        return;
    };
    if g.cities[c].works.is_some() && wants(g, c, b) {
        // (a factory city's bolts them together by itself: its surgeon's away on its track)
        print_demigod(g, c, b, dt);
    }
    if !wants(g, c, b) {
        g.cities[c].buildings[b].making = 0.;
        return;
    }
    let kind = g.cities[c].kind;
    let (_, time) = demigod_cost(kind);
    if g.cities[c].buildings[b].making < time {
        return;
    }
    g.cities[c].buildings[b].making = 0.;
    let (at, yaw) = door(g, c, b);
    let team = g.cities[c].team;
    let id = if g.cities[c].works.is_some() {
        crate::works::used(g, c);
        crate::works::fresh(g, kind, team, at, yaw)
    } else {
        crate::state::new_mech(g, kind, team, at.x, at.z, yaw)
    };
    let Some(id) = id else {
        return;
    };
    let r = g.mechs[id].radius();
    let out = v3(yaw.sin(), 0., yaw.cos()) * (r + 1.);
    let m = &mut g.mechs[id];
    (m.x, m.z) = (m.x + out.x, m.z + out.z);
    m.y = g.ter.height(m.x, m.z);
    crate::gait::init_feet(&g.ter, &mut g.mechs[id]);
    if g.cities[c].works.is_some() {
        // Straight on out past the end of the pipes, not back across the shops.
        let far = at + out.norm() * (crate::works::LAY + 20.);
        g.mechs[id].ai.wp = Some([far.x, far.z]);
    }
    g.cities[c].made.push(id);
    g.sfx(Sfx::Birth, Some(at));
    let near = 1. - ((at - g.eye).len() / 120.).min(1.);
    feel(g, Feel::Birth, None, near, 0., None, None);
    let camp = g.cities[c].camp;
    for bt in g.crowd.bots.iter_mut() {
        let to = at - bt.pos;
        if bt.camp == camp && bt.job == crate::crowd::Job::Idle && hypot2(to.x, to.z) < 60. {
            bt.heading = to.x.atan2(to.z);
            bt.cheer = 3.;
        }
    }
}
