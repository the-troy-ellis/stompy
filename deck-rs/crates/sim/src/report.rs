//! The city at a glance (docs/specs/16-city-menus.md; the owner, 2026-12-04: "Hold x, small d
//! always on"): what each building is doing, or why it can't go on; and the robots, by job. The
//! HUD draws it; the sim decides it, so what it says is what's so.
use crate::crowd::Job;
use crate::factory::{self, CULTIST_METAL, CULTIST_T, DEMIGODS};
use crate::game::*;
use crate::print::{Kind, Side};

/// What a building is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Doing {
    /// Being printed: how far into its storey (0 to 1).
    Printing(f32),
    /// Placed, waiting for an arm to come free.
    Queued,
    /// A home making a robot, or the temple a demigod: how far (0 to 1).
    Robot(f32),
    Demigod(f32),
    /// Hurt, and an arm is putting its plates back: how whole it is (0 to 1).
    Mending(f32),
    /// Can't go on: the furnace hasn't the metal.
    NeedsMetal,
}
impl Doing {
    /// Stuck: shown in red, and over the building whether or not X is held.
    pub fn stuck(self) -> bool {
        matches!(self, Doing::NeedsMetal)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// The building (`City::buildings`), and what it is.
    pub b: usize,
    pub kind: Kind,
    pub doing: Doing,
}

/// What city `c`'s buildings are doing, the stuck first, then printing, then making; a building
/// doing nothing has no row.
pub fn rows(g: &Game, c: usize) -> Vec<Row> {
    let city = &g.cities[c];
    let metal = city.furnace.metal;
    let mut v = vec![];
    for (b, bd) in city.buildings.iter().enumerate() {
        let doing = if bd.waiting() {
            match city.surgeon.arms.iter().find(|a| a.job == Some(b)) {
                Some(a) if a.dry => Some(Doing::NeedsMetal),
                Some(_) => Some(Doing::Printing(bd.printed - bd.printed.floor())),
                None => Some(Doing::Queued),
            }
        } else {
            match bd.kind {
                _ if city
                    .surgeon
                    .arms
                    .iter()
                    .any(|a| a.side == Some(Side::Mend(b))) =>
                {
                    let most = bd.most_hp() * bd.floors.len() as f32;
                    let hp: f32 = bd.floors.iter().map(|f| f.hp).sum();
                    Some(Doing::Mending(hp / most))
                }
                Kind::Home if bd.making >= CULTIST_T && metal < CULTIST_METAL => {
                    Some(Doing::NeedsMetal)
                }
                Kind::Home if bd.making > 0. => Some(Doing::Robot(bd.making / CULTIST_T)),
                Kind::Home => None,
                Kind::Legs | Kind::Body | Kind::Guns | Kind::Post => None, // (`works::state_of`)
                Kind::Temple if bd.storeys == 0 => None,                   // fallen
                Kind::Temple => {
                    let (cost, time) = factory::demigod_cost(city.kind);
                    if factory::standing(g, c) >= DEMIGODS {
                        None
                    } else if metal < cost / time / 60. {
                        Some(Doing::NeedsMetal)
                    } else {
                        Some(Doing::Demigod(bd.making / time))
                    }
                }
            }
        };
        if let Some(doing) = doing {
            v.push(Row {
                b,
                kind: bd.kind,
                doing,
            });
        }
    }
    let order = |d: Doing| match d {
        Doing::NeedsMetal => 0,
        Doing::Printing(_) | Doing::Mending(_) => 1,
        Doing::Demigod(_) => 2,
        Doing::Queued => 3,
        Doing::Robot(_) => 4,
    };
    v.sort_by_key(|r| order(r.doing));
    v
}

/// City `c`'s robots by job.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Jobs {
    /// Out to the ore, and mining it.
    pub digging: usize,
    /// On the way home with a piece.
    pub carrying: usize,
    /// Up the furnace's ramp, tipping it in.
    pub tipping: usize,
    pub idle: usize,
}
pub fn jobs(g: &Game, c: usize) -> Jobs {
    let camp = g.cities[c].camp;
    let mut j = Jobs::default();
    for b in g.crowd.bots.iter().filter(|b| b.camp == camp) {
        match b.job {
            Job::Out | Job::Mining => j.digging += 1,
            Job::Home if b.carry => j.carrying += 1,
            Job::Home => j.idle += 1,
            Job::Tip => j.tipping += 1,
            Job::Idle | Job::Fall => j.idle += 1,
            Job::Crew => j.carrying += 1,
            Job::Flat => {}
        }
    }
    j
}
