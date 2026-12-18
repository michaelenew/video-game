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
    // U00 tiny/scavenge/swarm | kept | settled 15175 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 15175, home: (-42, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 88), feed: (-42, 132), radius: 6, died: 649, cause: "eaten out by U38m medium/hunt/ambush, U36m medium/hunt/ambush, U40m small/hunt/swarm" },
    // U02 small/hunt/ambush | kept | settled 1264 | feeds: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 1264, home: (-52, 76), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U03 medium/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U2 small/hunt/ambush) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: false, count: 0, home: (-2, 76), feed: (-48, 144), radius: 6, died: 463, cause: "its size class is given too little to feed even a pair" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U14 medium/browse/ambush) | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-24, 138), feed: (-24, 132), radius: 6, died: 56, cause: "eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged" },
    // U05 small/filter/swarm | kept | settled 2696 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 2696, home: (6, 126), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 large/scavenge/charge | kept | settled 69 | feeds: scavenges the carcass and where U13 huge/hunt/ambush dies and where U9 small/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 69, home: (-54, 143), feed: (-42, 132), radius: 14, died: 0, cause: "" },
    // U07 huge/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 138), feed: (-42, 132), radius: 6, died: 411, cause: "eaten out by U13 huge/hunt/ambush" },
    // U08 medium/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 102), feed: (-42, 132), radius: 6, died: 28, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U09 small/scavenge/charge | kept | settled 7770 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 7770, home: (-66, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U10 medium/scavenge/ranged | kept | settled 1862 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 1862, home: (-72, 150), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U11 medium/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U39 medium/graze/charge, U36 medium/hunt/ambush, U14 medium/browse/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (42, 108), feed: (-42, 132), radius: 6, died: 66, cause: "eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged" },
    // U12 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 162), feed: (-42, 132), radius: 6, died: 7, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U13 huge/hunt/ambush | kept | settled 43 | feeds: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U14 medium/browse/ambush) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 43, home: (24, 84), feed: (-42, 132), radius: 12, died: 0, cause: "" },
    // U14 medium/browse/ambush | kept | settled 37 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 37, home: (54, 144), feed: (54, 144), radius: 12, died: 0, cause: "" },
    // U15 medium/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (-42, 132), radius: 6, died: 27, cause: "eaten out by U27 medium/hunt/swarm, U22 medium/hunt/armour, U11 medium/hunt/ranged" },
    // U16 medium/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 126), feed: (-90, 96), radius: 6, died: 69, cause: "eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged" },
    // U17 large/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U6 large/scavenge/charge dies and where U13 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-42, 99), feed: (-42, 132), radius: 6, died: 7, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U18 large/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (72, 84), feed: (70, 76), radius: 6, died: 14, cause: "crowded off its food by U31 large/graze/ranged" },
    // U19 medium/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U40 small/hunt/swarm) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (72, 108), feed: (-48, 144), radius: 6, died: 59, cause: "eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U40m small/hunt/swarm" },
    // U20 small/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (84, 198), feed: (84, 198), radius: 6, died: 35, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U21 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U39 medium/graze/charge, U14 medium/browse/ambush, U9 small/scavenge/charge) | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (12, 90), feed: (-42, 132), radius: 6, died: 52, cause: "eaten out by U27 medium/hunt/swarm, U13 huge/hunt/ambush, U23 huge/hunt/ranged" },
    // U22 medium/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U9 small/scavenge/charge, U0 tiny/scavenge/swarm, U40 small/hunt/swarm) | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (36, 96), feed: (-48, 144), radius: 6, died: 67, cause: "eaten out by U27 medium/hunt/swarm, U40m small/hunt/swarm, U13 huge/hunt/ambush" },
    // U23 huge/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U13 huge/hunt/ambush, U31 large/graze/ranged, U39 medium/graze/charge) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-54, 132), feed: (-42, 132), radius: 6, died: 112, cause: "eaten out by U13 huge/hunt/ambush" },
    // U24 medium/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 150), feed: (-26, 76), radius: 6, died: 116, cause: "eaten out by U40m small/hunt/swarm, U27 medium/hunt/swarm, U13 huge/hunt/ambush" },
    // U25 tiny/hunt/ranged | died out | settled 0 | feeds: nothing here is its food: it keeps where it fell | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (12, 102), feed: (-2, 76), radius: 6, died: 27, cause: "nothing here is food to it" },
    // U26 large/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 110), feed: (96, 132), radius: 6, died: 14, cause: "crowded off its food by U31 large/graze/ranged" },
    // U27 medium/hunt/swarm | kept | settled 132 | feeds: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U37 large/browse/charge) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 132, home: (42, 84), feed: (-42, 132), radius: 17, died: 0, cause: "" },
    // U28 huge/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-90, 180), feed: (-48, 144), radius: 6, died: 30, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U29 huge/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 204), feed: (-96, 204), radius: 6, died: 30, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U30 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U31 large/graze/ranged, U39 medium/graze/charge, U37 large/browse/charge) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-84, 150), feed: (-42, 132), radius: 6, died: 68, cause: "eaten out by U13 huge/hunt/ambush, U23 huge/hunt/ranged, U35m huge/hunt/ranged" },
    // U31 large/graze/ranged | kept | settled 42 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 42, home: (-78, 120), feed: (-42, 132), radius: 12, died: 0, cause: "" },
    // U32 small/browse/swarm | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (108, 192), feed: (108, 192), radius: 6, died: 30, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // W00 large/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: false, count: 0, home: (-170, -302), feed: (-170, -302), radius: 6, died: 242, cause: "eaten out by W28 huge/hunt/charge" },
    // W01 huge/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 192, cause: "crowded off its food by W23 medium/browse/flees" },
    // W02 small/hunt/ranged | kept | settled 273 | feeds: hunts where its prey feeds (W11 small/hunt/ambush, W35 tiny/graze/flees, W12 small/browse/charge) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 273, home: (-92, -284), feed: (-44, -296), radius: 22, died: 0, cause: "" },
    // W03 small/scavenge/swarm | died out | settled 0 | feeds: picks over the litter under the crowns, and scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | dens: 17 m from the trunks, among them
    Placed { lives: false, count: 0, home: (-80, -350), feed: (-74, -338), radius: 6, died: 30, cause: "crowded off its food by W24 small/scavenge/charge" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W15 large/browse/flees, W26 medium/hunt/ranged, W24 small/scavenge/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-98, -350), feed: (-80, -350), radius: 6, died: 88, cause: "eaten out by W28 huge/hunt/charge" },
    // W05 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 39, cause: "eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush" },
    // W06 small/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 81 m from any root
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 253, cause: "crowded off its food by W23 medium/browse/flees" },
    // W07 medium/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-98, -266), feed: (-74, -296), radius: 6, died: 51, cause: "crowded off its food by W23 medium/browse/flees" },
    // W08 small/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 95, cause: "crowded off its food by W23 medium/browse/flees" },
    // W09 large/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 105 m from the trees
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 178, cause: "eaten out by W28 huge/hunt/charge" },
    // W10 medium/graze/ambush | kept | settled 78 | feeds: grazes the open grass, away from the crowns | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 78, home: (-104, -416), feed: (-146, -386), radius: 14, died: 0, cause: "" },
    // W11 small/hunt/ambush | kept | settled 4362 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W35 tiny/graze/flees, W12 small/browse/charge) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 4362, home: (-134, -290), feed: (-110, -314), radius: 30, died: 0, cause: "" },
    // W12 small/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-104, -380), feed: (-68, -362), radius: 6, died: 38, cause: "crowded off its food by W24 small/scavenge/charge" },
    // W13 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 42, cause: "eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush" },
    // W14 medium/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: false, count: 0, home: (-104, -248), feed: (-68, -260), radius: 6, died: 51, cause: "eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush" },
    // W15 large/browse/flees | kept | settled 31 | feeds: browses the litter under the crowns | dens: the open clearing, 43 m from the trees
    Placed { lives: true, count: 31, home: (-134, -422), feed: (-98, -416), radius: 11, died: 0, cause: "" },
    // W16 medium/hunt/armour | kept | settled 480 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W12 small/browse/charge, W27 medium/hunt/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: true, count: 480, home: (-128, -320), feed: (-123, -326), radius: 27, died: 0, cause: "" },
    // W17 tiny/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W35 tiny/graze/flees) | dens: soft open ground, 60 m from any root
    Placed { lives: false, count: 0, home: (112, -254), feed: (112, -254), radius: 6, died: 26, cause: "nothing here is food to it" },
    // W18 medium/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W32 medium/hunt/ambush, W16 medium/hunt/armour) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-116, -308), feed: (-110, -314), radius: 6, died: 70, cause: "eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush" },
    // W19 tiny/hunt/ranged | died out | settled 0 | feeds: nothing here is its food: it keeps where it fell | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-32, -242), feed: (-20, -236), radius: 6, died: 26, cause: "nothing here is food to it" },
    // W20 medium/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (112, -374), feed: (16, -410), radius: 6, died: 49, cause: "eaten out by W28 huge/hunt/charge, W26 medium/hunt/ranged, W04 large/hunt/ambush" },
    // W21 small/hunt/charge | kept | settled 220 | feeds: hunts where its prey feeds (W11 small/hunt/ambush, W35 tiny/graze/flees, W2 small/hunt/ranged) | dens: 10 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 220, home: (-44, -296), feed: (-44, -296), radius: 20, died: 0, cause: "" },
    // W22 huge/graze/charge | kept | settled 7 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 7, home: (130, -320), feed: (166, -290), radius: 8, died: 0, cause: "" },
    // W23 medium/browse/flees | kept | settled 167 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 167, home: (-152, -344), feed: (-123, -326), radius: 18, died: 0, cause: "" },
    // W24 small/scavenge/charge | kept | settled 19966 | feeds: picks over the litter under the crowns, and scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | dens: 18 m from the trunks, among them
    Placed { lives: true, count: 19966, home: (-74, -332), feed: (-74, -338), radius: 30, died: 0, cause: "" },
    // W25 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W16 medium/hunt/armour, W26 medium/hunt/ranged) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-128, -338), feed: (-122, -320), radius: 6, died: 55, cause: "eaten out by W28 huge/hunt/charge, W04 large/hunt/ambush" },
    // W26 medium/hunt/ranged | kept | settled 90 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W16 medium/hunt/armour, W32 medium/hunt/ambush) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 90, home: (-152, -314), feed: (-122, -320), radius: 15, died: 0, cause: "" },
    // W27 medium/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W24 small/scavenge/charge, W11 small/hunt/ambush, W35 tiny/graze/flees) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-68, -272), feed: (-110, -314), radius: 6, died: 644, cause: "eaten out by W16 medium/hunt/armour, W32m medium/hunt/ambush, W26 medium/hunt/ranged" },
    // W28 huge/hunt/charge | kept | settled 215 | feeds: hunts where its prey feeds (W15 large/browse/flees, W26 medium/hunt/ranged, W33 large/graze/flees) | dens: 18 m from the trunks, among them, in cover
    Placed { lives: true, count: 215, home: (-74, -368), feed: (-68, -362), radius: 20, died: 0, cause: "" },
    // W29 medium/scavenge/armour | kept | settled 1146 | feeds: scavenges where W28 huge/hunt/charge dies and where W24 small/scavenge/charge dies | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 1146, home: (-2, -260), feed: (-62, -332), radius: 30, died: 0, cause: "" },
    // W30 large/scavenge/armour | died out | settled 0 | feeds: scavenges where W28 huge/hunt/charge dies and where W29 medium/scavenge/armour dies | dens: 22 m from the trunks, among them
    Placed { lives: false, count: 0, home: (-56, -320), feed: (-62, -332), radius: 6, died: 182, cause: "crowded off its food by W24 small/scavenge/charge" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m medium/hunt/ranged replaces U12 large/scavenge/ranged (season 50), mutation
    Mutant {
        place: 0, replaces: 12, season: 50, parent_row: Some(27), parent_mutant: None, how: "mutation", score: 52158,
        lives: false, count: 0, home: (90, 168), feed: (-48, 144), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45180), girth: Fx::from_raw(14492) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17052), mass: Fx::from_raw(40547), pitch: Fx::from_raw(385), speed: Fx::from_raw(19746), reaction: Fx::from_raw(26971), aggression: Fx::from_raw(21821), tempo: Fx::from_raw(38433), guard: Fx::from_raw(16245) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Fire },
            }
        ,
    },
    // U34m medium/scavenge/ranged replaces U17 large/scavenge/flees (season 51), mutation
    Mutant {
        place: 0, replaces: 17, season: 51, parent_row: Some(10), parent_mutant: None, how: "mutation", score: 56491,
        lives: true, count: 24, home: (78, 180), feed: (-42, 132), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34602), girth: Fx::from_raw(23380) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(35513), girth: Fx::from_raw(23097) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(13885), mass: Fx::from_raw(32247), pitch: Fx::from_raw(21844), speed: Fx::from_raw(36086), reaction: Fx::from_raw(26094), aggression: Fx::from_raw(34520), tempo: Fx::from_raw(32815), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(35668), spit: true, magic: Magic::None },
            }
        ,
    },
    // U35m huge/hunt/ranged replaces U18 large/browse/charge (season 52), cross with kind 4
    Mutant {
        place: 0, replaces: 18, season: 52, parent_row: Some(23), parent_mutant: None, how: "cross with kind 4", score: 53595,
        lives: false, count: 0, home: (-42, 156), feed: (-30, 132), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49044), girth: Fx::from_raw(8039) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(40064), mass: Fx::from_raw(36270), pitch: Fx::from_raw(1275), speed: Fx::from_raw(22081), reaction: Fx::from_raw(27376), aggression: Fx::from_raw(42331), tempo: Fx::from_raw(35038), guard: Fx::from_raw(20231) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U36m medium/hunt/ambush replaces U26 large/browse/flees (season 53), cross with kind 33
    Mutant {
        place: 0, replaces: 26, season: 53, parent_row: Some(2), parent_mutant: None, how: "cross with kind 33", score: 49634,
        lives: true, count: 412, home: (50, 76), feed: (-48, 144), radius: 26,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Sucker, length: Fx::from_raw(18425), girth: Fx::from_raw(30353) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15591), mass: Fx::from_raw(40984), pitch: Fx::from_raw(190), speed: Fx::from_raw(26156), reaction: Fx::from_raw(26085), aggression: Fx::from_raw(33516), tempo: Fx::from_raw(45795), guard: Fx::from_raw(13441) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Shadow },
            }
        ,
    },
    // U37m large/browse/charge replaces U15 medium/scavenge/flees (season 54), cross with kind 24
    Mutant {
        place: 0, replaces: 15, season: 54, parent_row: Some(13), parent_mutant: None, how: "cross with kind 24", score: 54484,
        lives: true, count: 12, home: (72, 156), feed: (-108, 174), radius: 9,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33367), girth: Fx::from_raw(25433) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33267), girth: Fx::from_raw(26430) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(25360), girth: Fx::from_raw(27555) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(32526), mass: Fx::from_raw(37450), pitch: Fx::from_raw(0), speed: Fx::from_raw(24750), reaction: Fx::from_raw(31142), aggression: Fx::from_raw(21176), tempo: Fx::from_raw(38489), guard: Fx::from_raw(11587) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U38m medium/hunt/ambush replaces U25 tiny/hunt/ranged (season 55), cross with kind 10
    Mutant {
        place: 0, replaces: 25, season: 55, parent_row: Some(3), parent_mutant: None, how: "cross with kind 10", score: 50726,
        lives: true, count: 489, home: (-102, 168), feed: (-48, 144), radius: 28,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29892), girth: Fx::from_raw(26580) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(24737), girth: Fx::from_raw(29223) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(13751), mass: Fx::from_raw(31277), pitch: Fx::from_raw(969), speed: Fx::from_raw(47397), reaction: Fx::from_raw(25584), aggression: Fx::from_raw(30215), tempo: Fx::from_raw(45483), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U39m medium/graze/charge replaces U08 medium/scavenge/charge (season 56), cross with kind 6
    Mutant {
        place: 0, replaces: 8, season: 56, parent_row: Some(14), parent_mutant: None, how: "cross with kind 6", score: 53937,
        lives: true, count: 97, home: (84, 144), feed: (12, 102), radius: 15,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(28927), girth: Fx::from_raw(31112) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43550), girth: Fx::from_raw(11496) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26845), girth: Fx::from_raw(37708) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(26835), mass: Fx::from_raw(42196), pitch: Fx::from_raw(21844), speed: Fx::from_raw(31097), reaction: Fx::from_raw(24917), aggression: Fx::from_raw(17445), tempo: Fx::from_raw(21290), guard: Fx::from_raw(29162) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U40m small/hunt/swarm replaces U28 huge/browse/ambush (season 57), cross with kind 34
    Mutant {
        place: 0, replaces: 28, season: 57, parent_row: Some(5), parent_mutant: None, how: "cross with kind 34", score: 52031,
        lives: true, count: 171, home: (-108, 186), feed: (-42, 132), radius: 19,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33137), girth: Fx::from_raw(24664) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(30561), girth: Fx::from_raw(25886) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(10606), mass: Fx::from_raw(32938), pitch: Fx::from_raw(21844), speed: Fx::from_raw(37535), reaction: Fx::from_raw(26555), aggression: Fx::from_raw(24818), tempo: Fx::from_raw(33814), guard: Fx::from_raw(5681) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 102, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W31m medium/scavenge/armour replaces W17 tiny/hunt/charge (season 50), mutation
    Mutant {
        place: 1, replaces: 50, season: 50, parent_row: Some(62), parent_mutant: None, how: "mutation", score: 49856,
        lives: true, count: 9, home: (-68, -308), feed: (-62, -332), radius: 9,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(12417), girth: Fx::from_raw(35331) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27976), mass: Fx::from_raw(41348), pitch: Fx::from_raw(13535), speed: Fx::from_raw(25039), reaction: Fx::from_raw(25944), aggression: Fx::from_raw(41701), tempo: Fx::from_raw(44724), guard: Fx::from_raw(41693) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone },
            }
        ,
    },
    // W32m medium/hunt/ambush replaces W19 tiny/hunt/ranged (season 51), cross with kind 25
    Mutant {
        place: 1, replaces: 52, season: 51, parent_row: Some(60), parent_mutant: None, how: "cross with kind 25", score: 52905,
        lives: true, count: 102, home: (-80, -260), feed: (-110, -314), radius: 16,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(28467), girth: Fx::from_raw(22872) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(19617), mass: Fx::from_raw(27257), pitch: Fx::from_raw(26828), speed: Fx::from_raw(38772), reaction: Fx::from_raw(31890), aggression: Fx::from_raw(40826), tempo: Fx::from_raw(48088), guard: Fx::from_raw(19295) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W33m large/graze/flees replaces W03 small/scavenge/swarm (season 52), cross with kind 15
    Mutant {
        place: 1, replaces: 36, season: 52, parent_row: Some(42), parent_mutant: None, how: "cross with kind 15", score: 60230,
        lives: true, count: 11, home: (148, -380), feed: (148, -380), radius: 9,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(37082), girth: Fx::from_raw(16259) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25981), girth: Fx::from_raw(35622) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(32301), mass: Fx::from_raw(34608), pitch: Fx::from_raw(1015), speed: Fx::from_raw(40188), reaction: Fx::from_raw(28969), aggression: Fx::from_raw(25765), tempo: Fx::from_raw(46336), guard: Fx::from_raw(33267) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W34m large/scavenge/charge replaces W12 small/browse/charge (season 53), cross with kind 30
    Mutant {
        place: 1, replaces: 45, season: 53, parent_row: Some(57), parent_mutant: None, how: "cross with kind 30", score: 51498,
        lives: true, count: 288, home: (-62, -290), feed: (-62, -332), radius: 22,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(28925), girth: Fx::from_raw(29488) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41078), girth: Fx::from_raw(15052) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35961), mass: Fx::from_raw(35294), pitch: Fx::from_raw(963), speed: Fx::from_raw(26642), reaction: Fx::from_raw(38240), aggression: Fx::from_raw(34167), tempo: Fx::from_raw(41517), guard: Fx::from_raw(21953) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Dark },
            }
        ,
    },
    // W35m tiny/graze/flees replaces W05 medium/graze/charge (season 54), mutation, at a new size
    Mutant {
        place: 1, replaces: 38, season: 54, parent_row: Some(56), parent_mutant: None, how: "mutation, at a new size", score: 54561,
        lives: true, count: 2796, home: (124, -242), feed: (112, -254), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41029), girth: Fx::from_raw(18663) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(2248), mass: Fx::from_raw(35123), pitch: Fx::from_raw(280), speed: Fx::from_raw(21837), reaction: Fx::from_raw(31268), aggression: Fx::from_raw(16357), tempo: Fx::from_raw(28015), guard: Fx::from_raw(7976) },
                form: Form { trunk: 4, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W36m medium/hunt/armour replaces W13 medium/graze/flees (season 55), cross with kind 32
    Mutant {
        place: 1, replaces: 46, season: 55, parent_row: Some(44), parent_mutant: None, how: "cross with kind 32", score: 50103,
        lives: false, count: 0, home: (-98, -308), feed: (-110, -314), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49625), girth: Fx::from_raw(6480) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43948), girth: Fx::from_raw(7857) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18727), mass: Fx::from_raw(39144), pitch: Fx::from_raw(17854), speed: Fx::from_raw(21364), reaction: Fx::from_raw(32448), aggression: Fx::from_raw(38102), tempo: Fx::from_raw(50006), guard: Fx::from_raw(16006) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W37m medium/scavenge/ranged replaces W20 medium/browse/ranged (season 56), cross with kind 36
    Mutant {
        place: 1, replaces: 53, season: 56, parent_row: Some(63), parent_mutant: None, how: "cross with kind 36", score: 51938,
        lives: false, count: 0, home: (-50, -278), feed: (-62, -332), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(24578), girth: Fx::from_raw(34078) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(26138), girth: Fx::from_raw(28430) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(25423), mass: Fx::from_raw(34651), pitch: Fx::from_raw(4104), speed: Fx::from_raw(27337), reaction: Fx::from_raw(37612), aggression: Fx::from_raw(37895), tempo: Fx::from_raw(47394), guard: Fx::from_raw(16946) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W38m small/graze/charge replaces W07 medium/graze/armour (season 57), cross with kind 1
    Mutant {
        place: 1, replaces: 40, season: 57, parent_row: Some(54), parent_mutant: None, how: "cross with kind 1", score: 55786,
        lives: true, count: 929, home: (-74, -242), feed: (-122, -260), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(47354), girth: Fx::from_raw(23259) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46499), girth: Fx::from_raw(7712) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9655), mass: Fx::from_raw(37041), pitch: Fx::from_raw(1067), speed: Fx::from_raw(24127), reaction: Fx::from_raw(32006), aggression: Fx::from_raw(19324), tempo: Fx::from_raw(22047), guard: Fx::from_raw(15546) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(14282), spit: false, magic: Magic::None },
            }
        ,
    },
];
