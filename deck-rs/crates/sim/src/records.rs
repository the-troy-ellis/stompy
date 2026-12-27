//! What you've done best, for the end wall of the Hall of Legends (docs/specs/29-legends.md): six
//! records, each worked out from a battle once it's over. Nothing here changes a fight.
use crate::data::Ch;
use crate::deeds::Deed;
use crate::game::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Feat {
    /// How far one hit of yours sent a foe (m).
    Shove,
    /// Foes brought down in one battle.
    Most,
    /// Foes stood on in one battle.
    Stood,
    /// The quickest win against three or more (s).
    Quick,
    /// The most damage taken in a win.
    Hurt,
    /// Every time you ever fell.
    Fell,
}
/// The best so far (none: never done), and who you were when you did it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Record {
    pub best: Option<f32>,
    pub who: Option<Ch>,
}
/// Fewer foes than this and a win's no record for its time.
const A_FIGHT: usize = 3;
impl Feat {
    pub const ALL: [Feat; 6] = [
        Feat::Shove,
        Feat::Most,
        Feat::Stood,
        Feat::Quick,
        Feat::Hurt,
        Feat::Fell,
    ];
    pub fn i(self) -> usize {
        Feat::ALL.iter().position(|&f| f == self).unwrap()
    }
    /// How this battle did at it; none, not at all.
    pub fn of(self, g: &Game) -> Option<f32> {
        let some = |v: f32| (v > 0.).then_some(v);
        match self {
            // (a knock's speed, m/s, as the numbers page has always given it: about how far)
            Feat::Shove => some((g.farthest_shove / 2.5).floor()),
            Feat::Most => some(g.deeds.len() as f32),
            Feat::Stood => {
                let stood = g.deeds.iter().filter(|d| d.deed == Deed::Stomp);
                some(stood.count() as f32)
            }
            Feat::Quick => {
                let foes = g.mechs.iter().filter(|m| m.team != g.p().team).count();
                (g.won && foes >= A_FIGHT).then_some(g.time.floor())
            }
            Feat::Hurt => some(g.stats.taken.floor()).filter(|_| g.won),
            Feat::Fell => some(g.fell as f32),
        }
    }
    /// Whether `new` beats `old`.
    fn beats(self, new: f32, old: f32) -> bool {
        if self == Feat::Quick {
            new < old
        } else {
            new > old
        }
    }
}
/// Puts this battle in the records; what it beat, each with what it was before. (Your falls are
/// only counted: nobody's told.)
pub fn enter(records: &mut [Record; 6], g: &Game) -> Vec<(Feat, Record)> {
    let mut beaten = vec![];
    if g.watching() {
        return beaten;
    }
    for f in Feat::ALL {
        let (Some(new), r) = (f.of(g), &mut records[f.i()]) else {
            continue;
        };
        let was = *r;
        if f == Feat::Fell {
            r.best = Some(was.best.unwrap_or(0.) + new);
            r.who = Some(g.p().key());
        } else if was.best.is_none_or(|old| f.beats(new, old)) {
            *r = Record {
                best: Some(new),
                who: Some(g.p().key()),
            };
            beaten.push((f, was));
        }
    }
    beaten
}
