//! **Fair and punishing, as two sets of numbers, for the mechanic courses.**
//!
//! The coordinator's definitions, computed from [`crate::why`] and nothing else:
//!
//! - **fair**: the share of a run's failures whose cause AND fix the account
//!   names. Named: a cause the classifier has a word for, with a one-press fix,
//!   or with the plain statement that no single change fixes it. Not named: a
//!   failure whose fix was never worked out (`why` searches the first three
//!   falls of a run only), which counts against the share and is also shown
//!   apart;
//! - **punishing**: the seconds lost per failure, the redo time `why` prints
//!   ("Redo N s"), as the mean, median and worst over the run's failures, and
//!   the number of failures;
//! - **timing window**: for the failures with a fix that is a moved press, the
//!   width in frames of the shifts that work; the narrowest is printed.
//!
//! No pass marks and no verdicts. What it cannot measure is in
//! docs/world/ops/fair-and-punishing-2026-12-28.md.

use hunt::course::{Skill, run};
use sim::Class;
use sim::replay::Tape;

use crate::why::{self, Told};

/// The mechanic course (or courses) of each class: the later course that
/// needs the class's own movement, by slug. The Champion's is `crossing` (the
/// spear jump); `finisher` after it asks for blows, not a movement.
pub const MECHANIC: [(Class, &[&str]); 5] = [
    (Class::Champion, &["crossing"]),
    (Class::DualMage, &["span", "chain_jump"]),
    (Class::BloodMage, &["zip"]),
    (Class::ShadowReaver, &["dash_jump"]),
    (Class::Elementalist, &["structure"]),
];

/// The handmade failures: every jump moved by these many frames.
pub const SHIFTS: [i32; 2] = [-8, 20];

/// One row of the table: one course, one source of the run.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub slug: String,
    pub source: String,
    pub failures: usize,
    /// Failures whose cause and fix are named.
    pub named: usize,
    /// Failures whose fix `why` did not work out (past its first three).
    pub unsearched: usize,
    /// Failures with a one-press fix found.
    pub fixed: usize,
    /// Redo seconds: mean, median, worst; `None` with no failures.
    pub redo: Option<(f64, f64, f64)>,
    /// The narrowest window found, frames wide.
    pub narrowest: Option<i32>,
    /// How many failures had a window at all.
    pub windows: usize,
    /// Failures whose window is one frame wide.
    pub one_frame: usize,
    /// The longest wait for the next attempt, seconds.
    pub retry: Option<f64>,
}

fn is_named(t: &Told) -> bool {
    t.fix.found || !t.fix.sentence.starts_with("(The change that would fix it")
}

/// The row for one tape of one course.
pub fn row(slug: &str, source: &str, tape: &Tape, seat: usize) -> Result<Row, String> {
    let told = why::failures(tape, seat)?;
    Ok(summarise(slug, source, &told))
}

pub fn summarise(slug: &str, source: &str, told: &[Told]) -> Row {
    let mut redo: Vec<f64> = told.iter().map(|t| t.redo).collect();
    redo.sort_by(|a, b| a.total_cmp(b));
    let stats = (!redo.is_empty()).then(|| {
        let n = redo.len();
        let median = if n % 2 == 1 {
            redo[n / 2]
        } else {
            (redo[n / 2 - 1] + redo[n / 2]) / 2.0
        };
        (redo.iter().sum::<f64>() / n as f64, median, redo[n - 1])
    });
    let widths: Vec<i32> = told
        .iter()
        .filter_map(|t| t.fix.window.map(|(lo, hi)| hi - lo + 1))
        .collect();
    Row {
        slug: slug.to_string(),
        source: source.to_string(),
        failures: told.len(),
        named: told.iter().filter(|t| is_named(t)).count(),
        unsearched: told.iter().filter(|t| !is_named(t)).count(),
        fixed: told.iter().filter(|t| t.fix.found).count(),
        redo: stats,
        narrowest: widths.iter().copied().min(),
        windows: widths.len(),
        one_frame: widths.iter().filter(|w| **w == 1).count(),
        retry: told.iter().map(|t| t.retry).reduce(f64::max),
    }
}

/// The slugs a word names: a mechanic course's slug, or a class's mechanic
/// courses.
pub fn slugs_for(which: &str) -> Result<Vec<&'static str>, String> {
    for (_, slugs) in MECHANIC {
        if let Some(s) = slugs.iter().find(|s| **s == which) {
            return Ok(vec![*s]);
        }
    }
    if let Some(c) = sim::replay::class_named(which) {
        return MECHANIC
            .iter()
            .find(|(k, _)| *k == c)
            .map(|(_, s)| s.to_vec())
            .ok_or_else(|| format!("{} has no mechanic course", c.name()));
    }
    Err(format!(
        "{which} is not a class or a mechanic course ({})",
        all_slugs().join(", ")
    ))
}

/// Every mechanic course's slug.
pub fn all_slugs() -> Vec<&'static str> {
    MECHANIC
        .iter()
        .flat_map(|(_, s)| s.iter().copied())
        .collect()
}

/// The rows of one course: the good run, the beginner run and (with no skill
/// asked for) the handmade shifted-jump tapes.
pub fn rows_for(slug: &str, skill: Option<Skill>) -> Result<Vec<Row>, String> {
    let n = sim::targets::named(slug).ok_or_else(|| format!("{slug} is not a course"))?;
    let mut rows = Vec::new();
    if skill != Some(Skill::Beginner) {
        let good = run(n, Skill::Good, 60 * 90).tape;
        rows.push(row(slug, "good skill run", &good, 0)?);
        if skill.is_none() {
            for by in SHIFTS {
                let tape = why::shifted(&good, 0, sim::input::Input::SPACE, by);
                rows.push(row(
                    slug,
                    &format!("good run, jump {by:+} frames"),
                    &tape,
                    0,
                )?);
            }
        }
    }
    if skill != Some(Skill::Good) {
        let b = run(n, Skill::Beginner, 60 * 240).tape;
        rows.push(row(slug, "beginner skill run", &b, 0)?);
    }
    Ok(rows)
}

fn seconds(x: f64) -> String {
    format!("{x:.1}")
}

/// The table, as plain text. No verdicts.
pub fn table(rows: &[Row]) -> String {
    let mut out = String::from(
        "course | source | failures | named cause and fix | fix not worked out | one-press fix found | redo s mean / median / worst | longest wait to next attempt s | narrowest window, frames (failures with one; of one frame)\n",
    );
    for r in rows {
        let named = if r.failures == 0 {
            "none to name".to_string()
        } else {
            format!(
                "{} of {} ({:.0}%)",
                r.named,
                r.failures,
                100.0 * r.named as f64 / r.failures as f64
            )
        };
        let redo = r.redo.map_or("none".to_string(), |(a, b, c)| {
            format!("{} / {} / {}", seconds(a), seconds(b), seconds(c))
        });
        let win = r.narrowest.map_or("no window".to_string(), |w| {
            format!("{w} ({}; {})", r.windows, r.one_frame)
        });
        let retry = r.retry.map_or("none".to_string(), seconds);
        out += &format!(
            "{} | {} | {} | {} | {} | {} | {} | {} | {}\n",
            r.slug, r.source, r.failures, named, r.unsearched, r.fixed, redo, retry, win
        );
    }
    out
}

/// `tell fair`: the table for the courses a word names, or every mechanic
/// course.
pub fn fair(which: Option<&str>, skill: Option<Skill>) -> Result<String, String> {
    let slugs = match which {
        Some(w) => slugs_for(w)?,
        None => all_slugs(),
    };
    let mut rows = Vec::new();
    for s in slugs {
        rows.extend(rows_for(s, skill)?);
    }
    Ok(table(&rows))
}
