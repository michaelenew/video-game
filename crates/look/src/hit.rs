//! **What a hit on a creature looks like**: the numbers of the picture drawn
//! where a blow meets a body (`game::hitfx`), from the one the owner chose
//! (`docs/world/hits/3_spray.jpg`, "the cut"): one hard streak with a hot line
//! beside it, two rings, a fan of inked shards to the side the blow went and a
//! few lines of wind. **Six kinds of blow** on that one grammar (the owner,
//! of the sheet of six: "I like these proposals as a first pass"), each a
//! row; which kind a move is, is [`kind_of`].
//!
//! A still in the first four frames must be a strong picture by itself: few
//! shapes, big, hard edged, one clear direction. Ink and flat colour; no glow.

use sim::Class;

/// The six kinds of blow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cut,
    Blunt,
    Pierce,
    Below,
    Lightning,
    Finisher,
}

/// What lines a kind draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lines {
    /// One, along the path the blade took.
    Path,
    /// Two, crossed.
    Cross,
    /// One straight through and out the far side, moving.
    Through,
    /// No line: short rays bursting out all round.
    Star,
    /// Forks, drawn anew every few frames.
    Forks,
    None,
}

/// How a kind's rings move: a ring is never still (the owner).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rings {
    /// Square to the blow: opens and thins, the faint one ahead. A cut pushes.
    Open,
    /// Squashed and low, bursting out fastest: a weight coming down.
    Squashed,
    /// Small, travelling along the line and out the far side.
    Travel,
    /// Flat on the ground, opening, and one that climbs with what goes up.
    Ground,
    /// The outer one shrinks in on the struck part, then both burst out.
    Gather,
    None,
}

/// A shard's shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shard {
    Diamond,
    Chunk,
    Spark,
}

/// Pairs are the lightest blow's and the heaviest's. **Lengths are of the
/// struck body's half size**, times are simulated frames, angles radians.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub lines: Lines,
    pub rings: Rings,
    pub shape: Shard,
    /// How far the body is shoved, of a cut's shove.
    pub push: f32,
    pub streak: [f32; 3],
    /// The hot line beside it.
    pub core: [f32; 3],
    pub ring: [f32; 3],
    /// The thin faint ring outside it.
    pub halo: [f32; 3],
    pub wind_colour: [f32; 3],
    /// The shards' colours, by turns.
    pub shards: [[f32; 3]; 3],
    /// How much of the whole size a blow gets.
    pub reach: [f32; 2],
    /// How steeply the streak leans up toward the side the blow went.
    pub tilt: f32,
    pub long: f32,
    pub thick: f32,
    /// The ring's radius, and how many times as wide the faint one is.
    pub hoop: Option<[f32; 2]>,
    /// How many shards, how wide their fan and where its middle leans.
    pub count: [usize; 2],
    pub fan: f32,
    pub drift: f32,
    /// The length of a shard by the body, and its width by its length.
    pub shard: f32,
    pub slim: f32,
    pub wind: usize,
    pub streak_frames: f32,
    pub ring_frames: f32,
    pub shard_frames: [f32; 2],
}

/// The most shards and wind lines any row may ask for.
pub const SHARDS: usize = 42;
pub const WIND: usize = 8;

/// A cut: the picture the owner chose.
pub const CUT: Row = Row {
    lines: Lines::Path,
    rings: Rings::Open,
    shape: Shard::Diamond,
    push: 1.0,
    streak: [1.0, 0.98, 0.94],
    core: [1.0, 0.28, 0.02],
    ring: [0.92, 0.94, 0.96],
    halo: [0.78, 0.84, 0.86],
    wind_colour: [0.80, 0.84, 0.86],
    shards: [[0.95, 0.26, 0.02], [0.55, 0.03, 0.015], [0.90, 0.76, 0.54]],
    reach: [0.6, 1.0],
    tilt: 0.75,
    long: 2.3,
    thick: 0.2,
    hoop: Some([1.05, 1.5]),
    count: [12, 34],
    fan: 0.7,
    drift: -0.08,
    shard: 0.55,
    slim: 0.2,
    wind: 3,
    streak_frames: 9.0,
    ring_frames: 12.0,
    shard_frames: [18.0, 30.0],
};

/// A weight: no line, a thick short ring bursting out, squat chunks and dust
/// along the blow, and the body thrown furthest.
pub const BLUNT: Row = Row {
    lines: Lines::Star,
    rings: Rings::Squashed,
    shape: Shard::Chunk,
    ring: [1.0, 0.72, 0.16],
    halo: [0.93, 0.84, 0.62],
    // Stone, its shadow side, and dust.
    shards: [[0.52, 0.29, 0.07], [0.17, 0.09, 0.03], [0.80, 0.67, 0.45]],
    count: [9, 21],
    fan: 1.5,
    drift: -0.1,
    shard: 0.27,
    slim: 0.8,
    wind: 0,
    streak_frames: 7.0,
    ring_frames: 9.0,
    shard_frames: [14.0, 24.0],
    push: 1.8,
    ..CUT
};

/// A point: a line clean through, a small ring along it, a narrow spray out
/// the far side.
pub const PIERCE: Row = Row {
    push: 0.8,
    lines: Lines::Through,
    rings: Rings::Travel,
    core: [1.0, 0.72, 0.18],
    shards: [[0.95, 0.66, 0.16], [0.60, 0.34, 0.05], [0.96, 0.90, 0.66]],
    count: [9, 22],
    fan: 0.32,
    drift: 0.0,
    shard: 0.55,
    slim: 0.15,
    wind: 2,
    streak_frames: 10.0,
    ..CUT
};

/// From below: rings on the ground and everything going up.
pub const BELOW: Row = Row {
    push: 0.6,
    lines: Lines::None,
    rings: Rings::Ground,
    ring: [0.86, 0.90, 0.94],
    halo: [0.66, 0.74, 0.82],
    shards: [[0.34, 0.40, 0.48], [0.12, 0.15, 0.20], [0.70, 0.76, 0.84]],
    count: [10, 28],
    fan: 0.8,
    drift: 0.0,
    shard: 0.95,
    slim: 0.24,
    wind: 0,
    ring_frames: 16.0,
    ..CUT
};

/// Lightning: forks that dance, short hard sparks, no ring.
pub const LIGHTNING: Row = Row {
    push: 0.6,
    lines: Lines::Forks,
    rings: Rings::None,
    shape: Shard::Spark,
    streak: [1.0, 1.0, 1.0],
    core: [0.12, 0.50, 1.0],
    shards: [[1.0, 1.0, 1.0], [0.35, 0.68, 1.0], [0.75, 0.90, 1.0]],
    hoop: None,
    count: [10, 22],
    shard: 0.6,
    slim: 0.16,
    wind: 0,
    streak_frames: 10.0,
    shard_frames: [10.0, 16.0],
    ..CUT
};

/// The heaviest blow of a kit: the parts doubled, in the class's colour.
const fn finisher(colour: [f32; 3], dark: [f32; 3]) -> Row {
    Row {
        lines: Lines::Cross,
        rings: Rings::Gather,
        push: 1.5,
        core: colour,
        halo: colour,
        shards: [colour, dark, [0.92, 0.90, 0.96]],
        count: [28, 42],
        fan: 1.1,
        wind: 4,
        streak_frames: 12.0,
        ring_frames: 18.0,
        shard_frames: [24.0, 30.0],
        ..CUT
    }
}

/// Every row: the five kinds that look the same for everybody, then each
/// class's finisher, in the classes' order.
pub const ROWS: [Row; 13] = [
    CUT,
    BLUNT,
    PIERCE,
    BELOW,
    LIGHTNING,
    // Bulwark, Champion, Reaver, Elementalist, Blood mage, Dual mage.
    finisher([0.20, 0.45, 0.85], [0.03, 0.09, 0.28]),
    finisher([1.0, 0.45, 0.03], [0.40, 0.10, 0.01]),
    finisher([0.42, 0.10, 0.85], [0.10, 0.02, 0.28]),
    finisher([0.95, 0.22, 0.02], [0.35, 0.03, 0.01]),
    finisher([0.80, 0.02, 0.10], [0.22, 0.0, 0.03]),
    finisher([0.62, 0.55, 1.0], [0.14, 0.08, 0.42]),
    FIRE_BELOW,
    BLOOD_BELOW,
];

/// From below, when what came up is fire: **the rings and the body's warmth,
/// and nothing thrown** (the owner, 2026-12-25: the shards "look bad, and
/// they're distracting", and the numbers carry it).
pub const FIRE_BELOW: Row = Row {
    count: [0, 0],
    ring: [1.0, 0.72, 0.18],
    halo: [0.95, 0.34, 0.03],
    ..BELOW
};

/// And when it is the Blood mage's.
pub const BLOOD_BELOW: Row = Row {
    ring: [0.72, 0.02, 0.07],
    halo: [0.40, 0.0, 0.03],
    shards: [[0.62, 0.0, 0.04], [0.20, 0.0, 0.02], [0.92, 0.32, 0.34]],
    ..BELOW
};

/// Where [`FIRE_BELOW`] and [`BLOOD_BELOW`] are in [`ROWS`].
pub const FIRE: usize = 11;
pub const BLOOD: usize = 12;

/// **Which kind each class's moves are**, in the order of its move table:
/// C cut, B blunt, P pierce, U from below, L lightning, F finisher.
const KINDS: [&[u8]; 6] = [
    // Bulwark.
    b"BBBBBFB",
    // Champion.
    b"CBPCUPCUCCBPCCPCBPBCUBFFF",
    // Reaver.
    b"CCFCFPCFCCP",
    // Elementalist.
    b"PUUFPBBPUBUUBUUU",
    // Blood mage.
    b"PCCUCFCUCBCCCP",
    // Dual mage.
    b"PLFFPFBBLBFUBCLLPC",
];

/// The kind of move `kind` of `class`. `bare`: a Novice's empty hands, which
/// send the Champion's sword and hit like a fist.
pub fn kind_of(class: Class, kind: u8, bare: bool) -> Kind {
    if bare {
        return Kind::Blunt;
    }
    match KINDS[class as usize].get(usize::from(kind)) {
        Some(b'B') => Kind::Blunt,
        Some(b'P') => Kind::Pierce,
        Some(b'U') => Kind::Below,
        Some(b'L') => Kind::Lightning,
        Some(b'F') => Kind::Finisher,
        _ => Kind::Cut,
    }
}

/// The kinds that are drawn as themselves yet; the rest as a cut.
const DRAWN: [Kind; 6] = [
    Kind::Lightning,
    Kind::Below,
    Kind::Cut,
    Kind::Blunt,
    Kind::Pierce,
    Kind::Finisher,
];

/// Which of [`ROWS`] a blow is drawn by; of what nobody threw, the cut's.
pub fn row_of(by: Option<(Class, u8, bool)>) -> usize {
    let Some((class, kind, bare)) = by else {
        return 0;
    };
    let blow = kind_of(class, kind, bare);
    if !DRAWN.contains(&blow) {
        return 0;
    }
    match blow {
        Kind::Cut => 0,
        Kind::Blunt => 1,
        Kind::Pierce => 2,
        // Its colour is what came up: fire, blood, or else stone.
        Kind::Below => match (class, kind) {
            (Class::Elementalist, 2 | 13 | 14) => FIRE,
            (Class::BloodMage, _) => BLOOD,
            _ => 3,
        },
        Kind::Lightning => 4,
        Kind::Finisher => 5 + class as usize,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_row_is_brighter_than_white_or_asks_for_more_than_there_is() {
        for r in &ROWS {
            let colours = [r.streak, r.core, r.ring, r.halo, r.wind_colour];
            for c in colours.iter().chain(&r.shards) {
                assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
            }
            assert!(r.count[0] <= r.count[1] && r.count[1] <= SHARDS && r.wind <= WIND);
            let last = r.shard_frames[1].max(r.ring_frames).max(r.streak_frames);
            assert!(last <= 30.0, "all gone within half a second");
        }
    }

    #[test]
    fn a_fire_throws_nothing() {
        assert_eq!(ROWS[FIRE].count, [0, 0]);
        assert_eq!(ROWS[FIRE].wind, 0);
        assert_eq!(ROWS[FIRE].lines, Lines::None);
        assert!(ROWS[BLOOD].count[0] > 0 && BELOW.count[0] > 0);
    }

    #[test]
    fn a_weight_throws_the_body_furthest() {
        assert!(ROWS.iter().all(|r| r.push <= BLUNT.push));
    }

    #[test]
    fn every_move_of_every_class_has_a_kind() {
        for class in sim::class::ALL_CLASSES {
            let moves = sim::moves::table(class).len();
            assert_eq!(KINDS[class as usize].len(), moves, "{class:?}");
        }
    }
}
