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
    // U00 tiny/scavenge/swarm | kept | settled 152060 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 152060, home: (-54, 132), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U01 small/scavenge/flees | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 88), feed: (-42, 132), radius: 6, died: 32, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U02 small/hunt/ambush | kept | settled 3573 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U38 small/scavenge/swarm, U15 tiny/filter/charge) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: true, count: 3573, home: (-52, 76), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U03 medium/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U24 small/scavenge/ambush, U0 tiny/scavenge/swarm, U2 small/hunt/ambush) | dens: the foot of the last terrace, under its wall, in cover
    Placed { lives: false, count: 0, home: (70, 76), feed: (-42, 132), radius: 6, died: 459, cause: "eaten out by U39m medium/hunt/charge, U20 huge/hunt/ambush, U18 huge/hunt/charge" },
    // U04 large/hunt/ambush | kept | settled 3 | feeds: hunts where its prey feeds (U29 medium/hunt/armour, U24 small/scavenge/ambush, U34 medium/graze/flees) | dens: the near shallows, in the water, in cover
    Placed { lives: true, count: 3, home: (-42, 144), feed: (-24, 138), radius: 7, died: 0, cause: "" },
    // U05 small/filter/swarm | kept | settled 1937 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 1937, home: (18, 108), feed: (42, 84), radius: 30, died: 0, cause: "" },
    // U06 large/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-84, 168), feed: (-42, 132), radius: 6, died: 11, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U07 huge/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 144), feed: (-42, 132), radius: 6, died: 45, cause: "eaten out by U18 huge/hunt/charge, U20 huge/hunt/ambush" },
    // U08 huge/scavenge/charge | kept | settled 272 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 272, home: (-66, 143), feed: (-42, 132), radius: 22, died: 0, cause: "" },
    // U09 medium/scavenge/flees | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (0, 88), feed: (-42, 132), radius: 6, died: 42, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U10 large/scavenge/armour | kept | settled 742 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: true, count: 742, home: (-72, 156), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U11 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 126), feed: (-42, 132), radius: 6, died: 7, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U12 small/scavenge/ranged | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-102, 156), feed: (-42, 132), radius: 6, died: 34, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U13 medium/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 102), feed: (-42, 132), radius: 6, died: 36, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U14 large/filter/charge | died out | settled 0 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-48, 168), feed: (-60, 132), radius: 6, died: 36, cause: "eaten out by U18 huge/hunt/charge, U30 huge/hunt/flees, U04 large/hunt/ambush" },
    // U15 tiny/filter/charge | kept | settled 2496 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 2496, home: (6, 126), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U16 large/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (U38 small/scavenge/swarm, U35 medium/hunt/ranged) | dens: the near shallows, in the water
    Placed { lives: false, count: 0, home: (-6, 156), feed: (-6, 156), radius: 6, died: 26, cause: "nothing here is food to it" },
    // U17 large/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-108, 174), feed: (-108, 174), radius: 6, died: 53, cause: "eaten out by U18 huge/hunt/charge, U20 huge/hunt/ambush, U04 large/hunt/ambush" },
    // U18 huge/hunt/charge | kept | settled 326 | feeds: hunts where its prey feeds (U20 huge/hunt/ambush, U25 large/filter/flees, U29 medium/hunt/armour) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 326, home: (24, 84), feed: (-42, 132), radius: 24, died: 0, cause: "" },
    // U19 medium/scavenge/ambush | died out | settled 0 | feeds: scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (-90, 186), feed: (-42, 132), radius: 6, died: 274, cause: "eaten out by U20 huge/hunt/ambush, U18 huge/hunt/charge, U37m medium/hunt/ambush" },
    // U20 huge/hunt/ambush | kept | settled 401 | feeds: hunts where its prey feeds (U29 medium/hunt/armour, U34 medium/graze/flees, U25 large/filter/flees) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 401, home: (42, 84), feed: (-42, 132), radius: 26, died: 0, cause: "" },
    // U21 medium/browse/charge | kept | settled 171 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 171, home: (-78, 132), feed: (-48, 144), radius: 19, died: 0, cause: "" },
    // U22 huge/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-108, 192), feed: (-90, 96), radius: 6, died: 63, cause: "eaten out by U18 huge/hunt/charge, U20 huge/hunt/ambush" },
    // U23 large/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (84, 84), feed: (70, 76), radius: 6, died: 173, cause: "eaten out by U18 huge/hunt/charge, U20 huge/hunt/ambush, U04 large/hunt/ambush" },
    // U24 small/scavenge/ambush | kept | settled 30544 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor, in cover
    Placed { lives: true, count: 30544, home: (-78, 114), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U25 large/filter/flees | kept | settled 9 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 9, home: (-12, 126), feed: (-26, 76), radius: 9, died: 0, cause: "" },
    // U26 medium/browse/ambush | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor, in cover
    Placed { lives: false, count: 0, home: (84, 198), feed: (84, 198), radius: 6, died: 36, cause: "eaten out by U18 huge/hunt/charge, U30 huge/hunt/flees, U20 huge/hunt/ambush" },
    // U27 small/scavenge/charge | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U18 huge/hunt/charge dies and where U20 huge/hunt/ambush dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-96, 204), feed: (-42, 132), radius: 6, died: 172, cause: "eaten out by U39m medium/hunt/charge, U02 small/hunt/ambush, U29 medium/hunt/armour" },
    // U28 medium/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (30, 99), feed: (-26, 76), radius: 6, died: 48, cause: "eaten out by U03 medium/hunt/ambush, U29 medium/hunt/armour, U18 huge/hunt/charge" },
    // U29 medium/hunt/armour | kept | settled 1829 | feeds: hunts where its prey feeds (U0 tiny/scavenge/swarm, U24 small/scavenge/ambush, U38 small/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 1829, home: (42, 108), feed: (-48, 144), radius: 30, died: 0, cause: "" },
    // U30 huge/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (U20 huge/hunt/ambush, U29 medium/hunt/armour, U25 large/filter/flees) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-60, 110), feed: (-42, 132), radius: 6, died: 45, cause: "eaten out by U18 huge/hunt/charge, U20 huge/hunt/ambush" },
    // U31 medium/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 110), feed: (96, 132), radius: 6, died: 34, cause: "eaten out by U18 huge/hunt/charge, U30 huge/hunt/flees, U20 huge/hunt/ambush" },
    // U32 small/browse/swarm | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (54, 144), feed: (-42, 132), radius: 6, died: 31, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // W00 large/graze/flees | kept | settled 21 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 60 m from any root
    Placed { lives: true, count: 21, home: (166, -290), feed: (166, -290), radius: 10, died: 0, cause: "" },
    // W01 huge/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 35, cause: "crowded off its food by W11 medium/browse/ranged" },
    // W02 small/hunt/ranged | kept | settled 28 | feeds: hunts where its prey feeds (W28 tiny/hunt/swarm, W25 tiny/hunt/ranged, W37 tiny/graze/swarm) | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 28, home: (-92, -284), feed: (-56, -320), radius: 11, died: 0, cause: "" },
    // W03 small/scavenge/swarm | kept | settled 6549 | feeds: picks over the litter under the crowns, and scavenges where W3 small/scavenge/swarm dies and where W21 large/hunt/charge dies | dens: 21 m from the trunks, among them
    Placed { lives: true, count: 6549, home: (-56, -308), feed: (-50, -326), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (W11 medium/browse/ranged, W17 large/browse/ambush, W36 medium/hunt/ranged) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-38, -368), feed: (-50, -326), radius: 6, died: 35, cause: "eaten out by W14 huge/hunt/charge, W23 huge/hunt/flees" },
    // W05 large/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 29, cause: "eaten out by W24 medium/hunt/swarm, W23 huge/hunt/flees, W21 large/hunt/charge" },
    // W06 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 47 m from the trees
    Placed { lives: false, count: 0, home: (-104, -272), feed: (-74, -296), radius: 6, died: 36, cause: "eaten out by W24 medium/hunt/swarm, W21 large/hunt/charge, W14 huge/hunt/charge" },
    // W07 medium/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 106, cause: "crowded off its food by W17 large/browse/ambush" },
    // W08 small/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 105 m from any root
    Placed { lives: false, count: 0, home: (-170, -236), feed: (-170, -236), radius: 6, died: 81, cause: "crowded off its food by W17 large/browse/ambush" },
    // W09 medium/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 35, cause: "eaten out by W24 medium/hunt/swarm, W21 large/hunt/charge, W14 huge/hunt/charge" },
    // W10 tiny/graze/charge | kept | settled 421 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 62 m from any root
    Placed { lives: true, count: 421, home: (-146, -386), feed: (-146, -386), radius: 26, died: 0, cause: "" },
    // W11 medium/browse/ranged | kept | settled 119 | feeds: browses the litter under the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: true, count: 119, home: (-152, -314), feed: (-123, -326), radius: 16, died: 0, cause: "" },
    // W12 small/graze/flees | kept | settled 691 | feeds: grazes the open grass, away from the crowns | dens: 14 m off a giant's trunk, in the trees
    Placed { lives: true, count: 691, home: (-74, -248), feed: (-122, -260), radius: 30, died: 0, cause: "" },
    // W13 small/browse/ranged | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 46 m from the trees
    Placed { lives: false, count: 0, home: (-122, -386), feed: (-68, -362), radius: 6, died: 37, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W14 huge/hunt/charge | kept | settled 20 | feeds: hunts where its prey feeds (W17 large/browse/ambush, W11 medium/browse/ranged, W0 large/graze/flees) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 20, home: (-104, -380), feed: (-38, -368), radius: 10, died: 0, cause: "" },
    // W15 small/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 45 m from the trees
    Placed { lives: false, count: 0, home: (-134, -374), feed: (-86, -380), radius: 6, died: 89, cause: "crowded off its food by W17 large/browse/ambush" },
    // W16 large/browse/charge | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 44 m from the trees
    Placed { lives: false, count: 0, home: (-104, -254), feed: (-68, -260), radius: 6, died: 39, cause: "eaten out by W24 medium/hunt/swarm, W14 huge/hunt/charge, W23 huge/hunt/flees" },
    // W17 large/browse/ambush | kept | settled 22 | feeds: browses the litter under the crowns | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 22, home: (-128, -404), feed: (-98, -416), radius: 10, died: 0, cause: "" },
    // W18 small/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 96 m from the trees
    Placed { lives: false, count: 0, home: (166, -236), feed: (166, -236), radius: 6, died: 57, cause: "eaten out by W28 tiny/hunt/swarm, W02 small/hunt/ranged, W33m small/hunt/swarm" },
    // W19 medium/graze/ambush | kept | settled 124 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 61 m from the trees
    Placed { lives: true, count: 124, home: (148, -380), feed: (148, -380), radius: 17, died: 0, cause: "" },
    // W20 medium/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W11 medium/browse/ranged, W19 medium/graze/ambush) | dens: 15 m off a giant's trunk, in the trees, in cover
    Placed { lives: false, count: 0, home: (-86, -332), feed: (-74, -326), radius: 6, died: 63, cause: "eaten out by W21 large/hunt/charge" },
    // W21 large/hunt/charge | kept | settled 117 | feeds: hunts where its prey feeds (W11 medium/browse/ranged, W17 large/browse/ambush, W19 medium/graze/ambush) | dens: 16 m off a giant's trunk, in the trees, in cover
    Placed { lives: true, count: 117, home: (-50, -326), feed: (-50, -326), radius: 16, died: 0, cause: "" },
    // W22 huge/graze/charge | kept | settled 6 | feeds: grazes the open grass, away from the crowns | dens: 16 m off a giant's trunk, in the trees
    Placed { lives: true, count: 6, home: (112, -416), feed: (154, -440), radius: 8, died: 0, cause: "" },
    // W23 huge/hunt/flees | died out | settled 0 | feeds: hunts where its prey feeds (W11 medium/browse/ranged, W17 large/browse/ambush, W0 large/graze/flees) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-56, -374), feed: (-44, -368), radius: 6, died: 40, cause: "eaten out by W14 huge/hunt/charge" },
    // W24 medium/hunt/swarm | died out | settled 0 | feeds: hunts where its prey feeds (W11 medium/browse/ranged, W19 medium/graze/ambush, W3 small/scavenge/swarm) | dens: 17 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-32, -278), feed: (-50, -326), radius: 6, died: 174, cause: "eaten out by W21 large/hunt/charge, W36m medium/hunt/ranged, W33m small/hunt/swarm" },
    // W25 tiny/hunt/ranged | kept | settled 148 | feeds: hunts where its prey feeds (W28 tiny/hunt/swarm, W37 tiny/graze/swarm, W10 tiny/graze/charge) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 148, home: (-2, -260), feed: (-56, -320), radius: 18, died: 0, cause: "" },
    // W26 medium/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W19 medium/graze/ambush, W11 medium/browse/ranged) | dens: 20 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-104, -302), feed: (-62, -332), radius: 6, died: 54, cause: "eaten out by W24 medium/hunt/swarm, W21 large/hunt/charge, W33m small/hunt/swarm" },
    // W27 tiny/hunt/flees | kept | settled 63 | feeds: hunts where its prey feeds (W28 tiny/hunt/swarm, W37 tiny/graze/swarm, W10 tiny/graze/charge) | dens: 19 m from the trunks, among them, in cover
    Placed { lives: true, count: 63, home: (-68, -326), feed: (-56, -320), radius: 13, died: 0, cause: "" },
    // W28 tiny/hunt/swarm | kept | settled 6039 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W37 tiny/graze/swarm, W10 tiny/graze/charge) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: true, count: 6039, home: (-92, -314), feed: (-92, -320), radius: 30, died: 0, cause: "" },
    // W29 medium/scavenge/armour | kept | settled 120 | feeds: scavenges where W3 small/scavenge/swarm dies and where W21 large/hunt/charge dies | dens: 33 m from the trunks, among them
    Placed { lives: true, count: 120, home: (-74, -308), feed: (-50, -326), radius: 16, died: 0, cause: "" },
    // W30 large/scavenge/armour | kept | settled 155 | feeds: scavenges where W3 small/scavenge/swarm dies and where W21 large/hunt/charge dies | dens: 23 m from the trunks, among them
    Placed { lives: true, count: 155, home: (-56, -290), feed: (-50, -326), radius: 18, died: 0, cause: "" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U33m medium/scavenge/armour replaces U11 large/scavenge/ranged (season 50), cross with kind 24
    Mutant {
        place: 0, replaces: 11, season: 50, parent_row: Some(21), parent_mutant: None, how: "cross with kind 24", score: 56850,
        lives: true, count: 14112, home: (72, 156), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(18306), girth: Fx::from_raw(12564) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17872), mass: Fx::from_raw(37850), pitch: Fx::from_raw(150), speed: Fx::from_raw(22705), reaction: Fx::from_raw(27147), aggression: Fx::from_raw(19119), tempo: Fx::from_raw(38986), guard: Fx::from_raw(10986) },
                form: Form { trunk: 3, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U34m medium/graze/flees replaces U06 large/scavenge/charge (season 51), cross with kind 5
    Mutant {
        place: 0, replaces: 6, season: 51, parent_row: Some(17), parent_mutant: None, how: "cross with kind 5", score: 51742,
        lives: true, count: 146, home: (54, 99), feed: (12, 102), radius: 18,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(29259), girth: Fx::from_raw(32683) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26892), girth: Fx::from_raw(37047) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(23104), mass: Fx::from_raw(41309), pitch: Fx::from_raw(12650), speed: Fx::from_raw(23127), reaction: Fx::from_raw(27488), aggression: Fx::from_raw(18347), tempo: Fx::from_raw(20710), guard: Fx::from_raw(15138) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(327680), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U35m medium/hunt/ranged replaces U16 large/hunt/ranged (season 52), cross with kind 23
    Mutant {
        place: 0, replaces: 16, season: 52, parent_row: Some(19), parent_mutant: None, how: "cross with kind 23", score: 53303,
        lives: false, count: 0, home: (-66, 174), feed: (-36, 138), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(40200), girth: Fx::from_raw(22066) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(13646), girth: Fx::from_raw(34474) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(28953), mass: Fx::from_raw(42953), pitch: Fx::from_raw(180), speed: Fx::from_raw(18462), reaction: Fx::from_raw(26862), aggression: Fx::from_raw(31354), tempo: Fx::from_raw(41246), guard: Fx::from_raw(29137) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(28449), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U36m large/browse/ranged replaces U32 small/browse/swarm (season 53), cross with kind 23
    Mutant {
        place: 0, replaces: 32, season: 53, parent_row: Some(20), parent_mutant: None, how: "cross with kind 23", score: 54298,
        lives: true, count: 15, home: (72, 138), feed: (54, 144), radius: 9,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34304), girth: Fx::from_raw(26052) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(18945), girth: Fx::from_raw(37171) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33960), mass: Fx::from_raw(40931), pitch: Fx::from_raw(142), speed: Fx::from_raw(18609), reaction: Fx::from_raw(30779), aggression: Fx::from_raw(18962), tempo: Fx::from_raw(25699), guard: Fx::from_raw(25612) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U37m medium/hunt/ambush replaces U01 small/scavenge/flees (season 54), cross with kind 19
    Mutant {
        place: 0, replaces: 1, season: 54, parent_row: Some(2), parent_mutant: None, how: "cross with kind 19", score: 52895,
        lives: false, count: 0, home: (78, 174), feed: (-42, 132), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(19206), girth: Fx::from_raw(34990) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Slick, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(23394), mass: Fx::from_raw(37326), pitch: Fx::from_raw(0), speed: Fx::from_raw(20239), reaction: Fx::from_raw(29481), aggression: Fx::from_raw(46538), tempo: Fx::from_raw(46381), guard: Fx::from_raw(11228) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: true },
                organ: Organ { glow: Fx::from_raw(28449), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U38m small/scavenge/swarm replaces U12 small/scavenge/ranged (season 55), cross with kind 24
    Mutant {
        place: 0, replaces: 12, season: 55, parent_row: Some(5), parent_mutant: None, how: "cross with kind 24", score: 53879,
        lives: true, count: 18771, home: (-30, 132), feed: (-36, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(41347), girth: Fx::from_raw(11951) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(21465), girth: Fx::from_raw(20146) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Fangs, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(7799), mass: Fx::from_raw(37064), pitch: Fx::from_raw(1544), speed: Fx::from_raw(28160), reaction: Fx::from_raw(25489), aggression: Fx::from_raw(19446), tempo: Fx::from_raw(34643), guard: Fx::from_raw(14628) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Both, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: true, smell: true }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 154, spread: Fx::from_raw(524288) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U39m medium/hunt/charge replaces U31 medium/browse/flees (season 56), cross with kind 29
    Mutant {
        place: 0, replaces: 31, season: 56, parent_row: Some(21), parent_mutant: None, how: "cross with kind 29", score: 53731,
        lives: true, count: 6049, home: (54, 120), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(55698), girth: Fx::from_raw(15724) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(42906), girth: Fx::from_raw(9197) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(18177), mass: Fx::from_raw(37821), pitch: Fx::from_raw(2709), speed: Fx::from_raw(28829), reaction: Fx::from_raw(25821), aggression: Fx::from_raw(32981), tempo: Fx::from_raw(38829), guard: Fx::from_raw(8273) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // U40m medium/hunt/charge replaces U13 medium/scavenge/charge (season 57), cross with kind 36
    Mutant {
        place: 0, replaces: 13, season: 57, parent_row: Some(3), parent_mutant: None, how: "cross with kind 36", score: 51401,
        lives: false, count: 0, home: (66, 108), feed: (-48, 144), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Sprung, tip: Tip::Claw, length: Fx::from_raw(26983), girth: Fx::from_raw(25051) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(23674), girth: Fx::from_raw(33512) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20721), mass: Fx::from_raw(37724), pitch: Fx::from_raw(607), speed: Fx::from_raw(34361), reaction: Fx::from_raw(38816), aggression: Fx::from_raw(30231), tempo: Fx::from_raw(44387), guard: Fx::from_raw(20857) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: true, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(23090), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W31m medium/graze/flees replaces W05 large/graze/charge (season 50), cross with kind 12
    Mutant {
        place: 1, replaces: 38, season: 50, parent_row: Some(41), parent_mutant: None, how: "cross with kind 12", score: 54480,
        lives: true, count: 16, home: (-170, -302), feed: (-170, -302), radius: 10,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(34169), girth: Fx::from_raw(26772) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(13342), mass: Fx::from_raw(32484), pitch: Fx::from_raw(448), speed: Fx::from_raw(43040), reaction: Fx::from_raw(28502), aggression: Fx::from_raw(16779), tempo: Fx::from_raw(40187), guard: Fx::from_raw(9854) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(753664), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W32m large/scavenge/charge replaces W01 huge/graze/armour (season 51), cross with kind 24
    Mutant {
        place: 1, replaces: 34, season: 51, parent_row: Some(63), parent_mutant: None, how: "cross with kind 24", score: 51324,
        lives: true, count: 28, home: (-74, -290), feed: (-50, -326), radius: 11,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(30602), girth: Fx::from_raw(12018) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(30135), mass: Fx::from_raw(38879), pitch: Fx::from_raw(6091), speed: Fx::from_raw(25022), reaction: Fx::from_raw(42795), aggression: Fx::from_raw(35280), tempo: Fx::from_raw(35496), guard: Fx::from_raw(19018) },
                form: Form { trunk: 5, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(589824), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W33m small/hunt/swarm replaces W04 large/hunt/ambush (season 52), cross with kind 3
    Mutant {
        place: 1, replaces: 37, season: 52, parent_row: Some(60), parent_mutant: None, how: "cross with kind 3", score: 54072,
        lives: false, count: 0, home: (-74, -368), feed: (-62, -332), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(35057), girth: Fx::from_raw(20804) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(20755), girth: Fx::from_raw(33732) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(9594), mass: Fx::from_raw(35539), pitch: Fx::from_raw(958), speed: Fx::from_raw(36676), reaction: Fx::from_raw(31587), aggression: Fx::from_raw(45558), tempo: Fx::from_raw(40872), guard: Fx::from_raw(1768) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 148, spread: Fx::from_raw(196608) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W34m small/hunt/flees replaces W09 medium/graze/ranged (season 53), cross with kind 0
    Mutant {
        place: 1, replaces: 42, season: 53, parent_row: None, parent_mutant: Some(2), how: "cross with kind 0", score: 56176,
        lives: true, count: 43, home: (-122, -284), feed: (-56, -320), radius: 12,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(39320), girth: Fx::from_raw(12403) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(53051), girth: Fx::from_raw(6933) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(43605), girth: Fx::from_raw(6522) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10375), mass: Fx::from_raw(36708), pitch: Fx::from_raw(0), speed: Fx::from_raw(30004), reaction: Fx::from_raw(27427), aggression: Fx::from_raw(35619), tempo: Fx::from_raw(39106), guard: Fx::from_raw(4206) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W35m medium/hunt/armour replaces W06 medium/graze/flees (season 54), cross with kind 26
    Mutant {
        place: 1, replaces: 39, season: 54, parent_row: None, parent_mutant: Some(3), how: "cross with kind 26", score: 53962,
        lives: true, count: 243, home: (-128, -338), feed: (-92, -320), radius: 21,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Claw, length: Fx::from_raw(27027), girth: Fx::from_raw(28127) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(50326), girth: Fx::from_raw(10460) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15060), girth: Fx::from_raw(28127) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(32667), girth: Fx::from_raw(24988) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Frill, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(14726), mass: Fx::from_raw(36443), pitch: Fx::from_raw(0), speed: Fx::from_raw(28547), reaction: Fx::from_raw(26663), aggression: Fx::from_raw(43879), tempo: Fx::from_raw(44718), guard: Fx::from_raw(37751) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W36m medium/hunt/ranged replaces W13 small/browse/ranged (season 55), cross with kind 25
    Mutant {
        place: 1, replaces: 46, season: 55, parent_row: Some(44), parent_mutant: None, how: "cross with kind 25", score: 50495,
        lives: true, count: 48, home: (-14, -284), feed: (-50, -326), radius: 12,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36034), girth: Fx::from_raw(21294) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Horns, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20896), mass: Fx::from_raw(43576), pitch: Fx::from_raw(4566), speed: Fx::from_raw(19184), reaction: Fx::from_raw(28247), aggression: Fx::from_raw(34364), tempo: Fx::from_raw(16860), guard: Fx::from_raw(16645) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: true },
                organ: Organ { glow: Fx::from_raw(22236), spit: true, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W37m tiny/graze/swarm replaces W16 large/browse/charge (season 56), mutation
    Mutant {
        place: 1, replaces: 49, season: 56, parent_row: Some(43), parent_mutant: None, how: "mutation", score: 57765,
        lives: true, count: 1805, home: (112, -254), feed: (112, -254), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(48017), girth: Fx::from_raw(6708) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Skin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(3406), mass: Fx::from_raw(40428), pitch: Fx::from_raw(60), speed: Fx::from_raw(18682), reaction: Fx::from_raw(24582), aggression: Fx::from_raw(16989), tempo: Fx::from_raw(30916), guard: Fx::from_raw(17166) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 51, spread: Fx::from_raw(393216) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
    // W38m medium/scavenge/charge replaces W23 huge/hunt/flees (season 57), cross with kind 31
    Mutant {
        place: 1, replaces: 56, season: 57, parent_row: Some(44), parent_mutant: None, how: "cross with kind 31", score: 52130,
        lives: true, count: 1069, home: (-98, -236), feed: (-50, -326), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(28112), girth: Fx::from_raw(31269) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Frill, tail_tip: TailTip::Club, hide: Hide::Fur, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(20989), mass: Fx::from_raw(38948), pitch: Fx::from_raw(1125), speed: Fx::from_raw(36396), reaction: Fx::from_raw(26742), aggression: Fx::from_raw(16784), tempo: Fx::from_raw(42179), guard: Fx::from_raw(28815) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 1, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None, schools: Schools::NONE },
            }
        ,
    },
];
