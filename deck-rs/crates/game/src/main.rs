//! Stompy for the Steam Deck.
//!   stompy               fullscreen (the setting), the title screen
//!   --window             in a window; --size W H its size
//!   --free               straight into Free Play; --seed N its seed
//!   --shot N file.ppm    save frame N and exit; --skip S runs the sim S seconds first;
//!   --demo               the mech flies itself; --debug the readout; --screen NAME and --mech N open a menu;
//!   --watch              a camera outside, following your own mech (clips of it walking);
//!   --watch-from A       the same from A radians round from its nose (0 in front, 3.1 behind)
//!   --battle A F         straight into a battle: A allies on your side, F foes on theirs;
//!   --spectate           with it, watch it with the free camera (Free Play's WATCH);
//!   --follow-fight       and keep the camera on the fighting (X every frame)
//!   --cockpit-pose N     force what the cockpit shows: 0 cool, 1 hot, 2 critical, 3 off, 4 hurt;
//!                        5 on the faces, 11 and 12 a blink, 13 zoomed in
//!   --record N K dir     save frames N to N+K-1 as dir/0000.ppm and on, then exit (clips)
//!   --old-ground         play on the old height map, not the diggable ground; --ground-4m at 4 m;
//!                        --craters N blasts N craters ahead of you during the first seconds
//!   --zap S T            the energy trigger held from S seconds in for T; --pitch P the aim
//!                        pitched to P radians
//!   --hold X Y           the left stick held X left and Y ahead (-1 to 1) throughout; --dash S a
//!                        dash pressed S seconds into the --skip (docs/specs/15-dash.md)
//!   --place N            free play in place N (0 the desert, 1 the glacier, 2 volcanic, 3 forest);
//!                        --pit-cam watches the first of the --craters from above it
//!   --digger             free play as the digger (part 4 of docs/specs/09-ground.md);
//!                        --dig-dive dives it in and bores ahead through the --skip seconds;
//!                        --dig-walk walks it ahead; --dig-rev spins it up, holding LT;
//!                        --dig-curl S presses X (curl up, or stand up) S seconds into the --skip;
//!                        --dig-open X shows it X of the way stood up (0 a ball), standing still;
//!                        --dig-surf puts it in a bending tube underground at speed;
//!                        --dig-fast in a long straight one on the gyro, past its top speed;
//!                        --dig-air throws it 25 m up;
//!                        --dig-climb puts it at the foot of a trench's wall, climbing it;
//!                        --dig-fork puts it in a tunnel that forks left, riding up its left wall;
//!                        --tunnel R its tunnels R m in radius; --gentle bored gently
//!                        (DEVELOPER's TUNNEL SIZE, GENTLE BORE);
//!   --crowd-look A       a line-up of the tiny robots by a demigod's feet, looked at from A radians round;
//!   --tunnel-view N      as the digger, its camera underground: 0 above, 1 at 45, 2 behind (DEVELOPER's TUNNEL VIEW);
//!   --ore-look           as the digger, an ore pit dug 20 m from its camp, the camp watched from above;
//!                        --dig-view A looks at it from A radians round from its nose, 13 m off
//!   --print D F          the page a city prints for deed D (0 stomp, 1 the OOPS BUTTON, 2 punch, 3 shot,
//!                        4 lost, 5 nothing much), feeling F (0 devoted, 1 at ease, 2 afraid, 3
//!                        apathetic), by --mech N, to --print-foe N
//!   --tour               the demo; --tour-at K from its goal K (0 to 5; 6: the end);
//!                        with --dig-walk, in the digger
//!   --city               free play's CITY: your cities, their furnaces and surgeons, you up at
//!                        the first; --city-look with homes placed and printing, in BUILD;
//!                        --city-in stepped into the demigod nearest the gaze;
//!                        --surgeon-close a close look at the furnace and the surgeon from the side;
//!                        --wheel K the wheel held open on slice K; --city-full X held (the city's menus);
//!                        --build auto|place how the cities' buildings come (DEVELOPER's BUILDING)
//!   --factory N          free play's FACTORY TEST: 0 as it starts, 1 with a shop of each, 2 at top
//!                        speed, 3 with a pipe broken, 4 to 6 with something in hand, 7 a shop far out
//!   --city-test          free play's CITY TEST: one city of yours built out, you at its edge
//!   --stress             free play's STRESS TEST: the worst case (stompy_sim::stress), watched;
//!                        --report prints the frames' timings at the end (with --shot);
//!                        with --city-cam, a fixed camera instead of the free one
//!   --city-cam EX EY EZ AX AY AZ  a fixed camera from the first city's furnace's foot, at
//!                        (EX, EY, EZ) from it, looking at (AX, AY, AZ) from it
//!   --ground-test        measure the diggable ground (part 1 of docs/specs/09-ground.md), print, exit
//!   --dither N           the dither's cell for this run (0 off, 1, 2, 3); --detail N the models' (0 boxes, 1, 2)
//!   --punch-look         you as BARRY, a PURPLE PUNCHER coming for you, watched from the side;
//!                        --no-hud draws no HUD at all (shots and clips to show people)
//!   --pattern N          the dither's pattern (dither.rs: 0 the look, 1 to 6 to compare against it);
//!                        --dither-look a scene with everything it touches: sky, ground, fog, lit
//!                        demigods near and far, tiny robots, a crater, smoke dissolving
//! The last five are for the tools (tools/shot.sh): screenshots on a box with no display.
// Indexed loops over parallel arrays and long drawing signatures read better here than the alternatives.
// On Windows, no console window behind the game (a release build; a debug build keeps it for
// the tools' output).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![allow(
    clippy::needless_range_loop,
    clippy::too_many_arguments,
    clippy::neg_cmp_op_on_partial_ord
)]
mod anim;
mod app;
mod audio;
mod changes;
mod citygfx;
mod cityhud;
mod cockpit;
mod controls;
mod digcam;
mod dither;
mod dots;
mod font;
mod freecam;
mod gl;
mod godcam;
mod groundbench;
mod groundgfx;
mod hall;
mod hallway;
mod homecam;
mod hud;
mod legend;
mod look;
mod mesh;
mod models;
mod platform;
mod prints;
mod pupil;
mod ragdoll;
mod scene;
mod sprawlgfx;
mod striphud;
mod surface;

use app::{App, Args, Screen};

fn main() {
    let mut a = Args {
        print: None,
        print_foe: None,
        legend: None,
        legends: None,
        hall: None,
        hall_open: None,
        hall_walk: false,
        w: 1280,
        h: 800,
        fullscreen: None,
        free: false,
        seed: 0,
        shot: None,
        skip: 0.,
        demo: false,
        debug: false,
        screen: None,
        mech: None,
        dither: None,
        detail: None,
        record: None,
        watch: None,
        battle: None,
        spectate: false,
        follow: false,
        cockpit_pose: None,
        foe_near: None,
        old_ground: false,
        coarse_ground: false,
        craters: 0,
        place: None,
        pit_cam: false,
        digger: false,
        dig_dive: false,
        dig_walk: false,
        dig_rev: false,
        dig_surf: false,
        dig_fast: false,
        dig_air: false,
        dig_climb: false,
        tunnel_r: None,
        dig_fork: false,
        tunnel_view: None,
        gentle: false,
        build: None,
        hold: None,
        home: None,
        dash_at: None,
        zap: None,
        pitch: None,
        curl_at: None,
        dig_open: None,
        crowd_look: None,
        ore_look: false,
        mood_look: None,
        ore_bore: false,
        dig_view: None,
        pattern: None,
        dither_look: false,
        punch_look: false,
        no_hud: false,
        tour: None,
        city: false,
        city_look: false,
        city_test: false,
        factory: None,
        stress: false,
        report: false,
        city_plain: false,
        city_wreck: false,
        city_cam: None,
        city_in: false,
        city_dig: false,
        surgeon_close: false,
        wheel: None,
        city_full: false,
        raid_look: None,
        city_hole: false,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut it = args.iter();
    let num = |s: Option<&String>| s.and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--ground-obj" => {
                // A dug patch of the diggable ground as a Wavefront file (the tools), then exit.
                let path = it.next().cloned().unwrap_or("ground.obj".into());
                let cell = num(it.next()) as f32;
                groundbench::dump_obj(&path, if cell > 0. { cell } else { 4. });
                return;
            }
            "--ground-test" => {
                // The diggable ground's measurements (docs/specs/09-ground.md, part 1), then exit.
                for line in groundbench::run_and_save() {
                    println!("{line}");
                }
                return;
            }
            "--hall" => a.hall = Some([0; 4].map(|_| num(it.next()) as f32)),
            "--hall-walk" => a.hall_walk = true,
            "--hall-open" => a.hall_open = Some(num(it.next()) as usize),
            "--legends" => a.legends = it.next().map(Into::into),
            "--window" => a.fullscreen = Some(false),
            "--fullscreen" => a.fullscreen = Some(true),
            "--free" => a.free = true,
            "--old-ground" => a.old_ground = true,
            "--ground-4m" => a.coarse_ground = true,
            "--craters" => a.craters = num(it.next()) as usize,
            "--place" => a.place = Some(num(it.next()) as usize),
            "--pit-cam" => a.pit_cam = true,
            "--digger" => a.digger = true,
            "--dig-dive" => (a.digger, a.dig_dive) = (true, true),
            "--dig-walk" => (a.digger, a.dig_walk) = (true, true),
            "--dig-rev" => (a.digger, a.dig_rev) = (true, true),
            "--dig-surf" => (a.digger, a.dig_surf) = (true, true),
            "--dig-fast" => (a.digger, a.dig_fast) = (true, true),
            "--dig-air" => (a.digger, a.dig_air) = (true, true),
            "--dig-climb" => (a.digger, a.dig_climb) = (true, true),
            "--tunnel" => a.tunnel_r = it.next().and_then(|v| v.parse().ok()),
            "--gentle" => a.gentle = true,
            "--dig-fork" => (a.digger, a.dig_fork) = (true, true),
            "--tunnel-view" => a.tunnel_view = Some(num(it.next()) as usize),
            "--hold" => a.hold = Some((num(it.next()) as f32, num(it.next()) as f32)),
            "--zap" => a.zap = Some((num(it.next()) as f32, num(it.next()) as f32)),
            "--pitch" => a.pitch = Some(num(it.next()) as f32),
            "--dash" => a.dash_at = Some(num(it.next()) as f32),
            "--dig-curl" => (a.digger, a.curl_at) = (true, Some(num(it.next()) as f32)),
            "--dig-open" => (a.digger, a.dig_open) = (true, Some(num(it.next()) as f32)),
            "--build" => {
                use stompy_sim::print::Build;
                a.build = match it.next().map(|s| s.as_str()) {
                    Some("place") => Some(Build::Place),
                    _ => Some(Build::Auto),
                }
            }
            "--drive-measure" => {
                // How every demigod answers the stick (docs/specs/12), then exit.
                for line in stompy_sim::drive::table() {
                    println!("{line}");
                }
                return;
            }
            "--crowd-look" => a.crowd_look = Some(num(it.next()) as f32),
            "--ore-bore" => (a.digger, a.ore_bore, a.dig_dive) = (true, true, true),
            "--mood-look" => (a.city, a.mood_look) = (true, Some(num(it.next()) as usize)),
            "--ore-look" => (a.digger, a.ore_look) = (true, true),
            "--dig-view" => a.dig_view = Some(num(it.next()) as f32),
            "--demo" => a.demo = true,
            "--watch" => a.watch = Some(1.1),
            "--spectate" => a.spectate = true,
            "--follow-fight" => a.follow = true,
            "--cockpit-pose" => a.cockpit_pose = Some(num(it.next()) as u8),
            "--foe-near" => {
                let (k, d) = (num(it.next()) as usize, num(it.next()) as f32);
                a.foe_near = Some((k, d));
            }
            "--battle" => {
                let (al, fo) = (num(it.next()) as usize, num(it.next()) as usize);
                a.battle = Some((al, fo));
            }
            "--watch-from" => a.watch = Some(num(it.next()) as f32),
            "--debug" => a.debug = true,
            "--dither" => a.dither = Some(num(it.next()) as u32),
            "--pattern" => a.pattern = Some(num(it.next()) as usize),
            "--dither-look" => a.dither_look = true,
            "--punch-look" => a.punch_look = true,
            "--no-hud" => a.no_hud = true,
            "--home" => a.home = Some((num(it.next()) as f32, num(it.next()) as f32)),
            "--tour" => (a.free, a.tour) = (true, Some(0)),
            "--tour-at" => (a.free, a.tour) = (true, Some(num(it.next()) as usize)),
            "--city" => a.city = true,
            "--city-look" => (a.city, a.city_look) = (true, true),
            "--city-test" => a.city_test = true,
            "--factory" => a.factory = Some(num(it.next()) as usize),
            "--stress" => (a.free, a.stress) = (true, true),
            "--report" => a.report = true,
            "--city-plain" => (a.city_test, a.city_plain) = (true, true),
            "--city-wreck" => (a.city_test, a.city_wreck) = (true, true),
            "--city-cam" => {
                let mut v = [0f32; 6];
                for x in v.iter_mut() {
                    *x = num(it.next()) as f32;
                }
                a.city_cam = Some(v);
            }
            "--city-in" => (a.city, a.city_in) = (true, true),
            // 0: yours stamping the rival's flame out, from outside; 1: the same from inside, the
            // flame out and an ember aboard; 2: up at your surgeon with raiders at your other city.
            "--raid-look" => (a.city, a.raid_look) = (true, Some(num(it.next()) as usize)),
            // CITY TEST with holes dug under a few homes.
            "--city-hole" => (a.city_test, a.city_hole) = (true, true),
            "--city-dig" => (a.city, a.city_dig) = (true, true),
            "--wheel" => (a.city, a.wheel) = (true, Some(num(it.next()) as usize)),
            "--city-full" => (a.city, a.city_full) = (true, true),
            "--surgeon-close" => (a.city, a.city_look, a.surgeon_close) = (true, true, true),
            "--detail" => a.detail = Some(num(it.next()) as u8),
            "--seed" => a.seed = num(it.next()) as u32,
            "--skip" => a.skip = num(it.next()) as f32,
            "--mech" => a.mech = Some(num(it.next()) as usize),
            "--size" => {
                a.w = num(it.next()) as u32;
                a.h = num(it.next()) as u32;
            }
            "--shot" => {
                let n = num(it.next()) as u64;
                a.shot = it.next().map(|p| (n, p.clone()));
            }
            "--record" => {
                let (n, k) = (num(it.next()) as u64, num(it.next()) as u64);
                a.record = it.next().map(|p| (n, k, p.clone()));
            }
            "--screen" => {
                a.screen = match it.next().map(String::as_str) {
                    Some("main") => Some(Screen::Main),
                    Some("missions") => Some(Screen::Missions),
                    Some("free") => Some(Screen::Free),
                    Some("mech") => Some(Screen::Mech),
                    Some("settings") => Some(Screen::Settings),
                    Some("dev") => Some(Screen::Dev),
                    Some("changes") => Some(Screen::Changes),
                    _ => Some(Screen::Title),
                }
            }
            "--print" => {
                let (d, f) = (num(it.next()) as usize, num(it.next()) as usize);
                (a.print, a.screen) = (Some((d, f)), Some(Screen::Prints));
            }
            "--legend" => {
                a.legend = Some([0; 3].map(|_| num(it.next()) as usize));
                a.screen = Some(Screen::Prints);
            }
            "--print-foe" => a.print_foe = Some(num(it.next()) as usize),
            other => eprintln!("stompy: ignoring {other}"),
        }
    }
    match App::new(a) {
        Ok(mut app) => app.run(),
        Err(e) => {
            eprintln!("stompy: {e}");
            std::process::exit(1);
        }
    }
}
