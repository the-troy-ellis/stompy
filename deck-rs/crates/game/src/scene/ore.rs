//! Ore in chunks (docs/specs/19-ore-and-the-third-body.md): faceted lumps in the ground and dug out
//! of it, their glints, and the one the digger senses showing through the ground.
use super::*;
use stompy_sim::ore::{self, Chunk, POINTS};
use stompy_sim::rng::Rng;

/// How many shapes a chunk can be.
const SHAPES: usize = 4;
/// The one sensed shows through the ground this much, far and near.
const SEEN: [f32; 2] = [0.1, 0.45];

/// A chunk 1 m in radius: a lump cut down to a few big flat faces, and a small one knocked off
/// here and there.
pub(super) fn chunk_mesh(shape: usize) -> Builder {
    let mut b = Builder::default();
    let mut r = Rng::new(77 + shape as u32 * 131);
    // Flats cut off a ball: the way each faces and how far out it is.
    let n = 15 + shape % 3 * 2;
    let cuts: Vec<(V3, f32)> = (0..n)
        .map(|k| {
            let y = 1. - 2. * (k as f32 + 0.5) / n as f32;
            let (rr, a) = (
                (1. - y * y).sqrt(),
                k as f32 * 2.399_963 + r.range(-0.35, 0.35),
            );
            let u = v3(a.cos() * rr, y + r.range(-0.2, 0.2), a.sin() * rr).norm();
            (u, r.range(0.84, 0.97))
        })
        .collect();
    // Each face: a big square on its flat, cut down by all the others.
    for (i, &(u, far)) in cuts.iter().enumerate() {
        let side = if u.y.abs() < 0.9 {
            v3(0., 1., 0.)
        } else {
            v3(1., 0., 0.)
        };
        let s = u.cross(side).norm();
        let t = u.cross(s);
        let c = u * far;
        let mut face = vec![
            c + s * 4. + t * 4.,
            c + t * 4. - s * 4.,
            c - s * 4. - t * 4.,
            c + s * 4. - t * 4.,
        ];
        for (j, &(v, d)) in cuts.iter().enumerate() {
            if i == j {
                continue;
            }
            let mut kept = vec![];
            for k in 0..face.len() {
                let (p, q) = (face[k], face[(k + 1) % face.len()]);
                let (a, b) = (p.dot(v) - d, q.dot(v) - d);
                if a <= 0. {
                    kept.push(p);
                }
                if (a < 0.) != (b < 0.) && (a - b).abs() > 1e-6 {
                    kept.push(p + (q - p) * (a / (a - b)));
                }
            }
            face = kept;
        }
        if face.len() < 3 {
            continue;
        }
        // Each face a shade of its own, so they read as facets on any side of the light.
        // (one in five catches the light: ore, not rock)
        let k = [1., 0.84, 1.1, 0.93, 1.35][i % 5];
        for j in 1..face.len() - 1 {
            b.tri(
                face[0],
                face[j],
                face[j + 1],
                [k, k, k],
                Some(V3::ZERO),
                false,
            );
        }
    }
    b
}
/// Where a chunk is drawn: its place, its turn (tipped a little), its size.
fn place(c: &Chunk) -> M4 {
    M4::t(c.pos.x, c.pos.y, c.pos.z)
        * M4::ry(c.turn)
        * M4::rx((c.seed % 11) as f32 * 0.57)
        * M4::s1(c.r() * 1.08)
}

impl Scene {
    pub(super) fn draw_ore(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        if g.chunks.is_empty() {
            return;
        }
        let shapes = self
            .chunks
            .take()
            .unwrap_or_else(|| (0..SHAPES).map(|k| chunk_mesh(k).upload(gl)).collect());
        let col = ore::col(g);
        let shape = |c: &Chunk| &shapes[c.seed as usize % SHAPES];
        for (i, c) in g.chunks.iter().enumerate() {
            let d = hypot2(c.pos.x - eye.x, c.pos.z - eye.z);
            // (all in the ground, it isn't there to see, even from a camera down in the ground)
            if d > fog_far + 10. || c.bare <= 0. {
                continue;
            }
            let flash = c.flash / ore::FLASH_T;
            let lit = col.map(|v| v + (1. - v) * flash * 0.8);
            self.glow(gl, g, Thing::Chunk(i));
            gl.draw(shape(c), &place(c), lit, flash * 0.7);
            self.no_glow(gl);
        }
        // The one the digger senses, through the ground: faint far off, plainer the nearer.
        let sensed = g.digger.as_ref().filter(|_| g.digging()).and_then(|d| {
            let at = d.ore_near?;
            let c = g.chunks.iter().find(|c| (c.pos - at).len() < 0.1)?;
            Some((c, 1. - (at - d.pos).len() / stompy_sim::digger::SENSE))
        });
        if let Some((c, k)) = sensed {
            let k = clamp(k, 0., 1.);
            // Swelling a little with each ping's beat.
            let beat = 0.85 + 0.15 * (g.time * (3. + 5. * k)).sin();
            gl.depth(false, false);
            gl.dither((SEEN[0] + (SEEN[1] - SEEN[0]) * k) * beat);
            gl.draw(shape(c), &place(c), col.map(|v| (v * 1.25).min(1.)), 0.25);
            gl.dither(1.);
            gl.depth(true, true);
        }
        // One pointed out: what's still in the ground of it shows through, in the glow's colour.
        for (i, c) in g.chunks.iter().enumerate() {
            if self.marked(Thing::Chunk(i)) {
                gl.depth(false, false);
                gl.dither(0.2 + 0.1 * (g.time * GLOW_BEAT).sin());
                gl.draw(shape(c), &place(c), GLOW, 1.);
                gl.dither(1.);
                gl.depth(true, true);
            }
        }
        self.chunks = Some(shapes);
    }
    /// The ore glinting on its bare faces: small stars in the ore's own colour, near the eye, on
    /// the side turned to it, each twinkling now and then.
    pub(super) fn draw_glints(&mut self, g: &Game, eye: V3) {
        let col = ore::col(g).map(|v| (v * 1.3 + 0.2).min(1.));
        for c in &g.chunks {
            let to = eye - c.pos;
            let d = to.len();
            if c.bare <= 0. || d > 140. {
                continue;
            }
            for k in (0..POINTS).step_by(2) {
                let u = ore::way(k);
                if u.dot(to) <= 0. || !ore::open_at(&g.ter, c, u) {
                    continue;
                }
                let p = c.pos + u * (c.r() + 0.12);
                // Each its own beat: out most of the time, a quick flare now and then.
                let h = ((c.seed + k as u32 * 97) as f32 * 12.9898).sin() * 43758.547;
                let h = h - h.floor();
                let s = (g.time * (2. + h * 3.) + h * 40.).sin();
                if s < 0.75 {
                    continue;
                }
                let k = (s - 0.75) * 4. * (0.25 + d * 0.004);
                let (r, u) = (self.right * k, self.up * k);
                let mm = M4([
                    r.x, r.y, r.z, 0., u.x, u.y, u.z, 0., 0., 0., 1., 0., p.x, p.y, p.z, 1.,
                ]);
                self.batch.fx(Fx::Star, true, &mm, col, 1.);
            }
        }
    }
}
