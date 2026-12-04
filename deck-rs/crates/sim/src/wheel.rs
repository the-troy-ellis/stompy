//! The surgeon's wheel (docs/specs/16-city-menus.md; the owner, 2026-12-04, of four mockups: "A",
//! the wheel round the gaze). Hold Y and it opens; the right stick (or the mouse) points at a
//! slice; let go and what it points at is in hand (`Surgeon::build`, `Surgeon::choice`): the
//! plan stands at the gaze and goes with it, A places it, B drops it. STEP IN steps into the
//! demigod nearest the gaze as you let go. Slices for what isn't there yet stay dim.
//!
//! It works whichever way DEVELOPER's BUILDING is set: on AUTO the city also queues what it needs
//! itself, after what you've placed (`print::auto` waits while anything is waiting).
use crate::city;
use crate::data::*;
use crate::feel::feel;
use crate::game::*;
use crate::math::*;
use crate::print::{self, Kind};

/// What a slice does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slice {
    Home,
    Temple,
    StepIn,
    /// Not there yet: dim.
    Orders,
    Ember,
}
/// The slices, clockwise from the top.
pub const SLICES: [Slice; 5] = [
    Slice::Home,
    Slice::Temple,
    Slice::StepIn,
    Slice::Orders,
    Slice::Ember,
];
/// How far the stick (or the mouse's pointer) must lean before it points at a slice.
pub const POINT_DEAD: f32 = 0.5;
/// How far a radian of the mouse moves the pointer (it's kept within 1).
const MOUSE_K: f32 = 4.;

impl Slice {
    /// Whether it does anything here and now.
    pub fn live(self, g: &Game, c: usize) -> bool {
        match self {
            Slice::Home => print::plan(g, c, Kind::Home, g.cities[c].surgeon.gaze).is_some(),
            Slice::Temple => print::temple(g, c).is_none(),
            Slice::StepIn => !city::in_range(g).is_empty(),
            Slice::Orders | Slice::Ember => false,
        }
    }
    /// What it places, if it places.
    pub fn kind(self) -> Option<Kind> {
        match self {
            Slice::Home => Some(Kind::Home),
            Slice::Temple => Some(Kind::Temple),
            _ => None,
        }
    }
}
/// The slice a pointer (`x` right, `y` up) points at, if it leans far enough: slice 0 at the top,
/// then clockwise.
pub fn slice_at(x: f32, y: f32) -> Option<usize> {
    if !(hypot2(x, y) >= POINT_DEAD) {
        return None;
    }
    let n = SLICES.len() as f32;
    let a = x.atan2(y).rem_euclid(TAU);
    Some(((a / (TAU / n)).round() as usize) % SLICES.len())
}

/// The wheel's presses up at city `c`'s surgeon. Returns whether it took the input (the right
/// stick picks while the wheel is open, so it doesn't turn the view; B drops what's in hand
/// rather than going to the next city).
pub fn control(g: &mut Game, c: usize, i: &Input) -> bool {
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
        let at = slice_at(i.px, i.py).or_else(|| slice_at(s.point.0, s.point.1));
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
        let slice = SLICES[s.slice];
        if !slice.live(g, c) {
            g.sfx(Sfx::Place(false), None);
            return true;
        }
        if let Some(kind) = slice.kind() {
            let s = &mut g.cities[c].surgeon;
            (s.build, s.choice) = (true, kind);
            g.sfx(Sfx::Pick, None);
        } else if slice == Slice::StepIn {
            let pick = g.cities[c]
                .surgeon
                .pick
                .filter(|&m| city::can_step_in(g, m));
            if let Some(m) = pick.or_else(|| city::in_range(g).first().copied()) {
                city::step_in(g, m);
            }
        }
        return true;
    }
    if !g.cities[c].surgeon.build {
        return false;
    }
    if i.next_city {
        g.cities[c].surgeon.build = false;
        g.sfx(Sfx::Pick, None);
        return true;
    }
    if i.place {
        let s = &g.cities[c].surgeon;
        let (kind, at) = (s.choice, s.gaze);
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
