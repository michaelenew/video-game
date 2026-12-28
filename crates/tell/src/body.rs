//! A creature's plan read back as proportions against real animals.
//!
//! The body sister of the narrator (exploration 0047, section 2). It builds the
//! creature's body (`breed::build::body`, standing as its posture says), measures
//! it as ratios, and says in plain sentences which of five real animals each
//! ratio is nearest and what that plan means for how it moves. No model: the same
//! genome gives the same text, byte for byte.
//!
//! Two public functions: [`tell_body`] for a genome, and [`tell_kind`] for a name
//! or a seed (`Ridgeback`, `33:5`). Floats are fine here; this crate is outside
//! the simulation.

use sim::breed::build::{self, Body};
use sim::breed::search::{self, Config};
use sim::breed::{Genome, Role, Stance, Station, archetypes};
use sim::fixed::Fx;

// ---------------------------------------------------------------------------
// The table of real animals
// ---------------------------------------------------------------------------

/// The eight ratios a plan is read as, in the order of [`Animal::ranges`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ratio {
    /// Top of the head over the shoulder (withers) height.
    HeadOverShoulder,
    /// Neck's angle off level, degrees, positive above.
    NeckAngle,
    /// Neck length over the torso's length.
    NeckOverTorso,
    /// Front leg length over the torso's length.
    FrontLimb,
    /// Rear leg length over the torso's length.
    RearLimb,
    /// Where the weight sits along the body: nose is 0, rump is 1.
    WeightAlong,
    /// The weight's height over the shoulder height.
    WeightHeight,
    /// Tail length over the torso's length.
    Tail,
}

const RATIOS: [Ratio; 8] = [
    Ratio::HeadOverShoulder,
    Ratio::NeckAngle,
    Ratio::NeckOverTorso,
    Ratio::FrontLimb,
    Ratio::RearLimb,
    Ratio::WeightAlong,
    Ratio::WeightHeight,
    Ratio::Tail,
];

impl Ratio {
    fn index(self) -> usize {
        RATIOS.iter().position(|r| *r == self).unwrap_or(0)
    }

    /// How far apart two readings of this ratio must be to count as clearly
    /// different, so that a distance in degrees and one in ratios compare.
    fn scale(self) -> f64 {
        match self {
            Ratio::HeadOverShoulder => 0.5,
            Ratio::NeckAngle => 30.0,
            Ratio::NeckOverTorso => 0.4,
            Ratio::FrontLimb | Ratio::RearLimb => 0.4,
            Ratio::WeightAlong => 0.15,
            Ratio::WeightHeight => 0.2,
            Ratio::Tail => 0.4,
        }
    }
}

/// One real animal's plan: what it is, how that plan moves, and a range for
/// each of the eight ratios.
pub struct Animal {
    /// The kind of animal, as the report names it.
    pub kind: &'static str,
    /// Real animals the row stands for.
    pub examples: &'static str,
    /// Legs it walks on.
    pub legs: usize,
    /// One line on how that plan moves.
    pub moves: &'static str,
    /// Low and high for each ratio, in the order of [`RATIOS`].
    pub ranges: [(f64, f64); 8],
}

/// **The five real animals, as ratios. Every figure is APPROXIMATE**: rounded from
/// memory of ordinary adults (field guides and zoo fact sheets, not a measurement
/// of any one animal), widened to a range so that a species and its cousins fit,
/// and meant to be changed by the owner. Edit a row and the report follows.
///
/// How each ratio is read, the same for the animals and for a creature:
/// - head over shoulder: top of the head standing normally, over the height of
///   the top of the shoulders (the withers; the back, for a bird);
/// - neck angle: the line from the base of the neck to the head, off level, in
///   degrees, positive above (bison carry the head level to a little below the
///   back; a deer's neck is steep; an ostrich's close to upright);
/// - neck over torso: the neck's length over the length of the trunk (shoulder
///   to hip);
/// - front and rear limb: the leg's length from the body to the ground over the
///   same trunk length;
/// - weight along: the mass centre's distance from the nose over nose-to-rump
///   length, tail left out of the length (the heavy front of a bison puts it
///   near 0.4);
/// - weight height: the mass centre's height over the shoulder height;
/// - tail: its length over the trunk's.
pub const ANIMALS: [Animal; 5] = [
    // Bison; a rhinoceros carries its head about as low, a triceratops level.
    // Shoulder about 1.8 m, trunk about 1.7 m, head hangs to the shoulder's height
    // or under it, short thick neck, legs a little over half the trunk, tail a
    // short tuft.
    Animal {
        kind: "charger",
        examples: "bison, rhinoceros, triceratops",
        legs: 4,
        moves: "it charges on a straight line with the head low and the weight forward, \
                and it turns wide",
        ranges: [
            (0.70, 1.00), // head over shoulder
            (-10.0, 0.0), // neck angle
            (0.20, 0.45), // neck over torso
            (0.50, 0.80), // front limb over torso
            (0.50, 0.80), // rear limb over torso
            (0.35, 0.48), // weight along
            (0.55, 0.75), // weight height over shoulder
            (0.15, 0.40), // tail over torso
        ],
    },
    // Wolf, and the big cats. Shoulder 0.7 to 0.9 m, trunk 0.7 to 1.0 m, head
    // about level with the back, a tail from half the trunk (wolf) to the
    // whole of it (lion, leopard).
    Animal {
        kind: "stalker",
        examples: "wolf, big cat",
        legs: 4,
        moves: "it stalks low and quiet, springs from the hindquarters and turns tightly",
        ranges: [
            (0.90, 1.25), // head over shoulder
            (0.0, 30.0),  // neck angle
            (0.25, 0.45), // neck over torso
            (0.55, 0.85), // front limb over torso
            (0.55, 0.85), // rear limb over torso
            (0.38, 0.50), // weight along
            (0.55, 0.75), // weight height over shoulder
            (0.50, 1.10), // tail over torso
        ],
    },
    // Deer (a white-tailed or red deer). Shoulder about 1.0 m, trunk about
    // 0.9 m, head carried well above the back on a steep neck, long thin legs,
    // a short tail.
    Animal {
        kind: "grazer",
        examples: "deer",
        legs: 4,
        moves: "its head is up to watch and its long legs are for running: it bounds away \
                rather than fights",
        ranges: [
            (1.30, 1.65), // head over shoulder
            (30.0, 55.0), // neck angle
            (0.45, 0.70), // neck over torso
            (0.85, 1.15), // front limb over torso
            (0.90, 1.25), // rear limb over torso
            (0.38, 0.50), // weight along
            (0.70, 0.90), // weight height over shoulder
            (0.10, 0.30), // tail over torso
        ],
    },
    // A lizard or a crocodile. Shoulder 0.2 to 0.5 m high, the head about level
    // with it, a trunk of 0.8 to 1.5 m, legs sprawled out to the side so that
    // their length over the trunk is short, a tail about as long as the trunk.
    Animal {
        kind: "sprawler",
        examples: "lizard, crocodile",
        legs: 4,
        moves: "it is low and sprawled: a short fast scuttle, hard to knock over and \
                poor at jumping, with the tail doing the steering",
        ranges: [
            (0.85, 1.35), // head over shoulder
            (-5.0, 15.0), // neck angle
            (0.05, 0.25), // neck over torso
            (0.15, 0.40), // front limb over torso
            (0.15, 0.45), // rear limb over torso
            (0.45, 0.60), // weight along
            (0.40, 0.70), // weight height over shoulder
            (0.90, 1.50), // tail over torso
        ],
    },
    // A running bird: ostrich, emu (a heron has the same neck on a smaller
    // body). Back about 1.2 to 1.4 m, head 1.7 to 2.4 m, an upright neck as
    // long as the trunk or longer, legs about twice the trunk, a small tail.
    Animal {
        kind: "runner",
        examples: "ostrich, emu",
        legs: 2,
        moves: "it stands on two long legs under a high head: a fast upright runner \
                that turns while running and kicks forward",
        ranges: [
            (1.60, 2.10), // head over shoulder
            (60.0, 90.0), // neck angle
            (1.00, 1.70), // neck over torso
            (1.40, 2.20), // front limb over torso (a bird's legs are its only pair)
            (1.40, 2.20), // rear limb over torso
            (0.45, 0.65), // weight along
            (0.75, 0.95), // weight height over shoulder
            (0.10, 0.30), // tail over torso
        ],
    },
];

// ---------------------------------------------------------------------------
// Measuring a body
// ---------------------------------------------------------------------------

/// What a plan measures as, before it is compared with anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    /// Walking legs, counted off the built body.
    pub legs: usize,
    pub stance: Stance,
    /// Nose to rump of the trunk, tail left out, metres.
    pub length: f64,
    /// Top of the shoulders, metres.
    pub shoulder: f64,
    /// Top of the head, metres.
    pub head: f64,
    /// The neck's angle above level, degrees; none for a head that is the front
    /// of the body.
    pub neck_angle: Option<f64>,
    pub head_over_shoulder: f64,
    pub neck_over_torso: Option<f64>,
    /// Front and rear leg length over the trunk's, where that pair walks.
    pub front_limb: Option<f64>,
    pub rear_limb: Option<f64>,
    /// Nose is 0 and rump is 1.
    pub weight_along: f64,
    pub weight_height: f64,
    pub tail_over_torso: f64,
    /// Top of the head less top of the shoulders, metres.
    pub head_rise: f64,
    /// The head box's own pitch off level, degrees, positive above.
    pub head_pitch: Option<f64>,
    /// Shoulder height over hip height.
    pub shoulder_over_hips: f64,
    /// What the skeleton says of the front and of the hind leg.
    pub front_leg: Option<LegBuild>,
    pub hind_leg: Option<LegBuild>,
    /// The kinds of move the genome's plan gives it.
    pub moves: Vec<String>,
}

/// One leg's build, read off the skeleton's bones and the leg's box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LegBuild {
    /// Hip to knee, metres: the near segment.
    pub near: f64,
    /// Knee to foot, metres: the far segment.
    pub far: f64,
    /// The thickness of the leg's box over the near segment's length.
    pub thickness: f64,
}

impl LegBuild {
    /// Far segment over near: above one is a leg that looks built to run.
    pub fn far_over_near(&self) -> f64 {
        self.far / self.near.max(0.01)
    }

    /// The near segment over the far, the lever the elbow works against the
    /// forearm: the notes' stand-in for an elbow lever, which the skeleton
    /// has no joint for.
    pub fn lever(&self) -> f64 {
        self.near / self.far.max(0.01)
    }
}

fn m(x: Fx) -> f64 {
    x.raw() as f64 / 65536.0
}

/// Off level, in degrees, of a rise over a run (run forward positive).
pub fn angle_off_level(run: f64, rise: f64) -> f64 {
    rise.atan2(run).to_degrees()
}

/// Is this part of the trunk: the boxes the legs, neck and tail hang off?
fn trunk_part(name: &str) -> bool {
    matches!(
        name,
        "haunch" | "barrel" | "shoulders" | "thorax" | "abdomen"
    )
}

/// The lowest and highest of one axis over every corner of some parts.
fn extent(body: &Body, parts: &[usize], axis: impl Fn(&sim::V3) -> Fx) -> Option<(f64, f64)> {
    let mut out: Option<(f64, f64)> = None;
    for &i in parts {
        for c in body.corners(i) {
            let v = m(axis(&c));
            out = Some(match out {
                None => (v, v),
                Some((lo, hi)) => (lo.min(v), hi.max(v)),
            });
        }
    }
    out
}

fn named(body: &Body, names: &[&str]) -> Vec<usize> {
    (0..body.part_count)
        .filter(|&i| names.contains(&body.parts[i].name))
        .collect()
}

/// Measure a genome's plan from the body it builds.
pub fn measure(g: &Genome) -> Plan {
    let body = build::body(g);
    let p = build::proportions(g);
    let trunk: Vec<usize> = (0..body.part_count)
        .filter(|&i| trunk_part(body.parts[i].name))
        .collect();
    let (rump, front) = extent(&body, &trunk, |c| c.x).unwrap_or((0.0, 0.0));
    let torso = (front - rump).max(0.01);
    // The shoulder: the top of the "shoulders" box, or of the thorax, or the
    // highest of the trunk when it has neither.
    let shoulders = {
        let s = named(&body, &["shoulders"]);
        if s.is_empty() {
            let t = named(&body, &["thorax"]);
            if t.is_empty() { trunk.clone() } else { t }
        } else {
            s
        }
    };
    let shoulder = extent(&body, &shoulders, |c| c.y).map_or(m(body.top()), |e| e.1);
    let heads = named(&body, &["head"]);
    let head = extent(&body, &heads, |c| c.y).map_or(shoulder, |e| e.1);
    // The nose: the furthest forward of the head and the jaw.
    let faces = named(&body, &["head", "jaw"]);
    let nose = extent(&body, &faces, |c| c.x).map_or(front, |e| e.1);
    let length = (nose - rump).max(0.01);
    // The neck's angle: from the first neck box's centre to the head's.
    let necks = named(&body, &["neck"]);
    let neck_angle = match (necks.first(), heads.first()) {
        (Some(&n), Some(&h)) => {
            let (a, b) = (body.centre(n), body.centre(h));
            Some(angle_off_level(m(b.x) - m(a.x), m(b.y) - m(a.y)))
        }
        _ => None,
    };
    let neck_over_torso = (!necks.is_empty()).then(|| m(p.neck_len) / torso);
    let leg = |s: Station| {
        g.pair(s)
            .filter(|l| l.role.grounded() && l.role != Role::Wing)
            .map(|_| m(p.limb[s.index()]) / torso)
    };
    // The weight: every box's volume at its centre, the tail's and the legs'
    // boxes included.
    let (mut sum_x, mut sum_y, mut total) = (0.0, 0.0, 0.0);
    for i in 0..body.part_count {
        let s = body.parts[i].shape;
        let v = m(s.max.x.sub(s.min.x)).abs()
            * m(s.max.y.sub(s.min.y)).abs()
            * m(s.max.z.sub(s.min.z)).abs();
        let c = body.centre(i);
        sum_x += m(c.x) * v;
        sum_y += m(c.y) * v;
        total += v;
    }
    let (com_x, com_y) = if total > 0.0 {
        (sum_x / total, sum_y / total)
    } else {
        (rump, shoulder / 2.0)
    };
    let len3 = |v: &sim::V3| (m(v.x).powi(2) + m(v.y).powi(2) + m(v.z).powi(2)).sqrt();
    let leg_build = |front: bool| {
        body.legs[..body.leg_count]
            .iter()
            .find(|l| l.front == front && l.knee + 1 < body.bone_count)
            .map(|l| {
                let near = len3(&body.bones[l.knee].rest);
                let shape = body.parts[l.upper].shape;
                LegBuild {
                    near,
                    far: len3(&body.bones[l.knee + 1].rest),
                    thickness: m(shape.max.y.sub(shape.min.y)).abs() / near.max(0.01),
                }
            })
    };
    let head_pitch = heads.first().map(|&h| {
        let ax = body.axes[h];
        angle_off_level(m(ax.x).hypot(m(ax.z)), m(ax.y))
    });
    let moves: Vec<String> = build::moves(g)
        .iter()
        .map(|s| format!("{:?}", s.kind))
        .collect();
    Plan {
        legs: body.leg_count,
        stance: g.stance,
        length,
        shoulder,
        head,
        neck_angle,
        head_over_shoulder: head / shoulder.max(0.01),
        neck_over_torso,
        front_limb: leg(Station::Fore),
        rear_limb: leg(Station::Hind),
        weight_along: (nose - com_x) / length,
        weight_height: com_y / shoulder.max(0.01),
        tail_over_torso: m(p.tail_len) / torso,
        head_rise: head - shoulder,
        head_pitch,
        shoulder_over_hips: shoulder / m(body.hips).max(0.01),
        front_leg: leg_build(true),
        hind_leg: leg_build(false),
        moves,
    }
}

// ---------------------------------------------------------------------------
// Comparing it
// ---------------------------------------------------------------------------

/// How far a reading is outside a range (zero inside it).
fn outside(v: f64, (lo, hi): (f64, f64)) -> f64 {
    if v < lo {
        lo - v
    } else if v > hi {
        v - hi
    } else {
        0.0
    }
}

/// The animal a reading is nearest, by distance from its range in the ratio's
/// own scale; the first listed wins a tie.
pub fn nearest(ratio: Ratio, v: f64) -> usize {
    let mut best = (0, f64::MAX);
    for (i, a) in ANIMALS.iter().enumerate() {
        let d = outside(v, a.ranges[ratio.index()]) / ratio.scale();
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// The lowest and highest of a ratio over the whole table.
pub fn table_span(ratio: Ratio) -> (f64, f64) {
    ANIMALS
        .iter()
        .map(|a| a.ranges[ratio.index()])
        .fold((f64::MAX, f64::MIN), |(lo, hi), (l, h)| {
            (lo.min(l), hi.max(h))
        })
}

fn degrees(range: (f64, f64)) -> String {
    let (lo, hi) = range;
    if hi <= 0.0 && hi.abs() < 0.5 {
        format!("level to {:.0} degrees down", -lo)
    } else if hi <= 0.0 {
        format!("{:.0} to {:.0} degrees down", -hi, -lo)
    } else if lo >= 0.0 && lo.abs() < 0.5 {
        format!("level to {hi:.0} degrees up")
    } else if lo >= 0.0 {
        format!("{lo:.0} to {hi:.0} degrees up")
    } else if hi.abs() < 0.5 {
        format!("level to {:.0} degrees down", -lo)
    } else {
        format!("{:.0} degrees down to {hi:.0} up", -lo)
    }
}

fn range_text(ratio: Ratio, (lo, hi): (f64, f64)) -> String {
    if ratio == Ratio::NeckAngle {
        degrees((lo, hi))
    } else {
        format!("{lo:.2} to {hi:.2}")
    }
}

/// A reading this close outside a range's edge is on the edge, said as inside.
const EDGE: f64 = 0.005;

/// How the report grades a reading outside the range it is compared with. A
/// reading outside by no more than a quarter of the range's width plus a pad
/// (5 degrees, or 0.05 of a ratio) is "a little" high or low; up to three times
/// that is "clearly too"; beyond is "far too". One constant for the rule, so it
/// is changed in one place. It grades the wording only: the thresholds that
/// decide whether a reading is flagged at all, and the table, are unchanged.
const GRADE_WIDTH_SHARE: f64 = 0.25;
/// Each grade's reach is this many times the one before ("a little", then three
/// times that is "clearly", beyond is "far").
const GRADE_STEP: f64 = 3.0;
/// The pad of the grading rule, in degrees, for an angle.
const GRADE_PAD_DEGREES: f64 = 5.0;
/// The pad of the grading rule, for a ratio.
const GRADE_PAD_RATIO: f64 = 0.05;

/// How far outside its range a reading is, in words.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Grade {
    Little,
    Clearly,
    Far,
}

impl Grade {
    /// The grade of a reading `excess` outside a range `width` wide.
    fn of(excess: f64, width: f64, pad: f64) -> Grade {
        let little = GRADE_WIDTH_SHARE * width + pad;
        if excess <= little {
            Grade::Little
        } else if excess <= little * GRADE_STEP {
            Grade::Clearly
        } else {
            Grade::Far
        }
    }

    /// "far too high", "clearly too high" or "a little high" (or low).
    fn phrase(self, way: &str) -> String {
        match self {
            Grade::Little => format!("a little {way}"),
            Grade::Clearly => format!("clearly too {way}"),
            Grade::Far => format!("far too {way}"),
        }
    }
}

/// The grade of a neck angle against a range, in degrees; none inside it.
fn neck_grade(v: f64, range: (f64, f64)) -> Option<(Grade, bool)> {
    let e = outside(v, range);
    (e > 0.0).then(|| {
        (
            Grade::of(e, range.1 - range.0, GRADE_PAD_DEGREES),
            v > range.1,
        )
    })
}

/// The grade of a head's metres over the shoulder top against a ratio range of
/// head over shoulder, for a shoulder `shoulder` m high.
fn rise_grade(rise: f64, shoulder: f64, range: (f64, f64)) -> Option<(Grade, bool)> {
    let v = 1.0 + rise / shoulder.max(0.01);
    let e = outside(v, range);
    (e > 0.0).then(|| {
        (
            Grade::of(e, range.1 - range.0, GRADE_PAD_RATIO),
            v > range.1,
        )
    })
}

/// How a reading stands against the nearest animal's range, and against the
/// whole table: "inside its range", "0.30 over it", "higher than any of the five".
fn standing(ratio: Ratio, v: f64, i: usize) -> String {
    let r = ANIMALS[i].ranges[ratio.index()];
    let (lo, hi) = table_span(ratio);
    // An angle is said as "10 degrees below level"; a ratio as a number.
    let said = |d: f64| {
        if ratio != Ratio::NeckAngle {
            format!("{d:.2}")
        } else if d < -0.5 {
            format!("{:.0} degrees below level", -d)
        } else {
            format!("{d:.0} degrees above level")
        }
    };
    let by = |d: f64| {
        if ratio == Ratio::NeckAngle {
            format!("{d:.0} degrees")
        } else {
            format!("{d:.2}")
        }
    };
    if v > hi {
        format!("higher than any of the five (the highest is {})", said(hi))
    } else if v < lo {
        format!("lower than any of the five (the lowest is {})", said(lo))
    } else if v > r.1 + EDGE {
        format!("{} over its range", by(v - r.1))
    } else if v < r.0 - EDGE {
        format!("{} under its range", by(r.0 - v))
    } else {
        "inside its range".to_string()
    }
}

/// The body type a plan's stance and legs say it is, before any ratio is read:
/// the animal whose way of standing it shares.
fn body_type(plan: &Plan) -> usize {
    if plan.legs <= 2 || plan.stance == Stance::Upright {
        4
    } else if plan.stance == Stance::Lowslung {
        3
    } else {
        0
    }
}

fn legs_word(n: usize) -> String {
    match n {
        0 => "no".to_string(),
        1 => "one".to_string(),
        2 => "two".to_string(),
        3 => "three".to_string(),
        4 => "four".to_string(),
        5 => "five".to_string(),
        6 => "six".to_string(),
        8 => "eight".to_string(),
        n => n.to_string(),
    }
}

/// One line for a ratio: the reading, the nearest animal, where it stands.
fn ratio_line(label: &str, ratio: Ratio, v: f64, shown: &str) -> (usize, String) {
    let i = nearest(ratio, v);
    let a = &ANIMALS[i];
    (
        i,
        format!(
            "{label} {shown}: nearest the {} ({}, {}), {}.",
            a.kind,
            a.examples,
            range_text(ratio, a.ranges[ratio.index()]),
            standing(ratio, v, i)
        ),
    )
}

/// **How the build is read into promises. Every figure is APPROXIMATE**, like
/// the table of animals: a rounded rule of thumb from comparative anatomy
/// (feel-and-engagement, "one creature's body": far limb segments long against
/// near ones look built to run; bones thick against their length bear weight
/// or dig; a long elbow lever is a digger's or a heavy forelimb blow; a high
/// shoulder over the hip is a heavy head carried low), meant to be edited.
pub struct BuildRules {
    /// Far segment over near, at or above which a leg looks built to run.
    pub runner_far_over_near: f64,
    /// Leg thickness over its near segment, at or above which it is a pillar.
    pub pillar_thickness: f64,
    /// Leg thickness over its near segment, at or under which it is slender.
    pub slender_thickness: f64,
    /// Near over far on the fore leg, at or above which the lever is long.
    pub long_lever: f64,
    /// Shoulder over hip height at or above which the front is high.
    pub front_high: f64,
    /// ... and at or under which the rump is.
    pub rump_high: f64,
    /// Weight along the body (nose 0) at or under which it sits forward.
    pub front_heavy: f64,
}

pub const BUILD: BuildRules = BuildRules {
    runner_far_over_near: 1.05,
    pillar_thickness: 0.28,
    slender_thickness: 0.2,
    long_lever: 1.2,
    front_high: 1.1,
    rump_high: 0.9,
    front_heavy: 0.45,
};

/// What the body promises, each with the figure that says so.
pub fn promises(plan: &Plan) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let legs: Vec<(&str, LegBuild)> = [("front", plan.front_leg), ("hind", plan.hind_leg)]
        .into_iter()
        .filter_map(|(n, l)| l.map(|l| (n, l)))
        .collect();
    if let Some((_, fore)) = legs.iter().find(|(n, _)| *n == "front") {
        let front_high = plan.shoulder_over_hips >= BUILD.front_high;
        let forward = plan.weight_along <= BUILD.front_heavy;
        if (front_high || forward) && fore.thickness >= BUILD.slender_thickness {
            out.push((
                "charge",
                format!(
                    "the shoulder stands {:.2} of the hip's height and the weight sits {:.2} of the way back from the nose, on front legs {:.2} as thick as they are long",
                    plan.shoulder_over_hips, plan.weight_along, fore.thickness
                ),
            ));
        }
        if fore.lever() >= BUILD.long_lever && fore.thickness >= BUILD.slender_thickness {
            out.push((
                "dig",
                format!(
                    "the fore leg's near segment is {:.2} times its far one (the elbow lever) and {:.2} as thick as it is long",
                    fore.lever(),
                    fore.thickness
                ),
            ));
        }
    }
    for (name, l) in &legs {
        if l.far_over_near() >= BUILD.runner_far_over_near && l.thickness <= BUILD.pillar_thickness
        {
            out.push((
                "sprint",
                format!(
                    "the {name} leg's far segment is {:.2} times its near one and only {:.2} as thick as long",
                    l.far_over_near(),
                    l.thickness
                ),
            ));
            break;
        }
    }
    if let Some((name, l)) = legs
        .iter()
        .find(|(_, l)| l.thickness >= BUILD.pillar_thickness)
    {
        out.push((
            "bear weight",
            format!(
                "the {name} leg is {:.2} as thick as it is long, a pillar",
                l.thickness
            ),
        ));
    }
    out
}

/// The move kinds that keep a promise, by the genome's own names.
fn keepers(promise: &str) -> &'static [&'static str] {
    match promise {
        "charge" => &["Charge", "Gore", "Lunge", "RearSlam"],
        "dig" => &["Plough", "Rake", "Scythe"],
        "sprint" => &["Pounce", "Leap", "Lunge", "Stoop", "Charge"],
        _ => &["Stomp", "RearSlam", "BellyFlop", "LegStab"],
    }
}

/// Does the move list keep each promise?
fn kept(plan: &Plan, promise: &str) -> Vec<String> {
    plan.moves
        .iter()
        .filter(|m| keepers(promise).contains(&m.as_str()))
        .cloned()
        .collect()
}

/// Say a plan: one dominant real animal and its departures, the ratios, the
/// build, what the body promises and whether the moves keep it.
pub fn say(plan: &Plan) -> String {
    let mut out: Vec<String> = Vec::new();
    // Every ratio, read first so the dominant animal is known before it is told.
    let mut rows: Vec<(&str, Ratio, f64, String)> = vec![(
        "Head over shoulder",
        Ratio::HeadOverShoulder,
        plan.head_over_shoulder,
        format!("{:.2}", plan.head_over_shoulder),
    )];
    if let Some(angle) = plan.neck_angle {
        rows.push((
            "Neck angle",
            Ratio::NeckAngle,
            angle,
            if angle < -0.5 {
                format!("{:.0} degrees below level", -angle)
            } else {
                format!("{angle:.0} degrees above level")
            },
        ));
    }
    if let Some(n) = plan.neck_over_torso {
        rows.push((
            "Neck over torso",
            Ratio::NeckOverTorso,
            n,
            format!("{n:.2}"),
        ));
    }
    for (label, ratio, value) in [
        ("Front leg over torso", Ratio::FrontLimb, plan.front_limb),
        ("Rear leg over torso", Ratio::RearLimb, plan.rear_limb),
    ] {
        if let Some(v) = value {
            rows.push((label, ratio, v, format!("{v:.2}")));
        }
    }
    rows.push((
        "Weight, from the nose",
        Ratio::WeightAlong,
        plan.weight_along,
        format!("{:.2} of the body length", plan.weight_along),
    ));
    rows.push((
        "Weight, height",
        Ratio::WeightHeight,
        plan.weight_height,
        format!("{:.2} of the shoulder height", plan.weight_height),
    ));
    rows.push((
        "Tail over torso",
        Ratio::Tail,
        plan.tail_over_torso,
        format!("{:.2}", plan.tail_over_torso),
    ));
    let lines: Vec<(usize, String)> = rows
        .iter()
        .map(|(label, ratio, v, shown)| ratio_line(label, *ratio, *v, shown))
        .collect();
    let mut wins = [0usize; 5];
    for (i, _) in &lines {
        wins[*i] += 1;
    }
    // The animal it is nearest in most ratios; the first listed wins a tie.
    let mut top = 0;
    for i in 1..5 {
        if wins[i] > wins[top] {
            top = i;
        }
    }
    let total: usize = wins.iter().sum();
    let a = &ANIMALS[top];

    out.push(format!(
        "A {} body on {} legs, {:.1} m nose to rump, tail left out. The ratios are against five \
         real animals, with approximate figures (the table in body.rs).",
        format!("{:?}", plan.stance).to_lowercase(),
        legs_word(plan.legs),
        plan.length
    ));
    out.push(format!(
        "Dominant animal: the {} ({}), nearest it in {} of {} ratios.",
        a.kind, a.examples, wins[top], total
    ));
    // The departures: every ratio that is not nearest the dominant animal, or
    // that is nearest it and still outside its range.
    let mut departures = Vec::new();
    for ((label, ratio, v, _), (i, _)) in rows.iter().zip(&lines) {
        let own = a.ranges[ratio.index()];
        if *i != top {
            departures.push(format!(
                "{} reads as the {}",
                label.to_lowercase(),
                ANIMALS[*i].kind
            ));
        } else if outside(*v, own) > EDGE {
            departures.push(format!(
                "{} is {}",
                label.to_lowercase(),
                standing(*ratio, *v, top)
            ));
        }
    }
    out.push(if departures.is_empty() {
        format!(
            "Departures from the {}: none; every ratio is inside its range.",
            a.kind
        )
    } else {
        format!("Departures from the {}: {}.", a.kind, departures.join("; "))
    });
    let named: Vec<&str> = (0..5)
        .filter(|i| wins[*i] > 0)
        .map(|i| ANIMALS[i].kind)
        .collect();
    if named.len() >= 3 {
        out.push(format!(
            "Finding: this plan needs {} animals ({}) for its parts. A believable creature reminds the viewer of one species; three read as a join.",
            named.len(),
            named.join(", ")
        ));
    }

    out.push(format!(
        "Height: {:.1} m at the shoulder and {:.1} m at the top of the head: head top {:.1} m {} the shoulder top.{}",
        plan.shoulder,
        plan.head,
        plan.head_rise.abs(),
        if plan.head_rise >= 0.0 { "over" } else { "under" },
        plan.head_pitch.map_or(String::new(), |d| format!(
            " The head box itself is pitched {:.0} degrees {} level.",
            d.abs(),
            if d >= 0.0 { "above" } else { "below" }
        ))
    ));
    let kin = &ANIMALS[body_type(plan)];
    let kin_range = |r: Ratio| kin.ranges[r.index()];
    let mut too_high: Option<Grade> = None;
    let mut worst = |g: Grade| too_high = Some(too_high.map_or(g, |w| if g > w { g } else { w }));
    for ((_, ratio, v, _), (_, line)) in rows.iter().zip(&lines) {
        let mut line = line.clone();
        if *ratio == Ratio::NeckAngle {
            let range = kin_range(Ratio::NeckAngle);
            line += &format!(
                " On a {}-legged body of this stance a {} (a {}) carries it {}.",
                legs_word(plan.legs),
                kin.examples.split(',').next().unwrap_or(kin.kind),
                kin.kind,
                degrees(range)
            );
            if *v > range.1 + 5.0 {
                let g = neck_grade(*v, range).map_or(Grade::Little, |(g, _)| g);
                worst(g);
                line += &format!(
                    " That is {:.0} degrees above the {} range: a head carried {} for a {}.",
                    v - range.1,
                    kin.kind,
                    g.phrase("high"),
                    kin.kind
                );
            } else if *v < range.0 - 5.0 {
                let g = neck_grade(*v, range).map_or(Grade::Little, |(g, _)| g);
                line += &format!(
                    " That is {:.0} degrees below the {} range: a head carried {} for a {}.",
                    range.0 - v,
                    kin.kind,
                    g.phrase("low"),
                    kin.kind
                );
            }
        }
        if *ratio == Ratio::HeadOverShoulder {
            let range = kin_range(Ratio::HeadOverShoulder);
            if *v > range.1 + 0.05 {
                let g = rise_grade(plan.head_rise, plan.shoulder, range)
                    .map_or(Grade::Little, |(g, _)| g);
                worst(g);
                line += &format!(
                    " That is {:.2} over the {} range, and the head top is {:.1} m over the shoulder top: {} for a {}.",
                    v - range.1,
                    kin.kind,
                    plan.head_rise,
                    g.phrase("high"),
                    kin.kind
                );
            } else if *v < range.0 - 0.05 {
                let g = rise_grade(plan.head_rise, plan.shoulder, range)
                    .map_or(Grade::Little, |(g, _)| g);
                line += &format!(
                    " That is {:.2} under the {} range: {} for a {}.",
                    range.0 - v,
                    kin.kind,
                    g.phrase("low"),
                    kin.kind
                );
            }
        }
        out.push(line);
    }

    // The build: what the skeleton says of the legs.
    for (name, leg) in [("front", plan.front_leg), ("hind", plan.hind_leg)] {
        if let Some(l) = leg {
            out.push(format!(
                "Build, {name} leg: far segment {:.2} of the near ({}), thickness {:.2} of the near segment's length ({}).",
                l.far_over_near(),
                if l.far_over_near() >= BUILD.runner_far_over_near { "long, built to run" } else { "not long" },
                l.thickness,
                if l.thickness >= BUILD.pillar_thickness { "a pillar" } else if l.thickness <= BUILD.slender_thickness { "slender" } else { "middling" }
            ));
        }
    }
    out.push(format!(
        "Shoulder over hip height {:.2}: {}.",
        plan.shoulder_over_hips,
        if plan.shoulder_over_hips >= BUILD.front_high {
            "the front is high: built for a heavy head carried low, a push or a charge from the front"
        } else if plan.shoulder_over_hips <= BUILD.rump_high {
            "the rump is high, a sprinter's or a jumper's"
        } else {
            "level"
        }
    ));
    let promised = promises(plan);
    if promised.is_empty() {
        out.push("The build promises no charge, dig, sprint or weight to bear.".to_string());
    }
    for (promise, why) in &promised {
        let keep = kept(plan, promise);
        out.push(format!(
            "The body promises {promise} ({why}); {}",
            if keep.is_empty() {
                format!(
                    "none of its moves ({}) keeps that promise.",
                    plan.moves.join(", ")
                )
            } else {
                format!("its moves keep it: {}.", keep.join(", "))
            }
        ));
    }
    let gait = if let (true, Some(g)) = (a.kind == "charger", too_high) {
        format!(
            "it would charge on a straight line with the weight forward, but it carries its head {} for a charger ({:.1} m over the shoulder top), which a charger does not do: it does not charge head low",
            g.phrase("high"),
            plan.head_rise
        )
    } else {
        format!("a plan like that: {}", a.moves)
    };
    out.push(format!(
        "Overall it is nearest the {} ({}) in {} of {} ratios, and {}.",
        a.kind, a.examples, wins[top], total, gait
    ));
    out.join("\n") + "\n"
}

// ---------------------------------------------------------------------------
// The two entry points
// ---------------------------------------------------------------------------

/// A creature's plan told as proportions. Deterministic: the same genome gives the
/// same text.
pub fn tell_body(genome: &Genome) -> String {
    say(&measure(genome))
}

/// A genome brought to a length by its size slider alone, the way the dev stand's
/// fresh bodies are (`breedcheck truescale`): the size whose body is `length`
/// metres long.
fn at_length(g: &Genome, length: Fx) -> Genome {
    let mut g = *g;
    let (mut lo, mut hi) = (0i32, 65536i32);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if build::length_m(Fx::from_raw(mid)) < length {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    g.sliders.size = Fx::from_raw(hi);
    g
}

/// A fresh body of the generator's search: seed `seed`, the `n`th distinct one
/// (counting from 0), at five metres. `33:5` is seed 33's sixth, as
/// `breedcheck truescale 33 3000 6 5` lists them (the dev stand's `F33.5`).
fn fresh(seed: u64, n: usize) -> Option<Genome> {
    let out = search::run_on(&Config { seed, rounds: 3000 }, 4);
    let mut seen: Vec<String> = Vec::new();
    for e in out.entries.iter().filter(|e| e.name.is_empty()) {
        if seen.contains(&e.description) {
            continue;
        }
        if seen.len() == n {
            return Some(at_length(&e.genome, Fx::from_int(5)));
        }
        seen.push(e.description.clone());
    }
    None
}

/// A cast species' genome by its name (any case), as `breedcheck` finds it.
fn cast(name: &str) -> Option<Genome> {
    archetypes::CAST
        .iter()
        .find(|(id, n, _, _)| {
            n.eq_ignore_ascii_case(name) || id.get().name.eq_ignore_ascii_case(name)
        })
        .map(|(_, _, g, _)| **g)
}

/// The genome a cast name (`Ridgeback`) or a fresh seed (`33:5`, or the stand's
/// spelling `F33.5`) names.
pub fn resolve(name_or_seed: &str) -> Option<Genome> {
    let s = name_or_seed.trim();
    if let Some(g) = cast(s) {
        return Some(g);
    }
    let s = s.trim_start_matches(['F', 'f']).replace('.', ":");
    let (seed, n) = s.split_once(':')?;
    fresh(seed.parse().ok()?, n.parse().ok()?)
}

/// [`tell_body`] for a cast species' name or a fresh seed such as `33:5`; none
/// when it names nothing.
pub fn tell_kind(name_or_seed: &str) -> Option<String> {
    resolve(name_or_seed).map(|g| tell_body(&g))
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::breed::archetypes::{GALEWING, RIDGEBACK};
    use sim::breed::{HeadKind, Tail};

    fn heron() -> Genome {
        // A tall bird: stood up on two legs with the longest neck the gene gives.
        let mut g = RIDGEBACK;
        g.stance = Stance::Upright;
        g.head = HeadKind::Raised;
        g.form.neck = sim::breed::MAX_NECK;
        g.segments.tail = Tail::None;
        g.limbs[Station::Fore.index()] = None;
        g
    }

    #[test]
    fn a_level_head_has_a_neck_angle_of_about_nothing() {
        assert!(angle_off_level(1.0, 0.0).abs() < 1e-9);
        assert!((angle_off_level(1.0, 1.0) - 45.0).abs() < 1e-9);
        assert!((angle_off_level(0.0, 1.0) - 90.0).abs() < 1e-9);
        assert!(angle_off_level(1.0, -1.0) < 0.0, "down is negative");
    }

    #[test]
    fn the_neck_angle_is_read_off_the_built_body() {
        // A raised head on a level body is carried above level; a long neck is
        // carried much higher than that.
        let ridge = measure(&RIDGEBACK).neck_angle.expect("it has a neck");
        let tall = measure(&heron()).neck_angle.expect("it has a neck");
        assert!(ridge > 0.0 && ridge < 60.0, "ridgeback neck {ridge}");
        assert!(tall > ridge + 10.0, "long neck {tall} against {ridge}");
        // A head that is the front of the body has no angle to read.
        let mut merged = RIDGEBACK;
        merged.head = HeadKind::Merged;
        assert_eq!(measure(&merged).neck_angle, None);
    }

    #[test]
    fn a_heron_like_plan_has_a_head_over_shoulder_above_one_point_eight() {
        let plan = measure(&heron());
        assert!(
            plan.head_over_shoulder > 1.8,
            "head {} over shoulder {}",
            plan.head,
            plan.shoulder
        );
        // And it is read as the running bird, with a plain statement that a head
        // this high is past the five when it is.
        assert_eq!(nearest(Ratio::HeadOverShoulder, plan.head_over_shoulder), 4);
    }

    #[test]
    fn the_heights_are_the_bodys_and_the_head_is_above_the_shoulder_of_a_raised_head() {
        let plan = measure(&RIDGEBACK);
        assert!(plan.shoulder > 1.0 && plan.head > plan.shoulder);
        assert!((plan.head_over_shoulder - plan.head / plan.shoulder).abs() < 1e-9);
    }

    #[test]
    fn the_limb_and_neck_and_tail_ratios_follow_the_proportions() {
        let plan = measure(&RIDGEBACK);
        let (front, rear) = (
            plan.front_limb.expect("walks"),
            plan.rear_limb.expect("walks"),
        );
        assert!(front > 0.2 && front < 3.0, "front {front}");
        assert!(rear > 0.2 && rear < 3.0, "rear {rear}");
        let neck = plan.neck_over_torso.expect("has a neck");
        assert!(neck > 0.05 && neck < 3.0, "neck {neck}");
        assert!(plan.tail_over_torso > 0.1, "a ridgeback has a tail");
        // A wing is not a leg.
        let wings = measure(&GALEWING);
        assert!(
            wings.front_limb.is_none(),
            "the Galewing's front pair is wings"
        );
        // No tail, no tail ratio.
        assert_eq!(measure(&heron()).tail_over_torso, 0.0);
    }

    #[test]
    fn the_weight_sits_inside_the_body_and_below_the_shoulder() {
        for (_, name, g, _) in archetypes::CAST.iter() {
            let plan = measure(g);
            assert!(
                plan.weight_along > 0.0 && plan.weight_along < 1.2,
                "{name}: weight {} along",
                plan.weight_along
            );
            assert!(
                plan.weight_height > 0.0 && plan.weight_height < 1.5,
                "{name}: weight {} high",
                plan.weight_height
            );
        }
    }

    #[test]
    fn the_tables_rows_are_in_range() {
        for a in &ANIMALS {
            for (r, &(lo, hi)) in RATIOS.iter().zip(a.ranges.iter()) {
                assert!(lo <= hi, "{} {r:?}: {lo} is over {hi}", a.kind);
            }
            let at = |r: Ratio| a.ranges[r.index()];
            assert!(at(Ratio::HeadOverShoulder).0 > 0.3 && at(Ratio::HeadOverShoulder).1 < 3.0);
            assert!(at(Ratio::NeckAngle).0 >= -45.0 && at(Ratio::NeckAngle).1 <= 90.0);
            for r in [
                Ratio::NeckOverTorso,
                Ratio::FrontLimb,
                Ratio::RearLimb,
                Ratio::Tail,
            ] {
                assert!(at(r).0 >= 0.0 && at(r).1 <= 2.5, "{} {r:?}", a.kind);
            }
            for r in [Ratio::WeightAlong, Ratio::WeightHeight] {
                assert!(at(r).0 > 0.0 && at(r).1 < 1.0, "{} {r:?}", a.kind);
            }
            assert!(!a.moves.is_empty() && !a.examples.is_empty());
        }
    }

    #[test]
    fn a_reading_outside_the_whole_table_is_said_so() {
        let (_, hi) = table_span(Ratio::HeadOverShoulder);
        let (i, line) = ratio_line("Head over shoulder", Ratio::HeadOverShoulder, hi + 1.0, "x");
        assert_eq!(i, 4);
        assert!(line.contains("higher than any of the five"), "{line}");
        let (_, line) = ratio_line("Tail over torso", Ratio::Tail, -0.5, "x");
        assert!(line.contains("lower than any of the five"), "{line}");
    }

    #[test]
    fn the_nearest_animal_to_a_range_is_the_one_holding_it() {
        for (i, a) in ANIMALS.iter().enumerate() {
            let (lo, hi) = a.ranges[Ratio::HeadOverShoulder.index()];
            let mid = (lo + hi) / 2.0;
            // The middle of a range is nearest its own animal, unless another
            // animal's range holds it too (then it is a tie, the first listed).
            let n = nearest(Ratio::HeadOverShoulder, mid);
            assert!(
                n == i
                    || ANIMALS[n].ranges[Ratio::HeadOverShoulder.index()].0 <= mid
                        && mid <= ANIMALS[n].ranges[Ratio::HeadOverShoulder.index()].1,
                "{} middle {mid} went to {}",
                a.kind,
                ANIMALS[n].kind
            );
        }
    }

    #[test]
    fn the_report_is_about_twelve_lines_and_says_what_it_measured() {
        let text = tell_body(&RIDGEBACK);
        let lines = text.lines().count();
        assert!((8..=28).contains(&lines), "{lines} lines:\n{text}");
        for needle in [
            "shoulder",
            "Neck angle",
            "Weight",
            "Tail",
            "Overall",
            "Dominant animal",
            "Departures",
        ] {
            assert!(text.contains(needle), "no {needle} in:\n{text}");
        }
    }

    #[test]
    fn the_same_genome_tells_the_same_text_twice() {
        for (_, _, g, _) in archetypes::CAST.iter() {
            assert_eq!(tell_body(g), tell_body(g));
        }
        assert_eq!(tell_body(&heron()), tell_body(&heron()));
    }

    #[test]
    fn a_cast_name_resolves_in_any_case_and_a_nonsense_one_does_not() {
        assert!(tell_kind("ridgeback").is_some());
        assert_eq!(tell_kind("RIDGEBACK"), tell_kind("Ridgeback"));
        assert!(tell_kind("no such animal").is_none());
        assert!(tell_kind("33").is_none());
        assert!(tell_kind("x:y").is_none());
    }

    #[test]
    fn a_fresh_seed_resolves_and_is_the_same_each_time() {
        // One search (it is the slow part), told twice.
        let g = resolve("11:0").expect("seed 11 has a first body");
        assert_eq!(tell_body(&g), tell_body(&g));
        assert!(tell_body(&g).contains("Overall"));
    }

    #[test]
    fn the_report_names_one_dominant_animal_and_lists_the_departures() {
        let text = tell_body(&RIDGEBACK);
        assert!(text.contains("Dominant animal: the "), "{text}");
        let departures = text
            .lines()
            .find(|l| l.starts_with("Departures from the "))
            .expect("departures");
        assert!(departures.ends_with('.'), "{departures}");
        // A bird on two legs is the runner, and its head is in range.
        let bird = tell_body(&heron());
        assert!(bird.contains("Dominant animal: the runner"), "{bird}");
    }

    #[test]
    fn a_plan_that_needs_three_animals_is_a_finding() {
        // Some cast creature, or the fresh one, reads as three animals; the
        // finding names them and says why that matters.
        let g = resolve("33:5").expect("seed 33 has a sixth body");
        let text = tell_body(&g);
        assert!(
            text.contains("Finding: this plan needs 3 animals (charger, grazer, sprawler)"),
            "{text}"
        );
        // The head is too high for a charger, in degrees, in metres and in the
        // closing line, which agrees with it.
        assert!(
            text.contains("far too high for a charger")
                && text.contains("a head carried far too high for a charger"),
            "{text}"
        );
        assert!(
            text.contains("head top 0.9 m over the shoulder top"),
            "{text}"
        );
        assert!(
            text.contains("The head box itself is pitched 45 degrees above level"),
            "{text}"
        );
        let last = text.lines().last().unwrap();
        assert!(
            last.contains("does not charge head low") && !last.contains("with the head low and"),
            "{last}"
        );
        // The skeleton's build is read: pillars, a high front, a promise kept.
        assert!(
            text.contains("Build, front leg: far segment 1.00") && text.contains("a pillar"),
            "{text}"
        );
        assert!(text.contains("Shoulder over hip height 1.37"), "{text}");
        assert!(
            text.contains("The body promises charge")
                && text.contains("its moves keep it: RearSlam"),
            "{text}"
        );
    }

    #[test]
    fn a_reading_is_graded_by_how_far_outside_its_range_it_is() {
        let charger = ANIMALS[0].ranges[Ratio::NeckAngle.index()];
        // 45 degrees against level to 10 below: 45 out, a little is 7.5, clearly 22.5.
        let (g, high) = neck_grade(45.0, charger).unwrap();
        assert!(high && g == Grade::Far);
        assert_eq!(g.phrase("high"), "far too high");
        // 22 degrees out is 22, inside three times 7.5: clearly, only just.
        let (g, _) = neck_grade(22.0, charger).unwrap();
        assert_eq!(g.phrase("high"), "clearly too high");
        assert_eq!(neck_grade(5.0, charger).unwrap().0, Grade::Little);
        assert_eq!(
            neck_grade(-14.0, charger).unwrap().0.phrase("low"),
            "a little low"
        );
        assert!(neck_grade(-5.0, charger).is_none());
        // Head over a 1.8 m shoulder: 0.8 m is far, 0.2 m a little.
        let head = ANIMALS[0].ranges[Ratio::HeadOverShoulder.index()];
        assert_eq!(rise_grade(0.8, 1.8, head).unwrap().0, Grade::Far);
        assert_eq!(rise_grade(0.2, 1.8, head).unwrap().0, Grade::Little);
        assert!(rise_grade(-0.2, 1.8, head).is_none());
    }

    #[test]
    fn the_build_rules_read_a_leg_off_its_bones() {
        let plan = measure(&RIDGEBACK);
        let leg = plan.front_leg.expect("a ridgeback walks");
        assert!(
            leg.near > 0.2 && leg.far > 0.2 && leg.thickness > 0.05,
            "{leg:?}"
        );
        assert!((leg.far_over_near() * leg.lever() - 1.0).abs() < 1e-9);
        assert!(plan.shoulder_over_hips > 0.3 && plan.shoulder_over_hips < 3.0);
        assert!(!plan.moves.is_empty());
    }
}
