//! The surgeon's jobs in a strip along the bottom of the screen, in a factory city
//! (docs/specs/27-the-factory-city.md, *The strip*). The owner: "I think the queue for the surgeon
//! should be a strip of actions along the bottom of the screen so you can see progress and also go
//! through and edit or cancel ones". With nothing in hand the bumpers go along it, and the cursor
//! goes to each job as it's picked. A picks the job up: the bumpers move it along the line, and the
//! stick takes a building nobody has begun out into the city, to go somewhere else. A held does it
//! first, and B held cancels it.
use crate::game::*;
use crate::math::*;
use crate::print::{Kind, Plan};
use crate::track::{self, Job, Point};
use crate::wheel::{DROP, HOLD};
use crate::works::{Tool, Works};

/// How far the stick leans before it's the city you're moving about, not the strip.
const LEAN: f32 = 0.25;

/// One of the strip's: a job, or, always last, where the surgeon stays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Job(Job),
    Stay,
}
/// Where you are in the strip.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub at: Tile,
    /// Where that is in the line (when it's done, the one that comes up in its place is picked).
    pub i: usize,
    /// Picked up, to be moved along.
    pub held: bool,
    /// A and B down on it, and for how long (s).
    press: Option<f32>,
    drop: Option<f32>,
}
/// A building taken off the line to go somewhere else: what it is, where it was to stand, and its
/// place in the line.
#[derive(Clone, Copy, Debug)]
pub struct Carry {
    pub kind: Kind,
    pub pos: V3,
    pub yaw: f32,
    pub i: usize,
}

pub fn tiles(w: &Works) -> Vec<Tile> {
    let jobs = w.queue.iter().map(|&j| Tile::Job(j));
    jobs.chain(w.stay.map(|_| Tile::Stay)).collect()
}
/// What tile `t` is about, up at city `c`, and where that is.
pub fn point(g: &Game, c: usize, t: Tile) -> Option<(Point, V3)> {
    let (p, at) = match t {
        Tile::Job(j) => (track::point_of(j), track::job_at(g, c, j)),
        Tile::Stay => (Point::Stay, g.cities[c].works.as_ref()?.stay?),
    };
    Some((p, v3(at.x, g.ter.height(at.x, at.z), at.z)))
}
/// The building nobody has begun that `t` is, if it is one: it can go somewhere else.
pub fn carries(g: &Game, c: usize, t: Tile) -> Option<usize> {
    match t {
        Tile::Job(Job::Build(b)) => {
            let bd = &g.cities[c].buildings[b];
            (bd.kind.plated() && bd.printed <= 0. && bd.lost == 0).then_some(b)
        }
        _ => None,
    }
}
/// Goes to tile `i`, which is `at`.
pub fn pick(g: &mut Game, c: usize, at: Tile, i: usize) {
    let s = &mut g.cities[c].surgeon;
    let held = s.strip.is_some_and(|t| t.held);
    s.strip = Some(Strip {
        at,
        i,
        held,
        press: None,
        drop: None,
    });
    (s.on, s.press, s.cv) = (None, None, V3::ZERO);
    g.sfx(Sfx::Pick, None);
}
/// The strip's buttons for a frame: whether they were its.
pub fn control(g: &mut Game, c: usize, i: &Input, dt: f32) -> bool {
    let Some(w) = &g.cities[c].works else {
        return false;
    };
    let all = tiles(w);
    let s = &mut g.cities[c].surgeon;
    if s.build || all.is_empty() {
        s.strip = None;
        return false;
    }
    let last = all.len() - 1;
    let Some(mut t) = s.strip else {
        if i.flick == 0 {
            return false;
        }
        // In at the job the cursor's on, or at the end you came from.
        let on = crate::city::on(g, c).map(|p| p.0);
        let is = |t: &Tile| point(g, c, *t).map(|p| p.0) == on && on.is_some();
        let end = if i.flick > 0 { 0 } else { last };
        let n = all.iter().position(is).unwrap_or(end);
        pick(g, c, all[n], n);
        return true;
    };
    // It's done, or gone: the one that's come up in its place.
    match all.iter().position(|a| *a == t.at) {
        Some(n) => t.i = n,
        None => {
            let n = t.i.min(last);
            t = Strip {
                at: all[n],
                i: n,
                held: false,
                press: None,
                drop: None,
            };
        }
    }
    s.strip = Some(t);
    if hypot2(i.thr, i.turn) > LEAN {
        // Off into the city: with a building nobody's begun in hand, or empty-handed.
        s.strip = None;
        match carries(g, c, t.at).filter(|_| t.held) {
            Some(b) => carry(g, c, b, t.i),
            None if i.drop_held => g.cities[c].surgeon.drop_t = -1.,
            None => {}
        }
        return true;
    }
    if i.flick != 0 {
        let to = (t.i as i32 + i.flick).clamp(0, last as i32) as usize;
        match (t.held, t.at) {
            (true, Tile::Job(j)) => {
                let w = g.cities[c].works.as_mut().unwrap();
                if to != t.i && to < w.queue.len() {
                    track::move_to(w, j, to);
                    pick(g, c, t.at, to);
                }
            }
            _ if to != t.i => pick(g, c, all[to], to),
            _ => {}
        }
        return true;
    }
    if i.place {
        t.press = Some(0.);
    }
    if i.next_city {
        t.drop = Some(0.);
    }
    if let Some(p) = &mut t.press {
        *p += dt;
        let (long, up) = (*p >= HOLD, !i.place_held && !i.place);
        if long || up {
            t.press = None;
        }
        if let Tile::Job(j) = t.at {
            if up {
                t.held = !t.held;
                g.sfx(Sfx::Pick, None);
            } else if long {
                t.held = false;
                track::first(g, c, j);
                g.sfx(Sfx::Raise(0.5), None);
            }
        }
    }
    if let Some(p) = &mut t.drop {
        *p += dt;
        let (long, up) = (*p >= DROP, !i.drop_held && !i.next_city);
        if long || up {
            t.drop = None;
        }
        if long {
            // (let go before B does anything else)
            g.cities[c].surgeon.drop_t = -1.;
            t.held = false;
            match t.at {
                Tile::Job(j) => track::take_off(g, c, j),
                Tile::Stay => g.cities[c].works.as_mut().unwrap().stay = None,
            }
            g.sfx(Sfx::Cut, None);
        } else if up && t.held {
            t.held = false;
        } else if up {
            g.cities[c].surgeon.strip = None;
            return true;
        }
    }
    g.cities[c].surgeon.strip = Some(t);
    true
}
/// Building `b`, not begun, comes off the line into your hand.
fn carry(g: &mut Game, c: usize, b: usize, i: usize) {
    let bd = &g.cities[c].buildings[b];
    let it = Carry {
        kind: bd.kind,
        pos: bd.pos,
        yaw: bd.yaw,
        i,
    };
    track::take_off(g, c, Job::Build(b));
    let s = &mut g.cities[c].surgeon;
    (s.build, s.tool, s.choice, s.from) = (true, Tool::Place, it.kind, None);
    s.carry = Some(it);
}
/// Put down as job `j`: it's where it was in the line, and picked there.
pub fn put_down(g: &mut Game, c: usize, j: Job) {
    let Some(it) = g.cities[c].surgeon.carry.take() else {
        return;
    };
    let w = g.cities[c].works.as_mut().unwrap();
    track::move_to(w, j, it.i);
    g.cities[c].surgeon.build = false;
    pick(g, c, Tile::Job(j), it.i);
}
/// One in hand that was dropped instead (or something else was taken up) goes back where it was.
pub fn put_back(g: &mut Game, c: usize) {
    let s = &g.cities[c].surgeon;
    if s.build && !s.wheel && s.tool == Tool::Place {
        return;
    }
    let Some(it) = g.cities[c].surgeon.carry.take() else {
        return;
    };
    let (kind, pos, yaw) = (it.kind, it.pos, it.yaw);
    crate::print::place(g, c, Plan::Spot { kind, pos, yaw });
    let b = g.cities[c].buildings.len() - 1;
    let w = g.cities[c].works.as_mut().unwrap();
    track::move_to(w, Job::Build(b), it.i);
}
