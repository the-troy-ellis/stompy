//! The Hall of Legends as a place (docs/specs/29-legends.md, part 3): where everything in it is,
//! the tiny robot you are there, and the others. Nothing here draws or reads a pad, so it's
//! tested. Its own frame: your demigod stands at 0 on its step, facing +z, the great eye on the
//! wall behind it; the hall runs from there along +z to the door you come in by.
use crate::hall::{Place, WAYS};
use stompy_sim::data::*;
use stompy_sim::deeds::Deed;
use stompy_sim::math::*;
use stompy_sim::records::{Odd, Odds};

use stompy_sim::rng::Rng;

/// Half as wide as it is (m), how high, where the wall behind the eye is, and the door's.
pub const HALF: f32 = 13.;
pub const HIGH: f32 = 28.;
pub const BACK: f32 = -13.;
pub const DOOR: f32 = 128.;
/// The step your demigod's on: how far across from its middle, and how high.
pub const STEP_R: f32 = 9.;
pub const STEP_H: f32 = 0.7;
/// A bay for each foe: the nearest one's middle, and from one to the next. The records are
/// before them.
pub const BAY0: f32 = 29.5;
pub const BAY: f32 = 17.;
pub const BOARD_Z: f32 = 12.5;
/// A page on the wall: a dot is this big (m).
pub const DOT: f32 = 0.053;
/// The great eye: where, and how big.
pub const EYE: V3 = V3 {
    x: 0.,
    y: 20.5,
    z: BACK + 1.6,
};
pub const EYE_R: f32 = 5.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Place(Place),
    /// Half of the records.
    Board(usize),
    /// One of the odd things the tiny robots count.
    Sign(Odd),
}
/// One page on a wall: its middle, the way it faces, and its up.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub what: What,
    pub c: V3,
    pub n: V3,
    pub u: V3,
    /// How big a dot of it is (m).
    pub dot: f32,
}
impl Panel {
    /// How big it is next to a page of the walls.
    pub fn size(&self) -> f32 {
        self.dot / DOT
    }
    /// Its right, as you face it.
    pub fn right(&self) -> V3 {
        (-self.n).cross(self.u)
    }
    /// The page's own dots (x right, y down) onto the wall, `out` m off it.
    pub fn frame(&self, out: f32) -> M4 {
        let (r, u, o) = (self.right() * self.dot, self.u * self.dot, self.n * out);
        let o = self.c + o - r * (crate::dots::W as f32 / 2.) + u * (crate::dots::H as f32 / 2.);
        M4::t(o.x, o.y, o.z) * M4::basis(r, -u, self.n)
    }
}
/// Every page there is a place for. Down one side the foes stood on, the OOPS BUTTON's over
/// them; down the other the punched, and the shot over them.
pub fn panels() -> Vec<Panel> {
    let wall = |what, side: f32, z: f32, y: f32, lean: f32| {
        let (s, c) = lean.sin_cos();
        let off = 0.35 + 4.3 * s;
        Panel {
            what,
            c: v3(side * (HALF - off), y, z),
            n: v3(-side * c, -s, 0.),
            u: v3(-side * s, c, 0.),
            dot: DOT,
        }
    };
    let mut all = vec![];
    for (k, &foe) in MECH_ORDER.iter().enumerate() {
        // (the first by the door)
        let z = BAY0 + (MECH_ORDER.len() - 1 - k) as f32 * BAY;
        for way in WAYS {
            let side = if matches!(way, Deed::Stomp | Deed::Light) {
                -1.
            } else {
                1.
            };
            let (y, lean) = if matches!(way, Deed::Stomp | Deed::Punch) {
                (6.2, 0.05)
            } else {
                (16.8, 0.3)
            };
            all.push(wall(What::Place(Place::Foe(foe, way)), side, z, y, lean));
        }
    }
    for k in 0..2 {
        let side = [-1., 1.][k];
        all.push(wall(What::Board(k), side, BOARD_Z, 6.2, 0.05));
    }
    let (s, c) = 0.15f32.sin_cos();
    all.push(Panel {
        what: What::Place(Place::Door),
        c: v3(0., 9.6, DOOR - 1.),
        n: v3(0., -s, -c),
        u: v3(0., c, -s),
        dot: DOT,
    });
    all
}
/// The ribs between the bays, where each is: the one past the records first.
pub fn ribs() -> impl Iterator<Item = f32> {
    let bays = (0..=MECH_ORDER.len()).map(|k| BAY0 + (k as f32 - 0.5) * BAY);
    std::iter::once(BOARD_Z - 8.8).chain(bays)
}
/// The ribs' feet: how far in from the wall they reach, and how wide they are.
pub const RIB_IN: f32 = 1.7;
/// The little signs, for what's been counted at all: each on the foot of a rib, at a tiny robot's
/// height, always the same one, and no two of the first few near each other.
pub fn signs(odds: &Odds) -> Vec<Panel> {
    let ribs: Vec<f32> = ribs().collect();
    let done = |o: &Odd| odds.get(*o) > 0.;
    let all = Odd::ALL.into_iter().filter(done);
    all.map(|o| {
        // (five along each time, and the other side: all sixteen before any's used twice)
        let k = 6 + o.i() * 5;
        let side = if o.i() % 2 == 0 { 1. } else { -1. };
        Panel {
            what: What::Sign(o),
            c: v3(side * (HALF - RIB_IN - 0.07), 1.25, ribs[k % ribs.len()]),
            n: v3(-side, 0., 0.),
            u: v3(0., 1., 0.),
            dot: 0.0064,
        }
    })
    .collect()
}
/// Which of them you're looking at from `eye` along `dir`: the one most in the middle, the near
/// ones first.
pub fn looked_at(panels: &[Panel], eye: V3, dir: V3) -> Option<usize> {
    let off = |p: &Panel| {
        let to = p.c - eye;
        let d = to.len();
        let faces = p.n.dot(-to) > 0.;
        let a = clamp(to.norm().dot(dir), -1., 1.).acos();
        // (a page that fills your eyes is looked at from its edge too)
        let a = (a - (4. * p.size() / d.max(1.)).atan()).max(0.);
        let near = if p.size() < 1. { 9. } else { 45. };
        (faces && d < near && a < 0.18).then_some(a + d * 0.006)
    };
    let each = panels.iter().enumerate();
    each.filter_map(|(k, p)| Some((k, off(p)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|b| b.0)
}

/// Full tilt (m/s): quick little steps, and no weight at all.
pub const SPEED: f32 = 6.5;
/// A cheer lasts this long (s), and goes round the hall this fast (m/s).
pub const CHEER: f32 = 1.1;
const CHEER_SPEED: f32 = 24.;
const CHEER_FAR: f32 = 60.;
/// How near you come before one shuffles over.
const ROOM: f32 = 1.7;

/// You.
#[derive(Clone, Debug)]
pub struct You {
    pub pos: V3,
    pub heading: f32,
    pub walked: f32,
    /// The way you're looking.
    pub yaw: f32,
    pub pitch: f32,
    pub cheer: f32,
    speed: f32,
}
/// What the sticks ask, each -1 to 1: ahead, and to the left; and the look, radians this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sticks {
    pub ahead: f32,
    pub left: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub cheer: bool,
}
impl Default for You {
    fn default() -> You {
        You {
            pos: v3(0., 0., DOOR - 7.),
            heading: PI,
            walked: 0.,
            yaw: PI,
            pitch: 0.16,
            cheer: 0.,
            speed: 0.,
        }
    }
}
/// Kept inside the walls and off your demigod's step.
fn inside(p: V3) -> V3 {
    let mut p = v3(
        clamp(p.x, -HALF + 1.9, HALF - 1.9),
        0.,
        clamp(p.z, BACK + 2.5, DOOR - 1.6),
    );
    let (r, d) = (STEP_R + 0.7, hypot2(p.x, p.z));
    if d < r {
        let k = r / d.max(1e-3);
        (p.x, p.z) = (p.x * k, p.z * k);
    }
    p
}
impl You {
    pub fn step(&mut self, s: &Sticks, dt: f32) {
        self.yaw = wrap(self.yaw + s.yaw);
        self.pitch = clamp(self.pitch + s.pitch, -0.35, 1.15);
        self.cheer = (self.cheer - dt).max(0.);
        if s.cheer && self.cheer <= 0. {
            self.cheer = CHEER;
        }
        let tilt = hypot2(s.ahead, s.left).min(1.);
        self.speed += (tilt * SPEED - self.speed) * (1. - (-14. * dt).exp());
        if tilt > 0.05 {
            let to = self.yaw + s.left.atan2(s.ahead);
            self.heading = wrap(self.heading + wrap(to - self.heading) * (1. - (-12. * dt).exp()));
        }
        let was = self.pos;
        let go = dir_of(self.heading, 0.) * (self.speed * dt);
        self.pos = inside(self.pos + go);
        self.walked += (self.pos - was).len();
    }
    /// The camera: just behind and low down, so everything's over you.
    pub fn eye(&self) -> (V3, V3) {
        let dir = dir_of(self.yaw, self.pitch);
        let flat = dir_of(self.yaw, 0.);
        let back = 4. - 1.2 * self.pitch.max(0.);
        // (off to one side of you, or you'd stand in front of all you look at)
        let side = flat.cross(v3(0., 1., 0.)) * 1.15;
        let at = self.pos + v3(0., 1.9 - 1.2 * self.pitch.max(0.), 0.) - flat * back + side;
        let e = v3(
            clamp(at.x, -HALF + 0.7, HALF - 0.7),
            at.y.max(0.4),
            clamp(at.z, BACK + 0.7, DOOR - 0.7),
        );
        (e, dir)
    }
}
/// One of the others.
#[derive(Clone, Debug)]
pub struct Bot {
    pub pos: V3,
    pub heading: f32,
    pub walked: f32,
    pub shape: usize,
    /// Going, for its legs.
    pub going: bool,
    /// Bowing to your demigod.
    pub kneels: bool,
    pub cheer: f32,
    /// Leaning back to look up, 0 to 1.
    pub up: f32,
    home: V3,
    face: f32,
    /// Till it fidgets.
    wait: f32,
    /// A cheer on its way to it.
    hears: Option<f32>,
}
/// Who's there: `legends` in each panel's place. More at the places with more, nobody at the
/// bare ones; some always at your demigod's feet.
pub fn others(panels: &[Panel], legends: &[usize], rng: &mut Rng) -> Vec<Bot> {
    let mut all = vec![];
    let mut add = |home: V3, face: f32, kneels: bool, rng: &mut Rng| {
        let home = inside(home);
        all.push(Bot {
            pos: home,
            heading: face,
            walked: 0.,
            shape: (rng.next() * 6.) as usize,
            going: false,
            kneels,
            cheer: 0.,
            up: 0.,
            home,
            face,
            wait: rng.range(1., 9.),
            hears: None,
        })
    };
    for (p, &n) in panels.iter().zip(legends) {
        if let What::Sign(o) = p.what {
            // One reads every other sign, from the side.
            if o.i() % 2 == 0 {
                let at = p.c + p.n * 1.6 + p.right() * 1.3;
                let to = p.c - at;
                add(v3(at.x, 0., at.z), to.x.atan2(to.z), false, rng);
            }
            continue;
        }
        let high = p.c.y > 12.;
        for _ in 0..[0, 1, 2, 3, 3, 4][n.min(5)] {
            // (further off for one that's higher)
            let off = if high {
                rng.range(9., 13.)
            } else {
                rng.range(4.5, 8.)
            };
            let flat = v3(p.n.x, 0., p.n.z).norm();
            let along = p.right() * rng.range(-5., 5.);
            let at = p.c + flat * off + along;
            let to = p.c - at;
            add(v3(at.x, 0., at.z), to.x.atan2(to.z), false, rng);
        }
    }
    for k in 0..5 {
        let a = (k as f32 - 2.) * 0.42 + rng.range(-0.08, 0.08);
        let r = STEP_R + rng.range(1.6, 3.4);
        add(v3(a.sin() * r, 0., a.cos() * r), a + PI, true, rng);
    }
    all
}
/// They mind their own business; look up when you look up; shuffle over when you come close; and
/// when you cheer, so do they, the near ones first.
pub fn mind(bots: &mut [Bot], you: &You, cheered: bool, rng: &mut Rng, dt: f32) {
    for b in bots {
        let gap = v3(b.pos.x - you.pos.x, 0., b.pos.z - you.pos.z);
        let d = gap.len();
        if cheered && d < CHEER_FAR {
            b.hears = Some(d / CHEER_SPEED + rng.range(0.05, 0.25));
        }
        if let Some(t) = &mut b.hears {
            *t -= dt;
            if *t <= 0. {
                (b.hears, b.cheer) = (None, CHEER * rng.range(0.9, 1.5));
            }
        }
        b.cheer = (b.cheer - dt).max(0.);
        b.wait -= dt;
        if b.wait <= 0. {
            // A few steps along, or just a hop at what it sees.
            b.wait = rng.range(3., 11.);
            if !b.kneels && rng.next() < 0.6 {
                let by = v3(rng.range(-2., 2.), 0., rng.range(-2., 2.));
                b.home = inside(b.home + by);
            } else if rng.next() < 0.3 {
                b.cheer = 0.7;
            }
        }
        // Out of your way first, then home.
        let to = if d < ROOM && d > 1e-3 {
            b.pos + gap * (ROOM / d)
        } else {
            b.home
        };
        let go = v3(to.x - b.pos.x, 0., to.z - b.pos.z);
        let far = go.len();
        // (not back into your way)
        let back = (ROOM..ROOM + 0.5).contains(&d) && go.dot(gap) < 0.;
        b.going = far > 0.15 && !back;
        let want = if b.going {
            let v = if d < ROOM { 4.5 } else { 1.8 };
            let was = b.pos;
            b.pos = inside(b.pos + go * ((v * dt).min(far) / far));
            b.walked += (b.pos - was).len();
            go.x.atan2(go.z)
        } else {
            b.face
        };
        b.heading = wrap(b.heading + wrap(want - b.heading) * (1. - (-9. * dt).exp()));
        let up = you.pitch > 0.4 && d < 16. && !b.going && !b.kneels;
        b.up += (up as u8 as f32 - b.up) * (1. - (-6. * dt).exp());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_foe_has_a_place_for_each_way_and_none_overlap() {
        let all = panels();
        assert_eq!(all.len(), 6 * 4 + 2 + 1);
        for (k, p) in all.iter().enumerate() {
            assert!((p.n.len() - 1.).abs() < 1e-4 && p.n.dot(p.u).abs() < 1e-4);
            // Its corners are inside the hall, right way round to someone in the middle.
            let m = p.frame(0.);
            for (x, y) in [(0., 0.), (256., 0.), (0., 160.), (256., 160.)] {
                let c = m.apply(v3(x, y, 0.));
                assert!(c.x.abs() < HALF && c.y > 1. && c.y < HIGH, "{p:?} {c:?}");
                assert!(c.z > BACK && c.z < DOOR, "{p:?} {c:?}");
            }
            let mid = v3(0., 1., p.c.z.min(DOOR - 20.));
            let (l, r) = (m.apply(v3(0., 80., 0.)), m.apply(v3(256., 80., 0.)));
            let right = (p.c - mid).norm().cross(v3(0., 1., 0.));
            assert!((r - l).dot(right) > 0., "{p:?} reads left to right");
            for q in &all[..k] {
                let apart = p.c - q.c;
                let near = apart.z.abs() < 256. * DOT && apart.y.abs() < 160. * DOT;
                assert!(!near || apart.x.abs() > 5., "{p:?} {q:?}");
            }
        }
    }
    #[test]
    fn you_walk_the_length_of_it_and_never_through_anything() {
        let mut you = You::default();
        let dt = 1. / 60.;
        let on = Sticks {
            ahead: 1.,
            ..Default::default()
        };
        let mut t = 0.;
        while you.pos.z > STEP_R + 2. {
            you.step(&on, dt);
            t += dt;
            assert!(t < 25., "a hall you'd cross in under half a minute");
        }
        for k in 0..3000 {
            let left = ((k / 300) % 3) as f32 - 1.;
            let yaw = if k % 500 < 40 { 0.05 } else { 0. };
            let s = Sticks { left, yaw, ..on };
            you.step(&s, dt);
            let p = you.pos;
            assert!(p.x.abs() < HALF - 1. && p.z > BACK && p.z < DOOR);
            assert!(hypot2(p.x, p.z) > STEP_R, "off its step");
            let (eye, _) = you.eye();
            assert!(eye.y > 0.3 && eye.x.abs() < HALF && eye.z < DOOR);
        }
    }
    #[test]
    fn you_look_at_what_youre_facing() {
        let all = panels();
        assert_eq!(
            looked_at(&all, v3(0., 1.6, DOOR - 10.), v3(0., 0., -1.)),
            None
        );
        for (k, p) in all.iter().enumerate() {
            let flat = v3(p.n.x, 0., p.n.z).norm();
            let from = v3(p.c.x, 1.6, p.c.z) + flat * 11.;
            let got = looked_at(&all, from, (p.c - from).norm());
            assert_eq!(got, Some(k), "{p:?}");
        }
    }
    #[test]
    fn a_little_sign_is_only_there_once_theres_something_to_count() {
        let mut odds = Odds::default();
        assert!(signs(&odds).is_empty());
        odds.note(Odd::Steps, 3.);
        let one = signs(&odds);
        assert_eq!(one.len(), 1);
        for o in Odd::ALL {
            odds.note(o, 1.);
        }
        let all = signs(&odds);
        let steps = all.iter().find(|p| p.what == What::Sign(Odd::Steps));
        assert!((steps.unwrap().c - one[0].c).len() < 1e-4, "it stays put");
        let walls = [panels(), all.clone()].concat();
        for (k, p) in all.iter().enumerate() {
            assert!(all[..k].iter().all(|q| (q.c - p.c).len() > 10.), "{p:?}");
            assert!((0.7..1.8).contains(&p.c.y), "at your height");
            // Walked up to and looked at, it's what you're looking at.
            let from = p.c + p.n * 4. + v3(0., 0.6, 0.);
            let got = looked_at(&walls, from, (p.c - from).norm());
            assert_eq!(got, Some(27 + k), "{p:?}");
        }
    }
    #[test]
    fn the_others_stand_where_the_legends_are_and_get_out_of_your_way() {
        let all = panels();
        let mut rng = Rng::new(4);
        let mut n = vec![0; all.len()];
        assert_eq!(
            others(&all, &n, &mut rng).len(),
            5,
            "only the kneeling ones"
        );
        (n[0], n[8]) = (1, 7);
        let mut bots = others(&all, &n, &mut rng);
        assert_eq!(bots.len(), 5 + 1 + 4);
        let you = You {
            pos: bots[0].pos + v3(0.3, 0., 0.),
            ..Default::default()
        };
        for _ in 0..60 {
            mind(&mut bots, &you, false, &mut rng, 1. / 60.);
        }
        assert!((bots[0].pos - you.pos).len() > ROOM - 0.2);
        // A cheer gets to the near one first.
        mind(&mut bots, &you, true, &mut rng, 1. / 60.);
        for _ in 0..25 {
            mind(&mut bots, &you, false, &mut rng, 1. / 60.);
        }
        assert!(bots[0].cheer > 0.);
        assert!(
            bots.iter().filter(|b| b.kneels).all(|b| b.hears.is_none()),
            "too far off"
        );
    }
}
