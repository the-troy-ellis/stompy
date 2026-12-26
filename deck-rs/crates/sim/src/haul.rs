//! Everything into the furnace (docs/specs/13-furnace-and-surgeon.md, part 4; the owner: "the
//! cultists throw everything in, ore building rubble, demigod parts, etc."): in a city's reach,
//! robots with nothing to do fetch the rubble of its homes, what a surgeon's arm has cut off a
//! fallen demigod, and their own flattened, and tip them in. Nobody plans it: each piece, the
//! nearest idle one goes for it. `crowd.rs` walks them there and up the ramp.
use crate::city::REACH;
use crate::crowd::{Bot, Job, Way, FLAT_T};
use crate::game::*;
use crate::math::*;

/// Who goes for what is looked at this often (s), so many pieces at a time.
const EVERY: f32 = 0.25;
const AT_ONCE: usize = 6;
/// At most this share of a camp hauls; the rest are left for the ore.
const SHARE: usize = 2;
/// The flattened lie this long first.
pub const LIE: f32 = 3.;
/// What one of the flattened is worth: ore to ore.
pub const KIN_METAL: f32 = 1.;

/// What a robot carries.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Load {
    #[default]
    Ore,
    /// A piece of rubble, worth so much, its look (`wreck::Rubble`).
    Rubble { seed: u32, id: u8, metal: f32 },
    /// One of the flattened: its shape and side.
    Kin { shape: u8, team: u8 },
}
impl Load {
    pub fn metal(self) -> f32 {
        match self {
            Load::Ore => 1.,
            Load::Rubble { metal, .. } => metal,
            Load::Kin { .. } => KIN_METAL,
        }
    }
}

/// Sends the idle for what's lying in each city's reach.
pub fn step(g: &mut Game, dt: f32) {
    g.haul_t -= dt;
    if g.haul_t > 0. {
        return;
    }
    g.haul_t = EVERY;
    for c in 0..g.cities.len() {
        let (o, camp) = (g.cities[c].pos, g.cities[c].camp);
        // (a factory city spreads further out)
        let reach = match g.cities[c].works {
            Some(_) => crate::works::LAY + crate::track::REACH,
            None => REACH,
        };
        let near = |p: V3| hypot2(p.x - o.x, p.z - o.z) < reach;
        let mine = || g.crowd.bots.iter().filter(|b| b.camp == camp);
        let taken: Vec<V3> = mine().filter_map(|b| b.haul).collect();
        let most = (mine().filter(|b| b.job != Job::Flat).count() / SHARE).max(1);
        let room = most.saturating_sub(taken.len()).min(AT_ONCE);
        if room == 0 {
            continue;
        }
        let free = |p: &V3| taken.iter().all(|t| (*t - *p).len() > 0.05);
        let rubble = g.rubble.iter().filter(|r| r.rest && r.metal > 0.);
        let flat = g.crowd.bots.iter().filter(|b| lying(b));
        let things: Vec<V3> = rubble
            .map(|r| r.pos)
            .chain(flat.map(|b| b.pos))
            .filter(|p| near(*p) && free(p))
            .take(room)
            .collect();
        for at in things {
            let idle = |b: &Bot| {
                b.camp == camp
                    && b.job == Job::Idle
                    && b.act.free()
                    && b.haul.is_none()
                    && b.t <= 0.
                    && b.cheer <= 0.
                    && near(b.pos)
            };
            let who = (0..g.crowd.bots.len())
                .filter(|&k| idle(&g.crowd.bots[k]))
                .min_by(|&a, &b| {
                    let d = |k: usize| (g.crowd.bots[k].pos - at).len();
                    d(a).total_cmp(&d(b))
                });
            let Some(k) = who else { break };
            let bt = &mut g.crowd.bots[k];
            bt.haul = Some(at);
            bt.route = vec![Way { at, under: false }];
            (bt.job, bt.step, bt.spot) = (Job::Out, 0, None);
        }
    }
}
fn lying(b: &Bot) -> bool {
    b.job == Job::Flat && b.t < FLAT_T - LIE
}
/// Robot `b` has come to what it went for: takes it up, if it's still there.
pub fn pick(g: &mut Game, b: usize) {
    let Some(at) = g.crowd.bots[b].haul.take() else {
        return;
    };
    let by = |p: V3| (p - at).len() < 0.05;
    let load = if let Some(k) = g.rubble.iter().position(|r| r.rest && by(r.pos)) {
        let r = g.rubble.remove(k);
        Some(Load::Rubble {
            seed: r.seed,
            id: r.id,
            metal: r.metal,
        })
    } else if let Some(o) = g.crowd.bots.iter_mut().find(|o| lying(o) && by(o.pos)) {
        o.t = 0.; // gone from where it lay, at the end of the frame
        Some(Load::Kin {
            shape: o.shape,
            team: o.team,
        })
    } else {
        None
    };
    let bt = &mut g.crowd.bots[b];
    let home = g.crowd.camps[bt.camp].pos;
    bt.carry = load.is_some();
    bt.load = load.unwrap_or_default();
    bt.route = vec![Way {
        at: home,
        under: false,
    }];
    (bt.job, bt.step) = (Job::Home, 0);
    if load.is_some() {
        g.sfx(Sfx::Mined, Some(at));
    }
}
