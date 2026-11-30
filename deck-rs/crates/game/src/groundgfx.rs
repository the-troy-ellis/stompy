//! Drawing the diggable ground in play (docs/specs/09-ground.md, part 2).
//!
//! The ground is drawn in squares of 4 × 4 chunk columns (256 m), each one draw:
//! - **near** the eye (its middle within `NEAR`), in full detail: every chunk's surface, built on
//!   worker threads, joined into one mesh for the square;
//! - **far**, as a light mesh of the top of the ground on a 16 m step (a crater still shows as a
//!   dip), drawn a metre low so the seams with the near squares tuck under.
//!
//! A chunk the sim changed (its version went up) is copied out and rebuilt on a worker; when every
//! chunk of a near square is current, the square's mesh is uploaded again. A far square's mesh is
//! rebuilt on the spot when any of its chunks changed (it is small). Detail is dropped for squares
//! that move out past `FAR`, so memory follows the eye.
use crate::gl::{Gl, Mesh};
use crate::surface::{Mesher, Paint, Surface};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use stompy_sim::ground::{Grid, MeshJob, CH};
use stompy_sim::math::*;

/// A square's side in metres; its chunk columns a side follow from the grid's cell (4 at 4 m,
/// 8 at 2 m).
const SQ_M: f32 = 256.;
fn sq_of(grid: &Grid) -> usize {
    ((SQ_M / (CH as f32 * grid.cell)).round() as usize).max(1)
}
/// Within this of the eye a square is drawn in detail; past `FAR` its detail is let go.
const NEAR: f32 = 280.;
const FAR: f32 = 440.;
/// The far mesh's step, and how far down it sits.
const STEP: f32 = 16.;
const TUCK: f32 = 1.;

/// How many threads rebuild chunks: all but the game's own and one spare, at most four.
fn workers() -> usize {
    std::thread::available_parallelism()
        .map_or(2, |n| n.get())
        .saturating_sub(2)
        .clamp(1, 4)
}
/// A chunk built: its id, the version it was built from, its surface and its ore glints.
type Done = (usize, u32, Vec<f32>, Vec<[f32; 6]>);
/// A chunk's last build: its version, surface and glints.
type Built = (u32, Vec<f32>, Vec<[f32; 6]>);

struct Square {
    /// The chunks in it (all its layers).
    chunks: Vec<usize>,
    centre: V3,
    /// The far mesh and the versions it was made from (their sum).
    far: Option<Mesh>,
    far_ver: u64,
    /// The near mesh, and whether its chunks have changed since it was made.
    near: Option<Mesh>,
    near_stale: bool,
    /// Wanted in detail now.
    want: bool,
}
pub struct GridGfx {
    squares: Vec<Square>,
    /// Squares along x, and the grid's chunks along x: to find a chunk's square.
    nsx: usize,
    /// Chunk columns a square side.
    sq: usize,
    ncx: usize,
    ncz: usize,
    /// Each chunk's surface as last built, and the version it was built from (near squares only).
    data: HashMap<usize, Built>,
    /// The version a worker is on for each chunk, if any.
    asked: Vec<Option<u32>>,
    jobs: Option<Sender<(MeshJob, Paint)>>,
    done: Receiver<Done>,
    threads: Vec<std::thread::JoinHandle<()>>,
    /// For the readout: chunks rebuilt so far, and the last frame's own share in ms.
    pub rebuilt: usize,
    pub frame_ms: f32,
}

fn square_ver(grid: &Grid, sq: &Square) -> u64 {
    sq.chunks.iter().map(|&id| grid.ver[id] as u64).sum()
}
/// The far mesh of a square: the top of the ground on a 16 m step.
fn far_mesh(gl: &Gl, grid: &Grid, sq: &Square, paint: &Paint) -> Option<Mesh> {
    let (cx, _, cz) = grid.chunk_of(sq.chunks[0]);
    let side = (sq_of(grid) * CH) as f32 * grid.cell;
    let o = grid.pos(cx * CH, 0, cz * CH);
    let n = (side / STEP) as usize;
    let h = |i: usize, k: usize| {
        let (x, z) = (o.x + i as f32 * STEP, o.z + k as f32 * STEP);
        v3(x, grid.height(x, z) - TUCK, z)
    };
    let mut data = Vec::with_capacity(n * n * 54);
    for k in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (h(i, k), h(i + 1, k), h(i, k + 1), h(i + 1, k + 1));
            for t in [[a, c, b], [b, c, d]] {
                let mut nn = (t[1] - t[0]).cross(t[2] - t[0]).norm();
                if nn.y < 0. {
                    nn = nn * -1.;
                }
                let mid = (t[0] + t[1] + t[2]) * (1. / 3.);
                let top = stompy_sim::ground::layer(0.5, mid, grid.seed, grid.place);
                let col = paint.face(top, mid, nn, 0);
                for v in t {
                    data.extend_from_slice(&[
                        v.x, v.y, v.z, nn.x, nn.y, nn.z, col[0], col[1], col[2],
                    ]);
                }
            }
        }
    }
    Some(gl.upload(&data))
}

impl GridGfx {
    /// The ground drawn for a new match: every far square at once, and the squares near `eye` in
    /// detail, built across the threads so nothing pops in.
    pub fn new(gl: &Gl, grid: &Grid, paint: Paint, eye: V3) -> GridGfx {
        let (jobs, rx) = channel::<(MeshJob, Paint)>();
        let (tx, done) = channel::<Done>();
        let rx = Arc::new(Mutex::new(rx));
        let threads = (0..workers())
            .map(|_| {
                let (rx, tx) = (rx.clone(), tx.clone());
                std::thread::spawn(move || {
                    let (mut m, mut s) = (Mesher::default(), Surface::default());
                    loop {
                        let next = rx.lock().map(|r| r.recv());
                        let Ok(Ok((job, paint))) = next else {
                            return; // the game is done with this ground
                        };
                        m.mesh_job(&job, &paint, &mut s);
                        if tx
                            .send((
                                job.id,
                                job.ver,
                                std::mem::take(&mut s.data),
                                std::mem::take(&mut s.glints),
                            ))
                            .is_err()
                        {
                            return;
                        }
                    }
                })
            })
            .collect();
        let sq = sq_of(grid);
        let (nsx, nsz) = (grid.ncx.div_ceil(sq), grid.ncz.div_ceil(sq));
        let mut squares = Vec::with_capacity(nsx * nsz);
        for sz in 0..nsz {
            for sx in 0..nsx {
                let mut chunks = vec![];
                for cy in 0..grid.ncy {
                    for cz in sz * sq..((sz + 1) * sq).min(grid.ncz) {
                        for cx in sx * sq..((sx + 1) * sq).min(grid.ncx) {
                            chunks.push((cy * grid.ncz + cz) * grid.ncx + cx);
                        }
                    }
                }
                let (cx, _, cz) = grid.chunk_of(chunks[0]);
                let half = (sq * CH) as f32 * grid.cell * 0.5;
                let c = grid.pos(cx * CH, 0, cz * CH) + v3(half, 0., half);
                let centre = v3(c.x, grid.height(c.x, c.z), c.z);
                squares.push(Square {
                    chunks,
                    centre,
                    far: None,
                    far_ver: 0,
                    near: None,
                    near_stale: false,
                    want: false,
                });
            }
        }
        let mut gfx = GridGfx {
            squares,
            nsx,
            sq,
            ncx: grid.ncx,
            ncz: grid.ncz,
            data: HashMap::new(),
            asked: vec![None; grid.chunks()],
            jobs: Some(jobs),
            done,
            threads,
            rebuilt: 0,
            frame_ms: 0.,
        };
        for i in 0..gfx.squares.len() {
            let sq = &gfx.squares[i];
            let (mesh, ver) = (far_mesh(gl, grid, sq, &paint), square_ver(grid, sq));
            gfx.squares[i].far = mesh;
            gfx.squares[i].far_ver = ver;
        }
        // The near squares' chunks, built now across the threads.
        let ids: Vec<usize> = gfx
            .squares
            .iter()
            .filter(|s| hypot2(s.centre.x - eye.x, s.centre.z - eye.z) < NEAR)
            .flat_map(|s| s.chunks.iter().copied())
            .filter(|&id| grid.is_mixed(id))
            .collect();
        let k = workers();
        let built: Vec<Done> = std::thread::scope(|sc| {
            let parts: Vec<_> = ids
                .chunks(ids.len().div_ceil(k).max(1))
                .map(|part| {
                    sc.spawn(move || {
                        let (mut m, mut s) = (Mesher::default(), Surface::default());
                        part.iter()
                            .map(|&id| {
                                let job = grid.job(id);
                                m.mesh_job(&job, &paint, &mut s);
                                (
                                    id,
                                    job.ver,
                                    std::mem::take(&mut s.data),
                                    std::mem::take(&mut s.glints),
                                )
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            parts
                .into_iter()
                .flat_map(|p| p.join().expect("a ground thread"))
                .collect()
        });
        for (id, ver, d, gl) in built {
            gfx.data.insert(id, (ver, d, gl));
        }
        gfx.update(gl, grid, paint, eye);
        gfx
    }
    /// Has every surface-crossing chunk of a square been built (from any version: one a frame
    /// behind is drawn while the current one is on its way)?
    fn ready(&self, grid: &Grid, sq: &Square) -> bool {
        sq.chunks
            .iter()
            .all(|&id| !grid.is_mixed(id) || self.data.contains_key(&id))
    }
    fn square_of(&self, id: usize) -> usize {
        let (cx, cz) = (id % self.ncx, (id / self.ncx) % self.ncz);
        (cz / self.sq) * self.nsx + cx / self.sq
    }
    /// Once a frame: which squares are near, the work for the threads, and what they finished.
    pub fn update(&mut self, gl: &Gl, grid: &Grid, paint: Paint, eye: V3) {
        let t = std::time::Instant::now();
        // What the workers have finished.
        while let Ok((id, ver, d, glints)) = self.done.try_recv() {
            if self.asked[id] == Some(ver) {
                self.asked[id] = None;
            }
            let sq = self.square_of(id);
            if self.squares[sq].want {
                self.data.insert(id, (ver, d, glints));
                self.squares[sq].near_stale = true;
                self.rebuilt += 1;
            }
        }
        for i in 0..self.squares.len() {
            let dist = {
                let c = self.squares[i].centre;
                hypot2(c.x - eye.x, c.z - eye.z)
            };
            // Far: keep the light mesh current; let the detail go once well away.
            let fv = square_ver(grid, &self.squares[i]);
            if fv != self.squares[i].far_ver {
                if let Some(old) = self.squares[i].far.take() {
                    gl.free(old);
                }
                let mesh = far_mesh(gl, grid, &self.squares[i], &paint);
                self.squares[i].far = mesh;
                self.squares[i].far_ver = fv;
                self.squares[i].near_stale = true;
            }
            if dist > FAR {
                if self.squares[i].want {
                    self.squares[i].want = false;
                    if let Some(old) = self.squares[i].near.take() {
                        gl.free(old);
                    }
                    for id in &self.squares[i].chunks {
                        self.data.remove(id);
                    }
                }
                continue;
            }
            if dist < NEAR {
                self.squares[i].want = true;
            }
            if !self.squares[i].want {
                continue;
            }
            // Near: ask for every chunk that isn't current.
            if let Some(jobs) = &self.jobs {
                for &id in &self.squares[i].chunks {
                    let v = grid.ver[id];
                    let current = self.data.get(&id).is_some_and(|(dv, ..)| *dv == v);
                    if !grid.is_mixed(id) || current || self.asked[id] == Some(v) {
                        continue;
                    }
                    self.asked[id] = Some(v);
                    let _ = jobs.send((grid.job(id), paint));
                }
            }
            // All current: join them into the square's mesh.
            let sq = &self.squares[i];
            if (sq.near.is_none() || sq.near_stale) && self.ready(grid, sq) {
                let mut all = vec![];
                for id in &sq.chunks {
                    if let Some((_, d, _)) = self.data.get(id) {
                        all.extend_from_slice(d);
                    }
                }
                let sq = &mut self.squares[i];
                if let Some(old) = sq.near.take() {
                    gl.free(old);
                }
                if !all.is_empty() {
                    sq.near = Some(gl.upload(&all));
                }
                sq.near_stale = false;
            }
        }
        self.frame_ms = t.elapsed().as_secs_f32() * 1000.;
    }
    /// The meshes to draw: each square within `far` of the eye and not behind it (looking along
    /// `dir`), in detail when that's ready, else its light mesh.
    pub fn visible(&self, eye: V3, dir: V3, far: f32) -> impl Iterator<Item = &Mesh> {
        self.squares.iter().filter_map(move |s| {
            let to = s.centre - eye;
            // A square is 256 m a side: anything within its half diagonal counts.
            if hypot2(to.x, to.z) > far + 180. || to.dot(dir) < -180. {
                return None;
            }
            if s.want {
                s.near.as_ref().or(s.far.as_ref())
            } else {
                s.far.as_ref()
            }
        })
    }
    /// Where the drawn ground near the eye cuts ore seams: a point and normal on each face of ore.
    pub fn glints(&self) -> impl Iterator<Item = &[f32; 6]> {
        self.data.values().flat_map(|(_, _, g)| g.iter())
    }
    /// Frees the meshes and lets the workers go.
    pub fn free(mut self, gl: &Gl) {
        self.jobs = None;
        for s in self.squares.drain(..) {
            for m in [s.far, s.near].into_iter().flatten() {
                gl.free(m);
            }
        }
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }
}
