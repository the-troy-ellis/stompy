//! The 3D view: the sky, the ground, every mech posed from its planted feet,
//! the shots, beams, debris, wrecks and effects, and the cockpit camera with
//! its kick, bob, shake, wobble and heat sway.
use crate::anim::{self, Anim};
use crate::gl::{Gl, Mesh, Mode};
use crate::mesh::*;
use stompy_sim::data::*;
use stompy_sim::gait::solve_knee;
use stompy_sim::geom::{center_of, eye_of};
use stompy_sim::math::*;
use stompy_sim::melee::melee_pose;
use stompy_sim::state::fog_of;
use stompy_sim::*;

pub struct Scene {
    parts: Vec<Option<MechParts>>,
    /// The plain models, drawn far off (`LOD_FAR`).
    boxes: Vec<Option<MechParts>>,
    /// This frame's drawing, gathered by shape.
    batch: Batch,
    /// Where the camera is this frame (for the detail by distance).
    eye: V3,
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
    jitter: f32,
    /// The dither's cell in pixels (0: smooth), from SETTINGS.
    pub cell: u32,
    /// The dither's pattern (`dither.rs`; 0 is the look), from DEVELOPER or `--pattern`.
    pub pattern: usize,
    /// Frames drawn, for a pattern that changes every frame.
    pub frame: u32,
    /// Model detail: 0 the boxes, 1 or 2 the detailed models where there are some.
    pub detail: u8,
    /// Each mech's face (`pupil.rs`): its mood and how its pupils show it, by index.
    faces: Vec<Option<crate::pupil::Face>>,
    /// The digger's model, built the first time it's needed (`models::digger`).
    digger: Option<DiggerMeshes>,
    /// The tiny robots' three shapes in each side's paint (`models::cultist`), built when first
    /// drawn; and a line-up of them for the tools' look at them (`--crowd-look`): where, facing,
    /// which shape, which side, how tall.
    bots: Option<Vec<Mesh>>,
    /// The cities' cranes, built on first use, and which shape they are (`citygfx::SHAPES`).
    cranes: Option<crate::citygfx::CraneMeshes>,
    pub crane_shape: usize,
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
            up: v3(0., 1., 0.),
            jitter: 0.,
            cell: 2,
            pattern: 0,
            frame: 0,
            detail: 2,
            anims: vec![],
            rags: vec![],
            digger: None,
            bots: None,
            cranes: None,
            crane_shape: 0,
            mock_crowd: vec![],
            faces: vec![],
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

    /// One mech: the hull on its springs, the torso on top, the arms, the legs by IK from the feet.
    fn draw_mech(&mut self, gl: &mut Gl, g: &Game, id: MechId, arms_only: bool) {
        let m = &g.mechs[id];
        let ch = self.ensure(gl, m.key(), m.team);
        let (geo, sc) = (m.geo, m.ch.scale);
        let far = !arms_only && hypot2(m.x - self.eye.x, m.z - self.eye.z) > LOD_FAR;
        let lod = far as usize;
        // Knocked down: a boxer's fall and get-up, posed (anim::down_pose).
        let dp = self.posed(m, id);
        let base = if let Some(d) = &dp {
            down_frames(m, d).0
        } else if let Some(d) = m.dying {
            // The legs buckle and the body topples about the ground under it.
            M4::t(m.x, m.y, m.z)
                * M4::ry(d.fall_yaw)
                * M4::rx(d.angle)
                * M4::ry(-d.fall_yaw)
                * M4::t(0., -d.drop + m.bob, 0.)
                * M4::ry(m.yaw)
                * M4::s1(sc)
        } else {
            M4::t(m.x, m.y + m.bob - m.sag.x, m.z)
                * M4::ry(m.yaw)
                * M4::s1(sc)
                * M4::rx(m.tilt_p.x)
                * M4::rz(m.lean + m.tilt_r.x)
                * M4::t(m.sway, 0., m.surge)
        };
        // The body's own walk on top (a bird's bob and sway, drawn only): the hips move, the
        // legs reach for the planted feet, and the feet stay put.
        let walk = match anim::profile(m.key()) {
            Some(pr) if self.detail > 0 && m.dying.is_none() && m.down.is_none() && !far => {
                anim::body(pr, m)
            }
            _ => anim::Body::default(),
        };
        let base = base * M4::t(walk.sway, walk.bob, 0.) * M4::rz(walk.roll);
        let sq = m.squash.x + m.jet.charge * 0.14;
        let (lean, arm_swing, lunge) = melee_pose(m);
        let tb = base
            * M4::t(0., geo.torso_y + m.torso_drop, 0.)
            * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5)
            * M4::ry(m.twist + walk.yaw)
            * M4::t(0., 0., lunge + walk.peck)
            * M4::rx(walk.nod)
            * M4::rx(m.wob_p.x - lean + m.torso_nod + m.run_lean + dp.map_or(0., |d| d.lean))
            * M4::rz(m.wob_r.x);
        // The drawn-only motion: springs moved on, then read below.
        let prof = if self.detail > 0 && m.dying.is_none() && m.down.is_none() && !far {
            anim::profile(m.key())
        } else {
            None
        };
        if let Some(pr) = prof {
            if self.anims.len() < g.mechs.len() {
                self.anims.resize_with(g.mechs.len(), || None);
            }
            self.anims[id]
                .get_or_insert_with(|| Anim::new(pr, g.time))
                .tick(pr, m, g.time, &tb);
        }
        let an = prof.zip(self.anims.get(id).and_then(|a| a.as_ref()));
        // Which gun the last shot kicked, and how far back it sits now.
        let age = g.frame.saturating_sub(m.flash.frame);
        let kicked = match an {
            Some((pr, _)) if m.flash.frame > 0 && age < 20 => {
                let k = anim::kick(pr, age, m.flash.big);
                let at = |v: V3| (tb.apply(v) - m.flash.p).len();
                let (ax, ay) = (geo.arm_x, geo.arm_y - 1.2);
                let (pl, pr) = (
                    at(v3(1.25, geo.rack_y, 0.6)),
                    at(v3(-1.25, geo.rack_y, 0.6)),
                );
                let (l, r) = (at(v3(ax, ay, 2.4)), at(v3(-ax, ay, 2.4)));
                let which = if pl.min(pr) < l.min(r) {
                    Kicked::Pod(if pl < pr { 0 } else { 1 })
                } else if l < r {
                    Kicked::Arm(1.)
                } else {
                    Kicked::Arm(-1.)
                };
                Some((which, k))
            }
            _ => None,
        };
        let kick_of = |w: Kicked| kicked.filter(|k| k.0 == w).map_or(0., |k| k.1);
        let p = if far {
            &self.boxes[ch]
        } else {
            &self.parts[ch]
        };
        let p = p.as_ref().unwrap();
        // Its face: close enough to see, the mood and how its pupils show it (`pupil.rs`);
        // further off, its pupils are still teal dots, and its mood isn't worked out at all.
        let seed = id as f32 * 1.37;
        let dist = (m.pos() - self.eye).len();
        let near_face = !far && self.detail > 0 && dist < FACE_NEAR * m.ch.scale;
        let look = if near_face {
            if self.faces.len() <= id {
                self.faces.resize(id + 1, None);
            }
            let face = self.faces[id].get_or_insert_with(|| crate::pupil::Face::new(seed));
            let forced = self.cockpit_pose.and_then(crate::cockpit::Mood::pose);
            face.tick(g, id, seed, forced);
            face.look
        } else {
            crate::pupil::Look {
                wander: 0.,
                ..Default::default()
            }
        };
        let b = &mut self.batch;
        if !arms_only {
            b.part(
                ch,
                lod,
                Slot::Hip,
                &(base * M4::t(0., geo.hip, 0.) * M4::ry(m.hip_yaw)),
            );
            b.part(ch, lod, Slot::Torso, &tb);
            // The demigods' signature: a glowing teal pupil (or two), each in its own style
            // (`models::pupils`; the owner, 2026-11-30). BARRY's sits behind his iris, so it shows
            // as a hexagon of light. Close enough to see, they're expressive: pale and cool at
            // rest, through orange to red with the heat, breathing slowly, flickering when
            // struck. Further off, plain teal dots, still, kept a pixel or two across so the
            // glint carries. Dark when it's shut down or dead.
            if let Some((col, k)) = eye_glow(m, g.time) {
                let t = if near_face { g.time } else { 0. };
                for at in crate::models::pupils(m.key(), t, seed, &look) {
                    if near_face {
                        b.fx(Fx::Disc, true, &(tb * at), col.map(|c| c * k), k);
                    } else {
                        // How wide it is drawn, and wider if that would be under a pixel or two.
                        let r = v3(at.0[0], at.0[1], at.0[2]).len() * m.ch.scale;
                        let grow = (dist * DOT_MIN / r.max(1e-3)).max(1.);
                        let dot = tb * at * M4::s(grow, 1., grow);
                        b.fx(Fx::Disc, true, &dot, PUPIL, 1.);
                    }
                }
            }
            if p.pods.is_some() {
                for j in 0..2 {
                    let sx = if j == 0 { 1. } else { -1. };
                    let (drop, sway, h) = match an {
                        Some((pr, a)) => (a.pod[j].x, a.sway[j].x, pr.pod_hinge),
                        None => (0., 0., [0.; 3]),
                    };
                    let h = [h[0] * sx, h[1], h[2]];
                    let back = kick_of(Kicked::Pod(j));
                    b.part(
                        ch,
                        lod,
                        if j == 0 { Slot::PodL } else { Slot::PodR },
                        &(tb * M4::t(h[0], h[1] + drop, h[2] - back * 0.5)
                            * M4::rx(-drop * 1.2 - back * 0.5)
                            * M4::rz(sway * sx)
                            * M4::t(-h[0], -h[1], -h[2])),
                    );
                }
            }
            if let (true, Some((pr, a))) = (p.antenna.is_some(), an) {
                let at = pr.ant_base;
                b.part(
                    ch,
                    lod,
                    Slot::Antenna,
                    &(tb * M4::t(at[0], at[1], at[2]) * M4::rx(a.ant_x.x) * M4::rz(a.ant_z.x)),
                );
            }
        }
        for (side, sec) in [(1., Sec::LA), (-1., Sec::RA)] {
            if m.hp[sec.i()] <= 0. && m.dying.is_none() {
                continue;
            }
            let swinging = m.melee.is_some_and(|s| s.arm.is_none_or(|a| a == sec));
            let sw = if swinging { arm_swing } else { 0. };
            let back = kick_of(Kicked::Arm(side));
            let a = if arms_only {
                // The cockpit's own guns, reaching in from behind the frame at the sides of the
                // view, each barrel aimed down the crosshair's line so the two meet where your
                // shots go. Never at a point nearer than 80 m: close ground under the crosshair
                // would swing them down out of the frame.
                let k = if p.fist.is_some() {
                    COCKPIT_FIST
                } else {
                    COCKPIT_ARM
                };
                let far = g.aim - g.eye;
                let aim = g.eye + far * (far.len().max(80.) / far.len().max(1e-3));
                // Hung from the head (the camera), not the torso, so they stay put against the
                // frame while the head bobs and sways.
                let up = self.up;
                let ahead = up.cross(self.right);
                let lat = if v3(tb.0[0], tb.0[1], tb.0[2]).dot(self.right) >= 0. {
                    self.right
                } else {
                    -self.right
                };
                let at = if p.fist.is_some() {
                    COCKPIT_FISTS
                } else {
                    COCKPIT_SHOULDER
                };
                let shoulder = self.eye + lat * (side * at[0]) + up * at[1] + ahead * at[2];
                let bore = shoulder + up * (-1.15 * k);
                let z = (aim - bore).norm();
                let x = up.cross(z).norm();
                let y = z.cross(x);
                M4([
                    x.x * k,
                    x.y * k,
                    x.z * k,
                    0.,
                    y.x * k,
                    y.y * k,
                    y.z * k,
                    0.,
                    z.x * k,
                    z.y * k,
                    z.z * k,
                    0.,
                    shoulder.x,
                    shoulder.y,
                    shoulder.z,
                    1.,
                ]) * M4::rx(
                    sw + if p.fist.is_some() {
                        COCKPIT_FIST_TIP
                    } else {
                        0.
                    },
                )
            } else {
                let (swing, lag) = match an {
                    Some((pr, a)) => (anim::arm_swing(pr, m, side), a.lag.x),
                    None => (0., 0.),
                };
                let reach = dp.map_or(-m.pitch, |d| d.arms[if side > 0. { 0 } else { 1 }]);
                tb * M4::t(side * geo.arm_x, geo.arm_y, 0.)
                    * M4::ry(lag)
                    * M4::rx(reach + sw + swing + back * 0.25)
            };
            // From inside, only the gun (or fist) reaches into view: the shoulder drum and upper
            // arm stay out of the eye.
            if !arms_only {
                b.part(ch, lod, Slot::Arm, &a);
            }
            if p.fist.is_some() {
                match m.flail.filter(|f| f.arm == sec) {
                    // Out on its chain: the ball where the sim has it, facing the way it flies,
                    // and the links back to the wrist.
                    Some(f) => {
                        use crate::models::{BALL, BALL_R};
                        let z = f.dir;
                        let up = if z.y.abs() < 0.9 {
                            v3(0., 1., 0.)
                        } else {
                            v3(1., 0., 0.)
                        };
                        let x = up.cross(z).norm();
                        let y = z.cross(x);
                        let ball = M4([
                            x.x * sc,
                            x.y * sc,
                            x.z * sc,
                            0.,
                            y.x * sc,
                            y.y * sc,
                            y.z * sc,
                            0.,
                            z.x * sc,
                            z.y * sc,
                            z.z * sc,
                            0.,
                            f.at.x,
                            f.at.y,
                            f.at.z,
                            1.,
                        ]) * M4::t(-BALL[0], -BALL[1], -BALL[2]);
                        b.part(ch, lod, Slot::Fist, &ball);
                        let from = a.apply(v3(0., -1.3, 0.3));
                        let to = f.at - z * (BALL_R * sc);
                        chain(b, from, to, sc);
                    }
                    None => b.part(ch, lod, Slot::Fist, &a),
                }
            }
            if p.barrel.is_some() && m.w.iter().any(|w| w.mount == sec && !w.dead) {
                let gun = a * M4::t(0., 0., -back);
                b.part(ch, lod, Slot::Barrel, &gun);
                if arms_only {
                    let real = tb.apply(v3(side * geo.arm_x, geo.arm_y - 1.2, 2.4));
                    self.cockpit_guns
                        .push((real, gun.apply(v3(0., -1.15, 2.6))));
                }
            }
        }
        if arms_only {
            return;
        }
        let paint = crate::look::paint(m.team);
        let dark = [paint[0] * 0.55, paint[1] * 0.55, paint[2] * 0.55];
        let (c, sn) = (m.yaw.cos(), m.yaw.sin());
        for (i, l) in geo.legs().iter().enumerate() {
            let sec = if l.hx > 0. { Sec::LL } else { Sec::RL };
            if m.hp[sec.i()] <= 0. && m.dying.is_none() {
                continue;
            }
            let hp = base.apply(v3(l.hx, geo.hip, l.hz));
            let ankle = if let Some(d) = &dp {
                // Down: the feet where the pose (or the ragdoll) puts them, never past the leg's
                // reach from the hip as drawn, so the foot stays on the shin.
                let f = d.feet[i.min(1)];
                let a = down_frames(m, d).1.apply(v3(f[0], geo.ankle + f[1], f[2]));
                let (reach, off) = ((geo.l1 + geo.l2) * sc * 0.98, a - hp);
                if off.len() > reach {
                    hp + off.norm() * reach
                } else {
                    a
                }
            } else if m.dying.is_some() {
                base.apply(v3(l.fx, 0.2, l.fz))
            } else {
                m.feet[i].pos + v3(0., geo.ankle * sc, 0.)
            };
            // Down, the knees bend up as well as their own way.
            let lift = if dp.is_some() { 0.8 } else { 0. };
            let pole = match geo.knee {
                Knee::Back => v3(-sn, lift, -c).norm(),
                Knee::Out => v3(c * l.hx + sn * l.hz, 0., -sn * l.hx + c * l.hz).norm(),
                Knee::Forward => v3(sn, lift, c).norm(),
            };
            let k = solve_knee(hp, ankle, pole, geo.l1 * sc, geo.l2 * sc);
            let (mt, ms) = (M4::limb(hp, k, pole, sc), M4::limb(k, ankle, pole, sc));
            let roll = an.map_or(0., |(pr, _)| anim::foot_roll(pr, m, i));
            let mf = match &dp {
                // Down and off the ground, the foot hangs off the shin; on the ground, flat.
                Some(d) => {
                    let lift = smooth(d.feet[i.min(1)][1] / 1.2);
                    let shin = (k - ankle).norm();
                    let up = (v3(0., 1., 0.) + (shin - v3(0., 1., 0.)) * lift).norm();
                    let fwd = v3(sn, 0., c);
                    let z = (fwd - up * fwd.dot(up)).norm();
                    let x = up.cross(z);
                    let at = ankle - up * ((geo.ankle + p.sole) * sc);
                    M4([
                        x.x * sc,
                        x.y * sc,
                        x.z * sc,
                        0.,
                        up.x * sc,
                        up.y * sc,
                        up.z * sc,
                        0.,
                        z.x * sc,
                        z.y * sc,
                        z.z * sc,
                        0.,
                        at.x,
                        at.y,
                        at.z,
                        1.,
                    ])
                }
                None => {
                    // Its sole on the ground under the foot's point (bug 3).
                    M4::t(ankle.x, ankle.y - (geo.ankle + p.sole) * sc, ankle.z)
                        * M4::ry(m.feet[i].yaw)
                        * M4::rx(roll)
                        * M4::s1(sc)
                }
            };
            b.part(ch, lod, Slot::ULeg, &mt);
            b.part(ch, lod, Slot::LLeg, &ms);
            b.part(ch, lod, Slot::Foot, &mf);
            if p.toe1.is_some() {
                let (curl, spread) =
                    an.map_or((0., 1.), |(pr, a)| anim::toe_pose(pr, m, a, i, g.time));
                for h in p.toes {
                    let near =
                        mf * M4::t(h[0], h[1], h[2]) * M4::ry(h[3] * spread) * M4::rx(curl * 0.55);
                    b.part(ch, lod, Slot::Toe1, &near);
                    let tip = near * M4::t(0., 0., p.toe_len) * M4::rx(curl * 0.75);
                    b.part(ch, lod, Slot::Toe2, &tip);
                }
            }
            let v = |a: [f32; 3]| v3(a[0], a[1], a[2]);
            if let Some(kn) = &p.knee {
                piston(b, mt.apply(v(kn.from)), ms.apply(v(kn.to)), kn, sc, dark);
            }
            if let Some(an) = &p.ankle {
                piston(b, ms.apply(v(an.from)), mf.apply(v(an.to)), an, sc, dark);
            }
        }
        if m.flash.frame + 1 >= g.frame {
            // The muzzle flash, two frames, facing the camera's plane.
            let (k, f) = (if m.flash.big { 2.2 } else { 1.1 }, m.flash.p);
            let (r, u) = (self.right * k, self.up * k);
            let mm = M4([
                r.x, r.y, r.z, 0., u.x, u.y, u.z, 0., 0., 0., 1., 0., f.x, f.y, f.z, 1.,
            ]);
            b.fx(Fx::Star, true, &mm, [1., 0.9, 0.5], 1.);
        }
    }
    fn draw_particles(&mut self, gl: &mut Gl, g: &Game, fog: [f32; 3]) {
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
            for (i, p) in g.parts.iter().enumerate() {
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
                            inst_mat(p.p, age * 1.5 + i as f32, age * 0.8 + i as f32 * 0.9, size),
                            [
                                lerp(p.col[0], fog[0], t),
                                lerp(p.col[1], fog[1], t),
                                lerp(p.col[2], fog[2], t),
                            ],
                            dissolve(0.45, solid),
                        )
                    }
                    PKind::Fire | PKind::Flame => {
                        let fl = 0.7 + 0.3 * (g.time * 40. + i as f32).sin();
                        (
                            inst_mat(p.p, i as f32 * 0.7, age * 3., p.size * (1. - age * 0.8)),
                            [p.col[0], p.col[1] * fl, p.col[2]],
                            1.,
                        )
                    }
                    PKind::Spark => (beam_mat(p.p, p.p + p.v * 0.04, p.size * 0.6), p.col, 1.),
                    _ => (
                        inst_mat(
                            p.p,
                            age * 6. + i as f32,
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
    fn draw_debris(&mut self, gl: &mut Gl, g: &Game) {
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
    fn draw_shots(&mut self, g: &Game) {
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
                w *= 0.6;
            }
            b.fx(Fx::Beam, true, &beam_mat(a, cb.b, w), cb.col, 1.);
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
    /// The digger (the owner's look, 2026-11-30, after the rolling robot in their photo; its
    /// parts in `models::digger`, as detailed as the other demigods', in its side's paint): a
    /// robot that curls up into a ball. Standing, it's upright on two crouched legs with big flat
    /// feet, a domed head with lit eyes, its body the bucket wheel held in a frame, and its arms
    /// out to the sides holding two big round shields. Curled, the shields close in as the ball's
    /// two sides (they roll), the bucket wheel is the band round its middle with scoops that pop
    /// up, spin and dig (RT), and the head, frame, arms and legs tuck away.
    fn draw_digger(&mut self, gl: &mut Gl, d: &stompy_sim::digger::Digger) {
        use crate::models::{DIG_ARM, DIG_EYES};
        // Its thigh and shin, metres (the standing pose's crouch).
        const DIG_THIGH: f32 = 0.9;
        const DIG_SHIN: f32 = 0.9;
        let meshes = self.digger.take().unwrap_or_else(|| {
            let mut p = crate::models::digger(self.detail.max(1), crate::look::paint(0));
            let up = |b: &mut Builder| b.upload(gl);
            let mut eye = Builder::default();
            eye.cube1(M4::s(0.4, 0.28, 0.08), [1., 1., 1.]);
            DiggerMeshes {
                shield: [up(&mut p.shield[0]), up(&mut p.shield[1])],
                wheel: up(&mut p.wheel),
                scoop: up(&mut p.scoop),
                frame: up(&mut p.frame),
                head: up(&mut p.head),
                arm: [up(&mut p.arm[0]), up(&mut p.arm[1])],
                thigh: up(&mut p.thigh),
                shin: up(&mut p.shin),
                foot: up(&mut p.foot),
                eye: up(&mut eye),
            }
        });
        let m = &meshes;
        let one = [1., 1., 1.];
        let sq = d.squash.x * 0.04;
        // Swung up a tube's wall, it leans in toward the tube's middle.
        let base = M4::t(d.pos.x, d.pos.y, d.pos.z)
            * M4::ry(d.heading)
            * M4::rz(d.bank - d.lean)
            * M4::rx(d.tumble[0] + d.wobble[0])
            * M4::rz(d.tumble[1] + d.wobble[1])
            * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5);
        // How curled: 1 a ball, 0 standing; and how much it stands.
        let c = smooth(1. - d.open);
        let w = 1. - c;
        // Where the shields' grips are standing, and the shoulders.
        let grip = |side: f32| v3(side * 1.95, 0.25, 0.15);
        let shoulder = |side: f32| v3(side * 0.65, 0.6, -0.05);
        // The shields: the ball's sides, rolling; standing, out on its arms, flattened to discs.
        let roll = wrap(d.spin) * c;
        for (k, side) in [-1f32, 1.].into_iter().enumerate() {
            let at = grip(side) * w;
            let sm = base
                * M4::t(at.x, at.y, at.z)
                * M4::rx(roll)
                * M4::s(lerp(0.32, 1., c), lerp(0.8, 1., c), lerp(0.8, 1., c));
            gl.draw(&m.shield[k], &sm, one, 0.);
        }
        // The bucket wheel: the band round the ball, or its body standing; it spins as it digs,
        // and the arms lower it to dig down and raise it to dig up.
        let body = base
            * M4::t(0., lerp(0.1, d.lift.x * 0.55, c), 0.)
            * M4::s1(lerp(0.72, 1., c))
            * M4::rx(-d.wheel);
        gl.draw(&m.wheel, &body, one, 0.);
        let out = smooth(d.buckets);
        for k in 0..8 {
            let a = k as f32 / 8. * TAU;
            let sm = body
                * M4::rx(a)
                * M4::t(0., lerp(1.75, 2.45, out), 0.)
                * M4::s(1., lerp(0.5, 1., out), 1.);
            gl.draw(&m.scoop, &sm, one, 0.);
        }
        if w > 0.02 {
            // The frame round the wheel, the head on its neck, its eyes lit.
            gl.draw(
                &m.frame,
                &(base * M4::t(0., 0.1, 0.) * M4::s1(w * 0.85)),
                one,
                0.,
            );
            let hm = base * M4::t(0., 1.75 * w, 0.4 * w) * M4::rx(0.12) * M4::s1(w);
            gl.draw(&m.head, &hm, one, 0.);
            // Its two teal pupils, the demigods' signature.
            gl.mode(Mode::Emissive);
            for x in [-DIG_EYES[0], DIG_EYES[0]] {
                gl.draw(
                    &m.eye,
                    &(hm * M4::t(x, DIG_EYES[1], DIG_EYES[2])),
                    PUPIL,
                    1.,
                );
            }
            gl.mode(Mode::Lit);
            // The arms, out to the shields' grips.
            for (k, side) in [-1f32, 1.].into_iter().enumerate() {
                let (a, b) = (shoulder(side) * w, grip(side) * w);
                gl.draw(
                    &m.arm[k],
                    &(base * along_x(a, b, DIG_ARM, side, w)),
                    one,
                    0.,
                );
            }
            // The legs: standing on the ground, reaching down to its planted feet (they stay
            // where they landed: two-bone legs, the knees forward); in the air or folding, tucked.
            let (c, sn) = (d.heading.cos(), d.heading.sin());
            let local = |p: V3| {
                let q = p - d.pos;
                v3(q.x * c - q.z * sn, q.y, q.x * sn + q.z * c)
            };
            for (k, side) in [(0, 1f32), (1, -1.)] {
                let hip = v3(side * 0.75, -0.55, 0.);
                let ankle = if d.feet_ok {
                    local(d.feet[k].pos) + v3(0., 0.35, 0.)
                } else {
                    v3(side * 0.85, -1.85, -0.1)
                };
                let knee = stompy_sim::gait::solve_knee(
                    hip,
                    ankle,
                    v3(side * 0.2, 0., 1.),
                    DIG_THIGH,
                    DIG_SHIN,
                );
                let (hip, knee, ankle) = (hip * w, knee * w, ankle * w);
                gl.draw(&m.thigh, &(base * limb(hip, knee, w)), one, 0.);
                gl.draw(&m.shin, &(base * limb(knee, ankle, w)), one, 0.);
                let fm = base * M4::t(ankle.x, ankle.y, ankle.z) * M4::s1(w);
                gl.draw(&m.foot, &fm, one, 0.);
            }
        }
        self.digger = Some(meshes);
    }
    /// The tiny robots (`crowd.rs`; the tools' line-up too): the six shapes in their side's paint
    /// with their teal pupils, bobbing a step every 0.7 m as they walk, leaning in to mine, a
    /// lump of ore held up on the way home, flattened into a pancake of their paint under the
    /// digger. And the ore: a pile at each camp that grows with its count, and a few lumps at
    /// each face the digger cut.
    fn draw_bots(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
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
        let mut draw = |s: &mut Scene, m: M4, shape: usize, team: u8, frame: usize, eyes: bool| {
            if eyes {
                for p in crate::models::cultist_pupils(shape) {
                    s.batch.fx(Fx::Disc, true, &(m * p), PUPIL, 1.);
                }
            }
            let k = (team.min(1) as usize * N + shape % N) * F + frame;
            gl.draw(&bots[k], &m, [1., 1., 1.], 0.);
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
        // (A boulder's is the boulder, drawn with the cranes.)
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
    /// The cities' cranes (docs/specs/10-city.md) and the ore boulders they carry; up at a crane,
    /// a ring round the demigod you'd step into and round the ones in range.
    fn draw_cities(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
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
        if let Some(c) = g.god {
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
    /// Ore seams glinting where the ground cuts them (docs/specs/09-ground.md): small stars in the
    /// ore's own colour, near the eye, on faces turned to it, each twinkling now and then.
    fn draw_glints(&mut self, g: &Game, eye: V3) {
        let Some(gfx) = &self.grid_gfx else {
            return;
        };
        let rock = PALS[g.biome.i()].rock;
        let col = [0, 1, 2].map(|k| (rock[k] * 1.8 + 0.3).min(1.));
        let mut n = 0;
        for gl in gfx.glints() {
            let p = v3(gl[0], gl[1], gl[2]);
            let to = eye - p;
            let d = to.len();
            if d > 140. || v3(gl[3], gl[4], gl[5]).dot(to) <= 0. {
                continue;
            }
            // Each its own beat: out most of the time, a quick flare now and then.
            let h = (p.x * 12.9898 + p.y * 4.1 + p.z * 78.233).sin() * 43758.547;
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
            n += 1;
            if n >= 400 {
                break;
            }
        }
    }
    fn draw_world(&mut self, gl: &mut Gl, g: &Game, eye: V3, fog_far: f32) {
        let half = g.ter.hx / TER_CHUNKS as f32;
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
        for w in &g.wrecks {
            let k = self.ensure(gl, w.ch, w.team);
            let sink = (1. - w.settle) * 0.8;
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
        let mut pitch = p.pitch + p.wob_p.x * wv + jy + p.tilt_p.x * INERTIA_VIEW;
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
        let fog = fog_of(g);
        gl.begin(w, h, g.pal.hor);
        gl.camera(&vp, eye);
        gl.light(g.pal.light, g.pal.shade, g.pal.hor, fog[0], fog[1]);
        gl.sky(g.pal.zen, g.pal.hor);
        let (ramp, tone) = crate::look::look_for(g);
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
    /// The match, from the cockpit (or a fixed camera). Returns the view-projection, for the HUD.
    /// A ragdoll for each mech just thrown (knocked down) or going down dead, stepped once a
    /// frame; gone when it's up again.
    fn step_rags(&mut self, g: &Game) {
        use crate::ragdoll::Ragdoll;
        if self.rags.len() < g.mechs.len() {
            self.rags.resize_with(g.mechs.len(), || None);
        }
        for (id, m) in g.mechs.iter().enumerate() {
            let slot = &mut self.rags[id];
            let dying = m.dying.is_some_and(|d| d.exploded) && !m.gone;
            let thrown = m.down.is_some_and(|d| d.phase == DownPhase::Falling);
            if slot.is_none() && (thrown || dying) && self.detail > 0 {
                *slot = Ragdoll::of(m, g.time).map(|mut r| {
                    r.carry(v3(m.push[0], m.vy, m.push[1]));
                    if let Some(d) = m.down {
                        // The blow, along the shove: the struck torso leads.
                        let f = d.pose.fall_yaw;
                        let seed = (g.time * 997.) as u32 ^ (id as u32).wrapping_mul(7919);
                        let dir = v3(f.sin(), 0., f.cos());
                        r.strike(dir, 6. * m.ch.scale, d.hit, seed);
                        // A full tumble, slower the bigger it is (the owner, 2026-11-28).
                        if let Some(at) = d.hit {
                            r.tumble(dir, at, crate::ragdoll::tumble_rate(m.ch.scale));
                        }
                    } else if let Some(d) = m.dying {
                        // Dead: the legs go, and it falls the way it was leaning.
                        let f = d.fall_yaw;
                        let seed = (g.time * 991.) as u32 ^ (id as u32).wrapping_mul(104_729);
                        r.strike(v3(f.sin(), 0., f.cos()), 3. * m.ch.scale, None, seed);
                    }
                    r
                });
            }
            match slot {
                Some(r) if m.down.is_some() || dying => {
                    r.step(g, m);
                    // The hand-over to the get-up: once it has lain still a moment, or as soon
                    // as it rests if the mashing has already lifted it; at most half a second.
                    if let Some(d) = m.down {
                        let settled = ((r.still() - 0.3) / 0.8).clamp(0., 1.);
                        let resting = (r.still() / 0.3).min(1.);
                        let to = settled.max((d.p * 12.).min(1.) * resting);
                        let dt = 1. / 60.;
                        r.handoff += (to - r.handoff).clamp(-2. * dt, 2. * dt);
                    }
                }
                Some(_) => *slot = None,
                None => {}
            }
        }
    }
    /// A knocked-down or dying mech's pose: the ragdoll's while it falls and lies, handing over
    /// to the get-up's once it has lain still a moment or the mashing has started.
    fn posed(&self, m: &Mech, id: MechId) -> Option<anim::DownPose> {
        let rag = self.rags.get(id).and_then(|r| r.as_ref());
        if m.dying.is_some() {
            return rag.map(|r| r.pose(m));
        }
        m.down?;
        let rag = rag.map(|r| (r.pose(m), r.handoff));
        anim::down_pose(m, rag)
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
        self.load_world(gl, g, eye);
        let vp = self.setup(gl, g, eye, dir, up, fov, w, h);
        let fog = fog_of(g);
        self.draw_world(gl, g, eye, fog[1]);
        for id in 0..g.mechs.len() {
            let m = &g.mechs[id];
            if m.gone {
                continue;
            }
            if id == g.player && g.spectate {
                continue; // parked off the field while you watch
            }
            if id == g.player && cam.is_none() {
                if g.guide.is_none() && m.alive {
                    self.draw_mech(gl, g, id, true);
                }
                continue;
            }
            if hypot2(m.x - eye.x, m.z - eye.z) <= fog[1] + 30. {
                self.draw_mech(gl, g, id, false);
            }
        }
        if let Some(d) = &g.digger {
            self.draw_digger(gl, d);
        }
        self.draw_bots(gl, g, eye, fog[1]);
        self.draw_cities(gl, g, eye, fog[1]);
        self.draw_debris(gl, g);
        self.draw_shots(g);
        let p = g.p();
        if let (Some(at), true, None) = (p.jet.at, p.jet.charge > 0. || p.jet.blasted, g.god) {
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
            && !g.spectate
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
