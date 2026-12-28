//! **The owner's rating sheet**: ten stretches of narration, each to be rated 1 to 5,
//! so that the owner's numbers can be set beside the readers'
//! (docs/context/intent/feel-and-fun.md section 6, "Calibrate against the owner first").
//!
//! Nothing in a stretch is tuned to read well: each is the narrator's own output, cut at a
//! beat boundary to a window of the run, never reworded. Below each is a block for the rig
//! (the narrator's known answers and the fair-and-punishing numbers) that the owner need
//! not read. `tell sheet --out FILE` writes it; the same build gives the same sheet.

use crate::{fair, hooks, narrate::Options, spotcheck, walk};
use hunt::course::{Skill, run};

/// The most words a stretch may hold (the order was: under 300).
pub const WORD_CAP: usize = 290;

/// One stretch, ready to print.
#[derive(Clone, Debug)]
pub struct Piece {
    pub header: String,
    pub text: String,
    pub words: usize,
    pub facts: Vec<String>,
}

/// Where a stretch comes from.
#[derive(Clone, Copy, Debug)]
enum Source {
    /// A course (class word, number), the skill, the window in seconds.
    Course(&'static str, usize, Skill, f32, f32),
    /// The Underfall walk, the window in seconds.
    Walk(f32, f32),
}

/// The ten, in the order the owner reads them: good and poor, calm and busy alternate.
/// The `bool` marks a stand-in for a First-hunt opening (see [`HUNT_NOTE`]).
const TEN: [(Source, bool, &str); 10] = [
    (
        Source::Course("champion", 1, Skill::Good, 0.0, 99.0),
        false,
        "a basic sword course that goes well",
    ),
    (
        Source::Walk(0.0, 20.0),
        false,
        "the Underfall walk, the opening",
    ),
    (
        Source::Course("champion", 1, Skill::Beginner, 6.0, 72.2),
        false,
        "the same sword course, a beginner's run that goes badly",
    ),
    (
        Source::Walk(20.0, 35.0),
        false,
        "the Underfall walk, creatures turning toward her",
    ),
    (
        Source::Course("champion", 2, Skill::Good, 6.0, 99.0),
        false,
        "a hammer course, with the shockwave breaking what it did not touch",
    ),
    (
        Source::Walk(37.0, 47.0),
        true,
        "STAND-IN for a First-hunt opening: creatures closing on her in the Underfall walk",
    ),
    (
        Source::Course("reaver", 1, Skill::Good, 0.0, 99.0),
        false,
        "a Shadow Reaver course",
    ),
    (
        Source::Walk(62.0, 99.0),
        false,
        "the Underfall walk, the last stretch up to the waterfall's foot",
    ),
    (
        Source::Course("dual", 1, Skill::Good, 0.0, 99.0),
        false,
        "a Dual mage course, many moves struck nothing",
    ),
    (
        Source::Course("elementalist", 1, Skill::Good, 0.0, 99.0),
        true,
        "STAND-IN for a First-hunt opening: an Elementalist course (no creature in it)",
    ),
];

/// Said under the sheet's header for the rig, and in the report.
pub const HUNT_NOTE: &str = "No First-hunt tape could be narrated: none is saved on the First-hunt branch (it holds films, sheets and three unrelated replays), the quarry fight in `crates/hunt/src/quarry.rs` records no `sim::replay::Tape`, and `tell` has no telling of a creature as the opponent (a creature is only a box in the picture). Stretches 6 and 10 are the closest stand-ins.";

fn words(s: &str) -> usize {
    s.split_whitespace().count()
}

/// The time a course beat line starts at, if it names one.
fn course_time(line: &str) -> Option<f32> {
    let rest = ["At ", "Then, at ", "A moment later, at "]
        .iter()
        .find_map(|p| line.strip_prefix(p))?;
    rest.split(' ').next()?.parse().ok()
}

/// The time a walk line starts at: `[1:02]` or `[1:02-1:21]`.
fn walk_time(line: &str) -> Option<f32> {
    let inner = line.strip_prefix('[')?;
    let first = inner.split([']', '-']).next()?;
    let (m, s) = first.split_once(':')?;
    Some(m.parse::<f32>().ok()? * 60.0 + s.parse::<f32>().ok()?)
}

/// Cut a list of lines to a window of beats: a beat starts a group, a line with no time
/// belongs to the beat before it. Returns the kept text, the first time kept, the time of
/// the beat that was left out after it (if any), and whether the word cap cut it.
fn window(
    lines: &[&str],
    time: fn(&str) -> Option<f32>,
    stop: fn(&str) -> bool,
    (from, to): (f32, f32),
) -> (String, f32, Option<f32>, bool) {
    let mut groups: Vec<(f32, Vec<&str>)> = Vec::new();
    for l in lines {
        if stop(l) {
            break;
        }
        match time(l) {
            Some(t) => groups.push((t, vec![l])),
            None => {
                if let Some(g) = groups.last_mut() {
                    g.1.push(l);
                }
            }
        }
    }
    let mut kept: Vec<&(f32, Vec<&str>)> = groups
        .iter()
        .filter(|(t, _)| *t >= from - 0.01 && *t <= to + 0.01)
        .collect();
    let mut cut = false;
    let size = |k: &[&(f32, Vec<&str>)]| -> usize {
        k.iter()
            .map(|g| g.1.iter().map(|l| words(l)).sum::<usize>())
            .sum()
    };
    while size(&kept) > WORD_CAP && kept.len() > 1 {
        kept.pop();
        cut = true;
    }
    let first = kept.first().map_or(from, |g| g.0);
    let last_t = kept.last().map_or(from, |g| g.0);
    let next = groups.iter().map(|g| g.0).find(|t| *t > last_t + 0.001);
    let mut text = kept
        .iter()
        .flat_map(|g| g.1.iter().copied())
        .collect::<Vec<_>>()
        .join("\n");
    if cut || next.is_some_and(|n| n > to + 0.01) {
        text += "\n(cut)";
    }
    (text, first, next, cut)
}

fn course_piece(
    (word, n, skill, from, to): (&str, usize, Skill, f32, f32),
    label: &str,
) -> Result<Piece, String> {
    let class = sim::replay::class_named(word).ok_or_else(|| format!("{word} is not a class"))?;
    let index = sim::targetcourses::COURSES
        .iter()
        .enumerate()
        .filter(|(_, c)| c.class == class)
        .map(|(i, _)| i)
        .nth(n - 1)
        .ok_or_else(|| format!("{word} has no course {n}"))?;
    let slug = sim::targetcourses::COURSES[index].slug;
    let limit = if skill == Skill::Good {
        60 * 90
    } else {
        60 * 240
    };
    let ran = run(index, skill, limit);
    let o = Options::default();
    let (text, f) = hooks::narrate_facts(&ran.tape, &o)?;
    let lines: Vec<&str> = text.lines().skip(1).collect();
    let ended = lines
        .iter()
        .find_map(|l| l.strip_prefix("The run lasted "))
        .and_then(|r| r.split(' ').next()?.parse::<f32>().ok());
    let (body, first, next, _) = window(
        &lines,
        course_time,
        |l| l.starts_with("The run lasted"),
        (from, to),
    );
    let upto = match (next, ended) {
        (Some(n), _) => format!("{n:.1} s"),
        (None, Some(e)) => format!("the end of the run, {e:.1} s"),
        (None, None) => "its end".to_string(),
    };
    let who = match skill {
        Skill::Good => "scripted good run",
        Skill::Beginner => "beginner run",
        Skill::Able => "able run",
    };
    let header = format!(
        "{label}. Course: {slug} ({} {n}), {who}, from {first:.1} s to {upto}.",
        word
    );
    let mut facts = vec![format!("whole run, {who}; the known answers:")];
    for q in spotcheck::questions(&f).iter().filter(|q| !q.split).take(5) {
        facts.push(format!("{} -> {}", q.text, q.answer));
    }
    if let Ok(r) = fair::row(slug, who, &ran.tape, o.seat) {
        facts.push(match r.redo {
            Some((mean, _, worst)) => format!(
                "fair and punishing: {} failures, {} with cause and fix named, redo {mean:.1} s mean, {worst:.1} s worst",
                r.failures, r.named
            ),
            None => "fair and punishing: no failures".to_string(),
        });
    }
    Ok(piece(header, body, facts))
}

fn walk_piece(tape: &sim::replay::Tape, from: f32, to: f32, label: &str) -> Result<Piece, String> {
    let (text, n) = walk::tell_walk(tape, &Options::default())?;
    let mut lines: Vec<&str> = text.lines().collect();
    let head = lines.remove(0);
    let (body, first, next, _) = window(&lines, walk_time, |l| l.starts_with("---"), (from, to));
    let at = |s: f32| format!("{}:{:02}", (s / 60.0) as u32, (s % 60.0) as u32);
    let upto = next.map_or(format!("the end, {}", at(n.secs)), at);
    let header = format!(
        "{label}. The Underfall walk, from the wake ledge to the great waterfall's foot, from {} to {upto}.",
        at(first)
    );
    let facts = vec![
        format!(
            "whole walk: {}; {:.1} s; {} new things ({:.1} a minute); {} creatures turned toward her; longest nothing-new {:.0} s at {}",
            head.trim_end_matches('.'),
            n.secs,
            n.new_things,
            n.per_minute,
            n.turned,
            n.longest_empty,
            at(n.longest_at)
        ),
        "no known answers are read for a walk stretch; the numbers are the narrator's own"
            .to_string(),
    ];
    Ok(piece(header, body, facts))
}

fn piece(header: String, text: String, facts: Vec<String>) -> Piece {
    let words = words(&text);
    Piece {
        header,
        text,
        words,
        facts,
    }
}

/// The ten stretches. The walk is recorded once.
pub fn pieces() -> Result<Vec<Piece>, String> {
    let walked = walk::record_underfall()?;
    TEN.iter()
        .map(|(src, _, label)| match *src {
            Source::Course(w, n, s, a, b) => course_piece((w, n, s, a, b), label),
            Source::Walk(a, b) => walk_piece(&walked, a, b, label),
        })
        .collect::<Result<Vec<_>, _>>()
        .map(|mut v| {
            for (p, (_, standin, _)) in v.iter_mut().zip(TEN.iter()) {
                if *standin {
                    p.facts.insert(0, format!("STAND-IN. {HUNT_NOTE}"));
                }
            }
            v
        })
}

const INTRO: &str = "# Please rate ten stretches of play, told in words

What this is: ten short pieces of text, each a stretch of the game as our narrator
writes it down. Five are runs of challenge courses, three are from a walk through the
Underfall, and two are stand-ins for the opening of the First hunt (the narrator cannot
yet tell a hunt; the note under each says what they are). They are in a mixed order, good
and bad, calm and busy, so that no rating leans on the one before.

What each rating means: 1 is a slog, 3 is middling, 5 is a joy. Rate how the stretch
feels to someone playing it, as far as the words let you tell. If the words are too thin
to tell, say so in the Why line.

Nothing in the text was tuned to read well. It is exactly what the narrator printed for
that stretch, cut at a beat boundary to fit (a cut is marked `(cut)`), never reworded.

How to fill it in: replace the underscore after `(1 to 5):` with a number, and the
underscore after `Why, in a few words:` with a few words. Ignore the block marked `FOR
THE RIG`; it is for us to set beside your number later.

Your numbers will be set beside those of the cheap readers who see the same text, to
find out how far their reading of a narration agrees with yours.

";

/// The whole sheet as text.
pub fn render(pieces: &[Piece]) -> String {
    let mut out = String::from(INTRO);
    for (i, p) in pieces.iter().enumerate() {
        out += &format!(
            "---\n\n## {}. {}\n\n```\n{}\n```\n\n",
            i + 1,
            p.header,
            p.text
        );
        out += "How did this feel (1 to 5): _\n\nWhy, in a few words: _\n\n";
        out += &format!(
            "FOR THE RIG, not for rating (the text above is {} words):\n",
            p.words
        );
        for f in &p.facts {
            out += &format!("- {f}\n");
        }
        out.push('\n');
    }
    out
}

/// `tell sheet`: the sheet, built.
pub fn sheet() -> Result<String, String> {
    Ok(render(&pieces()?))
}
