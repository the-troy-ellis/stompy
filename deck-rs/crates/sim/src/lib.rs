//! Stompy's simulation. Headless and deterministic: it takes an input snapshot
//! and a fixed `dt`, and tells the outside world what to play and say through
//! `Game::events`. This crate has no dependencies, so it cannot reach SDL, GL or
//! audio by construction.
// NaN-safe guards are written `!(x > 0.)` on purpose: a NaN fails them.
#![allow(
    clippy::too_many_arguments,
    clippy::new_without_default,
    clippy::neg_cmp_op_on_partial_ord,
    clippy::should_implement_trait
)]
pub mod data;
pub mod mark;
pub mod math;
pub mod rng;
pub mod spring;

pub mod ai;
pub mod beams;
pub mod bite;
pub mod city;
pub mod combat;
pub mod crowd;
pub mod dash;
pub mod deeds;
pub mod dig;
pub mod digger;
pub mod down;
pub mod drive;
pub mod effects;
pub mod factory;
pub mod feel;
pub mod fusion;
pub mod gait;
pub mod game;
pub mod geom;
pub mod ground;
pub mod haul;
pub mod homes;
pub mod hop;
pub mod jaunt;
pub mod jets;
pub mod layouts;
pub mod mech;
pub mod melee;
pub mod missiles;
pub mod mood;
pub mod ore;
pub mod print;
pub mod raid;
pub mod records;
pub mod report;
pub mod sprawl;
pub mod state;
pub mod sticks;
pub mod stress;
pub mod strip;
pub mod stroll;
pub mod terrain;
pub mod tour;
pub mod track;
pub mod tube;
pub mod under;
pub mod update;
pub mod voice;
pub mod wheel;
pub mod works;
pub mod wreck;

pub use game::*;
