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
use stompy_sim::track::{self, At, Job, Point};
use stompy_sim::wheel::{self, Slice};
use stompy_sim::works::{self, Tool};
use stompy_sim::{city, factory, Game};

/// The plates' dark, drawn dithered so the ground shows through a little.
pub const PLATE: Col = [0.02, 0.07, 0.04];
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

/// A factory city's (docs/specs/27-the-factory-city.md): no panels. At the top the metal, how
/// often a demigod comes and what's holding it up; a number over each job, in the surgeon's
/// order; what's in hand, or under the cursor, by it; what's broken out of view, at the edge.
fn factory_ui(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, s: f32) {
    let city = &g.cities[c];
    let who = chassis_name(city.kind);
    let often = match works::every(g, c) {
        Some(t) => format!("{who} EVERY {}:{:02}", t as i32 / 60, t as i32 % 60),
        None => format!("NO {who} YET"),
    };
    let mut top = vec![
        (
            format!("{} {}", METAL_NAME, city.furnace.metal.floor() as i32),
            AMBER,
        ),
        (often, GREEN),
    ];
    match works::short_of(g, c) {
        Ok(p) => top.push((format!("WAITING ON {}", parts_name(g, c, p)), AMBER)),
        Err(true) => top.push(("AS FAST AS IT GOES".into(), GREEN)),
        Err(false) => {}
    }
    let gap = 44. * s;
    let wide = |t: &(String, Col)| Hud::text_w(2.6 * s, &t.0);
    let w = top.iter().map(wide).sum::<f32>() + gap * (top.len() - 1) as f32;
    let (mut x, y, m) = ((h.w - w) / 2., 16. * s, 14. * s);
    h.flush(gl, 1.);
    h.rect(x - m, y - 8. * s, w + 2. * m, 36. * s, PLATE);
    h.flush(gl, PLATE_DITHER);
    for t in &top {
        h.text(x, y, 2.6 * s, &t.0, t.1);
        x += wide(t) + gap;
    }
    if city.surgeon.wheel {
        wheel_ui(h, gl, g, vp, c, s);
        return;
    }
    job_numbers(h, gl, g, vp, c, s);
    crate::striphud::draw(h, gl, g, c, s);
    let foot = h.h - crate::striphud::tall(g, c, s);
    if city.surgeon.build {
        // What's in hand, under the cursor.
        let (t, col) = hand_line(g, c);
        let at = city.surgeon.cursor + v3(0., 1., 0.);
        if let Some((x, y)) = project(vp, at, h.w, h.h) {
            card(h, gl, x, (y + 96. * s).min(foot), &[(t, 2.4, col)], s);
        }
        return;
    }
    if city.surgeon.strip.is_some() {
        return; // (the strip says it, by the job's tile)
    }
    if let Some((p, at)) = city::on(g, c) {
        let (name, line, bad) = point_lines(g, c, p);
        let up = match p {
            Point::Building(b) => {
                let bd = &city.buildings[b];
                bd.height() + if bd.kind == Kind::Temple { 3. } else { 9. }
            }
            Point::Surgeon => 24.,
            Point::Wreck(_) => 8.,
            _ => 5.,
        };
        if let Some((x, y)) = project(vp, at + v3(0., up, 0.), h.w, h.h) {
            let all = [
                (name, 2.4, GREEN),
                (line, 2., if bad { AMBER } else { GREEN }),
            ];
            card(h, gl, x, y.min(foot), &all, s);
        }
    }
}
/// Lines on a small plate, its foot at (`x`, `y`), kept on the screen.
pub fn card(h: &mut Hud, gl: &mut Gl, x: f32, y: f32, lines: &[(String, f32, Col)], s: f32) {
    let wide = lines.iter().map(|l| Hud::text_w(l.1 * s, &l.0));
    let w = wide.fold(0., f32::max) + 24. * s;
    let tall = lines.iter().map(|l| l.1 * 11. * s).sum::<f32>() + 8. * s;
    let x = x.clamp(w / 2. + 8. * s, h.w - w / 2. - 8. * s);
    let y = y.clamp(76. * s + tall, h.h - 44. * s);
    h.flush(gl, 1.);
    h.rect(x - w / 2., y - tall, w, tall, PLATE);
    h.flush(gl, PLATE_DITHER);
    let mut ly = y - tall + 8. * s;
    for (t, k, col) in lines {
        h.text_c(x, ly, k * s, t, *col);
        ly += k * 11. * s;
    }
}
/// A number over each of the surgeon's jobs, the first the brightest; one it can't get to, struck
/// out in red.
fn job_numbers(h: &mut Hud, gl: &mut Gl, g: &Game, vp: &M4, c: usize, s: f32) {
    let city = &g.cities[c];
    let Some(w) = &city.works else { return };
    let mut put: Vec<(f32, f32)> = vec![];
    let foot = h.h - crate::striphud::tall(g, c, s);
    // What's broken and nobody's told it to mend: a mark on it.
    for (at, _) in broken_out(g, c) {
        let Some((x, y)) = project(vp, at + v3(0., 4., 0.), h.w, h.h) else {
            continue;
        };
        if y < 60. * s || y > foot {
            continue;
        }
        put.push((x, y));
        disc(h, gl, x, y, 13. * s, RED, s);
        h.rect(x - 1.8 * s, y - 7.5 * s, 3.6 * s, 9. * s, RED);
        h.rect(x - 1.8 * s, y + 4. * s, 3.6 * s, 3.6 * s, RED);
    }
    for (i, &j) in w.queue.iter().enumerate().take(20) {
        let up = match j {
            Job::Build(b) => city.buildings[b].height() + 3.,
            _ => 3.,
        };
        let at = track::job_at(g, c, j) + v3(0., up, 0.);
        let Some((x, y)) = project(vp, at, h.w, h.h) else {
            continue;
        };
        if x < 0. || x > h.w || y < 60. * s || y > foot {
            continue;
        }
        // (one that would hide another goes over it)
        let mut y = y;
        while put
            .iter()
            .any(|p| (p.0 - x).abs() < 28. * s && (p.1 - y).abs() < 28. * s)
        {
            y -= 30. * s;
        }
        put.push((x, y));
        let stuck = track::stuck(g, c, j);
        let (r, k) = if i == 0 {
            (17. * s, 2.6)
        } else {
            (13. * s, 2.)
        };
        let col = if stuck {
            RED
        } else if i == 0 {
            AMBER
        } else {
            GREEN
        };
        disc(h, gl, x, y, r, col, s);
        h.text_c(x, y - 3.5 * k * s, k * s, &format!("{}", i + 1), col);
        if stuck {
            h.text_c(x, y + r + 4. * s, 1.6 * s, "NO TRACK", RED);
        }
    }
}
/// A dark disc with a ring of `col` round it.
fn disc(h: &mut Hud, gl: &mut Gl, x: f32, y: f32, r: f32, col: Col, s: f32) {
    let round: Vec<f32> = (0..16)
        .flat_map(|q| {
            let a = q as f32 / 16. * TAU;
            [x + a.sin() * r, y + a.cos() * r]
        })
        .collect();
    h.flush(gl, 1.);
    h.poly(&round, [0.01, 0.05, 0.03]);
    h.arc(x, y, r, 0., TAU, 2.5 * s, col);
}
/// What job `j` is about, in a word or two.
fn job_name(g: &Game, c: usize, j: Job) -> String {
    match j {
        Job::Build(b) => building_name(g.cities[c].buildings[b].kind).into(),
        Job::Pipe(_) | Job::MendPipe(_) => PIPE_NAME.into(),
        Job::Track(_) | Job::MendTrack(_) => TRACK_NAME.into(),
        Job::Cut(id) => match g.wrecks.iter().find(|w| w.id == id) {
            Some(w) => chassis_name(w.ch).into(),
            None => String::new(),
        },
    }
}
/// What the surgeon is up to, in a line, and whether that's something to fix.
fn surgeon_line(g: &Game, c: usize) -> (String, bool) {
    match track::doing(g, c) {
        At::Rolling => ("ROLLING.".into(), false),
        At::Working(j) => {
            let what = match j {
                Job::Build(b) if g.cities[c].buildings[b].waiting() => "PRINTING",
                Job::Pipe(_) | Job::Track(_) => "LAYING",
                Job::Cut(_) => "CUTTING UP",
                _ => "MENDING",
            };
            (format!("{what} {}.", job_name(g, c, j)), false)
        }
        At::Dry(_) => (format!("WAITING FOR {METAL_NAME}."), true),
        At::Staying => ("STAYING HERE.".into(), false),
        At::Idle => ("NOTHING TO DO.".into(), true),
        At::Out(t) => (format!("KNOCKED OUT. UP IN {}.", t.ceil() as i32), true),
    }
}
/// What the cursor is on, in two lines, and whether the second is something to fix.
pub fn point_lines(g: &Game, c: usize, p: Point) -> (String, String, bool) {
    let Some(w) = &g.cities[c].works else {
        return Default::default();
    };
    let job = track::job_on(g, c, p);
    let line = job.and_then(|j| w.queue.iter().position(|q| *q == j));
    let next = |n: usize| match n {
        0 => "NEXT.".to_string(),
        n => format!("NUMBER {}.", n + 1),
    };
    let on = |j| g.cities[c].surgeon.arms.iter().any(|a| a.on == Some(j));
    match p {
        Point::Surgeon => {
            let (l, bad) = surgeon_line(g, c);
            (SURGEON_NAME.into(), l, bad)
        }
        Point::Stay => (STAY_NAME.into(), "MENDS WHAT BREAKS NEAR IT.".into(), false),
        Point::Building(b) => {
            let name = building_name(g.cities[c].buildings[b].kind).into();
            match (job, line) {
                (Some(j), _) if on(j) => {
                    let new = g.cities[c].buildings[b].waiting();
                    let l = if new {
                        "BEING PRINTED."
                    } else {
                        "BEING MENDED."
                    };
                    (name, l.into(), false)
                }
                (_, Some(n)) => (name, next(n), false),
                (Some(_), None) => {
                    let bd = &g.cities[c].buildings[b];
                    let gone = bd.lost > 0 || bd.storeys == 0 || bd.waiting();
                    (name, if gone { "BROKEN." } else { "DENTED." }.into(), gone)
                }
                _ => {
                    let (l, bad) = doing_line(g, c, b);
                    (name, l, bad)
                }
            }
        }
        Point::Pipe(_) | Point::Track(_) | Point::Wreck(_) => {
            let name = match (p, job) {
                (_, Some(j)) => job_name(g, c, j),
                (Point::Pipe(_), _) => PIPE_NAME.into(),
                _ => TRACK_NAME.into(),
            };
            match (job, line) {
                (Some(j), _) if on(j) => {
                    let l = match j {
                        Job::Cut(_) => "BEING CUT UP.",
                        Job::Pipe(_) | Job::Track(_) => "BEING LAID.",
                        _ => "BEING MENDED.",
                    };
                    (name, l.into(), false)
                }
                (_, Some(n)) => (name, next(n), false),
                (Some(Job::Cut(_)), None) => (name, format!("DOWN. FULL OF {METAL_NAME}."), false),
                (Some(_), None) => (name, "BROKEN.".into(), true),
                _ => (name, "ALL GOOD.".into(), false),
            }
        }
    }
}
/// What A, B and the bumpers do now, for the line of controls: only what they can.
pub fn works_keys(g: &Game, c: usize, pad: bool) -> String {
    let s = &g.cities[c].surgeon;
    let (a, b) = if pad { ("A", "B") } else { ("SPACE", "TAB") };
    let mut all = vec![];
    if let Some(t) = s.strip {
        return crate::striphud::keys(g, c, t, pad);
    }
    if s.build {
        let (do_a, do_b) = match (s.tool, s.from) {
            (Tool::Pipe | Tool::Track, None) => ("START", "DROP"),
            (Tool::Pipe | Tool::Track, Some(_)) => ("CORNER", "STOP"),
            _ => ("PLACE", "DROP"),
        };
        all.push(format!("{a} {do_a}"));
        if s.tool == Tool::Place {
            all.push(format!("HOLD {a} DO IT FIRST"));
            if wheel::SHOPS.contains(&s.choice) {
                all.push(if pad { "LB RB SHOPS" } else { "F R SHOPS" }.into());
            }
        }
        all.push(format!("{b} {do_b}"));
    } else if let Some((p, _)) = city::on(g, c) {
        let w = g.cities[c].works.as_ref();
        match track::job_on(g, c, p) {
            Some(j) if w.is_some_and(|w| w.queue.contains(&j)) => {
                all.push(format!("{a} TAKE IT OFF"));
                all.push(format!("HOLD {a} DO IT FIRST"));
            }
            Some(Job::Cut(_)) => all.push(format!("{a} CUT IT UP")),
            Some(_) => all.push(format!("{a} MEND IT")),
            None if p == Point::Stay => all.push(format!("{a} TAKE IT AWAY")),
            None => {}
        }
        if track::removable(g, c, p).is_some() {
            all.push(format!("HOLD {b} REMOVE"));
        }
    }
    let w = g.cities[c].works.as_ref();
    if !s.build && w.is_some_and(|w| !w.queue.is_empty()) {
        all.push(if pad { "LB RB JOBS" } else { "F R JOBS" }.into());
    }
    let rest = if pad {
        ["HOLD Y WHEEL", "LEFT STICK MOVE", "RIGHT STICK LOOK"]
    } else {
        ["HOLD E WHEEL", "WASD MOVE", "ARROWS LOOK"]
    };
    all.extend(rest.map(String::from));
    all.join("   ")
}
/// What's broken and not in the queue, the nearest the cursor first: where, and what it's called.
pub fn broken_out(g: &Game, c: usize) -> Vec<(V3, String)> {
    let Some(w) = &g.cities[c].works else {
        return vec![];
    };
    let from = g.cities[c].surgeon.cursor;
    // (a dent or two can wait: something's gone, or metal's cut off)
    let gone = |j: &Job| match j {
        Job::Build(b) => g.cities[c].buildings[*b].lost > 0,
        _ => true,
    };
    let left = |j: &Job| !w.queue.contains(j) && gone(j);
    let all = track::broken(g, c).into_iter().filter(left);
    let mut all: Vec<_> = all
        .map(|j| (track::job_at(g, c, j), job_name(g, c, j)))
        .collect();
    let off = |p: &V3| hypot2(p.x - from.x, p.z - from.z);
    all.sort_by(|a, b| off(&a.0).total_cmp(&off(&b.0)));
    all
}
/// The controls, along the bottom, on a plate so they read over bright ground.
pub fn keys_line(h: &mut Hud, gl: &mut Gl, t: &str, s: f32) {
    let w = Hud::text_w(1.6 * s, t) + 24. * s;
    h.flush(gl, 1.);
    h.rect((h.w - w) / 2., h.h - 34. * s, w, 26. * s, PLATE);
    h.flush(gl, PLATE_DITHER);
    h.text_c(h.w / 2., h.h - 28. * s, 1.6 * s, t, HEAD);
}
/// What's in hand, in a line, and its colour: green, there's the metal for it now; amber, there
/// isn't yet; red, it can't go where you point.
fn hand_line(g: &Game, c: usize) -> (String, Col) {
    let city = &g.cities[c];
    let s = &city.surgeon;
    let pay = |name: &str, m: f32| {
        let col = if city.furnace.metal >= m {
            GREEN
        } else {
            AMBER
        };
        (format!("{name}  {} {METAL_NAME}", m.ceil() as i32), col)
    };
    // (what the surgeon couldn't get to says so first)
    let far = |t: &str| {
        let w = city.works.as_ref();
        let near = w.is_some_and(|w| w.track.covers(s.cursor));
        let t = if near { t } else { "TOO FAR FROM TRACK." };
        (t.to_string(), RED)
    };
    let len = |a: V3, b: V3| hypot2(b.x - a.x, b.z - a.z);
    match (s.tool, s.from) {
        (Tool::Stay, _) => (STAY_NAME.into(), GREEN),
        (Tool::Pipe, None) => (format!("{PIPE_NAME}  START IT"), GREEN),
        (Tool::Track, None) => (format!("{TRACK_NAME}  START IT"), GREEN),
        (Tool::Pipe, Some((_, _, from))) => match works::run_to(g, c, from, s.cursor) {
            Some(to) => pay(PIPE_NAME, len(from, to) * works::PIPE_METAL),
            None => far("NOT THROUGH THERE."),
        },
        (Tool::Track, Some((_, _, from))) => match track::run_to(g, c, from, s.cursor) {
            Some(to) => pay(TRACK_NAME, len(from, to) * track::METAL),
            None => ("NOT THROUGH THERE.".into(), RED),
        },
        (Tool::Place, _) => match print::plan(g, c, s.choice, s.cursor) {
            Some(print::Plan::Storey { .. }) => pay(STOREY_NAME, s.choice.cost()),
            Some(_) => pay(building_name(s.choice), cost_of(s.choice)),
            None => far("NO ROOM. LAY MORE PIPE."),
        },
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
/// A part's name, for more than one of it.
fn parts_name(g: &Game, c: usize, p: u8) -> String {
    match p {
        works::LEG => "LEGS".into(),
        works::BODY => "BODIES".into(),
        p => part_name(g, c, p),
    }
}
/// What building `b` is doing, in a line, and whether that's something to fix.
fn doing_line(g: &Game, c: usize, b: usize) -> (String, bool) {
    use works::Doing::*;
    let bd = &g.cities[c].buildings[b];
    let d = works::state_of(g, c, b);
    let line = match d {
        Building => "BEING PRINTED.".into(),
        Queued => "IN LINE.".into(),
        Broken => "BROKEN.".into(),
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
        Slice::Shop => (
            SHOP_NAME.into(),
            format!("{} NOW.", building_name(g.cities[c].surgeon.shop)),
        ),
        Slice::Track => (TRACK_NAME.into(), "THE SURGEON ROLLS ON IT.".into()),
        Slice::Stay => (STAY_NAME.into(), "MENDS WHAT BREAKS NEAR.".into()),
        Slice::Post => (
            building_name(Kind::Post).into(),
            "TAKES ORE NEAR IT.".into(),
        ),
        Slice::Pipe => (PIPE_NAME.into(), "CARRIES METAL.".into()),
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
    // (on the left, by the menus; a factory city has none, so it's in the middle)
    let across = if city.works.is_some() { 0.5 } else { 0.24 };
    let (cx, cy) = (h.w * across, h.h * 0.52);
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
        let kind = sl
            .kind()
            .or((sl == Slice::Shop).then_some(city.surgeon.shop));
        let cost = kind.map(cost_of);
        let two = name.split_once(' ').filter(|_| n > 5);
        match cost.filter(|_| live) {
            Some(m) if two.is_some() => {
                // (six of them are narrow: a word a line)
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
            None if two.is_some() => {
                let (a, b) = two.unwrap_or_default();
                h.text_c(lx, ly - 16. * s, 2. * s, a, col);
                h.text_c(lx, ly + 4. * s, 2. * s, b, col);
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
