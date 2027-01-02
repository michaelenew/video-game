//! **The challenge courses**, as tables (`crate::targets`): where each target
//! stands, how big, what breaks it and in which wave. Level data, in
//! centimetres, in the yard (`arena::yard`).

use crate::class::Class;
use crate::targets::{Click, Course, Fail, Glyph, Hint, Mark, Section, Target, Until, Use};

/// **The medals** are the good scripted player's time and these many hundredths
/// of it: gold is the time itself, silver this, bronze the next (which is also
/// the hunter's time, shown to beat), so that a second or third human try
/// earns one.
pub const SILVER_PERCENT: u32 = 125;
pub const HUNTER_PERCENT: u32 = 150;

/// The Recruit's one stroke, bare, spear or maul: the left click, on the floor or in the air.
const STROKE: Mark = Mark::of(Click::Left, Use::Any);
const SWORD: Mark = Mark::of(Click::Left, Use::Any);
const SWORD_AIR: Mark = Mark::of(Click::Left, Use::Air);
const HAMMER: Mark = Mark::of(Click::Middle, Use::Any);
const HAMMER_HELD: Mark = Mark::of(Click::Middle, Use::Held);
const SPEAR: Mark = Mark::of(Click::Right, Use::Any);

/// A plain target: one blow of `mark`.
const fn one(mark: &'static [Mark], x: i32, y: i32, z: i32) -> Target {
    Target {
        at: [x, y, z],
        size: [80, 120],
        marks: mark,
        blows: 1,
        mend: 0,
        wave: 0,
    }
}

/// One of the hammer's cluster: small, held hammer only, up after the heavy.
const fn stud(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [60, 70],
        marks: &[HAMMER_HELD],
        blows: 1,
        mend: 0,
        wave: 1,
    }
}

const fn mending(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [110, 150],
        marks: &[SWORD, SWORD, HAMMER],
        blows: 3,
        mend: MEND,
        wave: 0,
    }
}

/// Frames a mending one waits for the next blow.
const MEND: u16 = 80;

const SWORD_BEAT: Mark = Mark::of(Click::Left, Use::Beat);
const SPEAR_BEAT: Mark = Mark::of(Click::Right, Use::Beat);

/// A post that takes its marks in turn, a blow each, in wave `wave`.
const fn in_turn(marks: &'static [Mark], x: i32, z: i32, wave: u8) -> Target {
    Target {
        at: [x, 40, z],
        size: [110, 150],
        marks,
        blows: marks.len() as u8,
        mend: 0,
        wave,
    }
}

/// A plain target of the hard course, in wave `wave`.
const fn of_wave(mark: &'static [Mark], x: i32, y: i32, z: i32, wave: u8) -> Target {
    Target {
        wave,
        ..one(mark, x, y, z)
    }
}

const BLADE: Mark = Mark::of(Click::Left, Use::Any);
const DIVE: Mark = Mark::of(Click::Left, Use::Air);
const DRIVE: Mark = Mark::of(Click::Left, Use::Takeoff);
const THROWN: Mark = Mark::of(Click::Middle, Use::Any);
const THROWN_AIR: Mark = Mark::of(Click::Middle, Use::Air);
const TUMBLED: Mark = Mark::of(Click::Middle, Use::Takeoff);
/// The shadow sent to the spot: right click, tapped.
const SENT: Mark = Mark::of(Click::Right, Use::Tap);
const WHIRLED: Mark = Mark::of(Click::Right, Use::Air);

/// One blade, one blade, the cut.
const fn marked(x: i32, z: i32) -> Target {
    Target {
        at: [x, 30, z],
        size: [110, 150],
        marks: &[THROWN, THROWN, BLADE],
        blows: 3,
        mend: 150,
        wave: 0,
    }
}

const DARK: Mark = Mark::of(Click::Left, Use::Any);
const CHAINED: Mark = Mark::of(Click::Middle, Use::Tap);
const RIDDEN: Mark = Mark::of(Click::Middle, Use::Held);
const LIGHT: Mark = Mark::of(Click::Right, Use::Tap);
const LANCED: Mark = Mark::of(Click::Right, Use::Held);

/// One strike of each, in the order given.
const fn both(marks: &'static [Mark], x: i32, z: i32) -> Target {
    Target {
        at: [x, 30, z],
        size: [110, 150],
        marks,
        blows: 2,
        mend: 150,
        wave: 0,
    }
}

const STONE: Mark = Mark::of(Click::Left, Use::Any);
const RACED: Mark = Mark::of(Click::Left, Use::Held);
const FLAME: Mark = Mark::of(Click::Middle, Use::Any);
const CARPET: Mark = Mark::of(Click::Middle, Use::Air);
const WIND: Mark = Mark::of(Click::Right, Use::Any);
const UPDRAFTED: Mark = Mark::of(Click::Right, Use::Takeoff);
const GALE: Mark = Mark::of(Click::Right, Use::Air);
const BURNING: Mark = Mark::of(Click::Right, Use::Lit);

const RAKE: Mark = Mark::of(Click::Left, Use::Tap);
const CLAWED: Mark = Mark::of(Click::Left, Use::Held);
const SPIKE: Mark = Mark::of(Click::Middle, Use::Tap);
const RISEN: Mark = Mark::of(Click::Middle, Use::Takeoff);
const SWEPT: Mark = Mark::of(Click::Right, Use::Tap);
const CAST_OUT: Mark = Mark::of(Click::Right, Use::Held);
const REAPED: Mark = Mark::of(Click::Right, Use::Takeoff);

/// The scythe, then the spike out of what it bled.
const fn bled(x: i32, z: i32) -> Target {
    Target {
        at: [x, 30, z],
        size: [110, 150],
        marks: &[SWEPT, SPIKE],
        blows: 2,
        mend: 150,
        wave: 0,
    }
}

/// Wave `wave` of a target.
const fn then_in(wave: u8, target: Target) -> Target {
    Target { wave, ..target }
}

/// **The hints of a course that has no parts**, by its slug: the moves it needs
/// that no target's mark says (`targets::Hint`).
pub fn bare_hints(slug: &str) -> &'static [Hint] {
    /// The Reaver's: the shadow sent, then the dash to it, done when she has
    /// arrived where it waits.
    const fn dash(x: i32, z: i32) -> Hint {
        Hint {
            name: "Send your shadow, then dash to it",
            inputs: &[
                Glyph::Click(Click::Right),
                Glyph::Then,
                Glyph::Key("Shift"),
                Glyph::Key("W"),
            ],
            until: Until::Reached {
                at: (x, z),
                within: 300,
            },
            before: 0,
        }
    }
    static REAVE: [Hint; 1] = [dash(-1620, 420)];
    static TUMBLE: [Hint; 1] = [dash(-1690, -500)];
    static SHADOW: [Hint; 1] = [dash(-1790, -300)];
    static MARKS: [Hint; 1] = [dash(-1810, -180)];
    match slug {
        "reave" => &REAVE,
        "tumble" => &TUMBLE,
        "shadow" => &SHADOW,
        "mark_and_cut" => &MARKS,
        _ => &[],
    }
}

/// **How the Recruit's run strikes one target of `first_cuts`**, whole
/// centimetres and frames: the script the course was laid round
/// (`tests/first_cuts.rs`, which plays it, and `hunt`'s good runner, which
/// plays it too: one route, written once). On the floor (`after` is 0) the
/// stroke is thrown when within `swing` of the target; hung (`after` over 0)
/// the jump is taken within `jump`, held `hold` frames, and the stroke thrown
/// `after` frames in.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    pub jump: i32,
    pub hold: u32,
    pub swing: i32,
    pub after: u32,
}

const fn floor(swing: i32) -> Cut {
    Cut {
        jump: 0,
        hold: 0,
        swing,
        after: 0,
    }
}

const fn hung(jump: i32, hold: u32, after: u32) -> Cut {
    Cut {
        jump,
        hold,
        swing: 0,
        after,
    }
}

/// The script with the wreck's spear in hand (the camp's arrival): found by
/// `explore_script`, its time is the course's `measured`.
pub const FIRST_CUTS_SPEAR: [Cut; 7] = [
    floor(250),
    hung(450, 10, 18),
    floor(250),
    floor(250),
    hung(610, 15, 12),
    floor(250),
    hung(630, 35, 12),
];
/// The same run with bare hands: the air swing lunges, so it jumps later.
pub const FIRST_CUTS_BARE: [Cut; 7] = [
    floor(250),
    hung(470, 10, 6),
    floor(250),
    floor(250),
    hung(510, 35, 12),
    floor(250),
    hung(530, 35, 12),
];
/// And with the maul (the shortest reach, 2.75 m on the floor).
pub const FIRST_CUTS_MAUL: [Cut; 7] = [
    floor(250),
    hung(330, 30, 6),
    floor(250),
    floor(250),
    hung(650, 25, 16),
    floor(250),
    hung(650, 25, 16),
];

/// **The Recruit's `up`, struck** (`tests/recruit_up.rs`): the fence jumped and
/// struck in the air, the first block and the second each jumped onto and
/// struck in the air. With the wreck's spear in hand (the camp's arrival):
/// the fastest, 548 frames.
pub const UP_SPEAR: [Cut; 5] = [
    floor(250),
    floor(250),
    hung(1090, 35, 20),
    hung(530, 35, 9),
    hung(570, 35, 1),
];
/// The same run with the maul.
pub const UP_MAUL: [Cut; 5] = [
    floor(250),
    floor(250),
    hung(1050, 35, 24),
    hung(610, 35, 6),
    hung(550, 35, 4),
];
/// The same run with bare hands (the hunter's): its time, 637 frames in the
/// hunter's own run, is the course's `measured`.
pub const UP_BARE: [Cut; 5] = [
    floor(200),
    floor(250),
    hung(810, 35, 30),
    hung(450, 35, 2),
    hung(510, 35, 8),
];

/// The Recruit's good run of the course named, if it has a script of cuts
/// (the hunter's runner and `hunt`'s hint test read it): its cuts, bare.
pub fn recruit_cuts(slug: &str) -> Option<&'static [Cut]> {
    match slug {
        "first_cuts" => Some(&FIRST_CUTS_BARE),
        "up" => Some(&UP_BARE),
        _ => None,
    }
}

pub static COURSES: [Course; 34] = [
    Course {
        slug: "sword",
        name: "The sword",
        class: Class::Champion,
        line: "Break every target with the sword. Jump to reach the high ones, and hold the third cut to run on.",
        start: (-2700, 0),
        face: (0, 0),
        // The route, one way down the yard, on the clicks alone.
        targets: &[
            // Walk in, jump, cut: A, high.
            one(&[SWORD], -1950, 430, 270),
            // Cut again on the way down: B.
            one(&[SWORD], -1520, 130, 430),
            // The third, held: the blade's run through C.
            one(&[SWORD], -700, 0, -200),
            // The spear jump from the run's end, and a cut at the top: D.
            one(&[SWORD], 550, 750, -280),
            // Land, jump, cut: E.
            one(&[SWORD], 1790, 430, -320),
        ],
        sections: &[],
        measured: 285,
    },
    Course {
        slug: "hammer",
        name: "The hammer",
        class: Class::Champion,
        line: "Break every target with the hammer. Hold the third blow to leap on, and hold it at the ring.",
        start: (-2700, 0),
        face: (0, 0),
        // The route: five legs on the clicks, turning each way.
        targets: &[
            // Jump, hammer: A, high.
            one(&[HAMMER], -1970, 420, 330),
            // Land, hammer: B.
            one(&[HAMMER], -1660, 0, 480),
            // Hold the third: the leap turns north onto C.
            one(&[HAMMER], -360, 0, -250),
            // The spear jump, turning back; the hammer at the top: D.
            one(&[HAMMER], 1250, 700, 100),
            // Land, turn, hammer: E, in the middle of the ring to come.
            one(&[HAMMER], 2130, 0, 110),
            // Held: one slam takes all eight.
            stud(2430, 110),
            stud(2342, 322),
            stud(2130, 410),
            stud(1918, 322),
            stud(1830, 110),
            stud(1918, -102),
            stud(2130, -190),
            stud(2342, -102),
        ],
        sections: &[],
        measured: 442,
    },
    Course {
        slug: "spear",
        name: "The spear",
        class: Class::Champion,
        line: "Break every target with the spear. Hold the third thrust to run after it. Spear jump to the high one.",
        start: (-2700, 0),
        face: (0, 0),
        // The route: five legs on the clicks, turning each way.
        targets: &[
            // Walk in, jab: A.
            one(&[SPEAR], -2110, 40, 290),
            // The lunge, the second blow: B.
            one(&[SPEAR], -1650, 40, 490),
            // Hold the third, aimed past C: the spear is thrown, he follows it.
            one(&[SPEAR], -100, 40, -440),
            // The spear jump, turning back; the spear at the top: D.
            one(&[SPEAR], 960, 650, -200),
            // Land, turn, jab: E.
            one(&[SPEAR], 2240, 40, -120),
        ],
        sections: &[],
        measured: 315,
    },
    Course {
        slug: "together",
        name: "All three",
        class: Class::Champion,
        line: "Break every target. Start with sword, sword, hammer on the first post, then use the spear.",
        start: (-2700, 0),
        face: (0, 0),
        // The route: all three weapons, turning each way, clicks only.
        targets: &[
            // Walk in: sword, sword, hammer, and the post breaks on the third.
            mending(-2140, 270),
            // The spear jump from the post, a cut at the top: B.
            one(&[SWORD], -1260, 790, 0),
            // Land and jab: C.
            one(&[SPEAR], -210, 40, -50),
            // The lunge, the second blow: D.
            one(&[SPEAR], 120, 40, 140),
            // Hold the third, aimed past E: the spear is thrown, he follows it.
            one(&[SPEAR], 1600, 40, 300),
            // Turn, the spear jump again, the hammer at the top: F.
            one(&[HAMMER], 2750, 800, -940),
        ],
        sections: &[],
        measured: 441,
    },
    Course {
        slug: "reave",
        name: "The cut",
        class: Class::ShadowReaver,
        line: "Cut each target with the left button. Jump and cut to dive, or press Space with the cut to drive up.",
        start: (-2500, 0),
        face: (0, 0),
        // The script (hunt, course_plans/reaver): cut A; shadow ahead, dash,
        // jump out and dive on B; cut C; drive up to D; off it whirl the
        // shadow ahead, dash, and cut E; shadow ahead again, dash, cut F.
        // Bent, leg group by leg group, so she turns across the yard.
        targets: &[
            one(&[BLADE], -2247, 40, -212),
            one(&[DIVE], -1305, 0, 681),
            one(&[BLADE], -1060, 40, 887),
            one(&[DRIVE], -711, 480, 479),
            one(&[BLADE], 426, 40, -476),
            one(&[BLADE], 1307, 40, 366),
        ],
        sections: &[],
        measured: 378,
    },
    Course {
        slug: "tumble",
        name: "The blades",
        class: Class::ShadowReaver,
        line: "Throw blades with the middle button. Press Space with it to tumble up to the high targets.",
        start: (-2500, -900),
        face: (0, 0),
        // The script: throw at A; shadow ahead, dash, jump out and fan B;
        // land, tumble and cut down C; throw at D; shadow ahead, dash, throw
        // at E.
        // Bent, leg group by leg group, so she turns across the yard.
        targets: &[
            one(&[THROWN], -1461, 40, -1500),
            one(&[THROWN_AIR], -747, 120, -45),
            one(&[TUMBLED], 393, 0, 171),
            one(&[THROWN], 1519, 40, 1122),
            one(&[THROWN], 2049, 40, 1404),
        ],
        sections: &[],
        measured: 311,
    },
    Course {
        slug: "shadow",
        name: "The shadow",
        class: Class::ShadowReaver,
        line: "Send your shadow with the right button and it cuts when you cut. Jump, then press it to whirl.",
        start: (-2500, -800),
        face: (0, 0),
        // The script: jump and whirl A; dash to the shadow, jump out and dive
        // B; send it on and cut: C by her, D by the shadow; dash to it, cut E;
        // and once more: send, cut, dash, cut.
        // Bent, leg group by leg group, so she turns across the yard.
        targets: &[
            one(&[WHIRLED], -1787, 150, -301),
            one(&[DIVE], -616, 0, 519),
            one(&[BLADE], -346, 40, 318),
            one(&[BLADE], 326, 40, -152),
            one(&[BLADE], 416, 40, -215),
            one(&[BLADE], 613, 40, 60),
            one(&[BLADE], 1186, 40, 462),
            one(&[BLADE], 1375, 40, 594),
        ],
        sections: &[],
        measured: 366,
    },
    Course {
        slug: "mark_and_cut",
        name: "Mark, then cut",
        class: Class::ShadowReaver,
        line: "Throw two blades with the middle button, then cut with the left, before the target mends.",
        start: (-2500, 400),
        face: (0, 0),
        // The script: two blades at A, shadow ahead, dash, cut A; the same on
        // to B and to C; one last throw at D.
        // Bent, leg group by leg group, so she turns across the yard.
        targets: &[
            marked(-1550, -397),
            marked(-700, 406),
            marked(143, -403),
            one(&[THROWN], 1037, 40, 439),
        ],
        sections: &[],
        measured: 411,
    },
    Course {
        slug: "dark",
        name: "Dark",
        class: Class::DualMage,
        line: "Throw a dark strike with the left button. Each one hops you the way you are walking.",
        start: (-2700, -1000),
        face: (0, 0),
        // The script (hunt, course_plans/dual): hops by dark and light by
        // turns, zigzag across the yard; two legs from a jump, high up, the
        // chain ridden on the fourth, the last on the ground.
        targets: &[
            one(&[DARK], -2000, 530, -260),
            one(&[DARK], -1300, 640, 470),
            one(&[DARK], -650, 280, -100),
            one(&[DARK], 0, 20, 40),
            one(&[DARK], 1420, 90, 150),
            one(&[DARK], 1740, 90, 570),
        ],
        sections: &[],
        measured: 346,
    },
    Course {
        slug: "light",
        name: "Light",
        class: Class::DualMage,
        line: "Throw a light strike with the right button. When two have landed, hold it to throw the lance.",
        start: (-2700, 900),
        face: (0, 0),
        // The script (hunt, course_plans/dual): two lights from a jump fill
        // the bar; turn; the lance held back across the yard; hops on the
        // floor, turn again, and the last on the way down.
        targets: &[
            one(&[LIGHT], -2020, 530, 190),
            one(&[LIGHT], -1350, 410, -20),
            one(&[LANCED], -300, 310, 0),
            one(&[LANCED], 0, 310, -320),
            one(&[LIGHT], 260, 80, -430),
            one(&[LIGHT], 390, 80, -740),
            one(&[LIGHT], 1150, 630, 220),
            one(&[LIGHT], 2030, 130, 300),
        ],
        sections: &[],
        measured: 345,
    },
    Course {
        slug: "chain",
        name: "The chain",
        class: Class::DualMage,
        line: "Fire the chain with the middle button, and hold it to ride the chain to the far target.",
        start: (-2700, -400),
        face: (0, 0),
        // The script (hunt, course_plans/dual): ride the held chain, turn,
        // hop and throw a chain back across, ride again: four rides and three
        // chains zigzagging down the yard, the last ride climbing.
        targets: &[
            one(&[RIDDEN], -2150, 130, 150),
            one(&[CHAINED], -900, 150, -780),
            one(&[RIDDEN], -900, 130, 640),
            one(&[CHAINED], -200, 140, -330),
            one(&[RIDDEN], 50, 150, 950),
            one(&[CHAINED], 950, 150, -250),
            one(&[RIDDEN], 900, 420, 1000),
        ],
        sections: &[],
        measured: 423,
    },
    Course {
        slug: "both_hands",
        name: "Both hands",
        class: Class::DualMage,
        line: "Use the left and right buttons in turns, so that your two bars stay level.",
        start: (-2700, -700),
        face: (0, 0),
        // The script (hunt, course_plans/dual): a jump to each post, dark then
        // light into it, and a turn across the yard to the next, posts high
        // and low.
        targets: &[
            Target {
                at: [-2000, 470, 20],
                ..both(&[DARK, LIGHT], 0, 0)
            },
            Target {
                at: [-1400, 340, -200],
                ..both(&[DARK, LIGHT], 0, 0)
            },
            Target {
                at: [-810, 30, -89],
                ..both(&[DARK, LIGHT], 0, 0)
            },
            Target {
                at: [-7, 480, -632],
                ..both(&[DARK, LIGHT], 0, 0)
            },
            Target {
                at: [760, 180, -95],
                ..both(&[DARK, LIGHT], 0, 0)
            },
            Target {
                at: [1320, 60, -160],
                ..both(&[DARK, LIGHT], 0, 0)
            },
        ],
        sections: &[],
        measured: 357,
    },
    Course {
        slug: "stone",
        name: "Stone",
        class: Class::Elementalist,
        line: "Click the floor under a target to raise a stone. Hold the button to race the stone where you look.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/elementalist): a stone under A; earth
        // jump through B and fall on C; a crack raced down the row D E F; on,
        // and a last stone run into G.
        targets: &[
            one(&[STONE], -2100, 40, -300),
            one(&[STONE], -2121, 150, 176),
            one(&[STONE], -2045, 0, 240),
            one(&[RACED], -1215, 40, -260),
            one(&[RACED], -978, 40, -445),
            one(&[RACED], -758, 40, -618),
            one(&[STONE], -296, 40, 852),
        ],
        sections: &[],
        measured: 375,
    },
    Course {
        slug: "fire",
        name: "Fire",
        class: Class::Elementalist,
        line: "Fire where you look with the middle button. Jump first to lay a carpet of fire.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/elementalist): a pillar; the updraft
        // across the yard with a carpet thrown on the way down; the fountain
        // hop; the second updraft, back across with another carpet; the next
        // pillar where she comes down. The table lists the far end first.
        targets: &[
            one(&[FLAME], 100, 40, -970),
            one(&[FLAME], 30, 40, -1040),
            one(&[CARPET], 280, 330, -370),
            one(&[CARPET], 380, 330, -340),
            one(&[FLAME], 690, 40, 80),
            one(&[CARPET], -120, 330, 220),
            one(&[CARPET], 40, 330, 240),
            one(&[FLAME], -1710, 40, -120),
            one(&[FLAME], -1640, 40, -190),
        ],
        sections: &[],
        measured: 538,
    },
    Course {
        slug: "wind",
        name: "Wind",
        class: Class::Elementalist,
        line: "Roll a wind ball with the right button, and hold to grow it. Press it in the air for a gale.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/elementalist): a ball rolled north
        // east, a ball rolled south east, the updraft over the yard and the
        // gale from the top of it, and a last ball into the far corner.
        targets: &[
            one(&[WIND], -1360, 40, 370),
            one(&[WIND], -880, 40, 280),
            one(&[WIND], -330, 40, -130),
            one(&[WIND], 500, 40, 250),
            one(&[WIND], -430, 440, 80),
            one(&[GALE], 1300, 450, -80),
            one(&[WIND], 2340, 40, -380),
            one(&[WIND], 2710, 40, -800),
        ],
        sections: &[],
        measured: 474,
    },
    Course {
        slug: "wildfire",
        name: "Wind through fire",
        class: Class::Elementalist,
        line: "Light a fire with the middle button, then blow wind through it with the right to break these.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/elementalist): a pillar and a ball
        // rolled through it; the updraft over the yard, with a gale thrown
        // back down through the pillar from the top, the ball still rolling
        // on east; the updraft again and a gale across; the next pillar where
        // she lands, and a ball through it. The table lists the far end first.
        targets: &[
            one(&[WIND], 2200, 40, 260),
            one(&[WIND], 2650, 40, 300),
            one(&[GALE], 1580, 340, -1020),
            one(&[BURNING], 2200, 40, -1000),
            one(&[BURNING], 2650, 40, -1000),
            one(&[BURNING], -1450, 40, -120),
            one(&[BURNING], -1000, 40, -120),
            one(&[BURNING], -500, 40, -120),
            one(&[BURNING], -2050, 40, -250),
        ],
        sections: &[],
        measured: 558,
    },
    Course {
        slug: "claw",
        name: "The red hand",
        class: Class::BloodMage,
        line: "Rake with the left button. Hold it for longer to land the claw further away.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/blood): two rakes on the way across
        // the near end, a claw held and thrown ahead; a rake from a jump, on
        // over the middle, another jump and rake, the second claw lobbed to
        // the far end and a last rake on the way to it.
        targets: &[
            one(&[RAKE], -1850, 40, -600),
            one(&[RAKE], -1520, 40, -500),
            one(&[CLAWED], -210, 40, -400),
            one(&[RAKE], -420, 60, -150),
            one(&[RAKE], 0, 40, -120),
            one(&[RAKE], 530, 100, 270),
            one(&[CLAWED], 1800, 40, -410),
            one(&[RAKE], 1340, 40, -200),
        ],
        sections: &[],
        measured: 573,
    },
    Course {
        slug: "spike",
        name: "The spike",
        class: Class::BloodMage,
        line: "Raise a spike with the middle button. Press Space with it to be thrown up on a spike.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[SPIKE], -1310, 0, -770),
            one(&[RISEN], -1410, 0, -670),
            one(&[SPIKE], 210, 0, 1010),
            one(&[RISEN], -240, 0, 560),
            one(&[SPIKE], 1510, 0, -910),
            one(&[RISEN], 1050, 0, -380),
        ],
        sections: &[],
        measured: 555,
    },
    Course {
        slug: "scythe",
        name: "The scythe",
        class: Class::BloodMage,
        line: "Sweep with the right button, or hold it to throw the blade. Press Space with it to reap upward.",
        start: (-2300, 0),
        face: (0, 0),
        // The script (hunt, course_plans/blood): three sweeps as she crosses
        // the near end, a turn north and the scythe cast; south east, and the
        // rising reap; north east and a cast again; then across to the far
        // end and the last rising reap. The table lists the far end first.
        targets: &[
            one(&[REAPED], 1350, 200, -230),
            one(&[CAST_OUT], 380, 100, -30),
            one(&[REAPED], -260, 150, -60),
            one(&[CAST_OUT], -1090, 100, 540),
            one(&[SWEPT], -1720, 40, -250),
            one(&[SWEPT], -1400, 40, -390),
            one(&[SWEPT], -1330, 40, -120),
        ],
        sections: &[],
        measured: 590,
    },
    Course {
        slug: "bleed_and_spike",
        name: "Bleed, then spike",
        class: Class::BloodMage,
        line: "Sweep with the right button so the floor bleeds, then raise a spike from it with the middle.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            bled(340, 240),
            bled(-410, -140),
            bled(-1060, 400),
            bled(-1670, -240),
        ],
        sections: &[],
        measured: 546,
    },
    // **The hard one**: the beat, the right weapon for each thing, and no
    // stopping. Each section runs out from its first blow, and sends you back
    // to where it began.
    Course {
        slug: "trial",
        name: "The trial",
        class: Class::Champion,
        line: "Each part has a time limit from your first blow. If it runs out, you go back to the part's start.",
        start: (-2700, 0),
        face: (0, 0),
        // The route, three parts, five turns, on the clicks alone.
        targets: &[
            // Walk in: sword, then twice on the beat.
            in_turn(&[SWORD, SWORD_BEAT, SWORD_BEAT], -2110, 0, 0),
            // Turn, jump across: hammer, then sword and spear on the beat.
            in_turn(&[HAMMER, SWORD_BEAT, SPEAR_BEAT], -990, 560, 0),
            // The spear jump, turning back: the sword at the top.
            of_wave(&[SWORD_AIR], -140, 800, 60, 1),
            // Land, turn: two hammers.
            in_turn(&[HAMMER, HAMMER], 1140, -200, 1),
            // Turn, hop: one thrust through both, and not the crossed one.
            of_wave(&[SPEAR], 1880, 40, -270, 1),
            of_wave(&[SPEAR], 2000, 40, -280, 1),
            of_wave(&[Mark::WRONG], 1940, 40, -100, 1),
            // Turn hard, jump across: spear, hammer, sword on the beat.
            in_turn(&[SPEAR, HAMMER, SWORD_BEAT], 2210, 750, 2),
            // Held: one slam for all five.
            of_wave(&[HAMMER_HELD], 2470, 0, 750, 2),
            of_wave(&[HAMMER_HELD], 2340, 0, 975, 2),
            of_wave(&[HAMMER_HELD], 2080, 0, 975, 2),
            of_wave(&[HAMMER_HELD], 2340, 0, 525, 2),
            of_wave(&[HAMMER_HELD], 2080, 0, 525, 2),
        ],
        sections: &[
            Section {
                at: (-2700, 0),
                face: (-2110, 0),
                line: "Press the button again as the bar reaches the gold mark.",
                fails: &[Fail::Slow(360)],
                hints: &[],
            },
            Section {
                at: (-990, 550),
                face: (-140, 60),
                line: "Break each target with the weapon it shows, and do not touch the crossed one. If you do, you go back to the start of this part.",
                fails: &[Fail::Slow(350)],
                hints: &[Hint {
                    name: "Spear jump",
                    inputs: &[
                        Glyph::Key("Space"),
                        Glyph::Click(Click::Right),
                        Glyph::Tap("W"),
                    ],
                    until: Until::Reached {
                        at: (710, -400),
                        within: 300,
                    },
                    before: 2,
                }],
            },
            Section {
                at: (1770, -260),
                face: (2210, 750),
                line: "Break the post with three blows in a row, then hold the hammer for one slam on all five.",
                fails: &[Fail::Slow(220)],
                hints: &[],
            },
        ],
        measured: 870,
    },
    // **The Reaver's hard one**: the cut, the dive and the drive one out of
    // another; the shadow sent where she cannot go; blades marked and the cut
    // that cashes them.
    Course {
        slug: "gauntlet",
        name: "The gauntlet",
        class: Class::ShadowReaver,
        line: "Each part has a time limit from your first blow. If it runs out, you go back to the part's start.",
        start: (-2300, 0),
        face: (-2030, -240),
        // The script (hunt, course_plans/reaver), three parts, one way across
        // the yard, on her clicks and the shadow's dash alone. One: cut A;
        // the shadow sent up the yard, the dash to it, jump out and dive on B;
        // cut C; drive up to D over the low top. Two: the shadow sent short
        // to E, the dash to it (its burst takes E and not the crossed one);
        // a throw at F; the tumble up to G. Three: the shadow sent across,
        // the dash, then a post in three (throw, throw, cut); the shadow sent
        // on, the dash, jump out and dive on I; drive up to J.
        targets: &[
            one(&[BLADE], -2030, 0, -240),
            one(&[DIVE], -1260, 0, 810),
            one(&[BLADE], -1010, 0, 1110),
            one(&[DRIVE], -890, 500, 660),
            then_in(1, one(&[SENT], -450, 0, -150)),
            then_in(1, one(&[Mark::WRONG], -350, 0, -600)),
            then_in(1, one(&[THROWN], -100, 0, -450)),
            then_in(1, one(&[TUMBLED], -250, 300, -420)),
            then_in(2, marked(500, 290)),
            then_in(2, one(&[DIVE], 1500, 0, -600)),
            then_in(2, one(&[DRIVE], 1650, 500, -650)),
        ],
        sections: &[
            Section {
                at: (-2300, 0),
                face: (-2030, -240),
                line: "Cut, dive, cut and drive up in turn. Each blow carries you to the next target.",
                fails: &[Fail::Slow(340)],
                hints: &[Hint {
                    name: "Send your shadow, then dash to it",
                    inputs: &[
                        Glyph::Click(Click::Right),
                        Glyph::Then,
                        Glyph::Key("Shift"),
                        Glyph::Key("W"),
                    ],
                    until: Until::Reached {
                        at: (-1290, 780),
                        within: 300,
                    },
                    before: 1,
                }],
            },
            Section {
                at: (-590, 390),
                face: (-450, -150),
                line: "Send your shadow next to the right target, then dash. The dash also breaks a crossed target near it.",
                fails: &[Fail::Slow(280)],
                hints: &[Hint {
                    name: "Send your shadow, then dash to it",
                    inputs: &[
                        Glyph::Click(Click::Right),
                        Glyph::Then,
                        Glyph::Key("Shift"),
                        Glyph::Key("W"),
                    ],
                    until: Until::Reached {
                        at: (-440, -180),
                        within: 150,
                    },
                    before: 4,
                }],
            },
            Section {
                at: (-440, -180),
                face: (500, 290),
                line: "Break the post with a throw, a throw and a cut. Then dive on the next target and drive up.",
                fails: &[Fail::Slow(430)],
                hints: &[Hint {
                    name: "Send your shadow, then dash to it",
                    inputs: &[
                        Glyph::Click(Click::Right),
                        Glyph::Then,
                        Glyph::Key("Shift"),
                        Glyph::Key("W"),
                    ],
                    until: Until::Reached {
                        at: (360, 230),
                        within: 150,
                    },
                    before: 8,
                }],
            },
        ],
        measured: 818,
    },
    // **The Champion's fifth**: a place only his own movement crosses. The
    // yard's own tops, 12 m apart, with the floor between them the drop.
    Course {
        slug: "crossing",
        name: "The crossing",
        class: Class::Champion,
        line: "Jump onto the low top, then spear jump across the gap. If you touch the ground you go back.",
        start: (-2700, 0),
        face: (0, 0),
        targets: &[
            // On the floor, then a high one, then up the three metre top.
            one(&[SWORD], -1750, 0, -200),
            one(&[SWORD_AIR], -1220, 250, -650),
            one(&[HAMMER], 420, 300, -900),
            // Across: on the five metre top.
            of_wave(&[SPEAR], 1900, 500, -700, 1),
            // Down the far side: one to hammer, a crossed one beside it, one
            // to cut at the end.
            of_wave(&[HAMMER], 2300, 0, 100, 2),
            of_wave(&[Mark::WRONG], 2420, 0, -100, 2),
            of_wave(&[SWORD], 2900, 0, -200, 2),
        ],
        sections: &[
            Section {
                at: (-2700, 0),
                face: (-1750, -200),
                line: "Cut the two targets, then jump up onto the low top.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (1900, -700),
                line: "Use a spear jump to cross the gap. If you touch the ground you go back to the start of this part.",
                fails: &[Fail::Below(150)],
                hints: &[Hint {
                    name: "Spear jump",
                    inputs: &[
                        Glyph::Key("Space"),
                        Glyph::Click(Click::Right),
                        Glyph::Tap("W"),
                    ],
                    until: Until::Reached {
                        at: (1900, -700),
                        within: 400,
                    },
                    before: 3,
                }],
            },
            Section {
                at: (1900, -700),
                face: (2300, 100),
                line: "Break the two targets below. If you hit the crossed one, you go back to the start of this part.",
                fails: &[Fail::Slow(420)],
                hints: &[],
            },
        ],
        measured: 640,
    },
    // **The Elementalist's fifth**: a place only her updraft crosses. The
    // yard's three metre top, and the five metre top 12 m past it, with the
    // floor between them the drop.
    Course {
        slug: "ride",
        name: "The ride",
        class: Class::Elementalist,
        line: "Press Space and the right button together to fly up and across the gap.",
        start: (-1000, -100),
        face: (0, 0),
        targets: &[
            // The pillar, and the updraft up onto the low top.
            of_wave(&[FLAME], -270, 40, 0, 0),
            of_wave(&[FLAME], -190, 40, -80, 0),
            of_wave(&[UPDRAFTED], 320, 40, -620, 0),
            // On the top: a ball. Then the updraft across, a gale from the top
            // of it.
            of_wave(&[WIND], 470, 300, -900, 0),
            of_wave(&[UPDRAFTED], 570, 700, -870, 1),
            of_wave(&[GALE], 1440, 610, -760, 1),
            // On the five metre top: a pillar; then down, a ball, and one to
            // leave be.
            of_wave(&[FLAME], 1900, 500, -700, 2),
            of_wave(&[WIND], 2720, 40, 320, 2),
            of_wave(&[Mark::WRONG], 2580, 40, 560, 2),
        ],
        sections: &[
            Section {
                at: (-1000, -100),
                face: (-300, 0),
                line: "Light a pillar with the middle button, then fly up onto the low top.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (1900, -700),
                line: "Fly across the gap and throw a gale at the top. If you fall or are too slow, you go back to the start of this part.",
                fails: &[Fail::Below(250), Fail::Slow(240)],
                hints: &[Hint {
                    name: "Run, then jump with the updraft",
                    inputs: &[
                        Glyph::Key("W"),
                        Glyph::Key("Space"),
                        Glyph::Click(Click::Right),
                    ],
                    until: Until::Reached {
                        at: (1900, -700),
                        within: 300,
                    },
                    before: 4,
                }],
            },
            Section {
                at: (1900, -700),
                face: (2700, 300),
                line: "Light a pillar, jump down and roll a ball. Leave the crossed one. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(200)],
                hints: &[],
            },
        ],
        measured: 684,
    },
    Course {
        slug: "climb",
        name: "The climb",
        class: Class::BloodMage,
        line: "Raise a spike with the middle button, stand on its pool, then press Space with the middle button to be thrown up.",
        start: (-1000, -100),
        face: (100, -400),
        targets: &[
            // A spike, and the rising spike out of its pool, up onto the top.
            of_wave(&[SPIKE], 290, 0, -670, 0),
            of_wave(&[RISEN], 150, 0, -620, 0),
            of_wave(&[SWEPT], 400, 300, -800, 0),
            // On the top: the floor bled, the spike out of it.
            Target {
                at: [440, 300, -870],
                wave: 1,
                ..bled(0, 0)
            },
            // Down and across: a sweep, a rising reap, and the scythe cast.
            of_wave(&[SWEPT], 1160, 40, -270, 2),
            of_wave(&[REAPED], 1480, 40, -140, 2),
            of_wave(&[CAST_OUT], 1960, 100, 0, 2),
        ],
        sections: &[
            Section {
                at: (-1000, -100),
                face: (100, -400),
                line: "Raise a spike with the middle button, stand on its pool, then press Space with the middle button to be thrown up.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (450, -900),
                line: "Sweep the top so it bleeds, then raise a spike from it. If you fall or are too slow, you go back to the start of this part.",
                fails: &[Fail::Below(250), Fail::Slow(330)],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (1100, -300),
                line: "Sweep, rise with Space and the right button, then hold it to cast. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(420)],
                hints: &[],
            },
        ],
        measured: 680,
    },
    Course {
        slug: "tower",
        name: "The tower",
        class: Class::ShadowReaver,
        line: "Use Space and the left button together to drive up onto the low top.",
        start: (-1000, -100),
        face: (100, -400),
        targets: &[
            // The drive, up onto the three metre top.
            of_wave(&[DRIVE], 300, 580, -900, 0),
            // On it: the tumble, the whirl in the air, then off the edge and
            // the dive.
            of_wave(&[TUMBLED], 430, 300, -1100, 1),
            of_wave(&[WHIRLED], 430, 480, -1100, 1),
            of_wave(&[DIVE], 750, 0, -1040, 1),
            // Across the floor: a blade thrown, the shadow sent and the dash
            // to it, then the drive up onto the five metre top.
            of_wave(&[THROWN], 1400, 40, -800, 2),
            of_wave(&[DRIVE], 1650, 660, -710, 2),
        ],
        sections: &[
            Section {
                at: (-1000, -100),
                face: (100, -400),
                line: "Use Space and the left button together to drive up onto the low top.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (900, -900),
                line: "Tumble, whirl in the air, then step off and dive. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(300)],
                hints: &[],
            },
            Section {
                at: (750, -1040),
                face: (1900, -700),
                line: "Throw a blade, dash to your shadow, then drive up the high top. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(300)],
                hints: &[Hint {
                    name: "Send your shadow, then dash to it",
                    inputs: &[
                        Glyph::Click(Click::Right),
                        Glyph::Then,
                        Glyph::Key("Shift"),
                        Glyph::Key("W"),
                    ],
                    until: Until::Reached {
                        at: (1610, -730),
                        within: 300,
                    },
                    before: 5,
                }],
            },
        ],
        measured: 438,
    },
    Course {
        slug: "span",
        name: "The span",
        class: Class::DualMage,
        line: "Jump and alternate the left and right buttons to hop up onto the low top.",
        start: (-1000, -100),
        face: (300, -500),
        targets: &[
            // Hop up onto the three metre top: dark, light, and one on it.
            of_wave(&[DARK], 300, 420, -700, 0),
            of_wave(&[LIGHT], 300, 520, -900, 0),
            of_wave(&[LIGHT], 500, 300, -900, 0),
            // Across: jump, hold the middle button and ride the chain over
            // the gap, then hop up the face of the five metre top.
            of_wave(&[RIDDEN], 1100, 450, -790, 1),
            of_wave(&[DARK], 1900, 550, -700, 1),
            // Down the far side: light, dark, and the lance for the last.
            of_wave(&[LIGHT], 2400, 40, -280, 2),
            of_wave(&[DARK], 2450, 40, -370, 2),
            of_wave(&[LANCED], 2800, 40, -120, 2),
        ],
        sections: &[
            Section {
                at: (-1000, -100),
                face: (300, -500),
                line: "Jump and alternate the left and right buttons to hop up onto the low top.",
                fails: &[],
                hints: &[Hint {
                    name: "Hop with the buttons in turn",
                    inputs: &[
                        Glyph::Click(Click::Left),
                        Glyph::Then,
                        Glyph::Click(Click::Right),
                    ],
                    until: Until::Reached {
                        at: (300, -900),
                        within: 300,
                    },
                    before: 0,
                }],
            },
            Section {
                at: (300, -900),
                face: (1900, -700),
                line: "Ride the chain across the gap, then hop up the high top. If you fall or are too slow, you go back to the start of this part.",
                fails: &[Fail::Below(60), Fail::Slow(330)],
                hints: &[
                    Hint {
                        name: "Jump, then ride the chain",
                        inputs: &[Glyph::Key("Space"), Glyph::Then, Glyph::Hold(Click::Middle)],
                        until: Until::Reached {
                            at: (1640, -720),
                            within: 300,
                        },
                        before: 3,
                    },
                    Hint {
                        name: "Hop with the buttons in turn",
                        inputs: &[
                            Glyph::Click(Click::Left),
                            Glyph::Then,
                            Glyph::Click(Click::Right),
                        ],
                        until: Until::Reached {
                            at: (1900, -700),
                            within: 300,
                        },
                        before: 4,
                    },
                ],
            },
            Section {
                at: (1900, -700),
                face: (2500, -300),
                line: "Hop down, then light, dark and the lance. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(330)],
                hints: &[],
            },
        ],
        measured: 639,
    },
    Course {
        slug: "dash_jump",
        name: "The dash jump",
        class: Class::ShadowReaver,
        line: "Use Space and the left button together to drive up onto the low top.",
        start: (-300, 1300),
        face: (300, -900),
        targets: &[
            // The drive, up onto the three metre top, then off it and the dive.
            of_wave(&[DRIVE], 300, 580, -900, 0),
            of_wave(&[DIVE], 750, 0, -1040, 1),
            // Across the floor: the shadow sent, its cut on the first post,
            // and the dash to it with a jump as you arrive, out to the far one.
            of_wave(&[BLADE], 1140, 40, -710, 2),
            of_wave(&[BLADE], 2830, 40, 770, 2),
        ],
        sections: &[
            Section {
                at: (-300, 1300),
                face: (300, -900),
                line: "Use Space and the left button together to drive up onto the low top.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (300, -900),
                face: (900, -900),
                line: "Step off the low top and press the left button in the air to dive.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (760, -1040),
                face: (2500, 450),
                line: "Send your shadow, throw a blade, then dash and jump as you arrive. If you are too slow, you go back to the start of this part.",
                fails: &[Fail::Slow(110)],
                hints: &[Hint {
                    name: "Dash to your shadow, then jump as you arrive",
                    inputs: &[
                        Glyph::Key("Shift"),
                        Glyph::Key("W"),
                        Glyph::Then,
                        Glyph::Key("Space"),
                    ],
                    until: Until::Reached {
                        at: (2600, 600),
                        within: 300,
                    },
                    before: 2,
                }],
            },
        ],
        measured: 400,
    },
    Course {
        slug: "finisher",
        name: "The finisher",
        class: Class::Champion,
        line: "Tap the left button twice, then hold it to finish with the sword.",
        start: (-2700, 0),
        face: (0, 0),
        targets: &[
            of_wave(&[Mark::of(Click::Left, Use::Third)], -1050, 40, 360, 0),
            of_wave(&[Mark::of(Click::Middle, Use::Third)], 450, 40, -390, 1),
            of_wave(&[Mark::of(Click::Right, Use::Third)], 2220, 175, 650, 2),
        ],
        sections: &[
            Section {
                at: (-2700, 0),
                face: (-1050, 360),
                line: "Tap the left button twice, then hold it to finish with the sword.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (-1100, 340),
                face: (450, -390),
                line: "Tap the middle button twice, then hold it to finish with the hammer.",
                fails: &[],
                hints: &[],
            },
            Section {
                at: (560, -90),
                face: (2220, 650),
                line: "Tap the right button twice, then hold it to finish with the spear.",
                fails: &[],
                hints: &[],
            },
        ],
        measured: 483,
    },
    Course {
        slug: "structure",
        name: "The structure jump",
        class: Class::Elementalist,
        line: "Look down, raise two stones and jump as they rise to land on the high top, then jump and lay a carpet of fire on the target.",
        start: (1950, 1275),
        face: (2400, 1275),
        // The high top (`arena::yard`, a tower 28 m high, x 21.5 to 25.4, z 10 to
        // 15.5) and a broad target on it, a few metres from where she lands.
        // Struck by fire laid from the air, which a stone raised from the floor
        // is not: a stone lands on the top of whatever is within its reach,
        // however high (`structure_top`, hunt).
        targets: &[Target {
            size: [160, 240],
            ..of_wave(&[CARPET], 2400, 2840, 1275, 0)
        }],
        sections: &[Section {
            at: (1950, 1275),
            face: (2400, 1275),
            line: "Look down, raise two stones and jump as they rise to land on the high top, then jump and lay a carpet of fire on the target.",
            fails: &[],
            hints: &[Hint {
                name: "Raise two stones, jump as they rise",
                inputs: &[
                    Glyph::Click(Click::Left),
                    Glyph::Then,
                    Glyph::Click(Click::Left),
                    Glyph::Then,
                    Glyph::Key("Space"),
                ],
                until: Until::Reached {
                    at: (2300, 1275),
                    within: 200,
                },
                before: 0,
            }],
        }],
        measured: 172,
    },
    Course {
        slug: "zip",
        name: "The zip",
        class: Class::BloodMage,
        line: "Hold the right button to cast the scythe at the far top, tap the left button to zip to it, then rake the post.",
        start: (300, -900),
        face: (1900, -700),
        targets: &[
            // Across the gap: the scythe cast at the far face, and a rake on
            // the top it hauls her up onto.
            of_wave(&[CAST_OUT], 1880, 500, -690, 0),
            of_wave(&[RAKE], 1980, 500, -640, 0),
            // Down and south: a sweep, then a rake.
            of_wave(&[SWEPT], 1900, 40, -150, 1),
            of_wave(&[RAKE], 1450, 40, 130, 1),
        ],
        sections: &[
            Section {
                at: (300, -900),
                face: (1900, -700),
                line: "Cast the scythe at the far top, zip to it and rake the post. If you fall, you go back to the start of this part.",
                fails: &[Fail::Below(200)],
                hints: &[
                    Hint {
                        name: "Cast the scythe, then tap the left button to zip",
                        inputs: &[
                            Glyph::Hold(Click::Right),
                            Glyph::Then,
                            Glyph::Click(Click::Left),
                        ],
                        until: Until::Reached {
                            at: (1650, -700),
                            within: 200,
                        },
                        before: 1,
                    },
                    Hint {
                        name: "Press Space as you arrive",
                        inputs: &[Glyph::Key("Space")],
                        until: Until::Reached {
                            at: (1900, -700),
                            within: 250,
                        },
                        before: 1,
                    },
                ],
            },
            Section {
                at: (1950, -700),
                face: (1900, -150),
                line: "Step off the top, sweep with the right button, then rake the post with the left.",
                fails: &[],
                hints: &[],
            },
        ],
        measured: 276,
    },
    Course {
        slug: "chain_jump",
        name: "The jump from the chain",
        class: Class::DualMage,
        line: "Jump and alternate the left and right buttons to hop up onto the low top.",
        start: (-1000, -100),
        face: (300, -500),
        targets: &[
            // Hop up onto the three metre top: dark, light, and one on it.
            of_wave(&[DARK], 300, 420, -700, 0),
            of_wave(&[LIGHT], 300, 520, -900, 0),
            of_wave(&[LIGHT], 500, 300, -900, 0),
            // Out over the far side: one hung in the air, past what a ride and
            // a plain jump reach.
            of_wave(&[DARK], 2750, 730, -1150, 1),
        ],
        sections: &[
            Section {
                at: (-1000, -100),
                face: (300, -500),
                line: "Jump and alternate the left and right buttons to hop up onto the low top.",
                fails: &[],
                hints: &[Hint {
                    name: "Hop with the buttons in turn",
                    inputs: &[
                        Glyph::Click(Click::Left),
                        Glyph::Then,
                        Glyph::Click(Click::Right),
                    ],
                    until: Until::Reached {
                        at: (300, -900),
                        within: 300,
                    },
                    before: 0,
                }],
            },
            Section {
                at: (300, -900),
                face: (2750, -1150),
                line: "Ride the chain, jump as you arrive, then strike the post in the air. If you fall, you go back to the start of this part.",
                fails: &[Fail::Below(200)],
                hints: &[Hint {
                    name: "Ride the chain, then jump as you arrive",
                    inputs: &[
                        Glyph::Hold(Click::Middle),
                        Glyph::Then,
                        Glyph::Window("Space", 12),
                    ],
                    until: Until::Broken(3),
                    before: 3,
                }],
            },
        ],
        measured: 343,
    },
    Course {
        slug: "first_cuts",
        name: "First cuts",
        class: Class::Recruit,
        line: "Break every target with the left button. For the high ones, hold jump, then click in the air.",
        start: (-2700, 0),
        face: (0, 0),
        // The script (`tests/first_cuts.rs`): a Recruit with the wreck's spear
        // walks A, hops at the low top's face and strikes B on it in the air
        // (a blow from the floor stops on the face), walks C and X, jumps and
        // strikes the hung D, walks E and jumps for the last, F. Legs heading
        // -47, +58, -55, +57, -67, +56 and -42 degrees off the yard's length:
        // a turn each way, never back.
        targets: &[
            one(&[STROKE], -2000, 0, -850),
            one(&[STROKE], -900, 150, 850),
            one(&[STROKE], -50, 0, -350),
            one(&[STROKE], 500, 0, 500),
            // Hung 5.0 m up: the spear's reach from the floor ends at 4.85
            // (`tests/first_cuts.rs`, `explore_the_lowest_unreachable_foot`:
            // 4.8 is struck, 4.9 is not), so this is the lowest a hung
            // target can go and still need the jump. It was 5.2 m.
            one(&[STROKE], 1000, 500, -700),
            one(&[STROKE], 1800, 0, 500),
            one(&[STROKE], 2700, 500, -300),
        ],
        sections: &[],
        measured: 764,
    },
    Course {
        slug: "up",
        name: "Up",
        class: Class::Recruit,
        line: "Break every target with the left button. Jump the fence, then climb the stone.",
        start: (-2700, 0),
        face: (0, 0),
        // The script (`tests/recruit_up.rs`): two on the floor of the yard, one
        // south and one north-east; then over the 1.2 m fence at the yard's
        // north side, a target struck in the air on the road beyond;
        // then the Span's first block (2.3 m) and its second (4.6 m), each
        // jumped onto, a target struck in the air over it. The course ends at
        // the foot of the Span, in sight of the decks it cannot yet cross
        // (`harrow::span`): nothing says so.
        targets: &[
            one(&[STROKE], -2000, 0, 1100),
            one(&[STROKE], -900, 0, -800),
            one(&[STROKE], -1500, 0, -2150),
            one(&[STROKE], -200, 230, -2600),
            one(&[STROKE], 200, 460, -2600),
        ],
        sections: &[],
        measured: 637,
    },
];
