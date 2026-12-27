//! Raids and embers (docs/specs/21-raids.md): a city is whoever's flame burns in its furnace. A
//! raider standing by it with none of its defenders near stamps the flame out; an ember, taken at
//! its own furnace and carried on its back, lit there before the flame comes back, takes the city
//! for good. The rival sends raids by itself, and either side's free demigods come running to a
//! city with a foe at it. Where the demigods with orders walk is `ai.rs` (`goal`).
use crate::city::FURNACE_H;
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::mood::Heart;

/// All starting values (balance is the owner's). By a furnace: this near its middle (m).
pub const STAND_R: f32 = 22.;
/// A defender on its feet this near the furnace keeps the flame safe.
pub const DEFEND_R: f32 = 60.;
/// A raider stamps this often (s), each stamp taking this much of the flame, or this from a city
/// that's afraid.
pub const STAMP_T: f32 = 2.;
pub const STAMP: f32 = 0.1;
pub const STAMP_AFRAID: f32 = 0.15;
/// A devoted city's (docs/specs/22-moods-that-last.md); and how far up an apathetic one's burns.
pub const STAMP_DEVOTED: f32 = 0.05;
pub const LOW: f32 = 0.6;
/// Left alone the flame climbs back over this long; gone out, its robots light it again after this
/// long with no raider by it, at this much.
pub const RECOVER_T: f32 = 40.;
pub const RELIGHT_T: f32 = 60.;
pub const RELIT: f32 = 0.2;
/// An ember: standing still by your own furnace this long, for this much metal, its flame at least
/// this high; and how long lighting it takes. A city just taken starts with this much flame.
pub const EMBER_T: f32 = 2.;
pub const EMBER_METAL: f32 = 10.;
pub const EMBER_FLAME: f32 = 0.5;
pub const LIGHT_T: f32 = 3.;
pub const TAKEN: f32 = 0.35;
/// The rival's raids: the first after this long, then this often (s), of at least and at most so
/// many of its demigods, each this well mended (and half of it left) and this near home; one this
/// hurt goes home to mend.
pub const FIRST: f32 = 240.;
pub const EVERY: f32 = 300.;
pub const LEAST: usize = 2;
pub const MOST: usize = 3;
pub const FIT: f32 = 0.7;
const HALF: f32 = 0.5;
pub const HURT: f32 = 0.35;
pub const MUSTER_R: f32 = 150.;
/// Waiting for the ember no longer than this, and a raid is given up after this (s).
const FETCH_T: f32 = 40.;
const GIVE_UP: f32 = 300.;
/// Raiders this near one of your cities set off the alarm.
pub const ALARM_R: f32 = 220.;
/// Defenders come, at most so many from this far, to a foe this near the city.
pub const ANSWER_R: f32 = 150.;
const ANSWER_FROM: f32 = 500.;
/// With no orders, one that has chased a foe this far from its nearest city goes home.
const STRAY: f32 = 260.;
/// How long after it last saw its foe one gives it up (s).
const FORGET: f32 = 25.;
/// Your ember calls your demigods this near, and they keep this near you.
pub const CALL_R: f32 = 100.;
const HEEL: f32 = 28.;
/// Who's told to do what is looked at this often (s).
const LOOK: f32 = 0.5;

/// A city's flame.
#[derive(Clone, Copy, Debug)]
pub struct Flame {
    /// 1 full, 0 out.
    pub heat: f32,
    /// Out: how long with no raider by it (s). Alight: how far into the next stamp.
    pub t: f32,
    /// How far into lighting an ember in it (s).
    pub light: f32,
    /// This frame: a raider by it, and a defender keeping it safe.
    pub raider: Option<MechId>,
    pub held: bool,
    /// The alarm has gone for the raiders now near it.
    pub alarm: bool,
}
impl Default for Flame {
    fn default() -> Flame {
        Flame {
            heat: 1.,
            t: 0.,
            light: 0.,
            raider: None,
            held: false,
            alarm: false,
        }
    }
}
impl Flame {
    pub fn out(&self) -> bool {
        self.heat <= 0.
    }
}
/// What a demigod that thinks for itself has been told to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Stand by its own furnace till it has an ember.
    Fetch(usize),
    /// Go to that city and put its flame out.
    Raid(usize),
    /// Go home to that city.
    Home(usize),
    /// Go to that city, there's a foe at it.
    Defend(usize),
    /// Keep by you.
    Follow,
    /// March off from that city, over the hills (a factory city's: `works.rs`).
    March(usize),
    /// Break that city's pipes, track and shops (a factory city's raiders: `track.rs`).
    Wreck(usize),
}
/// A raid under way.
#[derive(Clone, Debug)]
pub struct Raid {
    pub team: u8,
    pub from: usize,
    pub to: usize,
    pub who: Vec<MechId>,
    pub t: f32,
    pub off: bool,
}

fn away_from(g: &Game, id: MechId, c: usize) -> f32 {
    let (m, o) = (&g.mechs[id], g.cities[c].pos);
    hypot2(m.x - o.x, m.z - o.z)
}
/// On its feet and able to fight.
fn up(g: &Game, id: MechId) -> bool {
    let m = &g.mechs[id];
    g.targetable(id) && m.down.is_none() && !m.shutdown
}
/// How whole demigod `id` is, over all its parts (0 to 1).
pub fn whole(g: &Game, id: MechId) -> f32 {
    let m = &g.mechs[id];
    m.hp.iter().sum::<f32>() / m.max.iter().sum::<f32>().max(1.)
}
/// How well demigod `id` has mended: as `whole`, of the parts it still has (one that's lost never
/// comes back).
pub fn mended(g: &Game, id: MechId) -> f32 {
    let m = &g.mechs[id];
    let left = (0..m.hp.len()).filter(|&k| m.hp[k] > 0.);
    let (hp, max) = left.fold((0., 0.), |(h, x), k| (h + m.hp[k], x + m.max[k]));
    hp / f32::max(max, 1.)
}
/// Whether it thinks for itself and has nothing else on.
fn free(g: &Game, id: MechId) -> bool {
    let m = &g.mechs[id];
    let yours = id == g.player && !g.away();
    m.alive && !yours && !m.ai.still && m.ai.order.is_none()
}
fn near(g: &Game, at: V3, r: f32) -> f32 {
    1. - ((at - crate::digger::here(g)).len() / r).min(1.)
}

/// Where demigod `id`'s orders take it, and how near is there.
pub fn goal(g: &Game, id: MechId) -> Option<(V3, f32)> {
    Some(match g.mechs[id].ai.order? {
        Order::Fetch(c) | Order::Raid(c) => (g.cities[c].pos, STAND_R - 5.),
        Order::Home(c) | Order::Defend(c) => (g.cities[c].pos, STAND_R + 14.),
        Order::Follow => (crate::digger::here(g), HEEL),
        Order::Wreck(c) => (crate::track::raider_to(g, c, id), 0.),
        Order::March(c) => {
            let (o, p) = (g.cities[c].pos, g.mechs[id].pos());
            let out = v3(p.x - o.x, 0., p.z - o.z).norm();
            (o + out * 1000., 0.)
        }
    })
}
/// Whether demigod `id` could take an ember where it stands: by its own furnace, with none yet,
/// the flame high enough and the metal there.
pub fn ember_here(g: &Game, id: MechId) -> Option<usize> {
    let m = &g.mechs[id];
    if !m.alive || m.ember || m.air {
        return None;
    }
    (0..g.cities.len()).find(|&c| {
        let f = &g.cities[c];
        let ready = f.flame.heat >= EMBER_FLAME && f.furnace.metal >= EMBER_METAL;
        f.team == m.team && ready && away_from(g, id, c) < STAND_R
    })
}
/// The furnace you're working at in your demigod, and how far along it is (0 to 1): taking an
/// ember, stamping a flame out, lighting yours.
pub fn progress(g: &Game) -> Option<(usize, f32)> {
    let (m, id) = (g.p(), g.player);
    if g.away() || !m.alive {
        return None;
    }
    let mine = |r: MechId| g.mechs[r].team == m.team;
    let raided = (0..g.cities.len()).find(|&c| {
        let f = &g.cities[c].flame;
        f.raider.is_some_and(mine) && !f.held && away_from(g, id, c) < STAND_R
    });
    let Some(c) = raided else {
        let c = ember_here(g, id).filter(|_| m.ember_t > 0.)?;
        return Some((c, (m.ember_t / EMBER_T).min(1.)));
    };
    let f = &g.cities[c].flame;
    if f.out() {
        return (f.light > 0.).then_some((c, (f.light / LIGHT_T).min(1.)));
    }
    let top = match crate::mood::heart(g, c) {
        Heart::Apathetic => LOW,
        _ => 1.,
    };
    Some((c, (1. - f.heat / top).clamp(0., 1.)))
}
/// Whether every furnace burns your flame.
pub fn all_yours(g: &Game) -> bool {
    let team = g.p().team;
    !g.cities.is_empty() && g.cities.iter().all(|c| c.team == team)
}

pub fn step(g: &mut Game, dt: f32) {
    if g.stress || g.cities.iter().any(|c| c.works.is_some()) {
        return; // kept at its worst: its city never goes cold; or a test with no war in it
    }
    embers(g, dt);
    for c in 0..g.cities.len() {
        flame(g, c, dt);
    }
    g.raid_look -= dt;
    if g.raid_look <= 0. {
        g.raid_look = LOOK;
        raids(g);
        orders(g);
        alarms(g);
    }
    lost(g);
}

/// Embers taken, and gone out with whoever carried them.
fn embers(g: &mut Game, dt: f32) {
    for id in 0..g.mechs.len() {
        let yours = id == g.player && !g.away();
        if g.mechs[id].ember && !g.mechs[id].alive {
            g.mechs[id].ember = false;
            let at = g.mechs[id].pos();
            g.sfx(Sfx::FlameOut(0.3), Some(at));
            if g.mechs[id].team == g.p().team {
                g.say(names::EMBER_OUT, true, 0.);
            }
            continue;
        }
        let fetching = matches!(g.mechs[id].ai.order, Some(Order::Fetch(_)));
        let still = g.mechs[id].speed.abs() < 1.;
        let c = ember_here(g, id).filter(|_| still && (yours || fetching));
        let Some(c) = c else {
            g.mechs[id].ember_t = 0.;
            continue;
        };
        g.mechs[id].ember_t += dt;
        if g.mechs[id].ember_t < EMBER_T {
            continue;
        }
        g.cities[c].furnace.metal -= EMBER_METAL;
        let m = &mut g.mechs[id];
        (m.ember, m.ember_t) = (true, 0.);
        let at = m.pos();
        g.sfx(Sfx::Ember, Some(at));
        feel(g, Feel::Ember, Some(id), 1., 0., None, None);
        if yours {
            g.say(names::EMBER_TAKEN, true, 0.);
            // It calls yours that are near.
            for o in 0..g.mechs.len() {
                let (a, b) = (&g.mechs[o], &g.mechs[id]);
                if o != id
                    && a.team == b.team
                    && free(g, o)
                    && hypot2(a.x - b.x, a.z - b.z) < CALL_R
                {
                    g.mechs[o].ai.order = Some(Order::Follow);
                }
            }
        }
    }
}

/// City `c`'s flame: stamped down by a raider, climbing back, out and lit again.
fn flame(g: &mut Game, c: usize, dt: f32) {
    let team = g.cities[c].team;
    let by = |id: &MechId| up(g, *id) && g.mechs[*id].team != team && !g.mechs[*id].air;
    let raiders = (0..g.mechs.len())
        .filter(by)
        .filter(|&id| away_from(g, id, c) < STAND_R);
    // (one with an ember before one without)
    let raider = raiders.max_by_key(|&id| (g.mechs[id].ember, usize::MAX - id));
    let held = raider.is_some()
        && (0..g.mechs.len())
            .any(|id| g.mechs[id].team == team && up(g, id) && away_from(g, id, c) < DEFEND_R);
    let mood = g.crowd.camps[g.cities[c].camp].mood;
    let (cost, top) = match mood.heart {
        _ if mood.afraid => (STAMP_AFRAID, 1.),
        Heart::Devoted => (STAMP_DEVOTED, 1.),
        Heart::Apathetic => (STAMP, LOW),
        Heart::AtEase => (STAMP, 1.),
    };
    let mouth = g.cities[c].pos + v3(0., FURNACE_H, 0.);
    let ember = raider.is_some_and(|id| g.mechs[id].ember);
    let f = &mut g.cities[c].flame;
    (f.raider, f.held) = (raider, held);
    let working = raider.is_some() && !held;
    if !(working && ember && f.out()) {
        f.light = 0.;
    }
    if f.out() {
        if working && ember {
            f.light += dt;
            if f.light >= LIGHT_T {
                let id = raider.unwrap();
                g.mechs[id].ember = false;
                capture(g, c, g.mechs[id].team);
                return;
            }
        } else if raider.is_none() {
            f.t += dt;
            if f.t >= RELIGHT_T {
                (f.heat, f.t) = (RELIT, 0.);
                g.sfx(Sfx::Lit(0.4), Some(mouth));
                if team == g.p().team {
                    g.say(names::FLAME_BACK, true, 0.);
                }
            }
        }
    } else if !working {
        f.t = 0.;
        if raider.is_none() {
            let by = dt / RECOVER_T;
            f.heat += (top - f.heat).clamp(-by, by);
        }
    } else {
        f.t += dt;
        if f.t >= STAMP_T {
            f.t = 0.;
            f.heat = (f.heat - cost).max(0.);
            if f.heat < 0.01 {
                f.heat = 0.;
            }
            stamp(g, c, raider.unwrap());
        }
    }
    if g.cities[c].flame.out() {
        smoke(g, mouth, dt);
    }
}
/// A raider's stamp by city `c`'s furnace: sparks out of the mouth; the last one, and it's out.
fn stamp(g: &mut Game, c: usize, id: MechId) {
    let mouth = g.cities[c].pos + v3(0., FURNACE_H + 1., 0.);
    let out = g.cities[c].flame.out();
    let at = g.mechs[id].pos();
    feel(g, Feel::Douse, Some(id), 1., 0., None, Some(at));
    g.sfx(Sfx::Douse, Some(at));
    if (mouth - g.eye).len() < 400. {
        for _ in 0..if out { 40 } else { 14 } {
            let r = &mut g.rng;
            let v = v3(r.range(-6., 6.), r.range(6., 16.), r.range(-6., 6.));
            let (life, size) = (r.range(0.5, 1.1), r.range(0.3, 0.8));
            let col = [1., r.range(0.45, 0.85), 0.15];
            crate::effects::particle(g, mouth, v, life, size, col, PKind::Fire, 14.);
        }
    }
    if out {
        let k = near(g, mouth, 300.);
        feel(g, Feel::FlameOut, None, k, 0., None, None);
        g.sfx(Sfx::FlameOut(1.), Some(mouth));
        g.say(names::FLAME_OUT, true, 0.);
    }
}
/// Thick smoke out of a cold furnace.
fn smoke(g: &mut Game, mouth: V3, dt: f32) {
    if (mouth - g.eye).len() < 500. && g.rng.chance(7. * dt) {
        let r = &mut g.rng;
        let at = mouth + v3(r.range(-3., 3.), 1., r.range(-3., 3.));
        let v = v3(r.range(-0.6, 0.6), r.range(4., 7.), r.range(-0.6, 0.6));
        let (life, size) = (r.range(4., 6.), r.range(1.6, 2.8));
        crate::effects::particle(g, at, v, life, size, [0.13, 0.11, 0.11], PKind::Smoke, 0.);
    }
}
/// City `c` is `team`'s now: its flame, its homes, its robots (afraid) and its metal. Its demigods
/// aren't.
pub fn capture(g: &mut Game, c: usize, team: u8) {
    let (camp, was) = (g.cities[c].camp, g.cities[c].team);
    let mine = g.p().team;
    if was == mine {
        g.last_felt = Some(crate::deeds::feeling_of(g, c));
    }
    let city = &mut g.cities[c];
    city.team = team;
    city.made.clear();
    city.surgeon.build = false;
    city.surgeon.wheel = false;
    city.flame = Flame {
        heat: TAKEN,
        ..Default::default()
    };
    (city.furnace.flare, city.furnace.flare_k) = (1., 1.);
    let mouth = city.pos + v3(0., FURNACE_H, 0.);
    g.crowd.camps[camp].team = team;
    for b in g.crowd.bots.iter_mut().filter(|b| b.camp == camp) {
        b.team = team;
    }
    let many = crate::mood::limit(g, camp);
    let m = &mut g.crowd.camps[camp].mood;
    (m.afraid, m.count, m.joy) = (true, many + 1., 0.);
    m.faith = crate::mood::FRIGHT;
    // Whoever had orders about it thinks again.
    for m in g.mechs.iter_mut() {
        use Order::*;
        if matches!(m.ai.order, Some(Fetch(k) | Raid(k) | Home(k) | Defend(k)) if k == c)
            || (m.team == team && m.ai.order == Some(Follow))
        {
            m.ai.order = None;
        }
    }
    g.raids.retain(|r| r.to != c && r.from != c);
    let k = near(g, mouth, 400.);
    feel(g, Feel::Lit, None, k, 0., None, None);
    g.sfx(Sfx::Lit(1.), Some(mouth));
    if team == mine {
        g.say(names::CITY_TAKEN, true, 0.);
        if all_yours(g) {
            g.say(names::ALL_YOURS, true, 1800.);
            for c in 0..g.cities.len() {
                let camp = g.cities[c].camp;
                crate::mood::rejoice(g, camp);
            }
        }
    } else if was == mine {
        g.say(names::CITY_LOST, true, 0.);
        // Up at its surgeon: over to another of yours, or back into your demigod.
        if g.seat == Seat::Surgeon(c) {
            let at = g.cities[c].pos;
            g.seat = match crate::city::nearest(g, mine, at) {
                Some(n) => Seat::Surgeon(n),
                None => Seat::Mech,
            };
        }
    }
}
/// Your last flame gone and no ember of yours left: it's over.
fn lost(g: &mut Game) {
    let team = g.p().team;
    let hope = g.cities.iter().any(|c| c.team == team)
        || g.mechs.iter().any(|m| m.alive && m.ember && m.team == team);
    if hope || g.state != State::Play {
        return;
    }
    (g.won, g.state, g.end_t) = (false, State::Over, 3.2);
    g.say(names::ALL_LOST, true, 1200.);
}

/// The rival's raids: sent when it's time and there are enough fit, and brought home.
fn raids(g: &mut Game) {
    let mine = g.p().team;
    if g.time >= g.raid_next {
        let mut sent = false;
        for from in 0..g.cities.len() {
            let team = g.cities[from].team;
            if team == mine || g.cities[from].flame.out() || g.raids.iter().any(|r| r.team == team)
            {
                continue;
            }
            let mut who: Vec<MechId> = (0..g.mechs.len())
                .filter(|&id| g.mechs[id].team == team && free(g, id) && up(g, id))
                .filter(|&id| !g.mechs[id].ai.seen)
                .filter(|&id| mended(g, id) >= FIT && whole(g, id) >= HALF)
                .filter(|&id| away_from(g, id, from) < MUSTER_R)
                .collect();
            let o = g.cities[from].pos;
            let to = (0..g.cities.len())
                .filter(|&c| g.cities[c].team != team)
                .min_by(|&a, &b| {
                    let d = |c: usize| (g.cities[c].pos - o).len();
                    d(a).total_cmp(&d(b))
                });
            let (Some(to), true) = (to, who.len() >= LEAST) else {
                continue;
            };
            who.sort_by(|&a, &b| away_from(g, a, from).total_cmp(&away_from(g, b, from)));
            who.truncate(MOST);
            let metal = g.cities[from].furnace.metal >= EMBER_METAL;
            for (k, &id) in who.iter().enumerate() {
                let fetch = k == 0 && metal;
                g.mechs[id].ai.order = Some(if fetch {
                    Order::Fetch(from)
                } else {
                    Order::Home(from)
                });
            }
            g.raids.push(Raid {
                team,
                from,
                to,
                who,
                t: 0.,
                off: false,
            });
            sent = true;
        }
        g.raid_next = g.time + if sent { EVERY } else { 10. };
    }
    for k in (0..g.raids.len()).rev() {
        g.raids[k].t += LOOK;
        let mut r = g.raids[k].clone();
        r.who.retain(|&id| g.mechs[id].alive);
        // The hurt go home, by themselves.
        r.who.retain(|&id| {
            let well = whole(g, id) >= HURT;
            if !well {
                g.mechs[id].ai.order = Some(Order::Home(r.from));
            }
            well
        });
        let ember = r.who.iter().any(|&id| g.mechs[id].ember);
        if !r.off && (ember || r.t > FETCH_T || g.cities[r.from].furnace.metal < EMBER_METAL) {
            (r.off, r.t) = (true, 0.);
            for &id in &r.who {
                g.mechs[id].ai.order = Some(Order::Raid(r.to));
            }
        }
        let done = g.cities[r.to].flame.out() && !ember;
        if r.off && (done || r.t > GIVE_UP) {
            for &id in &r.who {
                g.mechs[id].ai.order = Some(Order::Home(r.from));
            }
            r.who.clear();
        }
        if r.who.is_empty() {
            g.raids.remove(k);
        } else {
            g.raids[k] = r;
        }
    }
}

/// Free demigods sent to a city of theirs with a foe at it, and orders that are done let go.
fn orders(g: &mut Game) {
    let foe_at = |g: &Game, c: usize, r: f32| {
        let team = g.cities[c].team;
        (0..g.mechs.len())
            .any(|id| g.targetable(id) && g.mechs[id].team != team && away_from(g, id, c) < r)
    };
    let raiding = |g: &Game, id: MechId| g.raids.iter().any(|r| r.who.contains(&id));
    let leading = matches!(g.seat, Seat::Mech) && g.p().alive && g.p().ember;
    for id in 0..g.mechs.len() {
        let done = match g.mechs[id].ai.order {
            None => continue,
            Some(Order::Defend(c)) => !foe_at(g, c, ANSWER_R + 20.),
            Some(Order::Home(c)) => {
                let there = away_from(g, id, c) < STAND_R + 30.;
                !raiding(g, id) && there && mended(g, id) >= FIT
            }
            Some(Order::Follow) => !leading,
            Some(Order::Fetch(_) | Order::Raid(_)) => !raiding(g, id),
            Some(Order::March(_) | Order::Wreck(_)) => false,
        };
        if done {
            g.mechs[id].ai.order = None;
        }
    }
    for id in 0..g.mechs.len() {
        // A foe long out of sight is let go of.
        let (time, a) = (g.time, &mut g.mechs[id].ai);
        if a.target.is_some() && !a.seen && time - a.last_seen > FORGET {
            (a.target, a.belief, a.aware, a.wp) = (None, None, false, None);
            a.state = AiState::Fight;
        }
        let (team, at) = (g.mechs[id].team, g.mechs[id].pos());
        let home = crate::city::nearest(g, team, at).filter(|_| free(g, id));
        if let Some(c) = home.filter(|&c| away_from(g, id, c) > STRAY) {
            g.mechs[id].ai.order = Some(Order::Home(c));
        }
    }
    for c in 0..g.cities.len() {
        if !foe_at(g, c, ANSWER_R) {
            continue;
        }
        let team = g.cities[c].team;
        let going = |m: &Mech| m.alive && m.ai.order == Some(Order::Defend(c));
        let n = g.mechs.iter().filter(|m| going(m)).count();
        let mut who: Vec<MechId> = (0..g.mechs.len())
            .filter(|&id| g.mechs[id].team == team && free(g, id))
            .filter(|&id| away_from(g, id, c) < ANSWER_FROM && whole(g, id) >= HURT)
            .collect();
        who.sort_by(|&a, &b| away_from(g, a, c).total_cmp(&away_from(g, b, c)));
        for id in who.into_iter().take(MOST.saturating_sub(n)) {
            g.mechs[id].ai.order = Some(Order::Defend(c));
        }
    }
}
/// The alarm, once for each time raiders come near a city of yours.
fn alarms(g: &mut Game) {
    let mine = g.p().team;
    for c in 0..g.cities.len() {
        let raider = |r: &Raid| {
            let near = |&id: &MechId| away_from(g, id, c) < ALARM_R;
            r.off && r.to == c && r.who.iter().any(near)
        };
        let on = g.cities[c].team == mine && g.raids.iter().any(raider);
        if on && !g.cities[c].flame.alarm {
            g.sfx(Sfx::Alarm, None);
            g.say(names::RAID, true, 0.);
        }
        g.cities[c].flame.alarm = on;
    }
}
