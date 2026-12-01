//! Drawing the cities' cranes and their boulders (docs/specs/10-city.md).
use super::*;

impl Scene {
    /// The cities' cranes (docs/specs/10-city.md) and the ore boulders they carry; up at a crane,
    /// a ring round the demigod you'd step into and round the ones in range.
    pub(super) fn draw_cities(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        use stompy_sim::city;
        if g.cities.is_empty() {
            return;
        }
        let cm = self
            .cranes
            .take()
            .unwrap_or_else(|| crate::citygfx::build(gl));
        use crate::citygfx::{along, elbow, rod_m, tip_pupils, HANG};
        let shape = self.crane_shape.min(crate::citygfx::SHAPES - 1);
        for c in &g.cities {
            let cr = &c.crane;
            if hypot2(cr.base.x - eye.x, cr.base.z - eye.z) > fog_far + 80. {
                continue;
            }
            let t = c.team.min(1) as usize;
            let base = cr.base;
            let top = cr.top();
            let slew = (cr.trolley.x - top.x).atan2(cr.trolley.z - top.z);
            let (f, r) = (
                v3(slew.sin(), 0., slew.cos()),
                v3(slew.cos(), 0., -slew.sin()),
            );
            let one = [1., 1., 1.];
            gl.draw(&cm.plinth[t], &M4::t(base.x, base.y, base.z), one, 0.);
            let turn = M4::t(base.x, base.y, base.z) * M4::ry(slew);
            gl.draw(&cm.turret[t], &turn, one, 0.);
            // The limb bent to reach the trolley's point: shoulder, elbow, tip.
            let out = hypot2(cr.trolley.x - top.x, cr.trolley.z - top.z);
            let (sh, el, tp) = elbow(out);
            let w = |p: V3| base + r * p.x + v3(0., p.y, 0.) + f * p.z;
            let (sh, el, tp) = (w(sh), w(el), w(tp));
            gl.draw(
                &cm.upper[shape][t],
                &along(sh, (el - sh).norm(), r),
                one,
                0.,
            );
            gl.draw(
                &cm.lower[shape][t],
                &along(el, (tp - el).norm(), r),
                one,
                0.,
            );
            let tipm = M4::t(tp.x, tp.y, tp.z) * M4::ry(slew);
            gl.draw(&cm.tip[shape][t], &tipm, one, 0.);
            for p in tip_pupils(shape) {
                self.batch.fx(Fx::Disc, true, &(tipm * p), PUPIL, 1.);
            }
            // The cable, and the claw hanging square along it, shut on what it holds.
            let from = tp - v3(0., HANG, 0.);
            // Holding a boulder, the claw sits down over it, its fingers round its top.
            let h = cr.hook + v3(0., if cr.load.is_some() { 1.5 } else { 2.6 }, 0.);
            gl.draw(&cm.cable, &rod_m(from, h, 0.14), one, 0.);
            let d = (from - h).norm();
            let tilt = M4::rx(d.z.atan2(d.y)) * M4::rz(-d.x.atan2(d.y));
            let claw = &cm.claw[cr.load.is_some() as usize];
            gl.draw(claw, &(M4::t(h.x, h.y, h.z) * M4::ry(slew) * tilt), one, 0.);
        }
        // Ore boulders.
        let rock = PALS[g.biome.i()].rock;
        let ore = [0, 1, 2].map(|k| (rock[k] * 1.4 + 0.12).min(1.));
        for (k, b) in g.boulders.iter().enumerate() {
            let n = city::ore_in(g, k);
            if n == 0 {
                continue;
            }
            let r = b.r(n);
            let m = M4::t(b.pos.x, b.pos.y, b.pos.z)
                * M4::ry(k as f32 * 1.7)
                * M4::s(r * 2.2, r * 1.7, r * 2.);
            self.batch.fx(Fx::Rock, false, &m, ore, 0.);
        }
        // Up at a crane: rings on the ground round your demigods in range, the picked one bright.
        if let Some(c) = g.crane() {
            let list = city::in_range(g);
            let pick = g.cities[c].crane.pick.or(list.first().copied());
            gl.mode(Mode::Emissive);
            for id in list {
                let m = &g.mechs[id];
                let r = m.radius() * 1.4;
                let col = if Some(id) == pick {
                    [0.55, 1., 0.85]
                } else {
                    [0.2, 0.45, 0.4]
                };
                gl.draw(
                    fx_mesh(self, Fx::Ring),
                    &(M4::t(m.x, m.y + 0.3, m.z) * M4::s(r, 1., r)),
                    col,
                    1.,
                );
            }
            gl.mode(Mode::Lit);
        }
        self.cranes = Some(cm);
    }
}
