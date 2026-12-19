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
    // U00 tiny/scavenge/swarm | kept | settled 19788 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 19788, home: (-72, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 7313 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 7313, home: (-60, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 270 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U5 small/filter/swarm) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 270, home: (-52, 76), feed: (-42, 132), radius: 22, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 16 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U31 medium/browse/ranged, U15 medium/filter/charge) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 16, home: (-2, 76), feed: (-42, 132), radius: 10, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U31 medium/browse/ranged, U36 medium/filter/armour) | dens: the near shallows, in the water, in cover
    Placed { lives: false, count: 0, home: (42, 150), feed: (6, 108), radius: 6, died: 85, cause: "eaten out by U26 huge/hunt/ambush, U14 huge/hunt/charge, U34m large/hunt/ranged" },
    // U05 small/filter/swarm | kept | settled 2684 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 2684, home: (6, 132), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 medium/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-66, 132), feed: (-42, 132), radius: 6, died: 30, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U07 huge/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-72, 150), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U11 huge/scavenge/ranged" },
    // U08 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 138), feed: (-42, 132), radius: 6, died: 5, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U09 large/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 162), feed: (-42, 132), radius: 6, died: 5, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U10 medium/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 180), feed: (-42, 132), radius: 6, died: 20, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U11 huge/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 120), feed: (-42, 132), radius: 6, died: 187, cause: "eaten out by U26 huge/hunt/ambush" },
    // U12 medium/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-102, 168), feed: (-42, 132), radius: 6, died: 18, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U13 small/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 150), feed: (-42, 132), radius: 6, died: 649, cause: "eaten out by U30 medium/hunt/ranged, U40m small/hunt/swarm, U02 small/hunt/ambush" },
    // U14 huge/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U26 huge/hunt/ambush, U34 large/hunt/ranged, U15 medium/filter/charge) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (42, 96), feed: (12, 102), radius: 6, died: 97, cause: "eaten out by U26 huge/hunt/ambush" },
    // U15 medium/filter/charge | kept | settled 180 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 180, home: (36, 132), feed: (42, 84), radius: 19, died: 0, cause: "" },
    // U16 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U31 medium/browse/ranged, U3 medium/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (12, 102), radius: 6, died: 34, cause: "eaten out by U14 huge/hunt/charge, U26 huge/hunt/ambush, U27 huge/hunt/armour" },
    // U17 small/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U5 small/filter/swarm) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-54, 132), feed: (-42, 132), radius: 6, died: 203, cause: "eaten out by U30 medium/hunt/ranged, U40m small/hunt/swarm, U19 small/hunt/swarm" },
    // U18 large/scavenge/charge | kept | settled 34 | feeds: scavenges the carcass and where U26 huge/hunt/ambush dies and where U1 small/scavenge/flees dies | dens: the dry basin floor
    Placed { lives: true, count: 34, home: (-42, 132), feed: (-42, 132), radius: 11, died: 0, cause: "" },
    // U19 small/hunt/swarm | kept | settled 189 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U31 medium/browse/ranged, U15 medium/filter/charge) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 189, home: (42, 84), feed: (-42, 132), radius: 19, died: 0, cause: "" },
    // U20 huge/filter/flees | kept | settled 11 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 11, home: (-48, 162), feed: (-48, 162), radius: 9, died: 0, cause: "" },
    // U21 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U31 medium/browse/ranged, U3 medium/hunt/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (12, 90), feed: (12, 102), radius: 6, died: 39, cause: "eaten out by U14 huge/hunt/charge, U26 huge/hunt/ambush, U27 huge/hunt/armour" },
    // U22 tiny/hunt/flees | kept | settled 85 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U29 tiny/hunt/armour, U37 tiny/scavenge/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 85, home: (6, 99), feed: (-48, 144), radius: 15, died: 0, cause: "" },
    // U23 small/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (54, 132), feed: (36, 120), radius: 6, died: 42, cause: "eaten out by U19 small/hunt/swarm, U30 medium/hunt/ranged, U02 small/hunt/ambush" },
    // U24 medium/scavenge/charge | kept | settled 1494 | feeds: scavenges the carcass and where U18 large/scavenge/charge dies and where U26 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 1494, home: (-54, 143), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U25 tiny/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-108, 186), feed: (-108, 174), radius: 6, died: 42, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U26 huge/hunt/ambush | kept | settled 15 | feeds: hunts where its prey feeds (U34 large/hunt/ranged, U15 medium/filter/charge, U36 medium/filter/armour) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 15, home: (24, 84), feed: (12, 102), radius: 9, died: 0, cause: "" },
    // U27 huge/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U34 large/hunt/ranged, U36 medium/filter/armour) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-72, 110), feed: (12, 102), radius: 6, died: 47, cause: "its size class is given too little to feed even a pair" },
    // U28 small/scavenge/swarm | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 large/scavenge/charge dies and where U26 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 102), feed: (-42, 132), radius: 6, died: 202, cause: "eaten out by U30 medium/hunt/ranged, U40m small/hunt/swarm, U19 small/hunt/swarm" },
    // U29 tiny/hunt/armour | kept | settled 311 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U37 tiny/scavenge/flees) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 311, home: (42, 108), feed: (-42, 132), radius: 23, died: 0, cause: "" },
    // U30 medium/hunt/ranged | kept | settled 673 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U0 tiny/scavenge/swarm, U2 small/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 673, home: (-36, 110), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U31 medium/browse/ranged | kept | settled 362 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 362, home: (-108, 204), feed: (-48, 144), radius: 25, died: 0, cause: "" },
    // U32 medium/graze/flees | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (24, 108), feed: (-26, 76), radius: 6, died: 24, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // W00 large/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 45, cause: "crowded off its food by W29 tiny/browse/charge" },
    // W01 huge/graze/armour | kept | settled 5 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 5, home: (-170, -302), feed: (-170, -302), radius: 8, died: 0, cause: "" },
    // W02 small/hunt/ranged | kept | settled 88 | feeds: hunts where its prey feeds (W33 tiny/browse/charge, W26 tiny/graze/charge, W25 tiny/hunt/ambush) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 88, home: (-2, -260), feed: (-20, -284), radius: 15, died: 0, cause: "" },
    // W03 small/scavenge/swarm | kept | settled 6836 | feeds: picks over the litter under the crowns, and scavenges where W21 huge/hunt/charge dies and where W3 small/scavenge/swarm dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 6836, home: (-104, -380), feed: (-86, -332), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W10 medium/graze/ambush, W20 medium/hunt/armour) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-116, -350), feed: (-104, -344), radius: 6, died: 34, cause: "eaten out by W21 huge/hunt/charge, W16 large/hunt/armour, W14 large/hunt/flees" },
    // W05 large/graze/charge | kept | settled 19 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 19, home: (112, -410), feed: (148, -380), radius: 10, died: 0, cause: "" },
    // W06 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 26, cause: "eaten out by W21 huge/hunt/charge, W14 large/hunt/flees, W04 large/hunt/ambush" },
    // W07 large/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (-92, -284), feed: (-74, -296), radius: 6, died: 30, cause: "crowded off its food by W29 tiny/browse/charge" },
    // W08 large/browse/charge | kept | settled 15 | feeds: browses the litter under the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: true, count: 15, home: (-122, -392), feed: (-68, -362), radius: 9, died: 0, cause: "" },
    // W09 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 485, cause: "eaten out by W20 medium/hunt/armour, W38m medium/hunt/armour, W17 large/hunt/charge" },
    // W10 medium/graze/ambush | kept | settled 89 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 62 m from the trees
    Placed { lives: true, count: 89, home: (-146, -386), feed: (-146, -386), radius: 15, died: 0, cause: "" },
    // W11 small/graze/ranged | kept | settled 1056 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 62 m from the trees
    Placed { lives: true, count: 1056, home: (-122, -260), feed: (-122, -260), radius: 30, died: 0, cause: "" },
    // W12 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 88 m from the trees
    Placed { lives: false, count: 0, home: (-158, -248), feed: (-170, -236), radius: 6, died: 97, cause: "eaten out by W20 medium/hunt/armour, W21 huge/hunt/charge, W17 large/hunt/charge" },
    // W13 tiny/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W33 tiny/browse/charge, W28 tiny/hunt/ranged) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-128, -338), feed: (-123, -326), radius: 6, died: 26, cause: "its prey died out (W28 tiny/hunt/ranged)" },
    // W14 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W20 medium/hunt/armour, W38 medium/hunt/armour) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-86, -332), feed: (-104, -344), radius: 6, died: 35, cause: "eaten out by W21 huge/hunt/charge" },
    // W15 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W20 medium/hunt/armour, W38 medium/hunt/armour, W17 large/hunt/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-50, -326), feed: (-74, -338), radius: 6, died: 36, cause: "eaten out by W21 huge/hunt/charge, W16 large/hunt/armour" },
    // W16 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W8 large/browse/charge, W17 large/hunt/charge, W10 medium/graze/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-128, -320), feed: (-104, -344), radius: 6, died: 310, cause: "eaten out by W21 huge/hunt/charge" },
    // W17 large/hunt/charge | kept | settled 50 | feeds: hunts where its prey feeds (W10 medium/graze/ambush, W20 medium/hunt/armour, W30 medium/browse/ambush) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 50, home: (-122, -374), feed: (-110, -344), radius: 13, died: 0, cause: "" },
    // W18 medium/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (112, -374), feed: (16, -410), radius: 6, died: 53, cause: "eaten out by W17 large/hunt/charge, W21 huge/hunt/charge, W16 large/hunt/armour" },
    // W19 small/graze/charge | kept | settled 4 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: true, count: 4, home: (154, -440), feed: (154, -440), radius: 8, died: 0, cause: "" },
    // W20 medium/hunt/armour | kept | settled 95 | feeds: hunts where its prey feeds (W10 medium/graze/ambush, W11 small/graze/ranged, W3 small/scavenge/swarm) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: true, count: 95, home: (-116, -308), feed: (-110, -314), radius: 15, died: 0, cause: "" },
    // W21 huge/hunt/charge | kept | settled 45 | feeds: hunts where its prey feeds (W8 large/browse/charge, W20 medium/hunt/armour, W17 large/hunt/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: true, count: 45, home: (-98, -350), feed: (-104, -344), radius: 12, died: 0, cause: "" },
    // W22 medium/hunt/ambush | kept | settled 45 | feeds: hunts where its prey feeds (W11 small/graze/ranged, W3 small/scavenge/swarm, W37 medium/hunt/charge) | dens: 22 m from the trunks, among them, in cover
    Placed { lives: true, count: 45, home: (-98, -302), feed: (-104, -302), radius: 12, died: 0, cause: "" },
    // W23 huge/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 22, cause: "crowded off its food by W29 tiny/browse/charge" },
    // W24 tiny/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W33 tiny/browse/charge, W13 tiny/hunt/charge, W28 tiny/hunt/ranged) | dens: 31 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-146, -332), feed: (-123, -326), radius: 6, died: 27, cause: "its prey died out (W13 tiny/hunt/charge, W28 tiny/hunt/ranged)" },
    // W25 tiny/hunt/ambush | kept | settled 194 | feeds: hunts where its prey feeds (W26 tiny/graze/charge, W13 tiny/hunt/charge, W24 tiny/hunt/flees) | dens: 12 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 194, home: (64, -254), feed: (82, -260), radius: 19, died: 0, cause: "" },
    // W26 tiny/graze/charge | kept | settled 1253 | feeds: grazes the open grass, away from the crowns | dens: 12 m off a giant's trunk, in the trees
    Placed { lives: true, count: 1253, home: (112, -302), feed: (112, -254), radius: 30, died: 0, cause: "" },
    // W27 large/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-104, -428), feed: (-86, -380), radius: 6, died: 334, cause: "crowded off its food by W30 medium/browse/ambush" },
    // W28 tiny/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W33 tiny/browse/charge) | dens: soft open ground, 86 m from any root
    Placed { lives: false, count: 0, home: (-170, -260), feed: (-123, -326), radius: 6, died: 26, cause: "nothing here is food to it" },
    // W29 tiny/browse/charge | kept | settled 12 | feeds: browses the litter under the crowns | dens: soft open ground, 105 m from any root
    Placed { lives: true, count: 12, home: (-170, -236), feed: (-68, -260), radius: 9, died: 0, cause: "" },
    // W30 medium/browse/ambush | kept | settled 70 | feeds: browses the litter under the crowns | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 70, home: (-128, -440), feed: (-98, -416), radius: 14, died: 0, cause: "" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m tiny/hunt/armour replaces U07 huge/scavenge/charge (season 50), mutation
    Mutant {
        place: 0, replaces: 7, season: 50, parent_row: Some(22), parent_mutant: None, how: "mutation", score: 52158,
        lives: true, count: 201, home: (60, 156), feed: (-48, 144), radius: 20,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(21838), girth: Fx::from_raw(36341) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(5713), mass: Fx::from_raw(42485), pitch: Fx::from_raw(1610), speed: Fx::from_raw(18502), reaction: Fx::from_raw(27728), aggression: Fx::from_raw(41571), tempo: Fx::from_raw(19807), guard: Fx::from_raw(0) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(458752), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Stone, schools: Schools::new(super::School::Stone, super::School::None, 2, 0) },
            }
        ,
    },
    // U34m large/hunt/ranged replaces U08 large/scavenge/ranged (season 51), cross with kind 14
    Mutant {
        place: 0, replaces: 8, season: 51, parent_row: Some(17), parent_mutant: None, how: "cross with kind 14", score: 52608,
        lives: true, count: 6, home: (72, 144), feed: (-42, 132), radius: 8,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15696), girth: Fx::from_raw(37170) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30757), girth: Fx::from_raw(23440) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(34780), mass: Fx::from_raw(39505), pitch: Fx::from_raw(159), speed: Fx::from_raw(19400), reaction: Fx::from_raw(26469), aggression: Fx::from_raw(21792), tempo: Fx::from_raw(26667), guard: Fx::from_raw(5378) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U35m small/hunt/swarm replaces U09 large/scavenge/armour (season 52), cross with kind 19
    Mutant {
        place: 0, replaces: 9, season: 52, parent_row: Some(28), parent_mutant: None, how: "cross with kind 19", score: 53099,
        lives: true, count: 143, home: (60, 114), feed: (-42, 132), radius: 17,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30148), girth: Fx::from_raw(29701) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(26136), girth: Fx::from_raw(24224) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(30535), girth: Fx::from_raw(26843) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9436), mass: Fx::from_raw(32884), pitch: Fx::from_raw(19991), speed: Fx::from_raw(29126), reaction: Fx::from_raw(36359), aggression: Fx::from_raw(38482), tempo: Fx::from_raw(37545), guard: Fx::from_raw(10320) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 125, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(22872), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U36m medium/filter/armour replaces U12 medium/scavenge/armour (season 53), cross with kind 5
    Mutant {
        place: 0, replaces: 12, season: 53, parent_row: None, parent_mutant: Some(1), how: "cross with kind 5", score: 54180,
        lives: true, count: 6, home: (-12, 126), feed: (-26, 76), radius: 8,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16202), girth: Fx::from_raw(36463) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42633), girth: Fx::from_raw(11422) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47327), girth: Fx::from_raw(4907) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(26426), mass: Fx::from_raw(37569), pitch: Fx::from_raw(588), speed: Fx::from_raw(20200), reaction: Fx::from_raw(28787), aggression: Fx::from_raw(18318), tempo: Fx::from_raw(23193), guard: Fx::from_raw(6414) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U37m tiny/scavenge/flees replaces U10 medium/scavenge/flees (season 54), mutation, at a new size
    Mutant {
        place: 0, replaces: 10, season: 54, parent_row: Some(1), parent_mutant: None, how: "mutation, at a new size", score: 57679,
        lives: true, count: 118, home: (60, 88), feed: (-42, 132), radius: 16,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Pad, length: Fx::from_raw(47214), girth: Fx::from_raw(8392) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46041), girth: Fx::from_raw(6721) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(115), mass: Fx::from_raw(37644), pitch: Fx::from_raw(4648), speed: Fx::from_raw(19453), reaction: Fx::from_raw(29642), aggression: Fx::from_raw(33651), tempo: Fx::from_raw(44904), guard: Fx::from_raw(7334) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U38m small/scavenge/flees replaces U32 medium/graze/flees (season 55), cross with kind 1
    Mutant {
        place: 0, replaces: 32, season: 55, parent_row: Some(30), parent_mutant: None, how: "cross with kind 1", score: 52994,
        lives: true, count: 9, home: (78, 186), feed: (-42, 132), radius: 9,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(50471), girth: Fx::from_raw(6346) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(6846), mass: Fx::from_raw(35464), pitch: Fx::from_raw(405), speed: Fx::from_raw(22643), reaction: Fx::from_raw(28559), aggression: Fx::from_raw(37134), tempo: Fx::from_raw(34002), guard: Fx::from_raw(19718) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(786432), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U39m tiny/hunt/ranged replaces U06 medium/scavenge/ranged (season 56), cross with kind 15
    Mutant {
        place: 0, replaces: 6, season: 56, parent_row: None, parent_mutant: Some(4), how: "cross with kind 15", score: 53196,
        lives: true, count: 61, home: (-66, 168), feed: (-42, 138), radius: 13,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34628), girth: Fx::from_raw(24882) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35296), girth: Fx::from_raw(18758) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(37187), girth: Fx::from_raw(24021) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(4544), mass: Fx::from_raw(34548), pitch: Fx::from_raw(0), speed: Fx::from_raw(34738), reaction: Fx::from_raw(26032), aggression: Fx::from_raw(28920), tempo: Fx::from_raw(35364), guard: Fx::from_raw(6358) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U40m small/hunt/swarm replaces U16 large/hunt/flees (season 57), cross with kind 14
    Mutant {
        place: 0, replaces: 16, season: 57, parent_row: Some(19), parent_mutant: None, how: "cross with kind 14", score: 55714,
        lives: true, count: 547, home: (78, 162), feed: (-42, 132), radius: 29,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19776), girth: Fx::from_raw(33002) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31864), girth: Fx::from_raw(25038) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32313), girth: Fx::from_raw(27760) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19271), girth: Fx::from_raw(35115) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(7967), mass: Fx::from_raw(34770), pitch: Fx::from_raw(5033), speed: Fx::from_raw(20994), reaction: Fx::from_raw(26771), aggression: Fx::from_raw(21402), tempo: Fx::from_raw(30509), guard: Fx::from_raw(22402) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 94, spread: Fx::from_raw(524288) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W31m large/scavenge/flees replaces W23 huge/graze/ranged (season 50), cross with kind 21
    Mutant {
        place: 1, replaces: 56, season: 50, parent_row: Some(36), parent_mutant: None, how: "cross with kind 21", score: 52191,
        lives: true, count: 210, home: (-62, -278), feed: (-80, -332), radius: 20,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35434), girth: Fx::from_raw(19005) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44177), girth: Fx::from_raw(14612) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(16431), girth: Fx::from_raw(34587) }),
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::Feelers, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30375), mass: Fx::from_raw(39292), pitch: Fx::from_raw(21844), speed: Fx::from_raw(18411), reaction: Fx::from_raw(29143), aggression: Fx::from_raw(36256), tempo: Fx::from_raw(28291), guard: Fx::from_raw(20636) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W32m medium/scavenge/swarm replaces W06 large/graze/ranged (season 51), cross with kind 3
    Mutant {
        place: 1, replaces: 39, season: 51, parent_row: Some(54), parent_mutant: None, how: "cross with kind 3", score: 49941,
        lives: true, count: 828, home: (-68, -326), feed: (-80, -332), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(28417), girth: Fx::from_raw(26835) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(27213), girth: Fx::from_raw(29235) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(22047), mass: Fx::from_raw(39003), pitch: Fx::from_raw(0), speed: Fx::from_raw(19587), reaction: Fx::from_raw(29357), aggression: Fx::from_raw(36766), tempo: Fx::from_raw(19631), guard: Fx::from_raw(20789) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::None, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 54, spread: Fx::from_raw(196608) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 2, 0) },
            }
        ,
    },
    // W33m tiny/browse/charge replaces W13 tiny/hunt/charge (season 52), mutation, at a new size
    Mutant {
        place: 1, replaces: 46, season: 52, parent_row: Some(42), parent_mutant: None, how: "mutation, at a new size", score: 51654,
        lives: true, count: 4554, home: (-146, -356), feed: (-123, -326), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40245), girth: Fx::from_raw(16374) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(51486), girth: Fx::from_raw(9278) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(49457), girth: Fx::from_raw(6472) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50653), girth: Fx::from_raw(5169) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(0), mass: Fx::from_raw(40777), pitch: Fx::from_raw(3975), speed: Fx::from_raw(19400), reaction: Fx::from_raw(25017), aggression: Fx::from_raw(15589), tempo: Fx::from_raw(37266), guard: Fx::from_raw(21282) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(26666), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W34m tiny/hunt/charge replaces W28 tiny/hunt/ranged (season 53), mutation
    Mutant {
        place: 1, replaces: 61, season: 53, parent_row: Some(59), parent_mutant: None, how: "mutation", score: 51187,
        lives: true, count: 85, home: (-50, -296), feed: (-62, -302), radius: 15,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(63792), girth: Fx::from_raw(11108) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25575), girth: Fx::from_raw(31966) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(4347), mass: Fx::from_raw(26127), pitch: Fx::from_raw(7074), speed: Fx::from_raw(45662), reaction: Fx::from_raw(44256), aggression: Fx::from_raw(35393), tempo: Fx::from_raw(46268), guard: Fx::from_raw(15846) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 3, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(20076), spit: false, magic: Magic::Air, schools: Schools::new(super::School::Air, super::School::None, 0, 0) },
            }
        ,
    },
    // W35m large/graze/ambush replaces W24 tiny/hunt/flees (season 54), mutation
    Mutant {
        place: 1, replaces: 57, season: 54, parent_row: Some(60), parent_mutant: None, how: "mutation", score: 53139,
        lives: true, count: 8, home: (130, -320), feed: (166, -290), radius: 8,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(64400), girth: Fx::from_raw(17624) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25676), girth: Fx::from_raw(33086) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30268), mass: Fx::from_raw(26434), pitch: Fx::from_raw(25993), speed: Fx::from_raw(45856), reaction: Fx::from_raw(26847), aggression: Fx::from_raw(17167), tempo: Fx::from_raw(43953), guard: Fx::from_raw(15360) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 0, 0) },
            }
        ,
    },
    // W36m large/graze/ambush replaces W07 large/graze/armour (season 55), mutation
    Mutant {
        place: 1, replaces: 40, season: 55, parent_row: None, parent_mutant: Some(4), how: "mutation", score: 55275,
        lives: false, count: 0, home: (124, -338), feed: (166, -236), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Talon, length: Fx::from_raw(63854), girth: Fx::from_raw(14957) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(26614), girth: Fx::from_raw(26700) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25863), girth: Fx::from_raw(34876) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30860), mass: Fx::from_raw(28787), pitch: Fx::from_raw(29109), speed: Fx::from_raw(39305), reaction: Fx::from_raw(26705), aggression: Fx::from_raw(16829), tempo: Fx::from_raw(46150), guard: Fx::from_raw(11304) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Flee, den: Fx::from_raw(720896), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::new(super::School::Shape, super::School::None, 0, 0) },
            }
        ,
    },
    // W37m medium/hunt/charge replaces W04 large/hunt/ambush (season 56), mutation
    Mutant {
        place: 1, replaces: 37, season: 56, parent_row: Some(55), parent_mutant: None, how: "mutation", score: 53065,
        lives: true, count: 83, home: (-80, -254), feed: (-104, -302), radius: 15,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39471), girth: Fx::from_raw(12917) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15750), mass: Fx::from_raw(39491), pitch: Fx::from_raw(10610), speed: Fx::from_raw(17921), reaction: Fx::from_raw(26498), aggression: Fx::from_raw(22370), tempo: Fx::from_raw(24120), guard: Fx::from_raw(3767) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W38m medium/hunt/armour replaces W14 large/hunt/flees (season 57), cross with kind 12
    Mutant {
        place: 1, replaces: 47, season: 57, parent_row: Some(53), parent_mutant: None, how: "cross with kind 12", score: 55476,
        lives: true, count: 55, home: (-122, -290), feed: (-110, -314), radius: 13,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(12669), girth: Fx::from_raw(34680) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13962), girth: Fx::from_raw(35576) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13962), girth: Fx::from_raw(35446) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(24301), mass: Fx::from_raw(44476), pitch: Fx::from_raw(21844), speed: Fx::from_raw(16286), reaction: Fx::from_raw(31498), aggression: Fx::from_raw(18582), tempo: Fx::from_raw(28608), guard: Fx::from_raw(33833) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
];
