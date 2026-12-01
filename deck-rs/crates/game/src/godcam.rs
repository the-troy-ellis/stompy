//! The view from a crane (docs/specs/10-city.md): up and back from the hook, looking down on it,
//! turned and zoomed by the right stick (`Crane::look`, `Crane::zoom`). It glides after the hook
//! rather than sitting on it, so the swing shows; going over to another city it flies there. A
//! boulder landing shakes it (the sim's `shake`, from the drop's feel row).
use crate::scene::Cam;
use stompy_sim::math::*;
use stompy_sim::Game;

/// Near and far: how far back from the hook (m) and how high over it.
const BACK: [f32; 2] = [48., 150.];
const UP: [f32; 2] = [20., 75.];
/// How fast it catches the hook up (a share a second), and turns with the look.
const FOLLOW: f32 = 3.;
const TURN: f32 = 6.;

#[derive(Default)]
pub struct GodCam {
    at: V3,
    yaw: f32,
    zoom: f32,
    live: bool,
}
impl GodCam {
    pub fn reset(&mut self) {
        self.live = false;
    }
    pub fn update(&mut self, g: &Game, c: usize, dt: f32) -> Cam {
        let cr = &g.cities[c].crane;
        // Between the hook and the ground under it: the swing reads, the ground stays in view.
        let ground = g.ter.height(cr.hook.x, cr.hook.z);
        let focus = v3(cr.hook.x, (cr.hook.y + ground) * 0.5, cr.hook.z);
        if !self.live {
            (self.at, self.yaw, self.zoom, self.live) = (focus, cr.look, cr.zoom, true);
        }
        let k = (FOLLOW * dt).min(1.);
        self.at = self.at + (focus - self.at) * k;
        let dy = wrap_pi(cr.look - self.yaw);
        self.yaw += dy * (TURN * dt).min(1.);
        self.zoom += (cr.zoom - self.zoom) * (TURN * dt).min(1.);
        let back = lerp(BACK[0], BACK[1], self.zoom);
        let up = lerp(UP[0], UP[1], self.zoom);
        let f = v3(self.yaw.sin(), 0., self.yaw.cos());
        let mut eye = self.at - f * back + v3(0., up, 0.);
        // Never under the ground on a hillside.
        let floor = g.ter.height(eye.x, eye.z) + 6.;
        eye.y = eye.y.max(floor);
        let sh = g.shake;
        let t = g.time * 37.;
        let jig = v3(t.sin(), (t * 1.3).cos(), (t * 0.7).sin()) * (sh * 0.6);
        Cam {
            eye: eye + jig,
            at: self.at + jig * 0.5,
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
