//! What you did, for the picture your city prints of it (docs/specs/28-printed-in-dots.md): each
//! foe you brought down and how, the biggest of them, and which city prints it, feeling how.
//! Nothing here changes a fight.
use crate::data::Ch;
use crate::game::*;
use crate::mood::Heart;

/// The biggest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Deed {
    /// Landed on a foe.
    Stomp,
    /// The OOPS BUTTON.
    Light,
    Punch,
    Shot,
    /// Lost, and fell, with nothing to show for it.
    Lost,
    /// Nothing much.
    Walk,
}
impl Deed {
    pub const ALL: [Deed; 6] = [
        Deed::Stomp,
        Deed::Light,
        Deed::Punch,
        Deed::Shot,
        Deed::Lost,
        Deed::Walk,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Did {
    pub deed: Deed,
    /// Who to.
    pub foe: Option<Ch>,
    pub at: f32,
}
/// How the city printing it feels about you.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feeling {
    Devoted,
    AtEase,
    Afraid,
    Apathetic,
}
impl Feeling {
    pub const ALL: [Feeling; 4] = [
        Feeling::Devoted,
        Feeling::AtEase,
        Feeling::Afraid,
        Feeling::Apathetic,
    ];
}
/// The two of you as you stood when you did it, for its legend (docs/specs/29-legends.md).
#[derive(Clone, Debug)]
pub struct Moment {
    pub did: Did,
    pub you: Mech,
    pub foe: Mech,
    pub frame: u64,
}
/// You, from inside, brought down foe `id`, which stood as `stood`.
pub fn felled(g: &mut Game, id: MechId, how: Option<HitBy>, stood: Mech) {
    if g.away() || g.mechs[id].team == g.p().team {
        return;
    }
    let deed = match how {
        Some(HitBy::Stomp) => Deed::Stomp,
        Some(HitBy::Punch) => Deed::Punch,
        None => Deed::Shot,
    };
    let (foe, at) = (Some(g.mechs[id].key()), g.time);
    let did = Did { deed, foe, at };
    g.deeds.push(did);
    // Only the one that would be printed is kept (stomps and punches, while it's a trial).
    let kept = g.moment.as_ref().map(|m| m.did.deed);
    if matches!(deed, Deed::Stomp | Deed::Punch) && kept.is_none_or(|k| deed <= k) {
        g.moment = Some(Box::new(Moment {
            did,
            you: g.p().clone(),
            foe: stood,
            frame: g.frame,
        }));
    }
}
/// The moment of the one to print, if it was kept.
pub fn moment(g: &Game) -> Option<&Moment> {
    let did = best(g);
    g.moment.as_deref().filter(|m| m.did == did)
}
/// How many of the same foe you brought down the same way as `d`.
pub fn times(g: &Game, d: &Did) -> usize {
    let same = |o: &&Did| (o.deed, o.foe) == (d.deed, d.foe);
    g.deeds.iter().filter(same).count()
}
/// The last one was the OOPS BUTTON's doing.
pub fn by_light(g: &mut Game) {
    let now = g.time;
    if let Some(d) = g.deeds.last_mut().filter(|d| d.at == now) {
        d.deed = Deed::Light;
    }
}
/// The one to print: the biggest, the latest of two alike.
pub fn best(g: &Game) -> Did {
    let lost = matches!(g.state, State::Over | State::Debrief) && !g.won;
    let nothing = Did {
        deed: if lost { Deed::Lost } else { Deed::Walk },
        foe: None,
        at: g.time,
    };
    // (`min_by_key` keeps the first of equals, so from the latest back)
    g.deeds
        .iter()
        .rev()
        .min_by_key(|d| d.deed)
        .copied()
        .unwrap_or(nothing)
}
/// The city that prints it: your nearest, however far off.
pub fn printer(g: &Game) -> Option<usize> {
    crate::city::nearest(g, g.p().team, crate::digger::here(g))
}
/// How it feels about you. With none left, how the last you lost felt when you lost it; with no
/// cities at all, nobody feels anything special.
pub fn feeling(g: &Game) -> Feeling {
    match printer(g) {
        Some(c) => feeling_of(g, c),
        None => g.last_felt.unwrap_or(Feeling::AtEase),
    }
}
pub fn feeling_of(g: &Game, c: usize) -> Feeling {
    let mood = &g.crowd.camps[g.cities[c].camp].mood;
    match mood.heart {
        _ if mood.afraid => Feeling::Afraid,
        Heart::Devoted => Feeling::Devoted,
        Heart::AtEase => Feeling::AtEase,
        Heart::Apathetic => Feeling::Apathetic,
    }
}
