//! The digger's camera (docs/specs/09-ground.md, part 4): third person. On the surface it trails
//! behind and above; underground it sits its full distance behind it, back along the way it came,
//! through ground or not (the owner, 2026-12-02: it got stuck inside the digger's body when it
//! was pulled in short of the ground in the way; "Its on if the camera goes through the walls of
//! the tunnel, just have line of sight to the digger dithered": the scene dithers the ground
//! between it and the digger away). It looks the way the sim's
//! `cam_yaw` says (the stick steers relative to it); the right stick swings it round; the
//! ground's thunks shake it. Speed is felt: the faster, the wider the view and the further back
//! it hangs, with a tremble flat out; in a tube it banks with the digger's swing up the wall.
//! Underground it looks down at 45° (`HIGH_BACK`), unless DEVELOPER's TUNNEL VIEW says
//! otherwise (`TunnelView`). Past its top speed on the gyro, it shakes harder and widens more.
use crate::scene::Cam;
use stompy_sim::digger::{overspeed, Digger, Phase};
use stompy_sim::math::*;
use stompy_sim::Game;

/// How far behind and how high on the surface; how far back along the tunnel underground.
const BACK: f32 = 16.;
const UP: f32 = 6.5;
const TUNNEL_BACK: f32 = 10.;
/// At full speed: how much further back on the surface, how much wider the view (from 1.15
/// radians), and how much of the swing up a tube's wall the view banks with (at most 0.9).
const SPEED_BACK: f32 = 5.;
/// Underground, looking down from above (the owner, 2026-12-04, of the view over a tunnel's
/// mouth: "The camera angle helps because you can see where the tunnel is going relative to the
/// surface and other tunnels"): this far from it, this steeply down, and never less than
/// `HIGH_CLEAR` over the ground's top, so it sees the surface too (`TunnelView`).
const HIGH_BACK: f32 = 18.;
const HIGH_PITCH: f32 = std::f32::consts::FRAC_PI_4;
const HIGH_CLEAR: f32 = 3.;
const HIGH_AHEAD: f32 = 6.;
const SPEED_FOV: f32 = 0.35;
/// Past its top on the gyro, flat out (`overspeed`): this much more tremble (m) and this much
/// wider again (radians).
const OVER_SHAKE: f32 = 0.22;
const OVER_FOV: f32 = 0.18;
const BANK: f32 = 0.6;

/// Where it looks from underground (DEVELOPER's TUNNEL VIEW).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum TunnelView {
    /// Down at 45°, but never under `HIGH_CLEAR` over the ground's top: deeper down, from right
    /// over the surface, more steeply.
    Above,
    /// Down at 45° at any depth (the owner, 2026-12-04: "Lets add the 45 always as a developer
    /// mode"): deep down, it's in the ground, the ground between hatched. The default (the
    /// owner, 2026-12-05: "Oh yeah 45 is definitely the way to go").
    #[default]
    At45,
    /// Back along its tunnel, as it was.
    Behind,
}
impl TunnelView {
    pub const ALL: [TunnelView; 3] = [TunnelView::Above, TunnelView::At45, TunnelView::Behind];
}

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
    /// Where it looks from underground.
    pub view: TunnelView,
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
        // Underground: straight behind, its full distance, through ground if the tunnel bends
        // (the ground in the way is dithered).
        let from = d.pos + v3(0., g.dig_opts.tunnel_r * 0.3, 0.);
        // Back the way the tunnel came (it slopes where it dug up or down), the more the more
        // the trail behind is that way; else level (eased between, not switched: bug 10).
        let dir = match d.trail.iter().rev().find(|p| (**p - d.pos).len() > 6.) {
            Some(p) => {
                let t = (*p - d.pos).norm();
                let w = clamp((t.dot(back * -1.) - 0.3) / 0.4, 0., 1.);
                (back * -(1. - w) + t * w).norm()
            }
            None => back * -1.,
        };
        let low = self.view == TunnelView::Behind;
        let deep_eye = if low {
            from + dir * TUNNEL_BACK
        } else {
            // Back the way it looks and up; above, over the ground's top.
            let e = d.pos - back * (HIGH_BACK * HIGH_PITCH.cos())
                + v3(0., HIGH_BACK * HIGH_PITCH.sin(), 0.);
            match self.view {
                TunnelView::Above => v3(e.x, e.y.max(g.ter.height(e.x, e.z) + HIGH_CLEAR), e.z),
                _ => e,
            }
        };
        // A fork ahead: it looks a little toward the way on its line takes it, more the nearer.
        let look = match d.fork {
            Some(f) if f.dist < 24. => {
                let k = 0.4 * (1. - f.dist / 24.);
                (d.fwd() * (1. - k) + f.way * k).norm()
            }
            _ => d.fwd(),
        };
        let deep_at = d.pos + look * if low { 4. } else { HIGH_AHEAD };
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
            clamp(-d.bank * BANK, -0.9, 0.9) * if low { 1. } else { 0.3 }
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
