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
    // U00 tiny/scavenge/swarm | kept | settled 110 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 110, home: (-72, 88), feed: (-42, 132), radius: 16, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 90876 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 90876, home: (-60, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 9280 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U17 tiny/scavenge/charge, U5 small/filter/swarm) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 9280, home: (-52, 76), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 3150 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U36 medium/hunt/ranged, U2 small/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 3150, home: (-26, 76), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U3 medium/hunt/ambush, U34 medium/hunt/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-8, 115), feed: (-36, 132), radius: 6, died: 289, cause: "eaten out by U33m large/hunt/ranged, U37m huge/hunt/ambush, U14 huge/hunt/ambush" },
    // U05 small/filter/swarm | kept | settled 1019 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 1019, home: (0, 128), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 large/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 88), feed: (-42, 132), radius: 6, died: 7, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U07 huge/scavenge/charge | kept | settled 233 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 233, home: (-24, 88), feed: (-42, 132), radius: 21, died: 0, cause: "" },
    // U08 large/scavenge/ranged | kept | settled 234 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 234, home: (-12, 88), feed: (-42, 132), radius: 21, died: 0, cause: "" },
    // U09 huge/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (0, 88), feed: (-42, 132), radius: 6, died: 7, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U10 medium/scavenge/charge | kept | settled 7406 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 7406, home: (-42, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U11 large/scavenge/ambush | died out | settled 0 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-72, 150), feed: (-42, 132), radius: 6, died: 10, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U12 small/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-66, 132), feed: (-42, 132), radius: 6, died: 36, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U13 large/filter/flees | kept | settled 31 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 31, home: (24, 114), feed: (42, 84), radius: 11, died: 0, cause: "" },
    // U14 huge/hunt/ambush | kept | settled 286 | feeds: hunts where its prey feeds (U37 huge/hunt/ambush, U3 medium/hunt/ambush, U33 large/hunt/ranged) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 286, home: (18, 84), feed: (-42, 132), radius: 22, died: 0, cause: "" },
    // U15 large/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 138), feed: (-42, 132), radius: 6, died: 11, cause: "crowded off its food by U10 medium/scavenge/charge" },
    // U16 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U34 medium/hunt/ranged, U3 medium/hunt/ambush, U1 small/scavenge/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (-48, 144), radius: 6, died: 50, cause: "eaten out by U14 huge/hunt/ambush, U04 large/hunt/ambush" },
    // U17 tiny/scavenge/charge | kept | settled 480340 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 480340, home: (-54, 99), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U18 large/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-42, 99), feed: (-108, 174), radius: 6, died: 192, cause: "eaten out by U14 huge/hunt/ambush, U37m huge/hunt/ambush, U04 large/hunt/ambush" },
    // U19 huge/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-30, 99), feed: (-90, 96), radius: 6, died: 3, cause: "crowded off its food by U31 medium/graze/swarm" },
    // U20 small/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-18, 99), feed: (70, 76), radius: 6, died: 34, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U21 small/scavenge/swarm | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (6, 99), feed: (-42, 132), radius: 6, died: 34, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U22 large/browse/ambush | kept | settled 6 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 6, home: (54, 144), feed: (54, 144), radius: 8, died: 0, cause: "" },
    // U23 medium/browse/ranged | kept | settled 78 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 78, home: (-54, 143), feed: (-48, 144), radius: 14, died: 0, cause: "" },
    // U24 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U34 medium/hunt/ranged, U36 medium/hunt/ranged) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (36, 84), feed: (-42, 132), radius: 6, died: 46, cause: "eaten out by U14 huge/hunt/ambush" },
    // U25 small/hunt/ranged | kept | settled 5587 | feeds: hunts where its prey feeds (U17 tiny/scavenge/charge, U2 small/hunt/ambush, U0 tiny/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 5587, home: (42, 108), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U26 huge/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-72, 110), feed: (84, 198), radius: 6, died: 3, cause: "its size class is given too little to feed even a pair" },
    // U27 small/scavenge/ranged | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U37 huge/hunt/ambush dies and where U14 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 110), feed: (-42, 132), radius: 6, died: 35, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U28 medium/graze/ranged | kept | settled 389 | feeds: grazes the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 389, home: (-48, 110), feed: (12, 102), radius: 25, died: 0, cause: "" },
    // U29 tiny/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-36, 110), feed: (-26, 76), radius: 6, died: 39, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U30 large/graze/ambush | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (96, 132), feed: (96, 132), radius: 6, died: 14, cause: "crowded off its food by U31 medium/graze/swarm" },
    // U31 medium/graze/swarm | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 204), feed: (-96, 204), radius: 6, died: 427, cause: "crowded off its food by U17 tiny/scavenge/charge" },
    // W00 large/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 228, cause: "eaten out by W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W01 huge/graze/armour | kept | settled 3 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 3, home: (-170, -302), feed: (-170, -302), radius: 7, died: 0, cause: "" },
    // W02 small/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W28 tiny/browse/flees, W14 tiny/graze/charge, W15 small/graze/swarm) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-116, -308), feed: (-110, -314), radius: 6, died: 46, cause: "its size class is given too little to feed even a pair" },
    // W03 small/scavenge/swarm | kept | settled 14931 | feeds: picks over the litter under the crowns, and scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 14931, home: (-98, -266), feed: (-62, -320), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W39 large/graze/ranged, W38 large/graze/flees, W30 medium/browse/charge) | dens: 21 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (124, -344), feed: (124, -344), radius: 6, died: 44, cause: "eaten out by W18 huge/hunt/ranged, W25 large/hunt/armour, W27 huge/hunt/ambush" },
    // W05 large/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 51, cause: "eaten out by W18 huge/hunt/ranged, W27 huge/hunt/ambush" },
    // W06 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 30, cause: "eaten out by W18 huge/hunt/ranged, W27 huge/hunt/ambush, W04 large/hunt/ambush" },
    // W07 small/graze/charge | kept | settled 629 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 62 m from any root
    Placed { lives: true, count: 629, home: (-122, -260), feed: (-122, -260), radius: 30, died: 0, cause: "" },
    // W08 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: false, count: 0, home: (-110, -278), feed: (-74, -296), radius: 6, died: 30, cause: "eaten out by W17 medium/hunt/ambush, W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W09 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 34, cause: "eaten out by W17 medium/hunt/ambush, W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W10 tiny/graze/ranged | kept | settled 2649 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 60 m from any root
    Placed { lives: true, count: 2649, home: (112, -254), feed: (112, -254), radius: 30, died: 0, cause: "" },
    // W11 small/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 105 m from the trees
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 82, cause: "eaten out by W33m medium/hunt/flees, W24 medium/hunt/flees, W17 medium/hunt/ambush" },
    // W12 medium/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 42, cause: "eaten out by W17 medium/hunt/ambush, W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W13 huge/browse/charge | kept | settled 3 | feeds: browses the litter under the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: true, count: 3, home: (-104, -248), feed: (-68, -260), radius: 7, died: 0, cause: "" },
    // W14 tiny/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-104, -380), feed: (-86, -380), radius: 6, died: 82, cause: "crowded off its food by W21 medium/browse/swarm" },
    // W15 small/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 96 m from the trees
    Placed { lives: false, count: 0, home: (166, -236), feed: (166, -236), radius: 6, died: 148, cause: "eaten out by W33m medium/hunt/flees, W24 medium/hunt/flees, W17 medium/hunt/ambush" },
    // W16 medium/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: 12 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-32, -416), feed: (-38, -440), radius: 6, died: 217, cause: "crowded off its food by W07 small/graze/charge" },
    // W17 medium/hunt/ambush | kept | settled 225 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W33 medium/hunt/flees, W21 medium/browse/swarm) | dens: 11 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 225, home: (-92, -320), feed: (-92, -320), radius: 21, died: 0, cause: "" },
    // W18 huge/hunt/ranged | kept | settled 83 | feeds: hunts where its prey feeds (W17 medium/hunt/ambush, W1 huge/graze/armour, W13 huge/browse/charge) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 83, home: (-2, -260), feed: (-44, -308), radius: 15, died: 0, cause: "" },
    // W19 large/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: false, count: 0, home: (16, -410), feed: (16, -410), radius: 6, died: 76, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W20 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W39 large/graze/ranged, W38 large/graze/flees, W32 large/browse/ranged) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (34, -374), feed: (22, -380), radius: 6, died: 39, cause: "eaten out by W18 huge/hunt/ranged, W25 large/hunt/armour, W27 huge/hunt/ambush" },
    // W21 medium/browse/swarm | kept | settled 409 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: true, count: 409, home: (-98, -416), feed: (-98, -416), radius: 26, died: 0, cause: "" },
    // W22 medium/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (94, -254), feed: (28, -248), radius: 6, died: 30, cause: "eaten out by W17 medium/hunt/ambush, W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W23 medium/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: soft open ground, 42 m from any root
    Placed { lives: false, count: 0, home: (106, -272), feed: (58, -332), radius: 6, died: 58, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W24 medium/hunt/flees | kept | settled 433 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W28 tiny/browse/flees, W7 small/graze/charge) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 433, home: (-92, -284), feed: (-98, -308), radius: 26, died: 0, cause: "" },
    // W25 large/hunt/armour | kept | settled 91 | feeds: hunts where its prey feeds (W39 large/graze/ranged, W38 large/graze/flees, W32 large/browse/ranged) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 91, home: (112, -374), feed: (22, -380), radius: 15, died: 0, cause: "" },
    // W26 large/browse/ambush | died out | settled 0 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: false, count: 0, home: (130, -392), feed: (76, -404), radius: 6, died: 258, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W27 huge/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W13 huge/browse/charge, W25 large/hunt/armour, W39 large/graze/ranged) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-8, -284), feed: (-8, -284), radius: 6, died: 71, cause: "eaten out by W18 huge/hunt/ranged" },
    // W28 tiny/browse/flees | kept | settled 2669 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: true, count: 2669, home: (-152, -344), feed: (-123, -326), radius: 30, died: 0, cause: "" },
    // W29 large/scavenge/charge | kept | settled 214 | feeds: scavenges where W18 huge/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: 16 m from the trunks, among them
    Placed { lives: true, count: 214, home: (-50, -326), feed: (-50, -326), radius: 20, died: 0, cause: "" },
    // W30 medium/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (154, -314), feed: (124, -320), radius: 6, died: 34, cause: "eaten out by W17 medium/hunt/ambush, W25 large/hunt/armour, W18 huge/hunt/ranged" },
    // W31 medium/scavenge/swarm | kept | settled 51 | feeds: scavenges where W29 large/scavenge/charge dies and where W18 huge/hunt/ranged dies | dens: 28 m from the trunks, among them
    Placed { lives: true, count: 51, home: (-62, -314), feed: (-50, -326), radius: 13, died: 0, cause: "" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U32m medium/hunt/charge replaces U19 huge/browse/ambush (season 50), cross with kind 16
    Mutant {
        place: 0, replaces: 19, season: 50, parent_row: Some(28), parent_mutant: None, how: "cross with kind 16", score: 55505,
        lives: true, count: 13, home: (-84, 162), feed: (-48, 144), radius: 9,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32052), girth: Fx::from_raw(29352) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(21580), girth: Fx::from_raw(33597) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22219), mass: Fx::from_raw(33859), pitch: Fx::from_raw(21844), speed: Fx::from_raw(40118), reaction: Fx::from_raw(27016), aggression: Fx::from_raw(22483), tempo: Fx::from_raw(46154), guard: Fx::from_raw(13592) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U33m large/hunt/ranged replaces U26 huge/browse/flees (season 51), mutation
    Mutant {
        place: 0, replaces: 26, season: 51, parent_row: Some(4), parent_mutant: None, how: "mutation", score: 53422,
        lives: true, count: 224, home: (-48, 156), feed: (-42, 138), radius: 20,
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
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(32355), mass: Fx::from_raw(33382), pitch: Fx::from_raw(3830), speed: Fx::from_raw(32683), reaction: Fx::from_raw(24548), aggression: Fx::from_raw(48443), tempo: Fx::from_raw(42869), guard: Fx::from_raw(7441) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U34m medium/hunt/ranged replaces U06 large/scavenge/charge (season 52), cross with kind 23
    Mutant {
        place: 0, replaces: 6, season: 52, parent_row: Some(8), parent_mutant: None, how: "cross with kind 23", score: 50937,
        lives: true, count: 4630, home: (-90, 180), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33757), girth: Fx::from_raw(26013) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29485), girth: Fx::from_raw(25941) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18936), mass: Fx::from_raw(33533), pitch: Fx::from_raw(21844), speed: Fx::from_raw(21558), reaction: Fx::from_raw(29296), aggression: Fx::from_raw(38759), tempo: Fx::from_raw(26179), guard: Fx::from_raw(26253) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(393216), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U35m medium/hunt/ambush replaces U09 huge/scavenge/flees (season 53), mutation
    Mutant {
        place: 0, replaces: 9, season: 53, parent_row: None, parent_mutant: Some(0), how: "mutation", score: 54319,
        lives: false, count: 0, home: (-108, 186), feed: (-48, 144), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Blade, length: Fx::from_raw(34212), girth: Fx::from_raw(29829) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26066), girth: Fx::from_raw(30577) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(24207), mass: Fx::from_raw(33786), pitch: Fx::from_raw(27121), speed: Fx::from_raw(43618), reaction: Fx::from_raw(26927), aggression: Fx::from_raw(15488), tempo: Fx::from_raw(46509), guard: Fx::from_raw(16627) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(983040), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U36m medium/hunt/ranged replaces U11 large/scavenge/ambush (season 54), mutation
    Mutant {
        place: 0, replaces: 11, season: 54, parent_row: None, parent_mutant: Some(2), how: "mutation", score: 54934,
        lives: true, count: 2311, home: (-96, 150), feed: (-48, 144), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34239), girth: Fx::from_raw(30901) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29605), girth: Fx::from_raw(27564) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Horns, tail_tip: TailTip::Club, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20000), mass: Fx::from_raw(33889), pitch: Fx::from_raw(26491), speed: Fx::from_raw(16105), reaction: Fx::from_raw(28549), aggression: Fx::from_raw(40002), tempo: Fx::from_raw(28587), guard: Fx::from_raw(19194) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(393216), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U37m huge/hunt/ambush replaces U15 large/scavenge/flees (season 55), cross with kind 14
    Mutant {
        place: 0, replaces: 15, season: 55, parent_row: Some(1), parent_mutant: None, how: "cross with kind 14", score: 49702,
        lives: true, count: 392, home: (-84, 120), feed: (-42, 132), radius: 25,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19527), girth: Fx::from_raw(32618) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(24314), girth: Fx::from_raw(36881) }),
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(47548), mass: Fx::from_raw(37240), pitch: Fx::from_raw(902), speed: Fx::from_raw(34635), reaction: Fx::from_raw(35920), aggression: Fx::from_raw(28682), tempo: Fx::from_raw(40600), guard: Fx::from_raw(11723) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U38m large/scavenge/charge replaces U30 large/graze/ambush (season 56), cross with kind 25
    Mutant {
        place: 0, replaces: 30, season: 56, parent_row: Some(7), parent_mutant: None, how: "cross with kind 25", score: 57739,
        lives: true, count: 1519, home: (-84, 102), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47301), girth: Fx::from_raw(13647) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36240), girth: Fx::from_raw(14133) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35121), mass: Fx::from_raw(22862), pitch: Fx::from_raw(23888), speed: Fx::from_raw(35533), reaction: Fx::from_raw(34678), aggression: Fx::from_raw(29812), tempo: Fx::from_raw(42833), guard: Fx::from_raw(26002) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U39m large/scavenge/ranged replaces U20 small/browse/flees (season 57), mutation, at a new size
    Mutant {
        place: 0, replaces: 20, season: 57, parent_row: Some(8), parent_mutant: None, how: "mutation, at a new size", score: 58885,
        lives: true, count: 485, home: (-102, 168), feed: (-42, 132), radius: 28,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31817), girth: Fx::from_raw(20013) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(35371), mass: Fx::from_raw(38070), pitch: Fx::from_raw(0), speed: Fx::from_raw(18516), reaction: Fx::from_raw(28185), aggression: Fx::from_raw(37872), tempo: Fx::from_raw(20894), guard: Fx::from_raw(11177) },
                form: Form { trunk: 2, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W32m large/browse/ranged replaces W06 large/graze/ranged (season 50), mutation
    Mutant {
        place: 1, replaces: 38, season: 50, parent_row: Some(32), parent_mutant: None, how: "mutation", score: 53906,
        lives: true, count: 19, home: (-122, -374), feed: (-68, -362), radius: 10,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43115), girth: Fx::from_raw(8194) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49529), girth: Fx::from_raw(1091) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47613), girth: Fx::from_raw(7211) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43877), girth: Fx::from_raw(4841) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33178), mass: Fx::from_raw(34719), pitch: Fx::from_raw(1986), speed: Fx::from_raw(20111), reaction: Fx::from_raw(33743), aggression: Fx::from_raw(16418), tempo: Fx::from_raw(20984), guard: Fx::from_raw(8992) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W33m medium/hunt/flees replaces W08 medium/graze/ranged (season 51), mutation
    Mutant {
        place: 1, replaces: 40, season: 51, parent_row: Some(56), parent_mutant: None, how: "mutation", score: 53698,
        lives: true, count: 543, home: (-128, -284), feed: (-98, -308), radius: 29,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(25086), girth: Fx::from_raw(23144) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16432), girth: Fx::from_raw(27364) }),
                    Some(LimbPair { role: Role::Strike, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23256), girth: Fx::from_raw(30836) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(14945), mass: Fx::from_raw(29415), pitch: Fx::from_raw(1048), speed: Fx::from_raw(40585), reaction: Fx::from_raw(35926), aggression: Fx::from_raw(51444), tempo: Fx::from_raw(44278), guard: Fx::from_raw(80) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W34m medium/hunt/charge replaces W22 medium/browse/flees (season 52), cross with kind 25
    Mutant {
        place: 1, replaces: 54, season: 52, parent_row: Some(56), parent_mutant: None, how: "cross with kind 25", score: 54643,
        lives: false, count: 0, home: (-146, -302), feed: (-104, -308), radius: 6,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Blade, length: Fx::from_raw(35501), girth: Fx::from_raw(15754) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15524), girth: Fx::from_raw(25400) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22850), girth: Fx::from_raw(27002) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20674), mass: Fx::from_raw(24915), pitch: Fx::from_raw(18354), speed: Fx::from_raw(37436), reaction: Fx::from_raw(41304), aggression: Fx::from_raw(45313), tempo: Fx::from_raw(47239), guard: Fx::from_raw(26119) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W35m medium/graze/armour replaces W09 medium/graze/charge (season 53), cross with kind 1
    Mutant {
        place: 1, replaces: 41, season: 53, parent_row: Some(56), parent_mutant: None, how: "cross with kind 1", score: 53133,
        lives: true, count: 146, home: (-146, -386), feed: (-146, -386), radius: 18,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(22867), girth: Fx::from_raw(29201) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(26445), girth: Fx::from_raw(29141) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(18917), mass: Fx::from_raw(32396), pitch: Fx::from_raw(180), speed: Fx::from_raw(33586), reaction: Fx::from_raw(31716), aggression: Fx::from_raw(24356), tempo: Fx::from_raw(53570), guard: Fx::from_raw(7500) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W36m small/graze/charge replaces W30 medium/browse/charge (season 54), cross with kind 16
    Mutant {
        place: 1, replaces: 62, season: 54, parent_row: Some(42), parent_mutant: None, how: "cross with kind 16", score: 53096,
        lives: false, count: 0, home: (76, -362), feed: (88, -374), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(27573), girth: Fx::from_raw(13823) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37783), girth: Fx::from_raw(9356) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38940), girth: Fx::from_raw(19107) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(10810), mass: Fx::from_raw(34743), pitch: Fx::from_raw(870), speed: Fx::from_raw(30585), reaction: Fx::from_raw(31680), aggression: Fx::from_raw(16967), tempo: Fx::from_raw(40967), guard: Fx::from_raw(17103) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(327680), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W37m medium/scavenge/ranged replaces W20 large/hunt/charge (season 55), cross with kind 24
    Mutant {
        place: 1, replaces: 52, season: 55, parent_row: Some(32), parent_mutant: None, how: "cross with kind 24", score: 49948,
        lives: true, count: 927, home: (-122, -392), feed: (-50, -326), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(29520), girth: Fx::from_raw(22402) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43656), girth: Fx::from_raw(5658) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16095), girth: Fx::from_raw(27988) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37122), girth: Fx::from_raw(15482) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(27477), mass: Fx::from_raw(33588), pitch: Fx::from_raw(1382), speed: Fx::from_raw(33074), reaction: Fx::from_raw(35080), aggression: Fx::from_raw(20536), tempo: Fx::from_raw(41512), guard: Fx::from_raw(2121) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone },
            }
        ,
    },
    // W38m large/graze/flees replaces W12 medium/graze/swarm (season 56), mutation
    Mutant {
        place: 1, replaces: 44, season: 56, parent_row: Some(32), parent_mutant: None, how: "mutation", score: 49388,
        lives: true, count: 5, home: (166, -290), feed: (166, -290), radius: 8,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46407), girth: Fx::from_raw(7682) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46552), girth: Fx::from_raw(1091) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50908), girth: Fx::from_raw(5191) }),
                    Some(LimbPair { role: Role::Strike, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45748), girth: Fx::from_raw(3469) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32482), mass: Fx::from_raw(34125), pitch: Fx::from_raw(1151), speed: Fx::from_raw(19674), reaction: Fx::from_raw(34472), aggression: Fx::from_raw(27685), tempo: Fx::from_raw(28487), guard: Fx::from_raw(12321) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Blood },
            }
        ,
    },
    // W39m large/graze/ranged replaces W04 large/hunt/ambush (season 57), mutation
    Mutant {
        place: 1, replaces: 36, season: 57, parent_row: Some(51), parent_mutant: None, how: "mutation", score: 52466,
        lives: true, count: 6, home: (148, -380), feed: (148, -380), radius: 8,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(20219), girth: Fx::from_raw(26561) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(32471), mass: Fx::from_raw(19634), pitch: Fx::from_raw(31120), speed: Fx::from_raw(40966), reaction: Fx::from_raw(32499), aggression: Fx::from_raw(17134), tempo: Fx::from_raw(45038), guard: Fx::from_raw(34292) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
];
