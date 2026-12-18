//! The ecology run's baked result: where each kind dens and feeds, and how many there are. GENERATED -- do not edit by hand.
//!
//! Written by `cargo run --release -p sim --bin ecology`, which runs `breed::ecology` (the
//! web, the head counts, the die-offs and the mutants that replace them; seed, seasons and
//! cap in `ecology::PLAN`) and places each kind with `breed::ecology_place`. `homes::home`
//! reads [`PLACED`]; `tests/ecology.rs` fails if this is not what the bin writes.
//! The report is `docs/world/creatures/generator/ecology.md`.
//!
//! Positions are metres of the place's own map (the Underfall's, the valley's for the Wood).

use super::{
    Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,
    Magic, Medium, Mind, Minors, Organ, Role, Segments, Senses, Sliders, Stance, Swarm, Tail,
    TailTip, Tip,
};
use crate::fixed::Fx;

/// One baked kind: a row of `bred::TABLE`.
#[derive(Clone, Copy, Debug)]
pub struct Placed {
    /// Whether the kind is in the web at the end of the run. A kind that died out keeps its row and
    /// its place as a relict.
    pub lives: bool,
    /// How many there are once the web has settled: heads, a swarm kind counting its members.
    pub count: u32,
    /// Where it dens: the home the pool wakes it at.
    pub home: (i32, i32),
    /// Where it feeds, and how far its ground reaches.
    pub feed: (i32, i32),
    pub radius: i32,
    /// The season it died out, nought if it did not.
    pub died: u16,
    pub cause: &'static str,
}

/// A mutant that took a dead kind's place in the web. **Not in the game's table**: the pool
/// wakes rows of `bred::TABLE` and this is not one; it is here so the web it refilled can be
/// read, placed and, later, bred into a row.
#[derive(Clone, Copy, Debug)]
pub struct Mutant {
    pub place: u8,
    /// The row it replaced.
    pub replaces: u8,
    /// The season it came in.
    pub season: u16,
    /// Its parent: a row of the table, or the index of an earlier mutant of this place.
    pub parent_row: Option<u8>,
    pub parent_mutant: Option<u8>,
    pub how: &'static str,
    pub score: i32,
    pub lives: bool,
    pub count: u32,
    pub home: (i32, i32),
    pub feed: (i32, i32),
    pub radius: i32,
    pub genome: Genome,
}

#[rustfmt::skip]
pub const PLACED: &[Placed] = &[
    // U00 tiny/scavenge/swarm | kept | settled 1004 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 1004, home: (-72, 88), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 60869281 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 60869281, home: (-60, 88), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 13 | feeds: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U1 small/scavenge/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 13, home: (-52, 76), feed: (-48, 144), radius: 9, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 7601991 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U34 small/scavenge/ranged, U17 tiny/scavenge/charge) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 7601991, home: (-26, 76), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U04 large/hunt/ambush | kept | settled 195 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 195, home: (-8, 115), feed: (-42, 138), radius: 19, died: 0, cause: "" },
    // U05 small/filter/swarm | kept | settled 790 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 790, home: (0, 128), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 large/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 88), feed: (-48, 144), radius: 6, died: 7, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U07 huge/scavenge/charge | kept | settled 236 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 236, home: (-24, 88), feed: (-48, 144), radius: 21, died: 0, cause: "" },
    // U08 large/scavenge/ranged | kept | settled 4603871 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 4603871, home: (-12, 88), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U09 huge/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (0, 88), feed: (-48, 144), radius: 6, died: 7, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U10 medium/scavenge/charge | kept | settled 16881977 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 16881977, home: (-48, 144), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U11 large/scavenge/ambush | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-66, 150), feed: (-48, 144), radius: 6, died: 7, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U12 small/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-60, 132), feed: (-48, 144), radius: 6, died: 36, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U13 large/filter/flees | kept | settled 23 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 23, home: (24, 114), feed: (42, 84), radius: 10, died: 0, cause: "" },
    // U14 huge/hunt/ambush | kept | settled 973340 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U4 large/hunt/ambush, U22 large/browse/ambush) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 973340, home: (18, 84), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U15 large/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-78, 162), feed: (-48, 144), radius: 6, died: 11, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U16 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (-48, 144), radius: 6, died: 48, cause: "eaten out by U14 huge/hunt/ambush, U04 large/hunt/ambush" },
    // U17 tiny/scavenge/charge | kept | settled 1091934125 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 1091934125, home: (-54, 99), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U18 large/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-42, 99), feed: (-90, 96), radius: 6, died: 192, cause: "eaten out by U14 huge/hunt/ambush, U38m huge/hunt/ambush, U04 large/hunt/ambush" },
    // U19 huge/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-30, 99), feed: (70, 76), radius: 6, died: 3, cause: "crowded off its food by U31 medium/graze/swarm" },
    // U20 small/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-18, 99), feed: (84, 198), radius: 6, died: 34, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U21 small/scavenge/swarm | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (6, 99), feed: (-48, 144), radius: 6, died: 34, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U22 large/browse/ambush | kept | settled 6 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 6, home: (-108, 174), feed: (-108, 174), radius: 8, died: 0, cause: "" },
    // U23 medium/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 96), feed: (-26, 76), radius: 6, died: 271, cause: "eaten out by U32 tiny/hunt/swarm, U03 medium/hunt/ambush, U04 large/hunt/ambush" },
    // U24 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U1 small/scavenge/flees, U34 small/scavenge/ranged) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (72, 108), feed: (-48, 144), radius: 6, died: 46, cause: "eaten out by U14 huge/hunt/ambush" },
    // U25 small/hunt/ranged | kept | settled 43771788 | feeds: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U32 tiny/hunt/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 43771788, home: (42, 108), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U26 huge/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-72, 110), feed: (96, 132), radius: 6, died: 3, cause: "its size class is given too little to feed even a pair" },
    // U27 small/scavenge/ranged | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/ambush dies and where U38 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 110), feed: (-48, 144), radius: 6, died: 35, cause: "eaten out by U32 tiny/hunt/swarm, U25 small/hunt/ranged, U02 small/hunt/ambush" },
    // U28 medium/graze/ranged | kept | settled 293 | feeds: grazes the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 293, home: (-48, 110), feed: (-42, 132), radius: 23, died: 0, cause: "" },
    // U29 tiny/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-36, 110), feed: (-48, 144), radius: 6, died: 39, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U30 large/graze/ambush | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-96, 198), feed: (-96, 204), radius: 6, died: 14, cause: "crowded off its food by U31 medium/graze/swarm" },
    // U31 medium/graze/swarm | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (108, 192), feed: (108, 192), radius: 6, died: 327, cause: "crowded off its food by U17 tiny/scavenge/charge" },
    // U32 tiny/hunt/swarm | kept | settled 131216909 | feeds: hunts where its prey feeds (U17 tiny/scavenge/charge, U34 small/scavenge/ranged, U1 small/scavenge/flees) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 131216909, home: (36, 84), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // W00 large/graze/flees | kept | settled 10 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 10, home: (148, -380), feed: (148, -380), radius: 9, died: 0, cause: "" },
    // W01 huge/graze/armour | kept | settled 3 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 60 m from the trees
    Placed { lives: true, count: 3, home: (166, -290), feed: (166, -290), radius: 7, died: 0, cause: "" },
    // W02 small/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W29 tiny/hunt/swarm, W14 tiny/graze/charge, W34 tiny/hunt/ranged) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-92, -314), feed: (-98, -308), radius: 6, died: 62, cause: "eaten out by W29 tiny/hunt/swarm, W23 medium/hunt/flees, W17 medium/hunt/ambush" },
    // W03 small/scavenge/swarm | kept | settled 8672 | feeds: picks over the litter under the crowns, and scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 8672, home: (-2, -242), feed: (-44, -308), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W0 large/graze/flees, W35 medium/hunt/ambush, W9 medium/graze/charge) | dens: 24 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (100, -386), feed: (106, -374), radius: 6, died: 46, cause: "eaten out by W18 huge/hunt/ranged, W24 large/hunt/armour, W25 huge/hunt/ambush" },
    // W05 large/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: false, count: 0, home: (-170, -302), feed: (-170, -302), radius: 6, died: 30, cause: "eaten out by W18 huge/hunt/ranged, W25 huge/hunt/ambush" },
    // W06 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 30, cause: "eaten out by W18 huge/hunt/ranged, W25 huge/hunt/ambush, W04 large/hunt/ambush" },
    // W07 small/graze/charge | kept | settled 629 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 62 m from any root
    Placed { lives: true, count: 629, home: (-122, -260), feed: (-122, -260), radius: 30, died: 0, cause: "" },
    // W08 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (94, -248), feed: (-2, -260), radius: 6, died: 30, cause: "eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged" },
    // W09 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 34, cause: "eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged" },
    // W10 tiny/graze/ranged | kept | settled 3314 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 60 m from any root
    Placed { lives: true, count: 3314, home: (112, -254), feed: (112, -254), radius: 30, died: 0, cause: "" },
    // W11 small/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (-98, -236), feed: (-74, -296), radius: 6, died: 82, cause: "eaten out by W29 tiny/hunt/swarm, W23 medium/hunt/flees, W36m medium/hunt/ambush" },
    // W12 medium/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 45, cause: "eaten out by W17 medium/hunt/ambush, W24 large/hunt/armour, W18 huge/hunt/ranged" },
    // W13 huge/browse/charge | kept | settled 4 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: true, count: 4, home: (-98, -266), feed: (-68, -260), radius: 8, died: 0, cause: "" },
    // W14 tiny/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 105 m from the trees
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 85, cause: "crowded off its food by W21 medium/browse/swarm" },
    // W15 small/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 152, cause: "crowded off its food by W21 medium/browse/swarm" },
    // W16 medium/graze/ambush | kept | settled 345 | feeds: grazes the open grass, away from the crowns | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 345, home: (-104, -416), feed: (-146, -386), radius: 24, died: 0, cause: "" },
    // W17 medium/hunt/ambush | kept | settled 24 | feeds: hunts where its prey feeds (W16 medium/graze/ambush, W3 small/scavenge/swarm, W23 medium/hunt/flees) | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 24, home: (-110, -308), feed: (-110, -314), radius: 10, died: 0, cause: "" },
    // W18 huge/hunt/ranged | kept | settled 53 | feeds: hunts where its prey feeds (W13 huge/browse/charge, W1 huge/graze/armour, W0 large/graze/flees) | dens: 20 m from the trunks, among them, in cover
    Placed { lives: true, count: 53, home: (52, -314), feed: (46, -314), radius: 13, died: 0, cause: "" },
    // W19 large/browse/charge | kept | settled 14 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: true, count: 14, home: (-68, -362), feed: (-68, -362), radius: 9, died: 0, cause: "" },
    // W20 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W0 large/graze/flees, W23 medium/hunt/flees, W3 small/scavenge/swarm) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (4, -386), feed: (22, -380), radius: 6, died: 39, cause: "eaten out by W18 huge/hunt/ranged, W24 large/hunt/armour, W25 huge/hunt/ambush" },
    // W21 medium/browse/swarm | kept | settled 556 | feeds: browses the litter under the crowns | dens: 10 m off a giant's trunk, in the trees
    Placed { lives: true, count: 556, home: (-122, -338), feed: (-123, -326), radius: 29, died: 0, cause: "" },
    // W22 medium/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: false, count: 0, home: (130, -392), feed: (16, -410), radius: 6, died: 75, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W23 medium/hunt/flees | kept | settled 771 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W29 tiny/hunt/swarm, W7 small/graze/charge) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 771, home: (-92, -284), feed: (-86, -302), radius: 30, died: 0, cause: "" },
    // W24 large/hunt/armour | kept | settled 25 | feeds: hunts where its prey feeds (W0 large/graze/flees, W23 medium/hunt/flees, W3 small/scavenge/swarm) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 25, home: (112, -374), feed: (34, -374), radius: 11, died: 0, cause: "" },
    // W25 huge/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W13 huge/browse/charge, W0 large/graze/flees, W1 huge/graze/armour) | dens: 18 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (52, -296), feed: (46, -314), radius: 6, died: 71, cause: "eaten out by W18 huge/hunt/ranged" },
    // W26 large/scavenge/charge | kept | settled 119 | feeds: scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 119, home: (-2, -260), feed: (-44, -308), radius: 16, died: 0, cause: "" },
    // W27 medium/scavenge/swarm | kept | settled 350 | feeds: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | dens: 17 m from the trunks, among them
    Placed { lives: true, count: 350, home: (-50, -314), feed: (-44, -308), radius: 24, died: 0, cause: "" },
    // W28 tiny/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W29 tiny/hunt/swarm, W10 tiny/graze/ranged, W14 tiny/graze/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-26, -278), feed: (-32, -284), radius: 6, died: 180, cause: "its size class is given too little to feed even a pair" },
    // W29 tiny/hunt/swarm | kept | settled 1941 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W7 small/graze/charge, W16 medium/graze/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: true, count: 1941, home: (-128, -320), feed: (-110, -314), radius: 30, died: 0, cause: "" },
    // W30 large/scavenge/flees | died out | settled 0 | feeds: scavenges where W26 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | dens: 15 m from the trunks, among them
    Placed { lives: false, count: 0, home: (-50, -296), feed: (-44, -308), radius: 6, died: 24, cause: "crowded off its food by W03 small/scavenge/swarm" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m medium/browse/charge replaces U19 huge/browse/ambush (season 50), cross with kind 22
    Mutant {
        place: 0, replaces: 19, season: 50, parent_row: Some(0), parent_mutant: None, how: "cross with kind 22", score: 59012,
        lives: true, count: 201, home: (54, 144), feed: (54, 144), radius: 20,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24066), girth: Fx::from_raw(35202) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39827), girth: Fx::from_raw(18551) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24854), girth: Fx::from_raw(36074) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Blade, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(14056), mass: Fx::from_raw(42493), pitch: Fx::from_raw(453), speed: Fx::from_raw(45552), reaction: Fx::from_raw(30512), aggression: Fx::from_raw(27087), tempo: Fx::from_raw(21390), guard: Fx::from_raw(10856) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U34m small/scavenge/ranged replaces U26 huge/browse/flees (season 51), mutation, at a new size
    Mutant {
        place: 0, replaces: 26, season: 51, parent_row: Some(1), parent_mutant: None, how: "mutation, at a new size", score: 54116,
        lives: true, count: 208124213, home: (-90, 150), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(31596), girth: Fx::from_raw(28991) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(29263), girth: Fx::from_raw(34704) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(10466), mass: Fx::from_raw(26829), pitch: Fx::from_raw(21844), speed: Fx::from_raw(45295), reaction: Fx::from_raw(39127), aggression: Fx::from_raw(17716), tempo: Fx::from_raw(47164), guard: Fx::from_raw(5950) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U35m tiny/scavenge/charge replaces U06 large/scavenge/charge (season 52), cross with kind 17
    Mutant {
        place: 0, replaces: 6, season: 52, parent_row: Some(32), parent_mutant: None, how: "cross with kind 17", score: 55313,
        lives: true, count: 2319176, home: (-90, 126), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52986), girth: Fx::from_raw(7312) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2234), mass: Fx::from_raw(37910), pitch: Fx::from_raw(0), speed: Fx::from_raw(18535), reaction: Fx::from_raw(28955), aggression: Fx::from_raw(40765), tempo: Fx::from_raw(35565), guard: Fx::from_raw(37910) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U36m huge/scavenge/ranged replaces U09 huge/scavenge/flees (season 53), mutation, at a new size
    Mutant {
        place: 0, replaces: 9, season: 53, parent_row: Some(8), parent_mutant: None, how: "mutation, at a new size", score: 54917,
        lives: true, count: 736125, home: (-90, 180), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36390), girth: Fx::from_raw(21632) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22376), girth: Fx::from_raw(35303) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(43391), mass: Fx::from_raw(37277), pitch: Fx::from_raw(496), speed: Fx::from_raw(17021), reaction: Fx::from_raw(25631), aggression: Fx::from_raw(36788), tempo: Fx::from_raw(20014), guard: Fx::from_raw(10728) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U37m tiny/graze/swarm replaces U11 large/scavenge/ambush (season 54), cross with kind 5
    Mutant {
        place: 0, replaces: 11, season: 54, parent_row: None, parent_mutant: Some(2), how: "cross with kind 5", score: 52137,
        lives: true, count: 3617, home: (30, 99), feed: (12, 102), radius: 30,
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(3392), mass: Fx::from_raw(39859), pitch: Fx::from_raw(1817), speed: Fx::from_raw(18635), reaction: Fx::from_raw(26846), aggression: Fx::from_raw(19790), tempo: Fx::from_raw(40690), guard: Fx::from_raw(29779) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 91, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U38m huge/hunt/ambush replaces U15 large/scavenge/flees (season 55), cross with kind 14
    Mutant {
        place: 0, replaces: 15, season: 55, parent_row: Some(8), parent_mutant: None, how: "cross with kind 14", score: 52280,
        lives: true, count: 651253, home: (-78, 138), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18748), girth: Fx::from_raw(35339) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23372), girth: Fx::from_raw(35769) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(48460), mass: Fx::from_raw(45061), pitch: Fx::from_raw(0), speed: Fx::from_raw(18122), reaction: Fx::from_raw(24233), aggression: Fx::from_raw(36122), tempo: Fx::from_raw(15710), guard: Fx::from_raw(15685) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U39m tiny/scavenge/flees replaces U30 large/graze/ambush (season 56), mutation
    Mutant {
        place: 0, replaces: 30, season: 56, parent_row: None, parent_mutant: Some(2), how: "mutation", score: 55340,
        lives: true, count: 56207, home: (72, 156), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Feather, length: Fx::from_raw(52528), girth: Fx::from_raw(4210) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2948), mass: Fx::from_raw(39685), pitch: Fx::from_raw(0), speed: Fx::from_raw(18709), reaction: Fx::from_raw(26426), aggression: Fx::from_raw(45820), tempo: Fx::from_raw(28579), guard: Fx::from_raw(42784) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(720896), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U40m small/hunt/ranged replaces U20 small/browse/flees (season 57), cross with kind 39
    Mutant {
        place: 0, replaces: 20, season: 57, parent_row: Some(25), parent_mutant: None, how: "cross with kind 39", score: 50963,
        lives: true, count: 11004830, home: (-54, 162), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65536), girth: Fx::from_raw(16642) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(35491), girth: Fx::from_raw(12367) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6569), mass: Fx::from_raw(21536), pitch: Fx::from_raw(33901), speed: Fx::from_raw(42423), reaction: Fx::from_raw(30884), aggression: Fx::from_raw(34568), tempo: Fx::from_raw(45210), guard: Fx::from_raw(40336) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W31m large/hunt/charge replaces W30 large/scavenge/flees (season 50), cross with kind 24
    Mutant {
        place: 1, replaces: 63, season: 50, parent_row: Some(56), parent_mutant: None, how: "cross with kind 24", score: 53754,
        lives: false, count: 0, home: (-128, -284), feed: (-98, -308), radius: 6,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(31025), girth: Fx::from_raw(15187) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17764), girth: Fx::from_raw(23220) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22505), girth: Fx::from_raw(24774) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29676), mass: Fx::from_raw(27427), pitch: Fx::from_raw(4828), speed: Fx::from_raw(36545), reaction: Fx::from_raw(38281), aggression: Fx::from_raw(51749), tempo: Fx::from_raw(45207), guard: Fx::from_raw(40050) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W32m medium/scavenge/charge replaces W05 large/graze/charge (season 51), cross with kind 27
    Mutant {
        place: 1, replaces: 38, season: 51, parent_row: Some(47), parent_mutant: None, how: "cross with kind 27", score: 54533,
        lives: true, count: 2688, home: (-44, -278), feed: (-44, -308), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(37057), girth: Fx::from_raw(17324) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19074), girth: Fx::from_raw(18780) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(15686), mass: Fx::from_raw(34595), pitch: Fx::from_raw(0), speed: Fx::from_raw(26968), reaction: Fx::from_raw(27281), aggression: Fx::from_raw(41051), tempo: Fx::from_raw(31912), guard: Fx::from_raw(7683) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W33m large/browse/charge replaces W06 large/graze/ranged (season 52), mutation
    Mutant {
        place: 1, replaces: 39, season: 52, parent_row: Some(52), parent_mutant: None, how: "mutation", score: 51605,
        lives: true, count: 15, home: (-92, -404), feed: (-98, -416), radius: 9,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(65032), girth: Fx::from_raw(18264) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(24215), girth: Fx::from_raw(26142) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30937), mass: Fx::from_raw(16901), pitch: Fx::from_raw(39354), speed: Fx::from_raw(46254), reaction: Fx::from_raw(38331), aggression: Fx::from_raw(17558), tempo: Fx::from_raw(46724), guard: Fx::from_raw(34189) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W34m tiny/hunt/ranged replaces W08 medium/graze/ranged (season 53), cross with kind 28
    Mutant {
        place: 1, replaces: 41, season: 53, parent_row: Some(49), parent_mutant: None, how: "cross with kind 28", score: 49644,
        lives: false, count: 0, home: (-8, -284), feed: (-32, -284), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16176), girth: Fx::from_raw(24667) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4808), mass: Fx::from_raw(42121), pitch: Fx::from_raw(0), speed: Fx::from_raw(24068), reaction: Fx::from_raw(28351), aggression: Fx::from_raw(33116), tempo: Fx::from_raw(41115), guard: Fx::from_raw(12333) },
                form: Form { trunk: 6, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W35m medium/hunt/ambush replaces W09 medium/graze/charge (season 54), cross with kind 27
    Mutant {
        place: 1, replaces: 42, season: 54, parent_row: Some(43), parent_mutant: None, how: "cross with kind 27", score: 51131,
        lives: false, count: 0, home: (-62, -278), feed: (-92, -302), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42555), girth: Fx::from_raw(9303) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46683), girth: Fx::from_raw(8378) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(26115), girth: Fx::from_raw(27999) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20048), mass: Fx::from_raw(34832), pitch: Fx::from_raw(1484), speed: Fx::from_raw(26876), reaction: Fx::from_raw(27968), aggression: Fx::from_raw(39145), tempo: Fx::from_raw(40472), guard: Fx::from_raw(20690) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W36m medium/hunt/ambush replaces W20 large/hunt/charge (season 55), cross with kind 24
    Mutant {
        place: 1, replaces: 53, season: 55, parent_row: Some(35), parent_mutant: None, how: "cross with kind 24", score: 51676,
        lives: true, count: 392, home: (-110, -278), feed: (-86, -302), radius: 25,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(42290), girth: Fx::from_raw(10158) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(52644), girth: Fx::from_raw(10347) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45952), girth: Fx::from_raw(8761) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39436), girth: Fx::from_raw(6330) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(13812), mass: Fx::from_raw(28715), pitch: Fx::from_raw(36678), speed: Fx::from_raw(24770), reaction: Fx::from_raw(33597), aggression: Fx::from_raw(46778), tempo: Fx::from_raw(39756), guard: Fx::from_raw(13951) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W37m medium/scavenge/charge replaces W12 medium/graze/swarm (season 56), cross with kind 32
    Mutant {
        place: 1, replaces: 45, season: 56, parent_row: Some(60), parent_mutant: None, how: "cross with kind 32", score: 50917,
        lives: false, count: 0, home: (-68, -320), feed: (-44, -308), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(34557), girth: Fx::from_raw(17621) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18919), girth: Fx::from_raw(19808) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spade, tip: Tip::Pad, length: Fx::from_raw(23253), girth: Fx::from_raw(29667) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(20315), mass: Fx::from_raw(34995), pitch: Fx::from_raw(1329), speed: Fx::from_raw(22424), reaction: Fx::from_raw(27867), aggression: Fx::from_raw(44537), tempo: Fx::from_raw(38694), guard: Fx::from_raw(11141) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W38m medium/graze/armour replaces W04 large/hunt/ambush (season 57), mutation, at a new size
    Mutant {
        place: 1, replaces: 37, season: 57, parent_row: Some(40), parent_mutant: None, how: "mutation, at a new size", score: 52804,
        lives: false, count: 0, home: (-104, -380), feed: (-86, -380), radius: 6,
        genome:
            Genome {
                stance: Stance::Limbless, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(18536), mass: Fx::from_raw(34840), pitch: Fx::from_raw(4600), speed: Fx::from_raw(22460), reaction: Fx::from_raw(26568), aggression: Fx::from_raw(15421), tempo: Fx::from_raw(55603), guard: Fx::from_raw(10246) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
];
