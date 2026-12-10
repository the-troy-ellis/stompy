//! Drawing the tiny robots and their ore (docs/specs/07-crowd.md).
use super::*;

impl Scene {
    /// The tiny robots (`crowd.rs`; the tools' line-up too): the six shapes in their side's paint
    /// with their teal pupils, bobbing a step every 0.7 m as they walk, leaning in to mine, a
    /// lump of ore held up on the way home, flattened into a pancake of their paint under the
    /// digger. And the ore: a pile at each camp that grows with its count, and a few lumps at
    /// each face the digger cut.
    pub(super) fn draw_bots(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        use stompy_sim::crowd::Job;
        let crowd = &g.crowd;
        if self.mock_crowd.is_empty() && crowd.bots.is_empty() {
            return;
        }
        use crate::models::{bot_frame, cultist_posed, BOT_FRAMES as F, CULTIST_SHAPES as N};
        // Every shape in each side's paint in every frame (its walk, then its cheer), baked.
        let bots = self.bots.take().unwrap_or_else(|| {
            (0..2 * N * F)
                .map(|k| {
                    let (team, shape, frame) = (k / (N * F), (k / F) % N, k % F);
                    cultist_posed(shape, crate::look::paint(team as u8), bot_frame(frame))
                        .upload(gl)
                })
                .collect()
        });
        let rock = PALS[g.biome.i()].rock;
        let ore = [0, 1, 2].map(|k| (rock[k] * 1.4 + 0.12).min(1.));
        const H: f32 = 1.6;
        // Gathered by shape, side and frame, and drawn a batch each (a city can have thousands).
        let mut each: Vec<Vec<f32>> = vec![vec![]; bots.len()];
        let mut draw = |s: &mut Scene, m: M4, shape: usize, team: u8, frame: usize, eyes: bool| {
            if eyes {
                for p in crate::models::cultist_pupils(shape) {
                    s.batch.fx(Fx::Disc, true, &(m * p), PUPIL, 1.);
                }
            }
            let k = (team.min(1) as usize * N + shape % N) * F + frame;
            super::push(&mut each[k], &m, [1., 1., 1.], 0.);
        };
        for &(at, yaw, shape, team, h) in &self.mock_crowd.clone() {
            let m = M4::t(at.x, at.y, at.z) * M4::ry(yaw) * M4::s1(h);
            draw(self, m, shape, team, 0, true);
        }
        for b in &crowd.bots {
            let d = hypot2(b.pos.x - eye.x, b.pos.z - eye.z);
            if d > fog_far.min(220.) {
                continue;
            }
            let base = M4::t(b.pos.x, b.pos.y, b.pos.z) * M4::ry(b.heading);
            let shape = b.shape as usize;
            match b.job {
                Job::Flat => {
                    // A pancake of its paint, lying where it was.
                    let m = base * M4::s(H * 1.35, H * 0.1, H * 1.35);
                    draw(self, m, shape, b.team, 0, false);
                }
                _ => {
                    // Its walk frame by how far it's walked (its feet keep pace with the
                    // ground), a little bob; a cheer, hopping; leaning in to mine.
                    let walking = matches!(b.job, Job::Out | Job::Home);
                    let cycle = b.walked / crate::models::BOT_STRIDE[shape % N];
                    let (frame, bob) = if b.cheer > 0. {
                        (F - 1, (g.time * 9. + b.walked).sin().abs() * 0.18)
                    } else if walking {
                        let f = (cycle.fract() * (F - 1) as f32) as usize % (F - 1);
                        (f, (cycle * TAU * 2.).sin().abs() * 0.03)
                    } else {
                        (0, 0.)
                    };
                    let lean = if b.job == Job::Mining {
                        0.25 + 0.15 * (g.time * 8. + b.walked).sin()
                    } else {
                        0.
                    };
                    let m = base * M4::t(0., bob, 0.) * M4::rx(lean) * M4::s1(H);
                    draw(self, m, shape, b.team, frame, true);
                    if b.carry {
                        // The ore, held up over it on the way home.
                        let at = m.apply(v3(0., 1.25, 0.1));
                        let r = M4::t(at.x, at.y, at.z) * M4::ry(b.walked) * M4::s1(0.45);
                        self.batch.fx(Fx::Rock, false, &r, ore, 0.);
                    }
                }
            }
        }
        for (k, l) in each.iter().enumerate() {
            gl.draw_inst(&bots[k], l);
        }
        // A camp's ore: a pile that grows with what's been brought home.
        for c in &crowd.camps {
            let lumps = (c.ore as usize).min(40);
            for k in 0..lumps {
                let a = k as f32 * 2.399;
                let rr = 0.35 * (k as f32).sqrt();
                let y = c.pos.y + 0.25 + (lumps as f32).sqrt() * 0.12 - rr * 0.25;
                let m = M4::t(c.pos.x + a.cos() * rr, y, c.pos.z + a.sin() * rr)
                    * M4::ry(a)
                    * M4::s1(0.55);
                self.batch.fx(Fx::Rock, false, &m, ore, 0.);
            }
        }
        // A face the digger cut: a few lumps of ore on the floor by it, while there's ore left.
        // (A boulder's is the boulder, drawn with the cities.)
        let boulder: Vec<usize> = g.boulders.iter().map(|b| b.spot).collect();
        for (_, sp) in crowd
            .spots
            .iter()
            .enumerate()
            .filter(|(k, s)| s.left > 0 && !boulder.contains(k))
        {
            for k in 0..3 {
                let a = k as f32 * 2.1;
                let m = M4::t(
                    sp.pos.x + a.cos() * 0.8,
                    sp.pos.y + 0.2,
                    sp.pos.z + a.sin() * 0.8,
                ) * M4::ry(a)
                    * M4::s1(0.6);
                self.batch.fx(Fx::Rock, false, &m, ore, 0.);
            }
        }
        self.bots = Some(bots);
    }
}
