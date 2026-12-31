//! The demigods' pupils, expressive (the owner, 2026-11-30: "animate the pupils to make them
//! expressive since we have a bit of mood for each mech"). Each mech's face works out its mood
//! the way its cockpit does (`cockpit::mood_for`), from what can be read of it from outside, and
//! its pupils (`models::pupils`) show it: how open they are, how big, where they look, a
//! tremble, and blinks. Drawing only.
use crate::cockpit::{mood_for, squint, Cue, Mood, Reading};
use stompy_sim::data::Ch;
use stompy_sim::math::*;
use stompy_sim::{Game, MechId};

/// What the pupils show this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// How open, top to bottom: 1 as at rest, under 1 a squint, 0 shut (a blink).
    pub open: f32,
    /// How big: under 1 narrowed (focusing, scared), over 1 wide (content, sleepy).
    pub size: f32,
    /// Where they look, -1 to 1 across (toward the mech's left, +x) and up.
    pub dx: f32,
    pub dy: f32,
    /// A tremble, 0 to 1 (close to destroyed, in pain).
    pub shake: f32,
    /// How much they wander on their own (darting, drifting, twitching) when nothing holds
    /// them: 1 at rest, less when busy.
    pub wander: f32,
}
impl Default for Look {
    fn default() -> Look {
        Look {
            open: 1.,
            size: 1.,
            dx: 0.,
            dy: 0.,
            shake: 0.,
            wander: 1.,
        }
    }
}
/// Each mood's look, before the gaze and the heat's squint (subtle, but for pain and being
/// close to destroyed, as the cockpits are).
pub fn look_of(m: Mood) -> Look {
    let l = |open, size, dy, shake, wander| Look {
        open,
        size,
        dx: 0.,
        dy,
        shake,
        wander,
    };
    match m {
        Mood::Relaxed => l(1., 1., 0., 0., 1.),
        // Fighting: a squint, narrowed.
        Mood::Glare => l(0.55, 0.85, 0., 0., 0.2),
        // A lock: focusing, small.
        Mood::Lock => l(0.85, 0.7, 0., 0., 0.3),
        // A beat after a kill: a smile in the eyes, squeezed up from below, wide.
        Mood::Pleased => l(0.55, 1.15, 0.35, 0., 0.6),
        // Standing about: heavy-lidded and drooping, wide.
        Mood::Sleepy => l(0.3, 1.1, -0.5, 0., 0.3),
        // Close to destroyed: wide open, pinpricks, looking up, trembling.
        Mood::Worried => l(1.15, 0.55, 0.25, 1., 0.5),
        // A big hit: clamped nearly shut, shaking.
        Mood::Pain => l(0.12, 0.9, 0., 0.6, 0.),
    }
}

/// How quickly a chassis's pupils move to a new look (a share a second): SLOWPOKE's slow,
/// SKEDADDLE's quick.
fn quickness(ch: Ch) -> f32 {
    match ch {
        Ch::Warden => 2.5,
        Ch::Jackal => 14.,
        Ch::Hopper => 12.,
        _ => 8.,
    }
}

/// One mech's face: what it last showed and what it remembers.
#[derive(Clone, Debug)]
pub struct Face {
    pub look: Look,
    pub mood: Mood,
    last_t: f32,
    /// Seconds standing still, not firing.
    idle: f32,
    /// What its armour added up to last frame, and how long a big hit still shows.
    hp: f32,
    struck: f32,
    /// The time to the next blink, and how far through one it is (0 not blinking).
    next_blink: f32,
    blink: f32,
}
impl Face {
    pub fn new(seed: f32) -> Face {
        Face {
            look: Look::default(),
            mood: Mood::Relaxed,
            last_t: f32::NAN,
            idle: 0.,
            hp: f32::NAN,
            struck: 0.,
            next_blink: 2. + (seed * 7.31).sin().abs() * 3.,
            blink: 0.,
        }
    }
    /// A frame: the mood from the mech (or `forced`, the tools' mockups), and the look easing
    /// toward it.
    pub fn tick(&mut self, g: &Game, id: MechId, seed: f32, forced: Option<Mood>) {
        let m = &g.mechs[id];
        let dt = if self.last_t.is_nan() {
            0.
        } else {
            clamp(g.time - self.last_t, 0., 0.1)
        };
        self.last_t = g.time;
        // What can be read of it from outside, as its cockpit reads its own.
        let attacking =
            (m.flash.frame > 0 && g.frame.saturating_sub(m.flash.frame) < 30) || m.beaming;
        let target = if id == g.player {
            g.target.or(g.aim_mech)
        } else if m.ai.aware {
            m.ai.target
        } else {
            None
        };
        let locked = if id == g.player {
            g.lock
        } else {
            target.is_some()
        };
        let hp: f32 = m.hp.iter().sum();
        if hp < self.hp - 8. || m.stagger > 0. {
            self.struck = 0.5;
        }
        self.hp = hp;
        self.struck = (self.struck - dt).max(0.);
        self.idle = if m.speed.abs() < 0.5 && !attacking {
            self.idle + dt
        } else {
            0.
        };
        let cue = Cue {
            attacking,
            locked,
            since_kill: g.time - m.kill_t,
            idle: self.idle,
            struck: self.struck > 0.,
        };
        let r = Reading::of(m);
        self.mood = forced.unwrap_or_else(|| mood_for(&r, &cue));
        let mut want = look_of(self.mood);
        // The heat squints them, as it does the cockpit's eye.
        want.open *= 1. - squint(r.heat) * 2.;
        // They look at what it's fighting (not dozing or clamped in pain).
        if let (Some(t), false) = (
            target.filter(|t| g.mechs[*t].alive),
            matches!(self.mood, Mood::Sleepy | Mood::Pain),
        ) {
            let to = g.mechs[t].pos() - m.pos();
            let d = to.len().max(1.);
            let yaw = m.view_yaw();
            let across = v3(yaw.cos(), 0., -yaw.sin());
            want.dx = clamp(to.dot(across) / d * 2.5, -1., 1.);
            want.dy = clamp(want.dy + to.y / d * 2., -1., 1.);
        }
        // At home, outside it: they're wide, and on whatever it's looking at, ahead of its head.
        if m.jaunt > 0. {
            want.size *= 1. + 0.15 * m.jaunt;
            want.open = want.open.max(0.8 * m.jaunt);
            if let Some(at) = g.stroll.eye.and_then(stompy_sim::jaunt::Eye::at) {
                let eye = m.pos() + v3(0., m.geo.height * m.ch.scale * 0.8, 0.);
                let (to, yaw) = (at - eye, m.view_yaw());
                let d = to.len().max(1.);
                let across = v3(yaw.cos(), 0., -yaw.sin());
                want.dx = clamp(to.dot(across) / d * 2.5, -1., 1.);
                want.dy = clamp(to.y / d * 2., -1., 1.);
            }
        }
        // Blinks, every few seconds, each its own beat; not in pain.
        self.next_blink -= dt;
        if self.next_blink <= 0. && self.blink <= 0. {
            self.blink = 1e-3;
            self.next_blink = 2.5 + ((g.time + seed) * 3.7).sin().abs() * 3.5;
        }
        if self.blink > 0. {
            self.blink += dt / 0.16;
            if self.blink >= 1. {
                self.blink = 0.;
            }
        }
        if self.mood != Mood::Pain {
            want.open *= 1. - (self.blink * PI).sin().max(0.);
        }
        // Easing toward it, at the chassis's own pace (a blink is always quick).
        let k = (quickness(m.key()) * dt).min(1.);
        let e = |a: f32, b: f32| a + (b - a) * k;
        let l = &mut self.look;
        l.open = if self.blink > 0. {
            want.open
        } else {
            e(l.open, want.open)
        };
        l.size = e(l.size, want.size);
        l.dx = e(l.dx, want.dx);
        l.dy = e(l.dy, want.dy);
        l.shake = e(l.shake, want.shake);
        l.wander = e(l.wander, want.wander);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stompy_sim::data::*;
    use stompy_sim::state::*;
    use stompy_sim::update::update;
    fn game() -> Game {
        let mut g = Game::new(3);
        start_free_play(
            &mut g,
            Biome::Dusk,
            TimeOfDay::Dusk,
            Weather::Clear,
            0,
            3,
            Ch::Kestrel,
            Diff::Normal,
            true,
        );
        g
    }
    fn run(g: &mut Game, f: &mut Face, frames: usize) {
        for _ in 0..frames {
            update(g, &Default::default(), 1. / 60.);
            f.tick(g, g.player, 1., None);
        }
    }
    #[test]
    fn a_face_shows_what_happens_to_it() {
        let mut g = game();
        let mut f = Face::new(1.);
        run(&mut g, &mut f, 30);
        assert_eq!(f.mood, Mood::Relaxed);
        // It looks at what it's fighting: off to its left (+x), its pupils go left.
        let p = g.p().pos();
        let yaw = g.p().view_yaw();
        let at = p + v3(yaw.cos(), 0., -yaw.sin()) * 30. + v3(yaw.sin(), 0., yaw.cos()) * 20.;
        let foe = new_mech(&mut g, Ch::Kestrel, 1, at.x, at.z, 0.).unwrap();
        g.mechs[foe].ai.still = true;
        g.target = Some(foe);
        run(&mut g, &mut f, 40);
        assert!(f.look.dx > 0.3, "looking its way: {}", f.look.dx);
        // A big hit: clamped shut, shaking.
        g.pm().stagger = 0.5;
        run(&mut g, &mut f, 12);
        assert_eq!(f.mood, Mood::Pain);
        assert!(f.look.open < 0.4);
        // Close to destroyed: wide, pinpricks, trembling.
        g.pm().stagger = 0.;
        let t = Sec::T.i();
        g.pm().hp[t] = g.p().max[t] * 0.1;
        run(&mut g, &mut f, 40);
        assert_eq!(f.mood, Mood::Worried);
        assert!(f.look.size < 0.75 && f.look.shake > 0.5);
        // A beat after a kill: pleased.
        g.pm().hp[t] = g.p().max[t];
        g.pm().kill_t = g.time - 1.;
        run(&mut g, &mut f, 20);
        assert_eq!(f.mood, Mood::Pleased);
        // Standing about long enough: sleepy, and it blinks along the way.
        g.target = None;
        g.mechs[foe].alive = false;
        let mut blinked = false;
        for _ in 0..12 * 60 {
            update(&mut g, &Default::default(), 1. / 60.);
            f.tick(&g, g.player, 1., None);
            blinked |= f.look.open < 0.2;
        }
        assert_eq!(f.mood, Mood::Sleepy);
        assert!(blinked, "it blinks");
    }
    #[test]
    fn the_strong_faces_are_strong_and_the_rest_subtle() {
        let rest = look_of(Mood::Relaxed);
        for m in [Mood::Glare, Mood::Lock, Mood::Pleased, Mood::Sleepy] {
            let l = look_of(m);
            assert!(l.open >= 0.3 && l.shake == 0., "{m:?} is subtle");
        }
        assert!(look_of(Mood::Pain).open < 0.2, "pain clamps them");
        assert!(look_of(Mood::Worried).size < 0.6 && look_of(Mood::Worried).shake > 0.5);
        assert_eq!(rest, Look::default());
    }
}
