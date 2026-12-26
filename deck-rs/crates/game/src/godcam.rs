//! The view from a surgeon (docs/specs/13-furnace-and-surgeon.md): up and back from the cursor,
//! looking down on it, turned and zoomed by the right stick (`Surgeon::look`, `Surgeon::zoom`). It
//! glides after the cursor rather than sitting on it; going over to another city it flies there.
//! Something big landing shakes it (the sim's `shake`). With a building in hand to place, it
//! glides round to straight down over the cursor, the way it faces at the screen's top (the owner,
//! 2026-12-05: "for the building placement part the camera should be top down. For the rest i
//! like the angle"), and back when it's placed or put down.
use crate::scene::Cam;
use stompy_sim::math::*;
use stompy_sim::Game;

/// Near and far: how far back from the cursor (m) and how high over it.
const BACK: [f32; 2] = [48., 150.];
const UP: [f32; 2] = [20., 75.];
/// How fast it catches the cursor up (a share a second), and turns with the look.
const FOLLOW: f32 = 5.;
/// How far the view sits to the cursor's left, a share of its distance from it (the owner,
/// 2026-12-04: "keep camera at 2/3 always").
const THIRD: f32 = 0.275;
const TURN: f32 = 6.;
/// Placing: how high over the cursor, near and far (m), and how fast it glides between the two
/// views (a share a second).
const TOP: [f32; 2] = [60., 170.];
const TOP_RATE: f32 = 4.;

#[derive(Default)]
pub struct GodCam {
    at: V3,
    yaw: f32,
    zoom: f32,
    /// How far round to straight down it is: 0 the usual angle, 1 placing.
    top: f32,
    live: bool,
}
impl GodCam {
    pub fn reset(&mut self) {
        self.live = false;
    }
    pub fn update(&mut self, g: &Game, c: usize, dt: f32) -> Cam {
        let cr = &g.cities[c].surgeon;
        // A little over the cursor, so what's built there stands in the middle of the view.
        let focus = cr.cursor + v3(0., 4., 0.);
        let placing = cr.build && !cr.wheel;
        if !self.live {
            (self.at, self.yaw, self.zoom, self.live) = (focus, cr.look, cr.zoom, true);
            self.top = if placing { 1. } else { 0. };
        }
        let want = if placing { 1. } else { 0. };
        self.top += (want - self.top) * (TOP_RATE * dt).min(1.);
        let k = (FOLLOW * dt).min(1.);
        self.at = self.at + (focus - self.at) * k;
        let dy = wrap_pi(cr.look - self.yaw);
        self.yaw += dy * (TURN * dt).min(1.);
        self.zoom += (cr.zoom - self.zoom) * (TURN * dt).min(1.);
        // Placing: straight down from on high (a hair back, so the way it faces stays up).
        let t = smooth(self.top);
        let high = lerp(TOP[0], TOP[1], self.zoom);
        let back = lerp(lerp(BACK[0], BACK[1], self.zoom), high * 0.02, t);
        let up = lerp(lerp(UP[0], UP[1], self.zoom), high, t);
        let f = v3(self.yaw.sin(), 0., self.yaw.cos());
        // The cursor on the right third of the view, the left two thirds left for the menus
        // (docs/specs/16-city-menus.md): eye and aim shifted to its left, by a share of how far
        // off the view is.
        // (a factory city has no menus: in the middle)
        let third = if g.cities[c].works.is_some() {
            0.
        } else {
            THIRD
        };
        let side = v3(f.z, 0., -f.x) * (third * (back * back + up * up).sqrt());
        let mut eye = self.at - f * back + v3(0., up, 0.) + side;
        // Never under the ground on a hillside.
        let floor = g.ter.height(eye.x, eye.z) + 6.;
        eye.y = eye.y.max(floor);
        let sh = g.shake;
        let t = g.time * 37.;
        let jig = v3(t.sin(), (t * 1.3).cos(), (t * 0.7).sin()) * (sh * 0.6);
        Cam {
            eye: eye + jig,
            at: self.at + side + jig * 0.5,
            fov: 0.95,
            roll: 0.,
        }
    }
    pub fn yaw(&self) -> f32 {
        self.yaw
    }
}
fn wrap_pi(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    let mut a = a % t;
    if a > t / 2. {
        a -= t;
    } else if a < -t / 2. {
        a += t;
    }
    a
}
