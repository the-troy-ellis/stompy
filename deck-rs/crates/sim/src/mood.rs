//! How the tiny robots answer you (docs/specs/20-the-crowd-answers.md). The owner, 2026-12-21, of
//! stepping on your own: "It depends on how frequently it happens. Too often and it shifts to
//! fear".
//!
//! Only the body you're in counts: a demigod of yours without you is a machine, to step out of the
//! way of. At ease, those with nothing to do turn and cheer you, keep off your line, and a few
//! kneel in it. Each one of them you flatten is an honour, till there have been too many: then the
//! camp is afraid. It scatters from you, works flat out while you loom, and slumps when it's over.
//! Everyone runs from the other side's demigods.
//!
//! This sets what each robot is doing about it (`Act`, `Bot::pace`); `crowd.rs` moves them.
use crate::crowd::{Bot, Job, FLAT_T};
use crate::data::Feel;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;

/// They see you this near, and keep this far off the line you're on. Starting values, all.
pub const SEE: f32 = 50.;
pub const OFF_LINE: f32 = 10.;
/// One in this many of those cheering kneels, this many at most.
pub const KNEEL_IN: usize = 8;
pub const KNEEL_MOST: usize = 4;
/// Your doing is seen this far: a foe brought down cheers every camp of yours in it.
pub const WIN_R: f32 = 150.;
/// One flattened is forgotten every so often (s). Past one in `TOO_MANY` of the camp, and never
/// under `LEAST`, it's afraid; it calms under half of that.
pub const FORGET: f32 = 30.;
pub const TOO_MANY: f32 = 8.;
pub const LEAST: f32 = 2.;
/// Afraid: they run from you inside the first, and work faster inside the second.
pub const SCATTER: f32 = 30.;
pub const LOOM: f32 = 60.;
pub const RUN: f32 = 4.5;
pub const HARD: f32 = 1.5;
/// Then they slump, this much slower, for this long.
pub const SLUMP: f32 = 0.75;
pub const SLUMP_T: f32 = 60.;
/// The other side's demigods are run from inside this, and a little further once running.
pub const FOE_R: f32 = 60.;
const FOE_ON: f32 = 8.;
/// Out of its reach, they crouch this long before going on.
const WARY: f32 = 2.;
/// Still for a beat after one's flattened; then the cheer, this long.
pub const BEAT: f32 = 0.3;
const HONOUR_T: f32 = 2.;
/// How fast they step aside.
const ASIDE: f32 = 4.;
/// Each robot thinks about it once in this many frames, a share of them each.
const EVERY: usize = 6;
/// One of your demigods with nobody in it is stepped out of the way of from here.
const MACHINE_R: f32 = 5.;
/// And one on the move from this many seconds off, if they're this near its line (m).
const MACHINE_T: f32 = 1.6;
const MACHINE_LINE: f32 = 5.;
/// How long one that trips stays down (s), and one in how many thinks one does, running.
const TRIP_T: f32 = 0.8;
const TRIP_IN: u32 = 70;

/// What lasts (docs/specs/22-moods-that-last.md): a city's devotion, 0 to 1, and where it turns.
pub const START: f32 = 0.5;
pub const DEVOTED: f32 = 0.75;
pub const STILL_DEVOTED: f32 = 0.65;
pub const APATHY: f32 = 0.25;
pub const OVER_APATHY: f32 = 0.35;
/// Company: this near its yard, none to full in this long (half as fast in a body that isn't its
/// own kind of demigod), and no further than this by itself.
pub const COMPANY_R: f32 = 90.;
pub const COMPANY_T: f32 = 240.;
pub const COMPANY: f32 = 0.65;
/// Left alone, full to none in this long; afraid, in this.
pub const ALONE_T: f32 = 1200.;
pub const DREAD_T: f32 = 150.;
/// Deeds: a foe brought down, a chunk bared by your digger, one honoured. And turning afraid.
pub const DEED_FOE: f32 = 0.15;
pub const DEED_ORE: f32 = 0.08;
pub const DEED_HONOUR: f32 = 0.04;
pub const FRIGHT: f32 = 0.15;
/// How fast they work.
pub const DEVOTED_PACE: f32 = 1.15;
pub const APATHY_PACE: f32 = 0.7;
/// Devoted, they see you from here, twice as many kneel, and a raider has to be this much nearer
/// before they run.
pub const DEVOTED_SEE: f32 = 80.;
const BRAVE: f32 = 0.5;
/// One idle robot in this many of a devoted city's bows to the furnace.
const PRAY_IN: usize = 5;
/// Apathetic, they shuffle aside only when you're this near.
const LAST: f32 = 7.;

/// What a city feels about its god when it isn't afraid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heart {
    Devoted,
    #[default]
    AtEase,
    Apathetic,
}

/// A camp's mood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    /// Its devotion, and what that makes it.
    pub faith: f32,
    pub heart: Heart,
    /// Its own flattened by you lately: one each, fading one every `FORGET`.
    pub count: f32,
    pub afraid: bool,
    /// Slumped after a fright (seconds left).
    pub slump: f32,
    /// Everyone still (seconds left), and whether a cheer follows it.
    pub beat: f32,
    pub honour: bool,
    /// Cheering as one: an honour, a foe brought down (seconds left).
    pub joy: f32,
}
impl Default for Mood {
    fn default() -> Mood {
        Mood {
            faith: START,
            heart: Heart::AtEase,
            count: 0.,
            afraid: false,
            slump: 0.,
            beat: 0.,
            honour: false,
            joy: 0.,
        }
    }
}
/// What a robot is doing about what's near it, instead of its job.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Act {
    /// Nothing: its job.
    #[default]
    Calm,
    /// Down on its knees in your path.
    Kneel,
    /// Walking there, out of the way or back again.
    Go(V3),
    /// Running this way.
    Run(V3),
    /// Running there, to hide.
    Hide(V3),
    /// Crouched, till it's over.
    Cower,
    /// Tripped, running (seconds left).
    Trip(f32),
    /// Nothing to do in a devoted city: bowing to the furnace.
    Pray,
    /// Nothing to do in an apathetic one: sat there.
    Sit,
}
impl Act {
    /// With nothing on its mind that keeps it from being given work.
    pub fn free(self) -> bool {
        matches!(self, Act::Calm | Act::Pray | Act::Sit)
    }
    /// Running from something.
    pub fn fleeing(self) -> bool {
        matches!(self, Act::Run(_) | Act::Hide(_) | Act::Trip(_))
    }
}

/// The body you're in: where, which way and how fast it's going, how wide.
#[derive(Clone, Copy, Debug)]
pub struct You {
    pub pos: V3,
    pub vel: V3,
    pub team: u8,
}
pub fn you(g: &Game) -> Option<You> {
    let p = g.p();
    match (g.seat, &g.digger) {
        (Seat::Mech, _) if p.alive && !p.gone => {
            let way = p.yaw + p.walk;
            Some(You {
                pos: p.pos(),
                vel: v3(way.sin(), 0., way.cos()) * p.speed,
                team: p.team,
            })
        }
        (Seat::Digger, Some(d)) => Some(You {
            pos: d.pos,
            vel: d.vel,
            team: p.team,
        }),
        _ => None,
    }
}
fn flat(v: V3) -> f32 {
    hypot2(v.x, v.z)
}

/// Bot `bt` flattened. (`crowd.rs` counts it.)
pub fn flatten(bt: &mut Bot) {
    (bt.job, bt.t, bt.carry) = (Job::Flat, FLAT_T, false);
    (bt.act, bt.cheer, bt.lift, bt.haul) = (Act::Calm, 0., 0., None);
    bt.route.clear();
}
/// `n` of camp `c`'s flattened by you, its own side's: a beat, then a cheer, or it's afraid.
pub fn felled(g: &mut Game, c: usize, n: usize) {
    let many = limit(g, c);
    let m = &mut g.crowd.camps[c].mood;
    m.count += n as f32;
    m.beat = BEAT;
    m.honour = !m.afraid && m.count <= many;
    if m.honour {
        deed(g, c, DEED_HONOUR * n as f32);
    } else {
        scare(g, c);
    }
}
/// Camp `c` turns afraid of you.
fn scare(g: &mut Game, c: usize) {
    let m = &mut g.crowd.camps[c].mood;
    if m.afraid {
        return;
    }
    (m.afraid, m.joy, m.honour) = (true, 0., false);
    m.faith = (m.faith - FRIGHT).max(0.);
    let at = crate::digger::here(g);
    g.sfx(Sfx::Squeal, Some(at));
    feel(g, Feel::Fear, None, 1., 0., None, None);
}
/// A storey of city `c` broken by demigod `by` (or the digger, `by` you): if it's yours and you
/// did it, that counts with those you've flattened, and there's no honour in it.
pub const STOREY_COUNT: f32 = 1.;
pub fn wrecked(g: &mut Game, c: usize, by: MechId) {
    let yours = by == g.player && !g.parked() && g.cities[c].team == g.p().team;
    // (a demigod you left going about its business isn't you)
    if !yours || !matches!(g.seat, Seat::Mech | Seat::Digger) {
        return;
    }
    let camp = g.cities[c].camp;
    let many = limit(g, camp);
    let m = &mut g.crowd.camps[camp].mood;
    m.count += STOREY_COUNT;
    if m.count > many {
        scare(g, camp);
    }
}
/// How many of camp `c` can be flattened close together before it's too many.
pub fn limit(g: &Game, c: usize) -> f32 {
    let bots = &g.crowd.bots;
    let n = bots
        .iter()
        .filter(|b| b.camp == c && b.job != Job::Flat)
        .count();
    (n as f32 / TOO_MANY).floor().max(LEAST)
}
/// You brought a foe down at `at`: your camps near it cheer.
pub fn victory(g: &mut Game, at: V3) {
    let team = g.p().team;
    for c in 0..g.crowd.camps.len() {
        let camp = &mut g.crowd.camps[c];
        if camp.team != team || camp.mood.afraid || flat(camp.pos - at) > WIN_R {
            continue;
        }
        camp.mood.joy = HONOUR_T;
        cheer(g, c);
        deed(g, c, DEED_FOE);
    }
}
/// Something you did for camp `c`, if it's a city of yours and not afraid.
pub fn deed(g: &mut Game, c: usize, worth: f32) {
    let team = g.p().team;
    let k = &mut g.crowd.camps[c];
    if k.furnace.is_some() && k.team == team && !k.mood.afraid {
        k.mood.faith = (k.mood.faith + worth).min(1.);
    }
}
/// Your digger bared a chunk at `at`: a deed for the nearest city of yours that can work it.
pub fn bared(g: &mut Game, at: V3) {
    let team = g.p().team;
    let d = |c: usize| flat(g.crowd.camps[c].pos - at);
    let near = (0..g.crowd.camps.len())
        .filter(|&c| g.crowd.camps[c].team == team && d(c) < ORE_R)
        .min_by(|&a, &b| d(a).total_cmp(&d(b)));
    if let Some(c) = near {
        deed(g, c, DEED_ORE);
    }
}
const ORE_R: f32 = 250.;
/// City `c`'s heart, whoever asks (`raid.rs`, the look of its flame).
pub fn heart(g: &Game, c: usize) -> Heart {
    g.crowd.camps[g.cities[c].camp].mood.heart
}
/// What lasts, a frame of it: company, being left alone, fear, and what that makes each city.
fn hearts(g: &mut Game, you: Option<You>, dt: f32) {
    if g.stress {
        return;
    }
    let mine = g.p().team;
    // The city whose demigod you're in, if you're in one.
    let kind = (g.seat == Seat::Mech).then(|| g.p().ch.key);
    for c in 0..g.cities.len() {
        let (camp, team, own) = (g.cities[c].camp, g.cities[c].team, g.cities[c].kind);
        let held = g.surgeon() == Some(c);
        let k = &mut g.crowd.camps[camp];
        let m = &mut k.mood;
        if team != mine {
            // Nobody steps into the other side's.
            (m.faith, m.heart) = (START, Heart::AtEase);
            continue;
        }
        let company = you.is_some_and(|y| flat(y.pos - k.pos) < COMPANY_R);
        if m.afraid {
            m.faith -= dt / DREAD_T;
        } else if company {
            let full = if kind == Some(own) { 1. } else { 0.5 };
            if m.faith < COMPANY {
                m.faith = (m.faith + full * dt / COMPANY_T).min(COMPANY);
            }
        } else if !held {
            m.faith -= dt / ALONE_T;
        }
        m.faith = m.faith.clamp(0., 1.);
        let was = m.heart;
        m.heart = match was {
            Heart::Devoted if m.faith >= STILL_DEVOTED => was,
            Heart::Apathetic if m.faith <= OVER_APATHY => was,
            _ if m.faith >= DEVOTED => Heart::Devoted,
            _ if m.faith < APATHY => Heart::Apathetic,
            _ => Heart::AtEase,
        };
        if m.heart == Heart::Devoted && was != m.heart && !m.afraid {
            // Its flame jumps, and all of it cheers.
            let mouth = g.cities[c].pos + v3(0., crate::city::FURNACE_H, 0.);
            let f = &mut g.cities[c].furnace;
            (f.flare, f.flare_k) = (1., 1.);
            let near = clamp(1. - (mouth - crate::digger::here(g)).len() / 300., 0., 1.);
            feel(g, Feel::Lit, None, near, 0., None, None);
            g.sfx(Sfx::Lit(0.6), Some(mouth));
            rejoice(g, camp);
        }
    }
}
/// All of camp `c` cheers, if it isn't afraid.
pub fn rejoice(g: &mut Game, c: usize) {
    if !g.crowd.camps[c].mood.afraid {
        g.crowd.camps[c].mood.joy = HONOUR_T * 3.;
        cheer(g, c);
    }
}
/// The sound of all of camp `c` cheering.
fn cheer(g: &mut Game, c: usize) {
    let n = g.crowd.bots.iter().filter(|b| b.camp == c).count();
    let at = g.crowd.camps[c].pos;
    g.sfx(Sfx::Cheer((n as f32 / 40.).clamp(0.3, 1.)), Some(at));
}

/// One frame of every camp's mood, and what each robot does about you and the other side.
pub fn step(g: &mut Game, dt: f32) {
    let you = you(g);
    for c in 0..g.crowd.camps.len() {
        let many = limit(g, c);
        let m = &mut g.crowd.camps[c].mood;
        m.count = (m.count - dt / FORGET).max(0.);
        m.slump = (m.slump - dt).max(0.);
        m.joy = (m.joy - dt).max(0.);
        if m.afraid && m.count < many / 2. {
            (m.afraid, m.slump) = (false, SLUMP_T);
        }
        let was = m.beat;
        m.beat = (m.beat - dt).max(0.);
        if was > 0. && m.beat <= 0. && m.honour {
            (m.honour, m.joy) = (false, HONOUR_T);
            cheer(g, c);
        }
    }
    if g.cities.iter().all(|c| c.works.is_none()) {
        hearts(g, you, dt); // (in the factory test, how they feel stays out of it)
    }
    answer(g, you, dt);
    voices(g, you, dt);
}

/// Each robot's `Act`, its pace and its cheer.
fn answer(g: &mut Game, you: Option<You>, dt: f32) {
    let away = !matches!(g.seat, Seat::Mech);
    // Everyone's demigods, for running from and stepping aside of.
    let mechs: Vec<(V3, u8, bool, V3)> = g
        .mechs
        .iter()
        .enumerate()
        .filter(|(id, m)| m.alive && !m.gone && !(*id == g.player && g.parked()))
        .map(|(id, m)| {
            let way = m.yaw + m.walk;
            let v = v3(way.sin(), 0., way.cos()) * m.speed;
            (m.pos(), m.team, id == g.player && !away, v)
        })
        .collect();
    let mut kneeling = vec![0usize; g.crowd.camps.len()];
    let mut cheering = vec![0usize; g.crowd.camps.len()];
    for b in &g.crowd.bots {
        kneeling[b.camp] += usize::from(b.act == Act::Kneel);
        cheering[b.camp] += usize::from(b.cheer > 0.);
    }
    let homes: Vec<Vec<V3>> = g
        .crowd
        .camps
        .iter()
        .map(|c| match c.furnace {
            Some(f) if c.mood.afraid => g.cities[f]
                .buildings
                .iter()
                .filter(|b| b.standing() > 0)
                .map(|b| b.pos)
                .collect(),
            _ => vec![],
        })
        .collect();
    let shrines: Vec<Option<V3>> = (g.crowd.camps.iter())
        .map(|c| c.furnace.map(|f| g.cities[f].pos))
        .collect();
    let frame = g.frame as usize;
    let mut dropped: Vec<V3> = vec![];
    for (k, bt) in g.crowd.bots.iter_mut().enumerate() {
        bt.cheer = (bt.cheer - dt).max(0.);
        bt.lift = (bt.lift - dt).max(0.);
        bt.wary = (bt.wary - dt).max(0.);
        if matches!(bt.job, Job::Flat | Job::Fall | Job::Crew) {
            continue;
        }
        if let Act::Trip(t) = &mut bt.act {
            *t -= dt;
            if *t > 0. {
                continue;
            }
            bt.act = Act::Cower;
        }
        if !(k + frame).is_multiple_of(EVERY) {
            continue;
        }
        let mood = &g.crowd.camps[bt.camp].mood;
        let devoted = mood.heart == Heart::Devoted && !mood.afraid;
        let bored = mood.heart == Heart::Apathetic && !mood.afraid;
        let mine = you.filter(|y| y.team == bt.team && (y.pos.y - bt.pos.y).abs() < 12.);
        let d = mine.map_or(f32::INFINITY, |y| flat(y.pos - bt.pos));
        bt.pace = if mood.afraid && d < LOOM {
            HARD
        } else if mood.slump > 0. {
            SLUMP
        } else if devoted {
            DEVOTED_PACE
        } else if bored {
            APATHY_PACE
        } else {
            1.
        };
        // Down a tunnel, at the ore's face or on the ramp, they keep at it.
        let leg = |s: usize| bt.route.get(s).is_some_and(|w| w.under);
        let busy = matches!(bt.job, Job::Mining | Job::Tip)
            || (bt.job != Job::Idle && (leg(bt.step) || (bt.step > 0 && leg(bt.step - 1))));
        if busy {
            bt.act = Act::Calm;
            continue;
        }
        let idle = bt.job == Job::Idle;
        // The other side's: drop it and run.
        let reach = FOE_R * if devoted { BRAVE } else { 1. };
        let reach = reach + if bt.act.fleeing() { FOE_ON } else { 0. };
        let foe = mechs
            .iter()
            .filter(|(_, team, ..)| *team != bt.team)
            .map(|(p, ..)| (*p, flat(*p - bt.pos)))
            .filter(|(_, d)| *d < reach)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let scared = mine.filter(|_| mood.afraid && d < SCATTER).map(|y| y.pos);
        if let Some(from) = foe.map(|(p, _)| p).or(scared) {
            if foe.is_some() && bt.carry {
                bt.carry = false;
                dropped.push(bt.pos);
            }
            stood(bt);
            bt.wary = WARY;
            let out = v3(bt.pos.x - from.x, 0., bt.pos.z - from.z);
            // (each a little its own way, or they'd run in a line)
            let a = out.x.atan2(out.z) + ((k * 37 % 21) as f32 - 10.) * 0.05;
            let trips =
                (k as u32 * 7919 + g.frame as u32 / EVERY as u32 * 104_729).is_multiple_of(TRIP_IN);
            bt.act = if trips && bt.act.fleeing() {
                Act::Trip(TRIP_T)
            } else {
                Act::Run(v3(a.sin(), 0., a.cos()))
            };
            continue;
        }
        // One of yours with nobody in it, coming through: out of its way, whatever they're at.
        let machine = mechs
            .iter()
            .filter(|(_, team, you, _)| *team == bt.team && !you)
            .find_map(|(p, _, _, v)| aside(bt.pos, *p, *v));
        if let Some(to) = machine {
            stood(bt);
            bt.act = Act::Go(bt.pos + to * 4.);
            continue;
        }
        if !idle {
            // At work: a tool lifted as they pass you, and on.
            bt.act = if bt.wary > 0. { Act::Cower } else { Act::Calm };
            if d < SEE * 0.5 && !mood.afraid && !bored || mood.joy > 0. {
                bt.lift = 0.3;
            }
            continue;
        }
        if mood.afraid && d < LOOM {
            // Behind a home, the far side of it from you.
            let y = mine.map_or(V3::ZERO, |y| y.pos);
            let near = homes[bt.camp]
                .iter()
                .min_by(|a, b| flat(**a - bt.pos).total_cmp(&flat(**b - bt.pos)));
            stood(bt);
            bt.wary = WARY;
            bt.act = match near {
                Some(&h) => {
                    let out = v3(h.x - y.x, 0., h.z - y.z).norm();
                    let side = v3(out.z, 0., -out.x) * ((k % 5) as f32 - 2.) * 1.1;
                    let at = h + out * (5.5 + (k % 3) as f32) + side;
                    if flat(at - bt.pos) < 1. {
                        Act::Cower
                    } else {
                        Act::Hide(at)
                    }
                }
                None => Act::Cower,
            };
            continue;
        }
        if bt.wary > 0. {
            bt.act = Act::Cower;
            continue;
        }
        if mood.joy > 0. {
            bt.cheer = bt.cheer.max(0.3);
        }
        if let Some(y) = mine.filter(|_| bored && d < LAST) {
            // Not a look: a shuffle to the side, at the last moment.
            stood(bt);
            let out = v3(bt.pos.x - y.pos.x, 0., bt.pos.z - y.pos.z).norm();
            bt.act = Act::Go(bt.pos + out * 4.);
            continue;
        }
        let see = if devoted { DEVOTED_SEE } else { SEE };
        if let Some(y) = mine.filter(|_| d < see && !mood.afraid && !bored) {
            let to = y.pos - bt.pos;
            bt.heading = to.x.atan2(to.z);
            let sp = flat(y.vel);
            let way = y.vel * (1. / sp.max(1e-3));
            let (ahead, across) = (
                -(to.x * way.x + to.z * way.z),
                -(to.x * way.z - to.z * way.x),
            );
            if bt.act == Act::Kneel && ahead > -3. {
                continue; // till you've passed
            }
            bt.cheer = 0.3;
            bt.act = match bt.act {
                Act::Go(at) => Act::Go(at),
                _ => Act::Calm,
            };
            if sp > 1. && ahead > -2. && across.abs() < OFF_LINE {
                let more = if devoted { 2 } else { 1 };
                let some = (cheering[bt.camp] * more)
                    .div_ceil(KNEEL_IN)
                    .min(KNEEL_MOST * more);
                if ahead > 6. && across.abs() < 5. && kneeling[bt.camp] < some {
                    kneeling[bt.camp] += 1;
                    (bt.act, bt.cheer) = (Act::Kneel, 0.);
                    continue;
                }
                // Off to the side it's already on.
                stood(bt);
                let side = if across >= 0. { 1. } else { -1. };
                let by = (OFF_LINE + 1. - across.abs()) * side;
                bt.act = Act::Go(bt.pos + v3(way.z, 0., -way.x) * by);
            }
            continue;
        }
        // Nothing near: back to where it stood.
        bt.act = match (bt.act, bt.stood) {
            (Act::Go(at), _) if flat(at - bt.pos) > 0.5 => Act::Go(at),
            (_, Some(at)) if flat(at - bt.pos) > 1. => Act::Go(at),
            _ => {
                bt.stood = None;
                if bored {
                    Act::Sit
                } else if devoted && k.is_multiple_of(PRAY_IN) && bt.cheer <= 0. {
                    let to = shrines[bt.camp].map_or(V3::ZERO, |at| at - bt.pos);
                    bt.heading = to.x.atan2(to.z);
                    Act::Pray
                } else {
                    Act::Calm
                }
            }
        };
    }
    // What they let go of, tumbling.
    let col = crate::ore::col(g);
    for at in dropped {
        let v = v3(g.rng.range(-2., 2.), 3., g.rng.range(-2., 2.));
        let up = at + v3(0., 1.6, 0.);
        crate::effects::particle(g, up, v, 1.2, 0.4, col, PKind::Debris, 18.);
    }
}
/// Which way one at `at` steps to be clear of a machine at `p` going `v`: off its line if that's
/// nearly over it, straight away if it's right there; nothing if it isn't coming.
fn aside(at: V3, p: V3, v: V3) -> Option<V3> {
    let to = v3(at.x - p.x, 0., at.z - p.z);
    let (d, sp) = (flat(to), flat(v));
    if sp > 1. {
        let way = v * (1. / sp);
        let (ahead, across) = (to.x * way.x + to.z * way.z, to.x * way.z - to.z * way.x);
        if ahead > -2. && ahead < MACHINE_R + sp * MACHINE_T && across.abs() < MACHINE_LINE {
            let side = if across >= 0. { 1. } else { -1. };
            return Some(v3(way.z, 0., -way.x) * side);
        }
    }
    (d < MACHINE_R).then(|| to.norm())
}
/// Off from where it stood idle: it goes back there after.
fn stood(bt: &mut Bot) {
    if bt.job == Job::Idle && bt.stood.is_none() {
        bt.stood = Some(bt.pos);
    }
}

/// What you hear of them: chirps for you while they cheer, feet pattering while they run from
/// you; nothing for the beat.
fn voices(g: &mut Game, you: Option<You>, dt: f32) {
    g.crowd.chirp_t -= dt;
    let Some(y) = you.filter(|_| g.crowd.chirp_t <= 0.) else {
        return;
    };
    let (mut glad, mut run) = (0, 0);
    for b in &g.crowd.bots {
        if b.team != y.team || flat(b.pos - y.pos) > LOOM || g.crowd.camps[b.camp].mood.beat > 0. {
            continue;
        }
        glad += usize::from(b.cheer > 0.);
        run += usize::from(b.act.fleeing());
    }
    if run > 0 {
        g.crowd.chirp_t = 0.22;
        g.sfx(Sfx::Patter((run as f32 / 12.).min(1.)), Some(y.pos));
    } else if glad > 0 {
        g.crowd.chirp_t = 0.35;
        g.sfx(Sfx::Chirp((glad as f32 / 16.).min(1.)), Some(y.pos));
    }
}

/// Moves a robot by its `Act` this frame. Whether it's doing that instead of its job.
pub fn act(g: &mut Game, b: usize, dt: f32) -> bool {
    let bt = &g.crowd.bots[b];
    let (to, sp) = match bt.act {
        Act::Calm => return false,
        Act::Kneel | Act::Cower | Act::Trip(_) | Act::Pray | Act::Sit => return true,
        Act::Go(at) => (at - bt.pos, ASIDE),
        Act::Hide(at) => (at - bt.pos, RUN),
        Act::Run(way) => (way * 10., RUN),
    };
    let left = flat(to);
    if left < 0.3 {
        if matches!(bt.act, Act::Go(_)) {
            g.crowd.bots[b].act = Act::Calm;
        }
        return true;
    }
    let go = (sp * dt).min(left);
    let dir = v3(to.x / left, 0., to.z / left);
    let (mut x, mut z) = (bt.pos.x + dir.x * go, bt.pos.z + dir.z * go);
    // Not through a furnace, nor off the map.
    for c in &g.cities {
        let (ox, oz) = (x - c.pos.x, z - c.pos.z);
        let (od, r) = (hypot2(ox, oz), crate::city::RAMP_R + 1.);
        if od < r && od > 1e-3 {
            (x, z) = (c.pos.x + ox / od * r, c.pos.z + oz / od * r);
        }
    }
    let (bx, bz) = (g.ter.bx - 2., g.ter.bz - 2.);
    (x, z) = (clamp(x, -bx, bx), clamp(z, -bz, bz));
    let y = g.ter.height(x, z);
    let bt = &mut g.crowd.bots[b];
    bt.pos = v3(x, y, z);
    bt.walked += go;
    // (stepping aside for you, it goes on facing you)
    if !(matches!(bt.act, Act::Go(_)) && bt.cheer > 0.) {
        bt.heading = dir.x.atan2(dir.z);
    }
    true
}
