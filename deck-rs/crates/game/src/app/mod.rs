//! The game around the sim: the screens (title, campaign, free play, mech pick,
//! settings, pause, debrief), the locked-60 loop with a fixed sim step, the
//! effects the sim asks for (sound, the cockpit voice, rumble), and the settings.
use crate::audio::Audio;
use crate::controls::*;
use crate::digcam::TunnelView;
use crate::freecam::FreeCam;
use crate::gl::Gl;
use crate::hud::*;
use crate::platform::Platform;
use crate::scene::{Cam, Scene};
use stompy_sim::data::names::*;
use stompy_sim::data::*;
use stompy_sim::geom::center_of;
use stompy_sim::math::*;
use stompy_sim::state::*;
use stompy_sim::update::update;
use stompy_sim::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// What's new since the last build you played, before the title (`changes`).
    Changes,
    Title,
    Main,
    Missions,
    Free,
    Mech,
    Settings,
    /// Developer mode's options (on by default while the game is being made).
    Dev,
    Play,
    Pause,
    Debrief,
    /// Every page a city can print (DEVELOPER's PRINTS, `--print`).
    Prints,
    /// Walking the Hall of Legends.
    Hall,
}
/// The hall's row on the main menu.
const HALL_ROW: usize = 3;
mod dev;
mod hall;
mod menus;
mod paper;
pub(crate) mod prefs;
mod tools;
pub use prefs::*;
pub use tools::Args;
use tools::*;

/// A line the cockpit voice will say, and when.
struct Line {
    at: f64,
    text: String,
    force: bool,
}
pub struct App {
    plat: Platform,
    gl: Gl,
    audio: Audio,
    scene: Scene,
    /// The free camera while watching a battle.
    cam: Option<FreeCam>,
    follow: bool,
    hud: Hud,
    g: Game,
    menu: Game,
    menu_ch: Option<Ch>,
    prefs: Prefs,
    raw: Raw,
    raw_was: Raw,
    screen: Screen,
    sel: usize,
    /// The page printed in dots, at the end of a battle (`paper`).
    paper: paper::Paper,
    /// What the Hall of Legends has, and whether this run adds to it (the tools' don't, but in
    /// a `--legends` of their own).
    hall: crate::hall::Hall,
    keeps: bool,
    /// You, in it.
    visit: Option<hall::Visit>,
    /// WHAT'S NEW: what came since you last played, and how far down it's scrolled.
    news: Vec<crate::changes::Change>,
    news_at: usize,
    t: f32,
    spin: f32,
    said: Vec<(String, f64)>,
    last_said: f64,
    queue: Vec<Line>,
    fps: f32,
    /// The sim's and the drawing's share of a frame, in ms, smoothed (the debug readout).
    sim_ms: f32,
    draw_ms: f32,
    /// `--report`: every frame's sim and drawing ms, and their worst, printed at the end.
    report: Option<Report>,
    debug: bool,
    demo: bool,
    shot: Option<(u64, String)>,
    record: Option<(u64, u64, String)>,
    watch: Option<f32>,
    frame: u64,
    quit: bool,
    tool_run: bool,
    /// Playing the demo (`stompy_sim::tour`).
    tour: bool,
    /// The ground test on the DEVELOPER screen: frames until it runs (so RUNNING shows first),
    /// and its lines once done.
    ground_wait: u8,
    ground_lines: Vec<String>,
    /// The DEVELOPER page open (an index into `dev::PAGES`), or the list of pages.
    dev_page: Option<usize>,
    /// Craters the tools asked for: when, where, how big.
    crater_plan: Vec<(f32, V3, f32)>,
    /// The tools' camera over the first crater.
    pit_cam: Option<V3>,
    /// The digger's camera.
    dig_cam: crate::digcam::DigCam,
    /// The view from a surgeon, while you're up at one.
    god_cam: crate::godcam::GodCam,
    /// The camera for what you're controlling (`Seat`) and the way it faces, for the sound; none
    /// in your demigod (the cockpit). `follow_seat` moves it every frame of play.
    view: Option<(Cam, f32)>,
    /// The tools' look at the digger from round it.
    dig_orbit: Option<f32>,
    /// The tools' `--tunnel-view`: the digger's camera as DEVELOPER's TUNNEL VIEW says.
    tool_view: Option<TunnelView>,
    /// The tools' look at the tiny robots (`--crowd-look`).
    crowd_cam: Option<Cam>,
    /// No HUD at all (`--no-hud`).
    no_hud: bool,
    /// X held up at a surgeon (the city, all of it); and the tools' `--wheel K`, `--city-full`.
    city_held: bool,
    tool_wheel: Option<usize>,
    /// The energy trigger held (tools: `--zap`).
    tool_zap: bool,
    tool_city: bool,
    /// The tools' dive (`--dig-dive`): it keeps boring, full ahead, through the shot; and
    /// `--dig-walk` and `--dig-rev`, held through it too.
    dig_hold: bool,
    dig_walk: bool,
    /// The left stick held this way, sideways and ahead (tools' `--hold`).
    pub(super) hold: Option<(f32, f32)>,
    /// The view at home, and the tools' `--home`.
    home_cam: crate::homecam::HomeCam,
    pub(super) home_look: Option<(f32, f32)>,
    /// The tools' lean while curled and driven ahead (`--dig-fork`: up its left wall).
    pub(crate) dig_lean: f32,
    dig_rev: bool,
    /// The tools' `--dig-open`: the digger held this far stood up, standing still (its pose).
    pub(super) dig_open: Option<f32>,
}

/// The version, and which build: the CI run's number and the commit it was built from
/// (`tools/build-release.sh` sets them), or LOCAL for a build on your own machine.
pub fn version() -> String {
    let v = env!("CARGO_PKG_VERSION");
    match (option_env!("STOMPY_RUN"), option_env!("STOMPY_BUILD")) {
        (Some(run), Some(sha)) if !run.is_empty() => {
            format!("{v}  BUILD {run}  {}", sha.to_uppercase())
        }
        (_, Some(sha)) if !sha.is_empty() => format!("{v}  {}", sha.to_uppercase()),
        _ => format!("{v}  LOCAL"),
    }
}

// --- the sim's events, carried out -------------------------------------------------------------------
impl App {
    fn say(&mut self, text: String, force: bool) {
        let now = self.plat.now();
        let last = self.said.iter().find(|(t, _)| *t == text).map(|s| s.1);
        // Each line at most every 6 s, and never on top of another.
        if !force && (last.is_some_and(|t| now - t < 6.) || now - self.last_said < 1.2) {
            return;
        }
        self.said.retain(|(t, _)| *t != text);
        self.said.push((text.clone(), now));
        self.last_said = now;
        let warn = text.starts_with("Warning");
        effects_msg(&mut self.g, &text, warn);
        self.audio.chirp();
    }
    fn events(&mut self) {
        let now = self.plat.now();
        for e in std::mem::take(&mut self.g.events) {
            match e {
                Event::Say { line, force, delay } => {
                    if delay > 0. {
                        self.queue.push(Line {
                            at: now + delay as f64 / 1000.,
                            text: line,
                            force,
                        });
                    } else {
                        self.say(line, force);
                    }
                }
                Event::Sfx { sfx, at } => self.audio.sfx(sfx, at),
                Event::Thump {
                    bass,
                    duck,
                    haptic,
                    at,
                } => {
                    self.audio.thump(bass, duck, at);
                    if haptic > 2. && self.prefs.rumble {
                        // The low motor from the bass, the high from the haptic column, for its milliseconds.
                        self.plat.rumble(
                            clamp(bass, 0., 1.),
                            clamp(haptic / 100., 0., 1.) * 0.6,
                            haptic as u32,
                        );
                    }
                }
                Event::FusionSound { on, p } => self.audio.fusion(on, p),
            }
        }
        let due: Vec<Line> = {
            let (due, keep): (Vec<Line>, Vec<Line>) = std::mem::take(&mut self.queue)
                .into_iter()
                .partition(|l| l.at <= now);
            self.queue = keep;
            due
        };
        for l in due {
            self.say(l.text, l.force);
        }
    }
}
fn effects_msg(g: &mut Game, text: &str, warn: bool) {
    stompy_sim::effects::msg(g, text, warn);
}

// --- the screens --------------------------------------------------------------------------------------
fn unlocked(p: &Prefs, ch: Ch) -> bool {
    p.dev || chassis(ch).unlock <= p.cleared
}
/// A mission can be picked: developer mode opens them all.
fn mission_open(p: &Prefs, i: usize) -> bool {
    p.dev || i as u32 <= p.cleared
}
impl App {
    fn click(&mut self) {
        self.audio.click();
        if self.prefs.rumble {
            self.plat.rumble(0.3, 0., 30);
        }
    }
    /// Free Play's PUNCHERS ONLY, which is developer mode's.
    fn punchers_only(&self) -> bool {
        self.prefs.dev && self.prefs.punchers && !self.digging()
    }
    /// In developer mode, which build this is, bottom right of the title and main menu, so a note
    /// from the Deck can name it.
    fn version_line(&mut self, w: f32, h: f32, s: f32) {
        if self.prefs.dev {
            let v = version();
            let x = w - 40. * s - Hud::text_w(1.8 * s, &v);
            self.hud.text(x, h - 40. * s, 1.8 * s, &v, DIM);
        }
    }
    /// Free Play's DIGGER, developer mode's too: you play the digger, not a mech.
    fn digging(&self) -> bool {
        self.prefs.dev
            && self.prefs.digger
            && !self.prefs.watch
            && !self.city_testing()
            && !self.factory_testing()
            && !self.stress_testing()
    }
    /// Free Play's CITY, developer mode's too: your cities and their surgeons.
    fn city_on(&self) -> bool {
        self.prefs.dev
            && self.prefs.city
            && !self.prefs.watch
            && !self.digging()
            && !self.city_testing()
            && !self.factory_testing()
            && !self.stress_testing()
    }
    /// Free Play's CITY TEST, developer mode's: one city built out, you at its edge.
    fn city_testing(&self) -> bool {
        self.prefs.dev
            && self.prefs.city_test
            && !self.prefs.watch
            && !self.stress_testing()
            && !self.factory_testing()
    }
    /// Free Play's FACTORY TEST, developer mode's: one city you lay out yourself
    /// (docs/specs/27-the-factory-city.md).
    fn factory_testing(&self) -> bool {
        self.prefs.dev && self.prefs.factory && !self.prefs.watch && !self.stress_testing()
    }
    /// Free Play's STRESS TEST, developer mode's: the worst case, watched (`stompy_sim::stress`).
    fn stress_testing(&self) -> bool {
        self.prefs.dev && self.prefs.stress
    }
    /// Developer mode's options, applied to this run (never to a tools run, whose flags rule).
    fn apply_dev(&mut self) {
        if self.tool_run {
            return;
        }
        let (p, on) = (&self.prefs, self.prefs.dev);
        self.g.build = build_of(p);
        self.g.no_dash = p.dev && p.dev_no_dash;
        self.g.stroll.allow = self.outside();
        self.g.dig_opts.free = !(p.dev && p.dev_facing);
        self.g.dig_opts.climb = !(p.dev && p.dev_no_climb);
        self.debug = on && p.dev_readout;
        self.demo = on && p.dev_demo;
        self.watch = if on {
            DEV_CAMERAS[p.dev_camera].1
        } else {
            None
        };
        self.scene.detail = if on { p.dev_detail } else { 2 };
        self.scene.cockpit_pose = if on { p.dev_pose } else { None };
        self.scene.pattern = if on { p.dev_pattern } else { 0 };
    }
    /// Whether the view comes out of your demigod at home (docs/specs/30-outside-at-home.md):
    /// not in the demo, which says what to do from the cockpit, nor when it flies itself.
    fn outside(&self) -> bool {
        let p = &self.prefs;
        !self.tour && !(p.dev && (p.dev_home_in || p.dev_demo))
    }
    fn start(&mut self) {
        // The diggable ground, unless developer mode asks for the old one.
        self.g.grid_ground = !(self.prefs.dev && self.prefs.dev_old_ground);
        // 2 m unless developer mode asks for 4.
        self.g.grid_fine = !self.prefs.dev || self.prefs.dev_fine_ground;
        // The cities build themselves, unless developer mode asks for placing.
        self.g.build = build_of(&self.prefs);
        // The dash, unless developer mode turns it off.
        self.g.no_dash = self.prefs.dev && self.prefs.dev_no_dash;
        self.g.stroll.allow = self.outside();
        // The digger's tunnels as they are, unless developer mode asks to try others.
        let p = &self.prefs;
        self.g.dig_opts = if p.dev {
            stompy_sim::digger::DigOpts {
                tunnel_r: stompy_sim::digger::TUNNEL_SIZES[p.dev_tunnel],
                gentle: p.dev_gentle,
                free: !p.dev_facing,
                climb: !p.dev_no_climb,
            }
        } else {
            Default::default()
        };
        let seed = match self.prefs.dev_seed {
            n if self.prefs.dev && n > 0 => n,
            _ => (self.plat.now() * 7919.) as u32 + 13,
        };
        self.g.reduced_motion = self.prefs.reduced_motion;
        // (the factory test has nobody to fight)
        let foes = if self.factory_testing() {
            0
        } else {
            self.prefs.foes
        };
        match self.prefs.mission {
            _ if self.tour => stompy_sim::tour::start(&mut self.g, false),
            Some(m) => start_mission(&mut self.g, m, self.prefs.chassis, self.prefs.diff, false),
            None if self.stress_testing() => stompy_sim::stress::start(
                &mut self.g,
                self.prefs.biome,
                self.prefs.time,
                seed,
                self.prefs.chassis,
                self.prefs.diff,
            ),
            None if self.punchers_only() => {
                let allies = if self.prefs.watch && self.prefs.allies == 0 {
                    self.prefs.foes
                } else {
                    self.prefs.allies
                };
                start_punchers_only(
                    &mut self.g,
                    self.prefs.biome,
                    self.prefs.time,
                    allies,
                    self.prefs.foes,
                    seed,
                    self.prefs.diff,
                    false,
                );
                if self.prefs.watch {
                    spectate(&mut self.g);
                }
            }
            None if self.prefs.watch || self.prefs.allies > 0 || self.prefs.foes > 8 => {
                // Watching needs two sides: no allies chosen means as many as the enemies.
                let allies = if self.prefs.watch && self.prefs.allies == 0 {
                    self.prefs.foes
                } else {
                    self.prefs.allies
                };
                start_battle(
                    &mut self.g,
                    self.prefs.biome,
                    self.prefs.time,
                    allies,
                    self.prefs.foes,
                    seed,
                    self.prefs.chassis,
                    self.prefs.diff,
                    false,
                );
                if self.prefs.watch {
                    spectate(&mut self.g);
                }
            }
            None => start_free_play(
                &mut self.g,
                self.prefs.biome,
                self.prefs.time,
                Weather::Clear,
                foes,
                seed,
                self.prefs.chassis,
                self.prefs.diff,
                false,
            ),
        }
        if self.prefs.mission.is_none() && !self.tour && self.digging() {
            dig_mode(&mut self.g);
        }
        if self.prefs.mission.is_none() && !self.tour && self.city_on() {
            city_mode(&mut self.g);
        }
        if self.prefs.mission.is_none() && !self.tour && self.city_testing() {
            city_test(&mut self.g);
        }
        if self.prefs.mission.is_none() && !self.tour && self.factory_testing() {
            stompy_sim::state::factory_test(&mut self.g);
        }
        self.god_cam.reset();
        if self.prefs.dev && !self.tour && !self.g.watching() {
            if let Some(k) = self.prefs.dev_foe {
                place_foe(&mut self.g, k, self.prefs.dev_foe_dist);
            }
            if self.prefs.dev_pose == Some(13) {
                self.g.zoom = true;
            }
        }
        self.cam = self.g.watching().then(|| FreeCam::new(&self.g));
        self.screen = Screen::Play;
        self.plat.relative_mouse(true);
    }
    /// The camera for what you're controlling, this frame: the free camera watching, the
    /// digger's (or the tools' orbit round it), the crane's; none in your demigod. The ones not
    /// in use start afresh next time.
    fn follow_seat(&mut self, dt: f32) {
        if !self.g.digging() {
            self.dig_cam = Default::default();
        }
        let view = self.tool_view.unwrap_or(if self.prefs.dev {
            TunnelView::ALL[self.prefs.dev_tunnel_view]
        } else {
            TunnelView::Above
        });
        self.dig_cam.view = view;
        self.scene.tunnel_low = view == TunnelView::Behind;
        if self.g.surgeon().is_none() {
            self.god_cam.reset();
        }
        self.view = match self.g.seat {
            Seat::Watch => self.cam.as_ref().map(|c| {
                let cam = Cam {
                    eye: c.pos,
                    at: c.pos + c.dir(),
                    fov: self.prefs.fov * PI / 180.,
                    roll: 0.,
                };
                (cam, c.yaw)
            }),
            Seat::Digger => match (&self.g.digger, self.dig_orbit) {
                (Some(d), Some(a)) => {
                    let y = d.heading + a;
                    let cam = Cam {
                        eye: d.pos + v3(y.sin() * 13., 3.5, y.cos() * 13.),
                        at: d.pos - v3(0., 0.8, 0.),
                        fov: 0.9,
                        roll: 0.,
                    };
                    Some((cam, self.dig_cam.yaw()))
                }
                (Some(d), None) => {
                    let cam = self.dig_cam.update(&self.g, d, dt);
                    Some((cam, self.dig_cam.yaw()))
                }
                (None, _) => None,
            },
            Seat::Surgeon(c) => Some((self.god_cam.update(&self.g, c, dt), self.god_cam.yaw())),
            Seat::Mech => {
                let cam = self.home_cam.update(&self.g, dt);
                cam.map(|c| (c, self.g.stroll.yaw))
            }
        };
        // (you only see through what's built from out here)
        self.scene.see_through =
            (self.g.seat == Seat::Mech && self.view.is_some()).then(|| self.g.p().pos());
    }
    fn resume(&mut self) {
        self.screen = Screen::Play;
        self.plat.relative_mouse(true);
    }
}

// --- the loop -------------------------------------------------------------------------------------------
impl App {
    pub fn new(a: Args) -> Result<App, String> {
        let mut prefs = Prefs::load();
        if let Some(f) = a.fullscreen {
            prefs.fullscreen = f;
        }
        // What's new since the last build played (all of it when the tools ask for the screen).
        let all = crate::changes::baked();
        let news = if a.screen == Some(Screen::Changes) {
            all.clone()
        } else {
            crate::changes::unseen(&all, &prefs.seen_changes).to_vec()
        };
        let screen = a.screen.unwrap_or(if prefs.dev && !news.is_empty() {
            Screen::Changes
        } else {
            Screen::Title
        });
        let plat = Platform::new(a.w, a.h, prefs.fullscreen)?;
        let gl = Gl::new(plat.gl())?;
        let audio = Audio::new(&plat.sdl, prefs.volume);
        let scene = Scene::new(&gl);
        let tool_run = a.shot.is_some() || a.record.is_some();
        let legends = a.legends.clone();
        let keeps = legends.is_some() || !tool_run;
        let legends = legends.unwrap_or_else(|| config_dir().join("legends"));
        let mut app = App {
            paper: Default::default(),
            hall: crate::hall::Hall::load(&legends),
            keeps,
            visit: None,
            plat,
            gl,
            audio,
            scene,
            hud: Hud::default(),
            g: Game::new(1),
            menu: Game::new(5),
            menu_ch: None,
            cam: None,
            follow: a.follow,
            prefs,
            raw: Raw::default(),
            raw_was: Raw::default(),
            screen,
            sel: 0,
            news,
            news_at: 0,
            t: 0.,
            spin: 0.,
            said: vec![],
            last_said: -10.,
            queue: vec![],
            fps: 60.,
            sim_ms: 0.,
            draw_ms: 0.,
            report: a.report.then(Report::default),
            debug: a.debug,
            demo: a.demo,
            tool_run,
            tour: false,
            shot: a.shot.clone(),
            record: a.record.clone(),
            watch: a.watch,
            frame: 0,
            quit: false,
            ground_wait: 0,
            ground_lines: crate::groundbench::last(),
            dev_page: None,
            crater_plan: vec![],
            pit_cam: None,
            dig_cam: Default::default(),
            god_cam: Default::default(),
            view: None,
            dig_orbit: None,
            tool_view: None,
            crowd_cam: None,
            no_hud: false,
            city_held: false,
            tool_wheel: None,
            tool_zap: false,
            tool_city: false,
            dig_hold: false,
            dig_walk: false,
            hold: None,
            home_cam: Default::default(),
            home_look: None,
            dig_lean: 0.,
            dig_rev: false,
            dig_open: None,
        };
        if let Some((d, f)) = a.print {
            app.prefs.chassis = MECH_ORDER[a.mech.unwrap_or(0) % MECH_ORDER.len()];
            app.show_print(
                d,
                f,
                MECH_ORDER[a.print_foe.unwrap_or(1) % MECH_ORDER.len()],
            );
        }
        if let Some([seed, how, feeling]) = a.legend {
            tools::legend_fight(&mut app.g, seed, how);
            app.show_legend(feeling);
        }
        let hall = a.hall;
        let (open, walks) = (a.hall_open, a.hall_walk);
        tools::apply(&mut app, a);
        if let Some(at) = hall {
            app.tool_hall(at, open, walks);
        }
        Ok(app)
    }
    pub fn run(&mut self) {
        let mut last = self.plat.now();
        let mut acc = 0.;
        const STEP: f64 = 1. / 60.;
        while !self.quit {
            self.raw_was = self.raw.clone();
            if !self.plat.poll(&mut self.raw) {
                break;
            }
            let (w, h) = self.plat.size();
            let now = self.plat.now();
            // A hitch never becomes a leap; a tools run ticks one step a frame, however slow.
            let dt = if self.tool_run {
                STEP
            } else {
                (now - last).min(0.1)
            };
            last = now;
            self.fps += ((1. / dt.max(1e-4)) as f32 - self.fps) * 0.05;
            let mut m = to_menu(&self.raw, &self.raw_was);
            if m.debug {
                self.debug = !self.debug;
                if self.prefs.dev {
                    self.prefs.dev_readout = self.debug;
                }
            }
            if self.screen == Screen::Play {
                if take_pause(&mut m) {
                    (self.screen, self.sel) = (Screen::Pause, 0);
                    self.plat.relative_mouse(false);
                    // (every way out of a battle but its end is from here)
                    self.bank();
                }
                let mut i = to_input(&self.raw, &self.prefs.controls(), dt as f32);
                if let Some(c) = &mut self.cam {
                    // Watching: the controls fly the camera; the parked mech does nothing.
                    i.target |= self.follow;
                    c.fly(&self.g, &i, dt as f32);
                    i = Input::default();
                } else if self.demo {
                    demo_pilot(&mut self.g, &mut i);
                }
                if let Some(k) = self.tool_wheel {
                    let n = self
                        .g
                        .surgeon()
                        .map_or(stompy_sim::wheel::SLICES.len(), |c| {
                            stompy_sim::wheel::slices(&self.g, c).len()
                        });
                    let a = k as f32 * std::f32::consts::TAU / n as f32;
                    // (open first, then pointed)
                    let up = self.g.surgeon().map(|c| &self.g.cities[c].surgeon);
                    i.wheel = true;
                    if up.is_some_and(|s| s.wheel) {
                        (i.px, i.py) = (a.sin(), a.cos());
                    }
                }
                i.energy |= self.tool_zap;
                i.city |= self.tool_city;
                self.city_held = i.city;
                if self.dig_hold {
                    (i.energy, i.thr) = (true, 1.);
                }
                if self.dig_walk {
                    (i.thr, i.turn) = (
                        1.,
                        if self.g.digger.as_ref().is_some_and(|d| d.ball) {
                            self.dig_lean
                        } else {
                            0.15
                        },
                    );
                }
                if let Some((x, y)) = self.hold {
                    (i.turn, i.thr) = (x, y);
                }
                if let Some((round, down)) = self.home_look {
                    self.g.stroll.yaw = self.g.p().yaw + round;
                    self.g.stroll.tilt = down;
                }
                i.missile |= self.dig_rev;
                if zoom_pressed(&self.raw) && self.g.surgeon().is_none() {
                    self.g.zoom = !self.g.zoom;
                }
                let now_t = self.g.time;
                for (_, at, r) in self.crater_plan.iter().filter(|c| c.0 <= now_t) {
                    // Its depth is under the ground where it was planned.
                    let at = v3(at.x, self.g.ter.height(at.x, at.z) + at.y, at.z);
                    stompy_sim::dig::crater(&mut self.g, at, *r);
                }
                self.crater_plan.retain(|c| c.0 > now_t);
                acc += dt;
                let mut n = 0;
                let t_sim = self.plat.now();
                // A fixed 1/60 step, up to four after a hitch; presses count on the first step only.
                while acc >= STEP && n < 4 {
                    update(&mut self.g, &i, STEP as f32);
                    if let (Some(x), Some(d)) = (self.dig_open, self.g.digger.as_mut()) {
                        d.open = x;
                    }
                    acc -= STEP;
                    n += 1;
                    (
                        i.punch,
                        i.target,
                        i.stop,
                        i.missile_tap,
                        i.twist_by,
                        i.pitch_by,
                    ) = (false, false, false, false, 0., 0.);
                    (i.up, i.next_city, i.place, i.flick) = (false, false, false, 0);
                    i.view = false;
                }
                if n > 0 {
                    let ms = ((self.plat.now() - t_sim) * 1e3 / n as f64) as f32;
                    self.sim_ms += (ms - self.sim_ms) * 0.1;
                    if let Some(r) = self.report.as_mut() {
                        r.sim.push(ms);
                    }
                }
                self.follow_seat(dt as f32);
                let p = self.g.p();
                match &self.view {
                    Some((c, yaw)) => self.audio.listener(c.eye, *yaw),
                    None => self.audio.listener(self.g.eye, p.view_yaw()),
                }
                if p.jet.charge > 0. && self.prefs.rumble && !self.g.away() {
                    let c = p.jet.charge;
                    self.plat.rumble(0.15 * c, 0.1, 40); // charging the jets hums in the hands
                }
                if self.g.state == State::Debrief {
                    self.over();
                    if self.g.won && !self.tour {
                        if let Some(mi) = self.prefs.mission {
                            if mi as u32 + 1 > self.prefs.cleared {
                                self.prefs.cleared = mi as u32 + 1;
                                if !self.tool_run {
                                    self.prefs.save();
                                }
                            }
                        }
                    }
                }
                self.events();
            } else {
                acc = 0.;
                self.g.events.clear();
            }
            let in_match = matches!(self.screen, Screen::Play | Screen::Pause | Screen::Debrief);
            self.audio.tick(if in_match { Some(&self.g) } else { None });
            self.hud.begin(w, h);
            self.scene.cell = self.prefs.dither;
            if self.screen == Screen::Hall {
                self.draw_hall(&m, dt as f32, w, h);
                m = MenuPress::default(); // (used up)
            } else if matches!(self.screen, Screen::Debrief | Screen::Prints) {
                self.draw_paper(dt as f32, w, h);
            } else if in_match {
                let pit = self.pit_cam.map(|c| {
                    let y = self
                        .g
                        .ter
                        .height(c.x + 30., c.z + 30.)
                        .max(self.g.ter.height(c.x, c.z));
                    Cam {
                        eye: v3(c.x + 24., y + 26., c.z + 24.),
                        at: v3(c.x, y - 14., c.z),
                        fov: 1.0,
                        roll: 0.,
                    }
                });
                // Watching, the free camera; else a tool's look, then what you're controlling's,
                // then developer mode's camera outside your demigod; none, its cockpit.
                let seat = self.view.map(|v| v.0);
                let free = seat
                    .filter(|_| self.g.watching())
                    .or(pit)
                    .or(self.crowd_cam)
                    .or(seat);
                let cam = free.or(self.watch.map(|from| {
                    let p = self.g.p();
                    let (a, r, up) = (p.yaw + from, 24. * p.ch.scale, 5.5 * p.ch.scale);
                    let at = v3(p.x, p.y + up, p.z);
                    Cam {
                        eye: at + v3(a.sin() * r, 2.5, a.cos() * r),
                        at,
                        fov: 0.8,
                        roll: 0.,
                    }
                }));
                let t_draw = self.plat.now();
                let vp =
                    self.scene
                        .render(&mut self.gl, &self.g, self.prefs.fov, w, h, cam.as_ref());
                let ms = ((self.plat.now() - t_draw) * 1e3) as f32;
                self.draw_ms += (ms - self.draw_ms) * 0.1;
                if let Some(r) = self.report.as_mut() {
                    r.draw.push(ms);
                    (r.draws, r.tris) = (self.gl.draws, self.gl.tris);
                }
                let o = HudOpts {
                    scale: self.prefs.hud_scale,
                    debug: self.debug,
                    fps: self.fps,
                    draws: self.gl.draws,
                    tris: self.gl.tris,
                    sim_ms: self.sim_ms,
                    draw_ms: self.draw_ms,
                    pad: self.plat.has_pad(),
                    city: self.city_held,
                    outside: self.g.seat == Seat::Mech && self.view.is_some(),
                    iris: crate::homecam::iris(&self.g),
                };
                if !self.no_hud {
                    draw_hud(&mut self.hud, &mut self.gl, &self.g, &vp, &o);
                }
            } else {
                // The menu's turntable: the chosen mech on the desert, turning.
                let ch = if self.screen == Screen::Mech {
                    MECH_ORDER[self.sel]
                } else if self.screen == Screen::Free && self.punchers_only() {
                    Ch::Puncher
                } else {
                    self.prefs.chassis
                };
                if self.menu_ch != Some(ch) {
                    start_free_play(
                        &mut self.menu,
                        Biome::Dusk,
                        TimeOfDay::Dusk,
                        Weather::Clear,
                        0,
                        5,
                        ch,
                        Diff::Normal,
                        false,
                    );
                    self.menu_ch = Some(ch);
                }
                self.spin += dt as f32 * 0.35;
                update(&mut self.menu, &Input::default(), 1. / 60.);
                self.menu.events.clear();
                let spin = self.spin;
                let pm = self.menu.pm();
                pm.yaw = spin;
                pm.twist = (spin * 0.7).sin() * 0.3;
                self.scene.turntable(
                    &mut self.gl,
                    &self.menu,
                    w,
                    h,
                    if self.screen == Screen::Mech { 0. } else { -1. },
                );
            }
            if self.screen != Screen::Play {
                self.screens(&m, dt as f32);
            }
            self.hud.flush(&mut self.gl, 1.);
            self.plat.swap();
            self.frame += 1;
            if let Some((n, k, dir)) = &self.record {
                if self.frame >= *n {
                    let px = self.gl.read_pixels(w, h);
                    let _ = std::fs::create_dir_all(dir);
                    save_ppm(&format!("{dir}/{:04}.ppm", self.frame - n), w, h, &px);
                    if self.frame + 1 >= n + k {
                        break;
                    }
                }
            }
            if let Some((n, path)) = &self.shot {
                if self.frame >= *n {
                    let px = self.gl.read_pixels(w, h);
                    save_ppm(path, w, h, &px);
                    if let Some(r) = &self.report {
                        println!("{}", r.line(&self.g));
                    }
                    break;
                }
            }
        }
        self.bank();
        if !self.tool_run {
            self.prefs.save();
        }
    }
}

/// How the cities' buildings come (docs/specs/13-furnace-and-surgeon.md): by themselves, unless
/// developer mode asks for placing (DEVELOPER's BUILDING).
fn build_of(p: &Prefs) -> stompy_sim::print::Build {
    if p.dev && p.dev_place {
        stompy_sim::print::Build::Place
    } else {
        stompy_sim::print::Build::Auto
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_version_names_the_build() {
        let v = version();
        assert!(v.starts_with(env!("CARGO_PKG_VERSION")), "{v}");
        assert_eq!(v, v.to_uppercase(), "the HUD font is capitals");
    }
    #[test]
    fn free_play_numbers_step_through_their_lists() {
        assert_eq!(step_in(&FOE_STEPS, 8, 1), 16);
        assert_eq!(step_in(&FOE_STEPS, 16, -1), 8);
        assert_eq!(step_in(&FOE_STEPS, 128, 1), 128);
        assert_eq!(step_in(&ALLY_STEPS, 0, -1), 0);
        assert_eq!(step_in(&ALLY_STEPS, 10, 1), 32); // an odd saved number snaps onto the list
    }
    #[test]
    fn developer_mode_is_the_default_and_opens_everything() {
        let p = Prefs::default();
        assert!(p.dev, "on by default while the game is being made");
        assert_eq!(p.cleared, 0);
        for ch in Ch::ALL {
            assert!(unlocked(&p, *ch), "{ch:?}");
        }
        assert!((0..MISSIONS.len()).all(|i| mission_open(&p, i)));
        // Off, the campaign's locks are back.
        let off = Prefs { dev: false, ..p };
        assert!(mission_open(&off, 0) && !mission_open(&off, 1));
        assert!(Ch::ALL.iter().any(|ch| !unlocked(&off, *ch)));
    }
    #[test]
    fn developer_options_are_saved_and_read_back() {
        let p = Prefs {
            dev: false,
            dev_readout: true,
            dev_detail: 1,
            dev_demo: true,
            dev_camera: 2,
            dev_pose: Some(13),
            dev_foe: Some(5),
            dev_foe_dist: 60.,
            dev_seed: 42,
            ..Prefs::default()
        };
        let q = Prefs::parse(&p.text());
        assert!(!q.dev && q.dev_readout && q.dev_demo);
        assert_eq!(
            (
                q.dev_detail,
                q.dev_camera,
                q.dev_pose,
                q.dev_foe,
                q.dev_seed
            ),
            (1, 2, Some(13), Some(5), 42)
        );
        assert_eq!(q.dev_foe_dist, 60.);
        let none = Prefs::parse(&Prefs::default().text());
        assert!(none.dev && none.dev_pose.is_none() && none.dev_foe.is_none());
        // An old settings file without the developer lines: developer mode on.
        assert!(Prefs::parse("fov=70\n").dev);
    }
    #[test]
    fn the_last_change_seen_is_kept_with_the_settings() {
        let hash = "14badbd6ab320a23ef513e7108c73c892fe8c6e4";
        let p = Prefs {
            seen_changes: hash.into(),
            ..Prefs::default()
        };
        assert_eq!(Prefs::parse(&p.text()).seen_changes, hash);
        assert_eq!(
            Prefs::parse("fov=70\n").seen_changes,
            "",
            "nothing seen yet"
        );
    }
}

/// The frames' timings for `--report`: each frame's sim and drawing ms, and the last frame's
/// draws and triangles.
#[derive(Default)]
struct Report {
    sim: Vec<f32>,
    draw: Vec<f32>,
    draws: usize,
    tris: usize,
}
impl Report {
    /// One line: the mean and the worst of each, past the first second (building meshes), and
    /// what was in the world at the end.
    fn line(&self, g: &Game) -> String {
        let stat = |v: &[f32]| {
            let v = if v.len() > 90 { &v[60..] } else { v };
            let mean = v.iter().sum::<f32>() / v.len().max(1) as f32;
            (mean, v.iter().cloned().fold(0., f32::max))
        };
        let ((sm, sw), (dm, dw)) = (stat(&self.sim), stat(&self.draw));
        let burning: usize = g
            .cities
            .iter()
            .flat_map(|c| c.buildings.iter())
            .flat_map(|b| b.floors.iter())
            .filter(|f| f.burn > 0. && f.holes != 0)
            .count();
        format!(
            "report: {} frames  sim {sm:.2} ms (worst {sw:.2})  draw {dm:.2} ms (worst {dw:.2})  \
             {} draws  {}k tris  {} demigods  {} robots  {} particles  {} storeys burning",
            self.draw.len(),
            self.draws,
            self.tris / 1000,
            g.mechs.iter().filter(|m| m.alive).count(),
            g.crowd.bots.len(),
            g.parts.len(),
            burning,
        )
    }
}
