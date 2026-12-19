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
    Magic, Medium, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance, Swarm,
    Tail, TailTip, Tip,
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
    // U00 tiny/scavenge/swarm | kept | settled 17440 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 17440, home: (-72, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 49 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 49, home: (-60, 88), feed: (-42, 132), radius: 13, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 320 | feeds: hunts where its prey feeds (U16 small/scavenge/swarm, U0 tiny/scavenge/swarm, U38 small/hunt/ranged) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 320, home: (-52, 76), feed: (-48, 144), radius: 23, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 150 | feeds: hunts where its prey feeds (U16 small/scavenge/swarm, U39 medium/hunt/ranged, U28 medium/browse/ranged) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 150, home: (-2, 76), feed: (-42, 132), radius: 18, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U22 large/filter/flees, U15 medium/filter/charge, U28 medium/browse/ranged) | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-18, 138), feed: (-12, 126), radius: 6, died: 63, cause: "eaten out by U14 huge/hunt/charge, U40m large/hunt/charge, U31 huge/hunt/ranged" },
    // U05 small/filter/swarm | died out | settled 0 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (30, 180), feed: (36, 174), radius: 6, died: 427, cause: "crowded off its food by U20 huge/filter/charge" },
    // U06 medium/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 138), feed: (-42, 132), radius: 6, died: 49, cause: "eaten out by U03 medium/hunt/ambush, U32 large/hunt/ranged, U29 medium/hunt/charge" },
    // U07 huge/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 120), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U08 large/scavenge/ranged" },
    // U08 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 102), feed: (-42, 132), radius: 6, died: 118, cause: "eaten out by U40m large/hunt/charge, U14 huge/hunt/charge" },
    // U09 large/scavenge/armour | kept | settled 140 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U16 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: true, count: 140, home: (-42, 132), feed: (-42, 132), radius: 17, died: 0, cause: "" },
    // U10 medium/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 162), feed: (-42, 132), radius: 6, died: 45, cause: "eaten out by U03 medium/hunt/ambush, U32 large/hunt/ranged, U29 medium/hunt/charge" },
    // U11 huge/scavenge/ranged | kept | settled 15 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: true, count: 15, home: (-54, 143), feed: (-42, 132), radius: 9, died: 0, cause: "" },
    // U12 medium/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 150), feed: (-42, 132), radius: 6, died: 44, cause: "eaten out by U03 medium/hunt/ambush, U32 large/hunt/ranged, U14 huge/hunt/charge" },
    // U13 small/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 180), feed: (-42, 132), radius: 6, died: 383, cause: "eaten out by U39m medium/hunt/ranged, U02 small/hunt/ambush, U03 medium/hunt/ambush" },
    // U14 huge/hunt/charge | kept | settled 38 | feeds: hunts where its prey feeds (U21 large/browse/ambush, U22 large/filter/flees, U28 medium/browse/ranged) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 38, home: (42, 84), feed: (12, 102), radius: 12, died: 0, cause: "" },
    // U15 medium/filter/charge | kept | settled 139 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 139, home: (36, 132), feed: (42, 84), radius: 17, died: 0, cause: "" },
    // U16 small/scavenge/swarm | kept | settled 8544 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: true, count: 8544, home: (-66, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U17 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U28 medium/browse/ranged, U15 medium/filter/charge, U3 medium/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-54, 99), feed: (-42, 132), radius: 6, died: 35, cause: "eaten out by U14 huge/hunt/charge, U31 huge/hunt/ranged, U26 large/hunt/charge" },
    // U18 small/hunt/charge | kept | settled 86 | feeds: hunts where its prey feeds (U16 small/scavenge/swarm, U0 tiny/scavenge/swarm, U38 small/hunt/ranged) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 86, home: (42, 108), feed: (-48, 144), radius: 15, died: 0, cause: "" },
    // U19 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U28 medium/browse/ranged, U15 medium/filter/charge, U3 medium/hunt/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (42, 96), feed: (-42, 132), radius: 6, died: 34, cause: "eaten out by U14 huge/hunt/charge, U31 huge/hunt/ranged, U17 large/hunt/flees" },
    // U20 huge/filter/charge | kept | settled 5 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 5, home: (-48, 168), feed: (-48, 162), radius: 8, died: 0, cause: "" },
    // U21 large/browse/ambush | kept | settled 9 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 9, home: (54, 126), feed: (36, 120), radius: 9, died: 0, cause: "" },
    // U22 large/filter/flees | kept | settled 19 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 19, home: (6, 108), feed: (-26, 76), radius: 10, died: 0, cause: "" },
    // U23 tiny/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-108, 174), feed: (-108, 174), radius: 6, died: 36, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U24 huge/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-102, 192), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U08 large/scavenge/ranged" },
    // U25 medium/scavenge/charge | kept | settled 307 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U9 large/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: true, count: 307, home: (-72, 150), feed: (-42, 132), radius: 23, died: 0, cause: "" },
    // U26 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U40 large/hunt/charge, U21 large/browse/ambush, U28 medium/browse/ranged) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (12, 90), feed: (12, 102), radius: 6, died: 40, cause: "eaten out by U14 huge/hunt/charge, U31 huge/hunt/ranged" },
    // U27 medium/graze/charge | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (60, 156), feed: (-26, 76), radius: 6, died: 22, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U28 medium/browse/ranged | kept | settled 73 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 73, home: (-72, 110), feed: (-48, 144), radius: 14, died: 0, cause: "" },
    // U29 medium/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U16 small/scavenge/swarm, U39 medium/hunt/ranged, U15 medium/filter/charge) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-108, 204), feed: (-42, 132), radius: 6, died: 272, cause: "eaten out by U03 medium/hunt/ambush, U32 large/hunt/ranged, U40m large/hunt/charge" },
    // U30 small/hunt/flees | kept | settled 140 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U33 tiny/scavenge/swarm, U1 small/scavenge/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 140, home: (-48, 110), feed: (-48, 144), radius: 17, died: 0, cause: "" },
    // U31 huge/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U22 large/filter/flees, U40 large/hunt/charge, U21 large/browse/ambush) | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-78, 204), feed: (6, 108), radius: 6, died: 82, cause: "eaten out by U14 huge/hunt/charge" },
    // U32 large/hunt/ranged | kept | settled 65 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U39 medium/hunt/ranged, U16 small/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 65, home: (24, 84), feed: (-42, 132), radius: 14, died: 0, cause: "" },
    // W00 large/graze/flees | kept | settled 21 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 60 m from any root
    Placed { lives: true, count: 21, home: (166, -290), feed: (166, -290), radius: 10, died: 0, cause: "" },
    // W01 huge/graze/armour | kept | settled 5 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: true, count: 5, home: (154, -440), feed: (154, -440), radius: 8, died: 0, cause: "" },
    // W02 small/hunt/ranged | kept | settled 177 | feeds: hunts where its prey feeds (W30 tiny/scavenge/ranged, W38 tiny/scavenge/flees, W28 tiny/graze/swarm) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: true, count: 177, home: (-86, -338), feed: (-92, -320), radius: 19, died: 0, cause: "" },
    // W03 small/scavenge/swarm | kept | settled 2881 | feeds: picks over the litter under the crowns, and scavenges where W3 small/scavenge/swarm dies and where W30 tiny/scavenge/ranged dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 2881, home: (-122, -374), feed: (-74, -344), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W10 medium/graze/ambush, W22 medium/browse/ambush) | dens: 26 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-110, -362), feed: (-110, -380), radius: 6, died: 32, cause: "eaten out by W26 huge/hunt/charge, W16 large/hunt/armour, W14 large/hunt/flees" },
    // W05 large/graze/charge | kept | settled 9 | feeds: grazes the open grass, away from the crowns | dens: 15 m off a giant's trunk, in the trees
    Placed { lives: true, count: 9, home: (-128, -320), feed: (-170, -302), radius: 9, died: 0, cause: "" },
    // W06 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 47 m from the trees
    Placed { lives: false, count: 0, home: (-104, -272), feed: (-74, -296), radius: 6, died: 14, cause: "crowded off its food by W08 large/browse/charge" },
    // W07 large/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 14, cause: "crowded off its food by W08 large/browse/charge" },
    // W08 large/browse/charge | kept | settled 15 | feeds: browses the litter under the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: true, count: 15, home: (-128, -440), feed: (-98, -416), radius: 9, died: 0, cause: "" },
    // W09 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 105 m from the trees
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 485, cause: "eaten out by W20 medium/hunt/ranged, W23 medium/hunt/charge, W27 medium/hunt/ambush" },
    // W10 medium/graze/ambush | kept | settled 89 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 62 m from the trees
    Placed { lives: true, count: 89, home: (-146, -386), feed: (-146, -386), radius: 15, died: 0, cause: "" },
    // W11 small/graze/ranged | kept | settled 85 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 85, home: (148, -380), feed: (148, -380), radius: 15, died: 0, cause: "" },
    // W12 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 85, cause: "eaten out by W23 medium/hunt/charge, W26 huge/hunt/charge, W27 medium/hunt/ambush" },
    // W13 tiny/hunt/charge | died out | settled 0 | feeds: nothing here is its food: it keeps where it fell | dens: 27 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-20, -236), feed: (-20, -236), radius: 6, died: 27, cause: "its prey died out (W25 tiny/hunt/flees)" },
    // W14 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W10 medium/graze/ambush, W0 large/graze/flees) | dens: 22 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-80, -368), feed: (-80, -368), radius: 6, died: 34, cause: "eaten out by W26 huge/hunt/charge" },
    // W15 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W10 medium/graze/ambush, W23 medium/hunt/charge, W22 medium/browse/ambush) | dens: 27 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-74, -320), feed: (-86, -332), radius: 6, died: 34, cause: "eaten out by W26 huge/hunt/charge, W16 large/hunt/armour" },
    // W16 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W10 medium/graze/ambush, W22 medium/browse/ambush) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-56, -374), feed: (-80, -368), radius: 6, died: 52, cause: "its size class is given too little to feed even a pair" },
    // W17 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W10 medium/graze/ambush, W22 medium/browse/ambush, W0 large/graze/flees) | dens: soft open ground, 42 m from any root
    Placed { lives: false, count: 0, home: (-122, -392), feed: (-80, -344), radius: 6, died: 212, cause: "its size class is given too little to feed even a pair" },
    // W18 medium/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 43 m from the trees
    Placed { lives: false, count: 0, home: (-158, -326), feed: (-68, -362), radius: 6, died: 45, cause: "eaten out by W23 medium/hunt/charge, W27 medium/hunt/ambush, W17 large/hunt/charge" },
    // W19 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 43 m from the trees
    Placed { lives: false, count: 0, home: (-140, -368), feed: (-86, -380), radius: 6, died: 327, cause: "eaten out by W20 medium/hunt/ranged, W23 medium/hunt/charge, W27 medium/hunt/ambush" },
    // W20 medium/hunt/ranged | kept | settled 134 | feeds: hunts where its prey feeds (W30 tiny/scavenge/ranged, W22 medium/browse/ambush, W3 small/scavenge/swarm) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 134, home: (-92, -284), feed: (-92, -320), radius: 17, died: 0, cause: "" },
    // W21 small/graze/flees | kept | settled 486 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 486, home: (-74, -242), feed: (-122, -260), radius: 28, died: 0, cause: "" },
    // W22 medium/browse/ambush | kept | settled 465 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: true, count: 465, home: (-152, -344), feed: (-123, -326), radius: 27, died: 0, cause: "" },
    // W23 medium/hunt/charge | kept | settled 93 | feeds: hunts where its prey feeds (W22 medium/browse/ambush, W10 medium/graze/ambush, W21 small/graze/flees) | dens: 11 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 93, home: (-92, -320), feed: (-92, -320), radius: 15, died: 0, cause: "" },
    // W24 small/hunt/flees | kept | settled 119 | feeds: hunts where its prey feeds (W30 tiny/scavenge/ranged, W38 tiny/scavenge/flees, W2 small/hunt/ranged) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: true, count: 119, home: (-98, -350), feed: (-86, -332), radius: 16, died: 0, cause: "" },
    // W25 tiny/hunt/flees | died out | settled 0 | feeds: nothing here is its food: it keeps where it fell | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-26, -254), feed: (-20, -236), radius: 6, died: 26, cause: "nothing here is food to it" },
    // W26 huge/hunt/charge | kept | settled 6 | feeds: hunts where its prey feeds (W8 large/browse/charge, W10 medium/graze/ambush, W22 medium/browse/ambush) | dens: 29 m from the trunks, among them, in cover
    Placed { lives: true, count: 6, home: (-104, -392), feed: (-104, -392), radius: 8, died: 0, cause: "" },
    // W27 medium/hunt/ambush | kept | settled 3 | feeds: hunts where its prey feeds (W22 medium/browse/ambush, W10 medium/graze/ambush, W30 tiny/scavenge/ranged) | dens: soft open ground, 81 m from any root
    Placed { lives: true, count: 3, home: (-170, -440), feed: (-110, -344), radius: 7, died: 0, cause: "" },
    // W28 tiny/graze/swarm | kept | settled 2001 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 2001, home: (130, -320), feed: (112, -254), radius: 30, died: 0, cause: "" },
    // W29 large/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 96 m from any root
    Placed { lives: false, count: 0, home: (166, -236), feed: (166, -236), radius: 6, died: 14, cause: "crowded off its food by W08 large/browse/charge" },
    // W30 tiny/scavenge/ranged | kept | settled 6055 | feeds: picks over the litter under the crowns, and scavenges where W3 small/scavenge/swarm dies and where W30 tiny/scavenge/ranged dies | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 6055, home: (-2, -260), feed: (-62, -332), radius: 30, died: 0, cause: "" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m tiny/scavenge/swarm replaces U07 huge/scavenge/charge (season 50), mutation
    Mutant {
        place: 0, replaces: 7, season: 50, parent_row: Some(5), parent_mutant: None, how: "mutation", score: 52663,
        lives: true, count: 8498, home: (-30, 150), feed: (-24, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49510), girth: Fx::from_raw(10207) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5692), mass: Fx::from_raw(36914), pitch: Fx::from_raw(1629), speed: Fx::from_raw(20941), reaction: Fx::from_raw(34330), aggression: Fx::from_raw(16456), tempo: Fx::from_raw(22040), guard: Fx::from_raw(14351) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Both, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 57, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(49010), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U34m medium/hunt/ranged replaces U24 huge/scavenge/flees (season 51), cross with kind 18
    Mutant {
        place: 0, replaces: 24, season: 51, parent_row: Some(4), parent_mutant: None, how: "cross with kind 18", score: 54402,
        lives: true, count: 21, home: (78, 162), feed: (-48, 144), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29751), girth: Fx::from_raw(28392) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34187), girth: Fx::from_raw(27252) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37327), girth: Fx::from_raw(19155) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36615), girth: Fx::from_raw(20113) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22142), mass: Fx::from_raw(37313), pitch: Fx::from_raw(21844), speed: Fx::from_raw(20082), reaction: Fx::from_raw(33273), aggression: Fx::from_raw(40047), tempo: Fx::from_raw(25908), guard: Fx::from_raw(5589) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U35m small/scavenge/armour replaces U27 medium/graze/charge (season 52), mutation
    Mutant {
        place: 0, replaces: 27, season: 52, parent_row: Some(13), parent_mutant: None, how: "mutation", score: 53922,
        lives: true, count: 551, home: (66, 84), feed: (-42, 132), radius: 29,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(20999), girth: Fx::from_raw(38431) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(14438), girth: Fx::from_raw(34479) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24779), girth: Fx::from_raw(42223) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(8042), mass: Fx::from_raw(44997), pitch: Fx::from_raw(21622), speed: Fx::from_raw(19615), reaction: Fx::from_raw(25208), aggression: Fx::from_raw(28447), tempo: Fx::from_raw(20385), guard: Fx::from_raw(13898) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U36m small/hunt/charge replaces U19 large/hunt/armour (season 53), cross with kind 14
    Mutant {
        place: 0, replaces: 19, season: 53, parent_row: Some(16), parent_mutant: None, how: "cross with kind 14", score: 54422,
        lives: true, count: 114, home: (78, 186), feed: (-48, 144), radius: 16,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24118), girth: Fx::from_raw(25579) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31790), girth: Fx::from_raw(21527) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(11222), mass: Fx::from_raw(32304), pitch: Fx::from_raw(0), speed: Fx::from_raw(35070), reaction: Fx::from_raw(36427), aggression: Fx::from_raw(19093), tempo: Fx::from_raw(38982), guard: Fx::from_raw(11599) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U37m small/filter/swarm replaces U17 large/hunt/flees (season 54), cross with kind 20
    Mutant {
        place: 0, replaces: 17, season: 54, parent_row: Some(5), parent_mutant: None, how: "cross with kind 20", score: 55753,
        lives: true, count: 882, home: (0, 126), feed: (0, 126), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46087), girth: Fx::from_raw(8992) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Club, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11434), mass: Fx::from_raw(34985), pitch: Fx::from_raw(334), speed: Fx::from_raw(23041), reaction: Fx::from_raw(29047), aggression: Fx::from_raw(16355), tempo: Fx::from_raw(30781), guard: Fx::from_raw(7818) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 57, spread: Fx::from_raw(589824) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 1, 0) },
            }
        ,
    },
    // U38m small/hunt/ranged replaces U23 tiny/browse/ranged (season 55), cross with kind 1
    Mutant {
        place: 0, replaces: 23, season: 55, parent_row: None, parent_mutant: Some(1), how: "cross with kind 1", score: 52329,
        lives: true, count: 721, home: (24, 108), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(43392), girth: Fx::from_raw(8127) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41423), girth: Fx::from_raw(14834) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44370), girth: Fx::from_raw(10597) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(6842), mass: Fx::from_raw(38101), pitch: Fx::from_raw(6913), speed: Fx::from_raw(20539), reaction: Fx::from_raw(32414), aggression: Fx::from_raw(34861), tempo: Fx::from_raw(29862), guard: Fx::from_raw(7092) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U39m medium/hunt/ranged replaces U26 large/hunt/charge (season 56), cross with kind 38
    Mutant {
        place: 0, replaces: 26, season: 56, parent_row: None, parent_mutant: Some(1), how: "cross with kind 38", score: 51822,
        lives: true, count: 347, home: (66, 138), feed: (-48, 144), radius: 24,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30653), girth: Fx::from_raw(23929) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40343), girth: Fx::from_raw(18062) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(34784), girth: Fx::from_raw(20649) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15227), mass: Fx::from_raw(36654), pitch: Fx::from_raw(23892), speed: Fx::from_raw(20119), reaction: Fx::from_raw(31011), aggression: Fx::from_raw(38892), tempo: Fx::from_raw(24784), guard: Fx::from_raw(7798) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U40m large/hunt/charge replaces U12 medium/scavenge/armour (season 57), mutation, at a new size
    Mutant {
        place: 0, replaces: 12, season: 57, parent_row: Some(18), parent_mutant: None, how: "mutation, at a new size", score: 52496,
        lives: true, count: 35, home: (60, 110), feed: (12, 102), radius: 11,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33965), girth: Fx::from_raw(22691) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32111), girth: Fx::from_raw(26110) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(36977), mass: Fx::from_raw(33942), pitch: Fx::from_raw(21844), speed: Fx::from_raw(21536), reaction: Fx::from_raw(27818), aggression: Fx::from_raw(50149), tempo: Fx::from_raw(37799), guard: Fx::from_raw(3738) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(14666), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W31m medium/graze/flees replaces W06 large/graze/ranged (season 50), cross with kind 19
    Mutant {
        place: 1, replaces: 39, season: 50, parent_row: Some(54), parent_mutant: None, how: "cross with kind 19", score: 56219,
        lives: false, count: 0, home: (-134, -422), feed: (-38, -440), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41487), girth: Fx::from_raw(23809) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23107), girth: Fx::from_raw(35393) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(17374), mass: Fx::from_raw(31156), pitch: Fx::from_raw(21844), speed: Fx::from_raw(49664), reaction: Fx::from_raw(28553), aggression: Fx::from_raw(26031), tempo: Fx::from_raw(42111), guard: Fx::from_raw(13737) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            }
        ,
    },
    // W32m medium/scavenge/flees replaces W07 large/graze/armour (season 51), cross with kind 0
    Mutant {
        place: 1, replaces: 40, season: 51, parent_row: Some(42), parent_mutant: None, how: "cross with kind 0", score: 52348,
        lives: false, count: 0, home: (-122, -284), feed: (-62, -332), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40057), girth: Fx::from_raw(15668) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(18832), mass: Fx::from_raw(41524), pitch: Fx::from_raw(856), speed: Fx::from_raw(21374), reaction: Fx::from_raw(29944), aggression: Fx::from_raw(15924), tempo: Fx::from_raw(38821), guard: Fx::from_raw(19998) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W33m medium/graze/ranged replaces W29 large/graze/ambush (season 52), cross with kind 1
    Mutant {
        place: 1, replaces: 62, season: 52, parent_row: Some(44), parent_mutant: None, how: "cross with kind 1", score: 58655,
        lives: false, count: 0, home: (112, -374), feed: (88, -374), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26397), girth: Fx::from_raw(27732) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19789), girth: Fx::from_raw(35606) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17079), mass: Fx::from_raw(45035), pitch: Fx::from_raw(4780), speed: Fx::from_raw(18885), reaction: Fx::from_raw(27739), aggression: Fx::from_raw(23179), tempo: Fx::from_raw(21348), guard: Fx::from_raw(22936) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W34m medium/scavenge/flees replaces W25 tiny/hunt/flees (season 53), cross with kind 32
    Mutant {
        place: 1, replaces: 58, season: 53, parent_row: Some(52), parent_mutant: None, how: "cross with kind 32", score: 52014,
        lives: false, count: 0, home: (-104, -254), feed: (-62, -332), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34305), girth: Fx::from_raw(29807) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(24459), girth: Fx::from_raw(41408) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(19611), mass: Fx::from_raw(40842), pitch: Fx::from_raw(11125), speed: Fx::from_raw(43383), reaction: Fx::from_raw(27909), aggression: Fx::from_raw(18342), tempo: Fx::from_raw(23736), guard: Fx::from_raw(23509) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 3, 0) },
            }
        ,
    },
    // W35m medium/scavenge/ranged replaces W13 tiny/hunt/charge (season 54), cross with kind 21
    Mutant {
        place: 1, replaces: 46, season: 54, parent_row: Some(53), parent_mutant: None, how: "cross with kind 21", score: 51208,
        lives: true, count: 960, home: (-2, -242), feed: (-62, -332), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34624), girth: Fx::from_raw(23604) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29751), girth: Fx::from_raw(25645) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25628), girth: Fx::from_raw(32262) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(14640), mass: Fx::from_raw(27752), pitch: Fx::from_raw(2192), speed: Fx::from_raw(45438), reaction: Fx::from_raw(32212), aggression: Fx::from_raw(21934), tempo: Fx::from_raw(45893), guard: Fx::from_raw(14696) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            }
        ,
    },
    // W36m medium/graze/charge replaces W04 large/hunt/ambush (season 55), mutation
    Mutant {
        place: 1, replaces: 37, season: 55, parent_row: Some(42), parent_mutant: None, how: "mutation", score: 56551,
        lives: true, count: 3, home: (-170, -422), feed: (-170, -440), radius: 7,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47240), girth: Fx::from_raw(16793) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16731), mass: Fx::from_raw(41040), pitch: Fx::from_raw(5367), speed: Fx::from_raw(19276), reaction: Fx::from_raw(22353), aggression: Fx::from_raw(15685), tempo: Fx::from_raw(31342), guard: Fx::from_raw(18004) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::NONE },
            }
        ,
    },
    // W37m small/graze/flees replaces W14 large/hunt/flees (season 56), cross with kind 17
    Mutant {
        place: 1, replaces: 47, season: 56, parent_row: Some(54), parent_mutant: None, how: "cross with kind 17", score: 51718,
        lives: true, count: 4, home: (22, -254), feed: (-2, -260), radius: 8,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(56852), girth: Fx::from_raw(11506) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22455), girth: Fx::from_raw(33846) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(12260), mass: Fx::from_raw(27559), pitch: Fx::from_raw(975), speed: Fx::from_raw(40692), reaction: Fx::from_raw(26032), aggression: Fx::from_raw(18070), tempo: Fx::from_raw(45188), guard: Fx::from_raw(16185) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(262144), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            }
        ,
    },
    // W38m tiny/scavenge/flees replaces W15 large/hunt/ranged (season 57), cross with kind 19
    Mutant {
        place: 1, replaces: 48, season: 57, parent_row: Some(63), parent_mutant: None, how: "cross with kind 19", score: 52854,
        lives: true, count: 792, home: (-50, -326), feed: (-62, -332), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(28579), girth: Fx::from_raw(32203) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16124), girth: Fx::from_raw(32870) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(29135), girth: Fx::from_raw(33542) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(4846), mass: Fx::from_raw(31914), pitch: Fx::from_raw(21844), speed: Fx::from_raw(43302), reaction: Fx::from_raw(39922), aggression: Fx::from_raw(38464), tempo: Fx::from_raw(46317), guard: Fx::from_raw(13926) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            }
        ,
    },
];
