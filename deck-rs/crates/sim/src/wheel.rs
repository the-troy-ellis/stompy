//! The surgeon's wheel (docs/specs/16-city-menus.md; the owner, 2026-12-04, of four mockups: "A",
//! the wheel round the gaze). Hold Y and it opens; the right stick (or the mouse) points at a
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
    Legs,
    Body,
    Guns,
    Post,
    Remove,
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
pub const WORKS: [Slice; 7] = [
    Slice::Pipe,
    Slice::Home,
    Slice::Legs,
    Slice::Body,
    Slice::Guns,
    Slice::Post,
    Slice::Remove,
];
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
            Slice::Legs => Some(Kind::Legs),
            Slice::Body => Some(Kind::Body),
            Slice::Guns => Some(Kind::Guns),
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

/// The wheel's presses up at city `c`'s surgeon. Returns whether it took the input (the right
/// stick picks while the wheel is open, so it doesn't turn the view; B drops what's in hand
/// rather than going to the next city).
pub fn control(g: &mut Game, c: usize, i: &Input) -> bool {
    let on = slices(g, c);
    if i.wheel {
        let s = &mut g.cities[c].surgeon;
        if !s.wheel {
            s.wheel = true;
            s.point = (0., 0.);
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
        let at =
            slice_of(on.len(), i.px, i.py).or_else(|| slice_of(on.len(), s.point.0, s.point.1));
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
        if let Some(kind) = slice.kind() {
            let s = &mut g.cities[c].surgeon;
            (s.build, s.choice, s.tool, s.from) = (true, kind, Tool::Place, None);
            g.sfx(Sfx::Pick, None);
        } else if let Some(tool) = match slice {
            Slice::Pipe => Some(Tool::Pipe),
            Slice::Remove => Some(Tool::Remove),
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
    if !g.cities[c].surgeon.build {
        return false;
    }
    if i.next_city {
        // (pipe under way stops there first)
        let s = &mut g.cities[c].surgeon;
        s.build = s.from.take().is_some();
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if i.place && g.cities[c].surgeon.tool != Tool::Place {
        let s = &g.cities[c].surgeon;
        let (at, tool) = (s.cursor, s.tool);
        let did = match tool {
            Tool::Pipe => works::press_pipe(g, c),
            _ => {
                let r = lerp(city::SNAP[0], city::SNAP[1], s.zoom);
                let what = works::removable(g, c, at, r);
                if let Some((what, _)) = what {
                    works::remove(g, c, what);
                }
                what.is_some()
            }
        };
        g.sfx(Sfx::Place(did), did.then_some(at));
        if did {
            feel(g, Feel::Place, None, 1., 0., None, None);
        }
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
