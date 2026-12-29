//! **Stretches**: a run cut into the spans between its beats, each stating
//! what it had to do in numbers, and set beside the verb sheet
//! ([`crate::verbs`]) so that the comparison is made by code.
//!
//! The owner's point: an agent told "two moves where one would do" must compare
//! many pairs of moves or do geometry from positions, which is what it is bad
//! at. So here the code does both. A [`Stretch`] is the time from one beat (a
//! target struck, a gate reached, a landing, a stop, a blow beginning) to the
//! next, and its [`Need`] is stated in numbers, not words: how far (flat, net),
//! how high (net rise, and the highest she got), how long, and what it had to
//! end in. [`Stretch::compare`] then finds on the sheet the quickest verb or
//! known chain that meets the same need, names the verbs she actually used
//! (from her inputs and her state), and writes **one sentence** with the
//! comparison inside. The reader of the sentence never compares moves or works
//! out a distance.
//!
//! **What the comparison is, and is not.** The sheet was measured on open flat
//! ground, so a verb "meets" a need when its flat distance is near the need's
//! (never more than half as far again, since a verb cannot be stopped short)
//! and, for a climb, when its highest point is above the rise. A verb that
//! falls short of the distance, followed by a walk for the rest, is also tried.
//! It does not know what is in the way: a need the sheet cannot meet is said
//! to be off the sheet rather than guessed at.
//!
//! [`surroundings`] is the picture layer's half: what is under and around her,
//! in plain words, read through `arena::Terrain` and never by walking its
//! solids ("a jump over a pit feels different than a jump over the floor, even
//! if both are a kill plane").
//!
//! Everything here is a pure function of the tape and the sheet. Floats are
//! allowed in this crate, which is outside the simulation.

use sim::aim;
use sim::class::{Class, Mechanic};
use sim::fixed::Fx;
use sim::input::Input;
use sim::math::V3;
use sim::moves;
use sim::replay::{Tape, Unfed};
use sim::state::{Action, Player, World};

use crate::verbs::{self, Family, Line, Sheet, m, s, seconds};

// ---------------------------------------------------------------------------
// What a stretch had to do
// ---------------------------------------------------------------------------

/// What a stretch had to end in.
#[derive(Clone, Debug, PartialEq)]
pub enum Ending {
    /// A target (or another fighter) was struck.
    Struck,
    /// A gate of a course was reached.
    Reached,
    /// She landed, and what she landed on.
    Landed(Footing),
    /// She came to a stop.
    Stopped,
    /// A blow began (its name).
    Blow(&'static str),
    /// The tape ended.
    End,
}

/// What she landed on, relative to where the stretch began.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    /// About the height she began at.
    Level,
    /// A ledge higher than where she began.
    Ledge,
    /// A floor lower than where she began.
    Lower,
}

/// The need a stretch states, in numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Need {
    /// Flat distance from where it began to where it ended, metres, net.
    pub flat: f64,
    /// Net rise, metres (negative is a drop).
    pub rise: f64,
    /// The highest she got above where she began, metres.
    pub peak: f64,
    /// How long it took, seconds.
    pub secs: f64,
    /// What it had to end in.
    pub ends: Ending,
}

/// What she did in a stretch, in order.
#[derive(Clone, Debug, PartialEq)]
pub enum Used {
    Walked,
    Jumped,
    Dodged,
    Airdodged,
    /// The Reaver's dash to her shadow.
    Dashed,
    /// The Champion's Rush.
    Rushed,
    /// A move, by the game's own name.
    Move(&'static str),
    /// She stood still, for this many seconds.
    Stood(f64),
}

impl Used {
    fn words(&self) -> String {
        match self {
            Used::Walked => "walked".into(),
            Used::Jumped => "jumped".into(),
            Used::Dodged => "dodged".into(),
            Used::Airdodged => "airdodged".into(),
            Used::Dashed => "dashed to her shadow".into(),
            Used::Rushed => "rushed".into(),
            Used::Move(n) => format!("threw the {n}"),
            Used::Stood(t) => format!("stood still for {} s", s(*t)),
        }
    }
}

/// One span of a run: from one beat to the next.
#[derive(Clone, Debug)]
pub struct Stretch {
    pub class: Class,
    /// The first and the last frame of the run it covers.
    pub from: u32,
    pub to: u32,
    pub need: Need,
    /// What she did, in order, without repeats side by side.
    pub used: Vec<Used>,
}

// ---------------------------------------------------------------------------
// Cutting a tape
// ---------------------------------------------------------------------------

/// What one frame showed, in plain numbers: all the cutter reads.
#[derive(Clone, Debug)]
struct Obs {
    frame: u32,
    from: [f64; 3],
    to: [f64; 3],
    speed: f64,
    grounded: bool,
    free: bool,
    walking: bool,
    landed: bool,
    struck: bool,
    reached: bool,
    blow: Option<&'static str>,
    jumped: bool,
    dodged: Option<Used>,
    rushed: bool,
}

fn pos3(p: V3) -> [f64; 3] {
    [verbs::metres(p.x), verbs::metres(p.y), verbs::metres(p.z)]
}

fn speed_of(p: &Player) -> f64 {
    let x = verbs::metres(p.vel.x);
    let z = verbs::metres(p.vel.z);
    (x * x + z * z).sqrt() * sim::TICK_HZ as f64
}

/// How many things have been hurt or finished that count as "struck": targets
/// left in a yard, and the health of everybody else on the field.
fn tally(w: &World, who: usize) -> (usize, i64) {
    let left = w.standing_course().map_or(0, |c| c.left);
    let hurt: i64 = w
        .players
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != who)
        .map(|(_, p)| p.health as i64)
        .sum();
    (left, hurt)
}

// Thousand Cuts and Heaven Piercer use the Rush movement timer too.
// Only a true Rush also spends the charge (sim::state::start_rush).
fn started_rush(before: &Player, after: &Player) -> bool {
    matches!(
        (before.mechanic, after.mechanic),
        (
            Mechanic::Forms { recharge: old, .. },
            Mechanic::Forms { rush, recharge, .. },
        ) if rush > 0 && recharge > old
    )
}

fn observe(
    before: &World,
    inputs: [Input; sim::state::MAX_PLAYERS],
    after: &World,
    who: usize,
) -> Obs {
    let (b, a) = (&before.players[who], &after.players[who]);
    let (tb, ta) = (tally(before, who), tally(after, who));
    let blow = if !matches!(a.action, Action::Channel { .. })
        && let Some(k) = a.action.attack_kind()
        && (matches!(b.action, Action::Channel { .. }) || b.action.attack_kind() != Some(k))
    {
        Some(moves::get(a.class, k).name)
    } else {
        None
    };
    let began_dodge =
        matches!(a.action, Action::Dodge { .. }) && !matches!(b.action, Action::Dodge { .. });
    let dodged = began_dodge.then(|| {
        if sim::shadow::of(a).is_some_and(|s| s.dash > 0) {
            Used::Dashed
        } else if !b.grounded {
            Used::Airdodged
        } else {
            Used::Dodged
        }
    });
    let speed = speed_of(a);
    Obs {
        frame: after.frame,
        from: pos3(b.pos),
        to: pos3(a.pos),
        speed,
        grounded: a.grounded,
        free: a.action.actionable(),
        walking: a.grounded
            && a.action.actionable()
            && speed > 1.5
            && inputs[who].has(Input::W | Input::A | Input::S | Input::D),
        landed: !b.grounded && a.grounded,
        struck: ta.0 < tb.0 || ta.1 < tb.1,
        reached: after.course[who].reached > before.course[who].reached,
        blow,
        jumped: b.grounded && !a.grounded && a.vel.y.raw() > 0,
        dodged,
        rushed: started_rush(b, a),
    }
}

/// The least frames between two cuts: two beats closer than this are one.
const LEAST: usize = 8;
/// A stillness shorter than this many frames is not worth a word.
const PAUSE: usize = 24;

/// Cut a run into stretches, for one fighter. The tape is replayed with the
/// game's own rules and nothing is fed, as a harness plays it.
pub fn stretches(tape: &Tape, who: usize) -> Result<Vec<Stretch>, String> {
    let mut obs: Vec<Obs> = Vec::new();
    let end = tape.play(&mut Unfed, |before, inputs, after| {
        obs.push(observe(before, inputs, after, who));
    })?;
    let class = end.players[who].class;
    Ok(cut(class, &obs))
}

/// What ends a stretch at frame `i`, if anything.
fn ending_at(obs: &[Obs], i: usize) -> Option<Ending> {
    let o = &obs[i];
    if o.struck {
        return Some(Ending::Struck);
    }
    if o.reached {
        return Some(Ending::Reached);
    }
    if o.landed {
        // Judged against where the stretch began by the caller.
        return Some(Ending::Landed(Footing::Level));
    }
    if let Some(name) = o.blow {
        return Some(Ending::Blow(name));
    }
    let was = i.checked_sub(1).map(|j| obs[j].speed).unwrap_or(0.0);
    if o.grounded && o.free && o.speed < 0.3 && was >= 0.3 {
        return Some(Ending::Stopped);
    }
    None
}

fn cut(class: Class, obs: &[Obs]) -> Vec<Stretch> {
    let mut out = Vec::new();
    let mut a = 0usize;
    let mut last_cut = 0usize;
    for i in 0..obs.len() {
        let Some(ends) = ending_at(obs, i) else {
            continue;
        };
        // A blow starts the next stretch; every other beat closes this one.
        let blow = matches!(ends, Ending::Blow(_));
        let b = if blow { i.saturating_sub(1) } else { i };
        if i < last_cut + LEAST || b < a + 1 {
            continue;
        }
        out.push(stretch_of(class, &obs[a..=b], ends));
        a = if blow { i } else { i + 1 };
        last_cut = i;
    }
    if obs.len() >= a + LEAST {
        out.push(stretch_of(class, &obs[a..], Ending::End));
    }
    out
}

fn stretch_of(class: Class, run: &[Obs], mut ends: Ending) -> Stretch {
    let first = &run[0];
    let last = &run[run.len() - 1];
    let flat = ((last.to[0] - first.from[0]).powi(2) + (last.to[2] - first.from[2]).powi(2)).sqrt();
    let rise = last.to[1] - first.from[1];
    let peak = run
        .iter()
        .map(|o| o.to[1] - first.from[1])
        .fold(0.0_f64, f64::max);
    if let Ending::Landed(f) = &mut ends {
        *f = if rise > 0.3 {
            Footing::Ledge
        } else if rise < -0.5 {
            Footing::Lower
        } else {
            Footing::Level
        };
    }
    let need = Need {
        flat,
        rise,
        peak,
        secs: seconds(run.len() as u32),
        ends,
    };
    Stretch {
        class,
        from: first.frame,
        to: last.frame,
        need,
        used: used_in(run),
    }
}

/// What she did in a run of frames, in order.
fn used_in(run: &[Obs]) -> Vec<Used> {
    let mut used: Vec<Used> = Vec::new();
    let mut push = |u: Used| {
        if used.last() != Some(&u) {
            used.push(u);
        }
    };
    let (mut walk, mut still) = (0usize, 0usize);
    for o in run {
        // A walk or a stillness is named once it has lasted a few frames.
        if o.walking {
            walk += 1;
            if walk == 6 {
                push(Used::Walked);
            }
        } else {
            walk = 0;
        }
        if o.grounded && o.free && o.speed < 0.3 {
            still += 1;
        } else {
            if still >= PAUSE {
                push(Used::Stood(seconds(still as u32)));
            }
            still = 0;
        }
        if o.jumped {
            push(Used::Jumped);
        }
        if let Some(d) = &o.dodged {
            push(d.clone());
        }
        if o.rushed {
            push(Used::Rushed);
        }
        if let Some(name) = o.blow {
            push(Used::Move(name));
        }
    }
    if still >= PAUSE {
        push(Used::Stood(seconds(still as u32)));
    }
    used
}

// ---------------------------------------------------------------------------
// Comparing a stretch with the sheet
// ---------------------------------------------------------------------------

/// How the stretch stands against the sheet.
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    /// What she did is as quick as the sheet knows.
    Quickest,
    /// The sheet knows something quicker, by this many seconds.
    Quicker(f64),
    /// Nothing on the sheet meets the need.
    NotOnSheet,
    /// Nothing was asked of her: she stood.
    Stood,
}

/// The cheapest way on the sheet to meet a need.
#[derive(Clone, Debug, PartialEq)]
pub struct Best {
    /// In words, "the Rush alone" and the like.
    pub label: String,
    /// What it covers on its own, metres.
    pub flat: f64,
    /// Seconds all told.
    pub secs: f64,
}

/// A stretch set beside the sheet.
#[derive(Clone, Debug)]
pub struct Comparison {
    pub verdict: Verdict,
    pub best: Option<Best>,
    /// The one sentence, with the comparison inside.
    pub sentence: String,
}

/// How much slower than the best still counts as the best: a tenth of the
/// time, and a tenth of a second for the frames a hand takes.
fn as_good(secs: f64, best: f64) -> bool {
    secs <= best * 1.1 + 0.1
}

fn label_of(l: &Line) -> String {
    if l.chain {
        format!("the chain {}", l.name)
    } else {
        format!("the {} alone", l.name)
    }
}

/// The quickest way on the sheet to meet a need, if there is one.
pub fn best_for(sheet: &Sheet, need: &Need) -> Option<Best> {
    let pace = sheet.pace();
    let climb = if need.rise > 0.3 {
        need.rise + 0.1
    } else {
        0.0
    };
    let mut best: Option<Best> = None;
    let mut offer = |label: String, flat: f64, secs: f64| {
        if best.as_ref().is_none_or(|b| secs < b.secs - 1e-9) {
            best = Some(Best { label, flat, secs });
        }
    };
    if climb == 0.0 && pace > 0.0 {
        offer("walking".into(), need.flat, need.flat / pace);
    }
    for l in &sheet.lines {
        if l.family == Family::Walk {
            continue;
        }
        if l.peak < climb {
            continue;
        }
        let reaches = l.flat >= 0.8 * need.flat;
        let fits = l.flat <= 1.5 * need.flat + 1.5;
        if reaches && fits {
            offer(label_of(l), l.flat, l.settle);
        } else if !reaches && l.flat >= 0.3 * need.flat && pace > 0.0 {
            // Short of it, and the rest on foot.
            let rest = need.flat - l.flat;
            offer(
                format!(
                    "{} {} then a walk of {} m",
                    if l.chain { "the chain" } else { "the" },
                    l.name,
                    m(rest)
                ),
                need.flat,
                l.settle + rest / pace,
            );
        }
    }
    best
}

fn list(used: &[Used]) -> String {
    let words: Vec<String> = used.iter().map(Used::words).collect();
    match words.len() {
        0 => "did nothing in particular".into(),
        1 => words[0].clone(),
        _ => words.join(", then "),
    }
}

impl Stretch {
    /// What the stretch asked, in a few plain words.
    pub fn goal(&self) -> String {
        let n = &self.need;
        let across = if n.flat >= 1.0 {
            format!("cross {} m", m(n.flat))
        } else {
            String::new()
        };
        let height = if n.rise > 0.3 {
            format!("climb {} m", m(n.rise))
        } else if n.rise < -0.5 {
            format!("drop {} m", m(-n.rise))
        } else {
            String::new()
        };
        let mut goal = match (height.is_empty(), across.is_empty()) {
            (false, false) => format!("{height} and {across}"),
            (false, true) => height,
            (true, false) => across,
            (true, true) => "stay where she was".into(),
        };
        match &n.ends {
            Ending::Struck => goal.push_str(" and strike what was there"),
            Ending::Reached => goal.push_str(" and reach the next gate"),
            Ending::Blow(name) => goal.push_str(&format!(" and begin the {name}")),
            _ => {}
        }
        goal
    }

    /// **What she did, with no measure in it** (the default narration; the
    /// metres and seconds are for `--detail`): what was used, and what it
    /// was for where the stretch ended in a blow or a gate.
    pub fn story(&self, who: &str) -> String {
        let mut out = format!("{who} {}", list(&self.used));
        match &self.need.ends {
            Ending::Struck => out.push_str(" to strike what was there"),
            Ending::Reached => out.push_str(" to reach the next gate"),
            Ending::Blow(name) => out.push_str(&format!(" to begin the {name}")),
            _ => {}
        }
        out
    }

    /// Set the stretch beside the sheet, speaking of the fighter as `who`
    /// ("he", "she", a name).
    pub fn compare_as(&self, sheet: &Sheet, who: &str) -> Comparison {
        let mut subject = who.to_string();
        if let Some(c) = subject.get(..1) {
            let up = c.to_uppercase();
            subject.replace_range(..1, &up);
        }
        let n = &self.need;
        // Nothing was asked: she stood, or hardly moved.
        if n.flat < 1.0 && n.rise.abs() <= 0.5 && n.peak < 0.5 {
            let verdict = Verdict::Stood;
            let sentence = format!(
                "{subject} {} for {} s.",
                if self.used.is_empty() {
                    "stood still".to_string()
                } else {
                    list(&self.used)
                },
                s(n.secs)
            );
            return Comparison {
                verdict,
                best: None,
                sentence,
            };
        }
        let did = list(&self.used);
        let head = format!("{subject} {did} to {} in {} s", self.goal(), s(n.secs));
        let best = best_for(sheet, n);
        let (verdict, tail) = match &best {
            None => (
                Verdict::NotOnSheet,
                format!(
                    "nothing on the sheet covers {} m with a {} m climb, so it is a need the sheet does not cover",
                    m(n.flat),
                    m(n.rise.max(0.0))
                ),
            ),
            Some(b) if as_good(n.secs, b.secs) => (
                Verdict::Quickest,
                "this is the quickest way the sheet knows".to_string(),
            ),
            Some(b) => (
                Verdict::Quicker(n.secs - b.secs),
                format!("{} covers {} m in {} s", b.label, m(b.flat), s(b.secs)),
            ),
        };
        Comparison {
            verdict,
            best,
            sentence: format!("{head}; {tail}."),
        }
    }

    /// [`Stretch::compare_as`], speaking of the fighter as "she".
    pub fn compare(&self, sheet: &Sheet) -> Comparison {
        self.compare_as(sheet, "she")
    }
}

// ---------------------------------------------------------------------------
// What is under and around her
// ---------------------------------------------------------------------------

/// Where the arena's kill plane is, if it has one, as a height in this
/// place's coordinates: a course's pit, or a versus stage's.
pub fn kill_plane(w: &World) -> Option<Fx> {
    sim::course::pit_of(w.arena).or_else(|| {
        sim::versus::STAGES
            .iter()
            .find(|st| st.arena == w.arena)
            .and_then(|st| st.pit())
    })
}

fn flat_dir(i: usize) -> V3 {
    // Eight compass points, as unit vectors in the fixed point.
    let d = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ][i];
    V3::new(Fx::from_int(d.0), Fx::ZERO, Fx::from_int(d.1)).normalized()
}

/// **What is under and around a fighter**, in plain words: over a pit (how
/// far to the kill plane) or over a floor (how far up), on the floor or on a
/// ledge, how far to the nearest wall, under open sky or a roof. Read through
/// `arena::Terrain` (`ground_under`, `in_hole`, `ceiling_over`) and `aim::room_along`, never by walking its solids.
pub fn surroundings(world: &World, who: usize) -> String {
    let p = &world.players[who];
    let t = world.terrain();
    let at = p.pos;
    let floor = t.ground_under(at);
    let drop = verbs::metres(at.y.sub(floor)).max(0.0);
    let plane = kill_plane(world);
    let mut parts: Vec<String> = Vec::new();

    // Under her: a pit, a floor, a ledge.
    let hole = t.in_hole(at.x, at.z);
    let over_pit = match plane {
        // No floor between her and the kill plane.
        Some(pit) => floor.raw() <= pit.raw() || hole,
        None => hole,
    };
    if over_pit {
        match plane {
            Some(pit) => parts.push(format!(
                "over a pit: the kill plane is {} m below her",
                m(verbs::metres(at.y.sub(pit)).max(0.0))
            )),
            None => parts.push("over a pit".into()),
        }
    } else if p.grounded || drop < 0.3 {
        // What lies three metres off, all round her.
        let mut lowest = floor;
        let mut pit_beside = false;
        for i in 0..8 {
            let beside = at.add(flat_dir(i).scale(Fx::from_int(3)));
            let there = t.ground_under(V3::new(beside.x, at.y, beside.z));
            if plane.is_some_and(|pit| there.raw() <= pit.raw()) || t.in_hole(beside.x, beside.z) {
                pit_beside = true;
            } else if there.raw() < lowest.raw() {
                lowest = there;
            }
        }
        let step = verbs::metres(floor.sub(lowest));
        if pit_beside {
            parts.push("on the floor, near an edge over a pit".into());
        } else if step > 0.5 {
            parts.push(format!(
                "on a ledge, with a drop of {} m to the floor beside it",
                m(step)
            ));
        } else {
            parts.push("on the floor".into());
        }
    } else {
        parts.push(format!("in the air, {} m over the floor", m(drop)));
    }

    // The nearest wall, level with her chest.
    let chest = V3::new(at.x, at.y.add(Fx::ONE), at.z);
    let reach = Fx::from_int(30);
    let (mut near, mut which) = (reach, 0usize);
    for i in 0..8 {
        let room = aim::room_along(chest, flat_dir(i), reach, &t);
        if room.raw() < near.raw() {
            near = room;
            which = i;
        }
    }
    let compass = [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ];
    if near.raw() >= reach.raw() {
        parts.push("no wall within 30 m at her height".into());
    } else if verbs::metres(near) < 0.8 {
        parts.push(format!("against a wall to the {}", compass[which]));
    } else {
        parts.push(format!(
            "{} m from the nearest wall, to the {}",
            m(verbs::metres(near)),
            compass[which]
        ));
    }

    // Overhead.
    let head = at.y.add(sim::tuning::body_height());
    match t.ceiling_over(at.x, at.z, head) {
        Some(roof) => parts.push(format!(
            "under a roof {} m above her head",
            m(verbs::metres(roof.sub(head)).max(0.0))
        )),
        None => parts.push("under open sky".into()),
    }
    if !over_pit && let Some(pit) = plane {
        parts.push(format!(
            "a kill plane {} m below her",
            m(verbs::metres(at.y.sub(pit)).max(0.0))
        ));
    }
    let mut out = parts.join("; ");
    if let Some(c) = out.get(..1) {
        let up = c.to_uppercase();
        out.replace_range(..1, &up);
    }
    out.push('.');
    out
}
