//! Deterministic combat simulation.
//!
//! A pure function of `(state, inputs) -> state`. No rendering, no I/O, no
//! engine, no dependencies, no floating point. Everything that makes rollback
//! netcode possible lives here, and nothing else does.
//!
//! See `docs/design/architecture.md` for why the boundary sits where it does.

pub mod advance;
pub mod aim;
pub mod appetite;
pub mod arena;
pub mod atlas;
pub mod beast;
pub mod bits;
pub mod bolt;
pub mod breed;
pub mod bulwark;
pub mod burrow;
pub mod camera;
pub mod cart;
pub mod cart_shape;
pub mod catch;
pub mod class;
pub mod climb;
pub mod course;
pub mod coursecheck;
pub mod critcheck;
pub mod critter;
pub mod crowd;
pub mod curve;
pub mod debris;
pub mod drift;
pub mod dual;
pub mod edge;
pub mod effects;
pub mod envelope;
pub mod family;
pub mod fightspace;
pub mod fire;
pub mod fixed;
pub mod glide;
pub mod ground;
pub mod group;
pub mod gust;
pub mod harrow;
pub mod hazard;
pub mod heave;
pub mod input;
pub mod irons;
pub mod keep;
pub mod keyed;
pub mod lazy;
pub mod lore;
pub mod math;
pub mod meadow;
pub mod monster;
pub mod morph_seat;
pub mod moves;
pub mod noise;
pub mod objective;
pub mod oven;
pub mod pack;
pub mod perception;
pub mod pursuit;
pub mod reachcheck;
pub mod region;
pub mod replay;
pub mod salvage;
pub mod scene;
pub mod search;
pub mod shadow;
pub mod shelf;
pub mod sign;
pub mod species;
pub mod state;
pub mod stones;
pub mod targetcourses;
pub mod targets;
pub mod temper;
pub mod thorns;
pub mod tuned;
pub mod tuning;
pub mod tutorial;
pub mod underfall;
pub mod valley;
pub mod versus;
pub mod vise;
pub mod water;
pub mod wreck;

pub use class::{Class, Mechanic};
pub use fixed::Fx;
pub use input::Input;
pub use math::V3;
pub use monster::Monster;
pub use moves::Move;
pub use state::{PlayerId, World};

/// Simulation rate. Fighting games are authored in frames, and every duration
/// in the design documents is a frame count at this rate.
pub const TICK_HZ: u32 = 60;

/// Seconds per tick, as fixed point.
pub const DT: Fx = Fx::ratio(1, TICK_HZ as i32);
