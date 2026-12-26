//! The demo (docs/specs/23-demo.md): one guided match through the whole loop. It sets the place
//! out and says what's next; everything in it is play's own. What to say comes from where you
//! are (`tip`), so losing a demigod or hopping into the wrong body never leaves you stuck.
use crate::city;
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::mark::Thing;
use crate::math::*;
use crate::ore::{self, Size};
use crate::print::Kind;
use crate::raid::{self, STAND_R};

/// All starting values. The place: always the same.
pub const SEED: u32 = 7;
/// Your city this far ahead of you, the rival's this far past it (m).
pub const HOME_AT: f32 = 130.;
pub const RIVAL_AT: f32 = 330.;
/// Home: this near your furnace. The scout comes from this far off it.
pub const HOME_R: f32 = 62.;
const SCOUT_AT: f32 = 190.;
/// The ore is dug out once this much of it is bare, or the robots have had this many pieces.
const DUG: f32 = 0.4;
const MINED: u32 = 4;
/// The temple prints this far while you dig, and the rest once the ore is bare.
const PRINT_TO: f32 = 0.66;
/// The one you're waiting for comes this much quicker than play's (s more printed each second).
const HURRY: f32 = 1.;
/// Your furnace never holds less than this, and the rival's guards wake with you this near (m).
const METAL: f32 = 40.;
const WAKE_R: f32 = 210.;
/// Only a guard this near its furnace is worth going for; one that has run off isn't (m).
const GUARD_R: f32 = 80.;
/// How long the cheering lasts before it's over (s).
const END_T: f32 = 7.;
/// The two cities, in `Game::cities`.
pub const YOURS: usize = 0;
pub const RIVAL: usize = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Goal {
    Walk,
    Shoot,
    Dig,
    Big,
    Ember,
    Raid,
    Done,
}
impl Goal {
    pub const ALL: [Goal; 7] = [
        Goal::Walk,
        Goal::Shoot,
        Goal::Dig,
        Goal::Big,
        Goal::Ember,
        Goal::Raid,
        Goal::Done,
    ];
    /// How many there are to do.
    pub const N: usize = 6;
}
/// What to say now: its line is `names::tip_line`, its buttons the HUD's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tip {
    Walk,
    Shoot,
    GoUp,
    Digger,
    Dig,
    Watch,
    Big,
    Ember,
    March,
    Punch,
    Guards,
    Stamp,
    Light,
    StepIn,
    Wait,
    Done,
}
impl Tip {
    pub const ALL: [Tip; 16] = [
        Tip::Walk,
        Tip::Shoot,
        Tip::GoUp,
        Tip::Digger,
        Tip::Dig,
        Tip::Watch,
        Tip::Big,
        Tip::Ember,
        Tip::March,
        Tip::Punch,
        Tip::Guards,
        Tip::Stamp,
        Tip::Light,
        Tip::StepIn,
        Tip::Wait,
        Tip::Done,
    ];
}
#[derive(Clone, Debug)]
pub struct Tour {
    pub goal: Goal,
    /// The scout, and the demigod your temple made for you.
    pub scout: Option<MechId>,
    pub big: Option<MechId>,
    /// The chunk to dig out.
    pub chunk: usize,
    /// You were up at the surgeon last frame (its gaze is turned to what's wanted as you come up).
    was_up: bool,
}

/// The demo, from its start, on ground you can dig whatever the settings say.
pub fn start(g: &mut Game, flat: bool) {
    (g.grid_ground, g.grid_fine) = (true, true);
    crate::state::start_free_play(
        g,
        Biome::Dusk,
        TimeOfDay::Dusk,
        Weather::Clear,
        0,
        SEED,
        Ch::Kestrel,
        Diff::Easy,
        flat,
    );
    g.build = crate::print::Build::Auto;
    g.raid_next = f32::INFINITY;
    let here = v3(0., 0., HOME_AT);
    let far = here + v3(0., 0., RIVAL_AT);
    city::found(g, here, 0, Ch::Puncher);
    city::found(g, far, 1, Ch::Warden);
    let sad = g.cities[RIVAL].camp;
    g.crowd.camps[sad].mood.faith = 0.;
    // The ore, off to the city's side: one with its top showing, a small one by it, a big one
    // deeper.
    let at = here + v3(-96., 0., 10.);
    let mut lay = |dx: f32, dz: f32, deep: f32, size: Size, seed: u32| {
        let (x, z) = (at.x + dx, at.z + dz);
        ore::lay(g, v3(x, g.ter.undug(x, z) - deep, z), size, seed)
    };
    let chunk = lay(0., 0., 2.8, Size::Middling, 11);
    lay(7., 6., -0.4, Size::Small, 12);
    lay(-14., -8., 13., Size::Big, 13);
    // The digger, between the city and the ore, facing it.
    let d = crate::wreck::clear_spot(g, here + v3(-60., 0., 4.), crate::digger::R);
    let (y, to) = (g.ter.height(d.x, d.z) + crate::digger::R, at - d);
    let face = to.x.atan2(to.z);
    g.digger = Some(crate::digger::Digger::new(v3(d.x, y, d.z), face));
    // The rival's guards, before its furnace, asleep on their feet.
    // One slow enough to catch.
    for (k, ch) in [(-1., Ch::Warden), (1., Ch::Jackal)] {
        let p = crate::wreck::clear_spot(g, far + v3(14. * k, 0., -34.), 6.);
        if let Some(id) = crate::state::new_mech(g, ch, 1, p.x, p.z, PI) {
            g.mechs[id].ai.still = true;
            g.cities[RIVAL].made.push(id);
        }
    }
    g.tour = Some(Tour {
        goal: Goal::Walk,
        scout: None,
        big: None,
        chunk,
        was_up: false,
    });
}

/// One of yours that you could step into from your surgeon.
fn in_reach(g: &Game, id: MechId) -> bool {
    let (m, o) = (&g.mechs[id], g.cities[YOURS].pos);
    m.alive && m.team == 0 && hypot2(m.x - o.x, m.z - o.z) <= city::RANGE
}
/// Whether city `c`'s temple may make a demigod now: the rival's never, yours one for you when
/// it's time, and another whenever you have none to step into.
pub fn may_make(g: &Game, c: usize) -> bool {
    let Some(t) = &g.tour else { return true };
    if c != YOURS {
        return false;
    }
    let none = !(0..g.mechs.len()).any(|id| in_reach(g, id));
    let away = g.seat == Seat::Mech && g.p().alive;
    let first = t.big.is_none() && matches!(t.goal, Goal::Dig | Goal::Big);
    first || (none && !away)
}

/// The one to step into from your surgeon: the big one, else any in reach.
fn into(g: &Game) -> Option<MechId> {
    let big = g.tour.as_ref()?.big.filter(|&id| in_reach(g, id));
    big.or_else(|| (0..g.mechs.len()).find(|&id| in_reach(g, id)))
}
/// The thing the line is about, to glow (`mark.rs`).
pub fn thing(g: &Game) -> Option<Thing> {
    let t = g.tour.as_ref()?;
    Some(match tip(g)?.0 {
        // (from afar, the tallest thing in the city: its furnace may be behind a hill)
        Tip::Walk | Tip::GoUp => Thing::Surgeon(YOURS),
        Tip::March => Thing::Surgeon(RIVAL),
        Tip::Ember => Thing::Furnace(YOURS),
        Tip::Stamp | Tip::Light => Thing::Furnace(RIVAL),
        Tip::Shoot => Thing::Mech(t.scout?),
        Tip::Punch | Tip::Guards => Thing::Mech(guard(g)?),
        Tip::Digger => Thing::Digger,
        Tip::Dig => Thing::Chunk(t.chunk),
        Tip::Big => Thing::Mech(t.big?),
        Tip::StepIn => Thing::Mech(into(g)?),
        Tip::Watch | Tip::Wait => {
            let mut all = g.cities[YOURS].buildings.iter();
            Thing::Building(YOURS, all.position(|b| b.kind == Kind::Temple)?)
        }
        Tip::Done => return None,
    })
}
/// What to say now, and where it is.
pub fn tip(g: &Game) -> Option<(Tip, Option<V3>)> {
    let t = g.tour.as_ref()?;
    if t.goal == Goal::Done {
        return Some((Tip::Done, None));
    }
    let mech = |id: MechId| Some(g.mechs[id].pos());
    let digger = g.digger.as_ref().map(|d| d.pos);
    // The digger's part.
    if t.goal == Goal::Dig {
        return Some(match g.seat {
            Seat::Digger => (Tip::Dig, Some(g.chunks[t.chunk].pos)),
            Seat::Surgeon(_) => (Tip::Digger, digger),
            _ => (Tip::GoUp, None),
        });
    }
    // The rest is a demigod's: out of one, back into one.
    let big = t.big.filter(|&id| g.mechs[id].alive);
    if t.goal == Goal::Big {
        return Some(match (g.seat, big) {
            (Seat::Surgeon(_), Some(id)) => (Tip::Big, mech(id)),
            (Seat::Surgeon(_), None) => (Tip::Watch, None),
            _ => (Tip::GoUp, None),
        });
    }
    match g.seat {
        Seat::Digger => return Some((Tip::GoUp, None)),
        Seat::Surgeon(_) => {
            return Some(match into(g) {
                Some(id) => (Tip::StepIn, mech(id)),
                None => (Tip::Wait, None),
            });
        }
        _ => {}
    }
    if !g.p().alive {
        return Some((Tip::Wait, None));
    }
    let home = Some(g.cities[YOURS].pos);
    Some(match t.goal {
        Goal::Walk => (Tip::Walk, home),
        Goal::Shoot => (Tip::Shoot, t.scout.and_then(mech)),
        Goal::Ember => (Tip::Ember, home),
        _ if !g.p().ember => (Tip::Ember, home),
        _ => raid_tip(g),
    })
}
/// The nearest of the rival's still by its furnace.
fn guard(g: &Game) -> Option<MechId> {
    let (p, city) = (g.p(), &g.cities[RIVAL]);
    let off = |m: &Mech| hypot2(m.x - p.x, m.z - p.z);
    let by = |m: &Mech| hypot2(m.x - city.pos.x, m.z - city.pos.z) < GUARD_R;
    let there = |m: &Mech| m.alive && m.team == city.team && by(m);
    (0..g.mechs.len())
        .filter(|&id| there(&g.mechs[id]))
        .min_by(|&a, &b| off(&g.mechs[a]).total_cmp(&off(&g.mechs[b])))
}
/// With an ember aboard: there, the guards, the flame.
fn raid_tip(g: &Game) -> (Tip, Option<V3>) {
    let (p, city) = (g.p(), &g.cities[RIVAL]);
    let guard = guard(g).map(|id| &g.mechs[id]);
    let far = hypot2(p.x - city.pos.x, p.z - city.pos.z);
    match guard {
        _ if far > WAKE_R => (Tip::March, Some(city.pos)),
        Some(m) if p.key() == Ch::Puncher => (Tip::Punch, Some(m.pos())),
        Some(m) => (Tip::Guards, Some(m.pos())),
        None if city.flame.out() && far < STAND_R => (Tip::Light, Some(city.pos)),
        None => (Tip::Stamp, Some(city.pos)),
    }
}

/// On to the next goal: a chime and a thump.
fn next(g: &mut Game) {
    let Some(t) = g.tour.as_mut() else { return };
    t.goal = Goal::ALL[(t.goal as usize + 1).min(Goal::ALL.len() - 1)];
    g.sfx(Sfx::Bare, None);
    feel(g, Feel::Place, None, 1., 0., None, None);
}
pub fn step(g: &mut Game, dt: f32) {
    let Some(mut t) = g.tour.clone() else { return };
    if g.state != State::Play {
        return;
    }
    let home = g.cities[YOURS].pos;
    // Never short of metal for the next thing.
    let f = &mut g.cities[YOURS].furnace;
    f.metal = f.metal.max(METAL);
    // The one the temple made for you: it waits for you.
    if t.big.is_none() {
        t.big = g.cities[YOURS].made.last().copied();
        if let Some(id) = t.big {
            g.mechs[id].ai.still = true;
        }
    } else if t.big.is_some_and(|id| !g.mechs[id].alive)
        && g.cities[YOURS].made.last() != t.big.as_ref()
    {
        t.big = g.cities[YOURS].made.last().copied();
    }
    // Yours wait where you leave them until the raid.
    if t.goal < Goal::Ember {
        for id in 0..g.mechs.len() {
            let yours = id == g.player && g.seat == Seat::Mech;
            // (left in the middle of the fight, it fights)
            if g.mechs[id].team == 0 && !yours && t.goal != Goal::Shoot {
                g.mechs[id].ai.still = true;
            }
        }
    }
    match t.goal {
        Goal::Walk => {}
        Goal::Shoot if t.scout.is_none() => {
            let at = home + v3(SCOUT_AT * 0.8, 0., SCOUT_AT * 0.6);
            let face = (home.x - at.x).atan2(home.z - at.z);
            t.scout = crate::state::new_mech(g, Ch::Jackal, 1, at.x, at.z, face);
            if let Some(id) = t.scout {
                g.mechs[id].ai.aware = true;
            }
        }
        _ => {}
    }
    // The one the temple is on: hurried, its last third waiting for the ore.
    if may_make(g, YOURS) {
        let time = crate::factory::demigod_cost(Ch::Puncher).1;
        let waiting = t.goal == Goal::Dig && t.big.is_none();
        let most = if waiting { time * PRINT_TO } else { time };
        let mut all = g.cities[YOURS].buildings.iter_mut();
        if let Some(b) = all.find(|b| b.kind == Kind::Temple && b.making > 0.) {
            b.making = (b.making + HURRY * dt).min(most);
        }
    }
    // The guards wake as you come near on the raid, or hurt, whenever.
    let (p, o) = (g.p().pos(), g.cities[RIVAL].pos);
    let near = t.goal == Goal::Raid && !g.away() && hypot2(p.x - o.x, p.z - o.z) < WAKE_R;
    for id in g.cities[RIVAL].made.clone() {
        let m = &mut g.mechs[id];
        let hurt = m.hp.iter().zip(&m.max).any(|(a, b)| a < b);
        if m.ai.still && (near || hurt) {
            (m.ai.still, m.ai.aware) = (false, true);
        }
    }
    let done = match t.goal {
        Goal::Walk => g.seat == Seat::Mech && hypot2(p.x - home.x, p.z - home.z) < HOME_R,
        Goal::Shoot => t.scout.is_some_and(|id| !g.mechs[id].alive),
        Goal::Dig => {
            let c = &g.chunks[t.chunk];
            c.bare >= DUG || c.left + MINED <= c.size.ore()
        }
        Goal::Big => t.big == Some(g.player) && g.seat == Seat::Mech,
        Goal::Ember => g.p().ember,
        Goal::Raid => raid::all_yours(g),
        Goal::Done => false,
    };
    let (goal, up) = (t.goal, g.surgeon().is_some());
    let came_up = up && !t.was_up;
    t.was_up = up;
    g.tour = Some(t);
    if done {
        next(g);
        if goal == Goal::Big {
            // The one you left thinks for itself again, and your ember calls it.
            for m in g.mechs.iter_mut().filter(|m| m.team == 0) {
                m.ai.still = false;
            }
        }
        if goal == Goal::Raid {
            (g.won, g.state, g.end_t) = (true, State::Over, END_T);
        }
    }
    // Up at the surgeon, it looks to what's wanted: as you come up, and when that changes.
    if came_up || (done && up) {
        let at = tip(g)
            .and_then(|(_, at)| at)
            .unwrap_or_else(|| crate::print::temple_pos(g, YOURS));
        if let Some(c) = g.surgeon() {
            let s = &mut g.cities[c].surgeon;
            let to = v3(at.x - s.base.x, 0., at.z - s.base.z);
            let l = to.len().max(1e-3);
            s.gaze = s.base + to * (l.min(city::REACH - 2.) / l);
            (s.gv, s.look) = (V3::ZERO, to.x.atan2(to.z));
        }
    }
}
/// Straight to goal `k`, everything before it done; past the last, their city just taken (the
/// tools and the tests).
pub fn jump(g: &mut Game, k: usize) {
    let goal = Goal::ALL[k.min(Goal::N - 1)];
    let stand = |g: &mut Game, id: MechId, at: V3, yaw: f32| {
        let at = crate::wreck::clear_spot(g, at, g.mechs[id].radius());
        let y = g.ter.height(at.x, at.z);
        let m = &mut g.mechs[id];
        (m.x, m.y, m.z, m.yaw, m.speed) = (at.x, y, at.z, yaw, 0.);
        crate::gait::init_feet(&g.ter, &mut g.mechs[id]);
    };
    let (home, far) = (g.cities[YOURS].pos, g.cities[RIVAL].pos);
    let you = g.player;
    if goal > Goal::Walk {
        stand(g, you, home + v3(30., 0., -HOME_R), 0.);
    }
    if goal > Goal::Dig {
        let at = g.chunks[g.tour.as_ref().map_or(0, |t| t.chunk)].pos;
        crate::dig::crater(g, at + v3(0., 3., 0.), 7.);
        if goal == Goal::Big {
            g.seat = Seat::Surgeon(YOURS);
        }
    }
    if goal > Goal::Big {
        if let Some(id) = crate::state::new_mech(g, Ch::Puncher, 0, 0., 0., 0.) {
            g.cities[YOURS].made.push(id);
            let at = if goal == Goal::Raid {
                far + v3(0., 0., -WAKE_R - 10.)
            } else {
                home + v3(0., 0., 34.)
            };
            stand(g, id, at, 0.);
            stand(g, you, at + v3(20., 0., -14.), 0.);
            g.player = id;
            g.mechs[id].ember = goal == Goal::Raid;
        }
    }
    let made = g.cities[YOURS].made.last().copied();
    if let Some(t) = g.tour.as_mut() {
        (t.goal, t.big) = (goal, made);
    }
    if k >= Goal::N {
        raid::capture(g, RIVAL, 0);
    }
}
