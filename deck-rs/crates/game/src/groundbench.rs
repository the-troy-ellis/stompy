//! The ground's measurements (docs/specs/09-ground.md, part 1). The diggable ground standing
//! alone: the whole map built and drawn, a digger boring a tube at full speed, craters from big
//! weapons, sight rays, and memory, at 4 m and at 2 m. Run from the command line
//! (`--ground-bench`) or the DEVELOPER screen; the lines are saved next to the settings.
use crate::surface::{Mesher, Surface};
use std::time::Instant;
use stompy_sim::ground::Grid;
use stompy_sim::math::*;
use stompy_sim::rng::Rng;
use stompy_sim::terrain::Terrain;

fn ms(t: Instant) -> f32 {
    t.elapsed().as_secs_f32() * 1000.
}
/// Mean and worst of a list of times.
fn spread(v: &[f32]) -> (f32, f32) {
    let mean = v.iter().sum::<f32>() / v.len().max(1) as f32;
    (mean, v.iter().cloned().fold(0., f32::max))
}

/// Meshes every chunk waiting, nearest `near` first: the time for each, and the triangles.
fn remesh(g: &mut Grid, m: &mut Mesher, s: &mut Surface, near: V3) -> (Vec<f32>, usize) {
    let mut times = vec![];
    let mut tris = 0;
    for id in g.take_dirty(near) {
        if !g.is_mixed(id) {
            continue;
        }
        let t = Instant::now();
        m.mesh(g, id, s);
        times.push(ms(t));
        tris += s.tris();
    }
    (times, tris)
}

/// A digger boring for `secs` at `speed` m/s, `depth` m under the surface (dipping and rising),
/// a tube `r` across: each frame its bite and the remeshing it causes.
fn bore(g: &mut Grid, secs: f32, speed: f32, r: f32, out: &mut Vec<String>, label: &str) {
    let (mut m, mut s) = (Mesher::default(), Surface::default());
    let (mut carve, mut mesh, mut per) = (vec![], vec![], vec![]);
    let span = g.corners().0 as f32 * g.cell;
    let start = v3(-span * 0.35, 0., -span * 0.1);
    let mut prev: Option<V3> = None;
    let frames = (secs * 60.) as usize;
    for f in 0..frames {
        let t = f as f32 / 60.;
        // A long curve across the map, dipping between 6 m and 30 m down.
        let x = start.x + speed * t;
        let z = start.z + (t * 0.4).sin() * 60.;
        let depth = 18. + 12. * (t * 0.7).sin();
        let p = v3(x, g.height(x, z).max(0.) - depth, z);
        let a = prev.unwrap_or(p);
        let t0 = Instant::now();
        g.carve(a, p, r);
        carve.push(ms(t0));
        let t1 = Instant::now();
        let (times, _) = remesh(g, &mut m, &mut s, p);
        mesh.push(ms(t1));
        per.extend(times);
        prev = Some(p);
    }
    let (cm, cw) = spread(&carve);
    let (mm, mw) = spread(&mesh);
    let (pm, pw) = spread(&per);
    out.push(format!(
        "{label}: {:.0} M OF TUBE AT {:.0} M/S",
        speed * secs,
        speed
    ));
    out.push(format!(
        "  DIG {:.2} MS A FRAME (WORST {:.2})   REDRAW {:.2} MS (WORST {:.2})",
        cm, cw, mm, mw
    ));
    out.push(format!(
        "  {:.1} CHUNKS A FRAME, {:.2} MS EACH (WORST {:.2})",
        per.len() as f32 / frames as f32,
        pm,
        pw
    ));
}

/// `n` craters of radius `r` across the map: each one's dig and redraw.
fn craters(g: &mut Grid, n: usize, r: f32, rng: &mut Rng, out: &mut Vec<String>) {
    let (mut m, mut s) = (Mesher::default(), Surface::default());
    let span = g.corners().0 as f32 * g.cell;
    let mut each = vec![];
    for _ in 0..n {
        let (x, z) = (rng.range(-0.45, 0.45) * span, rng.range(-0.45, 0.45) * span);
        let c = v3(x, g.height(x, z), z);
        let t = Instant::now();
        g.carve(c, c, r);
        remesh(g, &mut m, &mut s, c);
        each.push(ms(t));
    }
    let (mean, worst) = spread(&each);
    out.push(format!(
        "{n} CRATERS OF {r:.1} M: {mean:.2} MS EACH (WORST {worst:.2}), DIG AND REDRAW"
    ));
}

/// Loose ground settling after the digs so far: each step's cost (the game runs one every fourth
/// frame) and its redraw, until it stops.
fn settling(g: &mut Grid, out: &mut Vec<String>) {
    let (mut m, mut s) = (Mesher::default(), Surface::default());
    let (mut steps, mut redraw, mut moved) = (vec![], vec![], 0);
    while g.settling() > 0 && steps.len() < 200 {
        let t = Instant::now();
        moved += g.settle().iter().map(|b| b.moved).sum::<usize>();
        steps.push(ms(t));
        let t = Instant::now();
        remesh(g, &mut m, &mut s, V3::ZERO);
        redraw.push(ms(t));
    }
    let (sm, sw) = spread(&steps);
    let (rm, rw) = spread(&redraw);
    out.push(format!(
        "  SAND SETTLING: {} STEPS, {} CORNERS MOVED, {:.2} MS A STEP (WORST {:.2}), REDRAW {:.2} (WORST {:.2})",
        steps.len(),
        moved,
        sm,
        sw,
        rm,
        rw
    ));
}

/// The measurements, as lines to show and save.
pub fn run() -> Vec<String> {
    let mut out = vec![];
    let ter = Terrain::new(7, false);
    let full = ter.hx * 2.;
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    out.push(format!("GROUND TEST   {} THREADS", threads));

    // The whole map at 4 m.
    let t = Instant::now();
    let mut g = Grid::from_terrain(&ter, 4., full, 24.);
    let build = ms(t);
    let (nx, ny, nz) = g.corners();
    let (mixed, bytes) = g.memory();
    out.push(format!(
        "4 M GRID {}X{}X{} CORNERS: BUILT IN {:.0} MS, {} OF {} CHUNKS STORED, {:.1} MB",
        nx,
        ny,
        nz,
        build,
        mixed,
        g.chunks(),
        bytes as f32 / 1e6
    ));
    let (mut m, mut s) = (Mesher::default(), Surface::default());
    let (mut each, mut tris) = (vec![], 0);
    let t = Instant::now();
    for id in 0..g.chunks() {
        if !g.is_mixed(id) {
            continue;
        }
        let t1 = Instant::now();
        m.mesh(&g, id, &mut s);
        each.push(ms(t1));
        tris += s.tris();
    }
    let first = ms(t);
    let (mean, worst) = spread(&each);
    out.push(format!(
        "  FIRST DRAW OF THE WHOLE MAP: {:.0} MS ON ONE THREAD, {} TRIANGLES",
        first, tris
    ));
    out.push(format!("  A CHUNK: {:.2} MS (WORST {:.2})", mean, worst));
    g.take_dirty(V3::ZERO);

    // The digger at full speed, then craters, then sight.
    bore(&mut g, 10., 20., 3., &mut out, "BORING");
    bore(&mut g, 5., 40., 3., &mut out, "BORING FAST");
    let mut rng = Rng::new(11);
    craters(&mut g, 30, 6., &mut rng, &mut out);
    craters(&mut g, 30, 3.5, &mut rng, &mut out);
    settling(&mut g, &mut out);
    let t = Instant::now();
    let mut hits = 0;
    for _ in 0..2000 {
        let (x, z) = (rng.range(-800., 800.), rng.range(-800., 800.));
        let o = v3(x, g.height(x, z) + 8., z);
        let a = rng.range(0., TAU);
        let d = v3(a.cos(), -0.02, a.sin()).norm();
        hits += g.ray(o, d, 500.).is_some() as usize;
    }
    let rays = ms(t);
    out.push(format!(
        "2000 SIGHT RAYS OF 500 M: {:.1} MS IN ALL ({} HIT GROUND)",
        rays, hits
    ));
    let (mixed2, bytes2) = g.memory();
    out.push(format!(
        "AFTER THE DIGGING: {} CHUNKS STORED (+{}), {:.1} MB",
        mixed2,
        mixed2 - mixed,
        bytes2 as f32 / 1e6
    ));

    // Fine ground: 2 m over 512 m.
    let t = Instant::now();
    let mut f = Grid::from_terrain(&ter, 2., 512., 24.);
    let fb = ms(t);
    let (fm, fbytes) = f.memory();
    out.push(format!(
        "2 M GRID OVER 512 M: BUILT IN {:.0} MS, {} CHUNKS, {:.1} MB",
        fb,
        fm,
        fbytes as f32 / 1e6
    ));
    bore(&mut f, 8., 20., 3., &mut out, "BORING AT 2 M");
    craters(&mut f, 20, 6., &mut rng, &mut out);
    settling(&mut f, &mut out);
    out
}

fn saved_path() -> std::path::PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        })
        .join("stompy-rs")
        .join("ground-test.txt")
}
/// Runs the measurements and saves them next to the settings, for the owner to send back.
pub fn run_and_save() -> Vec<String> {
    let lines = run();
    let path = saved_path();
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(path, lines.join("\n") + "\n");
    lines
}
/// The last run's lines, if there was one.
pub fn last() -> Vec<String> {
    std::fs::read_to_string(saved_path())
        .map(|s| s.lines().map(String::from).collect())
        .unwrap_or_default()
}

/// A patch of dug ground as a Wavefront file, to look at (the tools): a tube bored under a
/// dune that surfaces, a crater, and a shaft, at `cell` metres.
pub fn dump_obj(path: &str, cell: f32) {
    let ter = Terrain::new(7, false);
    let mut g = Grid::from_terrain(&ter, cell, 192., 24.);
    let y = |g: &Grid, x: f32| g.height(x, 0.);
    // A tube under the ground that rises and bursts out at the far end.
    let mut prev = None;
    for i in 0..=60 {
        let x = -80. + i as f32 * 2.4;
        let depth = (14. - i as f32 * 0.3).max(-4.);
        let p = v3(x, y(&g, x) - depth, (i as f32 * 0.05).sin() * 10.);
        g.carve(prev.unwrap_or(p), p, 3.);
        prev = Some(p);
    }
    let c = v3(-30., g.height(-30., 40.), 40.);
    g.carve(c, c, 7.);
    let d = v3(40., g.height(40., -40.), -40.);
    g.carve(d + v3(0., 4., 0.), d - v3(0., 24., 0.), 5.);
    let (mut m, mut s) = (Mesher::default(), Surface::default());
    let mut obj = String::new();
    let mut n = 0;
    for id in 0..g.chunks() {
        if !g.is_mixed(id) {
            continue;
        }
        m.mesh(&g, id, &mut s);
        for tri in s.data.chunks(27) {
            for v in tri.chunks(9) {
                obj += &format!("v {} {} {} {} {} {}\n", v[0], v[1], v[2], v[6], v[7], v[8]);
            }
            obj += &format!("f {} {} {}\n", n + 1, n + 2, n + 3);
            n += 3;
        }
    }
    let _ = std::fs::write(path, obj);
}
