//! Drawing the demigods: their parts posed on the sim's joints, the knocked-down and the dying (their ragdolls).
use super::*;

/// A hopper's spring, round its thigh from `a` to `z`: squeezed as its leg folds (`reach`, hip to
/// ankle), let out as it opens.
fn coil(b: &mut Batch, a: V3, z: V3, reach: f32, sc: f32, col: [f32; 3]) {
    const RINGS: usize = 7;
    const FROM: f32 = 0.18;
    let to = lerp(0.56, 0.88, smooth((reach - 1.5) / 1.8));
    let w = (to - FROM) / RINGS as f32;
    for i in 0..RINGS {
        let f = FROM + w * i as f32;
        let (p, q) = (a + (z - a) * f, a + (z - a) * (f + (w * 0.5).max(0.03)));
        b.fx(Fx::Rod, false, &rod_mat(p, q, 1.15 * sc), col, 0.);
    }
}
impl Scene {
    /// One mech: the hull on its springs, the torso on top, the arms, the legs by IK from the feet.
    pub(super) fn draw_mech(&mut self, gl: &mut Gl, g: &Game, id: MechId, arms_only: bool) {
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
        // At home, outside it, its own way of walking there instead.
        let home = if id == g.player && !arms_only && m.dying.is_none() && m.down.is_none() {
            self.jaunt.tick(g, m);
            self.jaunt.pose
        } else {
            Default::default()
        };
        let base = base * M4::t(home.sway, home.bob, 0.) * M4::rz(home.hip);
        let sq = m.squash.x + m.jet.charge * 0.14;
        let (lean, arm_swing, lunge) = melee_pose(m);
        // (and it leans into its curves)
        let bank = if id == g.player { g.stroll.bank } else { 0. };
        let tb = base
            * M4::t(0., geo.torso_y + m.torso_drop, 0.)
            * M4::rz(home.roll - bank)
            * M4::s(1. + sq * 0.5, 1. - sq, 1. + sq * 0.5)
            * M4::ry(m.twist + walk.yaw)
            * M4::t(0., 0., lunge + walk.peck)
            * M4::rx(walk.nod + home.nod)
            * M4::rx(
                m.wob_p.x - lean
                    + m.torso_nod
                    + m.run_lean
                    + m.drive_lean.x
                    + dp.map_or(0., |d| d.lean),
            )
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
        // Lasers let go: every arm with one slams back, by how full it was. Charging, they draw in
        // and shiver.
        let since = g.frame.saturating_sub(m.lanced.0);
        let lanced = match an {
            Some((pr, _)) if m.lanced.0 > 0 && since < 20 => {
                anim::kick(pr, since, true) * (0.4 + 0.9 * m.lanced.1)
            }
            _ => 0.,
        };
        let drawn = if m.charge > 0. {
            let shiver = (g.time * 67. + id as f32 * 1.7).sin();
            stompy_sim::beams::charge_frac(m) * (0.22 + 0.05 * shiver)
        } else {
            0.
        };
        let zaps = |side: f32| {
            let sec = if side > 0. { Sec::LA } else { Sec::RA };
            m.w.iter()
                .any(|w| w.mount == sec && w.def.charge > 0. && !w.dead)
        };
        let kick_of = |w: Kicked| {
            let shot = kicked.filter(|k| k.0 == w).map_or(0., |k| k.1);
            match w {
                Kicked::Arm(s) if zaps(s) => shot.max(lanced) + drawn,
                _ => shot,
            }
        };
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
            if stompy_sim::hop::hops(m) && m.alive && !far {
                self.deck = Some((tb, m.team));
            }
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
                        let (gx, gz) = dot_grow(&at, m.ch.scale, dist);
                        let dot = tb * at * M4::s(gx, 1., gz);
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
                let [up, out, across] = home.arms[if side > 0. { 0 } else { 1 }];
                tb * M4::t(side * geo.arm_x, geo.arm_y, 0.)
                    * M4::ry(lag - side * across)
                    * M4::rz(side * out)
                    * M4::rx(reach + sw + swing + back * 0.25 - up)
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
                // Up over it, a little back and out; stood up out of them, back, so a foot
                // reaching ahead doesn't turn its knee out.
                Knee::Up => {
                    let out = 0.12 * l.hx.signum();
                    let tall = smooth(((hp.y - ankle.y) / sc - 1.9) / 1.6);
                    let back = lerp(0.5, 3.5, tall);
                    v3(c * out - sn * back, 1., -sn * out - c * back).norm()
                }
            };
            let hops = stompy_sim::hop::hops(m);
            let l2 = if hops {
                stompy_sim::hop::shin(&geo, (ankle - hp).len() / sc)
            } else {
                geo.l2
            };
            let k = solve_knee(hp, ankle, pole, geo.l1 * sc, l2 * sc);
            // (its knees up, the front of a leg is the way it faces)
            let front = if hops { v3(sn, -0.3, c) } else { pole };
            let (mt, ms) = (M4::limb(hp, k, front, sc), M4::limb(k, ankle, front, sc));
            let roll = if hops && dp.is_none() && m.dying.is_none() {
                stompy_sim::hop::foot_tip(&g.ter, m, i)
            } else {
                an.map_or(0., |(pr, _)| anim::foot_roll(pr, m, i))
            };
            if hops && !far {
                coil(b, hp, k, (ankle - hp).len() / sc, sc, m.ch.acc);
            }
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
    /// The match, from the cockpit (or a fixed camera). Returns the view-projection, for the HUD.
    /// A ragdoll for each mech just thrown (knocked down) or going down dead, stepped once a
    /// frame; gone when it's up again.
    pub(super) fn step_rags(&mut self, g: &Game) {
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
    pub(super) fn posed(&self, m: &Mech, id: MechId) -> Option<anim::DownPose> {
        let rag = self.rags.get(id).and_then(|r| r.as_ref());
        if m.dying.is_some() {
            return rag.map(|r| r.pose(m));
        }
        m.down?;
        let rag = rag.map(|r| (r.pose(m), r.handoff));
        anim::down_pose(m, rag)
    }
}

/// A far-off pupil's dot (`at`, a disc across its x and z, on a demigod `scale` times its size,
/// `dist` away): how much wider to draw it each way so neither is under a pixel or two. Each way
/// on its own: a slit grows across, never along (bug 7: both grew by the narrow side's factor, so
/// a slit's long side was drawn many times too big).
fn dot_grow(at: &M4, scale: f32, dist: f32) -> (f32, f32) {
    let need = dist * DOT_MIN;
    let grow = |c: usize| {
        let r = v3(at.0[c], at.0[c + 1], at.0[c + 2]).len() * scale;
        (need / r.max(1e-3)).max(1.)
    };
    (grow(0), grow(8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bug 7: far off, every demigod's pupil is drawn at least a pixel or two across each way and
    /// never longer than it is, or that minimum, either way.
    #[test]
    fn far_pupils_grow_each_way_on_their_own() {
        let look = crate::pupil::Look {
            wander: 0.,
            ..Default::default()
        };
        for &ch in Ch::ALL {
            let s = stompy_sim::data::chassis(ch).scale;
            for dist in [100., 300., 800.] {
                for at in crate::models::pupils(ch, 0., 0., &look) {
                    let (gx, gz) = dot_grow(&at, s, dist);
                    let dot = at * M4::s(gx, 1., gz);
                    let need = dist * DOT_MIN;
                    for c in [0, 8] {
                        let was = v3(at.0[c], at.0[c + 1], at.0[c + 2]).len() * s;
                        let now = v3(dot.0[c], dot.0[c + 1], dot.0[c + 2]).len() * s;
                        assert!(now >= need * 0.999, "{ch:?} at {dist} m: {now} across");
                        assert!(
                            now <= was.max(need) * 1.001,
                            "{ch:?} at {dist} m: {now} m, was {was}"
                        );
                    }
                }
            }
        }
    }

    /// Bug 8: walking backward, or stopping and reversing straight after walking, no demigod's
    /// legs reach past their length from their hips as drawn, or further than walking ahead (a
    /// little past it, at speed) does.
    #[test]
    fn legs_reach_no_further_walking_backward_than_ahead() {
        use stompy_sim::data::*;
        use stompy_sim::update::update;
        use stompy_sim::{Game, Input};
        // The legs' worst reach as drawn, over 8 s on throttle `thr(second)`.
        let reach = |ch: Ch, thr: fn(usize) -> f32| {
            let mut g = Game::new(3);
            stompy_sim::state::start_free_play(
                &mut g,
                Biome::Dusk,
                TimeOfDay::Dusk,
                Weather::Clear,
                0,
                3,
                ch,
                Diff::Normal,
                true,
            );
            let mut worst = 0f32;
            for f in 0..60 * 8 {
                let i = Input {
                    thr: thr(f / 60),
                    ..Default::default()
                };
                update(&mut g, &i, 1. / 60.);
                let m = g.p();
                let (geo, sc) = (m.geo, m.ch.scale);
                // The hips as `draw` puts them.
                let base = M4::t(m.x, m.y + m.bob - m.sag.x, m.z)
                    * M4::ry(m.yaw)
                    * M4::s1(sc)
                    * M4::rx(m.tilt_p.x)
                    * M4::rz(m.lean + m.tilt_r.x)
                    * M4::t(m.sway, 0., m.surge);
                let walk = crate::anim::profile(m.key())
                    .map_or_else(Default::default, |pr| crate::anim::body(pr, m));
                let base = base * M4::t(walk.sway, walk.bob, 0.) * M4::rz(walk.roll);
                for (k, l) in geo.legs().iter().enumerate() {
                    let hip = base.apply(v3(l.hx, geo.hip, l.hz));
                    let ankle = m.feet[k].pos + v3(0., geo.ankle * sc, 0.);
                    worst = worst.max((ankle - hip).len() / ((geo.l1 + geo.l2) * sc));
                }
            }
            worst
        };
        {
            for &ch in Ch::ALL {
                let ahead = reach(ch, |_| 1.);
                let back = reach(ch, |_| -1.);
                let stop_go = reach(ch, |s| match s {
                    0..=2 => 1.,
                    3 => 0.,
                    _ => -1.,
                });
                assert!(ahead < 1.08, "{ch:?}: ahead {ahead}");
                for (name, r) in [("backward", back), ("stopping and reversing", stop_go)] {
                    assert!(
                        r <= ahead.max(1.) + 0.02,
                        "{ch:?}: {name} reaches {r}, ahead {ahead}"
                    );
                }
            }
        }
    }
}
