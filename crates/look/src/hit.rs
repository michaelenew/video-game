//! **What a hit on a creature looks like**: the numbers of the picture drawn
//! where a blow meets a body (`game::hitfx`), from the one the owner chose
//! (`docs/world/hits/3_spray.jpg`, "the cut"): one hard streak with a hot line
//! beside it and two rings. **Six kinds of blow** on that one grammar (the owner,
//! of the sheet of six: "I like these proposals as a first pass"), each a
//! row; which kind a move is, is [`kind_of`].
//!
//! A still in the first four frames must be a strong picture by itself: few
//! shapes, big, hard edged, one clear direction. Flat colour; no glow.
//!
//! **Nothing is thrown** (the owner, 2026-12-25, of the shards, chunks and
//! sparks every kind had: "The parallelograms read bad everywhere. Over the
//! top and ugly. Just remove them. We have lots of other indicators of a hit,
//! those can carry the feeling").

use sim::Class;

/// The bead on a spitter's lip, its strand in flight and the splash.
/// Linear vertex colours for the unlit batch, from dark rim to wet glint.
/// Keep the yellow-green core distinct from the blue-green shore grass.
pub const SPIT: [[f32; 3]; 3] = [[0.018, 0.12, 0.034], [0.54, 1.0, 0.015], [0.93, 1.0, 0.65]];

/// **A fighter struck pales less than a creature** (the lead, 2026-12-26):
/// he stays readable, his own colours and folds seen, only lifted. How far
/// toward pale, a light blow's and a hard one's.
pub const FIGHTER_PALE: [f32; 2] = [0.4, 0.6];
/// What he is lifted with, at the whole of the way: his lit colours this much
/// brighter again, and as much of his own colours given out by themselves, so
/// that the side away from the sun lifts too and keeps its hue.
pub const FIGHTER_TINT: f32 = 1.0;
pub const FIGHTER_GLOW: f32 = 5.0;

/// A "!" number: an electric blue-white, away from a light blow's cream, a
/// heavy one's orange and a kill's red.
pub const SPECIAL_NUMBER: [u8; 3] = [96, 232, 255];

/// The six kinds of blow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Cut,
    Blunt,
    Pierce,
    Below,
    Lightning,
    Finisher,
    /// A move that draws what it does to the body itself: no mark over it.
    Own,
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
    /// Flat on the ground, opening, and one that climbs.
    Ground,
    /// The outer one shrinks in on the struck part, then both burst out.
    Gather,
    None,
}

/// Pairs are the lightest blow's and the heaviest's. **Lengths are of the
/// struck body's half size**, times are simulated frames, angles radians.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub lines: Lines,
    pub rings: Rings,
    /// How far the body is shoved, of a cut's shove.
    pub push: f32,
    pub streak: [f32; 3],
    /// The hot line beside it.
    pub core: [f32; 3],
    pub ring: [f32; 3],
    /// The thin faint ring outside it.
    pub halo: [f32; 3],
    /// How much of the whole size a blow gets.
    pub reach: [f32; 2],
    /// How steeply the streak leans up toward the side the blow went.
    pub tilt: f32,
    pub long: f32,
    pub thick: f32,
    /// The ring's radius, and how many times as wide the faint one is.
    pub hoop: Option<[f32; 2]>,
    pub streak_frames: f32,
    pub ring_frames: f32,
}

/// A cut: the picture the owner chose.
pub const CUT: Row = Row {
    lines: Lines::Path,
    rings: Rings::Open,
    push: 1.0,
    streak: [1.0, 0.98, 0.94],
    core: [1.0, 0.28, 0.02],
    ring: [0.92, 0.94, 0.96],
    halo: [0.78, 0.84, 0.86],
    reach: [0.6, 1.0],
    tilt: 0.75,
    long: 2.3,
    thick: 0.2,
    hoop: Some([1.05, 1.5]),
    streak_frames: 9.0,
    ring_frames: 12.0,
};

/// A weight: no line, a thick short ring bursting out, and the body thrown
/// furthest.
pub const BLUNT: Row = Row {
    lines: Lines::None,
    rings: Rings::Squashed,
    ring: [1.0, 0.72, 0.16],
    halo: [0.93, 0.84, 0.62],
    streak_frames: 7.0,
    ring_frames: 9.0,
    push: 1.8,
    ..CUT
};

/// A point: a line clean through, and a small ring along it and out the
/// far side.
pub const PIERCE: Row = Row {
    push: 0.8,
    lines: Lines::Through,
    rings: Rings::Travel,
    core: [1.0, 0.72, 0.18],
    streak_frames: 10.0,
    ..CUT
};

/// From below: rings on the ground, and one that climbs.
pub const BELOW: Row = Row {
    push: 0.6,
    lines: Lines::None,
    rings: Rings::Ground,
    ring: [0.86, 0.90, 0.94],
    halo: [0.66, 0.74, 0.82],
    ring_frames: 16.0,
    ..CUT
};

/// Lightning: forks that dance, no ring.
pub const LIGHTNING: Row = Row {
    push: 0.6,
    lines: Lines::Forks,
    rings: Rings::None,
    streak: [1.0, 1.0, 1.0],
    core: [0.12, 0.50, 1.0],
    hoop: None,
    streak_frames: 10.0,
    ..CUT
};

/// The heaviest blow of a kit: the parts doubled, in the class's colour.
const fn finisher(colour: [f32; 3]) -> Row {
    Row {
        lines: Lines::Cross,
        rings: Rings::Gather,
        push: 1.5,
        core: colour,
        halo: colour,
        streak_frames: 12.0,
        ring_frames: 18.0,
        ..CUT
    }
}

/// Every row: the five kinds that look the same for everybody, then each
/// class's finisher, in the classes' order.
pub const ROWS: [Row; 14] = [
    CUT,
    BLUNT,
    PIERCE,
    BELOW,
    LIGHTNING,
    // Bulwark, Champion, Reaver, Elementalist, Blood mage, Dual mage.
    finisher([0.20, 0.45, 0.85]),
    finisher([1.0, 0.45, 0.03]),
    finisher([0.42, 0.10, 0.85]),
    finisher([0.95, 0.22, 0.02]),
    finisher([0.80, 0.02, 0.10]),
    finisher([0.62, 0.55, 1.0]),
    FIRE_BELOW,
    BLOOD_BELOW,
    NO_MARK,
];

/// No line and no ring: the body is still shoved and paled. For a move whose
/// wound is its own drawing, which a mark would sit on top of.
pub const NO_MARK: Row = Row {
    lines: Lines::None,
    rings: Rings::None,
    hoop: None,
    ..CUT
};

/// From below, when what came up is fire: its rings warm.
pub const FIRE_BELOW: Row = Row {
    ring: [1.0, 0.72, 0.18],
    halo: [0.95, 0.34, 0.03],
    ..BELOW
};

/// And when it is the Blood mage's.
pub const BLOOD_BELOW: Row = Row {
    ring: [0.72, 0.02, 0.07],
    halo: [0.40, 0.0, 0.03],
    ..BELOW
};

/// Where [`FIRE_BELOW`] and [`BLOOD_BELOW`] are in [`ROWS`].
pub const FIRE: usize = 11;
pub const BLOOD: usize = 12;
/// Where [`NO_MARK`] is.
pub const OWN: usize = 13;

/// **Which kind each class's moves are**, in the order of its move table:
/// C cut, B blunt, P pierce, U from below, L lightning, F finisher, O its own.
const KINDS: [&[u8]; 6] = [
    // Bulwark.
    b"BBBBBFB",
    // Champion; the last is his ability, the Bear, a heavy blunt.
    b"CBPCUPCUCCBPCCPCBPBCUBFFFB",
    // Reaver; the last is her ability, the Lever, which draws its own wound.
    b"CCFCFPCFCCPO",
    // Elementalist; the last is her ability, the Vise, a heavy blunt.
    b"PUUFPBBPUBUUBUUUU",
    // Blood mage.
    b"PCCUCFCUCBCCCPP",
    // Dual mage; the last is her ability, the Twin lance, a thrust.
    b"PLFFPFBBLBFUBCLLPCP",
];

/// The kind of move `kind` of `class`. `bare`: a Novice's empty hands, which
/// send the Champion's sword and hit like a fist.
pub fn kind_of(class: Class, kind: u8, bare: bool) -> Kind {
    let class = class.drawn_as();
    if bare {
        return Kind::Blunt;
    }
    match KINDS[class as usize].get(usize::from(kind)) {
        Some(b'B') => Kind::Blunt,
        Some(b'P') => Kind::Pierce,
        Some(b'U') => Kind::Below,
        Some(b'L') => Kind::Lightning,
        Some(b'F') => Kind::Finisher,
        Some(b'O') => Kind::Own,
        _ => Kind::Cut,
    }
}

/// The kinds that are drawn as themselves yet; the rest as a cut.
const DRAWN: [Kind; 7] = [
    Kind::Own,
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
    let class = class.drawn_as();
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
        Kind::Own => OWN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_row_is_brighter_than_white_or_lasts_too_long() {
        for r in &ROWS {
            let colours = [r.streak, r.core, r.ring, r.halo];
            for c in &colours {
                assert!(c.iter().all(|v| (0.0..=1.0).contains(v)));
            }
            let last = r.ring_frames.max(r.streak_frames);
            assert!(last <= 18.0, "all gone within a third of a second");
        }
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
