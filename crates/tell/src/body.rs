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

/// Say a plan in about twelve lines.
pub fn say(plan: &Plan) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut wins = [0usize; 5];
    let mut win = |i: usize| wins[i] += 1;

    out.push(format!(
        "A {} body on {} legs, {:.1} m nose to rump, tail left out. The ratios are against five \
         real animals, with approximate figures (the table in body.rs).",
        format!("{:?}", plan.stance).to_lowercase(),
        legs_word(plan.legs),
        plan.length
    ));
    out.push(format!(
        "Height: {:.1} m at the shoulder and {:.1} m at the top of the head.",
        plan.shoulder, plan.head
    ));
    let (i, line) = ratio_line(
        "Head over shoulder",
        Ratio::HeadOverShoulder,
        plan.head_over_shoulder,
        &format!("{:.2}", plan.head_over_shoulder),
    );
    win(i);
    out.push(line);

    match plan.neck_angle {
        Some(angle) => {
            let (i, line) = ratio_line(
                "Neck angle",
                Ratio::NeckAngle,
                angle,
                &if angle < -0.5 {
                    format!("{:.0} degrees below level", -angle)
                } else {
                    format!("{angle:.0} degrees above level")
                },
            );
            win(i);
            let kin = &ANIMALS[body_type(plan)];
            out.push(format!(
                "{line} On a {}-legged body of this stance a {} (a {}) carries it {}.",
                legs_word(plan.legs),
                kin.examples.split(',').next().unwrap_or(kin.kind),
                kin.kind,
                degrees(kin.ranges[Ratio::NeckAngle.index()])
            ));
        }
        None => out.push("No neck: the head is the front of the body.".to_string()),
    }
    if let Some(n) = plan.neck_over_torso {
        let (i, line) = ratio_line(
            "Neck over torso",
            Ratio::NeckOverTorso,
            n,
            &format!("{n:.2}"),
        );
        win(i);
        out.push(line);
    }
    for (label, ratio, value) in [
        ("Front leg over torso", Ratio::FrontLimb, plan.front_limb),
        ("Rear leg over torso", Ratio::RearLimb, plan.rear_limb),
    ] {
        match value {
            Some(v) => {
                let (i, line) = ratio_line(label, ratio, v, &format!("{v:.2}"));
                win(i);
                out.push(line);
            }
            None => out.push(format!("{label}: none, that pair does not walk.")),
        }
    }
    let (i, line) = ratio_line(
        "Weight, from the nose",
        Ratio::WeightAlong,
        plan.weight_along,
        &format!("{:.2} of the body length", plan.weight_along),
    );
    win(i);
    out.push(line);
    let (i, line) = ratio_line(
        "Weight, height",
        Ratio::WeightHeight,
        plan.weight_height,
        &format!("{:.2} of the shoulder height", plan.weight_height),
    );
    win(i);
    out.push(line);
    let (i, line) = ratio_line(
        "Tail over torso",
        Ratio::Tail,
        plan.tail_over_torso,
        &format!("{:.2}", plan.tail_over_torso),
    );
    win(i);
    out.push(line);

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
        "Overall it is nearest the {} ({}) in {} of {} ratios, and a plan like that: {}.",
        a.kind, a.examples, wins[top], total, a.moves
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
        assert!((8..=16).contains(&lines), "{lines} lines:\n{text}");
        for needle in ["shoulder", "Neck angle", "Weight", "Tail", "Overall"] {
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
}
