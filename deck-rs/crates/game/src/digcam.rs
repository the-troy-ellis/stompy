//! The digger's camera (docs/specs/09-ground.md, part 4): third person. On the surface it trails
//! behind and above; underground it sits behind it inside the tunnel, which is open space, pulled
//! in short of any ground in the way, so it sees the digger ahead. It looks the way the sim's
//! `cam_yaw` says (the stick steers relative to it); the right stick swings it round; the
//! ground's thunks shake it. Speed is felt: the faster, the wider the view and the further back
//! it hangs, with a tremble flat out; in a tube it banks with the digger's swing up the wall.
use crate::scene::Cam;
use stompy_sim::digger::{Digger, Phase};
use stompy_sim::math::*;
use stompy_sim::Game;

/// How far behind and how high on the surface; how far back along the tunnel underground.
const BACK: f32 = 16.;
const UP: f32 = 6.5;
const TUNNEL_BACK: f32 = 10.;
/// At full speed: how much further back on the surface, how much wider the view (from 1.15
/// radians), and how much of the swing up a tube's wall the view banks with (at most 0.9).
const SPEED_BACK: f32 = 5.;
const SPEED_FOV: f32 = 0.35;
const BANK: f32 = 0.6;

#[derive(Default)]
pub struct DigCam {
    pub eye: V3,
    pub at: V3,
    fov: f32,
    roll: f32,
    ready: bool,
}
impl DigCam {
    /// Where it looks from and at this frame, eased after the digger.
    pub fn update(&mut self, g: &Game, d: &Digger, dt: f32) -> Cam {
        let yaw = d.cam_yaw;
        // How fast, as a share of its top speed where it is.
        let rush = clamp(d.vel.len() / if d.in_tube > 0. { 42. } else { 32. }, 0., 1.);
        let back = v3(yaw.sin(), 0., yaw.cos());
        let (eye, at, k) = if d.phase == Phase::Under || d.roofed(g) {
            // Inside the tunnel (boring, or rolling along one): straight behind, pulled in short
            // of the first ground in the way, so it stays in the open space round the digger.
            let from = d.pos + v3(0., g.dig_opts.tunnel_r * 0.3, 0.);
            // Back the way the tunnel came (it slopes where it dug up or down), if the trail
            // behind is that way; else level.
            let trail = d.trail.iter().rev().find(|p| (**p - d.pos).len() > 6.);
            let dir = match trail {
                Some(p) if (*p - d.pos).norm().dot(back * -1.) > 0.5 => (*p - d.pos).norm(),
                _ => back * -1.,
            };
            let mut eye = from;
            let mut t = 0.;
            while t < TUNNEL_BACK {
                t += 0.5;
                let p = from + dir * t;
                if g.ter.solid(p + v3(0., 0.6, 0.)) || g.ter.solid(p - v3(0., 0.6, 0.)) {
                    break;
                }
                eye = from + dir * (t - 0.4).max(0.);
            }
            // A fork ahead: it looks a little toward the way on its line takes it, more the nearer.
            let look = match d.fork {
                Some(f) if f.dist < 24. => {
                    let k = 0.4 * (1. - f.dist / 24.);
                    (d.fwd() * (1. - k) + f.way * k).norm()
                }
                _ => d.fwd(),
            };
            (eye, d.pos + look * 4., 8.)
        } else {
            let want = d.pos - back * (BACK + SPEED_BACK * rush) + v3(0., UP - 1.5 * rush, 0.);
            let floor = g.ter.height(want.x, want.z) + 2.;
            (
                v3(want.x, want.y.max(floor), want.z),
                d.pos + v3(0., 1.5, 0.),
                5.,
            )
        };
        let fov = 1.15 + SPEED_FOV * rush * rush;
        let roll = if d.in_tube > 0. {
            // Up its left wall, its "up" leans right, toward the tube's middle: so does the view.
            clamp(-d.bank * BANK, -0.9, 0.9)
        } else {
            // Leaning into a curve on the gyro, the view leans a little with it.
            d.lean * 0.35
        };
        if !self.ready {
            (self.eye, self.at, self.fov, self.ready) = (eye, at, fov, true);
        }
        let t = (k * dt).min(1.);
        self.eye = self.eye + (eye - self.eye) * t;
        self.at = self.at + (at - self.at) * (t * 1.5).min(1.);
        self.fov += (fov - self.fov) * (3. * dt).min(1.);
        self.roll += (roll - self.roll) * (6. * dt).min(1.);
        // The thunks: a drop and a shake; flat out, a tremble.
        let s = g.shake * 0.35 + rush.powi(3) * 0.06;
        let j = |f: f32| (g.time * f).sin() * s;
        let eye = self.eye + v3(j(71.), j(83.) - g.kick * 0.6, j(67.));
        Cam {
            eye,
            at: self.at,
            fov: self.fov,
            roll: self.roll,
        }
    }
    /// The way it looks (for the ears).
    pub fn yaw(&self) -> f32 {
        let d = self.at - self.eye;
        d.x.atan2(d.z)
    }
}
