//! Up at a surgeon, the city's menus (docs/specs/16-city-menus.md): the city sits on the right
//! third of the view (`godcam.rs`), and the left two thirds hold the wheel (Y held), the city
//! small (always) and the city all of it (X held); over the buildings, what each is doing, the
//! stuck ones always.
use crate::gl::Gl;
use crate::hud::*;
use stompy_sim::data::names::*;
use stompy_sim::math::*;
use stompy_sim::print::{self, Kind};
use stompy_sim::report::{self, Doing, Row};
use stompy_sim::wheel::{self, Slice};
use stompy_sim::works::{self, Tool};
use stompy_sim::{city, factory, Game};

/// The plates' dark, drawn dithered so the ground shows through a little.
const PLATE: Col = [0.02, 0.07, 0.04];
const PLATE_DITHER: f32 = 0.6;
/// Headings and hints: quieter than the green, but readable on a plate (DIM isn't).
const HEAD: Col = [0.3, 0.75, 0.3];

/// What a row's building is called, and what it's doing, in a word or two.
fn row_text(g: &Game, c: usize, r: &Row) -> (String, String, Col) {
    let name = match (r.kind, r.doing) {
        (Kind::Temple, Doing::Demigod(_)) => chassis_name(g.cities[c].kind).to_string(),
        (k, _) => building_name(k).to_string(),
    };
    let (what, col) = match r.doing {
        Doing::Printing(_) => ("PRINTING".to_string(), GREEN),
        Doing::Mending(_) => ("MENDING".to_string(), GREEN),
        Doing::Queued => ("WAITING".to_string(), HEAD),
        Doing::Robot(_) => ("A ROBOT".to_string(), GREEN),
        Doing::Demigod(_) => ("AT THE TEMPLE".to_string(), GREEN),
        Doing::NeedsMetal => (format!("NEEDS {METAL_NAME}"), RED),
    };
    (name, what, col)
}
fn progress(d: Doing) -> Option<f32> {
    match d {
        Doing::Printing(k) | Doing::Mending(k) | Doing::Robot(k) | Doing::Demigod(k) => {
            Some(clamp(k, 0., 1.))
        }
        _ => None,
    }
}
fn bar(h: &mut Hud, x: f32, y: f32, w: f32, ht: f32, k: f32, s: f32) {
    let t = 1.5 * s;
    h.line(x, y, x + w, y, t, GREEN);
    h.line(x, y + ht, x + w, y + ht, t, GREEN);
    h.line(x, y, x, y + ht, t, GREEN);
    h.line(x + w, y, x + w, y + ht, t, GREEN);
    let fill = (w - 6. * s) * k;
    if fill > 0. {
        h.rect(x + 3. * s, y + 3. * s, fill, ht - 6. * s, GREEN);
    }
}

/// The city's menus, drawn into `h` (the caller flushes).
pub fn draw(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, full: bool, pad: bool, s: f32) {
    if g.cities[c].works.is_some() {
        factory_ui(h, gl, g, vp, c, s);
        return;
    }
    let rows = report::rows(g, c);
    plates(h, gl, g, vp, c, &rows, full, s);
    // The wheel over the city, small; X held, the city all of it.
    if full && !g.cities[c].surgeon.wheel {
        all_of_it(h, gl, g, c, &rows, s);
    } else {
        small(h, gl, g, c, &rows, pad, s);
    }
    if g.cities[c].surgeon.wheel {
        wheel_ui(h, gl, g, vp, c, s);
    }
}

/// Over each building in view, what it's doing: the stuck always, the rest with X held.
fn plates(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, rows: &[Row], full: bool, s: f32) {
    let city = &g.cities[c];
    let mut at = vec![];
    for r in rows.iter().filter(|r| full || r.doing.stuck()) {
        let bd = &city.buildings[r.b];
        let top = bd.pos + v3(0., bd.height().max(3.) + 3., 0.);
        if let Some((x, y)) = project(vp, top, h.w, h.h) {
            if x > 0. && x < h.w && y > 0. && y < h.h {
                at.push((x, y, *r));
            }
        }
    }
    let w_of = |r: &Row| {
        let (_, what, _) = row_text(g, c, r);
        (Hud::text_w(2. * s, &what) + 20. * s).max(130. * s)
    };
    h.flush(gl, 1.);
    for (x, y, r) in &at {
        let w = w_of(r);
        let ht = if progress(r.doing).is_some() {
            40.
        } else {
            26.
        } * s;
        h.rect(x - w / 2., y - ht, w, ht, PLATE);
    }
    h.flush(gl, PLATE_DITHER);
    for (x, y, r) in &at {
        let w = w_of(r);
        let (_, what, col) = row_text(g, c, r);
        let ht = if progress(r.doing).is_some() {
            40.
        } else {
            26.
        } * s;
        h.text_c(*x, y - ht + 6. * s, 2. * s, &what, col);
        if let Some(k) = progress(r.doing) {
            bar(
                h,
                x - w / 2. + 8. * s,
                y - 16. * s,
                w - 16. * s,
                11. * s,
                k,
                s,
            );
        }
    }
}

/// The city, small: always there, top left.
fn small(h: &mut Hud, gl: &mut Gl, g: &Game, c: usize, rows: &[Row], pad: bool, s: f32) {
    let city = &g.cities[c];
    let (x, y, w) = (16. * s, 14. * s, 360. * s);
    let shown = rows.len().min(3);
    let jobs = report::jobs(g, c);
    let ht = (96.
        + 26. * shown as f32
        + if rows.len() > 3 { 22. } else { 0. }
        + if jobs.idle > 0 { 24. } else { 0. }
        + 24.)
        * s;
    h.flush(gl, 1.);
    h.rect(x - 8. * s, y - 6. * s, w, ht, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.text(x, y, 3. * s, &city_name(city.kind), GREEN);
    let metal = format!("{} {}", METAL_NAME, city.furnace.metal.floor() as i32);
    h.text(x, y + 32. * s, 2. * s, &metal, AMBER);
    let robots = format!(
        "ROBOTS {} OF {}",
        factory::people(g, c),
        factory::room(g, c)
    );
    h.text(
        x + Hud::text_w(2. * s, &metal) + 24. * s,
        y + 32. * s,
        2. * s,
        &robots,
        GREEN,
    );
    let mut yy = y + 64. * s;
    for r in rows.iter().take(3) {
        let (name, what, col) = row_text(g, c, r);
        h.text(
            x,
            yy,
            2. * s,
            &name,
            if r.doing.stuck() { RED } else { GREEN },
        );
        match progress(r.doing) {
            Some(k) => bar(h, x + 180. * s, yy - 2. * s, 150. * s, 14. * s, k, s),
            None => h.text(x + 180. * s, yy, 2. * s, &what, col),
        }
        yy += 26. * s;
    }
    if rows.len() > 3 {
        h.text(x, yy, 2. * s, &format!("AND {} MORE", rows.len() - 3), HEAD);
        yy += 22. * s;
    }
    if jobs.idle > 0 {
        h.text(x, yy, 2. * s, &format!("IDLE {}", jobs.idle), AMBER);
        yy += 24. * s;
    }
    let more = if pad { "HOLD X  MORE" } else { "HOLD R  MORE" };
    h.text(x, yy + 4. * s, 1.6 * s, more, HEAD);
}

/// The city, all of it: X held, over the left two thirds.
fn all_of_it(h: &mut Hud, gl: &mut Gl, g: &Game, c: usize, rows: &[Row], s: f32) {
    let city = &g.cities[c];
    let (x, y, w) = (24. * s, 20. * s, 560. * s);
    let shown = rows.len().min(9);
    let ht = (330. + 28. * shown as f32) * s;
    h.flush(gl, 1.);
    h.rect(x - 14. * s, y - 10. * s, w, ht, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.text(x, y, 3. * s, &city_name(city.kind), GREEN);
    let robots = format!(
        "ROBOTS {} OF {}",
        factory::people(g, c),
        factory::room(g, c)
    );
    h.text(x + 300. * s, y + 6. * s, 2. * s, &robots, GREEN);
    // The furnace.
    let mut yy = y + 44. * s;
    h.text(x, yy, 2. * s, FURNACE_NAME, HEAD);
    yy += 22. * s;
    let metal = format!("{} {}", METAL_NAME, city.furnace.metal.floor() as i32);
    h.text(x, yy, 3. * s, &metal, AMBER);
    let rate = format!("{} A MINUTE", city.furnace.rate.round() as i32);
    h.text(x + 230. * s, yy, 2. * s, &rate, GREEN);
    let jobs = report::jobs(g, c);
    let coming = format!("ORE {} ON THE WAY", jobs.carrying);
    h.text(x + 230. * s, yy + 20. * s, 2. * s, &coming, GREEN);
    // Being made.
    yy += 56. * s;
    h.text(x, yy, 2. * s, "BEING MADE", HEAD);
    yy += 24. * s;
    if rows.is_empty() {
        h.text(x, yy, 2. * s, "NOTHING", HEAD);
        yy += 28. * s;
    }
    for r in rows.iter().take(9) {
        let (name, what, col) = row_text(g, c, r);
        h.text(
            x,
            yy,
            2. * s,
            &name,
            if r.doing.stuck() { RED } else { GREEN },
        );
        h.text(x + 180. * s, yy, 2. * s, &what, col);
        if let Some(k) = progress(r.doing) {
            bar(h, x + 360. * s, yy - 2. * s, 160. * s, 14. * s, k, s);
        }
        yy += 28. * s;
    }
    if rows.len() > 9 {
        h.text(x, yy, 2. * s, &format!("AND {} MORE", rows.len() - 9), HEAD);
        yy += 28. * s;
    }
    // The robots.
    yy += 14. * s;
    h.text(x, yy, 2. * s, "THE ROBOTS", HEAD);
    yy += 24. * s;
    for (name, n, col) in [
        ("DIGGING", jobs.digging, GREEN),
        ("CARRYING ORE", jobs.carrying, GREEN),
        ("AT THE FURNACE", jobs.tipping, GREEN),
        ("IDLE", jobs.idle, AMBER),
    ] {
        h.text(x, yy, 2. * s, name, col);
        for k in 0..n.min(16) {
            h.rect(x + 220. * s + k as f32 * 16. * s, yy, 10. * s, 12. * s, col);
        }
        if n > 16 {
            h.text(x + 480. * s, yy, 2. * s, &format!("{n}"), col);
        }
        yy += 24. * s;
    }
}

/// What placing one costs.
pub fn cost_of(k: Kind) -> f32 {
    k.cost() * k.storeys() as f32
}

/// A factory city's (docs/specs/27-the-factory-city.md): no panels. The metal and how often a
/// demigod comes, at the top; what the building under the cursor is up to, by it; the wheel.
fn factory_ui(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, s: f32) {
    let city = &g.cities[c];
    let metal = format!("{} {}", METAL_NAME, city.furnace.metal.floor() as i32);
    let who = chassis_name(city.kind);
    let often = match works::every(g, c) {
        Some(t) => format!("{who} EVERY {}:{:02}", t as i32 / 60, t as i32 % 60),
        None => format!("NO {who} YET"),
    };
    let (w0, w1) = (Hud::text_w(3. * s, &metal), Hud::text_w(3. * s, &often));
    let (gap, y) = (48. * s, 16. * s);
    let x = (h.w - w0 - gap - w1) / 2.;
    h.flush(gl, 1.);
    let m = 14. * s;
    h.rect(x - m, y - 8. * s, w0 + gap + w1 + 2. * m, 40. * s, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.text(x, y, 3. * s, &metal, AMBER);
    h.text(x + w0 + gap, y, 3. * s, &often, GREEN);
    if city.surgeon.wheel {
        wheel_ui(h, gl, g, vp, c, s);
        return;
    }
    if let Some(b) = works::under(g, c) {
        let bd = &city.buildings[b];
        let (line, bad) = doing_line(g, c, b);
        let top = bd.pos
            + v3(
                0.,
                bd.height() + if bd.kind == Kind::Temple { 3. } else { 9. },
                0.,
            );
        if let Some((x, y)) = project(vp, top, h.w, h.h) {
            let name = building_name(bd.kind);
            let w = Hud::text_w(2.4 * s, name).max(Hud::text_w(2. * s, &line)) + 24. * s;
            let x = x.clamp(w / 2. + 8. * s, h.w - w / 2. - 8. * s);
            let y = y.clamp(130. * s, h.h - 60. * s);
            h.flush(gl, 1.);
            h.rect(x - w / 2., y - 58. * s, w, 54. * s, PLATE);
            h.flush(gl, PLATE_DITHER);
            h.text_c(x, y - 50. * s, 2.4 * s, name, GREEN);
            h.text_c(
                x,
                y - 24. * s,
                2. * s,
                &line,
                if bad { AMBER } else { GREEN },
            );
        }
    }
}
/// The controls, along the bottom, on a plate so they read over bright ground.
pub fn keys_line(h: &mut Hud, gl: &mut Gl, t: &str, s: f32) {
    let w = Hud::text_w(1.6 * s, t) + 24. * s;
    h.flush(gl, 1.);
    h.rect((h.w - w) / 2., h.h - 34. * s, w, 26. * s, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, t, HEAD);
}
/// What's in hand, and whether it can go where you point, in a line at the top.
pub fn hand_line(g: &Game, c: usize) -> (String, bool) {
    let s = &g.cities[c].surgeon;
    match (s.tool, s.from) {
        (Tool::Remove, _) => ("REMOVE".into(), true),
        (Tool::Pipe, None) => (format!("{PIPE_NAME}  START IT"), true),
        (Tool::Pipe, Some((_, _, from))) => match works::run_to(g, c, from, s.cursor) {
            Some(to) => {
                let m = hypot2(to.x - from.x, to.z - from.z) * works::PIPE_METAL;
                (
                    format!("{PIPE_NAME}  {} {METAL_NAME}", m.ceil() as i32),
                    true,
                )
            }
            None => ("NOT THROUGH THERE".into(), false),
        },
        (Tool::Place, _) => {
            let name = building_name(s.choice);
            match print::plan(g, c, s.choice, s.cursor) {
                Some(print::Plan::Storey { .. }) => {
                    let m = s.choice.cost() as i32;
                    (format!("{STOREY_NAME}  {m} {METAL_NAME}"), true)
                }
                Some(_) => {
                    let m = cost_of(s.choice) as i32;
                    (format!("{name}  {m} {METAL_NAME}"), true)
                }
                None => ("NO ROOM. LAY MORE PIPE.".into(), false),
            }
        }
    }
}
/// A part's name, in a line.
fn part_name(g: &Game, c: usize, p: u8) -> String {
    match p {
        works::LEG => "A LEG".into(),
        works::BODY => "A BODY".into(),
        p => {
            let hard = stompy_sim::data::chassis(g.cities[c].kind).hard;
            weapon_name(hard[(p - works::GUN) as usize].stock).into()
        }
    }
}
/// What building `b` is doing, in a line, and whether that's something to fix.
fn doing_line(g: &Game, c: usize, b: usize) -> (String, bool) {
    use works::Doing::*;
    let bd = &g.cities[c].buildings[b];
    let d = works::state_of(g, c, b);
    let line = match d {
        Building => "BEING PRINTED.".into(),
        Making(_) if bd.kind == Kind::Home => "MAKING A ROBOT.".into(),
        Making(_) => format!("MAKING {}.", part_name(g, c, bd.part.unwrap_or(0))),
        NeedsMetal => format!("NEEDS {METAL_NAME}."),
        NoPipe => format!("NO {METAL_NAME} GETS HERE."),
        NoCrew => "NOBODY TO CARRY IT.".into(),
        Fetched => "ROBOTS ON THE WAY.".into(),
        Full => "TEMPLE HAS PLENTY.".into(),
        Mining(0) => "NOBODY TO MINE.".into(),
        Mining(1) => "1 ROBOT MINING.".into(),
        Mining(n) => format!("{n} ROBOTS MINING."),
        NoOre => "NO ORE NEAR.".into(),
        Needs(p) => format!("WAITING FOR {}.", part_name(g, c, p)),
        Bolting(_) => format!("BOLTING {} TOGETHER.", chassis_name(g.cities[c].kind)),
        Resting => "FULL OF ROBOTS.".into(),
    };
    (line, d.wrong())
}

/// What a slice is called, what it does, and whether it's lit.
fn slice_text(g: &Game, c: usize, sl: Slice) -> (String, String) {
    let near = city::nearest_body(g).map(|b| match b {
        city::Body::Mech(m) => chassis_name(g.mechs[m].key()),
        city::Body::Digger => DIGGER_NAME,
    });
    match sl {
        Slice::Home => (building_name(Kind::Home).into(), "MAKES ROBOTS.".into()),
        Slice::Legs => (building_name(Kind::Legs).into(), "MAKES LEGS.".into()),
        Slice::Body => (building_name(Kind::Body).into(), "MAKES BODIES.".into()),
        Slice::Guns => (building_name(Kind::Guns).into(), "MAKES WEAPONS.".into()),
        Slice::Post => (
            building_name(Kind::Post).into(),
            "TAKES ORE NEAR IT.".into(),
        ),
        Slice::Pipe => (PIPE_NAME.into(), "CARRIES METAL.".into()),
        Slice::Remove => ("REMOVE".into(), "GIVES IT ALL BACK.".into()),
        Slice::Temple if print::temple(g, c).is_some() => (
            building_name(Kind::Temple).into(),
            "THE CITY HAS ONE.".into(),
        ),
        Slice::Temple => (building_name(Kind::Temple).into(), "MAKES DEMIGODS.".into()),
        Slice::StepIn => (
            "STEP IN".into(),
            match near {
                Some(n) => format!("INTO {n}."),
                None => "NOBODY NEAR.".into(),
            },
        ),
        Slice::Orders => ("ORDERS".into(), "NOT YET.".into()),
        Slice::Ember => ("EMBER".into(), "NOT YET.".into()),
    }
}

/// The wheel: on the left, its slices round it, the picked one amber, what it is in the middle,
/// and a dotted line from it to the cursor.
fn wheel_ui(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, s: f32) {
    let city = &g.cities[c];
    let (cx, cy) = (h.w * 0.24, h.h * 0.52);
    let (r0, r1) = (78. * s, 212. * s);
    let on = wheel::slices(g, c);
    let n = on.len();
    let step = TAU / n as f32;
    // Its plate, round.
    let disc: Vec<f32> = (0..48)
        .flat_map(|k| {
            let a = k as f32 / 48. * TAU;
            [cx + a.sin() * (r1 + 6. * s), cy - a.cos() * (r1 + 6. * s)]
        })
        .collect();
    h.flush(gl, 1.);
    h.poly(&disc, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.arc(cx, cy, r1, 0., TAU, 3. * s, GREEN);
    h.arc(cx, cy, r0, 0., TAU, 3. * s, GREEN);
    let pick = city.surgeon.slice.min(n - 1);
    for (k, &sl) in on.iter().enumerate() {
        let a = k as f32 * step;
        let edge = a - step / 2.;
        h.line(
            cx + edge.sin() * r0,
            cy - edge.cos() * r0,
            cx + edge.sin() * r1,
            cy - edge.cos() * r1,
            3. * s,
            GREEN,
        );
        let live = sl.live(g, c);
        let col = if k == pick {
            AMBER
        } else if live {
            GREEN
        } else {
            DIM
        };
        if k == pick {
            h.arc(
                cx,
                cy,
                r1 - 7. * s,
                edge + 0.03,
                edge + step - 0.03,
                9. * s,
                AMBER,
            );
        }
        let r = (r0 + r1) / 2.;
        let (lx, ly) = (cx + a.sin() * r, cy - a.cos() * r);
        let (name, _) = slice_text(g, c, sl);
        let cost = sl.kind().map(cost_of);
        let two = name.split_once(' ').filter(|_| n > 5);
        match cost.filter(|_| live) {
            Some(m) if two.is_some() => {
                // (seven of them are narrow: a word a line)
                let (a, b) = two.unwrap_or_default();
                h.text_c(lx, ly - 22. * s, 2. * s, a, col);
                h.text_c(lx, ly - 2. * s, 2. * s, b, col);
                h.text_c(lx, ly + 20. * s, 1.8 * s, &format!("{}", m as i32), col);
            }
            Some(m) => {
                h.text_c(lx, ly - 14. * s, 2. * s, &name, col);
                h.text_c(
                    lx,
                    ly + 6. * s,
                    2. * s,
                    &format!("{} {}", m as i32, METAL_NAME),
                    col,
                );
            }
            None => h.text_c(lx, ly - 6. * s, 2. * s, &name, col),
        }
    }
    // The middle: what the picked one is.
    let sl = on[pick];
    let (name, line) = slice_text(g, c, sl);
    let live = sl.live(g, c);
    h.text_c(
        cx,
        cy - 30. * s,
        if n > 5 { 1.9 * s } else { 3. * s },
        &name,
        if live { AMBER } else { DIM },
    );
    h.text_c(cx, cy, if n > 5 { 1.2 * s } else { 1.6 * s }, &line, GREEN);
    if let Some(k) = sl.kind().filter(|_| live) {
        let cost = cost_of(k);
        let have = city.furnace.metal.floor() as i32;
        let (t, col) = if city.furnace.metal >= cost {
            (format!("HAVE {have}"), GREEN)
        } else {
            (format!("HAVE {have}"), AMBER)
        };
        h.text_c(cx, cy + 20. * s, 1.6 * s, &t, col);
    }
    // The pointer.
    let a = pick as f32 * step;
    h.line(
        cx + a.sin() * (r0 - 4. * s),
        cy - a.cos() * (r0 - 4. * s),
        cx + a.sin() * (r0 - 20. * s),
        cy - a.cos() * (r0 - 20. * s),
        4. * s,
        AMBER,
    );
    // A dotted line from the picked slice's edge to the cursor, for what it would place.
    if sl.kind().is_some() && live && city.works.is_none() {
        if let Some((gx, gy)) = project(vp, city.surgeon.cursor + v3(0., 2., 0.), h.w, h.h) {
            let (sx, sy) = (cx + a.sin() * r1, cy - a.cos() * r1);
            let n = 40;
            for k in (0..n).step_by(2) {
                let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                h.line(
                    sx + (gx - sx) * t0,
                    sy + (gy - sy) * t0,
                    sx + (gx - sx) * t1,
                    sy + (gy - sy) * t1,
                    3. * s,
                    AMBER,
                );
            }
        }
    }
}
