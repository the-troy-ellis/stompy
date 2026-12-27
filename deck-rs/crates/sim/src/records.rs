//! What you've done, for the Hall of Legends (docs/specs/29-legends.md): six records, each worked
//! out from a battle once it's over, and the odd things the tiny robots count, as they happen.
//! Nothing here changes a fight.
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

/// The odd things the tiny robots keep count of, on little signs. To add one: a line here and in
/// `ALL`, its key, its name (`data/names.rs`), and an `odd` where it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Odd {
    /// Shut down from the heat.
    Naps,
    /// Punches that hit only air.
    Air,
    /// The longest on your back before you got up (s).
    Lie,
    /// Tiny robots you squashed, whosever.
    Small,
    /// Your feet put down.
    Steps,
    /// Cheers, in the hall.
    Cheers,
}
impl Odd {
    /// (New ones go on the end: each one's sign has its own spot.)
    pub const ALL: [Odd; 6] = [
        Odd::Naps,
        Odd::Air,
        Odd::Lie,
        Odd::Small,
        Odd::Steps,
        Odd::Cheers,
    ];
    pub const N: usize = Odd::ALL.len();
    pub fn i(self) -> usize {
        Odd::ALL.iter().position(|&o| o == self).unwrap()
    }
    /// Its name in the hall's file: never changed.
    pub fn key(self) -> &'static str {
        match self {
            Odd::Naps => "naps",
            Odd::Air => "air",
            Odd::Lie => "lie",
            Odd::Small => "small",
            Odd::Steps => "steps",
            Odd::Cheers => "cheers",
        }
    }
    /// Counted for ever, or only the most at once.
    fn adds(self) -> bool {
        self != Odd::Lie
    }
}
/// How much of each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Odds(pub [f64; Odd::N]);
impl Odds {
    pub fn get(&self, o: Odd) -> f64 {
        self.0[o.i()]
    }
    pub fn note(&mut self, o: Odd, v: f64) {
        let n = &mut self.0[o.i()];
        *n = if o.adds() { *n + v } else { n.max(v) };
    }
    /// Another lot put with these.
    pub fn bank(&mut self, more: Odds) {
        for o in Odd::ALL {
            self.note(o, more.get(o));
        }
    }
}
/// `id` did one of them: counted if that's you, in it.
pub fn odd(g: &mut Game, id: MechId, o: Odd, v: f32) {
    if id == g.player && g.seat == Seat::Mech {
        g.odds.note(o, v as f64);
    }
}
