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
    // U00 tiny/scavenge/swarm | kept | settled 27076 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 27076, home: (-72, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 9577 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 9577, home: (-60, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 471 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U40 tiny/graze/ambush) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 471, home: (-52, 76), feed: (-42, 132), radius: 27, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 222 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U33 medium/browse/ambush, U2 small/hunt/ambush) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 222, home: (-2, 76), feed: (-42, 132), radius: 20, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U38 large/graze/ranged, U24 large/browse/charge) | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-6, 144), feed: (-6, 126), radius: 6, died: 272, cause: "eaten out by U14 huge/hunt/charge" },
    // U05 small/filter/swarm | kept | settled 1921 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 1921, home: (6, 132), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 medium/scavenge/ranged | kept | settled 1119 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: true, count: 1119, home: (-42, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U07 huge/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-72, 144), feed: (-42, 132), radius: 6, died: 4, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U08 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-78, 114), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U11 huge/scavenge/ranged" },
    // U09 large/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-78, 162), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U11 huge/scavenge/ranged" },
    // U10 medium/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 132), feed: (-42, 132), radius: 6, died: 167, cause: "eaten out by U19 small/hunt/swarm, U03 medium/hunt/ambush, U39m medium/hunt/ambush" },
    // U11 huge/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 150), feed: (-42, 132), radius: 6, died: 280, cause: "eaten out by U14 huge/hunt/charge" },
    // U12 medium/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 180), feed: (-42, 132), radius: 6, died: 175, cause: "eaten out by U19 small/hunt/swarm, U03 medium/hunt/ambush, U14 huge/hunt/charge" },
    // U13 small/scavenge/charge | kept | settled 2 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: true, count: 2, home: (-54, 143), feed: (-42, 132), radius: 7, died: 0, cause: "" },
    // U14 huge/hunt/charge | kept | settled 23 | feeds: hunts where its prey feeds (U38 large/graze/ranged, U32 huge/browse/ranged, U24 large/browse/charge) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 23, home: (42, 84), feed: (-42, 132), radius: 10, died: 0, cause: "" },
    // U15 medium/filter/charge | kept | settled 138 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 138, home: (36, 132), feed: (42, 84), radius: 17, died: 0, cause: "" },
    // U16 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U38 large/graze/ranged, U24 large/browse/charge, U3 medium/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (-42, 132), radius: 6, died: 40, cause: "eaten out by U14 huge/hunt/charge, U04 large/hunt/ambush, U29 large/hunt/charge" },
    // U17 small/hunt/charge | kept | settled 19 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U40 tiny/graze/ambush) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 19, home: (42, 108), feed: (-42, 132), radius: 10, died: 0, cause: "" },
    // U18 large/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (12, 102), feed: (-42, 132), radius: 6, died: 206, cause: "eaten out by U14 huge/hunt/charge" },
    // U19 small/hunt/swarm | kept | settled 587 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U33 medium/browse/ambush, U15 medium/filter/charge) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 587, home: (24, 84), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U20 medium/scavenge/charge | kept | settled 39 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the near shallows, in the water
    Placed { lives: true, count: 39, home: (-24, 132), feed: (-30, 132), radius: 12, died: 0, cause: "" },
    // U21 medium/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U33 medium/browse/ambush, U0 tiny/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-54, 132), feed: (-42, 132), radius: 6, died: 199, cause: "eaten out by U19 small/hunt/swarm, U03 medium/hunt/ambush, U39m medium/hunt/ambush" },
    // U22 medium/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U33 medium/browse/ambush, U0 tiny/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-90, 162), feed: (-42, 132), radius: 6, died: 79, cause: "eaten out by U19 small/hunt/swarm, U03 medium/hunt/ambush, U36m medium/hunt/ambush" },
    // U23 medium/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U15 medium/filter/charge, U33 medium/browse/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-90, 120), feed: (-42, 132), radius: 6, died: 60, cause: "eaten out by U14 huge/hunt/charge, U04 large/hunt/ambush" },
    // U24 large/browse/charge | kept | settled 16 | feeds: browses the spill drifted to the far shallows | dens: the builder's den, by its spiral of stones on the hill
    Placed { lives: true, count: 16, home: (-98, 349), feed: (-108, 174), radius: 10, died: 0, cause: "" },
    // U25 large/scavenge/flees | kept | settled 69 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U6 medium/scavenge/ranged dies | dens: the dry basin floor
    Placed { lives: true, count: 69, home: (-66, 126), feed: (-42, 132), radius: 14, died: 0, cause: "" },
    // U26 small/hunt/armour | kept | settled 499 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U40 tiny/graze/ambush) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 499, home: (42, 96), feed: (-42, 132), radius: 28, died: 0, cause: "" },
    // U27 tiny/browse/swarm | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (78, 84), feed: (70, 76), radius: 6, died: 34, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U28 medium/hunt/flees | kept | settled 36 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U33 medium/browse/ambush, U0 tiny/scavenge/swarm) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 36, home: (-60, 110), feed: (-42, 132), radius: 12, died: 0, cause: "" },
    // U29 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U38 large/graze/ranged, U24 large/browse/charge, U3 medium/hunt/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-90, 108), feed: (-42, 132), radius: 6, died: 48, cause: "eaten out by U14 huge/hunt/charge" },
    // U30 medium/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (84, 198), feed: (84, 198), radius: 6, died: 217, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U31 large/graze/ranged | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (54, 121), feed: (-26, 76), radius: 6, died: 553, cause: "eaten out by U14 huge/hunt/charge" },
    // U32 huge/browse/ranged | kept | settled 4 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 4, home: (-90, 96), feed: (-90, 96), radius: 8, died: 0, cause: "" },
    // W00 large/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 61 m from any root
    Placed { lives: false, count: 0, home: (-170, -302), feed: (-170, -302), radius: 6, died: 415, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged" },
    // W01 huge/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 39, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W02 small/hunt/ranged | kept | settled 73 | feeds: hunts where its prey feeds (W33 tiny/graze/ambush, W37 tiny/graze/ranged, W13 tiny/hunt/charge) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 73, home: (-2, -260), feed: (10, -266), radius: 14, died: 0, cause: "" },
    // W03 small/scavenge/swarm | kept | settled 6062 | feeds: picks over the litter under the crowns, and scavenges where W3 small/scavenge/swarm dies and where W24 huge/hunt/ranged dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 6062, home: (-104, -380), feed: (-50, -326), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W22 medium/hunt/charge, W29 medium/hunt/ranged, W10 medium/graze/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-50, -296), feed: (-56, -308), radius: 6, died: 32, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush, W16 large/hunt/armour" },
    // W05 large/graze/charge | kept | settled 20 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 20, home: (130, -320), feed: (166, -290), radius: 10, died: 0, cause: "" },
    // W06 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 26, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush, W14 large/hunt/flees" },
    // W07 large/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 30, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush, W16 large/hunt/armour" },
    // W08 large/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-98, -266), feed: (-68, -260), radius: 6, died: 34, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush, W16 large/hunt/armour" },
    // W09 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (-98, -236), feed: (-74, -296), radius: 6, died: 205, cause: "eaten out by W22 medium/hunt/charge, W17 large/hunt/charge, W29 medium/hunt/ranged" },
    // W10 medium/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 281, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W11 small/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 105 m from the trees
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 60, cause: "eaten out by W22 medium/hunt/charge, W17 large/hunt/charge, W29 medium/hunt/ranged" },
    // W12 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 61, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W13 tiny/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W33 tiny/graze/ambush, W37 tiny/graze/ranged) | dens: 22 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (16, -254), feed: (10, -254), radius: 6, died: 26, cause: "nothing here is food to it" },
    // W14 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W17 large/hunt/charge, W19 medium/browse/charge, W22 medium/hunt/charge) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-68, -326), feed: (-50, -326), radius: 6, died: 32, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W15 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W17 large/hunt/charge, W22 medium/hunt/charge, W19 medium/browse/charge) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-32, -374), feed: (-50, -326), radius: 6, died: 41, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W16 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W17 large/hunt/charge, W22 medium/hunt/charge, W19 medium/browse/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-56, -374), feed: (-50, -326), radius: 6, died: 35, cause: "eaten out by W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W17 large/hunt/charge | kept | settled 39 | feeds: hunts where its prey feeds (W22 medium/hunt/charge, W19 medium/browse/charge, W32 medium/graze/ambush) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 39, home: (-92, -284), feed: (-50, -326), radius: 12, died: 0, cause: "" },
    // W18 medium/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (112, -374), feed: (16, -410), radius: 6, died: 82, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W19 medium/browse/charge | kept | settled 45 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 45, home: (-152, -314), feed: (-123, -326), radius: 12, died: 0, cause: "" },
    // W20 small/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (-122, -392), feed: (-86, -380), radius: 6, died: 56, cause: "crowded off its food by W30 huge/browse/charge" },
    // W21 small/graze/swarm | kept | settled 789 | feeds: grazes the open grass, away from the crowns | dens: 15 m off a giant's trunk, in the trees
    Placed { lives: true, count: 789, home: (-116, -350), feed: (-146, -386), radius: 30, died: 0, cause: "" },
    // W22 medium/hunt/charge | kept | settled 58 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W29 medium/hunt/ranged, W2 small/hunt/ranged) | dens: 33 m from the trunks, among them, in cover
    Placed { lives: true, count: 58, home: (-68, -302), feed: (-68, -302), radius: 13, died: 0, cause: "" },
    // W23 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 96 m from any root
    Placed { lives: false, count: 0, home: (166, -236), feed: (166, -236), radius: 6, died: 178, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged" },
    // W24 huge/hunt/ranged | kept | settled 9 | feeds: hunts where its prey feeds (W28 huge/hunt/ambush, W17 large/hunt/charge, W19 medium/browse/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: true, count: 9, home: (-50, -326), feed: (-50, -326), radius: 9, died: 0, cause: "" },
    // W25 large/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (94, -254), feed: (28, -248), radius: 6, died: 39, cause: "eaten out by W17 large/hunt/charge, W24 huge/hunt/ranged, W28 huge/hunt/ambush" },
    // W26 tiny/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: 12 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-32, -416), feed: (-38, -440), radius: 6, died: 307, cause: "crowded off its food by W30 huge/browse/charge" },
    // W27 large/browse/ambush | kept | settled 32 | feeds: browses the litter under the crowns | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 32, home: (-104, -428), feed: (-98, -416), radius: 11, died: 0, cause: "" },
    // W28 huge/hunt/ambush | kept | settled 4 | feeds: hunts where its prey feeds (W22 medium/hunt/charge, W29 medium/hunt/ranged, W4 large/hunt/ambush) | dens: 70 m from the trunks, among them
    Placed { lives: true, count: 4, home: (-170, -284), feed: (-50, -314), radius: 8, died: 0, cause: "" },
    // W29 medium/hunt/ranged | kept | settled 16 | feeds: hunts where its prey feeds (W21 small/graze/swarm, W2 small/hunt/ranged, W38 small/hunt/ranged) | dens: 70 m from the trunks, among them
    Placed { lives: true, count: 16, home: (-170, -374), feed: (-74, -320), radius: 10, died: 0, cause: "" },
    // W30 huge/browse/charge | kept | settled 6 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 6, home: (-122, -374), feed: (-68, -362), radius: 8, died: 0, cause: "" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m medium/browse/ambush replaces U08 large/scavenge/ranged (season 50), cross with kind 19
    Mutant {
        place: 0, replaces: 8, season: 50, parent_row: Some(24), parent_mutant: None, how: "cross with kind 19", score: 52060,
        lives: true, count: 236, home: (60, 156), feed: (-48, 144), radius: 21,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(30681), girth: Fx::from_raw(30289) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(26401), girth: Fx::from_raw(28884) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33157), girth: Fx::from_raw(27985) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(15564), mass: Fx::from_raw(35383), pitch: Fx::from_raw(26687), speed: Fx::from_raw(27330), reaction: Fx::from_raw(38997), aggression: Fx::from_raw(21545), tempo: Fx::from_raw(21428), guard: Fx::from_raw(30023) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: true },
                organ: Organ { glow: Fx::from_raw(22872), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U34m medium/hunt/ranged replaces U09 large/scavenge/armour (season 51), cross with kind 22
    Mutant {
        place: 0, replaces: 9, season: 51, parent_row: Some(6), parent_mutant: None, how: "cross with kind 22", score: 56853,
        lives: true, count: 55, home: (-108, 192), feed: (-42, 132), radius: 13,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(23260), girth: Fx::from_raw(33715) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22415), girth: Fx::from_raw(27531) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(16188), mass: Fx::from_raw(34451), pitch: Fx::from_raw(16663), speed: Fx::from_raw(45349), reaction: Fx::from_raw(34873), aggression: Fx::from_raw(43731), tempo: Fx::from_raw(38538), guard: Fx::from_raw(19729) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 1, 0).with_second(0) },
            }
        ,
    },
    // U35m large/browse/charge replaces U07 huge/scavenge/charge (season 52), cross with kind 24
    Mutant {
        place: 0, replaces: 7, season: 52, parent_row: Some(31), parent_mutant: None, how: "cross with kind 24", score: 55038,
        lives: false, count: 0, home: (96, 132), feed: (96, 132), radius: 6,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(30474), girth: Fx::from_raw(26572) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(21312), girth: Fx::from_raw(32997) }),
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(19821), girth: Fx::from_raw(30007) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(30690), mass: Fx::from_raw(36703), pitch: Fx::from_raw(25034), speed: Fx::from_raw(21347), reaction: Fx::from_raw(29955), aggression: Fx::from_raw(15781), tempo: Fx::from_raw(33908), guard: Fx::from_raw(11747) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 0, 0).with_second(4) },
            }
        ,
    },
    // U36m medium/hunt/ambush replaces U27 tiny/browse/swarm (season 53), cross with kind 3
    Mutant {
        place: 0, replaces: 27, season: 53, parent_row: Some(3), parent_mutant: None, how: "cross with kind 3", score: 51886,
        lives: true, count: 21, home: (70, 76), feed: (-42, 132), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(13317), girth: Fx::from_raw(32136) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(9495), girth: Fx::from_raw(32136) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(17743), girth: Fx::from_raw(34313) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22746), mass: Fx::from_raw(33875), pitch: Fx::from_raw(1242), speed: Fx::from_raw(21992), reaction: Fx::from_raw(38147), aggression: Fx::from_raw(38320), tempo: Fx::from_raw(36224), guard: Fx::from_raw(2398) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U37m medium/hunt/charge replaces U16 large/hunt/flees (season 54), cross with kind 17
    Mutant {
        place: 0, replaces: 16, season: 54, parent_row: Some(32), parent_mutant: None, how: "cross with kind 17", score: 51078,
        lives: true, count: 17, home: (24, 114), feed: (18, 108), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35422), girth: Fx::from_raw(24435) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36167), girth: Fx::from_raw(24160) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(25977), mass: Fx::from_raw(34564), pitch: Fx::from_raw(3591), speed: Fx::from_raw(20009), reaction: Fx::from_raw(24769), aggression: Fx::from_raw(38751), tempo: Fx::from_raw(24818), guard: Fx::from_raw(7257) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Water, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U38m large/graze/ranged replaces U29 large/hunt/charge (season 55), cross with kind 31
    Mutant {
        place: 0, replaces: 29, season: 55, parent_row: Some(26), parent_mutant: None, how: "cross with kind 31", score: 51092,
        lives: true, count: 35, home: (108, 204), feed: (54, 144), radius: 11,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43974), girth: Fx::from_raw(15272) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28585), girth: Fx::from_raw(31018) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(31101), mass: Fx::from_raw(35193), pitch: Fx::from_raw(5720), speed: Fx::from_raw(28928), reaction: Fx::from_raw(28946), aggression: Fx::from_raw(26819), tempo: Fx::from_raw(43459), guard: Fx::from_raw(4642) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::new(super::School::Dark, super::School::None, 2, 0).with_second(0) },
            }
        ,
    },
    // U39m medium/hunt/ambush replaces U23 medium/hunt/armour (season 61), mutation, at a new size
    Mutant {
        place: 0, replaces: 23, season: 61, parent_row: None, parent_mutant: Some(3), how: "mutation, at a new size", score: 51154,
        lives: true, count: 34, home: (50, 76), feed: (-42, 132), radius: 11,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(15652), girth: Fx::from_raw(31862) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13244), girth: Fx::from_raw(35880) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Sucker, length: Fx::from_raw(17337), girth: Fx::from_raw(35971) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(24661), mass: Fx::from_raw(35935), pitch: Fx::from_raw(1222), speed: Fx::from_raw(20908), reaction: Fx::from_raw(37496), aggression: Fx::from_raw(39737), tempo: Fx::from_raw(33627), guard: Fx::from_raw(1883) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U40m tiny/graze/ambush replaces U22 medium/hunt/charge (season 80), mutation, at a new size
    Mutant {
        place: 0, replaces: 22, season: 80, parent_row: Some(30), parent_mutant: None, how: "mutation, at a new size", score: 50718,
        lives: true, count: 5857, home: (90, 96), feed: (12, 102), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(15799), girth: Fx::from_raw(26199) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(209), mass: Fx::from_raw(45262), pitch: Fx::from_raw(816), speed: Fx::from_raw(27578), reaction: Fx::from_raw(25273), aggression: Fx::from_raw(17286), tempo: Fx::from_raw(45571), guard: Fx::from_raw(19935) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Light, schools: Schools::new(super::School::Light, super::School::None, 2, 0).with_second(4) },
            }
        ,
    },
    // W31m medium/scavenge/swarm replaces W06 large/graze/ranged (season 50), cross with kind 10
    Mutant {
        place: 1, replaces: 39, season: 50, parent_row: Some(36), parent_mutant: None, how: "cross with kind 10", score: 54226,
        lives: false, count: 0, home: (-128, -284), feed: (-50, -326), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46010), girth: Fx::from_raw(11207) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44667), girth: Fx::from_raw(11473) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42058), girth: Fx::from_raw(15690) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(41831), girth: Fx::from_raw(9274) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(19895), mass: Fx::from_raw(34839), pitch: Fx::from_raw(12259), speed: Fx::from_raw(30685), reaction: Fx::from_raw(30912), aggression: Fx::from_raw(33292), tempo: Fx::from_raw(32983), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 54, spread: Fx::from_raw(196608) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W32m medium/graze/ambush replaces W13 tiny/hunt/charge (season 51), mutation
    Mutant {
        place: 1, replaces: 46, season: 51, parent_row: Some(52), parent_mutant: None, how: "mutation", score: 53406,
        lives: true, count: 31, home: (148, -380), feed: (148, -380), radius: 11,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38843), girth: Fx::from_raw(13202) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(28043), mass: Fx::from_raw(29526), pitch: Fx::from_raw(20140), speed: Fx::from_raw(42365), reaction: Fx::from_raw(33624), aggression: Fx::from_raw(17488), tempo: Fx::from_raw(44610), guard: Fx::from_raw(14582) },
                form: Form { trunk: 3, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W33m tiny/graze/ambush replaces W07 large/graze/armour (season 52), cross with kind 26
    Mutant {
        place: 1, replaces: 40, season: 52, parent_row: Some(33), parent_mutant: None, how: "cross with kind 26", score: 51851,
        lives: true, count: 2172, home: (112, -254), feed: (112, -254), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(20254), girth: Fx::from_raw(31496) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1078), mass: Fx::from_raw(30875), pitch: Fx::from_raw(21844), speed: Fx::from_raw(48610), reaction: Fx::from_raw(27115), aggression: Fx::from_raw(16666), tempo: Fx::from_raw(43931), guard: Fx::from_raw(15325) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W34m medium/scavenge/charge replaces W04 large/hunt/ambush (season 53), cross with kind 5
    Mutant {
        place: 1, replaces: 37, season: 53, parent_row: Some(53), parent_mutant: None, how: "cross with kind 5", score: 50095,
        lives: true, count: 8, home: (-74, -344), feed: (-50, -326), radius: 8,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63146), girth: Fx::from_raw(13533) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36254), girth: Fx::from_raw(16445) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(23300), mass: Fx::from_raw(31233), pitch: Fx::from_raw(0), speed: Fx::from_raw(29897), reaction: Fx::from_raw(35098), aggression: Fx::from_raw(27006), tempo: Fx::from_raw(40851), guard: Fx::from_raw(10572) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(655360), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W35m medium/scavenge/swarm replaces W14 large/hunt/flees (season 54), cross with kind 34
    Mutant {
        place: 1, replaces: 47, season: 54, parent_row: None, parent_mutant: Some(0), how: "cross with kind 34", score: 51111,
        lives: true, count: 798, home: (-110, -278), feed: (-50, -326), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48633), girth: Fx::from_raw(12964) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43979), girth: Fx::from_raw(12479) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22025), mass: Fx::from_raw(34828), pitch: Fx::from_raw(6269), speed: Fx::from_raw(26536), reaction: Fx::from_raw(32116), aggression: Fx::from_raw(18848), tempo: Fx::from_raw(33471), guard: Fx::from_raw(653) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 54, spread: Fx::from_raw(196608) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W36m small/hunt/ranged replaces W08 large/browse/charge (season 55), cross with kind 2
    Mutant {
        place: 1, replaces: 41, season: 55, parent_row: Some(36), parent_mutant: None, how: "cross with kind 2", score: 50072,
        lives: false, count: 0, home: (10, -272), feed: (10, -266), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50051), girth: Fx::from_raw(8417) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50524), girth: Fx::from_raw(7297) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(6937), mass: Fx::from_raw(36968), pitch: Fx::from_raw(143), speed: Fx::from_raw(18479), reaction: Fx::from_raw(33099), aggression: Fx::from_raw(37878), tempo: Fx::from_raw(31393), guard: Fx::from_raw(5958) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::NONE },
            }
        ,
    },
    // W37m tiny/graze/ranged replaces W16 large/hunt/armour (season 56), mutation
    Mutant {
        place: 1, replaces: 49, season: 56, parent_row: None, parent_mutant: Some(2), how: "mutation", score: 50401,
        lives: true, count: 1152, home: (-122, -260), feed: (-122, -260), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(24573), girth: Fx::from_raw(34847) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(1053), mass: Fx::from_raw(28365), pitch: Fx::from_raw(16278), speed: Fx::from_raw(52163), reaction: Fx::from_raw(26728), aggression: Fx::from_raw(17074), tempo: Fx::from_raw(45013), guard: Fx::from_raw(13015) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Dark, schools: Schools::NONE },
            }
        ,
    },
    // W38m small/hunt/ranged replaces W01 huge/graze/armour (season 57), mutation
    Mutant {
        place: 1, replaces: 34, season: 57, parent_row: Some(35), parent_mutant: None, how: "mutation", score: 51673,
        lives: false, count: 0, home: (28, -266), feed: (10, -266), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42380), girth: Fx::from_raw(6211) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7470), mass: Fx::from_raw(40752), pitch: Fx::from_raw(118), speed: Fx::from_raw(18996), reaction: Fx::from_raw(26662), aggression: Fx::from_raw(33331), tempo: Fx::from_raw(28150), guard: Fx::from_raw(6410) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(52166), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
];
