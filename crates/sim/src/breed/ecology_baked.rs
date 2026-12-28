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
    Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,
    Swarm, Tail, TailTip, Tip,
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
    // U00 tiny/scavenge/swarm | kept | settled 64 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U8 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 64, home: (-72, 88), feed: (-30, 198), radius: 14, died: 0, cause: "" },
    // U01 small/scavenge/flees | kept | settled 142 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U8 small/scavenge/swarm dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 142, home: (-60, 88), feed: (-30, 198), radius: 17, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 199 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U8 small/scavenge/swarm, U9 tiny/graze/charge) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 199, home: (-52, 76), feed: (-18, 204), radius: 20, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 787 | feeds: hunts where its prey feeds (U8 small/scavenge/swarm, U16 tiny/scavenge/ambush, U13 small/hunt/ranged) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 787, home: (-2, 76), feed: (-18, 204), radius: 30, died: 0, cause: "" },
    // U04 large/hunt/ambush | kept | settled 29 | feeds: hunts where its prey feeds (U15 medium/filter/charge, U3 medium/hunt/ambush, U29 large/graze/ambush) | dens: the near shallows, in the water
    Placed { lives: true, count: 29, home: (-6, 150), feed: (-6, 150), radius: 11, died: 0, cause: "" },
    // U05 small/filter/swarm | kept | settled 1597 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 1597, home: (0, 126), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 medium/scavenge/ranged | kept | settled 291 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U8 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: true, count: 291, home: (-30, 198), feed: (-30, 198), radius: 23, died: 0, cause: "" },
    // U07 large/scavenge/charge | kept | settled 310 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U8 small/scavenge/swarm dies | dens: the dry basin floor
    Placed { lives: true, count: 310, home: (-48, 204), feed: (-30, 198), radius: 23, died: 0, cause: "" },
    // U08 small/scavenge/swarm | kept | settled 25363 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 25363, home: (-66, 204), feed: (-30, 198), radius: 30, died: 0, cause: "" },
    // U09 tiny/graze/charge | kept | settled 2837 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 2837, home: (-48, 132), feed: (12, 90), radius: 30, died: 0, cause: "" },
    // U10 tiny/scavenge/armour | kept | settled 14033 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 14033, home: (-84, 174), feed: (-30, 198), radius: 30, died: 0, cause: "" },
    // U11 tiny/hunt/charge | kept | settled 1379 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U9 tiny/graze/charge, U10 tiny/scavenge/armour) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 1379, home: (18, 84), feed: (-18, 204), radius: 30, died: 0, cause: "" },
    // U12 tiny/scavenge/flees | kept | settled 107 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 107, home: (-72, 156), feed: (-30, 198), radius: 16, died: 0, cause: "" },
    // U13 small/hunt/ranged | kept | settled 830 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U8 small/scavenge/swarm, U10 tiny/scavenge/armour) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 830, home: (78, 168), feed: (-18, 204), radius: 30, died: 0, cause: "" },
    // U14 huge/hunt/charge | kept | settled 175 | feeds: hunts where its prey feeds (U26 huge/graze/ambush, U31 huge/browse/ranged, U29 large/graze/ambush) | dens: open ground up the crossing, 57 m off the nearest way (the den rule)
    Placed { lives: true, count: 175, home: (174, 342), feed: (-54, 143), radius: 19, died: 0, cause: "" },
    // U15 medium/filter/charge | kept | settled 110 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 110, home: (24, 108), feed: (42, 84), radius: 16, died: 0, cause: "" },
    // U16 tiny/scavenge/ambush | kept | settled 56274 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor, in cover
    Placed { lives: true, count: 56274, home: (-60, 144), feed: (-30, 198), radius: 30, died: 0, cause: "" },
    // U17 medium/hunt/ranged | kept | settled 206 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U8 small/scavenge/swarm, U10 tiny/scavenge/armour) | dens: the dry basin floor
    Placed { lives: true, count: 206, home: (84, 132), feed: (-18, 204), radius: 20, died: 0, cause: "" },
    // U18 medium/scavenge/ambush | kept | settled 1294 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor, in cover
    Placed { lives: true, count: 1294, home: (-90, 156), feed: (-30, 198), radius: 30, died: 0, cause: "" },
    // U19 small/hunt/swarm | kept | settled 329 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U8 small/scavenge/swarm, U15 medium/filter/charge) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 329, home: (54, 84), feed: (-18, 204), radius: 24, died: 0, cause: "" },
    // U20 medium/scavenge/charge | kept | settled 115 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the near shallows, in the water
    Placed { lives: true, count: 115, home: (-30, 174), feed: (-30, 174), radius: 16, died: 0, cause: "" },
    // U21 small/scavenge/ranged | kept | settled 2 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 2, home: (-96, 204), feed: (-30, 198), radius: 7, died: 0, cause: "" },
    // U22 medium/hunt/armour | kept | settled 85 | feeds: hunts where its prey feeds (U16 tiny/scavenge/ambush, U8 small/scavenge/swarm, U10 tiny/scavenge/armour) | dens: the near shallows, in the water
    Placed { lives: true, count: 85, home: (-12, 186), feed: (-12, 186), radius: 15, died: 0, cause: "" },
    // U23 large/graze/charge | kept | settled 14 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 14, home: (54, 126), feed: (54, 132), radius: 9, died: 0, cause: "" },
    // U24 large/browse/charge | kept | settled 16 | feeds: browses the spill drifted to the far shallows | dens: the builder's den, by its spiral of stones on the hill
    Placed { lives: true, count: 16, home: (-98, 349), feed: (-48, 132), radius: 10, died: 0, cause: "" },
    // U25 large/scavenge/flees | kept | settled 31 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 31, home: (-96, 186), feed: (-30, 198), radius: 11, died: 0, cause: "" },
    // U26 huge/graze/ambush | kept | settled 6 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 6, home: (-96, 138), feed: (-108, 174), radius: 8, died: 0, cause: "" },
    // U27 tiny/hunt/ranged | kept | settled 7 | feeds: hunts where its prey feeds (U12 tiny/scavenge/flees, U0 tiny/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 7, home: (72, 84), feed: (-18, 204), radius: 8, died: 0, cause: "" },
    // U28 huge/scavenge/charge | kept | settled 167 | feeds: scavenges the carcass and where U14 huge/hunt/charge dies and where U7 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 167, home: (-78, 138), feed: (-30, 198), radius: 18, died: 0, cause: "" },
    // U29 large/graze/ambush | kept | settled 8 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 8, home: (-90, 96), feed: (-52, 76), radius: 8, died: 0, cause: "" },
    // U30 medium/browse/ambush | kept | settled 59 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: true, count: 59, home: (-66, 126), feed: (-18, 204), radius: 13, died: 0, cause: "" },
    // U31 huge/browse/ranged | kept | settled 3 | feeds: browses the spill drifted to the far shallows | dens: open ground up the crossing, 72 m off the nearest way (the den rule)
    Placed { lives: true, count: 3, home: (-102, 270), feed: (60, 186), radius: 7, died: 0, cause: "" },
    // U32 huge/hunt/ranged | kept | settled 2 | feeds: hunts where its prey feeds (U3 medium/hunt/ambush, U29 large/graze/ambush, U24 large/browse/charge) | dens: open ground up the crossing, 72 m off the nearest way (the den rule)
    Placed { lives: true, count: 2, home: (-102, 222), feed: (-30, 198), radius: 7, died: 0, cause: "" },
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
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
                menace: Menace::NONE,
            }
        ,
    },
];
