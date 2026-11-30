//! The digger's camera (docs/specs/09-ground.md, part 4): third person. On the surface it trails
//! behind and above; underground it follows inside the tunnel just bored, which is open space,
//! so it sees the digger ahead. The right stick swings it round; the ground's thunks shake it.
use crate::scene::Cam;
use stompy_sim::digger::{Digger, Phase, R};
use stompy_sim::math::*;
use stompy_sim::Game;

/// How far behind and how high on the surface; how far back along the tunnel underground.
const BACK: f32 = 16.;
const UP: f32 = 6.5;
const TUNNEL_BACK: f32 = 10.;

#[derive(Default)]
pub struct DigCam {
    pub eye: V3,
    pub at: V3,
    ready: bool,
}
impl DigCam {
    /// Where it looks from and at this frame, eased after the digger.
    pub fn update(&mut self, g: &Game, d: &Digger, dt: f32) -> Cam {
        let yaw = d.heading + d.look;
        let back = v3(yaw.sin(), 0., yaw.cos());
        let (eye, at, k) = if d.phase == Phase::Under {
            // Back along the trail, inside the tunnel.
            let mut q = d.pos;
            let mut left = TUNNEL_BACK;
            for p in d.trail.iter().rev() {
                let l = (*p - q).len();
                if l >= left {
                    q = q + (*p - q) * (left / l);
                    left = 0.;
                    break;
                }
                left -= l;
                q = *p;
            }
            if left > 0. {
                q = d.pos - back * TUNNEL_BACK; // not far enough bored yet: straight behind
            }
            (q + v3(0., R * 0.35, 0.), d.pos + d.fwd() * 4., 8.)
        } else {
            let want = d.pos - back * BACK + v3(0., UP, 0.);
            let floor = g.ter.height(want.x, want.z) + 2.;
            (
                v3(want.x, want.y.max(floor), want.z),
                d.pos + v3(0., 1.5, 0.),
                5.,
            )
        };
        if !self.ready {
            (self.eye, self.at, self.ready) = (eye, at, true);
        }
        let t = (k * dt).min(1.);
        self.eye = self.eye + (eye - self.eye) * t;
        self.at = self.at + (at - self.at) * (t * 1.5).min(1.);
        // The thunks: a drop and a shake.
        let s = g.shake * 0.35;
        let j = |f: f32| (g.time * f).sin() * s;
        let eye = self.eye + v3(j(71.), j(83.) - g.kick * 0.6, j(67.));
        Cam {
            eye,
            at: self.at,
            fov: 1.15,
        }
    }
    /// The way it looks (for the ears).
    pub fn yaw(&self) -> f32 {
        let d = self.at - self.eye;
        d.x.atan2(d.z)
    }
}
