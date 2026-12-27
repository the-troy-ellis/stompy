//! Drawing what flies and fades: particles, debris, shots and beams.
use super::*;

impl Scene {
    pub(super) fn draw_particles(&mut self, gl: &mut Gl, g: &Game, fog: [f32; 3]) {
        let shape = |k: PKind| match k {
            PKind::Smoke => Fx::Puff,
            PKind::Fire | PKind::Flame => Fx::Shard,
            PKind::Spark => Fx::Spark,
            PKind::Debris => Fx::Rock,
            PKind::Dust => Fx::DustPuff,
            PKind::Shock => Fx::Ring,
        };
        for f in [Fx::Puff, Fx::Shard, Fx::Spark, Fx::Rock, Fx::DustPuff] {
            self.inst.clear();
            for p in &g.parts {
                if shape(p.kind) != f || p.kind == PKind::Shock {
                    continue;
                }
                let age = 1. - p.life / p.life0;
                let (m, col, glow) = match p.kind {
                    PKind::Smoke | PKind::Dust => {
                        // A puff swells as it ages, greys toward the fog, and dissolves pixel
                        // by pixel through the dither. Never blending.
                        let t = clamp((age - 0.5) / 0.5, 0., 1.) * 0.8;
                        let size = p.size * (0.7 + 0.6 * age);
                        let solid = 1. - smooth((age - 0.55) / 0.45);
                        (
                            inst_mat(p.p, age * 1.5 + p.turn, age * 0.8 + p.turn * 1.7, size),
                            [
                                lerp(p.col[0], fog[0], t),
                                lerp(p.col[1], fog[1], t),
                                lerp(p.col[2], fog[2], t),
                            ],
                            dissolve(0.45, solid),
                        )
                    }
                    PKind::Fire | PKind::Flame => {
                        let fl = 0.7 + 0.3 * (g.time * 40. + p.turn * 7.).sin();
                        (
                            inst_mat(p.p, p.turn, age * 3., p.size * (1. - age * 0.8)),
                            [p.col[0], p.col[1] * fl, p.col[2]],
                            1.,
                        )
                    }
                    PKind::Spark => (beam_mat(p.p, p.p + p.v * 0.04, p.size * 0.6), p.col, 1.),
                    _ => (
                        inst_mat(
                            p.p,
                            age * 6. + p.turn,
                            age * 9.,
                            p.size * if age > 0.9 { (1. - age) * 10. } else { 1. },
                        ),
                        p.col,
                        0.,
                    ),
                };
                self.inst.extend_from_slice(&m.0);
                self.inst.extend_from_slice(&[col[0], col[1], col[2], glow]);
            }
            let inst = std::mem::take(&mut self.inst);
            gl.draw_inst(fx_mesh(self, f), &inst);
            self.inst = inst;
        }
        // Shockwaves: flat rings that race out and dither away, each on its own dissolve.
        for p in g.parts.iter().filter(|p| p.kind == PKind::Shock) {
            let age = 1. - p.life / p.life0;
            let r = p.size * (0.15 + 0.85 * age);
            self.batch.fx(
                Fx::Ring,
                true,
                &(M4::t(p.p.x, p.p.y, p.p.z) * M4::s(r, 1., r)),
                p.col,
                dissolve(1., 1. - age),
            );
        }
        self.flush(gl);
    }
    pub(super) fn draw_debris(&mut self, gl: &mut Gl, g: &Game) {
        for d in &g.debris {
            let k = self.ensure(gl, d.ch, d.team);
            let slot = match d.part {
                Part::Arm => Slot::Arm,
                Part::ULeg => Slot::ULeg,
                Part::LLeg => Slot::LLeg,
                Part::Foot => Slot::Foot,
                Part::Plate => Slot::Plate,
            };
            let far = hypot2(d.p.x - self.eye.x, d.p.z - self.eye.z) > LOD_FAR;
            self.batch.part(
                k,
                far as usize,
                slot,
                &(M4::t(d.p.x, d.p.y, d.p.z)
                    * M4::ry(d.rot.y)
                    * M4::rx(d.rot.x)
                    * M4::rz(d.rot.z)
                    * M4::s1(d.scale)),
            );
        }
    }
    pub(super) fn draw_shots(&mut self, g: &Game) {
        let b = &mut self.batch;
        for s in &g.shots {
            let (d, dir) = (weapon(s.wpn), s.v.norm());
            if s.kind == WKind::Missile {
                let m = M4::limb(s.p + dir * 0.7, s.p - dir * 0.7, v3(0., 1., 0.), 1.)
                    * M4::rx(PI / 2.)
                    * M4::s(0.5, 1., 0.5);
                b.fx(Fx::Missile, false, &m, [0.75, 0.75, 0.72], 0.);
            } else if d.bolt {
                b.fx(
                    Fx::Bolt,
                    true,
                    &(M4::t(s.p.x, s.p.y, s.p.z) * M4::s1(1.1)),
                    d.col,
                    1.,
                );
            } else {
                let (tl, tw) = (
                    if d.tl > 0. { d.tl } else { 2.5 },
                    if d.tw > 0. { d.tw } else { 0.3 },
                );
                b.fx(
                    Fx::Beam,
                    true,
                    &beam_mat(s.p - dir * tl, s.p, tw),
                    d.tracer.unwrap_or([1., 0.75, 0.35]),
                    1.,
                );
            }
        }
        for cb in &g.cbeams {
            // Your own beams leave the tips of the barrels you see in the cockpit, thinner: the
            // sim fires them from the real muzzles, below and out of view.
            let (mut a, mut w) = (cb.a, cb.w);
            let own = self
                .cockpit_guns
                .iter()
                .min_by(|p, q| (p.0 - a).len().total_cmp(&(q.0 - a).len()));
            if let Some(&(_, tip)) = own.filter(|g| (g.0 - a).len() < 4.) {
                a = tip;
                w *= 0.45;
            }
            b.fx(Fx::Beam, true, &beam_mat(a, cb.b, w), cb.col, 1.);
        }
        for gl in &g.glows {
            // A charging muzzle, or a hot spot on armour. Your own muzzles glow at the barrels you
            // see, smaller, as your beams leave them.
            let (mut p, mut r) = (gl.p, gl.r);
            let own = self
                .cockpit_guns
                .iter()
                .min_by(|q, s| (q.0 - p).len().total_cmp(&(s.0 - p).len()));
            if let Some(&(_, tip)) = own.filter(|q| gl.muzzle && (q.0 - p).len() < 4.) {
                (p, r) = (tip, r * 0.5);
            }
            // Charging: sparks drawn into it from all round, more and faster as it fills.
            if gl.fill > 0. && (p - self.eye).len() < 160. {
                let n = 3 + (7. * gl.fill) as usize;
                let far = r * 5. + 0.3;
                for i in 0..n {
                    let turn = i as f32 * 2.4;
                    let u = (g.time * (1.6 + 2.2 * gl.fill) + i as f32 * 0.618).fract();
                    let out = v3(turn.sin(), (turn * 1.7).cos(), turn.cos()).norm();
                    let (a, z) = (far * (1. - u), far * (1. - u) * 0.72);
                    let m = beam_mat(p + out * a, p + out * z, r * 0.15 * (0.4 + 0.6 * u));
                    b.fx(Fx::Beam, true, &m, gl.col, 1.);
                }
            }
            b.fx(
                Fx::Bolt,
                true,
                &(M4::t(p.x, p.y, p.z) * M4::s1(r)),
                gl.col,
                1.,
            );
        }
        for p in &g.pulses {
            // The fusion pulse: a bright knot travelling the beam.
            let at = p.a.mix(p.b, clamp(p.t / p.dur, 0., 1.));
            b.fx(
                Fx::Bolt,
                true,
                &(M4::t(at.x, at.y, at.z) * M4::s1(2.5)),
                [0.9, 0.7, 1.],
                1.,
            );
            b.fx(
                Fx::Beam,
                true,
                &beam_mat(p.a, p.b, 0.12 + 0.1 * (p.seed + g.time * 50.).sin()),
                weapon(Wpn::Fusion).col,
                1.,
            );
        }
    }
}
