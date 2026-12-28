//! The 3D view: the sky, the ground, every mech posed from its planted feet,
//! the shots, beams, debris, wrecks and effects, and the cockpit camera with
//! its kick, bob, shake, wobble and heat sway.
use crate::anim::{self, Anim};
use crate::gl::{Gl, Mesh, Mode};
use crate::mesh::*;
use stompy_sim::data::*;
use stompy_sim::gait::solve_knee;
use stompy_sim::geom::{center_of, eye_of};
use stompy_sim::mark::{Mark, Thing};
use stompy_sim::math::*;
use stompy_sim::melee::melee_pose;
use stompy_sim::state::fog_of;
use stompy_sim::*;

mod cities;
mod crowd;
mod digger;
mod effects;
mod hall;
mod mechs;
mod ore;
mod shoot;
mod works;
pub use hall::{BotAt, HallView};
pub use shoot::Shot;

/// How far round the line of sight to the digger the ground is dithered away, at the digger's
/// end (half that at the camera's).
const CUT_R: f32 = 3.2;
/// With the camera above (`digcam`'s `HIGH_BACK`), this wide: its tunnel round it and the ones
/// near it show through the ground.
const CUT_WIDE: f32 = 9.;
/// What's pointed out glows this (nobody's paint, on nobody's ground), its beat this quick
/// (rad/s).
const GLOW: [f32; 3] = [0.55, 1., 0.85];
const GLOW_BEAT: f32 = 4.;
pub struct Scene {
    parts: Vec<Option<MechParts>>,
    /// The plain models, drawn far off (`LOD_FAR`).
    boxes: Vec<Option<MechParts>>,
    /// This frame's drawing, gathered by shape.
    batch: Batch,
    /// Where the camera is this frame (for the detail by distance).
    eye: V3,
    /// How much the ground between the camera and the digger is dithered away (0 none, 1 all
    /// it will): eased in while ground blocks the line of sight underground, out when it doesn't.
    cut_k: f32,
    /// The digger's camera back along its tunnel, as it was (the narrow cut, `CUT_R`).
    pub tunnel_low: bool,
    /// Outside your demigod at home: where it stands. What's built between the camera and it is
    /// dithered away (docs/specs/30-outside-at-home.md).
    pub see_through: Option<V3>,
    /// The cockpit's own guns this frame: where the real muzzle is (the sim fires from it) and
    /// where the drawn barrel's tip is, so your beams leave the barrels you see (bug 2).
    cockpit_guns: Vec<(V3, V3)>,
    /// The demigod's head round the eye, built the first time it's needed, rebuilt for another
    /// chassis.
    head: Option<crate::cockpit::Cockpit>,
    /// Forces what the head shows (the tools' mockups): 0 cool, 1 hot, 2 critical, 3 off, 4 hurt,
    /// 5 glare, 6 nearly destroyed, 7 pleased, 8 sleepy, 9 pain, 10 locked, 11 and 12 a blink.
    pub cockpit_pose: Option<u8>,
    fx: Vec<Mesh>,
    sky: Mesh,
    ground: Vec<(Mesh, V3)>,
    /// What the drawn ground was built for: the seed, the place, and whether it's the diggable
    /// ground (and which one: its address, as a new match makes a new one).
    world: Option<(u32, Biome, usize)>,
    /// The diggable ground's chunks, when the game plays on it (docs/specs/09-ground.md).
    pub grid_gfx: Option<crate::groundgfx::GridGfx>,
    inst: Vec<f32>,
    right: V3,
    /// Where the camera looks this frame (for skipping ground behind it).
    look: V3,
    up: V3,
    /// The camera's half-height at a metre ahead (tan of half its field of view), and its width
    /// over height, this frame (to place things toward the screen's edges).
    tan_y: f32,
    aspect: f32,
    jitter: f32,
    /// The dither's cell in pixels (0: smooth), from SETTINGS.
    pub cell: u32,
    /// The dither's pattern (`dither.rs`; 0 is the look), from DEVELOPER or `--pattern`.
    pub pattern: usize,
    /// Frames drawn, for a pattern that changes every frame.
    pub frame: u32,
    /// Model detail: 0 the boxes, 1 or 2 the detailed models where there are some.
    pub detail: u8,
    /// Each home's meshes, by its seed, storeys, side and finish (rich inside a wall;
    /// `citygfx::home_meshes`), and how many were built this frame (a few a frame, so a city
    /// coming into view doesn't hitch).
    homes: std::collections::HashMap<
        (u32, u64, u8, crate::citygfx::Class),
        crate::citygfx::HomeMeshes,
    >,
    /// The shot-up ones as they are now, and what they were built from (`ids_key`): one a home,
    /// built over as it's hit.
    hurt_homes: std::collections::HashMap<
        (u32, u8, crate::citygfx::Class),
        (u64, crate::citygfx::HomeMeshes),
    >,
    home_builds: usize,
    /// What's pointed out this frame.
    marks: Vec<Mark>,
    /// Each city's wall and sprawl, if it has them (`sprawlgfx`), by city.
    sprawl: Vec<Option<crate::sprawlgfx::SprawlMeshes>>,
    /// Each mech's face (`pupil.rs`): its mood and how its pupils show it, by index.
    faces: Vec<Option<crate::pupil::Face>>,
    /// The digger's model, built the first time it's needed (`models::digger`).
    digger: Option<DiggerMeshes>,
    /// Past its top speed, the streaks rushing past it (`digger::Streak`), the game's time they
    /// were last aged at, and a little noise of their own for where they go.
    streaks: Vec<digger::Streak>,
    streaks_t: f32,
    streak_rng: u32,
    streak_carry: f32,
    /// The tiny robots' three shapes in each side's paint (`models::cultist`), built when first
    /// drawn; and a line-up of them for the tools' look at them (`--crowd-look`): where, facing,
    /// which shape, which side, how tall.
    bots: Option<Vec<Mesh>>,
    /// The Hall of Legends, while you're in it.
    hall: hall::HallGfx,
    /// The chunks of ore's shapes (`ore.rs`).
    chunks: Option<Vec<Mesh>>,
    /// The cities' furnaces, surgeons and buildings, built on first use.
    cities: Option<crate::citygfx::CityMeshes>,
    pub mock_crowd: Vec<(V3, f32, usize, u8, f32)>,
    /// Each mech's drawn-only motion (`anim.rs`), by index.
    anims: Vec<Option<Anim>>,
    /// Each thrown or dying mech's ragdoll (drawn only).
    rags: Vec<Option<crate::ragdoll::Ragdoll>>,
}
/// A fixed camera instead of the cockpit (the menu's turntable).
#[derive(Clone, Copy)]
pub struct Cam {
    pub eye: V3,
    pub at: V3,
    pub fov: f32,
    /// Turned about the way it looks, radians (+ tips the view's top to the left).
    pub roll: f32,
}
fn fx_index(k: Fx) -> usize {
    FX_ALL.iter().position(|&f| f == k).unwrap()
}
fn fx_mesh(s: &Scene, k: Fx) -> &Mesh {
    &s.fx[fx_index(k)]
}
/// Past this distance a mech is drawn with its plain model and no drawn-only motion: at 120 m
/// it is a few dozen pixels tall.
const LOD_FAR: f32 = 120.;
/// Within this of the eye (times its size) a demigod's pupils are expressive; further off, still
/// teal dots, drawn at least this wide a metre away (about a pixel and a half on the Deck).
const FACE_NEAR: f32 = 60.;
const DOT_MIN: f32 = 0.0022;
/// The cockpit's own guns: their scale, and where the shoulders sit from the eye (sideways, up,
/// forward): outside the window, so each barrel reaches in from behind the frame and its back end
/// never shows (the owner, 2026-11-28: the arms floated, attached to nothing).
const COCKPIT_ARM: f32 = 0.55;
const COCKPIT_SHOULDER: [f32; 3] = [2.1, 0.22, 1.3];
/// PURPLE PUNCHER's fists from inside: smaller, held out ahead (tipped forward, so the wrist faces
/// the eye), and showing through the bottom corners of its slit, like looking out over your own
/// knuckles.
const COCKPIT_FISTS: [f32; 3] = [1.97, -0.9, 1.48];
const COCKPIT_FIST: f32 = 0.4;
const COCKPIT_FIST_TIP: f32 = -1.2;
/// A piece of a chassis, for the batch.
#[derive(Clone, Copy)]
enum Slot {
    Hip,
    ULeg,
    LLeg,
    Foot,
    Plate,
    Torso,
    Arm,
    Barrel,
    Fist,
    Wreck,
    PodL,
    PodR,
    Antenna,
    Toe1,
    Toe2,
}
const SLOTS: usize = 15;
/// Two sides, two paints: a chassis's models are built once a side.
const SIDES: usize = 2;
/// Which model set: a side's paint on a chassis.
fn kit(ch: Ch, team: u8) -> usize {
    (team as usize).min(SIDES - 1) * Ch::N + ch.i()
}
fn slot_mesh(p: &MechParts, s: usize) -> Option<&Mesh> {
    match s {
        0 => Some(&p.hip),
        1 => Some(&p.uleg),
        2 => Some(&p.lleg),
        3 => Some(&p.foot),
        4 => Some(&p.plate),
        5 => Some(&p.torso),
        6 => Some(&p.arm),
        7 => p.barrel.as_ref(),
        8 => p.fist.as_ref(),
        9 => Some(&p.wreck),
        10 => p.pods.as_ref().map(|q| &q[0]),
        11 => p.pods.as_ref().map(|q| &q[1]),
        12 => p.antenna.as_ref(),
        13 => p.toe1.as_ref(),
        _ => p.toe2.as_ref(),
    }
}
/// A frame's drawing gathered by shape, so every copy of one shape goes out in one instanced
/// draw: a crowd of mechs costs a few dozen draws, not dozens each.
struct Batch {
    /// By chassis, detail (0 the full model, 1 the plain one) and slot.
    parts: Vec<Vec<f32>>,
    /// By effect shape, lit or glowing.
    fx: Vec<Vec<f32>>,
}
fn push(v: &mut Vec<f32>, m: &M4, col: [f32; 3], glow: f32) {
    v.extend_from_slice(&m.0);
    v.extend_from_slice(&[col[0], col[1], col[2], glow]);
}
impl Batch {
    fn new() -> Batch {
        Batch {
            parts: vec![vec![]; SIDES * Ch::N * 2 * SLOTS],
            fx: vec![vec![]; FX_ALL.len() * 2],
        }
    }
    fn part(&mut self, k: usize, lod: usize, s: Slot, m: &M4) {
        push(
            &mut self.parts[(k * 2 + lod) * SLOTS + s as usize],
            m,
            [1.; 3],
            0.,
        );
    }
    fn fx(&mut self, f: Fx, glows: bool, m: &M4, col: [f32; 3], glow: f32) {
        push(&mut self.fx[fx_index(f) * 2 + glows as usize], m, col, glow);
    }
}
/// A live piston: the fat cylinder from its upper end, the rod the rest of the way.
fn piston(b: &mut Batch, a: V3, z: V3, pi: &crate::models::Piston, sc: f32, dark: [f32; 3]) {
    let len = (z - a).len().max(1e-3);
    let f = (pi.fat * sc).min(len * 0.92);
    let mid = a + (z - a) * (f / len);
    b.fx(Fx::Rod, false, &rod_mat(a, mid, pi.d * sc), dark, 0.);
    b.fx(
        Fx::Rod,
        false,
        &rod_mat(mid, z, pi.d * sc * 0.5),
        [0.3, 0.31, 0.34],
        0.,
    );
}
/// The colour and brightness of the glow behind a mech's iris now, or None when it's dark (shut
/// down, dying or dead).
/// The demigods' pupils at rest: teal.
const PUPIL: [f32; 3] = [0.5, 1., 0.88];
fn eye_glow(m: &Mech, time: f32) -> Option<([f32; 3], f32)> {
    if !m.alive || m.shutdown || m.dying.is_some() {
        return None;
    }
    let h = (m.heat / 100.).clamp(0., 1.);
    let (cool, warm, hot) = (PUPIL, [1., 0.55, 0.15], [1., 0.18, 0.08]);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t);
    let col = if h < 0.6 {
        mix(cool, warm, smooth(h / 0.6))
    } else {
        mix(warm, hot, smooth((h - 0.6) / 0.4))
    };
    // Breathing, a little faster as it heats; a flicker while it's staggered or down.
    let breathe = 0.82 + 0.18 * (time * (1.3 + 2. * h)).sin();
    let shaken = m.stagger > 0. || m.down.is_some();
    let flicker = if shaken && (time * 23.).sin() > 0.3 {
        0.35
    } else {
        1.
    };
    Some((col, breathe * flicker))
}
/// A knocked-down mech's frames, from its pose: the hips' frame (what `base` is standing: the
/// hips drawn at its hip height) and the ground frame its feet are placed in.
fn down_frames(m: &Mech, d: &anim::DownPose) -> (M4, M4) {
    let g = &m.geo;
    let ground = M4::t(m.x, m.y, m.z) * M4::ry(m.yaw) * M4::s1(m.ch.scale);
    let base = ground
        * M4::t(d.hip_x, d.hip_h * g.hip, d.hip_z)
        * M4::ry(d.turn)
        * M4::rz(d.roll)
        * M4::rx(-d.back)
        * M4::t(0., -g.hip, 0.);
    (base, ground)
}
/// A chain from `a` to `b`: links half a metre long (by scale), every other one fatter, so it
/// reads as links and not a rod.
fn chain(b: &mut Batch, a: V3, z: V3, sc: f32) {
    let len = (z - a).len();
    let link = 0.5 * sc;
    let n = (len / link).ceil().max(1.) as usize;
    for i in 0..n {
        let (u0, u1) = (i as f32 / n as f32, (i as f32 + 0.85) / n as f32);
        let (p0, p1) = (a + (z - a) * u0, a + (z - a) * u1.min(1.));
        let d = if i % 2 == 0 { 0.26 } else { 0.16 } * sc;
        b.fx(Fx::Rod, false, &rod_mat(p0, p1, d), [0.3, 0.31, 0.34], 0.);
    }
}
/// A box from `a` to `b`, `w` across: the beams and the tracers.
fn beam_mat(a: V3, b: V3, w: f32) -> M4 {
    let d = b - a;
    let up = if d.y.abs() < 0.9 * d.len() {
        v3(0., 1., 0.)
    } else {
        v3(1., 0., 0.)
    };
    let x = d.cross(up).norm();
    let z = x.cross(d).norm();
    M4([
        x.x * w,
        x.y * w,
        x.z * w,
        0.,
        d.x,
        d.y,
        d.z,
        0.,
        z.x * w,
        z.y * w,
        z.z * w,
        0.,
        a.x,
        a.y,
        a.z,
        1.,
    ])
}
/// An instance's last number: its glow (0..1), plus how much of it is still drawn, in
/// sixteenths, for the dither to dissolve it (`gl.rs` unpacks it; solid packs as 0).
fn dissolve(glow: f32, solid: f32) -> f32 {
    let k = (solid.clamp(0., 1.) * 16.).round();
    glow.min(0.999) + if k >= 16. { 0. } else { 2. * k.max(1.) }
}
/// A unit rod (`Fx::Rod`) laid from `a` to `b`, `d` across.
fn rod_mat(a: V3, b: V3, d: f32) -> M4 {
    let ax = b - a;
    let y = ax.norm();
    let up = if y.y.abs() < 0.9 {
        v3(0., 1., 0.)
    } else {
        v3(1., 0., 0.)
    };
    let x = y.cross(up).norm();
    let z = x.cross(y).norm();
    let m = (a + b) * 0.5;
    M4([
        x.x * d,
        x.y * d,
        x.z * d,
        0.,
        ax.x,
        ax.y,
        ax.z,
        0.,
        z.x * d,
        z.y * d,
        z.z * d,
        0.,
        m.x,
        m.y,
        m.z,
        1.,
    ])
}
/// What a shot kicked back: a gun on one side, or the pods.
#[derive(Clone, Copy, PartialEq)]
enum Kicked {
    Arm(f32),
    Pod(usize),
}
/// The digger's parts, uploaded.
struct DiggerMeshes {
    shield: [Mesh; 2],
    wheel: Mesh,
    scoop: Mesh,
    frame: Mesh,
    head: Mesh,
    arm: [Mesh; 2],
    thigh: Mesh,
    shin: Mesh,
    foot: Mesh,
    eye: Mesh,
}
/// A limb built down -y one unit from its top joint, laid from `a` down to `b`, sideways (x)
/// kept as near level as it can be, its thickness scaled by `k`.
fn limb(a: V3, b: V3, k: f32) -> M4 {
    let y = a - b; // its local -y runs from a to b
    let yn = y.norm();
    let x = (v3(1., 0., 0.) - yn * yn.x).norm();
    let z = x.cross(yn);
    let (x, z) = (x * k, z * k);
    M4([
        x.x, x.y, x.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., a.x, a.y, a.z, 1.,
    ])
}
/// A part built along x from its origin, `len` long toward `side` (-1 its -x), laid from `a`
/// to `b`, up kept as near up as it can be, its thickness scaled by `k`.
fn along_x(a: V3, b: V3, len: f32, side: f32, k: f32) -> M4 {
    let x = (b - a) * (side / len);
    let xn = x.norm();
    let y = (v3(0., 1., 0.) - xn * xn.y).norm();
    let z = xn.cross(y);
    let (y, z) = (y * k, z * k);
    M4([
        x.x, x.y, x.z, 0., y.x, y.y, y.z, 0., z.x, z.y, z.z, 0., a.x, a.y, a.z, 1.,
    ])
}
fn inst_mat(p: V3, yaw: f32, tumble: f32, size: f32) -> M4 {
    M4::t(p.x, p.y, p.z) * M4::ry(yaw) * M4::rx(tumble) * M4::s1(size)
}
impl Scene {
    pub fn new(gl: &Gl) -> Scene {
        Scene {
            parts: (0..SIDES * Ch::N).map(|_| None).collect(),
            boxes: (0..SIDES * Ch::N).map(|_| None).collect(),
            batch: Batch::new(),
            eye: V3::ZERO,
            cockpit_guns: Vec::with_capacity(2),
            head: None,
            cockpit_pose: None,
            fx: FX_ALL.iter().map(|&k| build_effect(gl, k)).collect(),
            sky: build_sky(gl),
            ground: vec![],
            world: None,
            grid_gfx: None,
            inst: Vec::with_capacity(20 * MAX_PARTS),
            right: v3(1., 0., 0.),
            look: v3(0., 0., 1.),
            tan_y: 0.5,
            aspect: 1.6,
            cut_k: 0.,
            tunnel_low: false,
            see_through: None,
            up: v3(0., 1., 0.),
            jitter: 0.,
            cell: 2,
            pattern: 0,
            frame: 0,
            detail: 2,
            anims: vec![],
            rags: vec![],
            digger: None,
            streaks: vec![],
            streaks_t: 0.,
            streak_rng: 0x9e37_79b9,
            streak_carry: 0.,
            bots: None,
            hall: Default::default(),
            chunks: None,
            cities: None,
            mock_crowd: vec![],
            faces: vec![],
            homes: std::collections::HashMap::new(),
            hurt_homes: std::collections::HashMap::new(),
            home_builds: 0,
            marks: vec![],
            sprawl: vec![],
        }
    }
    /// Builds a chassis's models the first time it is drawn: the full one and the plain one.
    fn ensure(&mut self, gl: &Gl, ch: Ch, team: u8) -> usize {
        let (d, k) = (self.detail, kit(ch, team));
        self.parts[k].get_or_insert_with(|| build_mech_parts(gl, ch, d, team));
        self.boxes[k].get_or_insert_with(|| build_mech_parts(gl, ch, 0, team));
        k
    }
    /// Draws everything gathered this frame, a draw a shape, and empties the lists.
    fn flush(&mut self, gl: &mut Gl) {
        gl.mode(Mode::Lit);
        for k in 0..SIDES * Ch::N {
            for lod in 0..2 {
                let set = if lod == 0 {
                    &self.parts[k]
                } else {
                    &self.boxes[k]
                };
                let Some(p) = set.as_ref() else { continue };
                for sl in 0..SLOTS {
                    let l = &mut self.batch.parts[(k * 2 + lod) * SLOTS + sl];
                    if l.is_empty() {
                        continue;
                    }
                    if let Some(m) = slot_mesh(p, sl) {
                        gl.draw_inst(m, l);
                    }
                    l.clear();
                }
            }
        }
        for glows in [false, true] {
            gl.mode(if glows { Mode::Emissive } else { Mode::Lit });
            for i in 0..FX_ALL.len() {
                let l = &mut self.batch.fx[i * 2 + glows as usize];
                if !l.is_empty() {
                    gl.draw_inst(&self.fx[i], l);
                    l.clear();
                }
            }
        }
        gl.mode(Mode::Lit);
    }
    fn load_world(&mut self, gl: &Gl, g: &Game, eye: V3) {
        let grid_at = g
            .ter
            .grid
            .as_deref()
            .map_or(0, |gr| gr as *const _ as usize);
        let key = (g.ter.seed, g.biome, grid_at);
        let paint = crate::surface::Paint::of(&PALS[g.biome.i()]);
        if self.world == Some(key) {
            if let (Some(gfx), Some(gr)) = (&mut self.grid_gfx, g.ter.grid.as_deref()) {
                gfx.update(gl, gr, paint, eye);
            }
            return;
        }
        for (m, _) in self.ground.drain(..) {
            gl.free(m);
        }
        if let Some(old) = self.grid_gfx.take() {
            old.free(gl);
        }
        if let Some(gr) = g.ter.grid.as_deref() {
            self.grid_gfx = Some(crate::groundgfx::GridGfx::new(gl, gr, paint, eye));
            self.world = Some(key);
            return;
        }
        let w = g.ter.hx * 2. / TER_CHUNKS as f32;
        for cz in 0..TER_CHUNKS {
            for cx in 0..TER_CHUNKS {
                let c = v3(
                    -g.ter.hx + (cx as f32 + 0.5) * w,
                    60.,
                    -g.ter.hz + (cz as f32 + 0.5) * w,
                );
                self.ground.push((
                    build_terrain_chunk(gl, &g.ter, cx, cz, &PALS[g.biome.i()]),
                    c,
                ));
            }
        }
        self.world = Some(key);
    }

    fn draw_world(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        let half = g.ter.hx / TER_CHUNKS as f32;
        // Underground, playing the digger: ground between the camera and it is dithered away
        // while it blocks the line of sight (the owner, 2026-12-02: "just have line of sight to
        // the digger dithered").
        let mut cut = None;
        if let Some(d) = g.digger.as_ref().filter(|_| g.digging()) {
            let under = d.phase == stompy_sim::digger::Phase::Under || d.roofed(g);
            let to = d.pos - eye;
            let len = to.len();
            let blocked = under
                && len > 4.
                && (1..)
                    .map(|k| k as f32 * 0.5)
                    .take_while(|t| *t < len - 3.)
                    .any(|t| g.ter.solid(eye + to * (t / len)));
            self.cut_k = (self.cut_k + if blocked { 0.15 } else { -0.1 }).clamp(0., 1.);
            if self.cut_k > 0. {
                cut = Some(d.pos);
            }
        } else {
            self.cut_k = 0.;
        }
        if let Some(at) = cut {
            let r = if self.tunnel_low { CUT_R } else { CUT_WIDE };
            gl.cut(at, r, self.cut_k);
        }
        gl.world(true);
        if let Some(gfx) = &self.grid_gfx {
            for m in gfx.visible(eye, self.look, fog_far) {
                gl.draw_plain(m, &M4::ID);
            }
        }
        for (m, c) in &self.ground {
            let (dx, dz) = (
                ((c.x - eye.x).abs() - half).max(0.),
                ((c.z - eye.z).abs() - half).max(0.),
            );
            if hypot2(dx, dz) <= fog_far + 50. {
                gl.draw_plain(m, &M4::ID); // chunks past the fog are skipped
            }
        }
        let low = PALS[g.biome.i()].low;
        let burn = [low[0] * 0.45, low[1] * 0.42, low[2] * 0.4]; // the ground, darkened: a burn, not a hole
        for s in &g.scorch {
            gl.draw(
                fx_mesh(self, Fx::Disc),
                &(M4::t(s.x, s.y + 0.12, s.z) * M4::s(s.r, 1., s.r)),
                burn,
                0.,
            );
        }
        gl.world(false);
        if cut.is_some() {
            gl.cut(V3::ZERO, 0., 0.);
        }
        for w in &g.wrecks {
            let k = self.ensure(gl, w.ch, w.team);
            // (cut up by a surgeon's arm, less and less of it stands out of the ground)
            let gone = w.cut as f32 / stompy_sim::print::pieces(w.ch) as f32;
            let sink = (1. - w.settle) * 0.8 + gone * 7. * w.scale;
            let m = M4::t(w.x, w.y - sink * 0.3 + 0.2, w.z)
                * M4::ry(w.yaw)
                * M4::rz(w.roll * 0.5 + (w.t * 9.).sin() * (1. - w.settle) * 0.1)
                * M4::s1(w.scale);
            self.batch.part(k, 0, Slot::Wreck, &m);
        }
    }
    /// The cockpit camera: the eye in the torso, dropped by the kick and the bob, jittered by the shake,
    /// turned by the wobble, swimming when hot, zoomed, or riding a volley's nose.
    fn cockpit(&mut self, g: &Game, fov_deg: f32) -> (V3, V3, V3, f32) {
        let p = g.p();
        if let Some(gd) = &g.guide {
            return (
                gd.nose + gd.dir * 1.5 + v3(0., 0.3, 0.),
                gd.dir,
                v3(0., 1., 0.),
                0.95,
            );
        }
        let mut fov = if g.zoom { 0.42 } else { fov_deg * PI / 180. };
        let (sh, wv) = (
            g.shake * 0.012,
            VIEW_WOBBLE * if g.reduced_motion { REDUCED_SCALE } else { 1. },
        );
        self.jitter += 1.;
        let (jx, jy) = (
            (self.jitter * 12.9898).sin() * sh,
            (self.jitter * 78.233).cos() * sh,
        );
        let mut yaw = p.view_yaw() + p.wob_r.x * wv * 0.5 + jx;
        // (the hull leaning into the stick's ask, the new drive's: the view dips into a step)
        let mut pitch = p.pitch + p.wob_p.x * wv + jy + p.tilt_p.x * INERTIA_VIEW - p.drive_lean.x;
        // (the view draws in a little as the lasers fill, and lets go with them)
        fov *= 1. - 0.05 * smooth(stompy_sim::beams::charge_frac(p));
        let hot = if p.shutdown { 0. } else { hot_frac(p.heat) };
        if hot > 0. {
            fov *= 1. + HEAT_FOV * hot * (g.time * 2.6).sin();
            yaw += HEAT_SWAY * hot * (g.time * 1.9).sin();
            pitch += HEAT_SWAY * 0.6 * hot * (g.time * 1.3).cos();
        }
        let drop = g.kick + g.bob.x;
        let lurch = p.surge * p.ch.scale;
        let mut e = eye_of(p)
            + v3(
                p.yaw.sin() * lurch,
                -drop * 0.35 - p.squash.x * 2. - p.jet.charge * 1.1 * p.ch.scale - p.sag.x,
                p.yaw.cos() * lurch,
            );
        let mut roll = p.wob_r.x * wv * 0.6 + p.tilt_r.x * 0.5;
        if let Some(f) = p.fallen.or(p.dying) {
            pitch -= f.angle * 0.9;
            roll += f.roll * 0.8 * f.buckle.max(if p.fallen.is_some() { 1. } else { 0. });
            e.y -= f.drop + if p.fallen.is_some() { f.angle * 2. } else { 0. };
        }
        if let Some(d) = self.posed(p, g.player).filter(|_| p.dying.is_none()) {
            // Knocked down: the eye rides the body through the fall, the lying and the get-up,
            // shaken as usual.
            let (base, _) = down_frames(p, &d);
            let tb = base
                * M4::t(0., p.geo.torso_y, 0.)
                * M4::ry(p.twist)
                * M4::rx(d.lean + p.wob_p.x * wv)
                * M4::rz(p.wob_r.x * wv);
            let col = |k: usize| v3(tb.0[k], tb.0[k + 1], tb.0[k + 2]).norm();
            let eye = tb.apply(v3(p.geo.eye[0], p.geo.eye[1], p.geo.eye[2]));
            let (dir, up) = (col(8), col(4));
            let right = dir.cross(up);
            let mut e = eye + right * jx * 30. + up * (jy * 30. - drop * 0.35);
            e.y = e.y.max(g.ter.height(e.x, e.z) + 0.6);
            return (e, dir, up, fov);
        }
        e.y = e.y.max(g.ter.height(e.x, e.z) + 0.6);
        let up = v3(roll.sin() * yaw.cos(), roll.cos(), -roll.sin() * yaw.sin());
        (e, dir_of(yaw, pitch - drop * 0.016), up, fov)
    }
    fn marked(&self, t: Thing) -> bool {
        self.marks.iter().any(|m| m.thing == t)
    }
    /// If `t` is pointed out, what's drawn next glows, until `no_glow`: a slow beat for what to go
    /// to, steady for the one you have; a furnace's as high up it as it's along.
    fn glow(&self, gl: &Gl, g: &Game, t: Thing) {
        let Some(m) = self.marks.iter().find(|m| m.thing == t) else {
            return;
        };
        let k = if m.beat {
            0.62 + 0.38 * (g.time * GLOW_BEAT).sin()
        } else {
            1.
        };
        let fill = match t {
            Thing::Furnace(c) => m
                .fill
                .map(|k| g.cities[c].pos.y + k * (stompy_sim::city::FURNACE_H + 1.)),
            // (one being taken away goes dark from its top)
            Thing::Building(c, b) => m.fill.map(|k| {
                let bd = &g.cities[c].buildings[b];
                bd.pos.y + (1. - k) * (bd.height() + 8.)
            }),
            _ => None,
        };
        gl.glow(GLOW, k, fill);
    }
    fn no_glow(&self, gl: &Gl) {
        gl.glow(GLOW, 0., None);
    }
    fn setup(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        eye: V3,
        dir: V3,
        up: V3,
        fov: f32,
        w: i32,
        h: i32,
    ) -> M4 {
        let vp = M4::persp(fov, w as f32 / h as f32, 0.5, 2000.) * M4::look_at(eye, eye + dir, up);
        self.eye = eye;
        self.cockpit_guns.clear();
        self.right = dir.cross(up).norm();
        self.look = dir;
        self.up = self.right.cross(dir).norm();
        (self.tan_y, self.aspect) = ((fov * 0.5).tan(), w as f32 / h as f32);
        let fog = fog_of(g);
        let (ramp, tone) = crate::look::look_for(g);
        // In the ground (the digger's camera behind it, through a tunnel's wall): no sky, no air;
        // past the tunnels it sees into, the ground, hatched, and the fog the earth's, so the
        // tunnels don't look like pipes in the air; the tunnels themselves clean (the owner,
        // 2026-12-02: "The tunnel shouldn't have the hatch just the ground").
        let inside = g.ter.solid(eye);
        let (zen, hor) = if inside {
            (ramp[0], ramp[2])
        } else {
            (g.pal.zen, g.pal.hor)
        };
        gl.inside(inside);
        gl.begin(w, h, hor);
        gl.camera(&vp, eye);
        gl.light(g.pal.light, g.pal.shade, hor, fog[0], fog[1]);
        gl.sky(zen, hor);
        gl.look(self.cell, &ramp, tone);
        self.frame = self.frame.wrapping_add(1);
        gl.pattern(self.pattern, self.frame);
        gl.world(false);
        gl.mode(Mode::Sky);
        gl.depth(false, false);
        gl.draw_plain(&self.sky, &M4::ID);
        gl.depth(true, true);
        gl.mode(Mode::Lit);
        vp
    }
    pub fn render(
        &mut self,
        gl: &mut Gl,
        g: &Game,
        fov_deg: f32,
        w: i32,
        h: i32,
        cam: Option<&Cam>,
    ) -> M4 {
        self.step_rags(g);
        let (eye, dir, up, fov) = match cam {
            Some(c) => {
                let dir = (c.at - c.eye).norm();
                let right = dir.cross(v3(0., 1., 0.)).norm();
                let up = right.cross(dir);
                (c.eye, dir, up * c.roll.cos() - right * c.roll.sin(), c.fov)
            }
            None => self.cockpit(g, fov_deg),
        };
        self.marks = stompy_sim::mark::marks(g);
        self.load_world(gl, g, eye);
        let vp = self.setup(gl, g, eye, dir, up, fov, w, h);
        let fog = fog_of(g);
        self.draw_world(gl, g, eye, fog[1]);
        for id in 0..g.mechs.len() {
            let m = &g.mechs[id];
            if m.gone {
                continue;
            }
            if id == g.player && g.watching() {
                continue; // parked off the field while you watch
            }
            if id == g.player && cam.is_none() {
                if g.guide.is_none() && m.alive {
                    self.draw_mech(gl, g, id, true);
                }
                continue;
            }
            if hypot2(m.x - eye.x, m.z - eye.z) <= fog[1] + 30. {
                // (one that glows on its own, not with the rest gathered)
                let lit = self.marked(Thing::Mech(id));
                if lit {
                    self.flush(gl);
                    self.glow(gl, g, Thing::Mech(id));
                }
                self.draw_mech(gl, g, id, false);
                if lit {
                    self.flush(gl);
                    self.no_glow(gl);
                }
            }
        }
        if let Some(d) = &g.digger {
            let blur = stompy_sim::digger::overspeed(g, d);
            self.glow(gl, g, Thing::Digger);
            self.draw_digger(gl, d, blur);
            self.no_glow(gl);
            self.draw_streaks(gl, g, d, blur, &vp);
        }
        self.draw_ore(gl, g, eye, fog[1]);
        self.draw_bots(gl, g, eye, fog[1]);
        if let Some(at) = self.see_through {
            self.flush(gl);
            let tall = g.p().geo.height * g.p().ch.scale;
            gl.cut(at + v3(0., tall * 0.6, 0.), tall * 0.8, 1.);
        }
        self.draw_cities(gl, g, eye, fog[1]);
        if self.see_through.is_some() {
            self.flush(gl);
            gl.cut(V3::ZERO, 0., 0.);
        }
        self.draw_debris(gl, g);
        self.draw_shots(g);
        let p = g.p();
        let blasting = (p.jet.charge > 0. || p.jet.blasted) && !g.away();
        if let (Some(at), true) = (p.jet.at, blasting) {
            // Where this blast comes down: a ring on the ground, white on a stomp.
            let r = p.radius() * 1.2;
            gl.mode(Mode::Emissive);
            gl.draw(
                fx_mesh(self, Fx::Ring),
                &(M4::t(at.x, at.y + 0.3, at.z) * M4::s(r, 1., r)),
                if p.jet.on {
                    [1., 1., 1.]
                } else {
                    [0.5, 1., 0.5]
                },
                1.,
            );
            gl.mode(Mode::Lit);
        }
        self.draw_glints(g, eye); // drawn with the particles
        self.draw_particles(gl, g, g.pal.hor);
        // From the cockpit, the demigod's own head round the eye (at full detail).
        let p = g.p();
        if cam.is_none()
            && g.guide.is_none()
            && !g.watching()
            && self.detail > 0
            && (p.alive || p.dying.is_some())
        {
            if self.head.as_ref().is_none_or(|h| h.ch() != p.key()) {
                self.head = Some(crate::cockpit::Cockpit::new(gl, p.key()));
            }
            let (right, up, pose) = (self.right, self.up, self.cockpit_pose);
            if let Some(h) = &mut self.head {
                h.draw(gl, g, eye, right, up, dir, pose);
            }
        }
        vp
    }
    /// The menu's turntable: the player's mech on a patch of desert, a camera looking at it.
    pub fn turntable(&mut self, gl: &mut Gl, g: &Game, w: i32, h: i32, lift: f32) -> M4 {
        let p = g.p();
        let r = 26. * p.ch.scale;
        let c = v3(p.x, p.y + 4.5 * p.ch.scale + lift, p.z);
        let eye = v3(c.x + 0.6f32.sin() * r, c.y + 2.5, c.z + 0.6f32.cos() * r);
        let _ = center_of(p);
        self.render(
            gl,
            g,
            62.,
            w,
            h,
            Some(&Cam {
                eye,
                at: c,
                fov: 0.75,
                roll: 0.,
            }),
        )
    }
}
