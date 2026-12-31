//! Every display name and line of text, in one place. Code, saves and data use
//! keys; the owner names things after seeing them, so renaming is a change here
//! and nowhere else.
use super::*;
use crate::keyed;

/// Every one the owner's, confirmed.
pub fn chassis_name(c: Ch) -> &'static str {
    match c {
        Ch::Kestrel => "BARRY",
        Ch::Jackal => "SKEDADDLE",
        Ch::Warden => "SLOWPOKE",
        Ch::Puncher => "PURPLE PUNCHER",
        Ch::Light1 => "BIG TROUBLE",
        Ch::Sniper1 => "LONG LARRY",
        // (the test's, from its worn sign, NO RIDERS: docs/specs/32-oride.md)
        Ch::Hopper => "ORIDE",
    }
}
/// The digger (docs/specs/09-ground.md, part 4): a placeholder until the owner names it.
pub const DIGGER_NAME: &str = "DIGGER";
/// A city's surgeon, its furnace and the metal it makes (docs/specs/13-furnace-and-surgeon.md),
/// BUILD, a storey, and a city: placeholders until the owner names them.
pub const SURGEON_NAME: &str = "SURGEON";
pub const FURNACE_NAME: &str = "FURNACE";
pub const METAL_NAME: &str = "METAL";
pub const BUILD_NAME: &str = "BUILD";
pub const STOREY_NAME: &str = "STOREY";
/// What carries metal about a factory city (a placeholder, as the shops' are).
pub const PIPE_NAME: &str = "PIPE";
/// What the surgeon rolls on, where it stays, and a shop of any kind (placeholders).
pub const TRACK_NAME: &str = "TRACK";
pub const STAY_NAME: &str = "STAY HERE";
pub const SHOP_NAME: &str = "SHOP";
/// The cockpit's lines about a factory city, while you're off in a body.
pub const PIPE_BROKEN: &str = "Pipe broken.";
pub const TRACK_BROKEN: &str = "Track broken.";
pub const SURGEON_OUT: &str = "Surgeon down. It will get up.";
/// The buildings (placeholders).
pub fn building_name(k: crate::print::Kind) -> &'static str {
    match k {
        crate::print::Kind::Home => "HOME",
        crate::print::Kind::Temple => "TEMPLE",
        crate::print::Kind::Legs => "LEG SHOP",
        crate::print::Kind::Body => "BODY SHOP",
        crate::print::Kind::Guns => "WEAPON SHOP",
        crate::print::Kind::Post => "ORE POST",
    }
}
pub fn city_name(kind: Ch) -> String {
    format!("{} TOWN", chassis_name(kind))
}
/// Every one the owner's, confirmed.
pub fn weapon_name(w: Wpn) -> &'static str {
    match w {
        Wpn::Laser => "BIG ZAPPER",
        Wpn::Mlaser => "LIL ZAPPER",
        Wpn::Ac => "BIG BOOMER",
        Wpn::Lrm => "ANGRY BEES",
        Wpn::Fusion => "OOPS BUTTON",
        Wpn::Ppc => "ANGRY ZAPPER",
        Wpn::Plaser => "BLINKY",
        Wpn::Srm => "FIRECRACKERS",
        Wpn::Gauss => "BIG BONKER",
        Wpn::Mg => "RATATAT",
        Wpn::Flamer => "TOASTER",
    }
}
/// What the menu says about each mech, in the board-book voice.
pub fn chassis_role(c: Ch) -> &'static str {
    match c {
        Ch::Kestrel => "IT DOES A LITTLE OF EVERYTHING.",
        Ch::Jackal => "IT RUNS FAST. IT BREAKS FAST.",
        Ch::Warden => "FOUR LEGS. SLOW. DOES NOT STOP.",
        Ch::Puncher => "IT PUNCHES.",
        Ch::Light1 => "IT IS SMALL. IT IS RUDE.",
        Ch::Sniper1 => "LONG LEGS. LONG GUN.",
        Ch::Hopper => "IT WALKS. IT WOULD RATHER HOP.",
    }
}
pub fn chassis_kit(c: Ch) -> &'static str {
    match c {
        Ch::Kestrel => "2X BIG ZAPPER - BIG BOOMER - ANGRY BEES - OOPS BUTTON",
        Ch::Jackal => "2X LIL ZAPPER - OOPS BUTTON",
        Ch::Warden => "BIG ZAPPER - BIG BOOMER - ANGRY BEES - OOPS BUTTON",
        Ch::Puncher => "BIG BOOMER - FIRECRACKERS - OOPS BUTTON - FISTS",
        Ch::Light1 => "FIRECRACKERS - LIL ZAPPER - RATATAT - OOPS BUTTON",
        Ch::Sniper1 => "BIG BONKER - ANGRY ZAPPER - LIL ZAPPER - OOPS BUTTON",
        Ch::Hopper => "2X LIL ZAPPER - OOPS BUTTON",
    }
}
pub fn cat_label(c: Cat) -> &'static str {
    ["ENERGY", "BALLISTIC", "MISSILE", "FUSION"][c.i()]
}
pub fn section_name(s: Sec) -> &'static str {
    ["Torso", "Left arm", "Right arm", "Left leg", "Right leg"][s.i()]
}
pub fn diff_label(d: Diff) -> &'static str {
    ["EASY", "NORMAL", "HARD"][d.i()]
}
pub fn biome_name(b: Biome) -> &'static str {
    ["DUSK DESERT", "GLACIER", "VOLCANIC PLAIN", "FOREST"][b.i()]
}
pub fn time_name(t: TimeOfDay) -> &'static str {
    ["DAY", "DUSK", "NIGHT", "DAWN"][t.i()]
}
keyed!(/// The debrief's one word: drafts until the owner picks.
    Verdict { Won, Untouched, Punched, Lost, Awkward, Flattened });
pub fn verdict(v: Verdict) -> &'static str {
    [
        "STOMPED.",
        "UNTOUCHED.",
        "PUNCHED.",
        "SQUASHED.",
        "AWKWARD.",
        "FLATTENED.",
    ][v.i()]
}
keyed!(/// The cockpit voice's pools: the first line is flat, the rest are dry.
    Vo { Kill, KillPunch, KillStomp, LegLost, ArmLost, LegsLost, Shutdown, Online, Complete, Failed, Inbound });
pub fn voice_pool(v: Vo) -> &'static [&'static str] {
    match v {
        Vo::Kill => &["Target destroyed.", "Target stomped.", "That one is done."],
        Vo::KillPunch => &["Target punched.", "Fist contact confirmed."],
        Vo::KillStomp => &["Target stomped.", "Target stomped. Literally."],
        Vo::LegLost => &[
            "Leg destroyed.",
            "Leg destroyed. Recommend hopping.",
            "Leg destroyed. Speed is now optional.",
        ],
        Vo::ArmLost => &["Arm destroyed.", "Arm destroyed. We have another."],
        Vo::LegsLost => &["Legs destroyed.", "Legs destroyed. We are now a turret."],
        Vo::Shutdown => &["Reactor shutdown.", "Reactor shutdown. Please hold."],
        Vo::Online => &["Reactor online.", "Reactor online. Carry on."],
        Vo::Complete => &["Mission complete.", "Mission complete. Good stomping."],
        Vo::Failed => &["Mission failed."],
        Vo::Inbound => &["Reinforcements inbound."],
    }
}
/// Your temple fallen (the owner, 2026-12-09: "keep").
pub const TEMPLE_DOWN: &str = "Temple down.";
/// Raids and embers (docs/specs/21-raids.md): drafts until the owner picks.
pub const RAID: &str = "Raiders inbound.";
pub const EMBER_TAKEN: &str = "Ember aboard. Do not fall over.";
pub const EMBER_OUT: &str = "Ember out.";
pub const FLAME_OUT: &str = "Flame out.";
pub const FLAME_BACK: &str = "Flame relit.";
pub const CITY_TAKEN: &str = "City taken.";
pub const CITY_LOST: &str = "City lost.";
pub const ALL_YOURS: &str = "Every flame is yours.";
pub const ALL_LOST: &str = "No flames left.";
/// What a city prints of your battle (docs/specs/28-printed-in-dots.md), by how it feels about you.
/// Drafts until the owner picks.
/// `n`: how many of that foe, that way.
pub fn print_line(
    d: crate::deeds::Deed,
    f: crate::deeds::Feeling,
    foe: Option<Ch>,
    n: usize,
) -> String {
    use crate::deeds::{Deed::*, Feeling::*};
    let who = foe.map_or("FOE", chassis_name);
    let who = match n {
        0 | 1 => format!("A {who}"),
        2..=9 => {
            const N: [&str; 8] = [
                "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE",
            ];
            format!("{} {who}S", N[n - 2])
        }
        _ => format!("MANY {who}S"),
    };
    let plain = match d {
        Lost => "IT LAY DOWN".to_string(),
        Stomp => format!("IT STOOD ON {who}"),
        Light => "IT MADE A BIG LIGHT".to_string(),
        Punch => format!("IT PUNCHED {who}"),
        Shot => format!("IT BROKE {who}"),
        Walk => "IT WENT FOR A WALK".to_string(),
    };
    match (f, d) {
        (Devoted, Walk) | (AtEase, _) => plain + ".",
        (Devoted, _) => plain + " FOR US.",
        (Afraid, Lost) => "IT FELL DOWN. IT WILL GET UP.".into(),
        (Afraid, Stomp | Shot) => "IT CAME BACK.".into(),
        (Afraid, Light) => "IT MADE THE LIGHT.".into(),
        (Afraid, Punch) => "IT HAS FISTS.".into(),
        (Afraid, Walk) => "IT IS LOOKING.".into(),
        (Apathetic, Lost) => "IT IS HAVING A NAP. SO AM I.".into(),
        (Apathetic, Stomp) => "I DUNNO. I WAS MUNCHING.".into(),
        (Apathetic, Light) => "WHO LEFT THE LIGHT ON.".into(),
        (Apathetic, Punch) => "I HEARD A NOISE. IT WAS LUNCH.".into(),
        (Apathetic, Shot) => "I WAS ON MY BREAK.".into(),
        (Apathetic, Walk) => "IT WENT OUT. WE HAD LUNCH.".into(),
    }
}
/// Under a devoted city's line.
pub const PRINT_SEEN: &str = "WE SAW IT.";
/// Under a line, when an arm was gone by then, or both.
pub const PRINT_ARMS: [&str; 2] = ["IT HAD ONE ARM.", "IT HAD NO ARMS."];
/// The Hall of Legends (docs/specs/29-legends.md): the owner's name for it, and its records'
/// (drafts).
pub const HALL_NAME: &str = "HALL OF LEGENDS";
pub fn feat_name(f: crate::records::Feat) -> &'static str {
    [
        "FARTHEST SHOVE",
        "MOST IN ONE BATTLE",
        "MOST STOOD ON",
        "QUICKEST WIN",
        "MOST HURT AND STILL WON",
        "TIMES IT FELL",
    ][f.i()]
}
/// How good that was.
pub fn feat_line(f: crate::records::Feat, v: f32) -> String {
    use crate::records::Feat;
    let n = v as i32;
    match f {
        Feat::Shove => format!("{n} M"),
        Feat::Quick => format!("{}:{:02}", n / 60, n % 60),
        _ => n.to_string(),
    }
}
/// The odd things the tiny robots count (docs/specs/29-legends.md), on the hall's little signs:
/// two lines of ten letters at most. Drafts until the owner picks.
pub fn odd_name(o: crate::records::Odd) -> &'static str {
    use crate::records::Odd;
    match o {
        Odd::Naps => "NAPS",
        Odd::Air => "PUNCHED NOTHING",
        Odd::Lie => "LONGEST LIE DOWN",
        Odd::Small => "SMALL ONES STEPPED ON",
        Odd::Steps => "STEPS",
        Odd::Cheers => "CHEERS IN HERE",
    }
}
pub fn odd_line(o: crate::records::Odd, v: f64) -> String {
    match o {
        crate::records::Odd::Lie => format!("{} S", v.ceil() as u64),
        _ => (v as u64).to_string(),
    }
}
/// The top of the numbers page when you left a city's battle still going.
pub const WENT_HOME: &str = "WENT HOME";
/// The demo (docs/specs/23-demo.md): its name, and its lines. Drafts until the owner picks.
pub const TOUR_NAME: &str = "DEMO";
pub const TOUR_END: &str = "THAT IS THE DEMO. THERE IS MORE IN FREE PLAY.";
pub fn tip_line(t: crate::tour::Tip) -> &'static str {
    use crate::tour::Tip;
    match t {
        Tip::Walk => "WALK HOME.",
        Tip::Shoot => "SHOOT THE LITTLE ONE.",
        Tip::GoUp => "GO UP TO THE SURGEON.",
        Tip::Digger => "STEP INTO THE DIGGER.",
        Tip::Dig => "DIG OUT THE ORE.",
        Tip::Watch => "THEY ARE MAKING YOU A BIG ONE.",
        Tip::Big => "STEP INTO THE BIG ONE.",
        Tip::Ember => "STAND STILL BY YOUR FURNACE.",
        Tip::March => "CARRY THE FIRE TO THEIR CITY.",
        Tip::Punch => "PUNCH THE GUARDS.",
        Tip::Guards => "SHOOT THE GUARDS.",
        Tip::Stamp => "STAND BY THEIR FURNACE.",
        Tip::Light => "STAY THERE. LIGHT IT.",
        Tip::StepIn => "STEP INTO A MECH.",
        Tip::Wait => "WAIT. THEY WILL MAKE ANOTHER.",
        Tip::Done => "IT IS ALL YOURS.",
    }
}
/// Seconds between dry lines: at most one a minute.
pub const DRY_GAP: f32 = 60.;
/// Warnings stay flat, always.
pub const WARN_HEAT: &str = "Warning. Heat critical.";
pub const WARN_DAMAGE: &str = "Warning. Critical damage.";
pub const FUSION_LINE: &str = "Resonance discharge. Reactor overload. Torso damage.";
