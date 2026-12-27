//! Walking the Hall of Legends (docs/specs/29-legends.md, part 3): the only place in the game
//! you're one of the tiny robots. No match is running. `hallway.rs` is the place and who's in
//! it, `scene/hall.rs` draws it, `crate::hall` is what's kept.
use super::*;
use crate::dots::{cell, Page, Print, H, LINES, PAPER, W};
use crate::hall::Place;
use crate::hallway::*;
use crate::models::{BOT_CHEER, BOT_STRIDE, BOT_WALK_FRAMES};
use crate::prints;
use crate::scene::{BotAt, HallView};
use stompy_sim::deeds::Feeling;
use stompy_sim::records::Odd;
use stompy_sim::rng::Rng;

/// How tall a tiny robot is (as in a match).
const TALL: f32 = 1.6;
/// How long the hall's name and the buttons stay up as you come in (s).
const HELLO: f32 = 5.;

pub(super) struct Visit {
    /// Your demigod, in a game of its own.
    g: Game,
    panels: Vec<Panel>,
    you: You,
    shape: usize,
    others: Vec<Bot>,
    rng: Rng,
    t: f32,
    /// The panel you're looking at.
    lit: Option<usize>,
    /// The bare places' pictures still to make.
    bare: Vec<usize>,
    /// The next blink of the great eye.
    blink: f32,
    open: Option<Open>,
    /// The tools: it walks by itself.
    walks: bool,
}
/// The tools' walk: down the hall, looking up at either side, to your demigod's feet, and a cheer.
fn tool_walk(you: &You, t: f32, dt: f32) -> Sticks {
    let there = you.pos.z < STEP_R + 9.;
    let (yaw, pitch) = if there {
        (PI, 0.5)
    } else {
        (PI + (t * 0.5).sin() * 0.7, 0.2 + 0.12 * (t * 0.8).sin())
    };
    let left = -wrap(yaw - PI).sin();
    let go = if there { 0. } else { 1. };
    Sticks {
        ahead: go * wrap(yaw - PI).cos(),
        left: go * left,
        yaw: wrap(yaw - you.yaw) * 3. * dt,
        pitch: (pitch - you.pitch) * 3. * dt,
        cheer: there && (t * 0.45).fract() < 0.03,
    }
}
/// A page up close, printed again.
struct Open {
    panel: usize,
    /// The place's legends, and which of them (none: the records).
    all: Vec<usize>,
    at: usize,
    t: f32,
    lines: usize,
    print: Option<(Print, (i32, i32))>,
}
impl Open {
    fn again(&mut self, gl: &Gl) {
        (self.t, self.lines) = (0., 0);
        if let Some((p, _)) = self.print.take() {
            p.free(gl);
        }
    }
}
fn bot_at(pos: V3, heading: f32, shape: usize, walked: f32, going: bool, cheer: f32) -> BotAt {
    // (twice as long a stride as it has, or at this pace its legs are a blur)
    let cycle = walked / (2. * BOT_STRIDE[shape]);
    let frame = if cheer > 0. && !going {
        BOT_CHEER
    } else if going {
        let f = (cycle.fract() * BOT_WALK_FRAMES as f32) as usize % BOT_WALK_FRAMES;
        f + if cheer > 0. { BOT_CHEER + 1 } else { 0 }
    } else {
        0
    };
    let hop = if cheer > 0. {
        (cheer * 9.).sin().abs() * 0.32
    } else if going {
        (cycle * TAU * 2.).sin().abs() * 0.05
    } else {
        0.
    };
    BotAt {
        m: M4::t(pos.x, pos.y + hop, pos.z) * M4::ry(heading) * M4::s1(TALL),
        shape,
        frame,
    }
}
impl App {
    /// In by the little door.
    pub(super) fn enter_hall(&mut self) {
        let mut panels = panels();
        panels.extend(signs(&self.hall.odds));
        let mut rng = Rng::new((self.plat.now() * 1e3) as u32 ^ 0x5eed);
        let n: Vec<usize> = panels
            .iter()
            .map(|p| match p.what {
                What::Place(p) => self.hall.at(p).len(),
                What::Board(_) => 1,
                What::Sign(_) => 0,
            })
            .collect();
        let mut bare = vec![];
        for (k, p) in panels.iter().enumerate() {
            let page = match p.what {
                What::Place(place) => match self.hall.shown(place) {
                    Some(l) => self.hall.legends[l].page.clone(),
                    None => {
                        if place != Place::Door {
                            bare.push(k);
                        }
                        Page::default()
                    }
                },
                What::Board(half) => prints::board(&self.hall.records, half),
                What::Sign(o) => prints::sign(&self.hall.odds, o),
            };
            self.scene.hang(&self.gl, panels.len(), k, page);
        }
        // (popped off the end: the ones by the door first)
        bare.reverse();
        self.visit = Some(Visit {
            g: prints::standing(self.prefs.chassis),
            you: You::default(),
            shape: rng.int(6),
            others: others(&panels, &n, &mut rng),
            panels,
            rng,
            t: 0.,
            lit: None,
            bare,
            blink: 4.,
            open: None,
            walks: false,
        });
        self.screen = Screen::Hall;
        self.plat.relative_mouse(true);
    }
    fn leave_hall(&mut self) {
        if let Some(o) = self.visit.take().and_then(|v| v.open) {
            if let Some((p, _)) = o.print {
                p.free(&self.gl);
            }
        }
        self.scene.close_hall(&self.gl);
        self.plat.relative_mouse(false);
        (self.screen, self.sel) = (Screen::Main, HALL_ROW);
    }
    /// A frame of it: what you press, everyone's steps, and the picture.
    pub(super) fn draw_hall(&mut self, m: &MenuPress, dt: f32, w: i32, h: i32) {
        let Some(mut v) = self.visit.take() else {
            return;
        };
        if v.open.is_some() {
            self.draw_open(&mut v, m, dt, w, h);
            self.visit = Some(v);
            return;
        }
        if m.back {
            self.click();
            self.visit = Some(v);
            self.leave_hall();
            self.gl.begin(w, h, PAPER);
            return;
        }
        v.t += dt;
        let i = to_input(&self.raw, &self.prefs.controls(), dt);
        let i = if self.tool_run { Input::default() } else { i };
        let cheer = self.raw.p(Pb::Y) || self.raw.kp(Key::E);
        let mut sticks = Sticks {
            ahead: i.thr,
            left: i.turn,
            yaw: clamp(i.twist, -1.5, 1.5) * 2.6 * dt + i.twist_by,
            pitch: clamp(i.pitch, -1.5, 1.5) * 1.8 * dt + i.pitch_by,
            cheer,
        };
        if v.walks {
            sticks = tool_walk(&v.you, v.t - HELLO, dt);
        }
        let cheer = sticks.cheer;
        let was = v.you.walked;
        let cheered = cheer && v.you.cheer <= 0.;
        v.you.step(&sticks, dt);
        // Little feet: a tick a step.
        let foot = |w: f32| (w / BOT_STRIDE[v.shape].max(0.7)).floor();
        if foot(v.you.walked) != foot(was) {
            self.audio.patter(foot(v.you.walked) as i32 % 2 == 0);
        }
        let quiet = v.others.iter().filter(|b| b.cheer > 0.).count();
        mind(&mut v.others, &v.you, cheered, &mut v.rng, dt);
        if cheered {
            self.audio.cheer(1.);
            // (they count those, and its sign goes up as you watch)
            self.hall.odds.note(Odd::Cheers, 1.);
            if self.keeps {
                self.hall.save_own();
            }
            let sign = What::Sign(Odd::Cheers);
            if let Some(k) = v.panels.iter().position(|p| p.what == sign) {
                let page = prints::sign(&self.hall.odds, Odd::Cheers);
                self.scene.hang(&self.gl, v.panels.len(), k, page);
            }
            // (it likes that)
            if hypot2(v.you.pos.x, v.you.pos.z) < 40. {
                v.g.pm().kill_t = v.g.time;
            }
            if self.prefs.rumble {
                self.plat.rumble(0., 0.35, 60);
            }
        } else if v.others.iter().filter(|b| b.cheer > 0.).count() > quiet {
            self.audio.cheer(0.3);
        }
        // Your demigod keeps an eye on you.
        let (you, p) = (v.you.pos, v.g.p());
        let off = wrap(you.x.atan2(you.z) - p.view_yaw());
        let level = (-(p.top() - p.soles())).atan2(hypot2(you.x, you.z));
        let look = Input {
            twist: clamp(off * 1.2, -0.35, 0.35),
            pitch: clamp((level * 0.8 - p.pitch) * 1.5, -0.3, 0.3),
            ..Default::default()
        };
        update(&mut v.g, &look, 1. / 60.);
        v.g.events.clear();
        v.blink -= dt;
        if v.blink < -0.24 {
            v.blink = v.rng.range(2.5, 8.);
        }
        // One bare place's picture a frame.
        if let Some(k) = v.bare.pop() {
            if let What::Place(Place::Foe(foe, way)) = v.panels[k].what {
                let page = prints::bare(&mut self.scene, &mut self.gl, foe, way, w, h);
                self.scene.hang(&self.gl, v.panels.len(), k, page);
            }
        }
        let (eye, dir) = v.you.eye();
        v.lit = looked_at(&v.panels, eye, dir).filter(|&k| match v.panels[k].what {
            What::Place(p) => self.hall.shown(p).is_some(),
            What::Board(_) | What::Sign(_) => true,
        });
        let y = &v.you;
        let speed = (y.walked - was) / dt.max(1e-4);
        let mut me = bot_at(y.pos, y.heading, v.shape, y.walked, speed > 0.4, y.cheer);
        // (it leans back to look up, as you do)
        me.m = me.m * M4::rx(-0.35 * y.pitch.max(0.));
        let mut bots = vec![me];
        for (n, b) in v.others.iter().enumerate() {
            let mut at = bot_at(b.pos, b.heading, b.shape, b.walked, b.going, b.cheer);
            if b.kneels && b.cheer <= 0. && !b.going {
                let bow = 0.45 + 0.35 * (v.t * 2.2 + n as f32 * 0.9).sin();
                at.frame = BOT_CHEER;
                at.m = at.m * M4::t(0., -0.08, 0.) * M4::rx(bow) * M4::s(1., 0.72, 1.);
            } else {
                at.m = at.m * M4::rx(-0.4 * b.up);
            }
            // (not one that's in your eyes)
            if (b.pos + v3(0., eye.y, 0.) - eye).len() > 2.2 {
                bots.push(at);
            }
        }
        let view = HallView {
            g: &v.g,
            eye,
            dir,
            panels: &v.panels,
            lit: v.lit,
            bots,
            gaze: v.you.pos,
            open: if v.blink < 0. {
                (v.blink + 0.12).abs() / 0.12
            } else {
                1.
            },
        };
        self.scene.draw_hall(&mut self.gl, &view, w, h);
        self.hall_words(&v, w as f32, h as f32);
        if m.accept {
            if let Some(k) = v.lit {
                self.click();
                let (all, at) = match v.panels[k].what {
                    What::Place(p) => {
                        let all = self.hall.at(p);
                        let shown = self.hall.shown(p);
                        let at = all.iter().position(|&l| Some(l) == shown).unwrap_or(0);
                        (all, at)
                    }
                    What::Board(_) | What::Sign(_) => (vec![], 0),
                };
                v.open = Some(Open {
                    panel: k,
                    all,
                    at,
                    t: 0.,
                    lines: 0,
                    print: None,
                });
            }
        }
        self.visit = Some(v);
    }
    fn hall_words(&mut self, v: &Visit, w: f32, h: f32) {
        let s = h / 800.;
        let pad = self.plat.has_pad();
        if v.t < HELLO {
            self.hud.text_c(
                w / 2.,
                60. * s,
                5. * s,
                stompy_sim::data::names::HALL_NAME,
                WHITE,
            );
            let keys = if pad {
                "A  LOOK CLOSER     Y  CHEER     B  OUT"
            } else {
                "ENTER  LOOK CLOSER     E  CHEER     ESC  OUT"
            };
            self.hud.text_c(w / 2., h - 60. * s, 2. * s, keys, AMBER);
        } else if v.lit.is_some() {
            let key = if pad {
                "A  LOOK CLOSER"
            } else {
                "ENTER  LOOK CLOSER"
            };
            self.hud.text_c(w / 2., h - 60. * s, 2. * s, key, AMBER);
        }
    }
    /// A page up close: printed again, the others of its place either side of it.
    fn draw_open(&mut self, v: &mut Visit, m: &MenuPress, dt: f32, w: i32, h: i32) {
        let o = v.open.as_mut().unwrap();
        let n = o.all.len();
        if m.back {
            self.click();
            o.again(&self.gl);
            v.open = None;
            self.gl.begin(w, h, PAPER);
            return;
        }
        let secs = |f: Option<Feeling>| f.map_or(0.6, prints::seconds);
        let feeling = |o: &Open, hall: &crate::hall::Hall| {
            let l = o.all.get(o.at);
            l.map(|&l| hall.legends[l].feeling)
        };
        if (m.left || m.right) && n > 1 {
            o.at = (o.at + if m.right { 1 } else { n - 1 }) % n;
            self.audio.click();
            o.again(&self.gl);
        } else if m.accept {
            // All of it at once; then from the top again.
            if o.t < secs(feeling(o, &self.hall)) {
                o.t = secs(feeling(o, &self.hall));
            } else {
                o.again(&self.gl);
            }
        }
        let shown = |hall: &crate::hall::Hall| {
            let l = &hall.legends[o.all[o.at]];
            l.place().and_then(|p| hall.shown(p)) == Some(o.all[o.at])
        };
        if (self.raw.p(Pb::X) || self.raw.kp(Key::X)) && n > 1 && !shown(&self.hall) {
            // This one goes up on the wall.
            let l = o.all[o.at];
            if self.keeps {
                self.hall.hang(l);
            }
            let page = self.hall.legends[l].page.clone();
            self.scene.hang(&self.gl, v.panels.len(), o.panel, page);
            self.audio.print_line(true);
            if self.prefs.rumble {
                self.plat.rumble(0.7, 0.2, 90);
            }
        }
        if o.print.as_ref().is_none_or(|p| p.1 != (w, h)) {
            let page = match (v.panels[o.panel].what, o.all.get(o.at)) {
                (_, Some(&l)) => self.hall.legends[l].page.clone(),
                (What::Board(half), _) => prints::board(&self.hall.records, half),
                (What::Sign(o), _) => prints::sign(&self.hall.odds, o),
                _ => Page::default(),
            };
            if let Some((old, _)) = o.print.replace((Print::new(&self.gl, &page), (w, h))) {
                old.free(&self.gl);
            }
        }
        o.t += dt.min(0.05);
        let f = feeling(o, &self.hall);
        let out = match f {
            Some(f) => prints::printed(f, o.t),
            None => (o.t / secs(None)).min(1.) * LINES as f32,
        };
        if out as usize > o.lines {
            o.lines = out as usize;
            let last = o.lines >= LINES;
            self.audio.print_line(last);
            if self.prefs.rumble && !self.prefs.reduced_motion {
                let (low, high, ms) = if last {
                    (0.7, 0.2, 90)
                } else {
                    (0.05, 0.28, 22)
                };
                self.plat.rumble(low, high, ms);
            }
        }
        self.gl.begin(w, h, PAPER);
        if let Some((p, _)) = &o.print {
            p.draw(&mut self.gl, w, h, out, 0.);
        }
        if n > 1 && o.t > secs(f) {
            // What there is to press, on a strip along the foot of it.
            let c = cell(w, h);
            let (x, y) = (
                (w as f32 - W as f32 * c) / 2.,
                (h as f32 + H as f32 * c) / 2. - 13. * c,
            );
            let hung = shown(&self.hall);
            let hang = match (hung, self.plat.has_pad()) {
                (true, _) => "ON THE WALL",
                (_, true) => "X  HANG IT",
                _ => "X  HANG IT INSTEAD",
            };
            let line = format!("< >  {} OF {n}   {hang}", o.at + 1);
            let k = 2. * (h as f32 / 800.);
            let wide = Hud::text_w(k, &line) + 6. * k;
            let x = x + W as f32 * c - wide - 2. * c;
            self.hud.rect(x, y, wide, 11. * c, [0.03, 0.03, 0.05]);
            self.hud.text(x + 3. * k, y + 3. * c, k, &line, AMBER);
        }
    }
    /// The tools: here, looking this way (degrees), some page open.
    pub(super) fn tool_hall(
        &mut self,
        [x, z, yaw, pitch]: [f32; 4],
        open: Option<usize>,
        walks: bool,
    ) {
        self.enter_hall();
        let Some(v) = &mut self.visit else { return };
        v.you.pos = v3(x, 0., z);
        (v.you.yaw, v.you.pitch) = (yaw * PI / 180., pitch * PI / 180.);
        v.you.heading = v.you.yaw;
        (v.t, v.walks) = (HELLO, walks);

        if let Some(k) = open {
            let all = match v.panels[k].what {
                What::Place(p) => self.hall.at(p),
                What::Board(_) | What::Sign(_) => vec![],
            };
            v.open = Some(Open {
                panel: k,
                all,
                at: 0,
                t: 0.,
                lines: 0,
                print: None,
            });
        }
    }
}
