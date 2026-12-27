//! Drawing a factory city (docs/specs/27-the-factory-city.md): its pipes, each shop's sign (the part
//! it makes, standing on its roof), the parts at the doors, on four backs and at the temple, the
//! demigod on the bed missing what it waits for; the surgeon's track and the carriage it rolls on;
//! what's in hand up at the surgeon, and what the cursor is on.
use super::cities::{mixc, HOT, MOLTEN};
use super::*;
use crate::citygfx::{rod_m, CityMeshes, FLANGE};
use std::f32::consts::FRAC_PI_2;
use stompy_sim::city::City;
use stompy_sim::homes::world;
use stompy_sim::print::{Building, Kind, TEMPLE_HD, TEMPLE_R};
use stompy_sim::track::{self, Point};
use stompy_sim::works::{self, Tool, BODY, GUN, LEG, PIPE_R, PIPE_Y};

/// Pipe is drawn in pieces this long (m), so it lies along the ground.
const PIECE: f32 = 4.;
/// Pipe with no metal in it.
const COLD: [f32; 3] = [0.2, 0.19, 0.2];
/// How high the four hold a part (m).
const HELD: f32 = 2.3;
const ONE: [f32; 3] = [1., 1., 1.];
/// What can't be, or is going.
const NO: [f32; 3] = [1., 0.25, 0.15];
const GLOW_DIM: [f32; 3] = [0.25, 0.5, 0.42];
/// The track's: half as wide as its rails are apart, how far apart its sleepers are (m), and what
/// they're made of.
const GAUGE: f32 = 1.75;
const SLEEPER: f32 = 2.2;
const RAIL: [f32; 3] = [0.5, 0.5, 0.55];
const WOOD: [f32; 3] = [0.2, 0.14, 0.11];
/// How far the surgeon's model is let down onto its carriage, before it's made smaller (its foot
/// stands on the furnace's rim in the model).
const DOWN: f32 = 6.;

impl Scene {
    /// The run from `a` to `b` as it lies on the ground, from `t0` to `t1` along it, by pieces.
    fn lay(&mut self, g: &Game, a: V3, b: V3, t0: f32, t1: f32, col: [f32; 3], glow: f32) {
        if t1 - t0 < 0.05 {
            return;
        }
        let len = hypot2(b.x - a.x, b.z - a.z).max(1e-3);
        let on = |t: f32| {
            let p = a + (b - a) * (t / len);
            v3(p.x, g.ter.height(p.x, p.z) + PIPE_Y, p.z)
        };
        let n = ((t1 - t0) / PIECE).ceil() as usize;
        let mut from = on(t0);
        for k in 1..=n {
            let to = on(t0 + (t1 - t0) * k as f32 / n as f32);
            // (what's pointed out goes over the pipe that's there)
            let d = PIPE_R * 2. + if glow >= 1. { 0.6 } else { 0. };
            self.batch
                .fx(Fx::Rod, glow >= 1., &rod_m(from, to, d), col, glow);
            if glow < 1. {
                let d = (to - from).norm() * 0.2;
                let m = rod_m(to - d, to + d, PIPE_R * 2. + 0.45);
                self.batch.fx(Fx::Rod, false, &m, FLANGE, 0.);
            }
            from = to;
        }
    }

    /// The pipes, the parts about, the pads. Returns the buildings with something being done to them
    /// (the temple bolting).
    pub(super) fn draw_works(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        cm: &CityMeshes,
        c: usize,
    ) -> Vec<usize> {
        let city = &g.cities[c];
        let Some(w) = city.works.as_ref() else {
            return vec![];
        };
        let ground = PALS[g.biome.i()].mid.map(|v| (v * 1.15).min(1.));
        for bd in &city.buildings {
            let p = bd.pos;
            let m = M4::t(p.x, p.y, p.z) * M4::ry(bd.yaw);
            if bd.kind == Kind::Temple {
                gl.draw(&cm.temple_pad, &m, ground, 0.);
            } else if bd.storeys > 0 || bd.lost > 0 {
                gl.draw(&cm.pad, &m, ground, 0.);
            }
        }
        let full = (city.furnace.metal / 80.).clamp(0., 1.);
        let live = mixc([0.35, 0.3, 0.26], MOLTEN, 0.35 + 0.5 * full);
        self.draw_track(g, w);
        for (k, a, b) in w.runs() {
            let n = &w.nodes[k];
            let hot = w.runs_to(k);
            self.lay(g, a, b, 0., hot.min(n.laid), live, 0.35);
            let mut from = hot;
            if let Some(t) = n.broken {
                // A gap, its ends torn up and glowing.
                for (t, side) in [(t - 1.1, 1.), (t + 1.1, -1.)] {
                    let d = (b - a).norm();
                    let mut p = a + d * t;
                    p.y = g.ter.height(p.x, p.z) + PIPE_Y;
                    let up = p + d * (0.9 * side) + v3(0., 1.0, 0.);
                    let m = rod_m(p, up, PIPE_R * 2.);
                    self.batch.fx(Fx::Rod, false, &m, COLD, 0.);
                    if side > 0. {
                        let m = M4::t(up.x, up.y, up.z) * M4::s1(1.1);
                        self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
                    }
                }
                // Steam off it, while metal still gets that far.
                let p = a + (b - a).norm() * t;
                let y = g.ter.height(p.x, p.z) + PIPE_Y;
                for i in 0..if hot >= t - 1.5 { 6 } else { 0 } {
                    let k = (g.time * 0.45 + i as f32 / 6.).fract();
                    let turn = i as f32 * 2.4 + g.time;
                    let (x, z) = (turn.sin() * k * 1.8, turn.cos() * k * 1.8);
                    let r = (0.9 + 3. * k) * (1. - k * k * k);
                    let m = M4::t(p.x + x, y + 1. + k * 13., p.z + z)
                        * M4::ry(turn)
                        * M4::rx(turn * 0.7)
                        * M4::s1(r);
                    self.batch.fx(Fx::Cube, false, &m, [0.86, 0.86, 0.84], 0.12);
                }
                from = t + 1.1;
            }
            self.lay(g, a, b, from.min(n.laid), n.laid, COLD, 0.);
            // Being laid: its end molten.
            let len = w.len_of(k);
            if n.laid < len {
                let p = a + (b - a) * (n.laid / len.max(1e-3));
                let y = g.ter.height(p.x, p.z) + PIPE_Y;
                let m = M4::t(p.x, y, p.z) * M4::ry(g.time * 3.) * M4::s1(1.9);
                self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
                // What's still to come, thin on the ground.
                self.dashes(g, a, b, n.laid + 2.);
            }
            // A valve on every corner.
            if n.laid >= len {
                let y = g.ter.height(b.x, b.z);
                let m = M4::t(b.x, y + PIPE_Y, b.z) * M4::s(2., 1.7, 2.);
                self.batch.fx(Fx::Rod, false, &m, FLANGE, 0.);
            }
        }
        // Each building's tap, off the pipe; and a bright lump of metal running to those at work.
        let mut busy = vec![];
        for (b, bd) in city.buildings.iter().enumerate() {
            if bd.kind == Kind::Temple {
                if works::whole(city) {
                    busy.push(b);
                }
                continue;
            }
            if bd.printed < 0.5 {
                continue;
            }
            let Some((k, t, at)) = w.pipe_near(bd.pos, works::OFF + 1.) else {
                continue;
            };
            let up = |p: V3| v3(p.x, g.ter.height(p.x, p.z) + PIPE_Y, p.z);
            let to = at + (bd.pos - at) * 0.45;
            let fed = w.feed.get(b).is_some_and(|f| f.is_some());
            let col = if fed { live } else { COLD };
            let m = rod_m(up(at), up(to), PIPE_R * 1.6);
            self.batch
                .fx(Fx::Rod, false, &m, col, if fed { 0.35 } else { 0. });
            let taking = bd.part.is_some() || bd.making > 0.;
            if fed && taking {
                self.lump_along(g, w, k, t, g.time + b as f32 * 1.7);
            }
        }
        self.draw_parts(gl, g, cm, c);
        busy
    }

    /// A lump of metal on its way down the pipe from the furnace to `t` along run `k`, and round
    /// again.
    fn lump_along(&mut self, g: &Game, w: &works::Works, k: usize, t: f32, time: f32) {
        const V: f32 = 13.;
        // The corners back to the furnace.
        let mut legs = vec![];
        let (mut k, mut end) = (k, t);
        while k > 0 {
            let up = w.nodes[k].up;
            legs.push((w.nodes[up].pos, w.nodes[k].pos, end));
            k = up;
            end = if k > 0 { w.len_of(k) } else { 0. };
        }
        let whole: f32 = legs.iter().map(|l| l.2).sum();
        let mut s = (time * V) % whole.max(1.);
        for &(a, b, len) in legs.iter().rev() {
            if s <= len {
                let p = a + (b - a).norm() * s;
                let y = g.ter.height(p.x, p.z) + PIPE_Y;
                let m = M4::t(p.x, y, p.z) * M4::ry((b.x - a.x).atan2(b.z - a.z));
                let m = m * M4::s(PIPE_R * 2.5, PIPE_R * 2.5, 1.6);
                self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
                return;
            }
            s -= len;
        }
    }

    /// Part `part` of a demigod of kind `ch` on its own, `m` its middle: a leg along z, a body, or
    /// a weapon pointing along z.
    fn draw_piece(
        &mut self,
        gl: &mut Gl,
        cm: &CityMeshes,
        ch: Ch,
        team: u8,
        part: u8,
        m: &M4,
        tint: [f32; 3],
    ) {
        let k = self.ensure(gl, ch, team);
        let (geo, sc) = (geo_for(ch), chassis(ch).scale);
        let p = self.parts[k].as_ref().unwrap();
        match part {
            LEG => {
                let long = geo.l1 + geo.l2;
                let at = |z: f32| v3(0., 0., (z - long / 2.) * sc);
                let up = v3(0., 1., 0.);
                let half = M4::limb(at(0.), at(geo.l1), up, sc);
                gl.draw(&p.uleg, &(*m * half), tint, 0.);
                let half = M4::limb(at(geo.l1), at(long), up, sc);
                gl.draw(&p.lleg, &(*m * half), tint, 0.);
                let end = at(long);
                let foot = M4::t(end.x, end.y, end.z)
                    * M4::rx(-std::f32::consts::FRAC_PI_2)
                    * M4::t(0., -geo.ankle * sc, 0.)
                    * M4::s1(sc);
                gl.draw(&p.foot, &(*m * foot), tint, 0.);
            }
            BODY => {
                let at = *m * M4::t(0., -0.6 * sc, 0.) * M4::s1(sc);
                gl.draw(&p.torso, &at, tint, 0.);
                if let Some(pods) = &p.pods {
                    for q in pods {
                        gl.draw(q, &at, tint, 0.);
                    }
                }
            }
            _ => {
                let h = &chassis(ch).hard[((part - GUN) as usize).min(chassis(ch).hard.len() - 1)];
                match h.loc {
                    Sec::LA | Sec::RA => {
                        let at = *m * M4::t(0., 0., -1.2 * sc) * M4::s1(sc);
                        gl.draw(&p.arm, &at, tint, 0.);
                        for q in [&p.barrel, &p.fist].into_iter().flatten() {
                            gl.draw(q, &at, tint, 0.);
                        }
                    }
                    _ if h.cat == Cat::Missile => gl.draw(&cm.rack, m, tint, 0.),
                    _ => gl.draw(&cm.cannon, m, tint, 0.),
                }
            }
        }
    }

    /// The parts about the city: at the shops' doors, on their way on four backs, and those the
    /// temple has over and above the set on its bed.
    fn draw_parts(&mut self, gl: &mut Gl, g: &Game, cm: &CityMeshes, c: usize) {
        let city = &g.cities[c];
        let w = city.works.as_ref().unwrap();
        let (ch, team) = (city.kind, city.team);
        let lie = |at: V3, yaw: f32, y: f32| M4::t(at.x, at.y + y, at.z) * M4::ry(yaw);
        for bd in &city.buildings {
            for (k, &p) in bd.out.iter().enumerate() {
                let mut at = works::door(bd, k);
                at.y = g.ter.height(at.x, at.z);
                self.draw_piece(gl, cm, ch, team, p, &lie(at, bd.yaw, 1.), ONE);
            }
        }
        for h in w.hauls.iter().filter(|h| h.taken) {
            let y = if h.up {
                HELD + 0.08 * (g.time * 9. + h.id as f32).sin().abs()
            } else {
                1.
            };
            self.draw_piece(gl, cm, ch, team, h.part, &lie(h.at, h.yaw, y), ONE);
        }
        let Some(t) = city.buildings.iter().find(|b| b.kind == Kind::Temple) else {
            return;
        };
        let set = works::set_of(ch);
        let mut n = 0;
        for (p, (&have, &need)) in w.stock.iter().zip(&set).enumerate() {
            for _ in need..have.max(need) {
                // Either side of the temple, back from where they're put down.
                let side = if n % 2 == 0 { 1. } else { -1. };
                let (row, col) = ((n / 2) % 3, n / 6);
                let x = side * (TEMPLE_R + 5. + 3.4 * col as f32);
                let z = -TEMPLE_HD + 3. + 6.8 * row as f32;
                let mut at = world(t, v3(x, 0., z));
                at.y = g.ter.height(at.x, at.z);
                self.draw_piece(gl, cm, ch, team, p as u8, &lie(at, t.yaw, 1.), ONE);
                n += 1;
            }
        }
    }

    /// A shop's sign: what it makes, standing on its roof, once it's printed.
    pub(super) fn draw_sign(&mut self, gl: &mut Gl, g: &Game, cm: &CityMeshes, c: usize, b: usize) {
        let city = &g.cities[c];
        let bd = &city.buildings[b];
        let part = match bd.kind {
            Kind::Legs => LEG,
            Kind::Body => BODY,
            // (the one it's making)
            Kind::Guns => bd.part.unwrap_or(GUN),
            _ => return,
        };
        if bd.waiting() || bd.storeys < bd.kind.storeys() {
            return;
        }
        let p = bd.pos;
        let roof = M4::t(p.x, p.y + bd.height() + 0.7, p.z) * M4::ry(bd.yaw) * M4::t(0.6, 0., 0.4);
        let back = std::f32::consts::FRAC_PI_2;
        let m = match part {
            // Upright, its foot in the cradle.
            LEG => roof * M4::t(0., 3.6, 0.) * M4::rx(back) * M4::s1(1.1),
            BODY => roof * M4::t(0., 1.1, 0.) * M4::s1(1.05),
            // Pointing up at the sky, a little forward.
            _ => roof * M4::t(0., 2.1, 0.) * M4::rx(-0.7) * M4::s1(1.35),
        };
        self.draw_piece(gl, cm, city.kind, city.team, part, &m, ONE);
    }

    /// The demigod on the temple's bed, as much of it as has come: legs stood either side, the
    /// body sat between them, the arms laid by. With the whole set there they go together, one
    /// after another.
    pub(super) fn draw_bolting(
        &mut self,
        gl: &mut Gl,
        cm: &CityMeshes,
        city: &City,
        bd: &Building,
        done: f32,
    ) {
        let Some(w) = city.works.as_ref() else { return };
        let (ch, team) = (city.kind, city.team);
        let (geo, sc) = (geo_for(ch), chassis(ch).scale);
        let hard = chassis(ch).hard;
        let set = works::set_of(ch);
        let bed = stompy_sim::print::bed(bd);
        let base = M4::t(bed.x, bed.y, bed.z) * M4::ry(bd.yaw);
        // How far each has got to its place, in turn: the legs, the body, then what goes on it.
        let steps = (geo.n_legs + 1 + hard.len()) as f32;
        let whole = works::whole(city);
        let k = |i: usize| {
            if whole {
                smooth((done * (steps + 0.5) - i as f32).clamp(0., 1.))
            } else {
                0.
            }
        };
        let have = |p: u8| w.stock[p as usize];
        let up = |l: V3| base.apply(l);
        let m = self.ensure(gl, ch, team);
        let p = self.parts[m].as_ref().unwrap();
        for (i, l) in geo.legs().iter().enumerate() {
            if i as u32 >= have(LEG).min(set[LEG as usize]) {
                break;
            }
            let out = (1. - k(i)) * 2.6 * l.hx.signum();
            let hp = up(v3(l.hx * sc + out, geo.hip * sc, l.hz * sc));
            let ankle = up(v3(l.fx * sc + out, geo.ankle * sc, l.fz * sc));
            let fwd = v3(bd.yaw.sin(), 0., bd.yaw.cos());
            let pole = match geo.knee {
                Knee::Back => fwd * -1.,
                Knee::Out => (hp - bed).norm(),
                Knee::Forward => fwd,
            };
            let kn = solve_knee(hp, ankle, pole, geo.l1 * sc, geo.l2 * sc);
            gl.draw(&p.uleg, &M4::limb(hp, kn, pole, sc), ONE, 0.);
            gl.draw(&p.lleg, &M4::limb(kn, ankle, pole, sc), ONE, 0.);
            let foot = M4::t(ankle.x, ankle.y - (geo.ankle + p.sole) * sc, ankle.z);
            gl.draw(&p.foot, &(foot * M4::ry(bd.yaw) * M4::s1(sc)), ONE, 0.);
        }
        let body = geo.n_legs;
        let lift = |full: f32| lerp(1.1, full * sc, k(body));
        if have(BODY) > 0 {
            let drop = geo.torso_y - geo.hip;
            let m = base * M4::t(0., lift(geo.torso_y) - drop * sc, 0.) * M4::s1(sc);
            gl.draw(&p.hip, &m, ONE, 0.);
            let m = base * M4::t(0., lift(geo.torso_y), 0.) * M4::s1(sc);
            gl.draw(&p.torso, &m, ONE, 0.);
            for q in p.pods.iter().flatten() {
                gl.draw(q, &m, ONE, 0.);
            }
        }
        for (i, h) in hard.iter().enumerate() {
            let part = GUN + i as u8;
            if have(part) == 0 {
                continue;
            }
            let k = k(body + 1 + i);
            let side = match h.loc {
                Sec::LA => 1.,
                Sec::RA => -1.,
                _ => {
                    // It goes in the body: laid at its feet till then.
                    if k < 0.95 {
                        let x = if i % 2 == 0 { 2.2 } else { -2.2 };
                        let y = lerp(1., geo.torso_y * sc, k);
                        let m = base * M4::t(x * (1. - k), y, 5. * (1. - k));
                        self.draw_piece(gl, cm, ch, team, part, &m, ONE);
                    }
                    continue;
                }
            };
            let from = v3(side * 5.6, 1., 1.5);
            let to = v3(side * geo.arm_x, geo.torso_y + geo.arm_y, 0.) * sc;
            let at = from + (to - from) * k;
            let m = base * M4::t(at.x, at.y, at.z) * M4::s1(sc);
            let p = self.parts[kit(ch, team)].as_ref().unwrap();
            gl.draw(&p.arm, &m, ONE, 0.);
            for q in [&p.barrel, &p.fist].into_iter().flatten() {
                gl.draw(q, &m, ONE, 0.);
            }
        }
    }

    /// Track along run `k` from `t0` to `t1`: two rails on sleepers, up over pipe it crosses.
    fn rails(&mut self, g: &Game, w: &works::Works, k: usize, t0: f32, t1: f32) {
        if t1 - t0 < 0.05 {
            return;
        }
        let (a, b, len) = ends(w, k);
        let cross = w.track.crossings(w, k);
        let d = (b - a) * (1. / len);
        let side = v3(d.z, 0., -d.x);
        let up = |t: f32| track::lift(&cross, t);
        let on = |t: f32| {
            let p = a + d * t;
            v3(p.x, g.ter.height(p.x, p.z), p.z)
        };
        let n = ((t1 - t0) / PIECE).ceil() as usize;
        let at = |i: usize| t0 + (t1 - t0) * i as f32 / n as f32;
        for i in 0..n {
            let (p, q) = (at(i), at(i + 1));
            let rise = |t: f32| on(t) + v3(0., up(t) + 0.62, 0.);
            for s in [-GAUGE, GAUGE] {
                let m = rod_m(rise(p) + side * s, rise(q) + side * s, 0.42);
                self.batch.fx(Fx::Rod, false, &m, RAIL, 0.);
            }
        }
        let yaw = d.x.atan2(d.z);
        let mut t = (t0 / SLEEPER).ceil() * SLEEPER;
        while t < t1 {
            let (p, h) = (on(t), up(t) + 0.7);
            let m = M4::t(p.x, p.y + h * 0.5 - 0.25, p.z) * M4::ry(yaw) * M4::s(5., h, 0.9);
            self.batch.fx(Fx::Cube, false, &m, WOOD, 0.);
            t += SLEEPER;
        }
    }
    /// The surgeon's track; the way it's going, glowing; and where it stays.
    fn draw_track(&mut self, g: &Game, w: &works::Works) {
        let tr = &w.track;
        for (k, a, b) in tr.runs() {
            let r = &tr.runs[k];
            let len = tr.len_of(k);
            let d = (b - a).norm();
            let ground = |t: f32| {
                let p = a + (b - a) * (t / len.max(1e-3));
                v3(p.x, g.ter.height(p.x, p.z), p.z)
            };
            let mut from = 0.;
            if let Some(t) = r.broken {
                self.rails(g, w, k, 0., (t - 1.6).min(r.laid));
                // Its ends torn up.
                let side = v3(d.z, 0., -d.x);
                for (e, s) in [(-1., -GAUGE), (-1., GAUGE), (1., -GAUGE), (1., GAUGE)] {
                    let p = ground(clamp(t + 1.6 * e, 0., len)) + side * s + v3(0., 0.6, 0.);
                    let q = p - d * (1.1 * e) + v3(0., 1.5 + 0.3 * s.signum() * e, 0.);
                    self.batch.fx(Fx::Rod, false, &rod_m(p, q, 0.42), RAIL, 0.);
                    let m = M4::t(q.x, q.y, q.z) * M4::s1(0.7);
                    self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
                }
                from = t + 1.6;
            }
            self.rails(g, w, k, from.min(r.laid), r.laid);
            if r.laid < len {
                // Its end molten, being laid; what's to come, thin on the ground.
                if r.laid > 0. {
                    let p = ground(r.laid);
                    let m =
                        M4::t(p.x, p.y + 0.6, p.z) * M4::ry(d.x.atan2(d.z)) * M4::s(4.6, 0.8, 0.8);
                    self.batch.fx(Fx::Cube, true, &m, HOT, 1.);
                }
                self.dashes(g, a, b, r.laid + 2.);
            }
        }
        for &(k, s, e) in &w.way {
            let (a, b, _) = ends(w, k);
            self.lay(g, a, b, s.min(e), s.max(e), GLOW, 1.);
        }
        if let Some(p) = w.stay {
            // A post with a light on it, beside the track, and a ring on the ground.
            let m = M4::t(p.x, p.y + 0.35, p.z) * M4::s(4.2, 1., 4.2);
            self.batch.fx(Fx::Ring, true, &m, GLOW_DIM, 1.);
            for (x, z) in [(3.6, 0.), (-3.6, 0.), (0., 3.6), (0., -3.6)] {
                let m = M4::t(p.x + x, p.y + 1.6, p.z + z) * M4::s1(0.7);
                self.batch.fx(Fx::Cube, true, &m, GLOW, 1.);
            }
        }
    }
    /// A thin dashed line on the ground from `a` to `b`, from `t` along it.
    fn dashes(&mut self, g: &Game, a: V3, b: V3, mut t: f32) {
        let len = hypot2(b.x - a.x, b.z - a.z);
        let on = |t: f32| {
            let p = a + (b - a) * (t / len.max(1e-3));
            v3(p.x, g.ter.height(p.x, p.z) + 0.3, p.z)
        };
        while t < len {
            let m = rod_m(on(t), on((t + 1.6).min(len)), 0.3);
            self.batch.fx(Fx::Rod, true, &m, GLOW, 1.);
            t += 3.2;
        }
    }
    /// How far the surgeon reaches from `p`, dotted on the ground.
    fn reach(&mut self, g: &Game, p: V3, col: [f32; 3]) {
        let n = 60;
        for k in 0..n {
            let a = (k as f32 + g.time * 0.4) / n as f32 * TAU;
            let q = p + v3(a.sin(), 0., a.cos()) * track::REACH;
            let y = g.ter.height(q.x, q.z) + 0.4;
            let m = M4::t(q.x, y, q.z) * M4::ry(a) * M4::s(1.6, 0.4, 0.5);
            self.batch.fx(Fx::Cube, true, &m, col, 1.);
        }
    }
    /// The carriage a factory city's surgeon rolls on. Returns where the surgeon is drawn from:
    /// its foot's frame (`own`).
    pub(super) fn draw_carriage(&mut self, city: &City) -> M4 {
        let base = city.surgeon.base;
        let foot = M4::t(base.x, base.y, base.z) * M4::s1(track::SIZE) * M4::t(0., -DOWN, 0.);
        let Some(w) = city.works.as_ref() else {
            return foot;
        };
        let (a, b, _) = ends(w, w.spot.run);
        let at = M4::t(base.x, base.y + 0.6, base.z) * M4::ry((b.x - a.x).atan2(b.z - a.z));
        let paint = crate::look::paint(city.team);
        let steel = [0.36, 0.36, 0.4];
        for (x, y, z, sx, sy, sz, col) in [
            (0., 1.25, 0., 5.2, 0.9, 7.6, steel),
            (0., 1.75, 0., 4.2, 0.5, 6.4, paint),
            (0., 1.1, 3.95, 4.4, 0.7, 0.5, paint),
            (0., 1.1, -3.95, 4.4, 0.7, 0.5, paint),
        ] {
            let m = at * M4::t(x, y, z) * M4::s(sx, sy, sz);
            self.batch.fx(Fx::Cube, false, &m, col, 0.);
        }
        // Four wheels, turning as it goes.
        let turn = w.spot.t / 0.65;
        for (x, z) in [(-GAUGE, -2.3), (GAUGE, -2.3), (-GAUGE, 2.3), (GAUGE, 2.3)] {
            let hub = at * M4::t(x, 0.65, z) * M4::rx(turn);
            let m = hub * M4::rz(FRAC_PI_2) * M4::s(1.5, 0.6, 1.5);
            self.batch.fx(Fx::Rod, false, &m, [0.13, 0.13, 0.15], 0.);
            let m = hub * M4::s(0.7, 1.1, 0.3);
            self.batch.fx(Fx::Cube, false, &m, steel, 0.);
        }
        foot
    }
    /// What the cursor is on with nothing in hand, but for a building (that glows itself): a ring
    /// round it, the run lit; B held, red as far as it's gone.
    pub(super) fn draw_on(&mut self, g: &Game, c: usize, on: Option<Point>) {
        let city = &g.cities[c];
        let (Some(w), Some(p)) = (city.works.as_ref(), on) else {
            return;
        };
        let gone = (city.surgeon.drop_t / stompy_sim::wheel::DROP).clamp(0., 1.);
        match p {
            Point::Pipe(k) | Point::Track(k) => {
                let (a, b, cut) = match p {
                    Point::Pipe(_) => {
                        let n = &w.nodes[k];
                        (w.nodes[n.up].pos, n.pos, n.broken)
                    }
                    _ => {
                        let (a, b, _) = ends(w, k);
                        (a, b, w.track.runs[k].broken)
                    }
                };
                let len = hypot2(b.x - a.x, b.z - a.z);
                match cut {
                    Some(t) => self.hoop(g, a + (b - a) * (t / len.max(1e-3)), 4., GLOW),
                    None => self.lay(g, a, b, len * gone, len, GLOW, 1.),
                }
                self.lay(g, a, b, 0., len * gone, NO, 1.);
            }
            Point::Stay => {
                if let Some(p) = w.stay {
                    self.hoop(g, p, 5., GLOW);
                    self.reach(g, p, GLOW);
                }
            }
            Point::Wreck(id) => {
                if let Some(x) = g.wrecks.iter().find(|x| x.id == id) {
                    self.hoop(g, v3(x.x, x.y, x.z), 6., GLOW);
                }
            }
            Point::Surgeon | Point::Building(_) => {}
        }
    }
    fn hoop(&mut self, g: &Game, p: V3, r: f32, col: [f32; 3]) {
        let y = g.ter.height(p.x, p.z) + 0.4;
        let m = M4::t(p.x, y, p.z) * M4::s(r, 1., r);
        self.batch.fx(Fx::Ring, true, &m, col, 1.);
    }

    /// Pipe, track or STAY HERE in hand, up at the surgeon: the run you'd lay, or where one would
    /// start; how far the surgeon would reach.
    pub(super) fn draw_tool(&mut self, g: &Game, c: usize) {
        let city = &g.cities[c];
        let s = &city.surgeon;
        let Some(w) = city.works.as_ref() else { return };
        let ball = |sc: &mut Scene, p: V3, r: f32, col| {
            let y = g.ter.height(p.x, p.z) + PIPE_Y;
            let m = M4::t(p.x, y, p.z) * M4::s(r, 1.9, r);
            sc.batch.fx(Fx::Rod, true, &m, col, 1.);
        };
        match (s.tool, s.from) {
            (Tool::Pipe, None) => {
                if let Some((k, _, at)) = works::start_at(g, c, s.cursor) {
                    if k > 0 {
                        ball(self, at, 2.6, GLOW);
                    }
                }
                // Every end and corner it could go on from.
                for (_, _, b) in w.runs() {
                    ball(self, b, 2.1, GLOW_DIM);
                }
            }
            (Tool::Track, None) => {
                for j in w.track.runs().flat_map(|(_, a, b)| [a, b]) {
                    ball(self, j, 2.1, GLOW_DIM);
                }
                if let Some((_, _, at)) = track::start_at(g, c, s.cursor) {
                    ball(self, at, 2.6, GLOW);
                }
            }
            (Tool::Stay, _) => {
                if let Some((_, _, at)) = track::start_at(g, c, s.cursor) {
                    self.hoop(g, at, 4.2, GLOW);
                    self.reach(g, at, GLOW);
                }
            }
            (Tool::Pipe | Tool::Track, Some((_, _, from))) => {
                let rolls = s.tool == Tool::Track;
                let to = if rolls {
                    track::run_to(g, c, from, s.cursor)
                } else {
                    works::run_to(g, c, from, s.cursor)
                };
                let (end, col) = match to {
                    Some(to) => (to, GLOW),
                    None => (s.cursor, NO),
                };
                let len = hypot2(end.x - from.x, end.z - from.z);
                if rolls {
                    // As wide as its street: nothing else can stand there.
                    let d = (end - from).norm();
                    let side = v3(d.z, 0., -d.x) * (track::WIDE / 2.);
                    self.lay(g, from + side, end + side, 0., len, col, 1.);
                    self.lay(g, from - side, end - side, 0., len, col, 1.);
                    self.reach(g, end, col);
                } else {
                    self.lay(g, from, end, 0., len, col, 1.);
                }
                ball(self, end, 2.6, col);
            }
            _ => {}
        }
    }
}
/// A run of track's ends, and how long it is.
fn ends(w: &works::Works, k: usize) -> (V3, V3, f32) {
    let r = &w.track.runs[k];
    let (a, b) = (w.track.joints[r.a], w.track.joints[r.b]);
    (a, b, w.track.len_of(k).max(1e-3))
}
/// Where `p` is in the frame of the surgeon standing at `base` (`draw_carriage`).
pub(super) fn own(base: V3, p: V3) -> V3 {
    (p - base) * (1. / track::SIZE) + v3(0., DOWN, 0.)
}
