//! One model drawn by itself, small and plainly lit, and read back: what a page printed in dots
//! is made from (docs/specs/28-printed-in-dots.md). It's drawn where a frame is about to be
//! cleared, so nobody sees it, and it leaves the match's own drawing as it was.
use super::*;
use crate::dots::FAR;

/// What came back, top row first: the colours, and how far off each pixel is (m; past
/// `dots::FAR`, nothing there).
pub struct Shot {
    pub w: usize,
    pub h: usize,
    pub rgb: Vec<u8>,
    pub far: Vec<f32>,
}
const NEAR: f32 = 0.5;
const PAST: f32 = 2000.;
const _: () = assert!(FAR < PAST);
impl Scene {
    /// Demigod `id` of `g`, from `cam`.
    pub fn shoot(&mut self, gl: &mut Gl, g: &Game, id: MechId, cam: &Cam, w: i32, h: i32) -> Shot {
        // Its own springs and faces, not those of whoever has its number in the match.
        let kept = (
            std::mem::take(&mut self.anims),
            std::mem::take(&mut self.rags),
            std::mem::take(&mut self.faces),
        );
        self.alone(gl, cam, w, h);
        self.draw_mech(gl, g, id, false);
        self.flush(gl);
        (self.anims, self.rags, self.faces) = kept;
        self.shot(gl, w, h)
    }
    /// A tiny robot of `shape` in its `frame`'s pose, `pose` on top, `yaw` round from facing the camera.
    pub fn shoot_bot(
        &mut self,
        gl: &mut Gl,
        (shape, frame): (usize, crate::models::BotPose),
        pose: &M4,
        yaw: f32,
        w: i32,
        h: i32,
    ) -> Shot {
        use crate::models::{cultist_posed, cultist_pupils};
        let cam = Cam {
            eye: v3(0., 1.3, 6.),
            at: v3(0., 0.65, 0.),
            fov: 0.36,
            roll: 0.,
        };
        self.alone(gl, &cam, w, h);
        let mesh = cultist_posed(shape, crate::look::paint(0), frame).upload(gl);
        let m = M4::ry(yaw) * *pose;
        gl.mode(Mode::Lit);
        gl.draw_plain(&mesh, &m);
        gl.free(mesh);
        for p in cultist_pupils(shape) {
            self.batch.fx(Fx::Disc, true, &(m * p), PUPIL, 1.);
        }
        self.flush(gl);
        self.shot(gl, w, h)
    }
    /// A bare frame seen from `cam`: no sky, no fog, no dither, lit from over the camera's
    /// shoulder.
    fn alone(&mut self, gl: &mut Gl, cam: &Cam, w: i32, h: i32) {
        let dir = (cam.at - cam.eye).norm();
        let right = dir.cross(v3(0., 1., 0.)).norm();
        let up = right.cross(dir);
        (self.eye, self.look, self.right, self.up) = (cam.eye, dir, right, up);
        let vp =
            M4::persp(cam.fov, w as f32 / h as f32, NEAR, PAST) * M4::look_at(cam.eye, cam.at, up);
        let light = (right * -0.45 + up * 0.8 - dir * 0.55).norm();
        gl.inside(false);
        gl.begin(w, h, [0.; 3]);
        gl.camera(&vp, cam.eye);
        gl.light([light.x, light.y, light.z], [1.; 3], [0.; 3], 1e5, 2e5);
        gl.look(0, &[[0.; 3]; crate::look::RAMP], [0., 1., 1.]);
        gl.world(false);
        gl.depth(true, true);
        gl.mode(Mode::Lit);
    }
    fn shot(&self, gl: &Gl, w: i32, h: i32) -> Shot {
        Shot {
            w: w as usize,
            h: h as usize,
            rgb: gl.read_pixels(w, h),
            far: gl.read_far(w, h, NEAR, PAST),
        }
    }
}
