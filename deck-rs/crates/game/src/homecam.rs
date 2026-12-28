//! The view of your demigod at home (docs/specs/30-outside-at-home.md): from behind it and a
//! little over, swung round by the right stick (`stroll::Stroll::yaw`, `tilt`), nearer while
//! zoomed. Coming out, it slides back out of its head; going in, back into it; an iris shuts and
//! opens over the moment between (`iris`). It hangs on behind like something with weight, dips at
//! each footfall and shakes with what shakes you. What's built between it and your demigod is
//! dithered away (`Scene::see_through`), so it never has to jump in to dodge a wall; only the
//! ground pulls it in.
use crate::scene::Cam;
use stompy_sim::math::*;
use stompy_sim::stroll::IN_T;
use stompy_sim::Game;

/// How far off it hangs, in its demigod's heights; zoomed; and how high up the body it looks.
const OFF: f32 = 2.75;
const OFF_NEAR: f32 = 1.5;
const LOOK_AT: f32 = 0.78;
/// Where it starts, just clear of the back of its head, and how long it takes to slide out (s).
const HEAD: f32 = 0.7;
const OUT_T: f32 = 1.5;
/// The iris: shut this long after you ask to go out, in the eye still; open again outside; and
/// going in, shut by the time it's at the head, then open in the cockpit.
const SHUT: f32 = 0.13;
const OPEN: f32 = 0.35;
const RUSH: f32 = 0.2;
const FOV: f32 = 0.95;

#[derive(Default)]
pub struct HomeCam {
    at: V3,
    off: f32,
    zoom: f32,
    dip: f32,
    live: bool,
}
impl HomeCam {
    /// From where, this frame; none, from its eye.
    pub fn update(&mut self, g: &Game, dt: f32) -> Option<Cam> {
        let (s, p) = (&g.stroll, g.p());
        // (stepping in from a surgeon at home, you're out from the start: no eye to come out of)
        let from_eye = s.on && s.t < SHUT && !self.live && !s.cut;
        if from_eye || !(s.on || s.t < RUSH && self.live) {
            *self = HomeCam::default();
            return None;
        }
        let tall = p.geo.height * p.ch.scale;
        let focus = p.pos() + v3(0., tall * LOOK_AT, 0.);
        let zoom = if g.zoom { 1. } else { 0. };
        if !self.live {
            (self.at, self.zoom, self.dip) = (focus, zoom, 0.);
            self.off = HEAD * tall;
            self.live = true;
        }
        // Across it hangs on behind; up and down it's slower, so its bob isn't the view's.
        let k = (7. * dt).min(1.);
        self.at.x += (focus.x - self.at.x) * k;
        self.at.z += (focus.z - self.at.z) * k;
        self.at.y += (focus.y - self.at.y) * (4. * dt).min(1.);
        self.zoom += (zoom - self.zoom) * (6. * dt).min(1.);
        let full = lerp(OFF, OFF_NEAR, self.zoom) * tall;
        let want = if s.on {
            lerp(HEAD * tall, full, smooth((s.t - SHUT) / OUT_T))
        } else {
            lerp(self.off, HEAD * tall, smooth(s.t / RUSH))
        };
        let back = v3(
            -s.yaw.sin() * s.tilt.cos(),
            s.tilt.sin(),
            -s.yaw.cos() * s.tilt.cos(),
        );
        // The ground in the way pulls it in at once, and lets it out again slowly.
        let hit = g.ter.ray(self.at, back, want + 1.5);
        let room = hit.map_or(want, |t| (t - 1.5).max(HEAD * tall));
        self.off = if room < self.off {
            room
        } else {
            self.off + (room - self.off) * (5. * dt).min(1.)
        };
        // A footfall dips it, by how heavy it is.
        self.dip += (g.kick * 0.22 - self.dip) * (18. * dt).min(1.);
        let sh = g.shake * 0.25;
        let j = |f: f32| (g.time * f).sin() * sh;
        let jig = v3(j(71.), j(83.) - self.dip, j(67.));
        let mut eye = self.at + back * self.off;
        eye.y = eye.y.max(g.ter.height(eye.x, eye.z) + 1.2);
        Some(Cam {
            eye: eye + jig,
            at: self.at + jig * 0.6,
            fov: FOV,
            roll: 0.,
        })
    }
}
/// How far open the iris is (1 all the way, 0 shut), going out or in.
pub fn iris(g: &Game) -> f32 {
    let s = &g.stroll;
    if s.cut || !(s.on || s.t < IN_T + OPEN) {
        return 1.;
    }
    let (shut, t) = (if s.on { SHUT } else { RUSH }, s.t);
    if t < shut {
        1. - smooth(t / shut)
    } else {
        smooth((t - shut) / OPEN)
    }
}
