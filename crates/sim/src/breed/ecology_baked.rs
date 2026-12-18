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
    // U00 tiny/scavenge/swarm | died out | settled 0 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-72, 88), feed: (-42, 132), radius: 6, died: 460, cause: "eaten out by U15 tiny/hunt/ambush, U31m medium/hunt/ambush, U02 small/hunt/ambush" },
    // U01 small/scavenge/flees | kept | settled 3902 | feeds: picks over the spill drifted to the far shallows, and scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 3902, home: (-60, 88), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U02 small/hunt/ambush | kept | settled 156 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U35 tiny/scavenge/swarm, U5 small/filter/swarm) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 156, home: (-52, 76), feed: (-48, 144), radius: 18, died: 0, cause: "" },
    // U03 medium/hunt/ambush | kept | settled 95 | feeds: hunts where its prey feeds (U1 small/scavenge/flees, U36 medium/hunt/ranged, U31 medium/hunt/ambush) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 95, home: (-26, 76), feed: (-48, 144), radius: 15, died: 0, cause: "" },
    // U04 large/hunt/ambush | died out | settled 0 | feeds: hunts where its prey feeds (U14 large/filter/charge, U21 large/browse/ambush, U36 medium/hunt/ranged) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-8, 115), feed: (-12, 132), radius: 6, died: 282, cause: "eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U16 huge/hunt/ambush" },
    // U05 small/filter/swarm | kept | settled 629 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 629, home: (0, 128), feed: (0, 126), radius: 30, died: 0, cause: "" },
    // U06 large/scavenge/armour | died out | settled 0 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-48, 88), feed: (-42, 132), radius: 6, died: 11, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U07 huge/scavenge/charge | kept | settled 15 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U1 small/scavenge/flees dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 15, home: (-24, 88), feed: (-42, 132), radius: 9, died: 0, cause: "" },
    // U08 medium/scavenge/charge | died out | settled 0 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-12, 88), feed: (-42, 132), radius: 6, died: 110, cause: "eaten out by U31m medium/hunt/ambush, U03 medium/hunt/ambush, U36m medium/hunt/ranged" },
    // U09 large/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (0, 88), feed: (-42, 132), radius: 6, died: 11, cause: "crowded off its food by U01 small/scavenge/flees" },
    // U10 large/scavenge/charge | kept | settled 187 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U7 huge/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: true, count: 187, home: (-42, 132), feed: (-42, 132), radius: 19, died: 0, cause: "" },
    // U11 medium/scavenge/ranged | died out | settled 0 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-54, 143), feed: (-42, 132), radius: 6, died: 73, cause: "eaten out by U03 medium/hunt/ambush, U04 large/hunt/ambush, U33m medium/hunt/armour" },
    // U12 small/hunt/charge | kept | settled 38 | feeds: hunts where its prey feeds (U35 tiny/scavenge/swarm, U15 tiny/hunt/ambush, U30 small/hunt/armour) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 38, home: (42, 108), feed: (-48, 144), radius: 12, died: 0, cause: "" },
    // U13 huge/hunt/armour | kept | settled 8 | feeds: hunts where its prey feeds (U29 huge/hunt/ranged, U21 large/browse/ambush, U16 huge/hunt/ambush) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 8, home: (18, 84), feed: (12, 102), radius: 8, died: 0, cause: "" },
    // U14 large/filter/charge | kept | settled 34 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 34, home: (36, 126), feed: (42, 84), radius: 11, died: 0, cause: "" },
    // U15 tiny/hunt/ambush | kept | settled 486 | feeds: hunts where its prey feeds (U35 tiny/scavenge/swarm, U27 tiny/graze/ranged, U0 tiny/scavenge/swarm) | dens: the dry basin floor, in cover
    Placed { lives: true, count: 486, home: (36, 84), feed: (-48, 144), radius: 28, died: 0, cause: "" },
    // U16 huge/hunt/ambush | kept | settled 5 | feeds: hunts where its prey feeds (U29 huge/hunt/ranged, U21 large/browse/ambush, U14 large/filter/charge) | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 5, home: (-66, 99), feed: (-42, 132), radius: 8, died: 0, cause: "" },
    // U17 huge/filter/armour | kept | settled 3 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 3, home: (6, 114), feed: (-26, 76), radius: 7, died: 0, cause: "" },
    // U18 large/graze/flees | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-54, 99), feed: (-52, 76), radius: 6, died: 7, cause: "its size class is given too little to feed even a pair" },
    // U19 medium/filter/charge | kept | settled 363 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water
    Placed { lives: true, count: 363, home: (-48, 162), feed: (-48, 162), radius: 25, died: 0, cause: "" },
    // U20 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (U21 large/browse/ambush, U36 medium/hunt/ranged, U14 large/filter/charge) | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-42, 99), feed: (-42, 132), radius: 6, died: 51, cause: "eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U04 large/hunt/ambush" },
    // U21 large/browse/ambush | kept | settled 17 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 17, home: (-30, 99), feed: (54, 144), radius: 10, died: 0, cause: "" },
    // U22 medium/browse/flees | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: where the first slice put it, by the wreck
    Placed { lives: false, count: 0, home: (-18, 99), feed: (-108, 174), radius: 6, died: 106, cause: "eaten out by U03 medium/hunt/ambush, U29m huge/hunt/ranged, U04 large/hunt/ambush" },
    // U23 medium/scavenge/armour | kept | settled 1270 | feeds: scavenges the carcass and where U13 huge/hunt/armour dies and where U10 large/scavenge/charge dies | dens: where the first slice put it, by the wreck
    Placed { lives: true, count: 1270, home: (6, 99), feed: (-42, 132), radius: 30, died: 0, cause: "" },
    // U24 medium/filter/ambush | died out | settled 0 | feeds: filters the lake mat of the bowl | dens: the near shallows, in the water, in cover
    Placed { lives: false, count: 0, home: (60, 168), feed: (36, 174), radius: 6, died: 48, cause: "crowded off its food by U25 tiny/graze/swarm" },
    // U25 tiny/graze/swarm | kept | settled 4408 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: true, count: 4408, home: (24, 108), feed: (12, 102), radius: 30, died: 0, cause: "" },
    // U26 medium/browse/ranged | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (72, 84), feed: (70, 76), radius: 6, died: 242, cause: "eaten out by U03 medium/hunt/ambush, U29m huge/hunt/ranged, U16 huge/hunt/ambush" },
    // U27 tiny/graze/ranged | died out | settled 0 | feeds: grazes the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (84, 198), feed: (84, 198), radius: 6, died: 60, cause: "crowded off its food by U00 tiny/scavenge/swarm" },
    // U28 large/browse/charge | died out | settled 0 | feeds: browses the spill drifted to the far shallows | dens: the dry basin floor
    Placed { lives: false, count: 0, home: (-90, 102), feed: (-90, 102), radius: 6, died: 142, cause: "eaten out by U29m huge/hunt/ranged, U13 huge/hunt/armour, U04 large/hunt/ambush" },
    // W00 large/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: 15 m off a giant's trunk, in the trees
    Placed { lives: false, count: 0, home: (-128, -320), feed: (-170, -302), radius: 6, died: 14, cause: "crowded off its food by W22 huge/browse/charge" },
    // W01 huge/graze/armour | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 63 m from the trees
    Placed { lives: false, count: 0, home: (154, -440), feed: (154, -440), radius: 6, died: 2, cause: "crowded off its food by W22 huge/browse/charge" },
    // W02 small/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W24 tiny/hunt/swarm, W17 tiny/hunt/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-14, -284), feed: (-62, -314), radius: 6, died: 176, cause: "eaten out by W24 tiny/hunt/swarm, W35m tiny/hunt/swarm, W21 medium/hunt/ambush" },
    // W03 small/scavenge/swarm | kept | settled 10659 | feeds: picks over the litter under the crowns, and scavenges where W20 large/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: soft open ground, 41 m from any root
    Placed { lives: true, count: 10659, home: (-92, -284), feed: (-50, -326), radius: 30, died: 0, cause: "" },
    // W04 large/hunt/ambush | kept | settled 38 | feeds: hunts where its prey feeds (W23 large/browse/ambush, W33 medium/browse/ambush, W11 large/graze/charge) | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 38, home: (-104, -380), feed: (-38, -368), radius: 12, died: 0, cause: "" },
    // W05 large/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-2, -242), feed: (-2, -260), radius: 6, died: 14, cause: "crowded off its food by W22 huge/browse/charge" },
    // W06 medium/graze/flees | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 81 m from the trees
    Placed { lives: false, count: 0, home: (-170, -440), feed: (-170, -440), radius: 6, died: 49, cause: "eaten out by W04 large/hunt/ambush, W20 large/hunt/ranged" },
    // W07 medium/graze/charge | kept | settled 32 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 61 m from any root
    Placed { lives: true, count: 32, home: (148, -380), feed: (148, -380), radius: 11, died: 0, cause: "" },
    // W08 large/graze/ambush | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (-128, -284), feed: (-74, -296), radius: 6, died: 14, cause: "crowded off its food by W22 huge/browse/charge" },
    // W09 tiny/hunt/armour | kept | settled 10 | feeds: hunts where its prey feeds (W36 tiny/graze/armour, W35 tiny/hunt/swarm, W19 tiny/graze/ranged) | dens: 40 m from the trunks, among them, by the way in
    Placed { lives: true, count: 10, home: (-2, -260), feed: (16, -284), radius: 9, died: 0, cause: "" },
    // W10 small/graze/charge | kept | settled 523 | feeds: grazes the open grass, away from the crowns | dens: 14 m off a giant's trunk, in the trees
    Placed { lives: true, count: 523, home: (-74, -248), feed: (-122, -260), radius: 28, died: 0, cause: "" },
    // W11 large/graze/charge | kept | settled 10 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 60 m from the trees
    Placed { lives: true, count: 10, home: (166, -290), feed: (166, -290), radius: 9, died: 0, cause: "" },
    // W12 huge/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (88, -272), feed: (70, -296), radius: 6, died: 2, cause: "its size class is given too little to feed even a pair" },
    // W13 tiny/graze/ambush | kept | settled 222 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 62 m from any root
    Placed { lives: true, count: 222, home: (-146, -386), feed: (-146, -386), radius: 20, died: 0, cause: "" },
    // W14 small/hunt/ambush | kept | settled 108 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W24 tiny/hunt/swarm, W17 tiny/hunt/ambush) | dens: 27 m from the trunks, among them, in cover
    Placed { lives: true, count: 108, home: (-74, -320), feed: (-74, -320), radius: 16, died: 0, cause: "" },
    // W15 huge/graze/charge | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: 15 m off a giant's trunk, in the trees
    Placed { lives: false, count: 0, home: (-116, -308), feed: (-170, -236), radius: 6, died: 2, cause: "crowded off its food by W22 huge/browse/charge" },
    // W16 medium/hunt/ranged | died out | settled 0 | feeds: hunts where its prey feeds (W33 medium/browse/ambush, W21 medium/hunt/ambush, W32 medium/hunt/ambush) | dens: 26 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-104, -296), feed: (-92, -314), radius: 6, died: 39, cause: "eaten out by W04 large/hunt/ambush, W20 large/hunt/ranged, W27 large/hunt/armour" },
    // W17 tiny/hunt/ambush | kept | settled 853 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W36 tiny/graze/armour, W13 tiny/graze/ambush) | dens: 15 m from the trunks, among them, in cover
    Placed { lives: true, count: 853, home: (-86, -332), feed: (-80, -326), radius: 30, died: 0, cause: "" },
    // W18 tiny/graze/swarm | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: soft open ground, 41 m from any root
    Placed { lives: false, count: 0, home: (130, -440), feed: (46, -440), radius: 6, died: 398, cause: "crowded off its food by W22 huge/browse/charge" },
    // W19 tiny/graze/ranged | died out | settled 0 | feeds: grazes the open grass, away from the crowns | dens: the open clearing, 42 m from the trees
    Placed { lives: false, count: 0, home: (-122, -392), feed: (-86, -380), radius: 6, died: 89, cause: "crowded off its food by W22 huge/browse/charge" },
    // W20 large/hunt/ranged | kept | settled 33 | feeds: hunts where its prey feeds (W23 large/browse/ambush, W11 large/graze/charge, W33 medium/browse/ambush) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: true, count: 33, home: (-38, -368), feed: (-38, -368), radius: 11, died: 0, cause: "" },
    // W21 medium/hunt/ambush | kept | settled 72 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W17 tiny/hunt/ambush, W24 tiny/hunt/swarm) | dens: 23 m from the trunks, among them, in cover
    Placed { lives: true, count: 72, home: (-56, -314), feed: (-68, -320), radius: 14, died: 0, cause: "" },
    // W22 huge/browse/charge | kept | settled 10 | feeds: browses the litter under the crowns | dens: 9 m off a giant's trunk, in the trees
    Placed { lives: true, count: 10, home: (-68, -362), feed: (-68, -362), radius: 9, died: 0, cause: "" },
    // W23 large/browse/ambush | kept | settled 20 | feeds: browses the litter under the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: true, count: 20, home: (-128, -440), feed: (-98, -416), radius: 10, died: 0, cause: "" },
    // W24 tiny/hunt/swarm | kept | settled 2291 | feeds: hunts where its prey feeds (W3 small/scavenge/swarm, W10 small/graze/charge, W17 tiny/hunt/ambush) | dens: 23 m from the trunks, among them, in cover
    Placed { lives: true, count: 2291, home: (-86, -308), feed: (-80, -308), radius: 30, died: 0, cause: "" },
    // W25 large/scavenge/ranged | kept | settled 110 | feeds: scavenges where W20 large/hunt/ranged dies and where W3 small/scavenge/swarm dies | dens: the open clearing, 44 m from the trees
    Placed { lives: true, count: 110, home: (-110, -278), feed: (-50, -326), radius: 16, died: 0, cause: "" },
    // W26 small/browse/flees | died out | settled 0 | feeds: browses the litter under the crowns | dens: the open clearing, 41 m from the trees
    Placed { lives: false, count: 0, home: (-98, -236), feed: (-68, -260), radius: 6, died: 34, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W27 large/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W23 large/browse/ambush, W33 medium/browse/ambush, W11 large/graze/charge) | dens: 16 m from the trunks, among them, in cover
    Placed { lives: false, count: 0, home: (-56, -374), feed: (-38, -368), radius: 6, died: 45, cause: "eaten out by W20 large/hunt/ranged, W04 large/hunt/ambush" },
    // W28 small/scavenge/ambush | died out | settled 0 | feeds: picks over the litter under the crowns, and scavenges where W25 large/scavenge/ranged dies and where W20 large/hunt/ranged dies | dens: the open clearing, 40 m from the trees
    Placed { lives: false, count: 0, home: (-122, -374), feed: (-50, -326), radius: 6, died: 160, cause: "crowded off its food by W03 small/scavenge/swarm" },
    // W29 medium/scavenge/ambush | kept | settled 1254 | feeds: scavenges where W25 large/scavenge/ranged dies and where W20 large/hunt/ranged dies | dens: soft open ground, 40 m from any root
    Placed { lives: true, count: 1254, home: (-98, -266), feed: (-50, -326), radius: 30, died: 0, cause: "" },
    // W30 medium/hunt/armour | died out | settled 0 | feeds: hunts where its prey feeds (W33 medium/browse/ambush, W21 medium/hunt/ambush, W32 medium/hunt/ambush) | dens: 39 m from the trunks, among them
    Placed { lives: false, count: 0, home: (-74, -296), feed: (-92, -320), radius: 6, died: 35, cause: "its size class is given too little to feed even a pair" },
];

#[rustfmt::skip]
pub const MUTANTS: &[Mutant] = &[
    // U29m huge/hunt/ranged replaces U18 large/graze/flees (season 50), cross with kind 13
    Mutant {
        place: 0, replaces: 18, season: 50, parent_row: Some(20), parent_mutant: None, how: "cross with kind 13", score: 52956,
        lives: true, count: 18, home: (-66, 132), feed: (-42, 132), radius: 10,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: true, abdomen: true, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(22227), girth: Fx::from_raw(24212) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Maw, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(39588), mass: Fx::from_raw(38364), pitch: Fx::from_raw(7091), speed: Fx::from_raw(18581), reaction: Fx::from_raw(37715), aggression: Fx::from_raw(28167), tempo: Fx::from_raw(41341), guard: Fx::from_raw(37492) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U30m small/hunt/armour replaces U06 large/scavenge/armour (season 51), cross with kind 15
    Mutant {
        place: 0, replaces: 6, season: 51, parent_row: Some(1), parent_mutant: None, how: "cross with kind 15", score: 54982,
        lives: true, count: 75, home: (-72, 150), feed: (-48, 144), radius: 14,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(34368), girth: Fx::from_raw(17504) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(6884), girth: Fx::from_raw(30938) }),
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(10817), mass: Fx::from_raw(41316), pitch: Fx::from_raw(0), speed: Fx::from_raw(22537), reaction: Fx::from_raw(31964), aggression: Fx::from_raw(17058), tempo: Fx::from_raw(31334), guard: Fx::from_raw(3109) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U31m medium/hunt/ambush replaces U09 large/scavenge/ranged (season 52), cross with kind 30
    Mutant {
        place: 0, replaces: 9, season: 52, parent_row: Some(16), parent_mutant: None, how: "cross with kind 30", score: 56658,
        lives: true, count: 385, home: (-84, 162), feed: (-48, 144), radius: 25,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(35300), girth: Fx::from_raw(18736) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(15409), mass: Fx::from_raw(42835), pitch: Fx::from_raw(37), speed: Fx::from_raw(21115), reaction: Fx::from_raw(29681), aggression: Fx::from_raw(21203), tempo: Fx::from_raw(24615), guard: Fx::from_raw(7749) },
                form: Form { trunk: 6, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U32m medium/browse/ranged replaces U24 medium/filter/ambush (season 53), cross with kind 14
    Mutant {
        place: 0, replaces: 24, season: 53, parent_row: Some(27), parent_mutant: None, how: "cross with kind 14", score: 51289,
        lives: true, count: 136, home: (-84, 138), feed: (-48, 144), radius: 17,
        genome:
            Genome {
                stance: Stance::Upright, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22117), girth: Fx::from_raw(33804) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20060), mass: Fx::from_raw(39334), pitch: Fx::from_raw(10455), speed: Fx::from_raw(48371), reaction: Fx::from_raw(35861), aggression: Fx::from_raw(21153), tempo: Fx::from_raw(41232), guard: Fx::from_raw(7499) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // U33m medium/hunt/armour replaces U20 large/hunt/armour (season 54), cross with kind 26
    Mutant {
        place: 0, replaces: 20, season: 54, parent_row: Some(1), parent_mutant: None, how: "cross with kind 26", score: 56617,
        lives: false, count: 0, home: (-102, 162), feed: (-48, 144), radius: 6,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Talon, length: Fx::from_raw(46573), girth: Fx::from_raw(13312) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(22925), girth: Fx::from_raw(26450) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Sting, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(25095), mass: Fx::from_raw(38938), pitch: Fx::from_raw(403), speed: Fx::from_raw(35433), reaction: Fx::from_raw(27367), aggression: Fx::from_raw(37424), tempo: Fx::from_raw(38188), guard: Fx::from_raw(48) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: false, vibration: false, smell: false }, ambush: false, fear: Fear::Flee, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U34m large/scavenge/charge replaces U27 tiny/graze/ranged (season 61), cross with kind 22
    Mutant {
        place: 0, replaces: 27, season: 61, parent_row: Some(10), parent_mutant: None, how: "cross with kind 22", score: 53166,
        lives: true, count: 3, home: (-78, 120), feed: (-42, 132), radius: 7,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    Some(LimbPair { role: Role::Wing, build: Build::Wing, tip: Tip::Feather, length: Fx::from_raw(62036), girth: Fx::from_raw(19102) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(48001), girth: Fx::from_raw(11998) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Feathers, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(30608), mass: Fx::from_raw(31678), pitch: Fx::from_raw(3939), speed: Fx::from_raw(28235), reaction: Fx::from_raw(28125), aggression: Fx::from_raw(27218), tempo: Fx::from_raw(37240), guard: Fx::from_raw(13188) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U35m tiny/scavenge/swarm replaces U11 medium/scavenge/ranged (season 74), cross with kind 8
    Mutant {
        place: 0, replaces: 11, season: 74, parent_row: Some(0), parent_mutant: None, how: "cross with kind 8", score: 54176,
        lives: true, count: 17133, home: (-96, 126), feed: (-42, 132), radius: 30,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Claw, length: Fx::from_raw(28441), girth: Fx::from_raw(33941) }),
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(32117), girth: Fx::from_raw(25668) }),
                ],
                minors: Minors { jaw: Jaw::Mandibles, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(2783), mass: Fx::from_raw(32908), pitch: Fx::from_raw(1787), speed: Fx::from_raw(32240), reaction: Fx::from_raw(30512), aggression: Fx::from_raw(26518), tempo: Fx::from_raw(27770), guard: Fx::from_raw(3764) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: true, motion: false, hearing: true, vibration: false, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: true, shy: false, swarm: Swarm { count: 64, spread: Fx::from_raw(131072) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // U36m medium/hunt/ranged replaces U22 medium/browse/flees (season 107), cross with kind 34
    Mutant {
        place: 0, replaces: 22, season: 107, parent_row: None, parent_mutant: Some(1), how: "cross with kind 34", score: 50026,
        lives: true, count: 172, home: (-90, 180), feed: (-48, 144), radius: 19,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Low,
                segments: Segments { thorax: true, abdomen: false, tail: Tail::Raised },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Hoof, length: Fx::from_raw(36542), girth: Fx::from_raw(17185) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Beak, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(20466), mass: Fx::from_raw(37067), pitch: Fx::from_raw(979), speed: Fx::from_raw(22407), reaction: Fx::from_raw(29227), aggression: Fx::from_raw(19471), tempo: Fx::from_raw(38898), guard: Fx::from_raw(5297) },
                form: Form { trunk: 0, burrow: Burrow::Never, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W31m medium/hunt/ranged replaces W01 huge/graze/armour (season 50), cross with kind 4
    Mutant {
        place: 1, replaces: 30, season: 50, parent_row: Some(53), parent_mutant: None, how: "cross with kind 4", score: 52339,
        lives: false, count: 0, home: (-62, -284), feed: (-80, -314), radius: 6,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(36422), girth: Fx::from_raw(21262) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(45377), girth: Fx::from_raw(9495) }),
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(23909), girth: Fx::from_raw(35017) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(22423), mass: Fx::from_raw(33355), pitch: Fx::from_raw(347), speed: Fx::from_raw(31902), reaction: Fx::from_raw(33881), aggression: Fx::from_raw(34668), tempo: Fx::from_raw(44180), guard: Fx::from_raw(4869) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: true }, ambush: true, fear: Fear::Flock, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W32m medium/hunt/ambush replaces W12 huge/graze/ranged (season 51), cross with kind 17
    Mutant {
        place: 1, replaces: 41, season: 51, parent_row: Some(52), parent_mutant: None, how: "cross with kind 17", score: 53022,
        lives: true, count: 60, home: (-32, -278), feed: (-68, -320), radius: 13,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(25037), girth: Fx::from_raw(27559) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::Crest, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(17730), mass: Fx::from_raw(41331), pitch: Fx::from_raw(187), speed: Fx::from_raw(27450), reaction: Fx::from_raw(24084), aggression: Fx::from_raw(25179), tempo: Fx::from_raw(41751), guard: Fx::from_raw(1554) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W33m medium/browse/ambush replaces W15 huge/graze/charge (season 52), cross with kind 13
    Mutant {
        place: 1, replaces: 44, season: 52, parent_row: Some(52), parent_mutant: None, how: "cross with kind 13", score: 57292,
        lives: true, count: 106, home: (-152, -314), feed: (-123, -326), radius: 16,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Raised,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15530), girth: Fx::from_raw(33647) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Sprung, tip: Tip::Pad, length: Fx::from_raw(27391), girth: Fx::from_raw(32980) }),
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::Feelers, tail_tip: TailTip::Plain, hide: Hide::Chitin, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(22458), mass: Fx::from_raw(38784), pitch: Fx::from_raw(359), speed: Fx::from_raw(35059), reaction: Fx::from_raw(22293), aggression: Fx::from_raw(17080), tempo: Fx::from_raw(45216), guard: Fx::from_raw(3029) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: false, smell: true }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W34m large/hunt/ambush replaces W00 large/graze/flees (season 53), mutation
    Mutant {
        place: 1, replaces: 29, season: 53, parent_row: Some(33), parent_mutant: None, how: "mutation", score: 50583,
        lives: true, count: 9, home: (-140, -368), feed: (-38, -368), radius: 9,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(29250), girth: Fx::from_raw(18855) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Fur, back: Back::Plain },
                sliders: Sliders { size: Fx::from_raw(33786), mass: Fx::from_raw(34761), pitch: Fx::from_raw(0), speed: Fx::from_raw(34980), reaction: Fx::from_raw(30356), aggression: Fx::from_raw(48766), tempo: Fx::from_raw(45994), guard: Fx::from_raw(0) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: false, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: true, vibration: false, smell: false }, ambush: true, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W35m tiny/hunt/swarm replaces W05 large/graze/ranged (season 54), mutation
    Mutant {
        place: 1, replaces: 34, season: 54, parent_row: Some(38), parent_mutant: None, how: "mutation", score: 53365,
        lives: true, count: 736, home: (-80, -350), feed: (-80, -326), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::None },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(16211), girth: Fx::from_raw(39444) }),
                    None,
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(598), mass: Fx::from_raw(47138), pitch: Fx::from_raw(306), speed: Fx::from_raw(21378), reaction: Fx::from_raw(26716), aggression: Fx::from_raw(37444), tempo: Fx::from_raw(19480), guard: Fx::from_raw(5659) },
                form: Form { trunk: 2, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: true, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 8, spread: Fx::from_raw(393216) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W36m tiny/graze/armour replaces W08 large/graze/ambush (season 55), cross with kind 9
    Mutant {
        place: 1, replaces: 37, season: 55, parent_row: Some(47), parent_mutant: None, how: "cross with kind 9", score: 55437,
        lives: true, count: 3044, home: (112, -254), feed: (112, -254), radius: 30,
        genome:
            Genome {
                stance: Stance::Lowslung, head: HeadKind::Merged,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(15691), girth: Fx::from_raw(35100) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Stub, tip: Tip::Pad, length: Fx::from_raw(17904), girth: Fx::from_raw(40181) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Grinder, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(811), mass: Fx::from_raw(43275), pitch: Fx::from_raw(947), speed: Fx::from_raw(19743), reaction: Fx::from_raw(23528), aggression: Fx::from_raw(23180), tempo: Fx::from_raw(42194), guard: Fx::from_raw(30846) },
                form: Form { trunk: 0, burrow: Burrow::Always, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: false, magic: Magic::None },
            }
        ,
    },
    // W37m medium/hunt/ranged replaces W26 small/browse/flees (season 56), cross with kind 31
    Mutant {
        place: 1, replaces: 55, season: 56, parent_row: Some(38), parent_mutant: None, how: "cross with kind 31", score: 52442,
        lives: true, count: 3, home: (-50, -296), feed: (-74, -308), radius: 7,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Level },
                limbs: [
                    Some(LimbPair { role: Role::Both, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(22237), girth: Fx::from_raw(44318) }),
                    Some(LimbPair { role: Role::Walk, build: Build::Spindle, tip: Tip::Claw, length: Fx::from_raw(47078), girth: Fx::from_raw(13786) }),
                    None,
                    None,
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Plain, hide: Hide::Plates, back: Back::Sacs },
                sliders: Sliders { size: Fx::from_raw(16547), mass: Fx::from_raw(39404), pitch: Fx::from_raw(1258), speed: Fx::from_raw(26117), reaction: Fx::from_raw(31022), aggression: Fx::from_raw(34894), tempo: Fx::from_raw(23258), guard: Fx::from_raw(11378) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: false }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: true, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
    // W38m tiny/hunt/ranged replaces W30 medium/hunt/armour (season 57), cross with kind 19
    Mutant {
        place: 1, replaces: 59, season: 57, parent_row: Some(31), parent_mutant: None, how: "cross with kind 19", score: 50404,
        lives: true, count: 27, home: (46, -290), feed: (34, -284), radius: 11,
        genome:
            Genome {
                stance: Stance::Level, head: HeadKind::Forward,
                segments: Segments { thorax: false, abdomen: false, tail: Tail::Raised },
                limbs: [
                    None,
                    None,
                    None,
                    Some(LimbPair { role: Role::Walk, build: Build::Column, tip: Tip::Hoof, length: Fx::from_raw(26336), girth: Fx::from_raw(36036) }),
                ],
                minors: Minors { jaw: Jaw::Teeth, crown: Crown::None, tail_tip: TailTip::Blade, hide: Hide::Chitin, back: Back::Ridge },
                sliders: Sliders { size: Fx::from_raw(2409), mass: Fx::from_raw(41700), pitch: Fx::from_raw(225), speed: Fx::from_raw(22852), reaction: Fx::from_raw(31222), aggression: Fx::from_raw(40520), tempo: Fx::from_raw(24118), guard: Fx::from_raw(13612) },
                form: Form { trunk: 0, burrow: Burrow::Auto, medium: Medium::Land, ball: true, neck: 0, lean: Lean::Off },
                mind: Mind { senses: Senses { eyes: Eyes::Sharp, dark: false, motion: false, hearing: false, vibration: true, smell: true }, ambush: false, fear: Fear::Fight, den: Fx::from_raw(0), scavenger: false, shy: false, swarm: Swarm { count: 0, spread: Fx::from_raw(0) }, curious: false, lure: false },
                organ: Organ { glow: Fx::from_raw(0), spit: true, magic: Magic::None },
            }
        ,
    },
];
