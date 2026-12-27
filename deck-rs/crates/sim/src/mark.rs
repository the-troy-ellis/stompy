//! What's pointed out, and so glows (docs/specs/25-the-glow.md): up at a surgeon, the body you'd
//! step into; in the demo, whatever its line is about; and the furnace you're working at, filling
//! with how far along it is.
use crate::city::{self, Body};
use crate::game::*;
use crate::{raid, tour};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thing {
    Mech(MechId),
    Digger,
    Chunk(usize),
    /// A city's furnace; its surgeon, the column and the head on it.
    Furnace(usize),
    Surgeon(usize),
    /// City `.0`'s building `.1`.
    Building(usize, usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub thing: Thing,
    /// It pulses: go to this. Steady: this is the one you have.
    pub beat: bool,
    /// How far along, 0 to 1: the glow stands this high up it.
    pub fill: Option<f32>,
}

/// Everything that glows now, each thing once.
pub fn marks(g: &Game) -> Vec<Mark> {
    let mut all: Vec<Mark> = vec![];
    if g.state != State::Play || g.watching() {
        return all;
    }
    if let Some((c, k)) = raid::progress(g) {
        all.push(Mark {
            thing: Thing::Furnace(c),
            beat: false,
            fill: Some(k),
        });
    }
    if let Some(s) = g.surgeon().map(|c| &g.cities[c].surgeon) {
        let pick = city::nearest_body(g).filter(|_| !s.build && !s.wheel);
        // In a factory city, what the cursor is on; B held, how near it is to being gone.
        let c = g.surgeon().unwrap_or(0);
        let going = (s.drop_t > 0.).then(|| (s.drop_t / crate::wheel::DROP).min(1.));
        if let Some((crate::track::Point::Surgeon, _)) = city::on(g, c) {
            all.push(Mark {
                thing: Thing::Surgeon(c),
                beat: false,
                fill: None,
            });
        }
        // (not the temple: the glow would hide what's on its bed)
        let glows = |b: &usize| g.cities[c].buildings[*b].kind != crate::print::Kind::Temple;
        all.extend(crate::works::under(g, c).filter(glows).map(|b| Mark {
            thing: Thing::Building(c, b),
            beat: false,
            fill: going,
        }));
        all.extend(pick.map(|b| Mark {
            thing: match b {
                Body::Mech(id) => Thing::Mech(id),
                Body::Digger => Thing::Digger,
            },
            beat: false,
            fill: None,
        }));
    }
    if let Some(thing) = tour::thing(g) {
        match all.iter_mut().find(|m| m.thing == thing) {
            // (already filling: that says enough)
            Some(m) => m.beat = m.fill.is_none(),
            None => all.push(Mark {
                thing,
                beat: true,
                fill: None,
            }),
        }
    }
    all
}
