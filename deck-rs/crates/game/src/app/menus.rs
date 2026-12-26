//! The menus: every screen but play, drawn and driven by the pad (or keys).
use super::*;

impl App {
    pub(super) fn rows(&mut self, rows: &[(&str, String)], x: f32, y: f32, s: f32) {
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
    pub(super) fn nav(&mut self, m: &MenuPress, n: usize) {
        if m.up {
            self.sel = (self.sel + n - 1) % n;
            self.click();
        }
        if m.down {
            self.sel = (self.sel + 1) % n;
            self.click();
        }
    }
    pub(super) fn screens(&mut self, m: &MenuPress, dt: f32) {
        let (w, h) = (self.hud.w, self.hud.h);
        let (s, cx) = (h / 800., w / 2.);
        self.t += dt;
        let d = (m.right as i32 - m.left as i32) as f32;
        match self.screen {
            Screen::Changes => {
                // WHAT'S NEW: the commits since the build you last played, newest first, once.
                let px = 1.8 * s;
                let width = ((w - 160. * s) / (6. * px)).max(20.) as usize;
                let lines = crate::changes::lines(&self.news, width);
                let (top, row) = (150. * s, 17. * s);
                let fits = ((h - 130. * s - top) / row).max(1.) as usize;
                let last = lines.len().saturating_sub(fits);
                let page = fits.saturating_sub(2).max(1);
                if m.down {
                    self.news_at = (self.news_at + 1).min(last);
                }
                if m.up {
                    self.news_at = self.news_at.saturating_sub(1);
                }
                if m.right {
                    self.news_at = (self.news_at + page).min(last);
                }
                if m.left {
                    self.news_at = self.news_at.saturating_sub(page);
                }
                self.hud.text(80. * s, 60. * s, 4. * s, "WHAT'S NEW", GREEN);
                let n = self.news.len();
                let what = format!(
                    "{n} {} SINCE YOU LAST PLAYED",
                    if n == 1 { "CHANGE" } else { "CHANGES" }
                );
                self.hud.text(80. * s, 106. * s, 2. * s, &what, DIM);
                // A solid panel behind the list, so the turntable's demigod doesn't show
                // through the words.
                self.hud.rect(
                    60. * s,
                    top - 12. * s,
                    w - 120. * s,
                    fits as f32 * row + 16. * s,
                    [0.07, 0.05, 0.09],
                );
                for (k, (first, l)) in lines.iter().skip(self.news_at).take(fits).enumerate() {
                    let y = top + k as f32 * row;
                    // The date dim, the words bright.
                    let split = if *first { 7 } else { 0 };
                    let head: String = l.chars().take(split).collect();
                    let rest: String = l.chars().skip(split).collect();
                    self.hud.text(80. * s, y, px, &head, DIM);
                    let x = 80. * s + split as f32 * 6. * px;
                    self.hud.text(x, y, px, &rest, WHITE);
                }
                if self.news_at < last {
                    self.hud
                        .text(80. * s, h - 112. * s, px, "MORE BELOW", AMBER);
                }
                let keys = if self.plat.has_pad() {
                    "A  CONTINUE     UP AND DOWN  SCROLL"
                } else {
                    "ENTER  CONTINUE     UP AND DOWN  SCROLL"
                };
                self.hud.text(80. * s, h - 70. * s, 2. * s, keys, AMBER);
                self.version_line(w, h, s);
                if m.accept || m.back {
                    if let Some(c) = self.news.first() {
                        self.prefs.seen_changes = c.hash.clone();
                        self.prefs.save();
                    }
                    self.screen = Screen::Title;
                    self.t = 0.;
                    self.click();
                }
            }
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
                let mut names = vec![TOUR_NAME, "CAMPAIGN", "FREE PLAY", "SETTINGS"];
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
                    self.tour = names[self.sel] == TOUR_NAME;
                    match names[self.sel] {
                        TOUR_NAME => self.start(),
                        "CAMPAIGN" => {
                            (self.screen, self.sel) =
                                (Screen::Missions, self.prefs.mission.unwrap_or(0))
                        }
                        "FREE PLAY" => (self.screen, self.sel) = (Screen::Free, 0),
                        "SETTINGS" => (self.screen, self.sel) = (Screen::Settings, 0),
                        "DEVELOPER" => {
                            (self.screen, self.sel, self.dev_page) = (Screen::Dev, 0, None)
                        }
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
                    (self.screen, self.sel) = (Screen::Main, 1);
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
                    rows.push(("CITY TEST", if p.city_test { "ON" } else { "OFF" }.into()));
                    rows.push(("FACTORY TEST", if p.factory { "ON" } else { "OFF" }.into()));
                    rows.push(("STRESS TEST", if p.stress { "ON" } else { "OFF" }.into()));
                }
                rows.push(("GO", String::new()));
                let go = rows.len() - 1;
                self.hud.text(
                    80. * s,
                    70. * s,
                    3. * s,
                    match (p.watch, battle, self.punchers_only()) {
                        _ if self.stress_testing() => "FREE PLAY  STRESS TEST",
                        _ if self.factory_testing() => "FREE PLAY  FACTORY TEST",
                        _ if self.city_testing() => "FREE PLAY  CITY TEST",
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
                        9 if p.dev => p.city_test = !p.city_test,
                        10 if p.dev => p.factory = !p.factory,
                        11 if p.dev => p.stress = !p.stress,
                        _ => {}
                    }
                }
                if m.accept && self.sel == go {
                    self.click();
                    self.prefs.mission = None;
                    if self.prefs.watch
                        || self.punchers_only()
                        || self.digging()
                        || self.stress_testing()
                    {
                        // Nobody to pick: you are only watching, a PURPLE PUNCHER or the digger.
                        self.start();
                    } else {
                        self.screen = Screen::Mech;
                        self.sel = idx(&MECH_ORDER, self.prefs.chassis);
                    }
                }
                if m.back {
                    (self.screen, self.sel) = (Screen::Main, 2);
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
                    (self.screen, self.sel) = (Screen::Main, 3);
                }
            }
            Screen::Dev => self.dev_screen(m, d, w, h, s),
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
                let tour = g.tour.is_some();
                let next =
                    !tour && g.won && self.prefs.mission.is_some_and(|mi| mi + 1 < MISSIONS.len());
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
                if tour && g.won {
                    self.hud.text_c(cx, 266. * s, 2. * s, TOUR_END, AMBER);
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
}
