//! The tiny robots (docs/specs/07-crowd.md), the ore loop's first slice: tunnels with a purpose
//! (the owner, 2026-12-01: "Lets do more tuning later after i test out tunnels that have a
//! purpose"; "Lets move onto the ore loop").
//!
//! A camp of your tiny robots by where the digger starts. A chunk of ore the digger has dug out
//! (`ore.rs`) is ore they can gather (a `Spot`). Each goes out, mines a
//! piece, carries it home, and goes again. Ore under the sky (a pit) they walk to over the
//! ground; ore underground they can reach only through the digger's tunnels: over the ground to
//! a tunnel's mouth, then along the tunnels (across forks) to it. So a tunnel to a seam is the way
//! in, and one with its mouth near the camp is the short way (the owner: "Access and shortcut").
//! Every `GROW` ore brought home, another joins the camp ("Count and grow"). The digger rolling
//! fast through them flattens them: an honour, and a gatherer fewer ("Yes, as world.md says").
//!
//! Sim only; `scene/crowd.rs` draws them (the six shapes, `models::cultist_posed`).
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::haul::Load;
use crate::math::*;
use crate::mood::{self, Act, Mood};
use crate::records::Odd;

/// How many a camp starts with, the most it grows to, and the ore that grows one more.
pub const START: usize = 16;
pub const CAP: usize = 120;
pub const GROW: u32 = 5;
/// Their walking pace (m/s), and how long a piece of ore takes to mine (s).
pub const WALK: f32 = 2.5;
pub const MINE_T: f32 = 3.;
/// A tunnel this near ore (past its floor's depth) gets to it.
const SPOT_MERGE: f32 = 4.;
/// A city's robots go no further than this from their yard for ore, by the way there (m).
pub const ORE_FAR: f32 = 250.;
/// Tunnel points this near each other (of two tunnels) join: a fork or a crossing.
const JOIN: f32 = 3.5;
/// The digger flattens them going faster than this, curled; slower, it nudges them aside.
pub const SQUISH_SPEED: f32 = 8.;
/// A flattened one lies this long, then it's gone.
pub const FLAT_T: f32 = 30.;

#[derive(Clone, Debug)]
pub struct Camp {
    pub pos: V3,
    pub team: u8,
    /// Ore brought home, all told, and how many have joined from it (a camp with no furnace).
    pub ore: u32,
    pub grown: u32,
    /// The city whose furnace they feed (`city.rs`), if any: there, what they bring goes up its
    /// ramp and into it, and they don't grow by ore (homes make them: `factory.rs`).
    pub furnace: Option<usize>,
    /// What it makes of you (`mood.rs`).
    pub mood: Mood,
}
/// Ore they can mine: a chunk come bare (`ore.rs`). Where they go to for it, how
/// much is left in it, and how many can have a place at it at once (each keeps its own till it's
/// home with its piece).
#[derive(Clone, Debug)]
pub struct Spot {
    pub pos: V3,
    pub left: u32,
    pub places: usize,
    /// Where they stand round a chunk to work it, in order along its floor (`pos` is the middle
    /// one); none, all at `pos`. And its middle, which they face.
    pub stands: Vec<V3>,
    pub face: Option<V3>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    /// At the camp, milling about.
    Idle,
    /// On the way to ore, mining it, on the way home with a piece.
    Out,
    Mining,
    Home,
    /// Up the furnace's ramp with it, to tip it in (`city::ramp`).
    Tip,
    /// Flattened by the digger.
    Flat,
    /// Tumbling out of a home whose wall was shot out (`tumble`).
    Fall,
    /// One of the crew of a part of a demigod (`works.rs`): on its way to it, or carrying it.
    Crew,
}
/// A step of a route: where, and whether it's in a tunnel (on its floor) or over the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub at: V3,
    pub under: bool,
}
#[derive(Clone, Debug)]
pub struct Bot {
    pub pos: V3,
    pub heading: f32,
    pub team: u8,
    /// Which of the six shapes (`models::cultist`).
    pub shape: u8,
    pub job: Job,
    pub route: Vec<Way>,
    pub step: usize,
    /// Seconds left of what it's doing (mining, resting, lying flat), and until it next thinks.
    pub t: f32,
    pub think: f32,
    pub spot: Option<usize>,
    pub carry: bool,
    /// What it carries, and where what it's going to fetch lies (`haul.rs`).
    pub load: Load,
    pub haul: Option<V3>,
    /// How far it has walked (its gait's clock, drawing).
    pub walked: f32,
    /// Cheering its demigod (seconds left): facing it, arms up, hopping. At work, a tool lifted
    /// as it goes by.
    pub cheer: f32,
    pub lift: f32,
    /// What it's doing about you or the other side, instead of its job (`mood.rs`); how long it
    /// stays wary after; where it stood before; and how fast it works, 1 as usual.
    pub act: Act,
    pub wary: f32,
    pub stood: Option<V3>,
    pub pace: f32,
    /// How it's falling (`Job::Fall`).
    pub vel: V3,
    pub camp: usize,
    /// In a factory city (`works.rs`): the part it's carrying, and the post it's mining for.
    pub crew: Option<u32>,
    pub post: Option<usize>,
}
#[derive(Clone, Debug, Default)]
pub struct Crowd {
    pub camps: Vec<Camp>,
    pub bots: Vec<Bot>,
    pub spots: Vec<Spot>,
    /// How many the digger has flattened, how many their own side's demigods have stepped on
    /// (an honour: `docs/world.md`), and how many the other side's have.
    pub flattened: u32,
    pub honoured: u32,
    pub stomped: u32,
    /// The time to the next cheering chirp (a crowd's, not each one's).
    pub chirp_t: f32,
    /// Each camp's ways to each face of ore (`plan`), worked out again when the tunnels or the
    /// faces change, and every `REPLAN` s besides (ground can cave in).
    pub plans: Vec<Vec<Option<Vec<Way>>>>,
    pub plan_key: (usize, usize),
    pub plan_t: f32,
}
const REPLAN: f32 = 2.;
/// How far out from the yard's middle they stand about (m).
const YARD_R: f32 = 6.;
/// A demigod's planted foot flattens what's within this of it (times its size).
const FOOT_R: f32 = 1.;

/// A camp of `START` at `pos`, on `team`.
pub fn found_camp(g: &mut Game, pos: V3, team: u8) -> usize {
    let c = g.crowd.camps.len();
    let pos = v3(pos.x, g.ter.height(pos.x, pos.z), pos.z);
    g.crowd.camps.push(Camp {
        pos,
        team,
        ore: 0,
        grown: 0,
        furnace: None,
        mood: Mood::default(),
    });
    for _ in 0..START {
        spawn(g, c);
    }
    c
}
fn spawn(g: &mut Game, c: usize) {
    let pos = g.crowd.camps[c].pos;
    let r = &mut g.rng;
    let (a, d) = (r.range(0., TAU), r.range(1., 7.));
    spawn_at(g, c, pos + v3(a.cos() * d, 0., a.sin() * d));
}
/// One more of camp `c`'s, made by a home at `at` (`factory.rs`): it walks to the yard.
pub fn born(g: &mut Game, c: usize, at: V3) {
    spawn_at(g, c, at);
    let home = g.crowd.camps[c].pos;
    let bt = g.crowd.bots.last_mut().unwrap();
    bt.route = vec![Way {
        at: home,
        under: false,
    }];
    (bt.job, bt.step) = (Job::Home, 0);
    g.sfx(Sfx::Grow, Some(at));
}
/// A robot of camp `c` that lives at `at` (a shack outside the wall, `sprawl.rs`): standing about
/// there, idle, till there's ore to fetch.
pub fn settle(g: &mut Game, c: usize, at: V3) {
    spawn_at(g, c, at);
}
fn spawn_at(g: &mut Game, c: usize, at: V3) {
    let team = g.crowd.camps[c].team;
    let r = &mut g.rng;
    let shape = (r.next() * 6.) as u8 % 6;
    let (heading, think) = (r.range(0., TAU), r.range(0., 1.));
    let at = v3(at.x, g.ter.height(at.x, at.z), at.z);
    g.crowd.bots.push(Bot {
        pos: at,
        heading,
        team,
        shape,
        job: Job::Idle,
        route: vec![],
        step: 0,
        t: 0.,
        think,
        spot: None,
        carry: false,
        load: Load::Ore,
        haul: None,
        walked: 0.,
        cheer: 0.,
        lift: 0.,
        act: Act::Calm,
        wary: 0.,
        stood: None,
        pace: 1.,
        vel: V3::ZERO,
        camp: c,
        crew: None,
        post: None,
    });
}

/// Whether a point on a floor is under the open sky (reachable over the ground).
pub fn open(g: &Game, p: V3) -> bool {
    g.ter.height(p.x, p.z) < p.y + 1.5
}

/// The ways from `from` (over the ground) to every face of ore: straight there for one under
/// the sky, else over the ground to a tunnel's open end (a mouth, or where a pit opens onto it)
/// and along the tunnels (across forks) to it, the shortest. None for one no tunnel reaches.
/// One search from `from` over every tunnel point, so it's worked out once for a camp, not for
/// every robot.
pub fn plan(g: &Game, from: V3) -> Vec<Option<Vec<Way>>> {
    let spots: Vec<V3> = g.crowd.spots.iter().map(|s| s.pos).collect();
    // How deep a tunnel's floor is under its middle (the digger's bore radius).
    let floor = crate::digger::TUNNEL_R;
    // Every tunnel point, as a place on its floor, and which join which.
    let mut nodes: Vec<(usize, V3)> = vec![];
    for (t, pts) in g.tubes.list.iter().enumerate() {
        for p in pts {
            nodes.push((t, *p - v3(0., floor - 0.1, 0.)));
        }
    }
    let n = nodes.len();
    let mut next: Vec<Vec<(usize, f32)>> = vec![vec![]; n];
    for u in 0..n {
        for v in u + 1..n {
            let (tu, pu) = nodes[u];
            let (tv, pv) = nodes[v];
            let d = (pv - pu).len();
            // Along a tunnel (its points follow each other), or where two tunnels meet.
            if (tu == tv && v == u + 1) || (tu != tv && d < JOIN) {
                next[u].push((v, d));
                next[v].push((u, d));
            }
        }
    }
    // Shortest from the start: over the ground to any open point, then through the tunnels.
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = vec![usize::MAX; n];
    let mut done = vec![false; n];
    for (i, node) in nodes.iter().enumerate() {
        if open(g, node.1) {
            dist[i] = hypot2(node.1.x - from.x, node.1.z - from.z);
        }
    }
    while let Some(u) = (0..n)
        .filter(|&i| !done[i] && dist[i].is_finite())
        .min_by(|&a, &b| dist[a].total_cmp(&dist[b]))
    {
        done[u] = true;
        for &(v, d) in &next[u] {
            if dist[u] + d < dist[v] {
                dist[v] = dist[u] + d;
                prev[v] = u;
            }
        }
    }
    spots
        .iter()
        .map(|&to| {
            if open(g, to) {
                return Some(vec![Way {
                    at: to,
                    under: false,
                }]);
            }
            // The tunnel point by it that's quickest to reach.
            let goal = (0..n)
                .filter(|&i| dist[i].is_finite() && (nodes[i].1 - to).len() < SPOT_MERGE + floor)
                .min_by(|&a, &b| {
                    (dist[a] + (nodes[a].1 - to).len())
                        .total_cmp(&(dist[b] + (nodes[b].1 - to).len()))
                })?;
            let mut way = vec![Way {
                at: to,
                under: true,
            }];
            let mut u = goal;
            while u != usize::MAX {
                way.push(Way {
                    at: nodes[u].1,
                    under: !open(g, nodes[u].1),
                });
                u = prev[u];
            }
            way.reverse();
            Some(way)
        })
        .collect()
}
/// The way from `from` to the face of ore at `to` (one of the spots), or None.
pub fn route(g: &Game, from: V3, to: V3) -> Option<Vec<Way>> {
    let s = g
        .crowd
        .spots
        .iter()
        .position(|s| (s.pos - to).len() < 0.5)?;
    plan(g, from).swap_remove(s)
}
/// Along the floor by chunk `s` from where they come to it to a place of their own: the one the
/// fewest are at or going to, the nearest of those.
pub fn round(g: &Game, s: usize) -> Vec<Way> {
    let st = &g.crowd.spots[s].stands;
    if st.len() < 2 {
        return vec![];
    }
    let mid = st.len() / 2;
    let used = |k: usize| {
        let near = |w: &Way| (w.at - st[k]).len() < 0.3;
        let at = |o: &&Bot| o.spot == Some(s) && o.job != Job::Flat && !o.carry;
        g.crowd
            .bots
            .iter()
            .filter(at)
            .filter(|o| o.route.last().is_some_and(near))
            .count()
    };
    let to = (0..st.len())
        .min_by_key(|&k| (used(k), k.abs_diff(mid)))
        .unwrap_or(mid);
    let way = |k: usize| Way {
        at: st[k],
        under: !open(g, st[k]),
    };
    if to > mid {
        (mid + 1..=to).map(way).collect()
    } else {
        (to..mid).rev().map(way).collect()
    }
}
/// The same way back.
pub fn back(route: &[Way], home: V3) -> Vec<Way> {
    let mut w: Vec<Way> = route.iter().rev().skip(1).copied().collect();
    w.push(Way {
        at: home,
        under: false,
    });
    w
}

/// One frame of every camp and its robots.
pub fn step(g: &mut Game, dt: f32) {
    if g.crowd.bots.is_empty() {
        return;
    }
    squish(g);
    stomp(g);
    mood::step(g, dt);
    crate::haul::step(g, dt);
    // The ways to the ore, worked out again when anything they depend on changed.
    let key = (
        g.tubes.list.iter().map(|t| t.len()).sum::<usize>(),
        g.crowd.spots.len(),
    );
    g.crowd.plan_t -= dt;
    if key != g.crowd.plan_key || g.crowd.plan_t <= 0. || g.crowd.plans.len() != g.crowd.camps.len()
    {
        let plans = g
            .crowd
            .camps
            .iter()
            .map(|c| {
                let mut ways = plan(g, c.pos);
                if c.furnace.is_some() {
                    ways.iter_mut()
                        .filter(|w| w.as_ref().is_some_and(|w| length(c.pos, w) > ORE_FAR))
                        .for_each(|w| *w = None);
                }
                ways
            })
            .collect();
        (g.crowd.plans, g.crowd.plan_key, g.crowd.plan_t) = (plans, key, REPLAN);
    }
    for b in 0..g.crowd.bots.len() {
        bot(g, b, dt);
    }
    // Flattened ones fade away.
    g.crowd.bots.retain(|b| b.job != Job::Flat || b.t > 0.);
    // Ore home grows a camp with no furnace.
    for c in 0..g.crowd.camps.len() {
        let camp = &g.crowd.camps[c];
        if camp.furnace.is_some() {
            continue;
        }
        let want = camp.ore / GROW;
        let here = g.crowd.bots.iter().filter(|b| b.camp == c).count();
        if camp.grown < want && here < CAP {
            g.crowd.camps[c].grown += 1;
            spawn(g, c);
            g.sfx(Sfx::Grow, Some(g.crowd.camps[c].pos));
        }
    }
}

fn bot(g: &mut Game, b: usize, dt: f32) {
    let home = g.crowd.camps[g.crowd.bots[b].camp].pos;
    let still = g.crowd.camps[g.crowd.bots[b].camp].mood.beat > 0.;
    let bt = &mut g.crowd.bots[b];
    bt.t -= if bt.job == Job::Mining {
        dt * bt.pace
    } else {
        dt
    };
    bt.think -= dt;
    if bt.job == Job::Fall {
        fall(g, b, dt);
        return;
    }
    let busy = matches!(bt.job, Job::Flat | Job::Crew);
    if !busy && (still || mood::act(g, b, dt)) {
        return;
    }
    let bt = &mut g.crowd.bots[b];
    match bt.job {
        Job::Flat | Job::Fall => {}
        Job::Idle => {
            // Milling about the camp, and now and then off to ore.
            if bt.think > 0. {
                return;
            }
            bt.think = 0.5;
            if bt.t > 0. {
                return; // a rest after bringing ore home
            }
            let (from, c) = (bt.pos, bt.camp);
            if works_of(g, c).is_some() {
                return; // `works.rs` finds it something
            }
            // The nearest face with ore left and room to work, by the way there.
            let mut best: Option<(usize, Vec<Way>, f32)> = None;
            for (s, spot) in g.crowd.spots.iter().enumerate() {
                let busy = g
                    .crowd
                    .bots
                    .iter()
                    .filter(|o| o.spot == Some(s) && o.job != Job::Flat)
                    .count();
                if spot.left == 0 || busy >= spot.places {
                    continue;
                }
                let Some(r) = g
                    .crowd
                    .plans
                    .get(c)
                    .and_then(|p| p.get(s))
                    .cloned()
                    .flatten()
                else {
                    continue;
                };
                let len = length(from, &r);
                if best.as_ref().is_none_or(|b| len < b.2) {
                    best = Some((s, r, len));
                }
            }
            if let Some((s, mut r, _)) = best {
                r.extend(round(g, s));
                let bt = &mut g.crowd.bots[b];
                (bt.job, bt.spot, bt.route, bt.step) = (Job::Out, Some(s), r, 0);
            }
        }
        Job::Mining => {
            if bt.t > 0. {
                return;
            }
            let s = bt.spot.unwrap_or(0);
            let take = if bt.post.is_some() {
                crate::works::HANDFUL
            } else {
                1
            };
            let got = g.crowd.spots.get_mut(s).is_some_and(|sp| {
                let had = sp.left > 0;
                sp.left = sp.left.saturating_sub(take);
                had
            });
            let bt = &mut g.crowd.bots[b];
            (bt.carry, bt.load) = (got, Load::Ore);
            let post = crate::works::way_home(g, b);
            let bt = &mut g.crowd.bots[b];
            bt.route = post.unwrap_or_else(|| back(&bt.route, home));
            (bt.job, bt.step) = (Job::Home, 0);
            let at = bt.pos;
            if got {
                g.sfx(Sfx::Mined, Some(at));
            }
        }
        Job::Out | Job::Home | Job::Tip | Job::Crew => {
            walk(g, b, dt);
        }
    }
}

/// The pipes and parts of the factory city camp `c` feeds, if it does.
fn works_of(g: &Game, c: usize) -> Option<&crate::works::Works> {
    let f = g.crowd.camps[c].furnace?;
    g.cities[f].works.as_deref()
}
/// Along its route at its pace: on a tunnel's floor between tunnel points, over the ground
/// otherwise. At the end: mining at the ore, or home with it.
fn walk(g: &mut Game, b: usize, dt: f32) {
    let bt = &g.crowd.bots[b];
    let Some(&to) = bt.route.get(bt.step) else {
        arrive(g, b);
        return;
    };
    let was_under = bt.step > 0 && bt.route[bt.step - 1].under;
    let flat = v3(to.at.x - bt.pos.x, 0., to.at.z - bt.pos.z);
    let d = hypot2(flat.x, flat.z);
    let go = WALK * bt.pace * dt;
    let bt = &mut g.crowd.bots[b];
    if d <= go {
        bt.pos = to.at;
        bt.step += 1;
        bt.walked += d;
        return;
    }
    let dir = flat * (1. / d);
    bt.heading = dir.x.atan2(dir.z);
    let (mut x, mut z) = (bt.pos.x + dir.x * go, bt.pos.z + dir.z * go);
    // Over the ground, round the furnace rather than through it.
    if !(to.under || was_under) {
        let camp = bt.camp;
        if let Some(f) = g.crowd.camps[camp].furnace {
            let o = g.cities[f].pos;
            let r = crate::city::FURNACE_R + 0.6; // inside the ramp's foot
            let (ox, oz) = (x - o.x, z - o.z);
            let od = hypot2(ox, oz);
            if od < r && od > 1e-3 {
                // Out to its edge, and on round it the shorter way: the way that has some of where
                // it's going in it (bug 15: it was the other).
                let (nx, nz) = (ox / od, oz / od);
                let turn = if nz * dir.x - nx * dir.z >= 0. {
                    1.
                } else {
                    -1.
                };
                x = o.x + nx * r + nz * turn * go;
                z = o.z + nz * r - nx * turn * go;
            }
        }
    }
    // (and over any pipe there)
    let over = works_of(g, g.crowd.bots[b].camp).map_or(0., |w| w.climb(v3(x, 0., z)));
    let bt = &mut g.crowd.bots[b];
    // In a tunnel, along its floor; over the ground, on it.
    let y = if to.under || was_under {
        let k = go / d;
        bt.pos.y + (to.at.y - bt.pos.y) * k
    } else {
        g.ter.height(x, z) + over
    };
    bt.pos = v3(x, y, z);
    bt.walked += go;
}
fn arrive(g: &mut Game, b: usize) {
    let bt = &mut g.crowd.bots[b];
    match bt.job {
        Job::Out if bt.haul.is_some() => crate::haul::pick(g, b),
        Job::Out => {
            (bt.job, bt.t) = (Job::Mining, MINE_T);
            let face = bt.spot.and_then(|s| g.crowd.spots[s].face);
            if let Some(f) = face {
                let bt = &mut g.crowd.bots[b];
                bt.heading = (f.x - bt.pos.x).atan2(f.z - bt.pos.z);
            }
        }
        Job::Home if bt.post.is_some() => crate::works::drop_ore(g, b),
        Job::Home => {
            let c = bt.camp;
            if bt.carry {
                if bt.load == Load::Ore {
                    g.crowd.camps[c].ore += 1;
                }
                if let Some(f) = g.crowd.camps[c].furnace {
                    // Up the ramp with it.
                    let up = crate::city::ramp(g, f);
                    let bt = &mut g.crowd.bots[b];
                    (bt.job, bt.route, bt.step) = (Job::Tip, up, 0);
                    return;
                }
                g.crowd.bots[b].carry = false;
            }
            // On to a place of its own in the yard, or they'd all stand on the one spot.
            let home = g.crowd.camps[c].pos;
            let bt = &mut g.crowd.bots[b];
            if hypot2(bt.pos.x - home.x, bt.pos.z - home.z) < 0.5 {
                let a = b as f32 * 2.4;
                let r = 1.5 + YARD_R * (b as f32 * 0.618).fract().sqrt();
                let at = home + v3(a.sin() * r, 0., a.cos() * r);
                (bt.route, bt.step) = (vec![Way { at, under: false }], 0);
                return;
            }
            (bt.job, bt.spot, bt.t) = (Job::Idle, None, 1.);
            bt.route.clear();
        }
        Job::Tip => {
            // Tipped in: ore to ore. Then back down the ramp to the yard.
            let (c, carry, load) = (bt.camp, bt.carry, bt.load);
            bt.carry = false;
            let home = g.crowd.camps[c].pos;
            if let Some(f) = g.crowd.camps[c].furnace {
                if carry {
                    crate::city::smelt(g, f, load.metal());
                }
                let down = back(&crate::city::ramp(g, f), home);
                let bt = &mut g.crowd.bots[b];
                (bt.job, bt.route, bt.step) = (Job::Home, down, 0);
            }
        }
        _ => {}
    }
}
fn length(from: V3, r: &[Way]) -> f32 {
    let mut at = from;
    let mut len = 0.;
    for w in r {
        len += (w.at - at).len();
        at = w.at;
    }
    len
}

/// How hard a fall flattens one (m/s: from about the third storey up), and how long the rest lie
/// dazed.
const FALL_FLAT: f32 = 15.;
const DAZED: f32 = 1.6;
/// The wall of a room in city `c` was shot out at `at` (`out` the way out of it): whoever was in it
/// tumbles out (docs/specs/17-breaking-buildings.md; the owner, 2026-12-09: "yes that would be
/// funny"). With none about (`inside`), the room was empty.
pub fn tumble(g: &mut Game, c: usize, at: V3, out: V3) {
    let Some(b) = inside(g, c, at) else { return };
    let r = &mut g.rng;
    let vel = out * r.range(2., 4.) + v3(r.range(-1., 1.), r.range(1.5, 3.5), r.range(-1., 1.));
    let bt = &mut g.crowd.bots[b];
    (bt.pos, bt.vel, bt.job, bt.t) = (at + out * 0.8, vel, Job::Fall, 0.);
    (bt.act, bt.stood, bt.carry) = (Act::Calm, None, false);
    bt.route.clear();
    g.sfx(Sfx::Chirp(0.3), Some(at));
}
/// A city keeps this many whatever falls on them, so there's somebody to start again.
const SURVIVE: usize = 6;
/// A storey of city `c` came down at `at`: one that was in it is flattened, lying in the rubble.
pub fn caught(g: &mut Game, c: usize, at: V3) {
    if crate::factory::people(g, c) <= SURVIVE {
        return;
    }
    let Some(b) = inside(g, c, at) else { return };
    let (a, d) = (g.rng.range(0., TAU), g.rng.range(4., 6.));
    let (x, z) = (at.x + a.sin() * d, at.z + a.cos() * d);
    let y = g.ter.height(x, z);
    let bt = &mut g.crowd.bots[b];
    bt.pos = v3(x, y, z);
    mood::flatten(bt);
    g.sfx(Sfx::Squish(1), Some(at));
}
/// Whoever was in a home by `at` in city `c`: the idle robot nearest it that you can't see.
fn inside(g: &Game, c: usize, at: V3) -> Option<usize> {
    let camp = g.cities[c].camp;
    let (eye, view) = (g.eye, g.view);
    let unseen = |p: V3| {
        let to = p - eye;
        to.len() > 130. || to.norm().dot(view) < 0.55
    };
    let flat = |p: V3| hypot2(p.x - at.x, p.z - at.z);
    (0..g.crowd.bots.len())
        .filter(|&b| {
            let bt = &g.crowd.bots[b];
            let free = bt.camp == camp && bt.job == Job::Idle && bt.act.free();
            free && bt.cheer <= 0. && unseen(bt.pos)
        })
        .min_by(|&a, &b| flat(g.crowd.bots[a].pos).total_cmp(&flat(g.crowd.bots[b].pos)))
}
/// One tumbling down: flattened if it lands hard, else dazed in a heap, then home.
fn fall(g: &mut Game, b: usize, dt: f32) {
    let bt = &mut g.crowd.bots[b];
    bt.vel.y -= 18. * dt;
    bt.pos += bt.vel * dt;
    let y = g.ter.height(bt.pos.x, bt.pos.z);
    if bt.pos.y > y {
        return;
    }
    bt.pos.y = y;
    let (at, hard) = (bt.pos, -bt.vel.y > FALL_FLAT);
    bt.vel = V3::ZERO;
    if hard {
        mood::flatten(bt);
        g.sfx(Sfx::Squish(1), Some(at));
        puff(g, at);
        return;
    }
    let home = g.crowd.camps[bt.camp].pos;
    let bt = &mut g.crowd.bots[b];
    bt.route = vec![Way {
        at: home,
        under: false,
    }];
    (bt.job, bt.step, bt.act) = (Job::Home, 0, Act::Trip(DAZED));
    g.sfx(Sfx::Dent, Some(at));
}

/// Under a demigod's planted foot: flattened. Their own side's foot: an honour; the other's:
/// stomped. A crunch where it lands.
fn stomp(g: &mut Game) {
    let mut crunch: Vec<V3> = vec![];
    // Under your own foot, by whose they were.
    let (mut yours, mut small) = (vec![0; g.crowd.camps.len()], 0);
    let in_it = (g.seat == Seat::Mech).then_some(g.player);
    let Game { mechs, crowd, .. } = g;
    let standing = mechs.iter().enumerate();
    for (id, m) in standing.filter(|(_, m)| m.alive && !m.gone) {
        let r = FOOT_R * m.ch.scale;
        for f in m.feet.iter().take(m.geo.n_legs).filter(|f| !f.lifted) {
            for bt in crowd.bots.iter_mut().filter(|b| b.job != Job::Flat) {
                let under = hypot2(bt.pos.x - f.pos.x, bt.pos.z - f.pos.z) < r
                    && (bt.pos.y - f.pos.y).abs() < 1.5;
                if !under {
                    continue;
                }
                mood::flatten(bt);
                small += u32::from(in_it == Some(id));
                if bt.team == m.team {
                    crowd.honoured += 1;
                    yours[bt.camp] += usize::from(in_it == Some(id));
                } else {
                    crowd.stomped += 1;
                }
                crunch.push(f.pos);
            }
        }
    }
    for (k, at) in crunch.into_iter().enumerate() {
        g.sfx(Sfx::Squish(1), Some(at));
        if k < 3 {
            puff(g, at);
        }
    }
    g.odds.note(Odd::Small, small as f64);
    felt(g, &yours);
}
/// A puff of ore dust out from under what flattened one, low and all round.
fn puff(g: &mut Game, at: V3) {
    let col = crate::ore::col(g);
    for k in 0..6 {
        let a = k as f32 * TAU / 6. + at.x;
        let v = v3(a.sin() * 3.5, 1.2, a.cos() * 3.5);
        let from = at + v3(a.sin() * 0.6, 0.3, a.cos() * 0.6);
        crate::effects::particle(g, from, v, 0.7, 0.7, col, PKind::Dust, -0.2);
    }
}
/// Your own flattened by the body you're in, how many of each camp: a tick inside the footfall,
/// and what they make of it.
fn felt(g: &mut Game, yours: &[usize]) {
    let n: usize = yours.iter().sum();
    if n == 0 {
        return;
    }
    let k = (0.4 + 0.2 * n as f32).min(1.);
    feel(g, Feel::Squish, None, k, 0., None, None);
    for (c, &n) in yours.iter().enumerate().filter(|(_, n)| **n > 0) {
        mood::felled(g, c, n);
    }
}
/// Something heavy landing at `at`: the tiny robots under it (within `r`) flattened. An honour
/// for yours.
pub fn crush(g: &mut Game, at: V3, r: f32) {
    let mine = g.mechs[g.player].team;
    let mut n = 0;
    for bt in g.crowd.bots.iter_mut().filter(|b| b.job != Job::Flat) {
        if hypot2(bt.pos.x - at.x, bt.pos.z - at.z) > r || (bt.pos.y - at.y).abs() > r + 1. {
            continue;
        }
        mood::flatten(bt);
        if bt.team == mine {
            g.crowd.honoured += 1;
        } else {
            g.crowd.stomped += 1;
        }
        n += 1;
    }
    if n > 0 {
        g.sfx(Sfx::Squish(n.min(5) as u8), Some(at));
    }
}
/// The digger rolling through them: curled and fast, flattened (an honour, a gatherer fewer: a
/// crunch felt and heard); slower, nudged out of its way.
fn squish(g: &mut Game) {
    // (left waiting, it's walked past, or it would stop up its own tunnel)
    let Some(d) = g.digger.as_ref().filter(|_| g.digging()) else {
        return;
    };
    let (pos, vel, ball) = (d.pos, d.vel, d.ball);
    let fast = ball && vel.len() > SQUISH_SPEED;
    let reach = crate::digger::ROLL_R + 0.5;
    let (mut crunched, mine) = (0, g.p().team);
    let mut yours = vec![0; g.crowd.camps.len()];
    for bt in g.crowd.bots.iter_mut() {
        if bt.job == Job::Flat {
            continue;
        }
        let mid = bt.pos + v3(0., 0.8, 0.);
        let off = mid - pos;
        if off.len() > reach {
            continue;
        }
        if fast {
            mood::flatten(bt);
            crunched += 1;
            yours[bt.camp] += usize::from(bt.team == mine);
        } else {
            // Out of its way, sideways.
            let side = v3(off.x, 0., off.z);
            let l = side.len().max(1e-3);
            let push = side * ((reach - off.len()).max(0.) / l);
            bt.pos += push;
        }
    }
    if crunched > 0 {
        g.crowd.flattened += crunched;
        g.odds.note(Odd::Small, crunched as f64);
        g.sfx(Sfx::Squish(crunched.min(5) as u8), None);
        puff(g, pos - v3(0., crate::digger::ROLL_R, 0.));
        felt(g, &yours);
    }
}
