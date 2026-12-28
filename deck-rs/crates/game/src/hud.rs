//! The HUD and every menu: monospace green text and line work drawn as
//! polygons (a 5x7 pixel font, each pixel a quad), on top of the 3D view.
//! Readable at a glance at arm's length: heat, damage, target and ammo.
use crate::font::FONT;
use crate::gl::{Gl, Mesh, Mode};
use stompy_sim::beams::melt_frac;
use stompy_sim::data::names::*;
use stompy_sim::data::*;
use stompy_sim::geom::{center_of, lead_point};
use stompy_sim::math::*;
use stompy_sim::*;

pub type Col = [f32; 3];
pub const GREEN: Col = [0.36, 1., 0.36];
pub const AMBER: Col = [1., 0.8, 0.2];
pub const RED: Col = [1., 0.27, 0.27];
pub const DIM: Col = [0.14, 0.42, 0.14];
pub const WHITE: Col = [0.95, 1., 0.95];
pub const BLACK: Col = [0.02, 0.03, 0.02];
/// Behind the text: dark enough to hold the green off any palette.
pub const SHADOW: Col = [0.01, 0.04, 0.02];

#[derive(Default)]
pub struct Hud {
    b: Vec<f32>,
    mesh: Option<Mesh>,
    pub w: f32,
    pub h: f32,
}
pub(crate) fn glyph(c: char) -> Option<&'static [u8]> {
    let c = c.to_ascii_uppercase() as usize;
    if !(32..96).contains(&c) {
        return None;
    }
    let g = FONT[c - 32].as_bytes();
    if g.is_empty() {
        None
    } else {
        Some(g)
    }
}
impl Hud {
    pub fn begin(&mut self, w: i32, h: i32) {
        self.w = w as f32;
        self.h = h as f32;
        self.b.clear();
    }
    fn tri(&mut self, p: [f32; 6], c: Col) {
        for k in 0..3 {
            self.b
                .extend_from_slice(&[p[k * 2], p[k * 2 + 1], 0., 0., 0., 1., c[0], c[1], c[2]]);
        }
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Col) {
        self.tri([x, y, x + w, y, x + w, y + h], c);
        self.tri([x, y, x + w, y + h, x, y + h], c);
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, t: f32, c: Col) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-4 {
            return;
        }
        let (nx, ny) = (-dy / l * t / 2., dx / l * t / 2.);
        self.tri([x0 + nx, y0 + ny, x1 + nx, y1 + ny, x1 - nx, y1 - ny], c);
        self.tri([x0 + nx, y0 + ny, x1 - nx, y1 - ny, x0 - nx, y0 - ny], c);
    }
    /// An arc: angles are 0 at the top, clockwise.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32, t: f32, c: Col) {
        let n = (((a1 - a0).abs() * r / 6.) as usize + 2).min(96);
        for i in 0..n {
            let (u0, u1) = (
                a0 + (a1 - a0) * i as f32 / n as f32,
                a0 + (a1 - a0) * (i + 1) as f32 / n as f32,
            );
            self.line(
                cx + u0.sin() * r,
                cy - u0.cos() * r,
                cx + u1.sin() * r,
                cy - u1.cos() * r,
                t,
                c,
            );
        }
    }
    pub fn poly(&mut self, xy: &[f32], c: Col) {
        for i in 1..xy.len() / 2 - 1 {
            self.tri(
                [
                    xy[0],
                    xy[1],
                    xy[i * 2],
                    xy[i * 2 + 1],
                    xy[i * 2 + 2],
                    xy[i * 2 + 3],
                ],
                c,
            );
        }
    }
    pub fn text_w(px: f32, s: &str) -> f32 {
        s.chars().count() as f32 * 6. * px - px
    }
    /// Text with a dark drop shadow one font pixel down and right, so the green reads on any
    /// palette (the glacier's white, the desert's peach).
    pub fn text(&mut self, x: f32, y: f32, px: f32, s: &str, c: Col) {
        for (dx, col) in [(px, SHADOW), (0., c)] {
            for (k, ch) in s.chars().enumerate() {
                let Some(g) = glyph(ch) else { continue };
                let x0 = x + dx + k as f32 * 6. * px;
                for r in 0..7 {
                    for q in 0..5 {
                        if g.get(r * 5 + q) == Some(&b'#') {
                            self.rect(x0 + q as f32 * px, y + dx + r as f32 * px, px, px, col);
                        }
                    }
                }
            }
        }
    }
    pub fn text_c(&mut self, cx: f32, y: f32, px: f32, s: &str, c: Col) {
        self.text(cx - Hud::text_w(px, s) / 2., y, px, s, c);
    }
    /// Draw what is batched so far, dithered (1: solid).
    pub fn flush(&mut self, gl: &mut Gl, dither: f32) {
        if self.b.is_empty() {
            return;
        }
        let o = M4::ortho(0., self.w, self.h, 0., -1., 1.);
        gl.mode(Mode::Hud);
        gl.camera(&o, V3::ZERO);
        gl.dither(dither);
        gl.update(&mut self.mesh, &self.b);
        if let Some(m) = &self.mesh {
            gl.draw_plain(m, &M4::ID);
        }
        gl.dither(1.);
        self.b.clear();
    }
}
/// Where a world point lands on screen, or None behind the camera.
pub fn project(vp: &M4, p: V3, w: f32, h: f32) -> Option<(f32, f32)> {
    let m = &vp.0;
    let (cx, cy, cw) = (
        m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
        m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
        m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15],
    );
    if cw <= 0.01 {
        return None;
    }
    Some(((cx / cw * 0.5 + 0.5) * w, (1. - (cy / cw * 0.5 + 0.5)) * h))
}
fn hp_col(frac: f32, t: f32) -> Col {
    if frac <= 0. {
        [0.12, 0.12, 0.12]
    } else if frac < 0.15 && t % 0.3 < 0.15 {
        WHITE
    } else if frac > 0.6 {
        GREEN
    } else if frac > 0.3 {
        AMBER
    } else {
        RED
    }
}
/// The ring: your own damage in the middle, heat up the left, jets up the right, speed along the bottom.
fn ring(h: &mut Hud, g: &Game, cx: f32, cy: f32, r: f32, s: f32) {
    let p = g.p();
    let t = 2.5 * s;
    h.arc(cx, cy, r, -0.75 * PI, -0.25 * PI, t, DIM);
    h.arc(cx, cy, r, 0.25 * PI, 0.75 * PI, t, DIM);
    h.arc(cx, cy, r, 0.7 * PI, 1.3 * PI, t, DIM);
    // Heat: amber over 55, red over 80, flashing over 85; the reactor down, it goes dark and blinks.
    let heat = clamp(p.heat / 100., 0., 1.);
    let mut hc = if p.heat > 80. {
        RED
    } else if p.heat > 55. {
        AMBER
    } else {
        GREEN
    };
    if p.heat > 85. && g.time % 0.25 < 0.12 {
        hc = WHITE;
    }
    if p.shutdown && g.time % 0.6 < 0.3 {
        hc = DIM;
    }
    h.arc(
        cx,
        cy,
        r,
        -0.75 * PI,
        -0.75 * PI + 0.5 * PI * heat,
        t * 2.2,
        hc,
    );
    // (A demigod without jump jets shows its dashing tank there: docs/specs/15-dash.md.)
    if p.jets > 0 || !g.no_dash {
        h.arc(
            cx,
            cy,
            r,
            0.75 * PI,
            0.75 * PI - 0.5 * PI * p.fuel,
            t * 2.2,
            if p.fuel >= 1. { GREEN } else { DIM },
        );
        if p.jet.charge > 0. {
            h.arc(
                cx,
                cy,
                r - 6. * s,
                0.75 * PI,
                0.75 * PI - 0.5 * PI * p.jet.charge,
                t * 1.6,
                WHITE,
            );
        }
    }
    // Speed: reverse to full from left to right along the bottom, a tick at zero, the throttle's notch outside.
    // (Mid-dash its legs carry nothing: the speed it's going over the ground.)
    let speed = p
        .dash
        .map_or(p.speed, |d| (d.v[0] * d.v[0] + d.v[1] * d.v[1]).sqrt());
    let spa = |u: f32| 1.3 * PI - 0.6 * PI * u;
    let (sp, zero) = (
        (clamp(speed / p.max_speed, -0.35, 1.) + 0.35) / 1.35,
        0.35 / 1.35,
    );
    if sp > zero {
        h.arc(cx, cy, r, spa(zero), spa(sp), t * 2.2, GREEN);
    } else {
        h.arc(cx, cy, r, spa(sp), spa(zero), t * 2.2, AMBER);
    }
    let tick = |h: &mut Hud, a: f32, r0: f32, r1: f32, w: f32, c: Col| {
        h.line(
            cx + a.sin() * r0,
            cy - a.cos() * r0,
            cx + a.sin() * r1,
            cy - a.cos() * r1,
            w,
            c,
        )
    };
    tick(h, spa(zero), r - 7. * s, r + 7. * s, t, GREEN);
    // The dash's notch, half way up the jets: lit when there's fuel for one.
    if !g.no_dash {
        let ready = p.fuel >= stompy_sim::dash::DASH_FUEL;
        let a = 0.75 * PI - 0.5 * PI * stompy_sim::dash::DASH_FUEL;
        tick(
            h,
            a,
            r - 7. * s,
            r + 7. * s,
            t,
            if ready { GREEN } else { DIM },
        );
    }
    tick(
        h,
        spa((clamp(p.throttle, -0.35, 1.) + 0.35) / 1.35),
        r + 5. * s,
        r + 12. * s,
        t * 1.6,
        AMBER,
    );
    h.text_c(
        cx,
        cy + r + 16. * s,
        2. * s,
        &format!("{} KPH", (speed.abs() * 3.6) as i32),
        GREEN,
    );
    // The damage diagram: torso, arms, legs, each by its armour.
    let u = r * 0.012;
    let f = |sec: Sec| p.hp[sec.i()] / p.max[sec.i()];
    h.rect(
        cx - 14. * u,
        cy - 30. * u,
        28. * u,
        32. * u,
        hp_col(f(Sec::T), g.time),
    );
    h.rect(
        cx - 30. * u,
        cy - 26. * u,
        12. * u,
        30. * u,
        hp_col(f(Sec::LA), g.time),
    );
    h.rect(
        cx + 18. * u,
        cy - 26. * u,
        12. * u,
        30. * u,
        hp_col(f(Sec::RA), g.time),
    );
    h.rect(
        cx - 14. * u,
        cy + 6. * u,
        12. * u,
        34. * u,
        hp_col(f(Sec::LL), g.time),
    );
    h.rect(
        cx + 2. * u,
        cy + 6. * u,
        12. * u,
        34. * u,
        hp_col(f(Sec::RL), g.time),
    );
    if p.heat > 85. && !p.shutdown {
        h.text_c(cx, cy - r - 18. * s, 2. * s, "HEAT", RED);
    }
    if p.shutdown {
        h.text_c(
            cx,
            cy - r - 18. * s,
            2. * s,
            "SHUTDOWN",
            if g.time % 0.6 < 0.3 { RED } else { AMBER },
        );
    }
    if melt_frac(p) > 0.05 {
        h.text_c(
            cx,
            cy - r - 36. * s,
            2. * s,
            "MELTING",
            if melt_frac(p) > 0.6 { RED } else { AMBER },
        );
    }
}
fn weapons(h: &mut Hud, g: &Game, x: f32, mut y: f32, s: f32) {
    let p = g.p();
    let (px, row) = (2. * s, 17. * s);
    let label = ["ENERGY  RT", "BALLISTIC  RB", "MISSILE  LT", "FUSION  LB"];
    for &cat in Cat::ALL {
        let mut first = true;
        for w in p.w.iter().filter(|w| w.def.cat == cat) {
            if first {
                h.text(x, y, px, label[cat.i()], DIM);
                y += row;
                first = false;
            }
            let out = w.def.ammo > 0 && w.ammo <= 0;
            let c = if w.dead {
                DIM
            } else if out {
                RED
            } else {
                GREEN
            };
            if w.def.kind == WKind::Fusion {
                let scan = if p.fusion.on && p.fusion.mech.is_some() {
                    (p.fusion.t / w.def.scan).min(1.)
                } else {
                    0.
                };
                h.text(
                    x,
                    y,
                    px,
                    weapon_name(w.key),
                    if w.cd > 0. {
                        DIM
                    } else if p.fusion.mech.is_some() {
                        WHITE
                    } else {
                        c
                    },
                );
                if w.cd > 0. {
                    h.text(
                        x + 150. * s,
                        y,
                        px,
                        &format!("{}S", w.cd.ceil() as i32),
                        DIM,
                    );
                } else if scan > 0. {
                    h.rect(x, y + 12. * s, 180. * s * scan, 3. * s, WHITE);
                }
            } else {
                h.text(x, y, px, weapon_name(w.key), c);
                if w.def.ammo > 0 {
                    h.text(x + 150. * s, y, px, &w.ammo.to_string(), c);
                }
                if w.def.charge > 0. && p.charge > 0. && !w.dead {
                    // A laser charging (docs/specs/18-lasers.md): white when full.
                    let k = clamp(p.charge / w.def.charge, 0., 1.);
                    h.rect(
                        x,
                        y + 12. * s,
                        180. * s * k,
                        3. * s,
                        if k >= 1. { WHITE } else { c },
                    );
                } else if w.def.kind != WKind::Beam && w.def.cd > 0. && w.cd > 0. {
                    h.rect(
                        x,
                        y + 12. * s,
                        180. * s * (1. - clamp(w.cd / w.def.cd, 0., 1.)),
                        2. * s,
                        DIM,
                    );
                }
            }
            y += row;
        }
    }
}
fn radar(h: &mut Hud, g: &Game, cx: f32, cy: f32, r: f32, s: f32) {
    let p = g.p();
    let (yaw, range) = (p.view_yaw(), RADAR_RANGE * WEATHER[g.weather.i()].radar);
    h.arc(cx, cy, r, 0., TAU, 1.5 * s, DIM);
    let wedge = [
        cx,
        cy,
        cx + (-0.5f32).sin() * r,
        cy - (-0.5f32).cos() * r,
        cx + 0.5f32.sin() * r,
        cy - 0.5f32.cos() * r,
    ];
    h.poly(&wedge, BLACK);
    h.line(cx, cy, wedge[2], wedge[3], s, DIM);
    h.line(cx, cy, wedge[4], wedge[5], s, DIM);
    h.rect(cx - 2. * s, cy - 2. * s, 4. * s, 4. * s, GREEN);
    // The furnaces, at the rim when they're further off; one with raiders at it blinks.
    for c in &g.cities {
        if c.flame.alarm && (g.time * 3.).fract() < 0.4 {
            continue;
        }
        let (dx, dz) = (c.pos.x - p.x, c.pos.z - p.z);
        let (a, rr) = (dx.atan2(dz) - yaw, (hypot2(dx, dz) / range).min(1.) * r);
        let (x, y, k) = (cx + a.sin() * rr, cy - a.cos() * rr, 4.5 * s);
        let col = if c.team == p.team { GREEN } else { RED };
        for (x0, y0, x1, y1) in [
            (-k, -k, k, -k),
            (k, -k, k, k),
            (k, k, -k, k),
            (-k, k, -k, -k),
        ] {
            h.line(x + x0, y + y0, x + x1, y + y1, 1.5 * s, col);
        }
    }
    for (i, m) in g.mechs.iter().enumerate() {
        if i == g.player || !m.alive {
            continue;
        }
        let (dx, dz) = (m.x - p.x, m.z - p.z);
        let d = hypot2(dx, dz);
        if d > range {
            continue;
        }
        let (a, rr) = (dx.atan2(dz) - yaw, d / range * r);
        let jx = if p.scramble > 0. {
            ((g.time * 91. + i as f32 * 7.).sin()) * 10. * s
        } else {
            0.
        };
        let c = if Some(i) == g.target {
            WHITE
        } else if m.team == 0 {
            GREEN
        } else {
            RED
        };
        h.rect(
            cx + a.sin() * rr - 2.5 * s + jx,
            cy - a.cos() * rr - 2.5 * s,
            5. * s,
            5. * s,
            c,
        );
    }
}
/// The target: brackets coloured by its torso, a diamond on a lock, the distance, the shell's lead.
fn target(h: &mut Hud, g: &Game, vp: &M4, s: f32) {
    let Some(t) = g.target else { return };
    let (tm, p) = (&g.mechs[t], g.p());
    if !tm.alive || p.scramble > 0. {
        return;
    }
    let c = center_of(tm);
    let (Some((sx, sy)), Some((_, ry))) = (
        project(vp, c, h.w, h.h),
        project(vp, v3(tm.x, tm.top(), tm.z), h.w, h.h),
    ) else {
        return;
    };
    let r = (14. * s).max((sy - ry).abs() * 0.75);
    let col = hp_col(tm.hp[Sec::T.i()] / tm.max[Sec::T.i()], g.time);
    let tk = 2. * s;
    if g.lock_on {
        let d = [(0., -r), (r, 0.), (0., r), (-r, 0.), (0., -r)];
        for k in 0..4 {
            h.line(
                sx + d[k].0,
                sy + d[k].1,
                sx + d[k + 1].0,
                sy + d[k + 1].1,
                tk,
                col,
            );
        }
    } else {
        let k = r * 0.4;
        for (ox, oy) in [(-r, -r), (r, -r), (-r, r), (r, r)] {
            h.line(sx + ox, sy + oy, sx + ox - k * sign(ox), sy + oy, tk, col);
            h.line(sx + ox, sy + oy, sx + ox, sy + oy - k * sign(oy), tk, col);
        }
    }
    h.text_c(
        sx,
        sy + r + 6. * s,
        2. * s,
        &format!("{} M", (c - g.eye).len() as i32),
        col,
    );
    if g.lock {
        if let Some((lx, ly)) = project(vp, lead_point(g.eye, tm, weapon(Wpn::Ac).speed), h.w, h.h)
        {
            let d = 5. * s;
            let pts = [(0., -d), (d, 0.), (0., d), (-d, 0.), (0., -d)];
            for k in 0..4 {
                h.line(
                    lx + pts[k].0,
                    ly + pts[k].1,
                    lx + pts[k + 1].0,
                    ly + pts[k + 1].1,
                    s,
                    col,
                );
            }
        }
    }
}
pub struct HudOpts {
    pub scale: f32,
    pub debug: bool,
    pub fps: f32,
    pub draws: usize,
    /// Triangles drawn, and the sim's and the 3D drawing's ms a frame (CPU side).
    pub tris: usize,
    pub sim_ms: f32,
    pub draw_ms: f32,
    pub pad: bool,
    /// X held up at a surgeon: the city, all of it (docs/specs/16-city-menus.md).
    pub city: bool,
    /// Outside your demigod at home, and how far open the iris between is (`homecam::iris`).
    pub outside: bool,
    pub iris: f32,
}
/// The buttons for what the demo says to do.
fn tip_keys(t: stompy_sim::tour::Tip, pad: bool) -> &'static str {
    use stompy_sim::tour::Tip::*;
    let (p, k) = match t {
        Walk | March => (
            "LEFT STICK WALK   RIGHT STICK LOOK",
            "WASD WALK   MOUSE LOOK",
        ),
        Shoot | Guards => (
            "HOLD RT, LET GO   RB BOOM   LT BEES",
            "HOLD LEFT CLICK, LET GO   RIGHT CLICK BOOM   F BEES",
        ),
        GoUp | Digger | Big | StepIn => ("PRESS D-PAD UP", "PRESS Q"),
        Dig => (
            "X CURL UP   HOLD RT AND ROLL AT IT",
            "R CURL UP   HOLD LEFT CLICK AND ROLL AT IT",
        ),
        Punch => ("GET CLOSE   R4 PUNCH", "GET CLOSE   E PUNCH"),
        Ember | Stamp | Light | Watch | Wait | Done => ("", ""),
    };
    if pad {
        p
    } else {
        k
    }
}
/// The demo's line (docs/specs/23-demo.md), low in the view on a plate: what to do, how far and
/// which way, the buttons for it, and how far along you are.
fn tip(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, face: f32, o: &HudOpts) {
    use stompy_sim::tour::{self, Goal};
    let (Some((t, at)), Some(tour)) = (tour::tip(g), &g.tour) else {
        return;
    };
    let s = (o.scale * h.h / 800.).max(0.5);
    let me = match g.seat {
        Seat::Surgeon(c) => g.cities[c].surgeon.cursor,
        _ => stompy_sim::digger::here(g),
    };
    let mut line = tip_line(t).to_string();
    if let Some(at) = at {
        line += &format!("  {} M", hypot2(at.x - me.x, at.z - me.z).round() as i32);
    }
    let keys = tip_keys(t, o.pad);
    let count = format!("{} OF {}", (tour.goal as usize + 1).min(Goal::N), Goal::N);
    let (cx, y) = (h.w / 2., h.h * 0.7);
    let w = Hud::text_w(3. * s, &line).max(Hud::text_w(1.8 * s, keys)) + 40. * s;
    let tall = if keys.is_empty() { 54. } else { 76. } * s;
    h.flush(gl, 1.);
    h.rect(cx - w / 2., y - 22. * s, w, tall, [0.02, 0.07, 0.04]);
    h.flush(gl, 0.7);
    h.text_c(cx, y - 15. * s, 1.5 * s, &count, [0.3, 0.75, 0.3]);
    h.text_c(cx, y + 2. * s, 3. * s, &line, AMBER);
    h.text_c(cx, y + 34. * s, 1.8 * s, keys, GREEN);
    // Where it is: a chevron over it in view, else an arrow by the line, the way to turn.
    let Some(at) = at else { return };
    let up = if t == tour::Tip::Dig { 4. } else { 14. };
    let seen = project(vp, at + v3(0., up, 0.), h.w, h.h);
    let (mx, my) = (40. * s, 60. * s);
    match seen.filter(|&(x, y)| x > mx && x < h.w - mx && y > my && y < h.h - my) {
        Some((x, y)) => {
            let r = 11. * s;
            h.line(x - r, y - r, x, y, 3.5 * s, AMBER);
            h.line(x + r, y - r, x, y, 3.5 * s, AMBER);
        }
        None => arrow(h, face, at - me, cx, y - 52. * s, 24. * s, s, AMBER),
    }
}
/// The instruments for a match in play: each seat's, and the demo's line over them.
pub fn draw_hud(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, o: &HudOpts) {
    seat_hud(h, gl, g, vp, o);
    iris(h, gl, o.iris);
    let face = match (g.seat, &g.digger) {
        (Seat::Surgeon(c), _) if g.cities[c].surgeon.wheel || o.city => return,
        (Seat::Surgeon(c), _) => g.cities[c].surgeon.look,
        (Seat::Digger, Some(d)) => d.cam_yaw,
        _ => g.p().view_yaw(),
    };
    tip(h, gl, g, vp, face, o);
    h.flush(gl, 1.);
}
fn seat_hud(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, o: &HudOpts) {
    // Each seat its own HUD; in your demigod, the cockpit's, below.
    match (g.seat, &g.digger) {
        (Seat::Watch, _) => return watch_hud(h, gl, g, o),
        (Seat::Digger, Some(d)) => return dig_hud(h, gl, g, d, o),
        (Seat::Surgeon(c), _) => return surgeon_hud(h, gl, g, vp, c, o),
        _ => {}
    }
    let p = g.p();
    let s = (o.scale * h.h / 800.).max(0.5);
    if o.outside {
        return home_hud(h, gl, g, s, o);
    }
    // In a city's free play: mending near home, and the way back up.
    if g.city_game() && p.alive {
        if p.mending {
            h.text_c(h.w / 2., 64. * s, 2. * s, "MENDING", GREEN);
        }
        flame_line(h, g, s);
        // (at home, in the cockpit: the way back out)
        let out = match (g.stroll.home, o.pad) {
            (None, _) => String::new(),
            (_, true) => "   D-PAD RIGHT  OUTSIDE".into(),
            (_, false) => "   V  OUTSIDE".to_string(),
        };
        let t = way_up(o) + &out;
        h.text(16. * s, h.h - 20. * s, 1.5 * s, &t, DIM);
    }
    let drop = (g.kick + g.bob.x) * 2.5 * s; // the HUD floats behind the camera's drop
    let (cx, cy) = (h.w / 2., h.h / 2. + drop);
    if let Some(gd) = &g.guide {
        // Riding a volley: the nose camera.
        h.text_c(
            cx,
            40. * s,
            3. * s,
            if gd.n > 0 {
                "MISSILE CAM"
            } else {
                "SIGNAL LOST"
            },
            if gd.n > 0 { GREEN } else { RED },
        );
        h.arc(cx, cy, 20. * s, 0., TAU, 2. * s, GREEN);
        let (w, hh) = (h.w, h.h);
        for (x, y, ww, hhh) in [
            (0., 0., w, 6. * s),
            (0., hh - 6. * s, w, 6. * s),
            (0., 0., 6. * s, hh),
            (w - 6. * s, 0., 6. * s, hh),
        ] {
            h.rect(x, y, ww, hhh, DIM);
        }
        h.flush(gl, 1.);
        return;
    }
    // The crosshair: four ticks and a dot; an X when a hit lands. It's over what a shot would hit,
    // not the middle of the view: the body's lean, its step and the guns' kick move the view and
    // not the aim (bug 19).
    let on =
        project(vp, stompy_sim::geom::sight(g), h.w, h.h).filter(|_| p.down.is_none() && p.alive);
    let (mid, (cx, cy)) = ((cx, cy), on.unwrap_or((cx, cy)));
    let full = stompy_sim::beams::charge_frac(p);
    if full > 0. {
        // The lasers' charge: a ring closing round it from below, white and beating when full.
        let r = (30. - 6. * full) * s;
        let (col, t) = if full >= 1. {
            (WHITE, 4. + 1.5 * (g.time * 41.).sin())
        } else {
            (AMBER.map(|v| lerp(v, 1., full * 0.6)), 3.)
        };
        h.arc(cx, cy, r, 0., TAU, 1. * s, DIM);
        h.arc(cx, cy, r, PI - PI * full, PI + PI * full, t * s, col);
    }
    let (r, gap) = (14. * s, 6. * s);
    h.line(cx - r, cy, cx - gap, cy, 2. * s, GREEN);
    h.line(cx + gap, cy, cx + r, cy, 2. * s, GREEN);
    h.line(cx, cy - r, cx, cy - gap, 2. * s, GREEN);
    h.line(cx, cy + gap, cx, cy + r, 2. * s, GREEN);
    h.rect(cx - s, cy - s, 2. * s, 2. * s, GREEN);
    if g.hit_mark > 0. {
        let k = 5. * s;
        h.line(cx - k, cy - k, cx + k, cy + k, 2. * s, WHITE);
        h.line(cx - k, cy + k, cx + k, cy - k, 2. * s, WHITE);
    }
    let (cx, cy) = mid;
    if let Some(d) = p.down {
        // Knocked down: what to do, and how far the mashing has got.
        h.text_c(cx, cy - 70. * s, 4. * s, "DOWN", RED);
        if stompy_sim::down::can_mash(&d) {
            h.text_c(cx, cy + 40. * s, 2. * s, "MASH A TO GET UP", AMBER);
            let (w, bh) = (180. * s, 8. * s);
            h.rect(cx - w / 2., cy + 60. * s, w, bh, DIM);
            h.rect(cx - w / 2., cy + 60. * s, w * d.up, bh, AMBER);
        }
    }
    if g.punch_ready {
        h.text_c(
            cx,
            cy + 22. * s,
            2. * s,
            "PUNCH",
            if p.melee.is_some() { WHITE } else { AMBER },
        );
    }
    if p.jet.charge > 0. && p.jet.on {
        h.text_c(cx, cy - 32. * s, 2. * s, "STOMP", WHITE);
    }
    target(h, g, vp, s);
    ring(h, g, 110. * s, h.h - 125. * s + drop * 0.5, 72. * s, s);
    weapons(h, g, h.w - 215. * s, h.h - 185. * s + drop * 0.5, s);
    radar(h, g, h.w - 75. * s, 80. * s, 55. * s, s);
    let free = if g.tour.is_some() {
        TOUR_NAME
    } else {
        "FREE PLAY"
    };
    let name = g.mission.map_or(free, |m| MISSION_NAMES[m]);
    h.text(16. * s, 14. * s, 2. * s, name, DIM);
    h.text(
        16. * s,
        32. * s,
        2. * s,
        &format!("ENEMIES {}", g.enemies_left()),
        GREEN,
    );
    h.text(
        16. * s,
        50. * s,
        2. * s,
        &format!("{}:{:02}", g.time as i32 / 60, g.time as i32 % 60),
        DIM,
    );
    let hd = ((-p.view_yaw() * 180. / PI) as i32).rem_euclid(360);
    h.text_c(cx, 14. * s, 2. * s, &format!("{hd:03}"), GREEN);
    for k in -3..=3 {
        let a = hd + k * 15 - hd % 15;
        let dx = (a - hd) as f32 * 4. * s;
        h.rect(
            cx + dx - s,
            30. * s,
            2. * s,
            if a % 90 == 0 { 8. } else { 4. } * s,
            DIM,
        );
    }
    if let Some(t) = g.target.filter(|&t| g.mechs[t].alive) {
        let a = wrap((g.mechs[t].x - p.x).atan2(g.mechs[t].z - p.z) - p.view_yaw()) * 180. / PI;
        if a.abs() < 50. {
            h.rect(cx - a * 4. * s - 2. * s, 36. * s, 4. * s, 4. * s, RED);
        }
    }
    // Messages: the cockpit voice and the rest, under the crosshair.
    for (i, m) in g.msgs.iter().enumerate() {
        if m.t < 0.3 && m.t % 0.1 < 0.05 {
            continue;
        }
        h.text_c(
            cx,
            cy + 60. * s + i as f32 * 16. * s,
            2. * s,
            &m.text.to_uppercase(),
            if m.warn { AMBER } else { GREEN },
        );
    }
    readout(h, g, o, s);
    static_after_a_wreck(h, g, s);
    h.flush(gl, 1.);
    flashes(h, gl, g, p.shutdown);
}
/// Staggered by a wrecking ball, the readout takes the blow too: it jumps about, drops out on
/// some frames, and bars of static run across it, all fading as the stagger passes.
fn static_after_a_wreck(h: &mut Hud, g: &Game, s: f32) {
    let k = (g.p().stagger / FIST_CHAIN.stagger).clamp(0., 1.);
    if k <= 0. {
        return;
    }
    let n = |i: u64| {
        let x = ((g.frame.wrapping_mul(2654435761) ^ i.wrapping_mul(40503)) % 10007) as f32;
        x / 10007.
    };
    if n(1) < 0.35 * k {
        h.b.clear(); // a frame the readout drops out
    } else {
        let (dx, dy) = ((n(2) - 0.5) * 24. * s * k, (n(3) - 0.5) * 14. * s * k);
        for v in h.b.chunks_mut(9) {
            v[0] += dx;
            v[1] += dy;
        }
    }
    for i in 0..(14. * k) as u64 {
        let y = n(10 + i) * h.h;
        let (x, w) = (n(40 + i) * h.w * 0.6, h.w * (0.2 + 0.6 * n(70 + i)));
        let c = if n(100 + i) < 0.5 {
            DIM
        } else {
            [0.5, 0.55, 0.5]
        };
        h.rect(x, y, w, (1. + 3. * n(130 + i)) * s, c);
    }
}
/// The debug readout (View held + Y, or F3): the frame's costs, for measuring battles.
fn readout(h: &mut Hud, g: &Game, o: &HudOpts, s: f32) {
    if o.debug {
        let t = format!(
            "{:4.1} FPS  {} DRAWS  {} PARTS  {} SHOTS  {}",
            o.fps,
            o.draws,
            g.parts.len(),
            g.shots.len(),
            if o.pad { "PAD" } else { "KEYS" }
        );
        h.text(16. * s, 70. * s, 1.5 * s, &t, DIM);
        let alive = g.mechs.iter().filter(|m| m.alive).count();
        let robots = g.crowd.bots.len();
        let t = format!(
            "{} MECHS  {} ROBOTS  SIM {:.2} MS  DRAW {:.2} MS  {}K TRIS",
            alive,
            robots,
            o.sim_ms,
            o.draw_ms,
            o.tris / 1000
        );
        h.text(16. * s, 84. * s, 1.5 * s, &t, DIM);
    }
}
/// The flashes: a dithered sheet of red or white, never a blend; dark under a shutdown.
fn flashes(h: &mut Hud, gl: &mut Gl, g: &Game, shutdown: bool) {
    let (w, hh) = (h.w, h.h);
    if g.flash > 0.01 {
        h.rect(0., 0., w, hh, RED);
        h.flush(gl, clamp(g.flash * 0.5, 0., 0.45));
    }
    if g.white_flash > 0.01 {
        h.rect(0., 0., w, hh, WHITE);
        h.flush(gl, clamp(g.white_flash * 0.8, 0., 0.7));
    }
    if shutdown {
        h.rect(0., 0., w, hh, BLACK);
        h.flush(gl, 0.3);
    }
}
/// The way back up, in a city game.
/// At home, outside your demigod (docs/specs/30-outside-at-home.md): next to nothing. The way in
/// and the way up, and trouble if there is any.
fn home_hud(h: &mut Hud, gl: &mut Gl, g: &Game, s: f32, o: &HudOpts) {
    if g.p().mending {
        h.text_c(h.w / 2., 64. * s, 2. * s, "MENDING", GREEN);
    }
    flame_line(h, g, s);
    if stompy_sim::stroll::foe_near(g) {
        let t = if o.pad {
            "FOE NEAR   PULL A TRIGGER"
        } else {
            "FOE NEAR   CLICK TO GO IN"
        };
        h.text_c(h.w / 2., h.h * 0.8, 2. * s, t, AMBER);
    }
    let key = if o.pad { "D-PAD RIGHT" } else { "V" };
    let t = format!("{}   {key}  COCKPIT", way_up(o));
    h.text(16. * s, h.h - 20. * s, 1.5 * s, &t, DIM);
    h.flush(gl, 1.);
}
/// The view shut down to `open` of itself (1 not at all) by six blades, turning as they close.
fn iris(h: &mut Hud, gl: &mut Gl, open: f32) {
    if open >= 1. {
        return;
    }
    h.flush(gl, 1.);
    let (cx, cy, far) = (h.w / 2., h.h / 2., h.w + h.h);
    let (r, turn) = (open * hypot2(cx, cy) * 1.16, (1. - open) * 1.1);
    let at = |k: usize, r: f32| {
        let a = turn + k as f32 * TAU / 6.;
        (cx + a.sin() * r, cy - a.cos() * r)
    };
    for k in 0..6 {
        let (a, b, c, d) = (at(k, r), at(k + 1, r), at(k + 1, far), at(k, far));
        let col = if k % 2 == 0 {
            BLACK
        } else {
            [0.045, 0.055, 0.045]
        };
        h.poly(&[a.0, a.1, b.0, b.1, c.0, c.1, d.0, d.1], col);
    }
    h.flush(gl, 1.);
}
fn way_up(o: &HudOpts) -> String {
    let key = if o.pad { "D-PAD UP" } else { "Q" };
    format!("{key}  {SURGEON_NAME}")
}
/// The digger's instruments: what it is, its speed, and a depth gauge down the right side with
/// where it is on it and, boring, its digging angle; a scoop chain's count while it lasts.
fn dig_hud(h: &mut Hud, gl: &mut Gl, g: &Game, d: &stompy_sim::digger::Digger, o: &HudOpts) {
    use stompy_sim::digger::{depth_at, Phase, PITCH_MAX};
    use stompy_sim::ground::DIG_DEPTH;
    let s = (o.scale * h.h / 800.).max(0.5);
    h.text(16. * s, 14. * s, 2. * s, DIGGER_NAME, DIM);
    let kph = format!("{} KPH", (d.vel.len() * 3.6).round() as i32);
    h.text(16. * s, h.h - 40. * s, 2.5 * s, &kph, GREEN);
    // Spinning up: how far, a bar over the speed that fills.
    if d.rev > 0. {
        let (x, y, w) = (16. * s, h.h - 62. * s, 160. * s);
        h.text(x, y - 18. * s, 1.6 * s, "SPIN", AMBER);
        h.rect(x, y, w, 8. * s, DIM);
        h.rect(x, y, w * d.rev, 8. * s, AMBER);
    }
    // The gauge: the surface, then down to the bottom, a tick every 10 m.
    let (x, y0, tall) = (h.w - 60. * s, 120. * s, 210. * s);
    // Boring, or rolling along a tunnel: how deep it is.
    let under = d.phase == Phase::Under || d.roofed(g);
    h.text(x - 30. * s, y0 - 24. * s, 1.6 * s, "UP", DIM);
    h.rect(
        x - 14. * s,
        y0 - 2. * s,
        28. * s,
        3. * s,
        if under { DIM } else { GREEN },
    );
    h.rect(x - 1. * s, y0, 2. * s, tall, DIM);
    for k in 1..=(DIG_DEPTH / 10.) as i32 {
        let y = y0 + k as f32 * 10. / DIG_DEPTH * tall;
        h.rect(x - 6. * s, y, 12. * s, 2. * s, DIM);
    }
    if under {
        let depth = clamp(depth_at(g, d.pos), 0., DIG_DEPTH);
        let y = y0 + depth / DIG_DEPTH * tall;
        h.rect(x - 14. * s, y, 28. * s, 2. * s, AMBER);
        let m = format!("{} M", depth.round() as i32);
        h.text(x - 90. * s, y - 6. * s, 2. * s, &m, AMBER);
        // Boring, its digging angle: a line the way it's going, up or down.
        if d.phase == Phase::Under {
            let (l, a) = (22. * s, d.pitch);
            let (cx, cy) = (x + 22. * s, y + 1. * s);
            h.line(
                cx - a.cos() * l * 0.3,
                cy + a.sin() * l * 0.3,
                cx + a.cos() * l,
                cy - a.sin() * l,
                2.5 * s,
                AMBER,
            );
            let deg = (d.pitch.to_degrees()).round() as i32;
            let full = (PITCH_MAX.to_degrees()).round() as i32;
            let ang = if deg == 0 {
                "LEVEL".to_string()
            } else if deg > 0 {
                format!("UP {}", deg.min(full))
            } else {
                format!("DOWN {}", (-deg).min(full))
            };
            h.text(x - 90. * s, y + 12. * s, 1.6 * s, &ang, AMBER);
        }
    }
    if d.dig {
        h.text(16. * s, 34. * s, 2. * s, "DIGGING", AMBER);
    }
    // A fork in the tunnel ahead: the way on its line takes it (an arrow, as the camera looks),
    // and how far (the words are placeholders).
    if let Some(f) = d.fork {
        let (cx, cy, r) = (h.w / 2., h.h * 0.3, 22. * s);
        arrow(h, d.cam_yaw, f.way, cx, cy, r, s, GREEN);
        let t = format!("FORK {} M", f.dist.round() as i32);
        h.text_c(cx, cy + r + 10. * s, 1.8 * s, &t, GREEN);
    }
    // Ore sensed in the ground near it: which way (an arrow, as the camera looks), how far, and
    // whether it's above or below.
    if let Some(at) = d.ore_near {
        let to = at - d.pos;
        let (cx, cy, r) = (h.w / 2., 96. * s, 26. * s);
        arrow(h, d.cam_yaw, to, cx, cy, r, s, AMBER);
        let v = if to.y < -3. {
            "  BELOW"
        } else if to.y > 3. {
            "  ABOVE"
        } else {
            ""
        };
        let t = format!("ORE {} M{}", to.len().round() as i32, v);
        h.text_c(cx, cy + r + 10. * s, 1.8 * s, &t, AMBER);
    }
    // Your camp, or in a city game your nearest city's: the ore brought home and how many tiny
    // robots it has (docs/specs/07-crowd.md; the words are placeholders).
    let mine = g.p().team;
    let camp = (0..g.crowd.camps.len())
        .filter(|&c| g.crowd.camps[c].team == mine)
        .min_by(|&a, &b| {
            let off = |c: usize| (g.crowd.camps[c].pos - d.pos).len();
            off(a).total_cmp(&off(b))
        });
    if let Some(c) = camp {
        let here = g
            .crowd
            .bots
            .iter()
            .filter(|b| b.camp == c && b.job != stompy_sim::crowd::Job::Flat)
            .count();
        let t = match g.crowd.camps[c].furnace {
            Some(f) => format!(
                "{METAL_NAME} {}   ROBOTS {here}",
                g.cities[f].furnace.metal.floor() as i32
            ),
            None => format!("ORE {}   ROBOTS {here}", g.crowd.camps[c].ore),
        };
        h.text(16. * s, 54. * s, 2. * s, &t, GREEN);
    }
    if g.city_game() {
        h.text(16. * s, 34. * s, 1.5 * s, &way_up(o), DIM);
    }
    if d.swing > 0. && d.chain > 1 {
        let c = format!("X{}", d.chain);
        h.text_c(
            h.w / 2.,
            h.h * 0.7,
            (2. + d.chain as f32 * 0.5) * s,
            &c,
            AMBER,
        );
    }
    let keys = if o.pad {
        "LEFT STICK MOVE   X CURL   LT GYRO   RT DIG   RIGHT STICK ANGLE   A HOP   B DIVE   R4 SCOOP"
    } else {
        "WASD MOVE   R CURL   F GYRO   LEFT CLICK DIG   MOUSE ANGLE   SPACE HOP   C DIVE   E SCOOP"
    };
    h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, keys, DIM);
    readout(h, g, o, s);
    h.flush(gl, 1.);
}
/// Up at a surgeon (docs/specs/13-furnace-and-surgeon.md, 16-city-menus.md): the city's menus on
/// the left (`cityhud.rs`); the demigod you'd step into, named over it; what's in hand, at the
/// top; the controls.
fn surgeon_hud(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, o: &HudOpts) {
    use stompy_sim::{city, print};
    let s = (o.scale * h.h / 800.).max(0.5);
    let city = &g.cities[c];
    crate::cityhud::draw(h, gl, g, vp, c, o.city, o.pad, s);
    let wheel = city.surgeon.wheel;
    if wheel {
        let keys = if o.pad {
            "LEFT STICK POINT   LET GO OF Y TO TAKE IT"
        } else {
            "MOUSE OR ARROWS POINT   LET GO OF E TO TAKE IT"
        };
        if city.works.is_some() {
            crate::cityhud::keys_line(h, gl, keys, s);
        } else {
            h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, keys, DIM);
        }
        readout(h, g, o, s);
        h.flush(gl, 1.);
        return;
    }
    if city.works.is_some() {
        // What's broken and raiders, out of view: an arrow at the edge.
        let from = city.surgeon.cursor;
        // (one a way it lies, the nearest, or they'd be on top of each other)
        let mut ways: Vec<f32> = vec![];
        for (at, name) in crate::cityhud::broken_out(g, c) {
            let way = (at.x - from.x).atan2(at.z - from.z);
            if ways.iter().any(|w| (w - way).cos() > 0.8) {
                continue;
            }
            ways.push(way);
            mark(h, vp, from, at, &name, None, AMBER, s, true);
        }
        let w = city.works.as_ref();
        for r in w.into_iter().flat_map(|w| &w.raiders) {
            let at = g.mechs[r.id].pos();
            mark(h, vp, from, at, "RAIDER", Some(RED), RED, s * 1.2, true);
        }
        let keys = crate::cityhud::works_keys(g, c, o.pad);
        crate::cityhud::keys_line(h, gl, &keys, s);
    }
    if city.surgeon.build {
        if city.works.is_some() {
            readout(h, g, o, s);
            h.flush(gl, 1.);
            return;
        }
        let kind = city.surgeon.choice;
        let what = match print::plan(g, c, kind, city.surgeon.cursor) {
            Some(print::Plan::Storey { .. }) => STOREY_NAME.to_string(),
            Some(print::Plan::New { kind, .. } | print::Plan::Spot { kind, .. }) => {
                building_name(kind).to_string()
            }
            None => format!("NO ROOM FOR A {}", building_name(kind)),
        };
        let cost = crate::cityhud::cost_of(kind);
        let t = format!("{}  {} {}", what, cost as i32, METAL_NAME);
        h.text_c(h.w * 0.62, 24. * s, 2.4 * s, &t, AMBER);
        let keys = if o.pad {
            "LEFT STICK MOVE   A PLACE   B DROP   HOLD Y WHEEL   HOLD X CITY"
        } else {
            "WASD MOVE   SPACE PLACE   TAB DROP   HOLD E WHEEL   HOLD R CITY"
        };
        h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, keys, DIM);
        readout(h, g, o, s);
        h.flush(gl, 1.);
        return;
    }
    let step_in = if o.pad {
        "D-PAD UP  STEP IN"
    } else {
        "Q  STEP IN"
    };
    let pick = city::nearest_body(g);
    let named = match pick {
        Some(city::Body::Mech(id)) => {
            let m = &g.mechs[id];
            let whole: f32 = m.hp.iter().sum::<f32>() / m.max.iter().sum::<f32>().max(1.);
            let name = chassis_name(m.key());
            let t = format!("{name}  {}%", (whole * 100.).round() as i32);
            Some((v3(m.x, m.y + 11. * m.ch.scale, m.z), t))
        }
        Some(city::Body::Digger) => g
            .digger
            .as_ref()
            .map(|d| (d.pos + v3(0., 5., 0.), DIGGER_NAME.to_string())),
        None => None,
    };
    if let Some((top, t)) = named {
        // (clear of the line along the top)
        let seen = project(vp, top, h.w, h.h).filter(|p| p.1 > 82. * s);
        if let Some((x, y)) = seen {
            h.text_c(x, y - 26. * s, 2. * s, &t, GREEN);
            h.text_c(x, y - 8. * s, 1.6 * s, step_in, DIM);
        }
    }
    if let Some(d) = g
        .digger
        .as_ref()
        .filter(|_| pick != Some(city::Body::Digger) && city.works.is_none())
    {
        let from = city.surgeon.cursor;
        mark(h, vp, from, d.pos, DIGGER_NAME, Some(DIM), AMBER, s, false);
    }
    for (k, r) in g.cities.iter().enumerate().filter(|(_, r)| r.flame.alarm) {
        if k == c {
            h.text_c(h.w / 2., 84. * s, 2.4 * s, "RAIDERS HERE", RED);
        } else {
            let t = format!("RAIDERS AT {}", city_name(r.kind));
            h.text_c(h.w / 2., 84. * s, 2.4 * s, &t, RED);
            mark(
                h,
                vp,
                city.surgeon.cursor,
                r.pos,
                "RAIDERS",
                Some(RED),
                RED,
                s * 1.3,
                false,
            );
        }
    }
    if city.works.is_none() {
        let keys = if o.pad {
            "LEFT STICK MOVE   HOLD Y WHEEL   HOLD X CITY   RIGHT STICK LOOK   B NEXT CITY"
        } else {
            "WASD MOVE   HOLD E WHEEL   HOLD R CITY   ARROWS LOOK   TAB NEXT CITY"
        };
        h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, keys, DIM);
    }
    readout(h, g, o, s);
    h.flush(gl, 1.);
}
/// Where something is, up at a surgeon (the digger, a city with raiders at it): its name over it, or, out of the view, at the edge of it
/// the way it lies, with how far it is from the cursor.
#[allow(clippy::too_many_arguments)]
fn mark(
    h: &mut Hud,
    vp: &M4,
    from: V3,
    at: V3,
    name: &str,
    seen_c: Option<Col>,
    off_c: Col,
    s: f32,
    plate: bool,
) {
    // (on a dark plate, over bright ground)
    let text = |h: &mut Hud, x: f32, y: f32, t: &str, col: Col| {
        if plate {
            let w = Hud::text_w(1.6 * s, t) + 14. * s;
            h.rect(x - w / 2., y - 4. * s, w, 19. * s, [0.02, 0.05, 0.04]);
        }
        h.text_c(x, y, 1.6 * s, t, col);
    };
    let far = hypot2(at.x - from.x, at.z - from.z).round() as i32;
    let t = format!("{name}  {far} M");
    // (clear of the edges, the menus along the bottom and the readouts along the top)
    let (mx, top, foot) = (90. * s, 70. * s, 70. * s);
    let seen = project(vp, at + v3(0., 5., 0.), h.w, h.h);
    if let Some((x, y)) = seen.filter(|&(x, y)| x > mx && x < h.w - mx && y > top && y < h.h - foot)
    {
        // (none: what's in view speaks for itself)
        if let Some(col) = seen_c {
            text(h, x, y - 14. * s, &t, col);
        }
        return;
    }
    // The way it lies on the screen from the cursor: worked out near the cursor, where it's in front
    // of the camera whatever is behind it.
    let to = v3(at.x - from.x, 0., at.z - from.z);
    let to = to * (1. / to.len().max(1e-3));
    let (Some(a), Some(b)) = (
        project(vp, from, h.w, h.h),
        project(vp, from + to * 2., h.w, h.h),
    ) else {
        return;
    };
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l = hypot2(dx, dy).max(1e-3);
    let (dx, dy) = (dx / l, dy / l);
    // Out from the middle of the view to the edge.
    let (cx, cy) = (h.w / 2., h.h / 2.);
    let k = ((cx - mx) / dx.abs().max(1e-3)).min((cy - top.max(foot)) / dy.abs().max(1e-3));
    let (x, y) = (cx + dx * k, cy + dy * k);
    let r = 14. * s;
    let tip = (x + dx * r, y + dy * r);
    for side in [-1f32, 1.] {
        let (bx, by) = (-dx * 0.8 - dy * side * 0.6, -dy * 0.8 + dx * side * 0.6);
        h.line(tip.0, tip.1, tip.0 + bx * r, tip.1 + by * r, 3. * s, off_c);
    }
    text(h, x, y - 34. * s, &t, off_c);
}
/// Raids and embers, in your demigod (docs/specs/21-raids.md): raiders at a city of yours, else
/// what there is to say about the furnace you stand by, or the ember you carry.
fn flame_line(h: &mut Hud, g: &Game, s: f32) {
    use stompy_sim::raid;
    let (p, id) = (g.p(), g.player);
    let raided = g.cities.iter().find(|c| c.flame.alarm);
    if let Some(c) = raided.filter(|_| (g.time * 2.).fract() < 0.7) {
        let far = hypot2(c.pos.x - p.x, c.pos.z - p.z).round() as i32;
        let t = format!("RAIDERS AT {}  {far} M", city_name(c.kind));
        h.text_c(h.w / 2., 104. * s, 2. * s, &t, RED);
    }
    let by = g.cities.iter().find(|c| c.flame.raider == Some(id));
    let (t, col) = match by {
        Some(c) if c.flame.held => ("DEFENDERS NEAR", RED),
        Some(c) if !c.flame.out() => ("STAMPING IT OUT", AMBER),
        Some(_) if p.ember => ("LIGHTING IT", AMBER),
        Some(_) => ("COLD   NO EMBER", DIM),
        None if p.ember => ("EMBER ABOARD", AMBER),
        None if raid::ember_here(g, id).is_some() => ("STAND STILL FOR AN EMBER", DIM),
        None => return,
    };
    h.text_c(h.w / 2., 84. * s, 2. * s, t, col);
}
/// Watching a battle: no cockpit, only the two sides, the clock, the controls and the readout.
fn watch_hud(h: &mut Hud, gl: &mut Gl, g: &Game, o: &HudOpts) {
    let s = (o.scale * h.h / 800.).max(0.5);
    h.text(16. * s, 14. * s, 2. * s, "WATCH", DIM);
    let sides = format!("YOURS {}   THEIRS {}", g.allies_left(), g.enemies_left());
    h.text(16. * s, 32. * s, 2. * s, &sides, GREEN);
    let clock = format!("{}:{:02}", g.time as i32 / 60, g.time as i32 % 60);
    h.text(16. * s, 50. * s, 2. * s, &clock, DIM);
    let keys = if o.pad {
        "LEFT STICK FLY   RIGHT STICK LOOK   A UP   B DOWN   RT FAST   X TO THE FIGHT"
    } else {
        "WASD FLY   MOUSE LOOK   SPACE UP   C DOWN   LEFT CLICK FAST   R TO THE FIGHT"
    };
    h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, keys, DIM);
    readout(h, g, o, s);
    h.flush(gl, 1.);
}

/// An arrow at (`cx`, `cy`), `r` long, pointing the way `to` lies as the camera looks (yaw `c`):
/// up the screen for ahead.
#[allow(clippy::too_many_arguments)]
fn arrow(h: &mut Hud, c: f32, to: V3, cx: f32, cy: f32, r: f32, s: f32, col: [f32; 3]) {
    let (f, l) = (
        to.x * c.sin() + to.z * c.cos(),
        to.x * c.cos() - to.z * c.sin(),
    );
    let n = hypot2(f, l).max(1e-3);
    let (ux, uy) = (-l / n, -f / n);
    let tip = (cx + ux * r, cy + uy * r);
    h.line(
        cx - ux * r * 0.4,
        cy - uy * r * 0.4,
        tip.0,
        tip.1,
        3. * s,
        col,
    );
    for side in [-1f32, 1.] {
        let (bx, by) = (-ux * 0.7 - uy * side * 0.5, -uy * 0.7 + ux * side * 0.5);
        h.line(
            tip.0,
            tip.1,
            tip.0 + bx * r * 0.45,
            tip.1 + by * r * 0.45,
            3. * s,
            col,
        );
    }
}
