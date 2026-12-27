//! **The challenge courses**, as tables (`crate::targets`): where each target
//! stands, how big, what breaks it and in which wave. Level data, in
//! centimetres, in the yard (`arena::yard`).

use crate::class::Class;
use crate::targets::{Click, Course, Fail, Mark, Section, Target, Use};

/// **The hunter's time** is the good scripted player's, this many hundredths
/// of it: slower, so that a second or third human try beats it.
pub const HUNTER_PERCENT: u32 = 150;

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

const fn heavy(x: i32, z: i32) -> Target {
    Target {
        at: [x, 0, z],
        size: [120, 150],
        marks: &[HAMMER],
        blows: 3,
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
const WHIRLED: Mark = Mark::of(Click::Right, Use::Air);

/// A tall one: seen over a wall.
const fn post(marks: &'static [Mark], x: i32, z: i32) -> Target {
    Target {
        at: [x, 40, z],
        size: [90, 250],
        marks,
        blows: 1,
        mend: 0,
        wave: 0,
    }
}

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

pub static COURSES: [Course; 23] = [
    Course {
        slug: "sword",
        name: "The sword",
        class: Class::Champion,
        line: "Jump, cut, cut, hold the third. Spear jump, cut. Jump, cut.",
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
        line: "Jump and hammer, hammer, hold the third. Spear jump, hammer. Hammer, then hold.",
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
        line: "Jab, lunge, hold the third. Spear jump, spear. Jab.",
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
        line: "Sword, sword, hammer. Spear jump, cut. Jab, lunge, hold. Spear jump, hammer.",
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
        line: "Left click: a cut that carries you. Jump first to dive; Space with it to drive up.",
        start: (-2500, 0),
        face: (0, 0),
        // The route: cut A, the cut's own dash on to B; send the shadow on,
        // dash to it, jump out of the dash and dive onto C; drive up to D;
        // shadow dash back the other side, cut E, cut on to F.
        targets: &[
            one(&[BLADE], -1900, 40, -100),
            one(&[BLADE], -1500, 40, 300),
            one(&[DIVE], 800, 0, 100),
            one(&[DRIVE], 1400, 320, -200),
            one(&[BLADE], -600, 40, -900),
            one(&[BLADE], -1700, 40, -800),
        ],
        sections: &[],
        measured: 459,
    },
    Course {
        slug: "tumble",
        name: "The blades",
        class: Class::ShadowReaver,
        line: "Middle click throws. Space and middle click tumbles: up to the high ones.",
        start: (-2500, 0),
        face: (0, 0),
        // The route: throw at A; dash the length of the yard and tumble over
        // B and C; dash back for the fan at D and the last tumble at E.
        targets: &[
            one(&[THROWN], -1900, 40, 200),
            one(&[TUMBLED], 500, 250, 0),
            one(&[TUMBLED], 2200, 300, 300),
            one(&[THROWN_AIR], -400, 40, -200),
            one(&[TUMBLED], -2200, 350, -200),
        ],
        sections: &[],
        measured: 438,
    },
    Course {
        slug: "shadow",
        name: "The shadow",
        class: Class::ShadowReaver,
        line: "Right click sends your shadow: it cuts when you cut. Jump and right click: it whirls.",
        start: (-2500, 0),
        face: (0, 0),
        // The route: send the shadow and whirl at A; dash to it, on to B
        // behind the first wall, cut from the shadow; dash the length of the
        // yard to whirl C; dash home to D.
        targets: &[
            one(&[WHIRLED], -1700, 40, -100),
            post(&[BLADE], -340, -500),
            post(&[BLADE], -340, -700),
            one(&[WHIRLED], 1800, 40, 300),
            one(&[WHIRLED], -600, 40, 900),
        ],
        sections: &[],
        measured: 384,
    },
    Course {
        slug: "mark_and_cut",
        name: "Mark, then cut",
        class: Class::ShadowReaver,
        line: "Two blades (middle click), then the cut (left click). Do not stop.",
        start: (-2500, 0),
        face: (0, 0),
        // The route: two blades and the cut at A; shadow dash and jump the
        // length of the yard to B; the same back to C; and again to D.
        targets: &[
            marked(-1900, 200),
            marked(900, 0),
            marked(-1800, -200),
            marked(1500, 200),
        ],
        sections: &[],
        measured: 481,
    },
    Course {
        slug: "dark",
        name: "Dark",
        class: Class::DualMage,
        line: "Left click: dark. It hops you the way you are walking: do not stop.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[DARK], -1700, 40, -150),
            one(&[DARK], -1250, 40, 250),
            one(&[DARK], -800, 40, -200),
            one(&[DARK], -350, 40, 200),
            one(&[DARK], 100, 260, -100),
            one(&[DARK], 600, 40, 100),
        ],
        sections: &[],
        measured: 300,
    },
    Course {
        slug: "light",
        name: "Light",
        class: Class::DualMage,
        line: "Right click: light. Two that land fill the bar; then hold it for the lance.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[LIGHT], -1600, 40, 350),
            one(&[LIGHT], -1000, 40, -400),
            Target {
                wave: 1,
                ..one(&[LANCED], -300, 40, 100)
            },
            Target {
                wave: 1,
                ..one(&[LANCED], -50, 40, 100)
            },
            Target {
                wave: 1,
                ..one(&[LANCED], 200, 40, 100)
            },
        ],
        sections: &[],
        measured: 168,
    },
    Course {
        slug: "chain",
        name: "The chain",
        class: Class::DualMage,
        line: "Middle click: the chain. Hold it, and ride it to the far one.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[CHAINED], -1500, 40, 0),
            one(&[CHAINED], -1000, 40, 300),
            one(&[RIDDEN], -100, 40, -200),
            one(&[CHAINED], 200, 250, 200),
            one(&[RIDDEN], 1100, 40, 100),
        ],
        sections: &[],
        measured: 300,
    },
    Course {
        slug: "both_hands",
        name: "Both hands",
        class: Class::DualMage,
        line: "Left, then right, by turns: her two bars stay level by themselves.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            both(&[DARK, LIGHT], -1700, -150),
            both(&[LIGHT, DARK], -1100, 250),
            both(&[DARK, LIGHT], -500, -200),
            both(&[LIGHT, DARK], 100, 150),
        ],
        sections: &[],
        measured: 318,
    },
    Course {
        slug: "stone",
        name: "Stone",
        class: Class::Elementalist,
        line: "Left click the floor under it. Hold, and the stone races where you look.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[STONE], -1700, 40, -200),
            one(&[STONE], -1300, 40, 250),
            one(&[RACED], -700, 40, 0),
            one(&[RACED], -500, 40, 0),
            one(&[RACED], -300, 40, 0),
            one(&[STONE], 300, 40, 150),
        ],
        sections: &[],
        measured: 299,
    },
    Course {
        slug: "fire",
        name: "Fire",
        class: Class::Elementalist,
        line: "Middle click: fire where you look. Jump first for a carpet of it.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[FLAME], -1600, 40, -200),
            one(&[FLAME], -1150, 40, 300),
            one(&[FLAME], -700, 40, -150),
            one(&[CARPET], -200, 200, 150),
            one(&[FLAME], 400, 40, -100),
        ],
        sections: &[],
        measured: 301,
    },
    Course {
        slug: "wind",
        name: "Wind",
        class: Class::Elementalist,
        line: "Right click rolls a ball of wind: hold to grow it. In the air, a gale.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[WIND], -1700, 40, 0),
            one(&[WIND], -1200, 40, 250),
            one(&[GALE], -700, 150, -200),
            one(&[WIND], -100, 40, -100),
            one(&[WIND], 150, 40, -100),
        ],
        sections: &[],
        measured: 315,
    },
    Course {
        slug: "wildfire",
        name: "Wind through fire",
        class: Class::Elementalist,
        line: "Light a fire (middle), then blow through it (right): these want burning wind.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[BURNING], -1600, 80, 0),
            one(&[BURNING], -1000, 80, 300),
            one(&[BURNING], -400, 80, -250),
            one(&[BURNING], 200, 80, 100),
        ],
        sections: &[],
        measured: 544,
    },
    Course {
        slug: "claw",
        name: "The red hand",
        class: Class::BloodMage,
        line: "Left click: rake. Hold it: the longer, the further the claw lands.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[RAKE], -1700, 40, -150),
            one(&[RAKE], -1250, 40, 250),
            one(&[CLAWED], -300, 40, -100),
            one(&[RAKE], 100, 40, 200),
            one(&[CLAWED], 1000, 40, 0),
        ],
        sections: &[],
        measured: 364,
    },
    Course {
        slug: "spike",
        name: "The spike",
        class: Class::BloodMage,
        line: "Middle click raises a spike. Space and middle click throws you up on one.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[SPIKE], -1700, 0, -150),
            one(&[SPIKE], -1250, 0, 250),
            one(&[RISEN], -700, 0, -100),
            one(&[SPIKE], -100, 0, 200),
            one(&[RISEN], 500, 0, -100),
            one(&[SPIKE], 1100, 0, 200),
        ],
        sections: &[],
        measured: 438,
    },
    Course {
        slug: "scythe",
        name: "The scythe",
        class: Class::BloodMage,
        line: "Right click sweeps; hold it to throw the blade. Space with it reaps upward.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            one(&[SWEPT], -1600, 40, -130),
            one(&[SWEPT], -1520, 40, 0),
            one(&[SWEPT], -1600, 40, 130),
            one(&[CAST_OUT], -500, 100, 250),
            one(&[REAPED], 0, 200, -100),
            one(&[CAST_OUT], 1100, 100, 0),
        ],
        sections: &[],
        measured: 334,
    },
    Course {
        slug: "bleed_and_spike",
        name: "Bleed, then spike",
        class: Class::BloodMage,
        line: "Sweep it (right click) so the floor bleeds, then the spike out of it (middle).",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            bled(-300, -200),
            bled(-1700, -200),
            bled(400, 100),
            bled(-1000, 250),
        ],
        sections: &[],
        measured: 510,
    },
    // **The hard one**: the beat, the right weapon for each thing, and no
    // stopping. Each section runs out from its first blow, and sends you back
    // to where it began.
    Course {
        slug: "trial",
        name: "The trial",
        class: Class::Champion,
        line: "Each part runs out from its first blow. Keep hitting.",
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
                line: "The beat: press again as the bar reaches the gold.",
                fails: &[Fail::Slow(360)],
            },
            Section {
                at: (-990, 550),
                face: (-140, 60),
                line: "The right weapon for each. Leave the crossed one.",
                fails: &[Fail::Slow(350)],
            },
            Section {
                at: (1770, -260),
                face: (2210, 750),
                line: "Three in one go, then one slam for all five.",
                fails: &[Fail::Slow(220)],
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
        line: "Each part runs out from its first blow. Keep hitting.",
        start: (-2300, 0),
        face: (0, 0),
        targets: &[
            // Cuts out of each other: two on the floor, a dive, a drive.
            one(&[BLADE], -1750, 40, -150),
            one(&[BLADE], -1350, 40, 200),
            one(&[DIVE], -950, 0, -100),
            one(&[DRIVE], -600, 320, 100),
            // The shadow's: two behind the wall, one to whirl, and beside it
            // one that must not be cut.
            then_in(1, post(&[BLADE], -340, -600)),
            then_in(1, post(&[BLADE], -340, -850)),
            then_in(1, one(&[WHIRLED], -100, 40, -330)),
            then_in(1, one(&[Mark::WRONG], -100, 40, -60)),
            // Mark, mark, cut: twice, and up to a high one with the tumble.
            then_in(2, marked(450, 150)),
            then_in(2, marked(850, -250)),
            then_in(2, one(&[TUMBLED], 1250, 350, 0)),
        ],
        sections: &[
            Section {
                at: (-2300, 0),
                face: (-1750, -150),
                line: "Cut, cut, dive, drive: each one carries you to the next.",
                fails: &[Fail::Slow(270)],
            },
            Section {
                at: (-900, -200),
                face: (-340, -700),
                line: "Send your shadow behind the wall. Leave the crossed one.",
                fails: &[Fail::Slow(330)],
            },
            Section {
                at: (100, 0),
                face: (450, 150),
                line: "Two blades, then the cut. Then tumble up.",
                fails: &[Fail::Slow(390)],
            },
        ],
        measured: 539,
    },
    // **The Champion's fifth**: a place only his own movement crosses. The
    // yard's own tops, 12 m apart, with the floor between them the drop.
    Course {
        slug: "crossing",
        name: "The crossing",
        class: Class::Champion,
        line: "Jump up. Spear jump across the gap: the floor sends you back.",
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
                line: "Cut, cut, then up on the low top.",
                fails: &[],
            },
            Section {
                at: (300, -900),
                face: (1900, -700),
                line: "Only the spear jump crosses. The floor sends you back.",
                fails: &[Fail::Below(150)],
            },
            Section {
                at: (1900, -700),
                face: (2300, 100),
                line: "Down the far side. Leave the crossed one.",
                fails: &[Fail::Slow(420)],
            },
        ],
        measured: 640,
    },
];
