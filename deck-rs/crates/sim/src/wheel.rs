//! The surgeon's wheel (docs/specs/16-city-menus.md; the owner, 2026-12-04, of four mockups: "A",
//! the wheel round the gaze). Hold Y and it opens; the left stick (or the mouse) points at a
//! slice; let go and what it points at is in hand (`Surgeon::build`, `Surgeon::choice`): the
//! plan stands at the cursor and goes with it, A places it, B drops it. STEP IN steps into the
//! body the cursor is on, or the nearest to it, as you let go. Slices for what isn't there yet
//! stay dim.
//!
//! It works whichever way DEVELOPER's BUILDING is set: on AUTO the city also queues what it needs
//! itself, after what you've placed (`print::auto` waits while anything is waiting).
use crate::city;
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::print::{self, Kind};
use crate::track::{self, Job, Point};
use crate::works::{self, Tool};

/// What a slice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slice {
    Home,
    Temple,
    StepIn,
    /// Not there yet: dim.
    Orders,
    Ember,
    /// A factory city's (docs/specs/27-the-factory-city.md).
    Pipe,
    Track,
    /// A shop, whichever was last in hand: the bumpers flick through them.
    Shop,
    Post,
    Stay,
}
/// The slices, clockwise from the top.
pub const SLICES: [Slice; 5] = [
    Slice::Home,
    Slice::Temple,
    Slice::StepIn,
    Slice::Orders,
    Slice::Ember,
];
/// A factory city's.
pub const WORKS: [Slice; 6] = [
    Slice::Pipe,
    Slice::Track,
    Slice::Home,
    Slice::Shop,
    Slice::Post,
    Slice::Stay,
];
/// The shops, as the bumpers flick through them.
pub const SHOPS: [Kind; 3] = [Kind::Legs, Kind::Body, Kind::Guns];
/// A held this long puts a job first; B held this long takes something away (s).
pub const HOLD: f32 = 0.4;
pub const DROP: f32 = 0.6;
/// How far the stick moves from how it leant as the wheel opened before it points.
const MOVED: f32 = 0.35;
/// The slices of city `c`'s wheel.
pub fn slices(g: &Game, c: usize) -> &'static [Slice] {
    if g.cities[c].works.is_some() {
        &WORKS
    } else {
        &SLICES
    }
}
/// How far the stick (or the mouse's pointer) must lean before it points at a slice.
pub const POINT_DEAD: f32 = 0.5;
/// How far a radian of the mouse moves the pointer (it's kept within 1).
const MOUSE_K: f32 = 4.;

impl Slice {
    /// Whether it does anything here and now.
    pub fn live(self, g: &Game, c: usize) -> bool {
        match self {
            Slice::Home if g.cities[c].works.is_none() => {
                print::plan(g, c, Kind::Home, g.cities[c].surgeon.cursor).is_some()
            }
            Slice::Temple => print::temple(g, c).is_none(),
            Slice::StepIn => city::nearest_body(g).is_some(),
            Slice::Orders | Slice::Ember => false,
            _ => true,
        }
    }
    /// What it places, if it places.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Slice::Home => Some(Kind::Home),
            Slice::Temple => Some(Kind::Temple),
            Slice::Post => Some(Kind::Post),
            _ => None,
        }
    }
}
/// The slice a pointer (`x` right, `y` up) points at, if it leans far enough: slice 0 at the top,
/// then clockwise.
pub fn slice_at(x: f32, y: f32) -> Option<usize> {
    slice_of(SLICES.len(), x, y)
}
/// The same, on a wheel of `n`.
pub fn slice_of(n: usize, x: f32, y: f32) -> Option<usize> {
    if !(hypot2(x, y) >= POINT_DEAD) {
        return None;
    }
    let a = x.atan2(y).rem_euclid(TAU);
    Some(((a / (TAU / n as f32)).round() as usize) % n)
}

/// The wheel's presses up at city `c`'s surgeon. Returns whether it took the input (the left
/// stick picks while the wheel is open, so it doesn't move the cursor; B drops what's in hand
/// rather than going to the next city).
pub fn control(g: &mut Game, c: usize, i: &Input, dt: f32) -> bool {
    let on = slices(g, c);
    crate::strip::put_back(g, c);
    if i.wheel {
        g.cities[c].surgeon.strip = None;
        let s = &mut g.cities[c].surgeon;
        if !s.wheel {
            s.wheel = true;
            s.point = (0., 0.);
            (s.leant, s.spent) = (Some((i.px, i.py)), true);
            g.sfx(Sfx::Pick, None);
        }
        let s = &mut g.cities[c].surgeon;
        // The stick points; the mouse moves a pointer from the middle.
        let (mx, my) = (
            s.point.0 - i.twist_by * MOUSE_K,
            s.point.1 + i.pitch_by * MOUSE_K,
        );
        let m = hypot2(mx, my).max(1.);
        s.point = (mx / m, my / m);
        // (as it leant when the wheel opened, it was moving the cursor, not pointing)
        if s.leant
            .is_some_and(|l| hypot2(i.px - l.0, i.py - l.1) > MOVED)
        {
            s.leant = None;
        }
        let stick = if s.leant.is_some() {
            None
        } else {
            slice_of(on.len(), i.px, i.py)
        };
        let at = stick.or_else(|| slice_of(on.len(), s.point.0, s.point.1));
        if let Some(k) = at.filter(|&k| k != s.slice) {
            s.slice = k;
            g.sfx(Sfx::Pick, None);
        }
        return true;
    }
    if g.cities[c].surgeon.wheel {
        // Let go: what it points at is in hand, or done.
        let s = &mut g.cities[c].surgeon;
        s.wheel = false;
        let slice = on[s.slice.min(on.len() - 1)];
        if !slice.live(g, c) {
            g.sfx(Sfx::Place(false), None);
            return true;
        }
        let shop = g.cities[c].surgeon.shop;
        let kind = slice
            .kind()
            .or_else(|| (slice == Slice::Shop).then_some(shop));
        if let Some(kind) = kind {
            let s = &mut g.cities[c].surgeon;
            (s.build, s.choice, s.tool, s.from) = (true, kind, Tool::Place, None);
            g.sfx(Sfx::Pick, None);
        } else if let Some(tool) = match slice {
            Slice::Pipe => Some(Tool::Pipe),
            Slice::Track => Some(Tool::Track),
            Slice::Stay => Some(Tool::Stay),
            _ => None,
        } {
            let s = &mut g.cities[c].surgeon;
            (s.build, s.tool, s.from) = (true, tool, None);
            g.sfx(Sfx::Pick, None);
        } else if slice == Slice::StepIn {
            if let Some(b) = city::nearest_body(g) {
                city::enter(g, b);
            }
        }
        return true;
    }
    if g.cities[c].works.is_some() {
        return in_works(g, c, i, dt);
    }
    if !g.cities[c].surgeon.build {
        return false;
    }
    if i.next_city {
        let s = &mut g.cities[c].surgeon;
        s.build = false;
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if i.place {
        let s = &g.cities[c].surgeon;
        let (kind, at) = (s.choice, s.cursor);
        match print::plan(g, c, kind, at) {
            Some(p) => {
                print::place(g, c, p);
                let at = print::plan_pos(g, c, p);
                g.sfx(Sfx::Place(true), Some(at));
                feel(g, Feel::Place, None, 1., 0., None, None);
                // A temple placed: nothing more of it to place.
                if kind == Kind::Temple {
                    g.cities[c].surgeon.build = false;
                }
            }
            None => g.sfx(Sfx::Place(false), None),
        }
        return true;
    }
    false
}

/// A and B up at a factory city (docs/specs/27-the-factory-city.md). With something in hand, A
/// places it, last in the queue, and B puts it down (pipe or track under way stops there first).
/// With nothing in hand, A on something broken queues it, and on a job takes it off; B held takes
/// away what's there. A held on puts what it's on first.
fn in_works(g: &mut Game, c: usize, i: &Input, dt: f32) -> bool {
    if crate::strip::control(g, c, i, dt) {
        return true;
    }
    let build = g.cities[c].surgeon.build;
    let s = &mut g.cities[c].surgeon;
    if build && i.flick != 0 && s.tool == Tool::Place {
        if let Some(k) = SHOPS.iter().position(|&k| k == s.choice) {
            let n = SHOPS.len() as i32;
            s.choice = SHOPS[(k as i32 + i.flick).rem_euclid(n) as usize];
            s.shop = s.choice;
            g.sfx(Sfx::Pick, None);
        }
    }
    held(g, c, i, dt);
    if build && i.next_city {
        let s = &mut g.cities[c].surgeon;
        s.build = s.from.take().is_some();
        s.drop_t = -1.; // (held on, it takes nothing away)
        g.sfx(Sfx::Pick, None);
    } else if i.place {
        let at = if build { put(g, c) } else { press(g, c) };
        g.sfx(Sfx::Place(at.is_some()), at);
        if at.is_some() {
            feel(g, Feel::Place, None, 1., 0., None, None);
        }
    }
    true
}
/// What's in hand put down where the cursor is. Where, if it could be.
fn put(g: &mut Game, c: usize) -> Option<V3> {
    let s = &g.cities[c].surgeon;
    let (at, tool, kind) = (s.cursor, s.tool, s.choice);
    let was = g.cities[c].works.as_ref()?.queue.len();
    let mut job = None;
    match tool {
        Tool::Pipe if !works::press_pipe(g, c) => return None,
        Tool::Track if !works::press_track(g, c) => return None,
        Tool::Pipe | Tool::Track => {}
        Tool::Stay => {
            let (.., p) = track::start_at(g, c, at)?;
            let p = v3(p.x, g.ter.height(p.x, p.z), p.z);
            g.cities[c].works.as_mut()?.stay = Some(p);
            g.cities[c].surgeon.build = false; // (there's only one)
        }
        Tool::Place => {
            let p = print::plan(g, c, kind, at)?;
            print::place(g, c, p);
            if let print::Plan::Storey { b } = p {
                job = Some(Job::Build(b));
            }
        }
    }
    let q = &g.cities[c].works.as_ref()?.queue;
    let job = job.or_else(|| q.last().copied().filter(|_| q.len() > was));
    let s = &mut g.cities[c].surgeon;
    if s.carry.is_some() {
        if let Some(j) = job {
            crate::strip::put_down(g, c, j);
        }
        return Some(at);
    }
    (s.press, s.press_t) = (job.map(|j| (j, false)), 0.);
    Some(at)
}
/// A with nothing in hand: STAY HERE taken away; something to do queued; or, on a job, what
/// letting go will take off.
fn press(g: &mut Game, c: usize) -> Option<V3> {
    let (p, at) = city::on(g, c)?;
    if p == Point::Stay {
        g.cities[c].works.as_mut()?.stay = None;
        return Some(at);
    }
    let j = track::job_on(g, c, p)?;
    let w = g.cities[c].works.as_mut()?;
    let had = w.queue.contains(&j);
    track::push(w, j);
    let s = &mut g.cities[c].surgeon;
    (s.press, s.press_t) = (Some((j, had)), 0.);
    Some(at)
}
/// A and B held, and let go.
fn held(g: &mut Game, c: usize, i: &Input, dt: f32) {
    let s = &mut g.cities[c].surgeon;
    if let Some((j, had)) = s.press {
        s.press_t += dt;
        if !i.place_held && !i.place {
            s.press = None;
            if had {
                track::take_off(g, c, j);
                g.sfx(Sfx::Cut, None);
            }
        } else if s.press_t >= HOLD {
            s.press = None;
            track::first(g, c, j);
            g.sfx(Sfx::Raise(0.5), None);
        }
    }
    let gone = if i.drop_held && !g.cities[c].surgeon.build {
        city::on(g, c).and_then(|p| track::removable(g, c, p.0))
    } else {
        None
    };
    let s = &mut g.cities[c].surgeon;
    let Some(gone) = gone.filter(|_| s.drop_t >= 0.) else {
        // (one a hold: let go, and hold again for the next)
        if !i.drop_held {
            s.drop_t = 0.;
        }
        return;
    };
    s.drop_t += dt;
    if s.drop_t >= DROP {
        s.drop_t = -1.;
        works::remove(g, c, gone);
        feel(g, Feel::Place, None, 1., 0., None, None);
    }
}
