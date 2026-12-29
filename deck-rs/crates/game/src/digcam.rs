//! The digger's camera (docs/specs/09-ground.md, part 4): third person. On the surface it trails
//! behind and above; underground it sits its full distance behind it, back along the way it came,
//! through ground or not (the owner, 2026-12-02: it got stuck inside the digger's body when it
//! was pulled in short of the ground in the way; "Its on if the camera goes through the walls of
//! the tunnel, just have line of sight to the digger dithered": the scene dithers the ground
//! between it and the digger away). It looks the way the sim's
//! `cam_yaw` says (the stick steers relative to it); the right stick swings it round; the
//! ground's thunks shake it. Speed is felt: the faster, the wider the view and the further back
//! it hangs, with a tremble flat out; in a tube it banks with the digger's swing up the wall.
//! Underground it looks down at 45° (`HIGH_BACK`), at any depth (the owner, 2026-12-05: "Oh yeah
//! 45 is definitely the way to go"). Past its top speed on the gyro, it shakes harder and widens
//! more.
use crate::scene::Cam;
use stompy_sim::digger::{overspeed, Digger, Phase};
use stompy_sim::math::*;
use stompy_sim::Game;

/// How far behind and how high on the surface.
const BACK: f32 = 16.;
const UP: f32 = 6.5;
/// At full speed: how much further back on the surface, how much wider the view (from 1.15
/// radians), and how much of the swing up a tube's wall the view banks with (at most 0.9).
const SPEED_BACK: f32 = 5.;
/// Underground, looking down from above (the owner, 2026-12-04, of the view over a tunnel's
/// mouth: "The camera angle helps because you can see where the tunnel is going relative to the
/// surface and other tunnels"): this far from it, this steeply down.
const HIGH_BACK: f32 = 18.;
const HIGH_PITCH: f32 = std::f32::consts::FRAC_PI_4;
const HIGH_AHEAD: f32 = 6.;
const SPEED_FOV: f32 = 0.35;
/// Past its top on the gyro, flat out (`overspeed`): this much more tremble (m) and this much
/// wider again (radians).
const OVER_SHAKE: f32 = 0.1;
const OVER_FOV: f32 = 0.12;
const BANK: f32 = 0.6;

#[derive(Default)]
pub struct DigCam {
    pub eye: V3,
    pub at: V3,
    fov: f32,
    roll: f32,
    /// How far into its tunnel placement it is, 0 (out in the open) to 1: it eases between the
    /// two, so a mouth or a thin roof that comes and goes doesn't jump it (bug 10).
    under: f32,
    ready: bool,
}
impl DigCam {
    /// Where it looks from and at this frame, eased after the digger.
    pub fn update(&mut self, g: &Game, d: &Digger, dt: f32) -> Cam {
        let yaw = d.cam_yaw;
        // How fast, as a share of its top speed where it is.
        let rush = clamp(d.vel.len() / if d.in_tube > 0. { 42. } else { 32. }, 0., 1.);
        let over = overspeed(g, d);
        let back = v3(yaw.sin(), 0., yaw.cos());
        // Underground (boring, or rolling along a tunnel): the sim's camera says the same.
        let tunnel = d.phase == Phase::Under || d.in_tube > 0. || d.roofed(g);
        // Underground: back the way it looks and up, through the ground (it's dithered away).
        let deep_eye = d.pos - back * (HIGH_BACK * HIGH_PITCH.cos())
            + v3(0., HIGH_BACK * HIGH_PITCH.sin(), 0.);
        // A fork ahead: it looks a little toward the way on its line takes it, more the nearer.
        let look = match d.fork {
            Some(f) if f.dist < 24. => {
                let k = 0.4 * (1. - f.dist / 24.);
                (d.fwd() * (1. - k) + f.way * k).norm()
            }
            _ => d.fwd(),
        };
        let deep_at = d.pos + look * HIGH_AHEAD;
        // Out in the open: behind and above.
        let want = d.pos - back * (BACK + SPEED_BACK * rush) + v3(0., UP - 1.5 * rush, 0.);
        let floor = g.ter.height(want.x, want.z) + 2.;
        let open_eye = v3(want.x, want.y.max(floor), want.z);
        let open_at = d.pos + v3(0., 1.5, 0.);
        let to = if tunnel { 1. } else { 0. };
        if !self.ready {
            self.under = to;
        }
        self.under += clamp(to - self.under, -4. * dt, 4. * dt);
        let u = self.under;
        let (eye, at, k) = (
            open_eye + (deep_eye - open_eye) * u,
            open_at + (deep_at - open_at) * u,
            5. + 3. * u,
        );
        let fov = 1.15 + SPEED_FOV * rush * rush + OVER_FOV * over;
        let roll = if d.in_tube > 0. {
            // Up its left wall, its "up" leans right, toward the tube's middle: so does the view.
            // From above, only a little: the ground's top stays level.
            clamp(-d.bank * BANK, -0.9, 0.9) * 0.3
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
        // The thunks: a drop and a shake; flat out, a tremble; past it on the gyro, a shudder.
        let s = g.shake * 0.35 + rush.powi(3) * 0.06 + over * over * OVER_SHAKE;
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
