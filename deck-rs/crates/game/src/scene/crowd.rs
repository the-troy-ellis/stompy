//! Drawing the tiny robots and their ore (docs/specs/07-crowd.md).
use super::*;

/// The two robots riding on a hopper's deck (docs/specs/32-oride.md), loose: at the top of a hop
/// they leave it, and come down a beat after it.
#[derive(Default)]
pub(super) struct Riders {
    t: f32,
    /// Where they are, how fast they're going up, and where the deck was.
    y: f32,
    v: f32,
    was: f32,
}
/// How high the deck is in its torso's frame.
const DECK: f32 = 0.88;
impl Riders {
    /// Moved on to `time` with the deck at `deck`; how far over it they are.
    fn step(&mut self, time: f32, deck: f32) -> f32 {
        let dt = time - self.t;
        self.t = time;
        if !(0.0..0.1).contains(&dt) || (deck - self.was).abs() > 3. {
            (self.y, self.v) = (deck, 0.);
        } else if dt > 0. {
            self.v -= 19. * dt;
            self.y += self.v * dt;
            if self.y <= deck {
                self.y = deck;
                self.v = self.v.max((deck - self.was) / dt);
            }
        }
        self.was = deck;
        (self.y - deck).min(1.5)
    }
}
impl Scene {
    /// The tiny robots (`crowd.rs`; the tools' line-up too): the six shapes in their side's paint
    /// with their teal pupils, bobbing a step every 0.7 m as they walk, leaning in to mine, a
    /// lump of ore held up on the way home, flattened into a pancake of their paint under the
    /// digger. And a camp's ore: a pile that grows with its count. (The chunks they mine it from:
    /// `ore.rs`.)
    pub(super) fn draw_bots(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        use stompy_sim::crowd::Job;
        use stompy_sim::mood::Act;
        let crowd = &g.crowd;
        let deck = self.deck.take();
        if self.mock_crowd.is_empty() && crowd.bots.is_empty() && deck.is_none() {
            return;
        }
        use crate::models::{
            BOT_CHEER, BOT_FRAMES as F, BOT_WALK_FRAMES as W, CULTIST_SHAPES as N,
        };
        let bots = self.bot_meshes(gl);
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
        if let Some((tb, team)) = deck {
            let over = self.riders.step(g.time, tb.apply(v3(0., DECK, -0.5)).y);
            for (x, z, yaw, shape, k) in [(-0.62, -0.35, 0.1, 1, 1.), (0.6, -0.75, -0.15, 5, 0.75)]
            {
                let lift = M4::t(0., over * k, 0.);
                let m = lift * tb * M4::t(x, DECK, z) * M4::ry(yaw) * M4::s1(H);
                // (up off it, their arms go up)
                let frame = if over * k > 0.15 { BOT_CHEER } else { 0 };
                draw(self, m, shape, team, frame, true);
            }
        }
        for (n, b) in crowd.bots.iter().enumerate() {
            // (each a little out of step, so they don't all hop and shake together)
            let own = (n % 97) as f32 * 0.7;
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
                Job::Fall => {
                    // Head over heels out of a shot-up home.
                    let spin = g.time * 9. + own;
                    let m = base * M4::t(0., 0.8, 0.) * M4::rx(spin) * M4::rz(spin * 0.3);
                    let m = m * M4::t(0., -0.8, 0.) * M4::s1(H);
                    draw(self, m, shape, b.team, BOT_CHEER, true);
                }
                _ => {
                    // Its walk frame by how far it's walked (its feet keep pace with the
                    // ground), a little bob; a cheer, hopping; leaning in to mine.
                    // What it makes of you comes first (docs/specs/20-the-crowd-answers.md):
                    // down on its knees, bowing, its tools up; crouched and shaking; flat on
                    // its face, tripped; running, leaning into it with its arms up.
                    let still = crowd.camps[b.camp].mood.beat > 0.;
                    let going = matches!(b.act, Act::Go(_) | Act::Run(_) | Act::Hide(_));
                    let working = matches!(b.job, Job::Out | Job::Home | Job::Tip);
                    let walking = !still && (going || (b.act == Act::Calm && working));
                    let cycle = b.walked / crate::models::BOT_STRIDE[shape % N];
                    let up = b.act.fleeing() || b.lift > 0.;
                    let (mut frame, bob) = if walking {
                        let f = (cycle.fract() * W as f32) as usize % W;
                        let f = if up { BOT_CHEER + 1 + f } else { f };
                        (f, (cycle * TAU * 2.).sin().abs() * 0.03)
                    } else if b.cheer > 0. && !still {
                        let hop = (g.time * 9. + b.walked + own).sin().abs();
                        (BOT_CHEER, hop * 0.18)
                    } else {
                        (0, 0.)
                    };
                    let lean = match b.act {
                        Act::Run(_) | Act::Hide(_) => 0.3,
                        _ if b.job == Job::Mining => {
                            0.25 + 0.15 * (g.time * 8. * b.pace + b.walked).sin()
                        }
                        _ => 0.,
                    };
                    let t = g.time + own;
                    let pose = match b.act {
                        Act::Sit => {
                            // Sat down, head hanging, now and then a slow nod.
                            let nod = 0.04 * (t * 0.7).sin();
                            M4::t(0., -0.2, 0.) * M4::rx(0.3 + nod) * M4::s(1.08, 0.6, 1.08)
                        }
                        Act::Kneel | Act::Pray => {
                            frame = BOT_CHEER;
                            let bow = 0.45 + 0.35 * (t * 2.6).sin();
                            M4::t(0., -0.12, 0.) * M4::rx(bow) * M4::s(1., 0.72, 1.)
                        }
                        Act::Cower => {
                            let shake = (t * 38.).sin() * 0.02;
                            M4::t(shake, -0.05, 0.) * M4::rx(0.35) * M4::s(1.05, 0.66, 1.05)
                        }
                        Act::Trip(_) => {
                            frame = BOT_CHEER;
                            M4::t(0., 0.3, 0.) * M4::rx(1.4)
                        }
                        _ => M4::t(0., bob, 0.) * M4::rx(lean),
                    };
                    let m = base * pose * M4::s1(H);
                    draw(self, m, shape, b.team, frame, true);
                    if b.carry {
                        // What it's got, held up over it on the way home.
                        use stompy_sim::haul::Load;
                        let at = m.apply(v3(0., 1.25, 0.1));
                        let r = M4::t(at.x, at.y, at.z) * M4::ry(b.walked);
                        match b.load {
                            Load::Ore => {
                                self.batch.fx(Fx::Rock, false, &(r * M4::s1(0.45)), ore, 0.)
                            }
                            Load::Rubble { seed, id, metal } => {
                                let k = 0.6 + 0.15 * metal;
                                let col = crate::citygfx::rubble_col(seed, id);
                                let r = r * M4::s(k, k * 0.5, k * 0.8);
                                self.batch.fx(Fx::Chunk, false, &r, col, 0.);
                            }
                            Load::Kin { shape, team } => {
                                // A flattened friend, carried like a tray.
                                let k = M4::ry(b.heading) * M4::s(H * 1.35, H * 0.1, H * 1.35);
                                let k = M4::t(at.x, at.y, at.z) * k;
                                draw(self, k, shape as usize, team, 0, false);
                            }
                        }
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
        self.bots = Some(bots);
    }
}
