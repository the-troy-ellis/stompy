//! The headless sim tests: the invariants and the acceptance criteria of the specs, a file per
//! area. Helpers a file shares with the others are `pub(crate)`.
#![allow(clippy::needless_range_loop)]
#[path = "../common/mod.rs"]
mod common;
use common::*;
use stompy_sim::beams::MELT_T;
use stompy_sim::combat::damage;
use stompy_sim::geom::{center_of, torso_frame};
use stompy_sim::melee::{knock, melee_of, melee_press, punch_arm};
use stompy_sim::spring::Spring;

mod biting;
mod breaking;
mod cities;
mod city_menus;
mod cursor;
mod dash;
mod deeds;
mod devotion;
mod digging;
mod driving;
mod dug_ground;
mod fighting;
mod furnace;
mod hauling;
mod hopping;
mod knockdown;
mod lasers;
mod marks;
mod moods;
mod ore_chunks;
mod ore_loop;
mod printing;
mod raids;
mod records;
mod sticks;
mod stress;
mod strip;
mod stroll;
mod third_body;
mod tour;
mod track;
mod undermined;
mod works;
use digging::*;
use dug_ground::*;
