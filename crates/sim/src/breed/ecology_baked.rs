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
    // U00 tiny/scavenge/swarm | kept | settled 19269 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 19269, home: (-72, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 88), feed: (-42, 132), radius: 6, died: 32, cause: "crowded off its food by U12 small/scavenge/charge" },
    // U02 small/hunt/ambush | kept | settled 900 | feeds: hunts where its prey feeds (U36 small/scavenge/swarm, U0 tiny/scavenge/swarm, U38 small/scavenge/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 900, home: (-52, 76), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 97 | feeds: hunts where its prey feeds (U35 medium/hunt/ranged, U36 small/scavenge/swarm, U37 medium/browse/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 97, home: (-26, 76), feed: (-42, 132), radius: 15, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U13 large/filter/charge, U15 large/browse/charge, U35 medium/hunt/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-8, 115), feed: (-36, 132), radius: 6, died: 85, cause: "its size class is given too little to feed even a pair" },
    // U05 small/filter/swarm | kept | settled 781 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 781, home: (24, 114), feed: (42, 84), radius: 30, died: 0, cause: "" },
    // U06 medium/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 88), feed: (-42, 132), radius: 6, died: 44, cause: "eaten out by U19 huge/hunt/charge, U03 medium/hunt/ambush, U20 medium/hunt/ranged" },
    // U07 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-24, 88), feed: (-42, 132), radius: 6, died: 196, cause: "eaten out by U19 huge/hunt/charge" },
    // U08 huge/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-12, 88), feed: (-42, 132), radius: 6, died: 3, cause: "crowded off its food by U10 huge/scavenge/armour" },
    // U09 medium/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (0, 88), feed: (-42, 132), radius: 6, died: 38, cause: "eaten out by U19 huge/hunt/charge, U03 medium/hunt/ambush, U04 large/hunt/ambush" },
    // U10 huge/scavenge/armour | kept | settled 41 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U36 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: true, count: 41, home: (-42, 132), feed: (-42, 132), radius: 12, died: 0, cause: "" },
    // U11 tiny/filter/charge | kept | settled 2520 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 2520, home: (0, 128), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U12 small/scavenge/charge | kept | settled 234 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: true, count: 234, home: (-54, 143), feed: (-42, 132), radius: 21, died: 0, cause: "" },
    // U13 large/filter/charge | kept | settled 35 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 35, home: (6, 114), feed: (-26, 76), radius: 11, died: 0, cause: "" },
    // U14 large/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-66, 132), feed: (-42, 132), radius: 6, died: 374, cause: "eaten out by U19 huge/hunt/charge" },
    // U15 large/browse/charge | kept | settled 9 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 9, home: (-108, 174), feed: (-108, 174), radius: 9, died: 0, cause: "" },
    // U16 tiny/scavenge/ranged | kept | settled 173 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: the dry basin floor
    Placed { lives: true, count: 173, home: (-72, 150), feed: (-42, 132), radius: 19, died: 0, cause: "" },
    // U17 small/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-66, 99), feed: (70, 76), radius: 6, died: 40, cause: "crowded off its food by U12 small/scavenge/charge" },
    // U18 medium/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-54, 99), feed: (-42, 132), radius: 6, died: 57, cause: "eaten out by U19 huge/hunt/charge, U03 medium/hunt/ambush, U20 medium/hunt/ranged" },
    // U19 huge/hunt/charge | kept | settled 75 | feeds: hunts where its prey feeds (U32 medium/graze/armour, U15 large/browse/charge, U13 large/filter/charge) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 75, home: (-42, 99), feed: (-42, 132), radius: 14, died: 0, cause: "" },
    // U20 medium/hunt/ranged | kept | settled 25 | feeds: hunts where its prey feeds (U35 medium/hunt/ranged, U36 small/scavenge/swarm, U2 small/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 25, home: (-30, 99), feed: (-42, 132), radius: 11, died: 0, cause: "" },
    // U21 tiny/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-18, 99), feed: (-42, 132), radius: 6, died: 485, cause: "eaten out by U02 small/hunt/ambush, U35m medium/hunt/ranged, U03 medium/hunt/ambush" },
    // U22 medium/scavenge/swarm | kept | settled 3000 | feeds: scavenges the carcass and where U19 huge/hunt/charge dies and where U10 huge/scavenge/armour dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 3000, home: (6, 99), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U23 large/graze/charge | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (84, 198), feed: (84, 198), radius: 6, died: 16, cause: "crowded off its food by U11 tiny/filter/charge" },
    // U24 medium/browse/ranged | kept | settled 9 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 9, home: (-90, 96), feed: (-90, 96), radius: 9, died: 0, cause: "" },
    // U25 medium/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (18, 84), feed: (-26, 76), radius: 6, died: 344, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U26 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U32 medium/graze/armour, U15 large/browse/charge) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (42, 108), feed: (-42, 132), radius: 6, died: 44, cause: "eaten out by U19 huge/hunt/charge" },
    // U27 tiny/hunt/ranged | kept | settled 995 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U16 tiny/scavenge/ranged, U30 tiny/browse/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 995, home: (-72, 110), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U28 large/graze/ambush | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 110), feed: (96, 132), radius: 6, died: 16, cause: "crowded off its food by U11 tiny/filter/charge" },
    // U29 medium/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U35 medium/hunt/ranged, U36 small/scavenge/swarm, U37 medium/browse/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 110), feed: (-42, 132), radius: 6, died: 51, cause: "eaten out by U19 huge/hunt/charge, U03 medium/hunt/ambush, U04 large/hunt/ambush" },
    // U30 tiny/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-36, 110), feed: (-42, 132), radius: 6, died: 42, cause: "crowded off its food by U12 small/scavenge/charge" },
    // U31 large/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U35 medium/hunt/ranged, U13 large/filter/charge, U37 medium/browse/ambush) | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (36, 84), feed: (-42, 132), radius: 6, died: 37, cause: "eaten out by U19 huge/hunt/charge, U04 large/hunt/ambush, U26 large/hunt/ranged" },
    // W00 large/graze/flees | kept | settled 31 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 62 m from the trees
    Placed { lives: true, count: 31, home: (-146, -386), feed: (-146, -386), radius: 11, died: 0, cause: "" },
    // W01 huge/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: false, count: 0, home: (-170, -302), feed: (-170, -302), radius: 6, died: 28, cause: "eaten out by W29 huge/hunt/flees" },
    // W02 small/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W13 small/graze/ranged, W3 small/scavenge/swarm) | dens: soft open ground, 41 m from any root
    Placed { lives: false, count: 0, home: (88, -272), feed: (34, -278), radius: 6, died: 278, cause: "its size class is given too little to feed even a pair" },
    // W03 small/scavenge/swarm | kept | settled 4994 | feeds: picks over the litter under the crowns, and scavenges where W3 small/scavenge/swarm dies and where W19 huge/graze/ambush dies | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 4994, home: (-92, -284), feed: (-44, -308), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W11 large/browse/ranged, W0 large/graze/flees, W9 medium/graze/ranged) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-50, -326), feed: (-50, -326), radius: 6, died: 27, cause: "its size class is given too little to feed even a pair" },
    // W05 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 142, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W06 large/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (94, -254), feed: (-2, -260), radius: 6, died: 82, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W07 large/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 205, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W08 medium/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 44 m from any root
    Placed { lives: false, count: 0, home: (-110, -278), feed: (-74, -296), radius: 6, died: 200, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W09 medium/graze/ranged | kept | settled 27 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 27, home: (148, -380), feed: (148, -380), radius: 11, died: 0, cause: "" },
    // W10 medium/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (106, -272), feed: (70, -296), radius: 6, died: 106, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W11 large/browse/ranged | kept | settled 8 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: true, count: 8, home: (-98, -266), feed: (-68, -260), radius: 8, died: 0, cause: "" },
    // W12 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 105 m from any root
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 61, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W13 small/graze/ranged | kept | settled 1622 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 60 m from the trees
    Placed { lives: true, count: 1622, home: (112, -254), feed: (112, -254), radius: 30, died: 0, cause: "" },
    // W14 large/hunt/charge | died out | settled 0 | feeds: hunts where its prey feeds (W11 large/browse/ranged, W0 large/graze/flees, W9 medium/graze/ranged) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-68, -326), feed: (-50, -326), radius: 6, died: 26, cause: "eaten out by W29 huge/hunt/flees, W28 huge/hunt/ambush, W22 huge/hunt/armour" },
    // W15 large/browse/charge | kept | settled 14 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: true, count: 14, home: (-68, -362), feed: (-68, -362), radius: 9, died: 0, cause: "" },
    // W16 medium/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (112, -374), feed: (16, -410), radius: 6, died: 64, cause: "eaten out by W26 medium/hunt/flees, W32m medium/hunt/charge, W27 medium/hunt/ranged" },
    // W17 small/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: false, count: 0, home: (28, -248), feed: (28, -248), radius: 6, died: 28, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W18 medium/graze/ambush | kept | settled 58 | feeds: grazes the open grass, away from the crowns | dens: 15 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 58, home: (-116, -308), feed: (-122, -260), radius: 13, died: 0, cause: "" },
    // W19 huge/graze/ambush | kept | settled 6 | feeds: grazes the open grass, away from the crowns | dens: 11 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 6, home: (124, -314), feed: (166, -290), radius: 8, died: 0, cause: "" },
    // W20 small/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: false, count: 0, home: (130, -368), feed: (58, -332), radius: 6, died: 26, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W21 small/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 173, cause: "crowded off its food by W19 huge/graze/ambush" },
    // W22 huge/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W11 large/browse/ranged, W0 large/graze/flees, W9 medium/graze/ranged) | dens: 21 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-56, -308), feed: (-50, -326), radius: 6, died: 27, cause: "its size class is given too little to feed even a pair" },
    // W23 medium/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (130, -392), feed: (76, -404), radius: 6, died: 154, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W24 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W0 large/graze/flees, W9 medium/graze/ranged, W37 medium/browse/ambush) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-32, -374), feed: (-50, -326), radius: 6, died: 29, cause: "eaten out by W29 huge/hunt/flees" },
    // W25 medium/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: soft open ground, 40 m from any root
    Placed { lives: false, count: 0, home: (154, -326), feed: (124, -320), radius: 6, died: 436, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W26 medium/hunt/flees | kept | settled 125 | feeds: hunts where its prey feeds (W13 small/graze/ranged, W3 small/scavenge/swarm, W20 small/browse/charge) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 125, home: (-2, -242), feed: (-2, -284), radius: 17, died: 0, cause: "" },
    // W27 medium/hunt/ranged | kept | settled 9 | feeds: hunts where its prey feeds (W13 small/graze/ranged, W32 medium/hunt/charge, W38 small/browse/charge) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 9, home: (-2, -260), feed: (64, -284), radius: 9, died: 0, cause: "" },
    // W28 huge/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W11 large/browse/ranged, W0 large/graze/flees, W9 medium/graze/ranged) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-80, -338), feed: (-50, -326), radius: 6, died: 27, cause: "eaten out by W29 huge/hunt/flees" },
    // W29 huge/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W11 large/browse/ranged, W0 large/graze/flees, W9 medium/graze/ranged) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-86, -320), feed: (-74, -320), radius: 6, died: 30, cause: "its size class is given too little to feed even a pair" },
    // W30 tiny/hunt/charge | died out | settled 0 | feeds: nothing here is its food: it keeps where it fell | dens: 14 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-32, -242), feed: (-20, -236), radius: 6, died: 27, cause: "nothing here is food to it" },
    // W31 medium/browse/swarm | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: false, count: 0, home: (-104, -248), feed: (-44, -308), radius: 6, died: 69, cause: "crowded off its food by W03 small/scavenge/swarm" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U32m medium/graze/armour replaces U08 huge/scavenge/charge (season 50), cross with kind 3
    Mutant {
        place: 0, replaces: 8, season: 50, parent_row: Some(13), parent_mutant: None, how: "cross with kind 3", score: 52156,
        lives: true, count: 44, home: (30, 99), feed: (12, 102), radius: 12,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30853), girth: Fx::from_raw(16843) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(29102), mass: Fx::from_raw(35975), pitch: Fx::from_raw(1441), speed: Fx::from_raw(24084), reaction: Fx::from_raw(30099), aggression: Fx::from_raw(17298), tempo: Fx::from_raw(41757), guard: Fx::from_raw(1069) },
                form: Form { trunk: 4, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: true, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U33m large/scavenge/ranged replaces U23 large/graze/charge (season 51), cross with kind 22
    Mutant {
        place: 0, replaces: 23, season: 51, parent_row: Some(7), parent_mutant: None, how: "cross with kind 22", score: 59845,
        lives: true, count: 108, home: (-84, 138), feed: (-42, 132), radius: 16,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34399), girth: Fx::from_raw(27473) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(31464), girth: Fx::from_raw(30246) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27111), girth: Fx::from_raw(25740) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27105), girth: Fx::from_raw(27950) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(33364), mass: Fx::from_raw(33832), pitch: Fx::from_raw(0), speed: Fx::from_raw(41151), reaction: Fx::from_raw(34767), aggression: Fx::from_raw(39180), tempo: Fx::from_raw(45203), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U34m small/hunt/ranged replaces U28 large/graze/ambush (season 52), cross with kind 2
    Mutant {
        place: 0, replaces: 28, season: 52, parent_row: Some(5), parent_mutant: None, how: "cross with kind 2", score: 57043,
        lives: false, count: 0, home: (-108, 192), feed: (-48, 144), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44434), girth: Fx::from_raw(11981) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(38941), girth: Fx::from_raw(9193) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(9582), mass: Fx::from_raw(35767), pitch: Fx::from_raw(712), speed: Fx::from_raw(19388), reaction: Fx::from_raw(27811), aggression: Fx::from_raw(34581), tempo: Fx::from_raw(30335), guard: Fx::from_raw(16126) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U35m medium/hunt/ranged replaces U01 small/scavenge/flees (season 53), mutation, at a new size
    Mutant {
        place: 0, replaces: 1, season: 53, parent_row: None, parent_mutant: Some(2), how: "mutation, at a new size", score: 53417,
        lives: true, count: 483, home: (-84, 162), feed: (-42, 132), radius: 27,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(46399), girth: Fx::from_raw(12952) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Strike, build: Build::Spindle, tip: Tip::Sucker, length: Fx::from_raw(41503), girth: Fx::from_raw(8485) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(16757), mass: Fx::from_raw(36652), pitch: Fx::from_raw(510), speed: Fx::from_raw(18596), reaction: Fx::from_raw(27089), aggression: Fx::from_raw(42232), tempo: Fx::from_raw(30205), guard: Fx::from_raw(11625) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U36m small/scavenge/swarm replaces U31 large/hunt/flees (season 54), cross with kind 34
    Mutant {
        place: 0, replaces: 31, season: 54, parent_row: Some(12), parent_mutant: None, how: "cross with kind 34", score: 54861,
        lives: true, count: 4763, home: (-84, 120), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(26840), girth: Fx::from_raw(28336) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(32426), girth: Fx::from_raw(21784) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(10123), mass: Fx::from_raw(33342), pitch: Fx::from_raw(160), speed: Fx::from_raw(39975), reaction: Fx::from_raw(29602), aggression: Fx::from_raw(31722), tempo: Fx::from_raw(46671), guard: Fx::from_raw(15394) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: true, swarm: Swarm { count: 20, spread: Fx::from_raw(196608) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U37m medium/browse/ambush replaces U09 medium/scavenge/ranged (season 55), cross with kind 25
    Mutant {
        place: 0, replaces: 9, season: 55, parent_row: Some(24), parent_mutant: None, how: "cross with kind 25", score: 55078,
        lives: true, count: 19, home: (-90, 180), feed: (-48, 144), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(22488), girth: Fx::from_raw(36006) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(23115), girth: Fx::from_raw(27658) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Blade, length: Fx::from_raw(23438), girth: Fx::from_raw(33431) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(28225), mass: Fx::from_raw(34241), pitch: Fx::from_raw(21844), speed: Fx::from_raw(38319), reaction: Fx::from_raw(30671), aggression: Fx::from_raw(16395), tempo: Fx::from_raw(45019), guard: Fx::from_raw(20265) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Down },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(458752), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U38m small/scavenge/ranged replaces U17 small/browse/flees (season 56), cross with kind 16
    Mutant {
        place: 0, replaces: 17, season: 56, parent_row: Some(12), parent_mutant: None, how: "cross with kind 16", score: 52231,
        lives: true, count: 1146, home: (-96, 150), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(24786), girth: Fx::from_raw(30580) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(13022), girth: Fx::from_raw(33395) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25101), girth: Fx::from_raw(30006) }),
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7579), mass: Fx::from_raw(32745), pitch: Fx::from_raw(1050), speed: Fx::from_raw(30925), reaction: Fx::from_raw(32169), aggression: Fx::from_raw(15836), tempo: Fx::from_raw(45229), guard: Fx::from_raw(1219) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U39m medium/graze/ranged replaces U30 tiny/browse/flees (season 57), cross with kind 16
    Mutant {
        place: 0, replaces: 30, season: 57, parent_row: Some(13), parent_mutant: None, how: "cross with kind 16", score: 49216,
        lives: true, count: 12, home: (54, 144), feed: (54, 144), radius: 9,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Talon, length: Fx::from_raw(25511), girth: Fx::from_raw(36687) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(26396), mass: Fx::from_raw(31858), pitch: Fx::from_raw(0), speed: Fx::from_raw(32902), reaction: Fx::from_raw(34503), aggression: Fx::from_raw(18884), tempo: Fx::from_raw(45028), guard: Fx::from_raw(6355) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::Stone },
            }
        ,
    },
    // W32m medium/hunt/charge replaces W14 large/hunt/charge (season 50), cross with kind 13
    Mutant {
        place: 1, replaces: 46, season: 50, parent_row: Some(38), parent_mutant: None, how: "cross with kind 13", score: 57841,
        lives: true, count: 73, home: (22, -278), feed: (22, -278), radius: 14,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(44058), girth: Fx::from_raw(10570) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Shell, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17367), mass: Fx::from_raw(41344), pitch: Fx::from_raw(429), speed: Fx::from_raw(19752), reaction: Fx::from_raw(25744), aggression: Fx::from_raw(13823), tempo: Fx::from_raw(35763), guard: Fx::from_raw(24995) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(917504), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W33m medium/scavenge/flees replaces W20 small/browse/charge (season 51), cross with kind 16
    Mutant {
        place: 1, replaces: 52, season: 51, parent_row: Some(57), parent_mutant: None, how: "cross with kind 16", score: 50248,
        lives: true, count: 220, home: (-116, -260), feed: (-20, -284), radius: 20,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26269), girth: Fx::from_raw(33254) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28947), girth: Fx::from_raw(28626) }),
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22280), girth: Fx::from_raw(38821) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(24020), mass: Fx::from_raw(40366), pitch: Fx::from_raw(10015), speed: Fx::from_raw(39316), reaction: Fx::from_raw(26326), aggression: Fx::from_raw(32709), tempo: Fx::from_raw(32144), guard: Fx::from_raw(20677) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Poor, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W34m large/browse/ambush replaces W04 large/hunt/ambush (season 52), mutation
    Mutant {
        place: 1, replaces: 36, season: 52, parent_row: Some(47), parent_mutant: None, how: "mutation", score: 51314,
        lives: false, count: 0, home: (-104, -380), feed: (-38, -410), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: true, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Stub, tip: Tip::Feather, length: Fx::from_raw(53763), girth: Fx::from_raw(26660) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32352), girth: Fx::from_raw(26109) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(27135), girth: Fx::from_raw(26143) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30914), girth: Fx::from_raw(27837) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(36080), mass: Fx::from_raw(28304), pitch: Fx::from_raw(1557), speed: Fx::from_raw(31758), reaction: Fx::from_raw(33649), aggression: Fx::from_raw(32394), tempo: Fx::from_raw(53347), guard: Fx::from_raw(1957) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 2, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W35m medium/browse/ambush replaces W22 huge/hunt/armour (season 53), cross with kind 33
    Mutant {
        place: 1, replaces: 54, season: 53, parent_row: Some(50), parent_mutant: None, how: "cross with kind 33", score: 52335,
        lives: false, count: 0, home: (100, -428), feed: (100, -428), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(53006), girth: Fx::from_raw(19894) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45403), girth: Fx::from_raw(11373) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sail },
                sliders: Sliders { size: Fx::from_raw(24613), mass: Fx::from_raw(38846), pitch: Fx::from_raw(8635), speed: Fx::from_raw(30290), reaction: Fx::from_raw(27252), aggression: Fx::from_raw(22416), tempo: Fx::from_raw(30117), guard: Fx::from_raw(12590) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W36m medium/scavenge/ranged replaces W28 huge/hunt/ambush (season 54), cross with kind 27
    Mutant {
        place: 1, replaces: 60, season: 54, parent_row: None, parent_mutant: Some(1), how: "cross with kind 27", score: 53639,
        lives: true, count: 102, home: (-116, -236), feed: (-20, -284), radius: 16,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27987), girth: Fx::from_raw(33865) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(33508), girth: Fx::from_raw(27594) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18169), girth: Fx::from_raw(31908) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(23969), mass: Fx::from_raw(40319), pitch: Fx::from_raw(8242), speed: Fx::from_raw(34801), reaction: Fx::from_raw(29507), aggression: Fx::from_raw(30608), tempo: Fx::from_raw(27791), guard: Fx::from_raw(19605) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W37m medium/browse/ambush replaces W30 tiny/hunt/charge (season 55), cross with kind 35
    Mutant {
        place: 1, replaces: 62, season: 55, parent_row: Some(53), parent_mutant: None, how: "cross with kind 35", score: 54364,
        lives: true, count: 225, home: (-128, -326), feed: (-123, -326), radius: 21,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(33208), girth: Fx::from_raw(19604) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28408), girth: Fx::from_raw(28933) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35447), girth: Fx::from_raw(26477) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20990), mass: Fx::from_raw(32100), pitch: Fx::from_raw(21325), speed: Fx::from_raw(32658), reaction: Fx::from_raw(27467), aggression: Fx::from_raw(27249), tempo: Fx::from_raw(40533), guard: Fx::from_raw(13333) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W38m small/browse/charge replaces W01 huge/graze/armour (season 56), cross with kind 3
    Mutant {
        place: 1, replaces: 33, season: 56, parent_row: Some(47), parent_mutant: None, how: "cross with kind 3", score: 50953,
        lives: true, count: 27, home: (-98, -416), feed: (-98, -416), radius: 11,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62401), girth: Fx::from_raw(20264) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36005), girth: Fx::from_raw(20588) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Sting, hide: Hide::Skin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(11167), mass: Fx::from_raw(30145), pitch: Fx::from_raw(2016), speed: Fx::from_raw(32477), reaction: Fx::from_raw(33464), aggression: Fx::from_raw(21748), tempo: Fx::from_raw(52222), guard: Fx::from_raw(5809) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W39m medium/browse/charge replaces W17 small/browse/ranged (season 57), cross with kind 36
    Mutant {
        place: 1, replaces: 49, season: 57, parent_row: None, parent_mutant: Some(5), how: "cross with kind 36", score: 52067,
        lives: false, count: 0, home: (94, -236), feed: (64, -254), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Drooping },
                limbs: [
                    Some(LimbPair { role: Role::Strike, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(27598), girth: Fx::from_raw(35295) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29614), girth: Fx::from_raw(27729) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(19368), girth: Fx::from_raw(32831) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23649), mass: Fx::from_raw(37917), pitch: Fx::from_raw(21844), speed: Fx::from_raw(23428), reaction: Fx::from_raw(26915), aggression: Fx::from_raw(34426), tempo: Fx::from_raw(22418), guard: Fx::from_raw(16427) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Up },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
];
