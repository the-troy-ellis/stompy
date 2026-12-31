//! The tools' runs (`tools/shot.sh`, `--record`): the command line's flags, set-ups that put a
//! scene in front of the camera (`--crowd-look`, `--ore-look`, `--dither-look`, `--crane-look`...),
//! the autopilot, and saving a frame.
use super::*;

/// The command line (`main.rs` reads it).
pub struct Args {
    pub w: u32,
    pub h: u32,
    pub fullscreen: Option<bool>,
    pub free: bool,
    pub seed: u32,
    pub shot: Option<(u64, String)>,
    /// Frames N to N+K-1 saved into a folder, then exit (clips to judge animation by).
    pub record: Option<(u64, u64, String)>,
    pub skip: f32,
    pub demo: bool,
    pub debug: bool,
    pub screen: Option<Screen>,
    pub mech: Option<usize>,
    /// A page printed (`--print`: which deed, which feeling), and who to.
    pub print: Option<(usize, usize)>,
    pub print_foe: Option<usize>,
    /// A legend of a fight the tool plays itself (`--legend SEED HOW FEELING`; how: 0 a stomp, 1 a
    /// punch).
    pub legend: Option<[usize; 3]>,
    /// The Hall of Legends kept here instead (`--legends DIR`).
    pub legends: Option<std::path::PathBuf>,
    /// In the hall, here and looking this way (`--hall X Z YAW PITCH`, degrees), and a page of
    /// it open (`--hall-open K`).
    pub hall: Option<[f32; 4]>,
    pub hall_open: Option<usize>,
    /// Walking down it (`--hall-walk`).
    pub hall_walk: bool,
    /// The demo, from this goal (tools).
    pub tour: Option<usize>,
    /// Overrides the DITHER setting for this run (the tools).
    pub dither: Option<u32>,
    /// The models' detail for this run (the tools): 0 boxes, 1, 2.
    pub detail: Option<u8>,
    /// A camera outside, three-quarters on, following the player's mech (tools).
    pub watch: Option<f32>,
    /// Straight into a battle: allies, foes (tools).
    pub battle: Option<(usize, usize)>,
    /// With `battle`: watch it with the free camera.
    pub spectate: bool,
    /// Watching: keep the camera on the fighting (tools).
    pub follow: bool,
    /// Force what the cockpit shows (tools: mockups of its states).
    pub cockpit_pose: Option<u8>,
    /// An aware foe of this chassis (selector order), this many metres in front of you (tools).
    pub foe_near: Option<(usize, f32)>,
    /// Blast this many craters round you at the start (tools: to look at the dug ground).
    pub craters: usize,
    /// Free play in this place (tools: to look at its layers).
    pub place: Option<usize>,
    /// Watch the first crater from above it (tools).
    pub pit_cam: bool,
    /// Free play as the digger (tools); and dive it in and bore ahead through the skip.
    pub digger: bool,
    pub dig_dive: bool,
    /// Walk it ahead, standing; spin it up, holding LT (tools).
    pub dig_walk: bool,
    pub dig_rev: bool,
    /// A bending tube dug underground, and the digger in it at speed, pushing on (tools).
    pub dig_surf: bool,
    /// A long straight tunnel, and the digger in it on the gyro, near its top (tools: the
    /// tremble, the streaks and the smear past its top speed).
    pub dig_fast: bool,
    /// Thrown 25 m up, curled (tools).
    pub dig_air: bool,
    /// Curled at the foot of a trench's wall, climbing it, the stick held (tools).
    pub dig_climb: bool,
    /// A tunnel that forks, a branch off to the left, ridden leaning left (tools).
    pub dig_fork: bool,
    /// The cities' buildings come this way (tools; DEVELOPER's BUILDING).
    pub build: Option<stompy_sim::print::Build>,
    /// The left stick held this way, left and ahead, through the skip and after (tools).
    pub hold: Option<(f32, f32)>,
    /// Outside your demigod at home, the view swung round from behind it by this, and looking
    /// down this much (docs/specs/30-outside-at-home.md).
    pub home: Option<(f32, f32)>,
    /// And it walks a set way there: ahead, a stop, across, a stop, back at a run (tools).
    pub home_walk: bool,
    /// A dash pressed this many seconds into the skip (tools; docs/specs/15-dash.md).
    pub dash_at: Option<f32>,
    /// The energy trigger held from this long in, and for how long (s).
    pub zap: Option<(f32, f32)>,
    /// The aim pitched to this from the start (rad).
    pub pitch: Option<f32>,
    /// X pressed this many seconds into the skip: the digger curls up (or stands up).
    pub curl_at: Option<f32>,
    /// The digger shown this far stood up (0 a ball, 1 standing), standing still (its pose).
    pub dig_open: Option<f32>,
    /// The tiny robots lined up by a demigod's feet, looked at from this many radians round (tools).
    pub crowd_look: Option<f32>,
    /// As the digger: chunks of ore dug out by its camp, the robots at them watched from above; or
    /// boring at a big one in the ground (tools).
    pub ore_look: bool,
    /// CITY's robots answering you (docs/specs/20-the-crowd-answers.md): 0 at ease, 1 afraid.
    pub mood_look: Option<usize>,
    pub ore_bore: bool,
    /// Look at the digger from this many radians round from its nose (tools).
    pub dig_view: Option<f32>,
    /// A scene with everything the dither touches, to check it on (tools).
    pub dither_look: bool,
    /// BARRY (you, standing still) and a PURPLE PUNCHER coming for it, watched from the side
    /// (tools: clips of a punch); and no HUD at all (tools: shots to show people).
    pub punch_look: bool,
    pub no_hud: bool,
    /// Free play's CITY, up at your first city's surgeon (tools); and with homes placed and
    /// printing, in BUILD (tools).
    pub city: bool,
    pub city_look: bool,
    /// Free play's CITY TEST: one city built out, you in your demigod at its edge (tools).
    pub city_test: bool,
    /// Free play's ORIDE TEST; and the stick pushed a set way there: a walk, hops, a walk, a leap.
    pub hop_test: bool,
    pub hop_walk: bool,
    /// Free play's FACTORY TEST (docs/specs/27-the-factory-city.md), laid out this far (tools).
    pub factory: Option<usize>,
    /// Free play's STRESS TEST (`stompy_sim::stress`), and the frames' timings printed at the end.
    pub stress: bool,
    pub report: bool,
    /// CITY TEST as a city in play would look built out: no wall or sprawl, its homes plain and
    /// no taller than play lets them (tools).
    pub city_plain: bool,
    /// CITY TEST with homes broken as a fight would leave them (docs/specs/17-breaking-buildings.md):
    /// stacks dropped, tops knocked off, homes flattened, shacks broken, the rubble lying (tools).
    pub city_wreck: bool,
    /// A fixed camera from the first city's furnace's foot, off by (x, y, z), looking at a point
    /// off it by (x, y, z) (tools).
    pub city_cam: Option<[f32; 6]>,
    /// And stepped into the demigod nearest the gaze (tools).
    pub city_in: bool,
    /// CITY, in the digger by your first city.
    pub city_dig: bool,
    /// A close look at the furnace and the surgeon from the side (tools).
    pub surgeon_close: bool,
    /// Up at the surgeon, the wheel held open on this slice; and X held, the city all of it
    /// (tools: docs/specs/16-city-menus.md).
    pub wheel: Option<usize>,
    pub city_full: bool,
    pub raid_look: Option<usize>,
    pub city_hole: bool,
}
/// The hopper's set walk (`Launch::hop_walk`), `t` seconds in: how far the stick's pushed, and JUMP.
pub(super) fn hop_walk(t: f32) -> (f32, bool) {
    match t {
        t if t < 5. => (0.45, false),
        t if t < 11. => (1., false),
        t if t < 14. => (0.45, false),
        t if t < 15.2 => (0., false),
        t if t < 16.4 => (0., true),
        t if t < 16.6 => (1., false),
        _ => (0., false),
    }
}
/// The set walk at home (`Launch::home_walk`), `t` seconds in: which way round from where it began
/// (rad), and at a run; none, standing.
pub(super) fn home_walk(t: f32) -> Option<(f32, bool)> {
    match t {
        t if t < 0.8 => None,
        t if t < 3.6 => Some((0., false)),
        t if t < 8. => None,
        t if t < 10.6 => Some((1.7, false)),
        t if t < 14. => None,
        t if t < 16.2 => Some((-2.2, true)),
        _ => None,
    }
}
/// An aware foe of chassis `k` (selector order), `d` metres in front of the player, coming for
/// them.
pub(super) fn place_foe(g: &mut Game, k: usize, d: f32) {
    let p = g.p();
    let (yaw, x, z) = (p.yaw, p.x, p.z);
    let ch = MECH_ORDER[k.min(MECH_ORDER.len() - 1)];
    let at = (x + yaw.sin() * d, z + yaw.cos() * d);
    if let Some(e) = stompy_sim::state::new_mech(g, ch, 1, at.0, at.1, yaw + PI) {
        g.mechs[e].ai.aware = true;
        g.mechs[e].ai.target = Some(g.player);
    }
}
/// A pilot for the tools' screenshots: walks at the nearest foe, aims the torso at it, fires what's in range.
pub(super) fn demo_pilot(g: &mut Game, i: &mut Input) {
    if g.p().down.is_some() {
        // Knocked down: mash A, about six presses a second.
        i.jets = (g.frame / 5).is_multiple_of(2);
        return;
    }
    let p = g.p();
    let Some((t, d)) = g
        .mechs
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, m)| m.alive)
        .map(|(k, m)| (k, hypot2(m.x - p.x, m.z - p.z)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
    else {
        return;
    };
    g.target = Some(t);
    let (c, e) = (center_of(&g.mechs[t]), g.eye);
    let (want, wp) = (
        (c.x - e.x).atan2(c.z - e.z),
        (c.y - e.y).atan2(hypot2(c.x - e.x, c.z - e.z)),
    );
    let p = g.p();
    // (aim and walk: the right stick turns the aim at it, the left walks on ahead)
    i.thr = if d > 150. { 0.6 } else { 0. };
    i.twist_by = wrap(want - p.view_yaw()) * 0.2;
    i.pitch_by = (wp - p.pitch) * 0.2;
    i.energy = d < 400. && p.heat < 70.;
    i.ballistic = d < 500.;
    i.missile_tap = d < 700. && g.time % 5. < 0.02;
}
pub(super) fn save_ppm(path: &str, w: i32, h: i32, rgb: &[u8]) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend_from_slice(rgb);
    if let Err(e) = std::fs::write(path, out) {
        eprintln!("shot: {e}");
    }
}
/// The command line's options on a new app: developer mode's first, then the flags, then the
/// set-ups, then the sim run on for `--skip` seconds.
pub(super) fn apply(app: &mut App, a: Args) {
    // Developer mode's options first, then any the command line gives.
    app.apply_dev();
    app.debug |= a.debug;
    app.demo |= a.demo;
    if a.watch.is_some() {
        app.watch = a.watch;
    }
    if a.cockpit_pose.is_some() {
        app.scene.cockpit_pose = a.cockpit_pose;
    }
    if let Some(d) = a.detail {
        app.scene.detail = d.min(2);
    }
    if let Some(d) = a.dither {
        app.prefs.dither = d.min(3);
    }
    if let Some(k) = a.mech {
        app.sel = k % MECH_ORDER.len();
        app.prefs.chassis = MECH_ORDER[app.sel];
    }
    if let Some(k) = a.place {
        app.prefs.biome = Biome::ALL[k % Biome::N];
    }
    if let Some(b) = a.build {
        app.g.build = b;
    }
    app.hold = a.hold;
    app.hop_walk = a.hop_walk;
    app.home_look = a.home;
    app.home_walk = a.home_walk.then_some((0., 0.));
    app.g.stroll.allow = a.home.is_some();
    if a.free || a.battle.is_some() {
        app.g.grid_ground = true;
        let seed = if a.seed != 0 { a.seed } else { 7 };
        if let Some((allies, foes)) = a.battle {
            start_battle(
                &mut app.g,
                app.prefs.biome,
                app.prefs.time,
                allies,
                foes,
                seed,
                app.prefs.chassis,
                app.prefs.diff,
                false,
            );
            if a.spectate {
                spectate(&mut app.g);
                app.cam = Some(FreeCam::new(&app.g));
            }
        } else {
            start_free_play(
                &mut app.g,
                app.prefs.biome,
                app.prefs.time,
                Weather::Clear,
                app.prefs.foes,
                seed,
                app.prefs.chassis,
                app.prefs.diff,
                false,
            );
        }
        if a.digger {
            dig_mode(&mut app.g);
            app.dig_orbit = a.dig_view;
            app.dig_hold = a.dig_dive;
            if a.dig_fast {
                fast_tube(&mut app.g);
                app.dig_rev = true;
            }
            if a.dig_surf {
                surf_tube(&mut app.g);
                app.dig_walk = true;
            }
            if a.dig_fork {
                fork_tube(&mut app.g);
                app.dig_walk = true;
                app.dig_lean = 0.7; // riding up its left wall: the left branch
            }
            if a.dig_climb {
                app.crowd_cam = climb_wall(&mut app.g);
                app.dig_walk = true;
            }
            if a.dig_air {
                if let Some(d) = app.g.digger.as_mut() {
                    d.ball = true;
                    d.pos.y += 25.;
                    d.vel = d.fwd() * 12.;
                    d.phase = stompy_sim::digger::Phase::Air;
                }
                app.dig_walk = true;
            }
            app.dig_walk |= a.dig_walk;
            app.dig_rev = a.dig_rev;
            app.dig_open = a.dig_open;
        }
        if a.city_test {
            city_test(&mut app.g);
        }
        if a.hop_test {
            if a.home.is_some() {
                city_test(&mut app.g);
                stompy_sim::state::into_hopper(&mut app.g);
            } else {
                stompy_sim::state::hop_test(&mut app.g);
            }
        }
        if let Some(k) = a.factory {
            factory_look(&mut app.g, k);
        }
        if a.city_plain {
            let c = &mut app.g.cities[0];
            c.wall = false;
            c.shacks.clear();
            for b in c.buildings.iter_mut() {
                b.set_storeys(b.storeys.min(stompy_sim::print::MOST[b.ring.min(2)]));
                b.printed = b.storeys as f32;
            }
        }
        if a.city_wreck {
            wreck_test(&mut app.g);
        }
        if a.city_hole {
            app.g.build = stompy_sim::print::Build::Place;
            let at = |ring, gap, slot| {
                let is =
                    |b: &&stompy_sim::print::Building| (b.ring, b.gap, b.slot) == (ring, gap, slot);
                app.g.cities[0].buildings.iter().find(is).map(|b| b.pos)
            };
            let holes = [at(1, 1, 0), at(2, 0, 1), at(0, 1, 0)];
            for at in holes.into_iter().flatten() {
                stompy_sim::dig::crater(&mut app.g, at, 5.5);
            }
        }
        if a.stress {
            stompy_sim::stress::start(
                &mut app.g,
                app.prefs.biome,
                app.prefs.time,
                seed,
                app.prefs.chassis,
                app.prefs.diff,
            );
            // The free camera, unless a fixed one is asked for.
            app.cam = a.city_cam.is_none().then(|| FreeCam::new(&app.g));
        }
        if let Some(k) = a.tour {
            app.tour = true;
            stompy_sim::tour::start(&mut app.g, false);
            stompy_sim::tour::jump(&mut app.g, k);
            if a.dig_walk {
                stompy_sim::city::go_up(&mut app.g);
                stompy_sim::city::step_in_digger(&mut app.g);
            }
        }
        if a.city {
            city_mode(&mut app.g);
            if a.city_look {
                city_look(&mut app.g);
            }
            if a.surgeon_close {
                // From the side and a little up: the furnace, its ramp, the column, the arms.
                let o = app.g.cities[0].pos;
                app.crowd_cam = Some(Cam {
                    eye: o + v3(-62., 26., -44.),
                    at: o + v3(0., 18., 4.),
                    fov: 0.9,
                    roll: 0.,
                });
            }
            if let Some(&id) = stompy_sim::city::in_range(&app.g)
                .first()
                .filter(|_| a.city_in)
            {
                stompy_sim::city::step_in(&mut app.g, id);
            }
            if let Some(k) = a.raid_look {
                if let Some(cam) = raid_look(&mut app.g, k) {
                    app.crowd_cam = Some(cam);
                }
            }
            if a.city_dig {
                stompy_sim::city::step_in_digger(&mut app.g);
            }
        }
        if a.ore_bore {
            ore_bore(&mut app.g);
        }
        if let Some(k) = a.mood_look {
            app.crowd_cam = Some(mood_look(&mut app.g, k == 1));
            // Devoted, or past caring.
            if k > 1 {
                let camp = app.g.cities[0].camp;
                app.g.crowd.camps[camp].mood.faith = if k == 2 { 1. } else { 0. };
            }
            app.hold = Some((0., if k == 1 { 0. } else { 0.35 }));
        }
        if a.ore_look {
            app.crowd_cam = Some(ore_look(&mut app.g));
        }
        app.no_hud = a.no_hud;
        (app.tool_wheel, app.tool_city) = (a.wheel, a.city_full);
        if a.punch_look {
            app.crowd_cam = Some(punch_look(&mut app.g));
        }
        if a.dither_look {
            app.crowd_cam = Some(dither_look(&mut app.g, &mut app.scene));
        }
        if let Some(a) = a.crowd_look {
            app.crowd_cam = Some(crowd_lineup(&mut app.g, &mut app.scene, a));
        }
        if let (Some(v), Some(city)) = (a.city_cam, app.g.cities.first()) {
            let o = city.pos;
            app.crowd_cam = Some(Cam {
                eye: o + v3(v[0], v[1], v[2]),
                at: o + v3(v[3], v[4], v[5]),
                fov: 0.9,
                roll: 0.,
            });
        }
        if let Some((k, d)) = a.foe_near {
            place_foe(&mut app.g, k, d);
        }
        let pit_cam = a.pit_cam;
        for i in 0..a.craters {
            // OOPS BUTTON pits ahead, one every half second of play (so they're dug while the
            // ground is being drawn), the first a big one; every other one digs that first
            // pit deeper, so its walls show the layers.
            let p = app.g.p();
            let (yaw, x, z) = (p.yaw, p.x, p.z);
            let k = if i % 2 == 1 { 0 } else { i };
            let a = yaw + (k as f32 - a.craters as f32 / 2.) * 0.3;
            let d = 40. + 14. * (k % 3) as f32;
            let (cx, cz) = (x + a.sin() * d, z + a.cos() * d);
            let (r, down) = match (i, i % 2) {
                (0, _) => (9., 0.),
                (_, 1) => (9., 6. * (i / 2 + 1) as f32),
                _ => (6., 0.),
            };
            app.crater_plan
                .push((0.3 + i as f32 * 0.5, v3(cx, -down, cz), r));
            if i == 0 && pit_cam {
                app.pit_cam = Some(v3(cx, 0., cz));
            }
        }
        // The tools' mockup of LONG LARRY's scope: zoomed in.
        if a.cockpit_pose == Some(13) {
            app.g.zoom = true;
        }
        app.screen = Screen::Play;
        let mut t = 0.;
        while t < a.skip {
            let mut i = Input::default();
            if app.demo {
                demo_pilot(&mut app.g, &mut i);
            }
            if a.dig_walk || a.dig_surf || a.dig_air || a.dig_climb || a.dig_fork {
                let straight = a.dig_surf || a.dig_air || a.dig_climb;
                (i.thr, i.turn) = (1., if straight { 0. } else { 0.15 });
            }
            if let Some((x, y)) = a.hold {
                (i.turn, i.thr) = (x, y);
            }
            if let Some((from, held)) = a.zap {
                i.energy |= (from..from + held).contains(&t);
            }
            if let Some(p) = a.pitch {
                i.pitch_by = p - app.g.p().pitch;
            }
            i.dash = a.dash_at.is_some_and(|d| (d..d + 1. / 60.).contains(&t));
            i.target |= a.curl_at.is_some_and(|d| (d..d + 1. / 60.).contains(&t));
            i.missile |= a.dig_rev || a.dig_fast;
            if a.dig_dive {
                // B once it's down on the ground dives it in; then full ahead, curving gently,
                // angled down a while (out of the sand), then level.
                let dive = (0.5..0.52).contains(&t);
                (i.centre, i.thr, i.turn) = (dive, 1., if t > 1. { 0.3 } else { 0. });
                i.pitch = if (1.0..2.2).contains(&t) { -0.6 } else { 0. };
                i.energy = t > 0.3; // the buckets out
            }
            update(&mut app.g, &i, 1. / 60.);
            app.g.events.clear();
            t += 1. / 60.;
        }
        app.tool_zap = a.zap.is_some_and(|(from, held)| from + held > a.skip);
    }
}

/// The tools' `--dig-climb`: a trench 8 m deep and 18 m wide dug ahead (+z), and the digger
/// curled on its floor 4 m from its right wall (+x), facing it: held forward, it climbs it. A
/// camera up on the far rim looks across at that wall.
fn climb_wall(g: &mut stompy_sim::Game) -> Option<Cam> {
    let d = g.digger.as_ref()?;
    let (p, r) = (d.pos, stompy_sim::digger::ROLL_R);
    let y = p.y - r;
    for k in 0..30 {
        for w in -2..=2 {
            let at = p + v3(w as f32 * 2., 0., k as f32 * 2.);
            g.ter
                .dig(v3(at.x, y + 2., at.z), v3(at.x, y - 5., at.z), 3.);
        }
    }
    let d = g.digger.as_mut().unwrap();
    d.pos = p + v3(3., -6., 20.);
    (d.ball, d.heading, d.cam_yaw) = (true, PI / 2., PI / 2.);
    (d.vel, d.w) = (V3::ZERO, V3::ZERO);
    Some(Cam {
        eye: p + v3(-14., 5., 6.),
        at: p + v3(6., -3., 20.),
        fov: 1.0,
        roll: 0.,
    })
}

/// The tools' `--dig-surf`: a tube 12 m down, straight 30 m and then bending right round a
/// circle 30 m across, dug out, and the digger curled in it at 26 m/s.
/// The tools' `--dig-fast`: a straight tunnel 12 m down, 1 km long, the digger at its start on
/// the gyro, spun up, at 52 m/s (past its top in a tunnel, toward the gyro's).
fn fast_tube(g: &mut stompy_sim::Game) {
    let Some(d) = g.digger.as_ref() else {
        return;
    };
    let (h, p) = (d.heading, d.pos);
    let f = v3(h.sin(), 0., h.cos());
    let o = v3(p.x, g.ter.undug(p.x, p.z) - 12., p.z);
    let path: Vec<V3> = (0..500).map(|k| o + f * (k as f32 * 2.)).collect();
    let r = stompy_sim::digger::TUNNEL_R;
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], r);
    }
    g.tubes.list.push(path);
    g.tubes.rebound();
    let d = g.digger.as_mut().unwrap();
    d.pos = o + f * 2. - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (d.ball, d.vel, d.cam_yaw, d.rev) = (true, f * 52., h, 1.);
    d.spin_to(v3(0., 1., 0.), f, 52.);
}
fn surf_tube(g: &mut stompy_sim::Game) {
    let Some(d) = g.digger.as_ref() else {
        return;
    };
    let (h, p) = (d.heading, d.pos);
    let (f, l) = (v3(h.sin(), 0., h.cos()), v3(h.cos(), 0., -h.sin()));
    let o = v3(p.x, g.ter.undug(p.x, p.z) - 12., p.z);
    let mut path: Vec<V3> = (0..15).map(|k| o + f * (k as f32 * 2.)).collect();
    path.extend((0..=40).map(|k| {
        let a = k as f32 / 40. * 2.5;
        o + l * (-(1. - a.cos()) * 30.) + f * (30. + a.sin() * 30.)
    }));
    let r = stompy_sim::digger::TUNNEL_R;
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], r);
    }
    g.tubes.list.push(path);
    g.tubes.rebound();
    let d = g.digger.as_mut().unwrap();
    d.pos = o + f * 2. - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (d.ball, d.vel, d.cam_yaw) = (true, f * 26., h);
    d.spin_to(v3(0., 1., 0.), f, 26.);
}

/// The tools' `--dig-fork`: a tunnel 14 m down, 40 m straight ahead and then on straight, with a
/// branch off to its left easing out over 20 m; the digger curled at its start at 16 m/s.
fn fork_tube(g: &mut stompy_sim::Game) {
    let Some(d) = g.digger.as_ref() else {
        return;
    };
    let (h, p) = (d.heading, d.pos);
    let (f, l) = (v3(h.sin(), 0., h.cos()), v3(h.cos(), 0., -h.sin()));
    let o = v3(p.x, g.ter.undug(p.x, p.z) - 14., p.z);
    let r = stompy_sim::digger::TUNNEL_R;
    let on: Vec<V3> = (0..=45).map(|k| o + f * (k as f32 * 2.)).collect();
    let branch = (f + l * 0.55).norm();
    let off: Vec<V3> = (0..=20)
        .map(|k| {
            let t = k as f32 * 2.;
            let e = (t / 20.).min(1.);
            o + f * 40. + (f * (1. - e) + branch * e).norm() * t
        })
        .collect();
    for path in [on, off] {
        for w in path.windows(2) {
            g.ter.dig(w[0], w[1], r);
        }
        g.tubes.list.push(path);
    }
    g.tubes.rebound();
    let d = g.digger.as_mut().unwrap();
    d.pos = o + f * 2. - v3(0., r - stompy_sim::digger::ROLL_R, 0.);
    (d.ball, d.vel, d.cam_yaw) = (true, f * 16., h);
    d.spin_to(v3(0., 1., 0.), f, 16.);
}

/// FACTORY TEST (`--factory`), laid out: 0 as it starts, 1 with a shop of each and a post, 2 as fast
/// as it goes, 3 the same with a pipe broken; 4 to 7 with pipe, a body shop, track or STAY HERE in
/// hand; 8 going well, the cursor on a shop; 9 with a long queue; 10 with raiders at it; 11 to 13 as
/// 9, a job picked in the strip, picked up, and with more jobs than fit.
fn factory_look(g: &mut stompy_sim::Game, k: usize) {
    use stompy_sim::print::{self, Kind};
    use stompy_sim::track::{self, Job};
    use stompy_sim::works::{self, Tool};
    use stompy_sim::{layouts, state};
    state::factory_test(g);
    match k {
        0 => {}
        1 | 4..=7 | 9 | 11..=13 => layouts::city(g, [1, 1, 1], 1, 1, false),
        _ => layouts::city(g, [2, 2, 4], 4, 3, false),
    }
    // A pipe broken up by the shops: metal gets to the near ones only.
    let leak = |g: &mut stompy_sim::Game, x: f32, z: f32| {
        let at = layouts::at(g, x, z);
        let w = g.cities[0].works.as_mut().unwrap();
        w.pipe_near(at, 30.).map(|(k, t, _)| {
            w.nodes[k].broken = Some(t);
            Job::MendPipe(k)
        })
    };
    if k == 3 {
        leak(g, 26., 56.);
    }
    let hand = |g: &mut stompy_sim::Game, x: f32, z: f32, zoom: f32| {
        let to = layouts::at(g, x, z);
        let s = &mut g.cities[0].surgeon;
        (s.cursor, s.zoom, s.on) = (to, zoom, None);
    };
    match k {
        4 => {
            hand(g, 26., 108., 0.4);
            let start = works::start_at(g, 0, layouts::at(g, 26., 84.));
            let s = &mut g.cities[0].surgeon;
            (s.build, s.tool, s.from) = (true, Tool::Pipe, start);
        }
        5 => {
            hand(g, 31., 66., 0.4);
            let s = &mut g.cities[0].surgeon;
            (s.build, s.choice) = (true, Kind::Body);
        }
        6 => {
            hand(g, 70., 80., 0.4);
            let start = track::start_at(g, 0, layouts::at(g, 44., 60.));
            let s = &mut g.cities[0].surgeon;
            (s.build, s.tool, s.from) = (true, Tool::Track, start);
        }
        7 => {
            hand(g, 46., 40., 0.4);
            let s = &mut g.cities[0].surgeon;
            (s.build, s.tool) = (true, Tool::Stay);
        }
        8 => {
            let to = track::start_at(g, 0, layouts::at(g, 45., 46.));
            let to =
                to.map(|t| layouts::at(g, t.2.x - g.cities[0].pos.x, t.2.z - g.cities[0].pos.z));
            g.cities[0].works.as_mut().unwrap().stay = to;
            hand(g, 31., 46., 0.42);
        }
        9 | 11..=13 => {
            // A gap by the shops, two more shops, track further up and pipe out along it.
            let j = leak(g, 26., 50.);
            let start = track::start_at(g, 0, layouts::at(g, 44., 60.));
            let to = layouts::at(g, 40., 92.);
            if let Some(start) = start {
                if let Some(to) = track::run_to(g, 0, start.2, to) {
                    track::lay(g, 0, start, to);
                }
            }
            for (kind, x, z) in [
                (Kind::Guns, 31., 60.),
                (Kind::Legs, 31., 70.),
                (Kind::Home, 21., 80.),
            ] {
                if let Some(p) = print::plan(g, 0, kind, layouts::at(g, x, z)) {
                    print::place(g, 0, p);
                }
            }
            let start = works::start_at(g, 0, layouts::at(g, 26., 84.));
            if let Some(start) = start {
                if let Some(to) = works::run_to(g, 0, start.2, layouts::at(g, 26., 112.)) {
                    works::lay(g, 0, start, to);
                }
            }
            if let Some(j) = j {
                track::first(g, 0, j);
            }
            hand(g, 34., 66., 0.55);
            if k == 13 {
                for b in 0..g.cities[0].buildings.len() {
                    let bd = &mut g.cities[0].buildings[b];
                    if bd.kind.plated() && bd.printed >= 1. {
                        bd.floors[0].holes = 1;
                        track::push(g.cities[0].works.as_mut().unwrap(), Job::Build(b));
                    }
                }
            }
            if k > 9 {
                use stompy_sim::strip::{self, Tile};
                g.cities[0].works.as_mut().unwrap().stay = Some(layouts::at(g, 44., 46.));
                let all = strip::tiles(g.cities[0].works.as_ref().unwrap());
                let last = |t: &Tile| strip::carries(g, 0, *t).is_some();
                let i = all.iter().position(last).unwrap_or(0);
                strip::pick(g, 0, all[i], i);
                g.cities[0].surgeon.strip.as_mut().unwrap().held = k == 12;
            }
        }
        10 => {
            let now = g.time;
            let by = layouts::at(g, 45., 40.);
            let w = g.cities[0].works.as_mut().unwrap();
            // (a second raid's worth, coming now)
            (w.raid_next, w.raid_n) = (now, 1);
            // (and two jobs left from the last)
            let j = leak(g, 26., 50.);
            let w = g.cities[0].works.as_mut().unwrap();
            // (a leg out)
            let off = |p: V3| hypot2(p.x - by.x, p.z - by.z);
            let legs = w.legs().into_iter();
            if let Some((k, t, _)) = legs.min_by(|a, b| off(a.2).total_cmp(&off(b.2))) {
                w.track.runs[k].broken = Some(t);
                track::push(w, Job::MendTrack(k));
            }
            if let Some(j) = j {
                track::push(g.cities[0].works.as_mut().unwrap(), j);
            }
            hand(g, 62., 18., 0.6);
        }
        _ => {}
    }
}
/// The tools' `--city-look`: in the first city, BUILD on, and homes placed (a storey on one of
/// the first, new ones on the second ring), the furnace topped up so the arms print them.
fn city_look(g: &mut stompy_sim::Game) {
    use stompy_sim::print::{self, Build, Kind, Plan};
    g.build = Build::Place;
    g.cities[0].furnace.metal += 60.;
    let o = g.cities[0].pos;
    for (ring, gap) in [(1, 0), (1, 7), (1, 2)] {
        let pos = print::plot_pos(g, 0, ring, gap, 0);
        print::place(
            g,
            0,
            Plan::New {
                kind: Kind::Home,
                ring,
                gap,
                slot: 0,
                pos,
            },
        );
    }
    print::place(g, 0, Plan::Storey { b: 1 });
    let s = &mut g.cities[0].surgeon;
    s.build = true;
    s.cursor = o + v3(30., 0., -30.);
    s.look = 2.4;
}

/// The tools' `--ore-bore`: a big chunk of ore 18 m down, and the digger under the ground 24 m off
/// it, boring at it a little to one side.
fn ore_bore(g: &mut stompy_sim::Game) {
    let Some(d) = g.digger.as_mut() else {
        return;
    };
    let f = d.fwd();
    let at = d.pos + f * 40. - v3(0., 18., 0.);
    (d.pos, d.ball) = (at - f * 24. + v3(f.z, 0., -f.x) * 1.5, true);
    (d.phase, d.cam_yaw) = (stompy_sim::digger::Phase::Under, d.heading);
    let from = d.pos;
    g.chunks.retain(|c| (c.pos - at).len() > 14.);
    stompy_sim::ore::lay(g, at, stompy_sim::ore::Size::Big, 2);
    g.ter.dig(from, from, stompy_sim::digger::TUNNEL_R);
}
/// The tools' `--ore-look`: a middling chunk of ore dug out of the ground 24 m from the digger's
/// camp, a small one by it, and a camera up over the pit looking across it to the camp.
fn ore_look(g: &mut stompy_sim::Game) -> Cam {
    let Some(camp) = g.crowd.camps.first().map(|c| c.pos) else {
        return Cam {
            eye: V3::ZERO,
            at: v3(0., 0., 1.),
            fov: 1.,
            roll: 0.,
        };
    };
    use stompy_sim::ore::{lay, Size};
    let at = camp + v3(24., 0., 0.);
    let top = g.ter.height(at.x, at.z);
    let low = v3(at.x, top - 1.5, at.z);
    g.ter.dig(low + v3(-3., 1., 0.), low + v3(3., 0., 0.), 6.);
    let floor = |g: &stompy_sim::Game, x: f32| v3(x, g.ter.height(x, at.z), at.z);
    let (big, small) = (floor(g, at.x + 1.5), floor(g, at.x - 4.5));
    lay(g, big + v3(0., 2.4, 0.), Size::Middling, 3);
    lay(g, small + v3(0., 1.4, 2.), Size::Small, 6);
    let mid = camp + v3(20., 0., 0.);
    let mid = v3(mid.x, g.ter.height(mid.x, mid.z), mid.z);
    // The digger by the camp, so the idle ones cheer it.
    if let Some(d) = g.digger.as_mut() {
        let at = camp + v3(-12., 0., 6.);
        d.pos = v3(
            at.x,
            g.ter.height(at.x, at.z) + stompy_sim::digger::ROLL_R,
            at.z,
        );
    }
    Cam {
        eye: mid + v3(9., 15., -11.),
        at: mid + v3(3., -4., 0.5),
        fov: 1.0,
        roll: 0.,
    }
}

/// The tools' `--mood-look`: you in a demigod walking slowly up to the yard of your first city, its
/// robots cheering and a few kneeling; or (`afraid`) standing in it with five just flattened. The
/// camera beside and above.
fn mood_look(g: &mut stompy_sim::Game, afraid: bool) -> Cam {
    let camp = g.crowd.camps[0].pos;
    // (its homes out of the way of the view)
    g.cities[0]
        .buildings
        .retain(|b| b.kind == stompy_sim::print::Kind::Temple);
    if let Some(&id) = stompy_sim::city::in_range(g).first() {
        stompy_sim::city::step_in(g, id);
        let at = camp - v3(0., 0., if afraid { 12. } else { 34. });
        let y = g.ter.height(at.x, at.z);
        let m = &mut g.mechs[id];
        (m.x, m.y, m.z, m.yaw, m.twist) = (at.x, y, at.z, 0., 0.);
        stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[id]);
    }
    for k in 0..24 {
        let a = k as f32 * 2.4;
        let r = 3. + (k % 7) as f32 * 1.6;
        stompy_sim::crowd::settle(g, 0, camp + v3(a.sin() * r, 0., a.cos() * r));
    }
    if afraid {
        let near: Vec<usize> = (0..g.crowd.bots.len())
            .filter(|&b| g.crowd.bots[b].camp == 0)
            .take(6)
            .collect();
        for &b in &near {
            stompy_sim::mood::flatten(&mut g.crowd.bots[b]);
        }
        stompy_sim::mood::felled(g, 0, near.len());
    }
    let mid = camp - v3(0., 0., 8.);
    Cam {
        eye: mid + v3(17., 6., -1.),
        at: mid + v3(0., 2.5, 1.),
        fov: 0.95,
        roll: 0.,
    }
}

/// The tools' `--dither-look`: everything the dither touches in one view, to compare its patterns
/// on (`--pattern`). A camera low behind your demigod, looking past it at the sky's gradient;
/// demigods standing still from 25 m to 420 m, out into the fog; tiny robots at your feet; a
/// crater; and a row of smoke puffs, each further through dissolving than the one before.
/// How far in front of BARRY the PURPLE PUNCHER stands (`--punch-look`).
const PUNCH_GAP: f32 = 26.;
/// The tools' `--punch-look`: you (BARRY, at a stand) with a PURPLE PUNCHER 26 m in front, fists only,
/// aware of you and coming for you; the free play's other foes hold still where they are. The
/// camera stands off to the side, low, looking across at the two.
fn punch_look(g: &mut stompy_sim::Game) -> Cam {
    let p = g.p();
    let (yaw, x, z) = (p.yaw, p.x, p.z);
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    for m in g.mechs.iter_mut().skip(1) {
        m.ai.still = true;
    }
    // Fists only (as PUNCHERS ONLY strips them): a punch, not its guns at point-blank. Far
    // enough off that its fist is seen flying out on its chain (it reaches 34 m).
    let at = v3(x, 0., z) + f * PUNCH_GAP;
    if let Some(m) = stompy_sim::state::new_mech(g, Ch::Puncher, 1, at.x, at.z, yaw + PI) {
        g.mechs[m].ai.aware = true;
        g.mechs[m].w.clear();
    }
    // Wide enough for the two and for where a good punch sends BARRY.
    let mid = v3(x, 0., z) + f * (PUNCH_GAP * 0.5 - 11.);
    let mid = v3(mid.x, g.ter.height(mid.x, mid.z) + 5., mid.z);
    Cam {
        eye: mid - l * 44. + v3(0., 3., 0.),
        at: mid,
        fov: 1.0,
        roll: 0.,
    }
}

fn dither_look(g: &mut stompy_sim::Game, scene: &mut Scene) -> Cam {
    use stompy_sim::effects::particle;
    use stompy_sim::game::PKind;
    let p = g.p();
    let (yaw, x, z) = (p.yaw, p.x, p.z);
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    let base = v3(x, 0., z);
    let ground = |g: &stompy_sim::Game, at: V3| v3(at.x, g.ter.height(at.x, at.z), at.z);
    // The free-play foes hold still where they are.
    for m in g.mechs.iter_mut().skip(1) {
        m.ai.still = true;
    }
    // Demigods near to far, either side, theirs facing you and yours facing away.
    let stand = [
        (Ch::Kestrel, 1u8, 28., -9.),
        (Ch::ALL[2], 0, 60., 14.),
        (Ch::ALL[4], 1, 130., -40.),
        (Ch::ALL[1], 1, 200., 50.),
        (Ch::ALL[5], 1, 300., -60.),
        (Ch::ALL[3], 1, 420., 30.),
    ];
    for (ch, team, ahead, side) in stand {
        let at = base + f * ahead + l * side;
        let face = if team == 0 { yaw } else { yaw + PI };
        if let Some(m) = stompy_sim::state::new_mech(g, ch, team, at.x, at.z, face) {
            g.mechs[m].ai.still = true;
        }
    }
    // A crater ahead and to the left.
    let pit = ground(g, base + f * 30. + l * 26.);
    g.ter.dig(pit + v3(0., 2., 0.), pit - v3(0., 4., 0.), 7.);
    // Smoke: a row of puffs, solid on the left, nearly gone on the right (a puff dissolves over
    // the last 45% of its life; these never age, the tools' frames are few).
    for k in 0..9 {
        let at = ground(g, base + f * 22. + l * (14. - k as f32 * 3.2)) + v3(0., 3.5, 0.);
        let age = 0.5 + k as f32 * 0.055;
        let grey = [0.5, 0.47, 0.45];
        particle(
            g,
            at,
            V3::ZERO,
            600. * (1. - age),
            2.2,
            grey,
            PKind::Smoke,
            0.,
        );
        if let Some(q) = g.parts.last_mut() {
            q.life0 = 600.;
        }
    }
    // Tiny robots at your demigod's feet, both teams, every shape.
    let n = crate::models::CULTIST_SHAPES;
    let mut bots = vec![];
    for team in 0..2u8 {
        for k in 0..n {
            let at = base
                + f * (7. + team as f32 * 2.5)
                + l * ((k as f32 - (n as f32 - 1.) / 2.) * 1.6 + 5.);
            bots.push((ground(g, at), yaw + PI + 0.4, k, team, 1.6));
        }
    }
    scene.mock_crowd = bots;
    // Up behind and beside your demigod (it stands at the right edge), looking out to the horizon.
    let eye = ground(g, base - f * 16. + l * 14.) + v3(0., 9., 0.);
    Cam {
        eye,
        at: eye + f * 40. - v3(0., 2.5, 0.),
        fov: 1.1,
        roll: 0.,
    }
}

/// The tools' `--crowd-look`: one of your demigods (BARRY) standing 30 m ahead, and before its
/// feet the tiny robots' shapes, 1.6 m tall, yours in front and theirs behind, all facing the
/// camera, which looks at them from `round` radians round, 8 m off. With `round` past 3, for
/// scale: they stand right beside its feet in one row, and the camera stands back to see it all.
fn crowd_lineup(g: &mut stompy_sim::Game, scene: &mut Scene, round: f32) -> Cam {
    let p = g.p();
    let (yaw, x, z) = (p.yaw, p.x, p.z);
    let (f, l) = (v3(yaw.sin(), 0., yaw.cos()), v3(yaw.cos(), 0., -yaw.sin()));
    let base = v3(x, 0., z) + f * 30.;
    if let Some(m) = stompy_sim::state::new_mech(g, Ch::Kestrel, 0, base.x, base.z, yaw + PI) {
        g.mechs[m].ai.still = true;
    }
    let scale = round > 3.;
    let round = if scale { 0. } else { round };
    let front = if scale { base } else { base - f * 5. };
    let mut bots = vec![];
    // Yours in front, theirs behind; all 1.6 m (the owner, 2026-12-01).
    let n = crate::models::CULTIST_SHAPES;
    for team in 0..2u8 {
        for k in 0..n {
            let at = if scale {
                base + l * (4. + (team as usize * n + k) as f32 * 1.)
            } else {
                front + l * ((k as f32 - (n as f32 - 1.) / 2.) * 1.15) + f * (team as f32 * 2.)
            };
            let y = g.ter.height(at.x, at.z);
            bots.push((v3(at.x, y, at.z), yaw + PI + round, k, team, 1.6));
        }
    }
    scene.mock_crowd = bots;
    if scale {
        let mid = base + l * 6.;
        let at = mid + v3(0., g.ter.height(mid.x, mid.z) + 4., 0.);
        return Cam {
            eye: at - f * 17. + v3(0., 0.5, 0.),
            at,
            fov: 1.0,
            roll: 0.,
        };
    }
    let look = yaw + PI + round;
    let at = front + v3(0., g.ter.height(front.x, front.z) + 1.6, 0.);
    Cam {
        eye: at + v3(look.sin() * 8., 1.2, look.cos() * 8.),
        at: at + v3(0., 1.2, 0.),
        fov: 1.0,
        roll: 0.,
    }
}

/// CITY TEST's first city broken here and there as a fight would leave it (`--city-wreck`):
/// on the middle ring, stacks dropped onto what's left and tops knocked off; on the outer, the
/// towers cut at their foot and homes flattened; shacks broken by the wall; the rubble left to
/// land.
fn wreck_test(g: &mut stompy_sim::Game) {
    use stompy_sim::bite::{self, Struck};
    use stompy_sim::{homes, wreck};
    let c = 0;
    for b in 0..g.cities[c].buildings.len() {
        let bd = &g.cities[c].buildings[b];
        if bd.kind != stompy_sim::print::Kind::Home {
            continue;
        }
        let (ring, gap, slot, n) = (bd.ring, bd.gap, bd.slot, bd.floors.len());
        match (ring, (gap + slot) % 3) {
            (0, 0) => wreck::give_way(g, c, b, n - 1, Some(bd.pos + v3(9., 4., 0.))),
            (1, 0) => {
                wreck::give_way(g, c, b, 0, None);
                wreck::give_way(g, c, b, 0, None);
            }
            (1, 1) => wreck::give_way(g, c, b, 2.min(n - 1), None),
            (2, _) if n > 4 => {
                for _ in 0..3 {
                    wreck::give_way(g, c, b, 0, None);
                }
            }
            (2, 0) => wreck::crumple(g, c, b),
            _ => {}
        }
    }
    // Shot up as weapons do it (`stompy_sim::bite`): a shell that knocks a plate out and pushes
    // in the ones by it, or only pushes it in; the temple badly hurt; a panel of the wall down.
    for b in 0..g.cities[c].buildings.len() {
        let bd = &g.cities[c].buildings[b];
        if bd.kind == stompy_sim::print::Kind::Temple {
            let (what, at) = (Struck::Temple { c, b }, bd.pos + v3(0., 5., 0.));
            let most = stompy_sim::print::TEMPLE_HP;
            bite::strike(g, what, at, v3(0., 0., -1.), most * 0.75, true, g.player);
            continue;
        }
        if bd.kind != stompy_sim::print::Kind::Home {
            continue;
        }
        let n = bd.floors.len();
        let hits: &[(usize, usize, bool)] = match (bd.ring, (bd.gap + bd.slot) % 3, n) {
            (0, 1, _) => &[(1, 1, true), (0, 5, false)],
            (0, 2, _) => &[(2, 0, false), (1, 4, false)],
            (1, 2, _) => &[
                (1, 1, true),
                (1, 4, true),
                (2, 2, true),
                (2, 3, true),
                (0, 6, false),
            ],
            (2, _, 5..) => &[
                (1, 1, true),
                (2, 0, true),
                (2, 1, true),
                (2, 3, true),
                (3, 2, false),
                (4, 1, true),
                (4, 2, true),
                (4, 9, true),
            ],
            (2, 1 | 2, _) => &[(1, 2, true), (0, 1, false)],
            _ => &[],
        };
        let burning = bd.slot % 3 != 2;
        for &(k, p, hole) in hits {
            if k >= n {
                continue;
            }
            let (st, _) = wreck::storey_at(g, c, b, k);
            let bd = &g.cities[c].buildings[b];
            let (l, out, _) = homes::panel(&st, p);
            let off = v3(0., 0.5 - (p % 3) as f32 * 0.4, 0.);
            let (at, dir) = (homes::world(bd, l + off), homes::world_dir(bd, out) * -1.);
            let dmg = if hole { 7. } else { 2.5 };
            bite::strike(
                g,
                Struck::Storey { c, b, k, p },
                at,
                dir,
                dmg,
                true,
                g.player,
            );
        }
        // Most of them burning still, the rest smouldering.
        let floors = &mut g.cities[c].buildings[b].floors;
        for f in floors.iter_mut().filter(|f| f.holes != 0) {
            f.burn = if burning { 1e3 } else { 0. };
        }
    }
    if let Some(n) = stompy_sim::sprawl::panel_of(stompy_sim::print::spoke_a(1.7)) {
        let mid = g.cities[c].pos + stompy_sim::sprawl::panel_mid(n);
        let out = v3(mid.x - g.cities[c].pos.x, 0., mid.z - g.cities[c].pos.z);
        wreck::break_wall(g, c, n, mid + out);
    }
    let mut s = 0;
    while s < g.cities[c].shacks.len() {
        if g.cities[c].shacks[s].seed.is_multiple_of(5) {
            wreck::break_shack(g, c, s, None);
        } else {
            s += 1;
        }
    }
    for _ in 0..240 {
        wreck::step(g, 1. / 60.);
    }
    for b in g.cities[c].buildings.iter_mut() {
        b.drop_t = 1e3;
    }
    // Long enough for the smoke to have built up.
    for _ in 0..300 {
        wreck::smoulder(g, 1. / 60.);
        stompy_sim::effects::step_particles(g, 1. / 60.);
        g.time += 1. / 60.;
    }
    g.events.clear();
}

/// A raid to look at (`--raid-look`, docs/specs/21-raids.md).
fn raid_look(g: &mut Game, k: usize) -> Option<Cam> {
    let far = 2;
    let you = g.player;
    g.raid_next = f32::INFINITY;
    if k == 2 {
        g.cities[1].flame.alarm = true;
        g.cities[1].flame.heat = 0.3;
        g.raid_look = f32::INFINITY;
        return None;
    }
    let (o, foes) = (g.cities[far].pos, g.cities[far].team);
    for m in g.mechs.iter_mut().filter(|m| m.team == foes) {
        (m.alive, m.gone) = (false, true);
    }
    let at = o + stompy_sim::city::yard_dir() * 19.5;
    let y = g.ter.height(at.x, at.z);
    g.seat = Seat::Mech;
    let m = &mut g.mechs[you];
    (m.x, m.y, m.z, m.yaw, m.pitch) = (at.x, y, at.z, 0., 0.1);
    m.ember = true;
    stompy_sim::gait::init_feet(&g.ter, &mut g.mechs[you]);
    g.cities[far].flame.heat = if k == 0 { 0.6 } else { 0. };
    (k == 0).then(|| Cam {
        eye: o + v3(-34., 15., -46.),
        at: o + v3(0., 8., -8.),
        fov: 0.9,
        roll: 0.,
    })
}

/// A fight for `--legend`: a tool at the sticks walks you at the nearest foe and jumps on it (or
/// punches it), over and over, while they all shoot, until you've brought down `1 + seed % 3` of
/// them that way. The foes come already worn down, or it would take minutes.
pub(super) fn legend_fight(g: &mut Game, seed: usize, how: usize) {
    use stompy_sim::deeds::Deed;
    let want = [Deed::Stomp, Deed::Punch, Deed::Shot, Deed::Light][how % 4];
    let punch = want == Deed::Punch;
    for go in 0..60u32 {
        let you = if punch {
            Ch::Puncher
        } else {
            MECH_ORDER[(seed + go as usize) % MECH_ORDER.len()]
        };
        let biomes = [Biome::Dusk, Biome::Ice, Biome::Dusk];
        start_free_play(
            g,
            biomes[seed % biomes.len()],
            TimeOfDay::Dusk,
            Weather::Clear,
            4,
            seed as u32 * 31 + go * 977 + 5,
            you,
            Diff::Normal,
            false,
        );
        for id in 1..g.mechs.len() {
            let worn = g.rng.range(0.15, 0.6);
            for hp in &mut g.mechs[id].hp {
                *hp *= worn;
            }
        }
        for _ in 0..60 * 60 {
            let Some(i) = tool_sticks(g, want) else {
                break;
            };
            stompy_sim::update::update(g, &i, 1. / 60.);
            if g.deeds.iter().filter(|d| d.deed == want).count() > seed % 3 {
                return;
            }
            if !g.p().alive {
                break;
            }
        }
        if g.deeds.iter().any(|d| d.deed == want) {
            return;
        }
    }
}
fn tool_sticks(g: &Game, want: stompy_sim::deeds::Deed) -> Option<Input> {
    use stompy_sim::deeds::Deed;
    let m = g.p();
    let far = |e: &Mech| hypot2(e.x - m.x, e.z - m.z);
    let foe = g
        .mechs
        .iter()
        .filter(|e| e.alive && e.team != m.team)
        .min_by(|a, b| far(a).total_cmp(&far(b)))?;
    let d = far(foe);
    let to = (foe.x - m.x).atan2(foe.z - m.z);
    let off = wrap(to - m.view_yaw());
    let level = (center_of(foe).y - g.eye.y).atan2(d);
    let mut i = Input {
        turn: clamp(wrap(to - m.yaw) * 3., -1., 1.),
        twist: clamp(off * 4., -1., 1.),
        pitch: clamp((level - m.pitch) * 4., -1., 1.),
        thr: if wrap(to - m.yaw).abs() < 0.8 {
            1.
        } else {
            0.2
        },
        ..Default::default()
    };
    if want == Deed::Punch {
        i.punch = g.punch_ready;
    } else if matches!(want, Deed::Shot | Deed::Light) {
        let on = off.abs() < 0.08;
        i.target =
            g.target.is_none_or(|t| !std::ptr::eq(&g.mechs[t], foe)) && g.frame.is_multiple_of(30);
        i.fusion = want == Deed::Light && on;
        i.ballistic = want == Deed::Shot && on;
        i.energy = i.ballistic && g.frame % 90 < 60;
        if d < 45. {
            i.thr = -0.4;
        }
    } else {
        // (held till it's full, and let go with a foe to come down on)
        let ready = m.jet.charge >= 0.98 && m.jet.on;
        i.jets = !m.air && d < 160. && !ready;
    }
    Some(i)
}
