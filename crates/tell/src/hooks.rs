//! **The narrator's hooks, made from the verb sheet and the stretches.**
//!
//! [`TellHooks`] is the [`Hooks`] the `run` and `course` subcommands give
//! `narrate_with`:
//!
//! - the **verbs as a story**: the run is cut into stretches
//!   ([`stretch::stretches`]), each is set beside the quickest thing on the
//!   class's verb sheet ([`Stretch::compare_as`]), and the narrator puts the
//!   ones before each blow, miss or gate at the front of that beat, as the
//!   first clause of its sentence; each is also given which beat of its
//!   verb's development it is (first use, a repeat, a use unlike the earlier
//!   ones, the closing use), counted over the whole run;
//! - the **picture**: what is under and around her
//!   ([`stretch::surroundings`]);
//! - the **sheet's own line** for a move, told with a blow or a miss in
//!   `--detail`.
//!
//! Everything is a pure function of the tape.

use std::cell::RefCell;

use sim::Class;
use sim::replay::Tape;
use sim::state::World;

use crate::narrate::{Hooks, Options};
use crate::stretch::{self, Ending, Footing, Stretch, Used, Verdict};
use crate::verbs::{self, Sheet};

/// What a stretch is told as: its sentence in the short form and in detail.
struct Told {
    verdict: Verdict,
    /// What the sheet names as quicker, or `off the sheet`.
    named: Option<String>,
    to: u32,
    short: String,
    long: String,
}

/// The hooks for one tape.
pub struct TellHooks {
    sheet: Sheet,
    seat: usize,
    told: Vec<Told>,
    /// What the sheet named in each stretch the short form told as slower,
    /// in the order they were told (for the spot check).
    slower: RefCell<Vec<String>>,
}

/// The verb a stretch is a use of, by a key and by its words.
fn verb_of(s: &Stretch) -> Option<(String, String)> {
    s.used.iter().rev().find_map(|u| match u {
        Used::Move(n) => Some((format!("move {n}"), format!("the {n}"))),
        Used::Jumped => Some(("jump".to_string(), "the jump".to_string())),
        Used::Dodged => Some(("dodge".to_string(), "the dodge".to_string())),
        Used::Airdodged => Some(("airdodge".to_string(), "the airdodge".to_string())),
        Used::Dashed => Some(("dash".to_string(), "the dash to her shadow".to_string())),
        Used::Rushed => Some(("rush".to_string(), "the Rush".to_string())),
        Used::Walked | Used::Stood(_) => None,
    })
}

/// What a use ended in and whether it climbed: its kind, never its amount.
fn kind_of(s: &Stretch) -> (u8, u8) {
    let ends = match &s.need.ends {
        Ending::Struck => 0,
        Ending::Reached => 1,
        Ending::Landed(Footing::Level) => 2,
        Ending::Landed(Footing::Ledge) => 3,
        Ending::Landed(Footing::Lower) => 4,
        Ending::Stopped => 5,
        Ending::Blow(_) => 6,
        Ending::End => 7,
    };
    let rise = if s.need.rise > 0.3 {
        1
    } else if s.need.rise < -0.5 {
        2
    } else {
        0
    };
    (ends, rise)
}

fn kind_words(k: (u8, u8)) -> String {
    let ends = match k.0 {
        0 => "a strike",
        1 => "a gate",
        2 => "a landing on the level",
        3 => "a landing on a ledge",
        4 => "a landing lower down",
        5 => "a stop",
        6 => "another blow",
        _ => "the run's end",
    };
    let rise = match k.1 {
        1 => " after a climb",
        2 => " after a drop",
        _ => " on the level",
    };
    format!("{ends}{rise}")
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

fn ordinal(n: usize) -> String {
    match n {
        1 => "first".into(),
        2 => "second".into(),
        3 => "third".into(),
        _ => format!("{n}th"),
    }
}

/// For each stretch, which beat of its verb's development it is, by counting
/// the verb's uses over the whole run. A change of kind is a turn, a change
/// of amount is not.
pub fn development(stretches: &[Stretch]) -> Vec<Option<String>> {
    type Use = Option<(String, String, (u8, u8))>;
    let uses: Vec<Use> = stretches
        .iter()
        .map(|s| verb_of(s).map(|(key, name)| (key, name, kind_of(s))))
        .collect();
    stretches
        .iter()
        .enumerate()
        .map(|(i, _)| {
            let (key, name, kind) = uses[i].clone()?;
            let same = |j: usize| uses[j].as_ref().is_some_and(|u| u.0 == key);
            let before: Vec<usize> = (0..i).filter(|j| same(*j)).collect();
            let total = (0..stretches.len()).filter(|j| same(*j)).count();
            let nth = before.len() + 1;
            Some(if nth == 1 {
                format!("the first use of {name}")
            } else if before.iter().all(|j| uses[*j].as_ref().is_some_and(|u| u.2 != kind)) {
                let was = uses[before[0]].as_ref().map_or(kind, |u| u.2);
                format!(
                    "a use of {name} unlike the earlier ones: it ends with {}, where they ended with {}",
                    kind_words(kind),
                    kind_words(was)
                )
            } else if nth == total {
                format!("the closing use of {name} (the {} of {total})", ordinal(nth))
            } else {
                format!("the {} use of {name}", ordinal(nth))
            })
        })
        .collect()
}

/// A development phrase in its short form: what kind of use it is, without
/// the account of how it differs (the long form has that) or its count.
fn brief(d: &str) -> String {
    let d = d.split(": it ends with").next().unwrap_or(d);
    match d.find(" (the ") {
        Some(i) => d[..i].to_string(),
        None => d.to_string(),
    }
}

/// The sentence for one stretch beside the sheet, short.
fn short_of(s: &Stretch, sheet: &Sheet) -> Option<String> {
    let c = s.compare_as(sheet, "they");
    if c.verdict == Verdict::Stood {
        return None;
    }
    // What she did, with no measure in it: the sheet's own time comes only
    // where there was something quicker.
    let head = lower_first(&s.story("they"));
    let tail = match (&c.verdict, &c.best) {
        (Verdict::Quickest, _) => String::new(),
        (Verdict::Quicker(d), Some(b)) => format!(
            "sheet: {}, {} s, {} s less",
            b.label,
            verbs::s(b.secs),
            verbs::s(*d)
        ),
        (_, _) => "off the sheet".to_string(),
    };
    Some(if tail.is_empty() {
        head
    } else {
        format!("{head} ({tail})")
    })
}

impl TellHooks {
    /// The hooks for a tape: the sheet of the class that played it and the
    /// stretches of the run.
    pub fn for_tape(tape: &Tape, o: &Options) -> Result<TellHooks, String> {
        let start = tape.world()?;
        let class: Class = start.players[o.seat.min(sim::state::MAX_PLAYERS - 1)].class;
        let sheet = verbs::sheet(class);
        let all = stretch::stretches(tape, o.seat)?;
        let dev = if o.development {
            development(&all)
        } else {
            vec![None; all.len()]
        };
        let mut told = Vec::new();
        for (s, d) in all.iter().zip(dev) {
            let Some(short) = short_of(s, &sheet) else {
                continue;
            };
            let mut long = s
                .compare_as(&sheet, "they")
                .sentence
                .trim_end_matches('.')
                .to_string();
            let mut short = short;
            if let Some(d) = d {
                // A plain repeat is told only in detail: the first use, a turn
                // and the closing use are the beats of a verb's story.
                if d.starts_with("the first")
                    || d.starts_with("a use")
                    || d.starts_with("the closing")
                {
                    // A new line: what the verb was new for is a sentence
                    // of its own, told after this one.
                    short += &format!("\nit was {}", brief(&d));
                }
                long += &format!("; this is {d}");
            }
            let c = s.compare_as(&sheet, "they");
            let named = match (&c.verdict, &c.best) {
                (Verdict::Quicker(_), Some(b)) => Some(b.label.clone()),
                (Verdict::Quicker(_), None) | (Verdict::NotOnSheet, _) => {
                    Some("off the sheet".to_string())
                }
                _ => None,
            };
            told.push(Told {
                named,
                verdict: c.verdict,
                to: s.to,
                short,
                long,
            });
        }
        Ok(TellHooks {
            sheet,
            seat: o.seat,
            told,
            slower: RefCell::new(Vec::new()),
        })
    }

    /// How the stretches stood against the sheet, counted.
    fn counts(&self) -> Option<String> {
        if self.told.is_empty() {
            return None;
        }
        let n = |f: fn(&Verdict) -> bool| self.told.iter().filter(|t| f(&t.verdict)).count();
        Some(format!(
            "Of {} stretches set beside the sheet, {} were its quickest, {} had something quicker and {} were off it.",
            self.told.len(),
            n(|v| *v == Verdict::Quickest),
            n(|v| matches!(v, Verdict::Quicker(_))),
            n(|v| *v == Verdict::NotOnSheet)
        ))
    }

    /// The same, with the longer sentences for `--detail`.
    fn tell(&self, from: u32, to: u32, long: bool) -> Option<String> {
        let all: Vec<&Told> = self
            .told
            .iter()
            .filter(|t| t.to > from && t.to <= to)
            .collect();
        // Short, only the last is told and the rest counted.
        let keep = if long { all.len() } else { all.len().min(1) };
        let (early, shown) = all.split_at(all.len() - keep);
        let parts: Vec<&str> = shown
            .iter()
            .map(|t| {
                if long {
                    t.long.as_str()
                } else {
                    t.short.as_str()
                }
            })
            .collect();
        if parts.is_empty() {
            return None;
        }
        if !long {
            let mut slower = self.slower.borrow_mut();
            slower.extend(shown.iter().filter_map(|t| t.named.clone()));
        }
        let mut out = parts.join(if long { " Then " } else { ", then " });
        if !early.is_empty() && long {
            out = format!(
                "after {} earlier stretch{}, {out}",
                early.len(),
                if early.len() == 1 { "" } else { "es" }
            );
        }
        Some(out)
    }
}

/// The detail flag does not reach a `Hooks` method, so the long form is a
/// second hooks value: [`Detailed`].
pub struct Detailed(pub TellHooks);

impl Hooks for TellHooks {
    fn verb(&self, _class: Class, _kind: u8, _move_name: &str) -> Option<String> {
        None
    }

    fn surroundings(&self, world: &World, seat: usize) -> Option<String> {
        let _ = self.seat;
        Some(stretch::surroundings(world, seat))
    }

    fn story(&self, from: u32, to: u32) -> Option<String> {
        self.tell(from, to, false)
    }

    fn tally(&self) -> Option<String> {
        self.counts()
    }

    fn first_slower(&self) -> Option<String> {
        self.slower.borrow().first().cloned()
    }
}

impl Hooks for Detailed {
    fn verb(&self, _class: Class, kind: u8, move_name: &str) -> Option<String> {
        // The sheet's line for this move alone: the verb whose moves are just it.
        let class = self.0.sheet.class;
        let name = sim::moves::get(class, kind).name;
        let _ = move_name;
        let lines = &self.0.sheet.lines;
        lines
            .iter()
            .find(|l| !l.chain && l.moves == [name])
            .or_else(|| lines.iter().find(|l| !l.chain && l.moves.contains(&name)))
            .or_else(|| lines.iter().find(|l| l.moves.contains(&name)))
            .map(|l| l.to_text())
    }

    fn surroundings(&self, world: &World, seat: usize) -> Option<String> {
        self.0.surroundings(world, seat)
    }

    fn story(&self, from: u32, to: u32) -> Option<String> {
        self.0.tell(from, to, true)
    }

    fn tally(&self) -> Option<String> {
        self.0.counts()
    }

    fn first_slower(&self) -> Option<String> {
        self.0.first_slower()
    }
}

/// [`narrate`], and the facts the run held ([`crate::narrate::Facts`]).
pub fn narrate_facts(tape: &Tape, o: &Options) -> Result<(String, crate::narrate::Facts), String> {
    let hooks = TellHooks::for_tape(tape, o)?;
    if o.detail {
        crate::narrate::narrate_facts(tape, o, &Detailed(hooks))
    } else {
        crate::narrate::narrate_facts(tape, o, &hooks)
    }
}

/// Narrate a tape with the sheet's hooks: the entry `run` and `course` use.
pub fn narrate(tape: &Tape, o: &Options) -> Result<String, String> {
    let hooks = TellHooks::for_tape(tape, o)?;
    let mut text = if o.detail {
        crate::narrate::narrate_with(tape, o, &Detailed(hooks))?
    } else {
        crate::narrate::narrate_with(tape, o, &hooks)?
    };
    // A failed course run ends with why, in numbers, and the one fix.
    if let Some(why) = crate::why::appendix(tape, o.seat) {
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text.push('\n');
        text += &why;
    }
    Ok(text)
}
