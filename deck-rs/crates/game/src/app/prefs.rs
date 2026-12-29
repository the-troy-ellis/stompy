//! The saved settings (`~/.config/stompy-rs/settings.txt`) and the lists the menus step through.
use super::*;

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
    pub biome: Biome,
    pub time: TimeOfDay,
    pub foes: usize,
    /// Free Play's allies on your side: any (or more than eight foes) makes it a battle.
    pub allies: usize,
    /// What Free Play plays.
    pub play: Play,
    /// Developer mode (the owner, 2026-11-29: the default while the game is being made):
    /// Free Play's tests, and the DEVELOPER screen's options applied.
    pub dev: bool,
    /// The debug readout on from the start.
    pub dev_readout: bool,
    /// The mech flies itself.
    pub dev_demo: bool,
    /// The camera: an index into `DEV_CAMERAS`.
    pub dev_camera: usize,
    /// A test foe (an index into `MECH_ORDER`), this many metres in front of you at the start.
    pub dev_foe: Option<usize>,
    pub dev_foe_dist: f32,
    /// A fixed seed for Free Play and battles; 0 is a new one each time.
    pub dev_seed: u32,
    /// The newest change shown on WHAT'S NEW (its commit's hash; `changes`), so it shows only
    /// what came since.
    pub seen_changes: String,
    /// The cities' buildings placed by you in BUILD, instead of the city building what it needs
    /// (`stompy_sim::print::Build`; docs/specs/13-furnace-and-surgeon.md).
    pub dev_place: bool,
    /// The cockpit at home too (docs/specs/30-outside-at-home.md).
    pub dev_home_in: bool,
}
/// What Free Play plays, in the menu's order; the last four are developer mode's, to test with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Play {
    /// Your cities, their furnaces and surgeons, and a rival's (docs/specs/13-furnace-and-surgeon.md).
    City,
    /// You against foes; with allies, or many foes, a battle of two armies.
    Battle,
    /// The same battle, watched with a free camera.
    Watch,
    /// You in the digger (docs/specs/09-ground.md, part 4).
    Digger,
    /// One city of yours built out, you at its edge (`state::city_test`).
    CityTest,
    /// One city you lay out yourself, nobody to fight (`state::factory_test`).
    FactoryTest,
    /// Everyone a PURPLE PUNCHER with only its fists.
    PunchersOnly,
    /// The worst case, to measure, watched (`stompy_sim::stress`).
    StressTest,
}
impl Play {
    pub(crate) const ALL: [Play; 8] = [
        Play::City,
        Play::Battle,
        Play::Watch,
        Play::Digger,
        Play::CityTest,
        Play::FactoryTest,
        Play::PunchersOnly,
        Play::StressTest,
    ];
    /// The ones there are to pick: all of them in developer mode.
    pub(crate) fn picks(dev: bool) -> &'static [Play] {
        &Self::ALL[..if dev { Self::ALL.len() } else { 4 }]
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Play::City => "CITY",
            Play::Battle => "BATTLE",
            Play::Watch => "WATCH",
            Play::Digger => "DIGGER",
            Play::CityTest => "CITY TEST",
            Play::FactoryTest => "FACTORY TEST",
            Play::PunchersOnly => "PUNCHERS ONLY",
            Play::StressTest => "STRESS TEST",
        }
    }
    /// What it is, in a line.
    pub(crate) fn line(self) -> &'static str {
        match self {
            Play::City => "TWO CITIES ARE YOURS. ONE IS NOT.",
            Play::Battle => "YOU FIGHT. SOMEONE FALLS DOWN.",
            Play::Watch => "THEY FIGHT. YOU FLY ROUND AND LOOK.",
            Play::Digger => "YOU ARE THE DIGGER. DIG.",
            Play::CityTest => "ONE BIG CITY, ALL BUILT. YOU STAND OUTSIDE.",
            Play::FactoryTest => "ONE SMALL CITY. YOU BUILD IT.",
            Play::PunchersOnly => "EVERYONE PUNCHES. NOBODY SHOOTS.",
            Play::StressTest => "TOO MUCH OF EVERYTHING. IT IS TO MEASURE.",
        }
    }
    /// A battle, that ends when a side is gone: it needs a foe.
    pub(crate) fn ends(self) -> bool {
        matches!(self, Play::Battle | Play::Watch | Play::PunchersOnly)
    }
    /// You pick a demigod to start in. (Else you only watch, or it's picked for you.)
    pub(crate) fn picks_mech(self) -> bool {
        matches!(self, Play::City | Play::Battle | Play::CityTest)
    }
    /// It comes with ALLIES to choose, and with ENEMIES.
    pub(crate) fn allies(self) -> bool {
        self.ends()
    }
    pub(crate) fn foes(self) -> bool {
        !matches!(self, Play::FactoryTest | Play::StressTest)
    }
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
            biome: Biome::Dusk,
            time: TimeOfDay::Dusk,
            foes: 3,
            allies: 0,
            play: Play::City,
            dev: true,
            dev_readout: false,
            dev_demo: false,
            dev_camera: 0,
            dev_foe: None,
            dev_foe_dist: 40.,
            dev_seed: 0,
            dev_place: false,
            dev_home_in: false,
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
/// battle of two armies (specs/04-big-battles.md). None is a quiet look round, where there's no
/// battle to win (`Play::ends`).
pub(crate) const FOE_STEPS: [usize; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 16, 32, 64, 128];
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
                "biome" => p.biome = pick(Biome::ALL, v),
                "time" => p.time = pick(TimeOfDay::ALL, v),
                "foes" => p.foes = clamp(v, 0., FOE_STEPS[FOE_STEPS.len() - 1] as f32) as usize,
                "allies" => {
                    p.allies = clamp(v, 0., ALLY_STEPS[ALLY_STEPS.len() - 1] as f32) as usize
                }
                "play" => p.play = pick(&Play::ALL, v),
                "dev" => p.dev = v != 0.,
                "devReadout" => p.dev_readout = v != 0.,
                "devDemo" => p.dev_demo = v != 0.,
                "devCamera" => p.dev_camera = clamp(v, 0., (DEV_CAMERAS.len() - 1) as f32) as usize,
                "devFoe" => p.dev_foe = (v >= 0.).then(|| (v as usize).min(Ch::N - 1)),
                "devFoeDist" => p.dev_foe_dist = clamp(v, 20., 300.),
                "devSeed" => p.dev_seed = v.max(0.) as u32,
                "devPlace" => p.dev_place = v != 0.,
                "devHomeIn" => p.dev_home_in = v != 0.,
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
            "padSens={}\nmouseSens={}\ngyroSens={}\nfov={}\nvolume={}\ninvertY={}\ngyro={}\nrumble={}\nreducedMotion={}\nhudScale={}\ndither={}\nfullscreen={}\ndiff={}\nchassis={}\nbiome={}\ntime={}\nfoes={}\nallies={}\nplay={}\n",
            self.pad_sens, self.mouse_sens, self.gyro_sens, self.fov, self.volume, b(self.invert_y), idx(&GYROS, self.gyro), b(self.rumble), b(self.reduced_motion),
            self.hud_scale, self.dither, b(self.fullscreen), self.diff.i(), self.chassis.i(), self.biome.i(), self.time.i(), self.foes, self.allies, idx(&Play::ALL, self.play)
        );
        let s = s
            + &format!("devPlace={}\n", b(self.dev_place))
            + &format!("devHomeIn={}\n", b(self.dev_home_in))
            + &format!("seenChanges={}\n", self.seen_changes)
            + &format!(
            "dev={}\ndevReadout={}\ndevDemo={}\ndevCamera={}\ndevFoe={}\ndevFoeDist={}\ndevSeed={}\n",
            b(self.dev),
            b(self.dev_readout),
            b(self.dev_demo),
            self.dev_camera,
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
