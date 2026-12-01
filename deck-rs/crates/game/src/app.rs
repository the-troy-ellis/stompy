//! The game around the sim: the screens (title, campaign, free play, mech pick,
//! settings, pause, debrief), the locked-60 loop with a fixed sim step, the
//! effects the sim asks for (sound, the cockpit voice, rumble), and the settings.
use crate::audio::Audio;
use crate::controls::*;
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
}
/// The saved settings: a few key=value lines in ~/.config/stompy-rs/settings.txt.
#[derive(Clone)]
pub struct Prefs {
    pub pad_sens: f32,
    pub mouse_sens: f32,
    pub gyro_sens: f32,
    pub fov: f32,
    pub volume: f32,
    pub invert_y: bool,
    pub gyro: GyroMode,
    pub rumble: bool,
    pub reduced_motion: bool,
    pub hud_scale: f32,
    /// The dither's cell in pixels: 0 (off, smooth), 1, 2 or 3.
    pub dither: u32,
    pub fullscreen: bool,
    pub diff: Diff,
    pub chassis: Ch,
    pub mission: Option<usize>,
    pub biome: Biome,
    pub time: TimeOfDay,
    pub foes: usize,
    /// Free Play's allies on your side: any (or more than eight foes) makes it a battle.
    pub allies: usize,
    /// Free Play's VIEW: watch the battle with a free camera instead of fighting in it.
    pub watch: bool,
    /// Free Play with everyone a PURPLE PUNCHER and only fists (developer mode's, for testing).
    pub punchers: bool,
    /// Free Play's DIGGER (developer mode's): play the digger (docs/specs/09-ground.md, part 4).
    pub digger: bool,
    /// Free Play's CITY (developer mode's): your cities and their cranes (docs/specs/10-city.md).
    pub city: bool,
    pub cleared: u32,
    /// Developer mode (the owner, 2026-11-29: the default while the game is being made):
    /// everything unlocked, and the DEVELOPER screen's options applied.
    pub dev: bool,
    /// The debug readout on from the start.
    pub dev_readout: bool,
    /// The models' detail: 0 boxes, 1, 2.
    pub dev_detail: u8,
    /// The mech flies itself.
    pub dev_demo: bool,
    /// The camera: an index into `DEV_CAMERAS`.
    pub dev_camera: usize,
    /// Force what the cockpit shows (a pose, `--cockpit-pose`), or not.
    pub dev_pose: Option<u8>,
    /// A test foe (an index into `MECH_ORDER`), this many metres in front of you at the start.
    pub dev_foe: Option<usize>,
    pub dev_foe_dist: f32,
    /// A fixed seed for Free Play and battles; 0 is a new one each time.
    pub dev_seed: u32,
    /// Play on the old height map instead of the diggable ground (to compare, or fall back).
    pub dev_old_ground: bool,
    /// The diggable ground at 2 m (the default since the Deck held it as well as 4 m), or 4.
    pub dev_fine_ground: bool,
    /// The dither's pattern (`dither.rs`): 0 is the look, the rest are to compare against it.
    pub dev_pattern: usize,
    /// The cranes' shape (`citygfx.rs`): two to choose from.
    pub dev_crane: usize,
}
impl Default for Prefs {
    fn default() -> Prefs {
        Prefs {
            pad_sens: 1.,
            mouse_sens: 1.,
            gyro_sens: 1.,
            fov: 62.,
            volume: 0.8,
            invert_y: false,
            gyro: GyroMode::RightPad,
            rumble: true,
            reduced_motion: false,
            hud_scale: 1.,
            dither: 2,
            fullscreen: true,
            diff: Diff::Normal,
            chassis: Ch::Kestrel,
            mission: Some(0),
            biome: Biome::Dusk,
            time: TimeOfDay::Dusk,
            foes: 3,
            allies: 0,
            watch: false,
            punchers: false,
            digger: false,
            city: false,
            cleared: 0,
            dev: true,
            dev_readout: false,
            dev_detail: 2,
            dev_demo: false,
            dev_camera: 0,
            dev_pose: None,
            dev_foe: None,
            dev_foe_dist: 40.,
            dev_seed: 0,
            dev_old_ground: false,
            dev_fine_ground: true,
            dev_pattern: 0,
            dev_crane: 0,
        }
    }
}
fn prefs_path() -> std::path::PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config")
        });
    base.join("stompy-rs").join("settings.txt")
}
fn pick<T: Copy>(all: &[T], i: f32) -> T {
    all[(i.max(0.) as usize).min(all.len() - 1)]
}
fn idx<T: PartialEq>(all: &[T], v: T) -> usize {
    all.iter().position(|x| *x == v).unwrap_or(0)
}
/// Free Play's choices of numbers: up to eight foes is a skirmish; past that, or with allies, a
/// battle of two armies (specs/04-big-battles.md).
const FOE_STEPS: [usize; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 16, 32, 64, 128];
const ALLY_STEPS: [usize; 7] = [0, 4, 8, 16, 32, 64, 127];
/// The next step up or down a list from the value now (or the nearest step to it).
fn step_in(steps: &[usize], v: usize, d: i32) -> usize {
    let i = steps
        .iter()
        .position(|&s| s >= v)
        .unwrap_or(steps.len() - 1) as i32;
    steps[(i + d).clamp(0, steps.len() as i32 - 1) as usize]
}
const GYROS: [GyroMode; 3] = [GyroMode::Off, GyroMode::RightPad, GyroMode::Always];
/// Developer mode's cameras: the cockpit, or outside following your mech from this many radians
/// round from its nose (`--watch-from`).
const DEV_CAMERAS: [(&str, Option<f32>); 4] = [
    ("COCKPIT", None),
    ("OUTSIDE", Some(1.1)),
    ("BEHIND", Some(3.1)),
    ("IN FRONT", Some(0.)),
];
/// The cockpit's forced poses (`--cockpit-pose`), by number.
const POSES: usize = 14;
const POSE_NAMES: [&str; POSES] = [
    "COOL",
    "HOT",
    "CRITICAL",
    "SHUT DOWN",
    "HURT",
    "GLARE",
    "NEARLY DESTROYED",
    "PLEASED",
    "SLEEPY",
    "PAIN",
    "LOCKED",
    "BLINK HALF",
    "BLINK",
    "ZOOMED IN",
];
/// An aware foe of chassis `k` (selector order), `d` metres in front of the player, coming for
/// them.
fn place_foe(g: &mut Game, k: usize, d: f32) {
    let p = g.p();
    let (yaw, x, z) = (p.yaw, p.x, p.z);
    let ch = MECH_ORDER[k.min(MECH_ORDER.len() - 1)];
    let at = (x + yaw.sin() * d, z + yaw.cos() * d);
    if let Some(e) = stompy_sim::state::new_mech(g, ch, 1, at.0, at.1, yaw + PI) {
        g.mechs[e].ai.aware = true;
        g.mechs[e].ai.target = Some(g.player);
    }
}
impl Prefs {
    pub fn load() -> Prefs {
        match std::fs::read_to_string(prefs_path()) {
            Ok(s) => Prefs::parse(&s),
            Err(_) => Prefs::default(),
        }
    }
    /// The settings file's lines, over the defaults (a line it doesn't know is skipped).
    fn parse(s: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let Ok(v) = v.trim().parse::<f32>() else {
                continue;
            };
            match k.trim() {
                "padSens" => p.pad_sens = v,
                "mouseSens" => p.mouse_sens = v,
                "gyroSens" => p.gyro_sens = v,
                "fov" => p.fov = v,
                "volume" => p.volume = v,
                "invertY" => p.invert_y = v != 0.,
                "gyro" => p.gyro = pick(&GYROS, v),
                "rumble" => p.rumble = v != 0.,
                "reducedMotion" => p.reduced_motion = v != 0.,
                "hudScale" => p.hud_scale = clamp(v, 0.75, 1.5),
                "dither" => p.dither = clamp(v, 0., 3.) as u32,
                "fullscreen" => p.fullscreen = v != 0.,
                "diff" => p.diff = pick(Diff::ALL, v),
                "chassis" => p.chassis = pick(Ch::ALL, v),
                "mission" => {
                    p.mission = if v < 0. {
                        None
                    } else {
                        Some((v as usize).min(MISSIONS.len() - 1))
                    }
                }
                "biome" => p.biome = pick(Biome::ALL, v),
                "time" => p.time = pick(TimeOfDay::ALL, v),
                "foes" => p.foes = clamp(v, 1., FOE_STEPS[FOE_STEPS.len() - 1] as f32) as usize,
                "watch" => p.watch = v != 0.,
                "punchers" => p.punchers = v != 0.,
                "digger" => p.digger = v != 0.,
                "city" => p.city = v != 0.,
                "allies" => {
                    p.allies = clamp(v, 0., ALLY_STEPS[ALLY_STEPS.len() - 1] as f32) as usize
                }
                "cleared" => p.cleared = v.max(0.) as u32,
                "dev" => p.dev = v != 0.,
                "devReadout" => p.dev_readout = v != 0.,
                "devDetail" => p.dev_detail = clamp(v, 0., 2.) as u8,
                "devDemo" => p.dev_demo = v != 0.,
                "devCamera" => p.dev_camera = clamp(v, 0., (DEV_CAMERAS.len() - 1) as f32) as usize,
                "devPose" => p.dev_pose = (v >= 0.).then(|| clamp(v, 0., POSES as f32 - 1.) as u8),
                "devFoe" => p.dev_foe = (v >= 0.).then(|| (v as usize).min(Ch::N - 1)),
                "devFoeDist" => p.dev_foe_dist = clamp(v, 20., 300.),
                "devSeed" => p.dev_seed = v.max(0.) as u32,
                "devOldGround" => p.dev_old_ground = v != 0.,
                "devGround2m" => p.dev_fine_ground = v != 0.,
                "devCrane" => {
                    p.dev_crane = clamp(v, 0., (crate::citygfx::SHAPES - 1) as f32) as usize
                }
                "devPattern" => {
                    p.dev_pattern = clamp(v, 0., (crate::dither::N - 1) as f32) as usize
                }
                _ => {}
            }
        }
        p
    }
    pub fn save(&self) {
        let path = prefs_path();
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(path, self.text());
    }
    /// The settings file's text.
    fn text(&self) -> String {
        let b = |v: bool| if v { 1 } else { 0 };
        let s = format!(
            "padSens={}\nmouseSens={}\ngyroSens={}\nfov={}\nvolume={}\ninvertY={}\ngyro={}\nrumble={}\nreducedMotion={}\nhudScale={}\ndither={}\nfullscreen={}\ndiff={}\nchassis={}\nmission={}\nbiome={}\ntime={}\nfoes={}\nallies={}\nwatch={}\ncleared={}\n",
            self.pad_sens, self.mouse_sens, self.gyro_sens, self.fov, self.volume, b(self.invert_y), idx(&GYROS, self.gyro), b(self.rumble), b(self.reduced_motion),
            self.hud_scale, self.dither, b(self.fullscreen), self.diff.i(), self.chassis.i(), self.mission.map_or(-1, |m| m as i32), self.biome.i(), self.time.i(), self.foes, self.allies, b(self.watch), self.cleared
        );
        let s = s
            + &format!("punchers={}\n", b(self.punchers))
            + &format!("digger={}\n", b(self.digger))
            + &format!("city={}\n", b(self.city))
            + &format!("devOldGround={}\n", b(self.dev_old_ground))
            + &format!("devGround2m={}\n", b(self.dev_fine_ground))
            + &format!("devPattern={}\n", self.dev_pattern)
            + &format!("devCrane={}\n", self.dev_crane)
            + &format!(
            "dev={}\ndevReadout={}\ndevDetail={}\ndevDemo={}\ndevCamera={}\ndevPose={}\ndevFoe={}\ndevFoeDist={}\ndevSeed={}\n",
            b(self.dev),
            b(self.dev_readout),
            self.dev_detail,
            b(self.dev_demo),
            self.dev_camera,
            self.dev_pose.map_or(-1, |n| n as i32),
            self.dev_foe.map_or(-1, |k| k as i32),
            self.dev_foe_dist,
            self.dev_seed
        );
        s
    }
    fn controls(&self) -> ControlPrefs {
        ControlPrefs {
            pad_sens: self.pad_sens,
            mouse_sens: self.mouse_sens,
            gyro_sens: self.gyro_sens,
            invert_y: self.invert_y,
            gyro: self.gyro,
        }
    }
}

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
    /// Play on the old height map, not the diggable ground (tools).
    pub old_ground: bool,
    /// The diggable ground at 4 m instead of 2 (tools).
    pub coarse_ground: bool,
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
    /// Thrown 25 m up, curled, flipping forward (tools).
    pub dig_air: bool,
    /// The tiny robots lined up by a demigod's feet, looked at from this many radians round (tools).
    pub crowd_look: Option<f32>,
    /// As the digger: an ore pit 20 m from its camp, the camp watched from above (tools).
    pub ore_look: bool,
    /// Look at the digger from this many radians round from its nose (tools).
    pub dig_view: Option<f32>,
    /// The dither's pattern for this run (tools; `dither.rs`).
    pub pattern: Option<usize>,
    /// A scene with everything the dither touches, to compare its patterns on (tools).
    pub dither_look: bool,
    /// Free play's CITY, up at your first city's crane (tools); and with a boulder on its hook,
    /// swinging (tools).
    pub city: bool,
    pub crane_look: bool,
    /// And stepped into the demigod nearest the hook (tools).
    pub city_in: bool,
    /// The cranes' shape for this run (tools; `citygfx.rs`); and a close look at its tip.
    pub crane_shape: Option<usize>,
    pub crane_close: bool,
}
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
    t: f32,
    spin: f32,
    said: Vec<(String, f64)>,
    last_said: f64,
    queue: Vec<Line>,
    fps: f32,
    /// The sim's and the drawing's share of a frame, in ms, smoothed (the debug readout).
    sim_ms: f32,
    draw_ms: f32,
    debug: bool,
    demo: bool,
    shot: Option<(u64, String)>,
    record: Option<(u64, u64, String)>,
    watch: Option<f32>,
    frame: u64,
    quit: bool,
    tool_run: bool,
    /// The ground test on the DEVELOPER screen: frames until it runs (so RUNNING shows first),
    /// and its lines once done.
    ground_wait: u8,
    ground_lines: Vec<String>,
    /// Craters the tools asked for: when, where, how big.
    crater_plan: Vec<(f32, V3, f32)>,
    /// The tools' camera over the first crater.
    pit_cam: Option<V3>,
    /// The digger's camera, and where it looks from this frame.
    dig_cam: crate::digcam::DigCam,
    dig_view: Option<Cam>,
    /// The view from a crane, while you're up at one.
    god_cam: crate::godcam::GodCam,
    god_view: Option<Cam>,
    /// The tools' look at the digger from round it.
    dig_orbit: Option<f32>,
    /// The tools' look at the tiny robots (`--crowd-look`).
    crowd_cam: Option<Cam>,
    /// The tools' dive (`--dig-dive`): it keeps boring, full ahead, through the shot; and
    /// `--dig-walk` and `--dig-rev`, held through it too.
    dig_hold: bool,
    dig_walk: bool,
    dig_rev: bool,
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
        self.prefs.dev && self.prefs.digger && !self.prefs.watch
    }
    /// Free Play's CITY, developer mode's too: your cities and their cranes.
    fn city_on(&self) -> bool {
        self.prefs.dev && self.prefs.city && !self.prefs.watch && !self.digging()
    }
    /// Developer mode's options, applied to this run (never to a tools run, whose flags rule).
    fn apply_dev(&mut self) {
        if self.tool_run {
            return;
        }
        let (p, on) = (&self.prefs, self.prefs.dev);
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
        self.scene.crane_shape = if on { p.dev_crane } else { 0 };
    }
    fn start(&mut self) {
        // The diggable ground, unless developer mode asks for the old one.
        self.g.grid_ground = !(self.prefs.dev && self.prefs.dev_old_ground);
        // 2 m unless developer mode asks for 4.
        self.g.grid_fine = !self.prefs.dev || self.prefs.dev_fine_ground;
        let seed = match self.prefs.dev_seed {
            n if self.prefs.dev && n > 0 => n,
            _ => (self.plat.now() * 7919.) as u32 + 13,
        };
        self.g.reduced_motion = self.prefs.reduced_motion;
        match self.prefs.mission {
            Some(m) => start_mission(&mut self.g, m, self.prefs.chassis, self.prefs.diff, false),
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
                self.prefs.foes,
                seed,
                self.prefs.chassis,
                self.prefs.diff,
                false,
            ),
        }
        if self.prefs.mission.is_none() && self.digging() {
            dig_mode(&mut self.g);
        }
        if self.prefs.mission.is_none() && self.city_on() {
            city_mode(&mut self.g);
        }
        self.god_cam.reset();
        if self.prefs.dev && !self.g.spectate {
            if let Some(k) = self.prefs.dev_foe {
                place_foe(&mut self.g, k, self.prefs.dev_foe_dist);
            }
            if self.prefs.dev_pose == Some(13) {
                self.g.zoom = true;
            }
        }
        self.cam = self.g.spectate.then(|| FreeCam::new(&self.g));
        self.screen = Screen::Play;
        self.plat.relative_mouse(true);
    }
    fn rows(&mut self, rows: &[(&str, String)], x: f32, y: f32, s: f32) {
        for (i, (label, value)) in rows.iter().enumerate() {
            let c = if i == self.sel { WHITE } else { GREEN };
            let yy = y + i as f32 * 24. * s;
            if i == self.sel {
                self.hud.text(x - 20. * s, yy, 2.2 * s, ">", AMBER);
            }
            self.hud.text(x, yy, 2.2 * s, label, c);
            if !value.is_empty() {
                self.hud.text(x + 260. * s, yy, 2.2 * s, value, c);
            }
        }
    }
    fn nav(&mut self, m: &MenuPress, n: usize) {
        if m.up {
            self.sel = (self.sel + n - 1) % n;
            self.click();
        }
        if m.down {
            self.sel = (self.sel + 1) % n;
            self.click();
        }
    }
    fn screens(&mut self, m: &MenuPress, dt: f32) {
        let (w, h) = (self.hud.w, self.hud.h);
        let (s, cx) = (h / 800., w / 2.);
        self.t += dt;
        let d = (m.right as i32 - m.left as i32) as f32;
        match self.screen {
            Screen::Title => {
                self.hud.text_c(cx, 120. * s, 9. * s, "STOMPY", GREEN);
                self.hud
                    .text_c(cx, 200. * s, 2.5 * s, "BIG MECHS. THEY STOMP.", DIM);
                if self.t % 1. < 0.6 {
                    self.hud.text_c(
                        cx,
                        h - 90. * s,
                        2.5 * s,
                        if self.plat.has_pad() {
                            "PRESS A"
                        } else {
                            "PRESS ENTER"
                        },
                        AMBER,
                    );
                }
                self.version_line(w, h, s);
                if m.accept || m.any {
                    self.screen = Screen::Main;
                    self.sel = 0;
                    self.click();
                }
            }
            Screen::Main => {
                self.hud.text_c(cx, 70. * s, 6. * s, "STOMPY", GREEN);
                let mut names = vec!["CAMPAIGN", "FREE PLAY", "SETTINGS"];
                if self.prefs.dev {
                    names.push("DEVELOPER");
                }
                names.push("QUIT");
                let rows: Vec<(&str, String)> = names.iter().map(|n| (*n, String::new())).collect();
                self.rows(&rows, 80. * s, 200. * s, s);
                self.nav(m, rows.len());
                let pad = self.plat.pad_name().to_uppercase();
                self.hud.text(80. * s, h - 60. * s, 1.8 * s, &pad, DIM);
                self.version_line(w, h, s);
                if m.accept {
                    self.click();
                    match names[self.sel] {
                        "CAMPAIGN" => {
                            (self.screen, self.sel) =
                                (Screen::Missions, self.prefs.mission.unwrap_or(0))
                        }
                        "FREE PLAY" => (self.screen, self.sel) = (Screen::Free, 0),
                        "SETTINGS" => (self.screen, self.sel) = (Screen::Settings, 0),
                        "DEVELOPER" => (self.screen, self.sel) = (Screen::Dev, 0),
                        _ => self.quit = true,
                    }
                }
            }
            Screen::Missions => {
                self.hud.text(80. * s, 70. * s, 3. * s, "ACT I", DIM);
                for (i, mi) in MISSIONS.iter().enumerate() {
                    let yy = 120. * s + i as f32 * 26. * s;
                    let open = mission_open(&self.prefs, i);
                    let c = if !mi.playable || !open {
                        DIM
                    } else if i == self.sel {
                        WHITE
                    } else {
                        GREEN
                    };
                    if i == self.sel {
                        self.hud.text(60. * s, yy, 2.2 * s, ">", AMBER);
                    }
                    let tag = if !mi.playable {
                        "  (SOON)"
                    } else if !open {
                        "  (LOCKED)"
                    } else if (i as u32) < self.prefs.cleared {
                        "  DONE"
                    } else {
                        ""
                    };
                    self.hud.text(
                        80. * s,
                        yy,
                        2.2 * s,
                        &format!("{}  {}{}", i + 1, MISSION_NAMES[i], tag),
                        c,
                    );
                }
                self.hud.text(
                    80. * s,
                    260. * s,
                    2. * s,
                    &MISSIONS[self.sel].intel.to_uppercase(),
                    GREEN,
                );
                self.nav(m, MISSIONS.len());
                if m.accept && MISSIONS[self.sel].playable && mission_open(&self.prefs, self.sel) {
                    self.click();
                    self.prefs.mission = Some(self.sel);
                    self.screen = Screen::Mech;
                    self.sel = idx(&MECH_ORDER, self.prefs.chassis);
                }
                if m.back {
                    (self.screen, self.sel) = (Screen::Main, 0);
                }
            }
            Screen::Free => {
                let p = &self.prefs;
                let battle = p.watch || p.allies > 0 || p.foes > 8;
                let mut rows: Vec<(&str, String)> = vec![
                    ("PLACE", biome_name(p.biome).into()),
                    ("TIME", time_name(p.time).into()),
                    ("VIEW", if p.watch { "WATCH" } else { "COCKPIT" }.into()),
                    ("ALLIES", p.allies.to_string()),
                    ("ENEMIES", p.foes.to_string()),
                    ("DIFFICULTY", diff_label(p.diff).into()),
                ];
                if p.dev {
                    rows.push((
                        "PUNCHERS ONLY",
                        if p.punchers { "ON" } else { "OFF" }.into(),
                    ));
                    rows.push(("DIGGER", if p.digger { "ON" } else { "OFF" }.into()));
                    rows.push(("CITY", if p.city { "ON" } else { "OFF" }.into()));
                }
                rows.push(("GO", String::new()));
                let go = rows.len() - 1;
                self.hud.text(
                    80. * s,
                    70. * s,
                    3. * s,
                    match (p.watch, battle, self.punchers_only()) {
                        _ if self.digging() => "FREE PLAY  DIGGER",
                        _ if self.city_on() => "FREE PLAY  CITY",
                        (_, _, true) => "FREE PLAY  PUNCHERS ONLY",
                        (true, _, _) => "FREE PLAY  WATCH",
                        (_, true, _) => "FREE PLAY  BATTLE",
                        _ => "FREE PLAY",
                    },
                    DIM,
                );
                self.rows(&rows, 80. * s, 140. * s, s);
                self.nav(m, rows.len());
                if d != 0. {
                    self.click();
                    let p = &mut self.prefs;
                    let step =
                        |i: usize, n: usize| ((i as i32 + d as i32).rem_euclid(n as i32)) as usize;
                    match self.sel {
                        0 => p.biome = Biome::ALL[step(p.biome.i(), Biome::N)],
                        1 => p.time = TimeOfDay::ALL[step(p.time.i(), TimeOfDay::N)],
                        2 => p.watch = !p.watch,
                        3 => p.allies = step_in(&ALLY_STEPS, p.allies, d as i32),
                        4 => p.foes = step_in(&FOE_STEPS, p.foes, d as i32),
                        5 => p.diff = Diff::ALL[step(p.diff.i(), Diff::N)],
                        6 if p.dev => p.punchers = !p.punchers,
                        7 if p.dev => p.digger = !p.digger,
                        8 if p.dev => p.city = !p.city,
                        _ => {}
                    }
                }
                if m.accept && self.sel == go {
                    self.click();
                    self.prefs.mission = None;
                    if self.prefs.watch || self.punchers_only() || self.digging() {
                        // Nobody to pick: you are only watching, a PURPLE PUNCHER or the digger.
                        self.start();
                    } else {
                        self.screen = Screen::Mech;
                        self.sel = idx(&MECH_ORDER, self.prefs.chassis);
                    }
                }
                if m.back {
                    (self.screen, self.sel) = (Screen::Main, 1);
                }
            }
            Screen::Mech => {
                let ch = MECH_ORDER[self.sel];
                let c = chassis(ch);
                let open = unlocked(&self.prefs, ch);
                self.hud.text(80. * s, 70. * s, 3. * s, "PICK A MECH", DIM);
                self.hud.text(
                    80. * s,
                    120. * s,
                    4. * s,
                    if open { chassis_name(ch) } else { "LOCKED" },
                    if open { WHITE } else { RED },
                );
                self.hud
                    .text(80. * s, 170. * s, 2.2 * s, chassis_role(ch), GREEN);
                if open {
                    self.hud
                        .text(80. * s, 200. * s, 1.8 * s, chassis_kit(ch), DIM);
                } else {
                    self.hud.text(
                        80. * s,
                        200. * s,
                        1.8 * s,
                        &format!("CLEAR MISSION {}", c.unlock),
                        DIM,
                    );
                }
                let stats = format!(
                    "{} T   {} KPH   {}",
                    c.tons,
                    (c.speed * 3.6) as i32,
                    if c.jets > 0 { "JETS" } else { "NO JETS" }
                );
                self.hud.text(80. * s, 230. * s, 1.8 * s, &stats, DIM);
                self.hud.text_c(
                    cx,
                    h - 60. * s,
                    2. * s,
                    "LEFT / RIGHT PICK    A LAUNCH    B BACK",
                    DIM,
                );
                if d != 0. {
                    self.sel = ((self.sel as i32 + d as i32).rem_euclid(Ch::N as i32)) as usize;
                    self.click();
                }
                if m.accept && open {
                    self.click();
                    self.prefs.chassis = ch;
                    if !self.tool_run {
                        self.prefs.save();
                    }
                    self.start();
                }
                if m.back {
                    self.screen = if self.prefs.mission.is_some() {
                        Screen::Missions
                    } else {
                        Screen::Free
                    };
                    self.sel = 0;
                }
            }
            Screen::Settings => {
                let p = &self.prefs;
                let on = |b: bool| if b { "ON" } else { "OFF" }.to_string();
                let rows = [
                    ("PAD SENS", format!("{:.1}X", p.pad_sens)),
                    (
                        "GYRO",
                        ["OFF", "RIGHT PAD", "ALWAYS"][idx(&GYROS, p.gyro)].into(),
                    ),
                    ("GYRO SENS", format!("{:.1}X", p.gyro_sens)),
                    ("MOUSE SENS", format!("{:.1}X", p.mouse_sens)),
                    ("INVERT Y", on(p.invert_y)),
                    ("FOV", format!("{}", p.fov as i32)),
                    ("HUD SCALE", format!("{:.2}X", p.hud_scale)),
                    (
                        "DITHER",
                        ["OFF", "FINE", "CHUNKY", "CHUNKIER"][p.dither as usize].into(),
                    ),
                    ("VOLUME", format!("{}%", (p.volume * 100.).round() as i32)),
                    ("RUMBLE", on(p.rumble)),
                    ("REDUCED MOTION", on(p.reduced_motion)),
                    ("FULLSCREEN", format!("{} (NEXT START)", on(p.fullscreen))),
                    ("DEVELOPER MODE", on(p.dev)),
                ];
                self.hud.text(80. * s, 70. * s, 3. * s, "SETTINGS", DIM);
                self.rows(&rows, 80. * s, 120. * s, s);
                self.nav(m, rows.len());
                if d != 0. {
                    self.click();
                    let p = &mut self.prefs;
                    match self.sel {
                        0 => p.pad_sens = clamp(p.pad_sens + d * 0.1, 0.3, 2.5),
                        1 => {
                            p.gyro = GYROS
                                [((idx(&GYROS, p.gyro) as i32 + d as i32).rem_euclid(3)) as usize]
                        }
                        2 => p.gyro_sens = clamp(p.gyro_sens + d * 0.1, 0.3, 2.5),
                        3 => p.mouse_sens = clamp(p.mouse_sens + d * 0.1, 0.3, 2.5),
                        4 => p.invert_y = !p.invert_y,
                        5 => p.fov = clamp(p.fov + d * 5., 50., 95.),
                        6 => p.hud_scale = clamp(p.hud_scale + d * 0.25, 0.75, 1.5),
                        7 => p.dither = (p.dither as i32 + d as i32).rem_euclid(4) as u32,
                        8 => p.volume = clamp(p.volume + d * 0.1, 0., 1.),
                        9 => p.rumble = !p.rumble,
                        10 => p.reduced_motion = !p.reduced_motion,
                        11 => p.fullscreen = !p.fullscreen,
                        _ => p.dev = !p.dev,
                    }
                    let v = self.prefs.volume;
                    self.audio.set_volume(v);
                    self.apply_dev();
                }
                self.hud.text(
                    80. * s,
                    h - 60. * s,
                    1.8 * s,
                    if self.plat.has_gyro() {
                        "GYRO FOUND"
                    } else {
                        "NO GYRO ON THIS PAD"
                    },
                    DIM,
                );
                if m.back {
                    if !self.tool_run {
                        self.prefs.save();
                    }
                    (self.screen, self.sel) = (Screen::Main, 2);
                }
            }
            Screen::Dev => {
                let p = &self.prefs;
                let on = |b: bool| if b { "ON" } else { "OFF" }.to_string();
                let rows = [
                    ("READOUT", on(p.dev_readout)),
                    (
                        "DETAIL",
                        ["BOXES", "MEDIUM", "FULL"][p.dev_detail as usize].into(),
                    ),
                    ("AUTOPILOT", on(p.dev_demo)),
                    ("CAMERA", DEV_CAMERAS[p.dev_camera].0.into()),
                    (
                        "COCKPIT FACE",
                        p.dev_pose
                            .map_or("AS IT IS", |n| POSE_NAMES[n as usize])
                            .into(),
                    ),
                    (
                        "TEST FOE",
                        p.dev_foe
                            .map_or("NONE", |k| chassis_name(MECH_ORDER[k]))
                            .into(),
                    ),
                    ("TEST FOE AT", format!("{} M", p.dev_foe_dist as i32)),
                    (
                        "SEED",
                        if p.dev_seed == 0 {
                            "NEW EACH TIME".into()
                        } else {
                            p.dev_seed.to_string()
                        },
                    ),
                    (
                        "GROUND",
                        if p.dev_old_ground {
                            "OLD (NOTHING DIGS)"
                        } else {
                            "NEW (DIGGABLE)"
                        }
                        .into(),
                    ),
                    (
                        "GROUND DETAIL",
                        if p.dev_fine_ground { "2 M" } else { "4 M" }.into(),
                    ),
                    ("DITHER PATTERN", crate::dither::NAMES[p.dev_pattern].into()),
                    (
                        "CRANE SHAPE",
                        crate::citygfx::SHAPE_NAMES[p.dev_crane].into(),
                    ),
                    (
                        "GROUND TEST",
                        if self.ground_wait > 0 {
                            "RUNNING".into()
                        } else if self.ground_lines.is_empty() {
                            "PRESS A".into()
                        } else {
                            "PRESS A. LAST RUN BELOW".into()
                        },
                    ),
                ];
                self.hud.text(80. * s, 70. * s, 3. * s, "DEVELOPER", DIM);
                self.rows(&rows, 80. * s, 120. * s, s);
                // The ground test: run a frame after it shows RUNNING; its lines under the rows.
                if self.ground_wait > 0 {
                    self.ground_wait -= 1;
                    if self.ground_wait == 0 {
                        self.ground_lines = crate::groundbench::run_and_save();
                    }
                }
                if !self.ground_lines.is_empty() {
                    let hh = self.ground_lines.len() as f32 * 17. * s + 16. * s;
                    self.hud.rect(64. * s, 400. * s, w - 128. * s, hh, BLACK);
                }
                for (i, line) in self.ground_lines.iter().enumerate() {
                    self.hud
                        .text(80. * s, 408. * s + i as f32 * 17. * s, 1.5 * s, line, GREEN);
                }
                self.hud.text(
                    80. * s,
                    h - 90. * s,
                    1.8 * s,
                    "EVERY MECH AND MISSION IS OPEN. TURN THIS OFF IN SETTINGS.",
                    DIM,
                );
                self.hud.text(
                    80. * s,
                    h - 60. * s,
                    1.8 * s,
                    "THE READOUT: VIEW AND Y, OR F3, ANY TIME.",
                    DIM,
                );
                self.nav(m, rows.len());
                if d != 0. {
                    self.click();
                    let p = &mut self.prefs;
                    let di = d as i32;
                    let wrap = |i: i32, n: usize| i.rem_euclid(n as i32) as usize;
                    match self.sel {
                        0 => p.dev_readout = !p.dev_readout,
                        1 => p.dev_detail = wrap(p.dev_detail as i32 + di, 3) as u8,
                        2 => p.dev_demo = !p.dev_demo,
                        3 => p.dev_camera = wrap(p.dev_camera as i32 + di, DEV_CAMERAS.len()),
                        4 => {
                            // As it is, then each pose in turn.
                            let i = p.dev_pose.map_or(0, |n| n as i32 + 1);
                            let i = wrap(i + di, POSES + 1);
                            p.dev_pose = (i > 0).then(|| (i - 1) as u8);
                        }
                        5 => {
                            let i = p.dev_foe.map_or(0, |k| k as i32 + 1);
                            let i = wrap(i + di, Ch::N + 1);
                            p.dev_foe = (i > 0).then(|| i - 1);
                        }
                        6 => p.dev_foe_dist = clamp(p.dev_foe_dist + d * 10., 20., 300.),
                        7 => p.dev_seed = (p.dev_seed as i32 + di).clamp(0, 999) as u32,
                        8 => p.dev_old_ground = !p.dev_old_ground,
                        9 => p.dev_fine_ground = !p.dev_fine_ground,
                        10 => p.dev_pattern = wrap(p.dev_pattern as i32 + di, crate::dither::N),
                        11 => p.dev_crane = wrap(p.dev_crane as i32 + di, crate::citygfx::SHAPES),
                        _ => {}
                    }
                    self.apply_dev();
                }
                if m.accept && self.sel == 12 && self.ground_wait == 0 {
                    self.click();
                    self.ground_wait = 2;
                }
                if m.back {
                    if !self.tool_run {
                        self.prefs.save();
                    }
                    (self.screen, self.sel) = (Screen::Main, 3);
                }
            }
            Screen::Pause => {
                self.hud.rect(0., 0., w, h, BLACK);
                self.hud.flush(&mut self.gl, 0.5);
                self.hud.text_c(cx, 160. * s, 4. * s, "PAUSED", GREEN);
                let rows = [
                    ("RESUME", String::new()),
                    ("RESTART", String::new()),
                    ("MAIN MENU", String::new()),
                ];
                self.rows(&rows, cx - 100. * s, 260. * s, s);
                self.nav(m, 3);
                if m.accept {
                    self.click();
                    match self.sel {
                        0 => self.resume(),
                        1 => self.start(),
                        _ => (self.screen, self.sel) = (Screen::Main, 0),
                    }
                } else if m.back || m.pause {
                    self.resume();
                }
            }
            Screen::Debrief => {
                self.hud.rect(0., 0., w, h, BLACK);
                self.hud.flush(&mut self.gl, 0.5);
                let g = &self.g;
                let next = g.won && self.prefs.mission.is_some_and(|mi| mi + 1 < MISSIONS.len());
                self.hud.text_c(
                    cx,
                    120. * s,
                    6. * s,
                    verdict(g.verdict()),
                    if g.won { GREEN } else { RED },
                );
                let line = format!(
                    "KILLS {}   HITS {} / {}   DEALT {}   TAKEN {}   TIME {}:{:02}",
                    g.stats.kills,
                    g.stats.hits as i32,
                    g.stats.shots as i32,
                    g.stats.dealt as i32,
                    g.stats.taken as i32,
                    g.time as i32 / 60,
                    g.time as i32 % 60
                );
                self.hud.text_c(cx, 210. * s, 2. * s, &line, GREEN);
                if g.farthest_shove > 0. {
                    let t = format!("FARTHEST SHOVE {} M", (g.farthest_shove / 2.5) as i32);
                    self.hud.text_c(cx, 240. * s, 2. * s, &t, DIM);
                }
                let rows = [
                    (if next { "NEXT MISSION" } else { "AGAIN" }, String::new()),
                    ("REPLAY", String::new()),
                    ("MAIN MENU", String::new()),
                ];
                self.rows(&rows, cx - 100. * s, 300. * s, s);
                self.nav(m, 3);
                if m.accept {
                    self.click();
                    match self.sel {
                        2 => (self.screen, self.sel) = (Screen::Main, 0),
                        1 => self.start(),
                        _ => {
                            if next {
                                let n = self.prefs.mission.unwrap() + 1;
                                self.prefs.mission = Some(n);
                                if !MISSIONS[n].playable {
                                    (self.screen, self.sel) = (Screen::Missions, n);
                                    return;
                                }
                            }
                            self.start();
                        }
                    }
                }
            }
            Screen::Play => {}
        }
    }
    fn resume(&mut self) {
        self.screen = Screen::Play;
        self.plat.relative_mouse(true);
    }
}

// --- the loop -------------------------------------------------------------------------------------------
/// A pilot for the tools' screenshots: walks at the nearest foe, aims the torso at it, fires what's in range.
fn demo_pilot(g: &mut Game, i: &mut Input) {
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
    i.turn = clamp(wrap(want - p.yaw) * 2., -1., 1.);
    i.thr = if d > 150. { 0.6 } else { 0. };
    i.twist_by = wrap(want - p.view_yaw()) * 0.2;
    i.pitch_by = (wp - p.pitch) * 0.2;
    i.energy = d < 400. && p.heat < 70.;
    i.ballistic = d < 500.;
    i.missile_tap = d < 700. && g.time % 5. < 0.02;
}
fn save_ppm(path: &str, w: i32, h: i32, rgb: &[u8]) {
    let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
    out.extend_from_slice(rgb);
    if let Err(e) = std::fs::write(path, out) {
        eprintln!("shot: {e}");
    }
}
impl App {
    pub fn new(a: Args) -> Result<App, String> {
        let mut prefs = Prefs::load();
        if let Some(f) = a.fullscreen {
            prefs.fullscreen = f;
        }
        let plat = Platform::new(a.w, a.h, prefs.fullscreen)?;
        let gl = Gl::new(plat.gl())?;
        let audio = Audio::new(&plat.sdl, prefs.volume);
        let scene = Scene::new(&gl);
        let mut app = App {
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
            screen: a.screen.unwrap_or(Screen::Title),
            sel: 0,
            t: 0.,
            spin: 0.,
            said: vec![],
            last_said: -10.,
            queue: vec![],
            fps: 60.,
            sim_ms: 0.,
            draw_ms: 0.,
            debug: a.debug,
            demo: a.demo,
            tool_run: a.shot.is_some() || a.record.is_some(),
            shot: a.shot,
            record: a.record,
            watch: a.watch,
            frame: 0,
            quit: false,
            ground_wait: 0,
            ground_lines: crate::groundbench::last(),
            crater_plan: vec![],
            pit_cam: None,
            dig_cam: Default::default(),
            dig_view: None,
            god_cam: Default::default(),
            god_view: None,
            dig_orbit: None,
            crowd_cam: None,
            dig_hold: false,
            dig_walk: false,
            dig_rev: false,
        };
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
        if let Some(k) = a.crane_shape {
            app.scene.crane_shape = k.min(crate::citygfx::SHAPES - 1);
        }
        if let Some(k) = a.pattern {
            app.scene.pattern = k.min(crate::dither::N - 1);
        }
        if let Some(k) = a.mech {
            app.sel = k % Ch::N;
            app.prefs.chassis = MECH_ORDER[app.sel];
        }
        if let Some(k) = a.place {
            app.prefs.biome = Biome::ALL[k % Biome::N];
        }
        if a.free || a.battle.is_some() {
            app.prefs.mission = None;
            app.g.grid_ground = !a.old_ground;
            app.g.grid_fine = !a.coarse_ground;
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
                if a.dig_surf {
                    surf_tube(&mut app.g);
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
            }
            if a.city {
                city_mode(&mut app.g);
                if a.crane_look {
                    crane_look(&mut app.g);
                }
                if a.crane_close {
                    // From the side and a little below, near the tip: the limb's end, its eyes,
                    // the claw on the boulder.
                    let cr = &app.g.cities[0].crane;
                    let tip = cr.trolley + v3(0., crate::citygfx::HANG, 0.);
                    let top = cr.top();
                    let out = v3(cr.trolley.x - top.x, 0., cr.trolley.z - top.z).norm();
                    let side = v3(out.z, 0., -out.x);
                    let mid = (tip + cr.hook) * 0.5;
                    app.crowd_cam = Some(Cam {
                        eye: mid + out * 22. + side * 20. - v3(0., 2., 0.),
                        at: mid - out * 2.,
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
            }
            if a.ore_look {
                app.crowd_cam = Some(ore_look(&mut app.g));
            }
            if a.dither_look {
                app.crowd_cam = Some(dither_look(&mut app.g, &mut app.scene));
            }
            if let Some(a) = a.crowd_look {
                app.crowd_cam = Some(crowd_lineup(&mut app.g, &mut app.scene, a));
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
                if a.dig_walk || a.dig_surf || a.dig_air {
                    (i.thr, i.turn) = (1., if a.dig_surf || a.dig_air { 0. } else { 0.15 });
                }
                i.missile |= a.dig_rev;
                if a.crane_look {
                    // The trolley run out and back in, then let go, so the boulder swings.
                    let run = a.skip - 0.8;
                    i.thr = if t < run * 0.5 {
                        1.
                    } else if t < run {
                        -1.
                    } else {
                        0.
                    };
                }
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
                if self.dig_hold {
                    (i.energy, i.thr) = (true, 1.);
                }
                if self.dig_walk {
                    (i.thr, i.turn) = (
                        1.,
                        if self.g.digger.as_ref().is_some_and(|d| d.ball) {
                            0.
                        } else {
                            0.15
                        },
                    );
                }
                i.missile |= self.dig_rev;
                if zoom_pressed(&self.raw) {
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
                    (i.up, i.next_city) = (false, false);
                }
                if n > 0 {
                    let ms = ((self.plat.now() - t_sim) * 1e3 / n as f64) as f32;
                    self.sim_ms += (ms - self.sim_ms) * 0.1;
                }
                self.dig_view = match &self.g.digger {
                    Some(d) => Some(match self.dig_orbit {
                        Some(a) => {
                            let y = d.heading + a;
                            Cam {
                                eye: d.pos + v3(y.sin() * 13., 3.5, y.cos() * 13.),
                                at: d.pos - v3(0., 0.8, 0.),
                                fov: 0.9,
                                roll: 0.,
                            }
                        }
                        None => self.dig_cam.update(&self.g, d, dt as f32),
                    }),
                    None => {
                        self.dig_cam = Default::default();
                        None
                    }
                };
                self.god_view = match self.g.god {
                    Some(c) => Some(self.god_cam.update(&self.g, c, dt as f32)),
                    None => {
                        self.god_cam.reset();
                        None
                    }
                };
                let p = self.g.p();
                match (&self.cam, &self.dig_view, &self.god_view) {
                    (Some(c), _, _) => self.audio.listener(c.pos, c.yaw),
                    (None, Some(v), _) => self.audio.listener(v.eye, self.dig_cam.yaw()),
                    (None, None, Some(v)) => self.audio.listener(v.eye, self.god_cam.yaw()),
                    (None, None, None) => self.audio.listener(self.g.eye, p.view_yaw()),
                }
                if p.jet.charge > 0. && self.prefs.rumble {
                    let c = p.jet.charge;
                    self.plat.rumble(0.15 * c, 0.1, 40); // charging the jets hums in the hands
                }
                if self.g.state == State::Debrief {
                    (self.screen, self.sel) = (Screen::Debrief, 0);
                    self.plat.relative_mouse(false);
                    if self.g.won {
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
            if in_match {
                let free = self.cam.as_ref().map(|c| Cam {
                    eye: c.pos,
                    at: c.pos + c.dir(),
                    fov: self.prefs.fov * PI / 180.,
                    roll: 0.,
                });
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
                let free = free
                    .or(pit)
                    .or(self.crowd_cam)
                    .or(self.dig_view)
                    .or(self.god_view);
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
                let o = HudOpts {
                    scale: self.prefs.hud_scale,
                    debug: self.debug,
                    fps: self.fps,
                    draws: self.gl.draws,
                    tris: self.gl.tris,
                    sim_ms: self.sim_ms,
                    draw_ms: self.draw_ms,
                    pad: self.plat.has_pad(),
                };
                draw_hud(&mut self.hud, &mut self.gl, &self.g, &vp, &o);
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
                    break;
                }
            }
        }
        if !self.tool_run {
            self.prefs.save();
        }
    }
}

/// The tools' `--dig-surf`: a tube 12 m down, straight 30 m and then bending right round a
/// circle 30 m across, dug out, and the digger curled in it at 26 m/s.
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
    for w in path.windows(2) {
        g.ter.dig(w[0], w[1], 3.);
    }
    g.tubes.list.push(path);
    let d = g.digger.as_mut().unwrap();
    d.pos = o + f * 2. - v3(0., 0.8, 0.);
    (d.ball, d.vel, d.roll_w, d.cam_yaw) = (true, f * 26., 26., h);
}

/// The tools' `--crane-look`: the first city's crane with a boulder on its hook (the trolley run
/// over the nearest one in reach, the hook dropped onto it, A pressed).
fn crane_look(g: &mut stompy_sim::Game) {
    use stompy_sim::city::{self, REACH};
    let Some(cr) = g.cities.first().map(|c| c.crane.clone()) else {
        return;
    };
    let near = (0..g.boulders.len())
        .filter(|&b| {
            hypot2(
                g.boulders[b].pos.x - cr.base.x,
                g.boulders[b].pos.z - cr.base.z,
            ) < REACH
        })
        .min_by(|&a, &b| {
            let d = |k: usize| {
                hypot2(
                    g.boulders[k].pos.x - cr.base.x,
                    g.boulders[k].pos.z - cr.base.z,
                )
            };
            d(a).total_cmp(&d(b))
        });
    let Some(b) = near else {
        return;
    };
    let at = g.boulders[b].pos;
    let r = g.boulders[b].r(city::ore_in(g, b));
    let crane = &mut g.cities[0].crane;
    crane.trolley = v3(at.x, crane.top().y, at.z);
    crane.hook = at + v3(0., r + 0.5, 0.);
    crane.cable = crane.trolley.y - crane.hook.y;
    crane.look = (at.x - crane.base.x).atan2(at.z - crane.base.z) + 0.9;
    let grab = Input {
        jets: true,
        ..Default::default()
    };
    city::control(g, &grab, 1. / 60.);
    g.cities[0].crane.cable = 16.;
}

/// The tools' `--ore-look`: an ore pit dug 20 m from the digger's camp (a face of ore on its
/// floor), and a camera up and back from the camp looking across it to the pit.
fn ore_look(g: &mut stompy_sim::Game) -> Cam {
    let Some(camp) = g.crowd.camps.first().map(|c| c.pos) else {
        return Cam {
            eye: V3::ZERO,
            at: v3(0., 0., 1.),
            fov: 1.,
            roll: 0.,
        };
    };
    let at = camp + v3(20., 0., 0.);
    let top = g.ter.height(at.x, at.z);
    g.ter
        .dig(v3(at.x, top + 1., at.z), v3(at.x, top - 3., at.z), 4.);
    let floor = v3(at.x, g.ter.height(at.x, at.z), at.z);
    stompy_sim::crowd::reveal(g, floor);
    let mid = camp + v3(10., 0., 0.);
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
        eye: mid + v3(-6., 9., -16.),
        at: mid + v3(0., 0.5, 0.),
        fov: 1.0,
        roll: 0.,
    }
}

/// The tools' `--dither-look`: everything the dither touches in one view, to compare its patterns
/// on (`--pattern`). A camera low behind your demigod, looking past it at the sky's gradient;
/// demigods standing still from 25 m to 420 m, out into the fog; tiny robots at your feet; a
/// crater; and a row of smoke puffs, each further through dissolving than the one before.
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
}
