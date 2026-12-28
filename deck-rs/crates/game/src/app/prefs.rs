//! The saved settings (`~/.config/stompy-rs/settings.txt`) and the lists the menus step through.
use super::*;
use stompy_sim::digger::TUNNEL_SIZES;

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
    /// Free Play's CITY (developer mode's): your cities, their furnaces and surgeons (docs/specs/13-furnace-and-surgeon.md).
    pub city: bool,
    /// Free Play's CITY TEST (developer mode's): one city of yours built out, for working on the
    /// cities (`state::city_test`). Before CITY and DIGGER.
    pub city_test: bool,
    /// Free Play's FACTORY TEST (developer mode's): `state::factory_test`. Before CITY TEST.
    pub factory: bool,
    /// Free Play's STRESS TEST (developer mode's): the worst case, to measure
    /// (`stompy_sim::stress`). Before everything else.
    pub stress: bool,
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
    /// The digger's tunnels, to compare (`stompy_sim::digger::DigOpts`): their size (an index
    /// into `TUNNEL_SIZES`) and gentle boring.
    pub dev_tunnel: usize,
    pub dev_gentle: bool,
    /// The newest change shown on WHAT'S NEW (its commit's hash; `changes`), so it shows only
    /// what came since.
    pub seen_changes: String,
    /// The cities' buildings placed by you in BUILD, instead of the city building what it needs
    /// (`stompy_sim::print::Build`; docs/specs/13-furnace-and-surgeon.md).
    pub dev_place: bool,
    /// No dashing (`stompy_sim::Game::no_dash`; docs/specs/15-dash.md).
    pub dev_no_dash: bool,
    /// The cockpit at home too (docs/specs/30-outside-at-home.md).
    pub dev_home_in: bool,
    /// The curled digger steered as it was, by the way it faces in its tunnels (`DigOpts::free`).
    pub dev_facing: bool,
    /// The gyro as it was before it climbed walls (`DigOpts::climb`).
    pub dev_no_climb: bool,
    /// Where the digger's camera looks from underground: an index into `TunnelView::ALL` (AT 45
    /// by default, the owner's pick).
    pub dev_tunnel_view: usize,
    /// The dither's pattern (`dither.rs`): 0 is the look, the rest are to compare against it.
    pub dev_pattern: usize,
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
            city_test: false,
            factory: false,
            stress: false,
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
            dev_tunnel: 1,
            dev_gentle: true,
            dev_place: false,
            dev_no_dash: false,
            dev_home_in: false,
            dev_facing: false,
            dev_no_climb: false,
            dev_tunnel_view: 1,
            seen_changes: String::new(),
        }
    }
}
/// Where the game keeps its settings and saved measurements: `~/.config/stompy-rs` (or under
/// `XDG_CONFIG_HOME`) on the Deck and Linux, `%APPDATA%\stompy-rs` on Windows.
pub(crate) fn config_dir() -> std::path::PathBuf {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty());
    let base = if cfg!(windows) {
        var("APPDATA").map(std::path::PathBuf::from)
    } else {
        var("XDG_CONFIG_HOME").map(std::path::PathBuf::from)
    };
    base.unwrap_or_else(|| {
        std::path::PathBuf::from(
            var("HOME")
                .or_else(|| var("USERPROFILE"))
                .unwrap_or_default(),
        )
        .join(".config")
    })
    .join("stompy-rs")
}
pub(crate) fn prefs_path() -> std::path::PathBuf {
    config_dir().join("settings.txt")
}
pub(crate) fn pick<T: Copy>(all: &[T], i: f32) -> T {
    all[(i.max(0.) as usize).min(all.len() - 1)]
}
pub(crate) fn idx<T: PartialEq>(all: &[T], v: T) -> usize {
    all.iter().position(|x| *x == v).unwrap_or(0)
}
/// Free Play's choices of numbers: up to eight foes is a skirmish; past that, or with allies, a
/// battle of two armies (specs/04-big-battles.md).
pub(crate) const FOE_STEPS: [usize; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 16, 32, 64, 128];
pub(crate) const ALLY_STEPS: [usize; 7] = [0, 4, 8, 16, 32, 64, 127];
/// The next step up or down a list from the value now (or the nearest step to it).
pub(crate) fn step_in(steps: &[usize], v: usize, d: i32) -> usize {
    let i = steps
        .iter()
        .position(|&s| s >= v)
        .unwrap_or(steps.len() - 1) as i32;
    steps[(i + d).clamp(0, steps.len() as i32 - 1) as usize]
}
pub(crate) const GYROS: [GyroMode; 3] = [GyroMode::Off, GyroMode::RightPad, GyroMode::Always];
/// Developer mode's cameras: the cockpit, or outside following your mech from this many radians
/// round from its nose (`--watch-from`).
pub(crate) const DEV_CAMERAS: [(&str, Option<f32>); 4] = [
    ("COCKPIT", None),
    ("OUTSIDE", Some(1.1)),
    ("BEHIND", Some(3.1)),
    ("IN FRONT", Some(0.)),
];
/// The cockpit's forced poses (`--cockpit-pose`), by number.
pub(crate) const POSES: usize = 14;
pub(crate) const POSE_NAMES: [&str; POSES] = [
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
impl Prefs {
    pub fn load() -> Prefs {
        match std::fs::read_to_string(prefs_path()) {
            Ok(s) => Prefs::parse(&s),
            Err(_) => Prefs::default(),
        }
    }
    /// The settings file's lines, over the defaults (a line it doesn't know is skipped).
    pub(crate) fn parse(s: &str) -> Prefs {
        let mut p = Prefs::default();
        for line in s.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            if k.trim() == "seenChanges" {
                p.seen_changes = v.trim().into();
                continue;
            }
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
                "cityTest" => p.city_test = v != 0.,
                "factoryTest" => p.factory = v != 0.,
                "stressTest" => p.stress = v != 0.,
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
                "devTunnel" => {
                    p.dev_tunnel = clamp(v, 0., (TUNNEL_SIZES.len() - 1) as f32) as usize
                }
                "devGentle" => p.dev_gentle = v != 0.,
                "devPlace" => p.dev_place = v != 0.,
                "devNoDash" => p.dev_no_dash = v != 0.,
                "devHomeIn" => p.dev_home_in = v != 0.,
                "devFacing" => p.dev_facing = v != 0.,
                "devNoClimb" => p.dev_no_climb = v != 0.,
                // (devLowView, then devTunnelView, were before AT 45 was the default, the owner's
                // pick, 2026-12-05: "45 is definitely the way to go"; read as they were, a saved
                // ABOVE would keep it, so they're not read.)
                "devTunnelCam" => p.dev_tunnel_view = clamp(v, 0., 2.) as usize,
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
    pub(crate) fn text(&self) -> String {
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
            + &format!("cityTest={}\n", b(self.city_test))
            + &format!("factoryTest={}\n", b(self.factory))
            + &format!("stressTest={}\n", b(self.stress))
            + &format!("devOldGround={}\n", b(self.dev_old_ground))
            + &format!("devGround2m={}\n", b(self.dev_fine_ground))
            + &format!("devPattern={}\n", self.dev_pattern)
            + &format!("devTunnel={}\n", self.dev_tunnel)
            + &format!("devGentle={}\n", b(self.dev_gentle))
            + &format!("devPlace={}\n", b(self.dev_place))
            + &format!("devNoDash={}\n", b(self.dev_no_dash))
            + &format!("devHomeIn={}\n", b(self.dev_home_in))
            + &format!("devFacing={}\n", b(self.dev_facing))
            + &format!("devNoClimb={}\n", b(self.dev_no_climb))
            + &format!("devTunnelCam={}\n", self.dev_tunnel_view)
            + &format!("seenChanges={}\n", self.seen_changes)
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
    pub(crate) fn controls(&self) -> ControlPrefs {
        ControlPrefs {
            pad_sens: self.pad_sens,
            mouse_sens: self.mouse_sens,
            gyro_sens: self.gyro_sens,
            invert_y: self.invert_y,
            gyro: self.gyro,
        }
    }
}
