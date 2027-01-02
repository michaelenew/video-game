//! **`tell`: the game told in prose** (docs/design/exploration/0047).
//!
//!     cargo run --release -p tell -- run RUN.replay
//!     cargo run --release -p tell -- course champion 1 [--skill good|beginner]
//!     cargo run --release -p tell -- reader-prompt intent.txt narration.txt [--checklist FILE]
//!
//! `run` replays a recorded tape (`sim::replay::Tape`) and narrates it;
//! `course` records a scripted run of a challenge course first
//! (`hunt::course::run`) and narrates that. Flags: `--seat N` (whose camera,
//! from 1), `--detail`, `--no-space`, `--no-screen`, `--no-time`,
//! `--no-world`, `--px N` (the size under which a thing is a speck, default
//! 12), `--screen-size WxH` (default 1280x760), `--save FILE` (keep the tape
//! a `course` recorded).
//!
//! `walk` narrates a walk: `walk underfall` records the bot's walk from the wake
//! ledge to the great waterfall's foot, `walk --tape FILE` one already recorded
//! (`--save FILE` keeps the tape): what is in view, what turned toward her, what
//! the route promises, the clock (`walk.rs`).
//!
//! `sheet --out FILE` writes the owner's rating sheet: ten stretches to rate 1 to 5
//! (`sheet.rs`).
//!
//! `spotcheck prepare <class n | slug | --tape FILE> --out DIR` writes a run's
//! narration, the readers' prompt and the questions with their known answers;
//! `spotcheck prepare-pair A B --out DIR` does it for two courses in one prompt
//! (questions labelled A1.. and B1..; each course `class:n` or a slug).
//! `spotcheck score DIR a.txt b.txt c.txt [--min-agreement F] [--min-correct F]`
//! scores three readers' replies (`rig/spotcheck.md`).
//!
//! `reader-prompt` prints the exact prompt for the reader, a cheap model that
//! is given only the intended feel and the narration (`rig/reader-prompt.md`).

use hunt::course::{Skill, run};
use sim::replay::{Tape, class_named};
use tell::hooks::narrate;
use tell::narrate::{Options, RunBy};
use tell::reader;

const USAGE: &str = "usage:
  tell run <tape-file> [flags]
  tell course <class> <number> [--skill good|beginner] [flags]
  tell why <class|slug> [n] [--skill good|beginner] [--limit FRAMES] [--shift FRAMES --press jump|left|right|middle|mechanic|dodge] | --tape FILE
  tell walk underfall [flags] | tell walk --tape FILE [flags]
  tell first-hour
  tell camp --tape FILE (when a walk left the camp for the hunt, and what it stopped at)
  tell resets --tape FILE (each time the first hunt's animal healed, and how far the fighter was)
  tell exchange recruit [--solo] [--skip-lesson] [--save FILE] | tell exchange --tape FILE
  tell journey <class> [--solo] [--bank] [--skip-lesson] [--save FILE]
  tell screentext <class|all> [--solo] [--skip-lesson] [--all]   (`all` = the five classes, totals only; `--all` = every line)
  tell fair <class|slug> [--skill good|beginner] | tell fair --all-mechanic
  tell sheet --out FILE
  tell verbs <class>
  tell body <cast-name|seed>
  tell reader-prompt --compare <a.txt> <b.txt> [--kind moment|course|fight|attack|body|between] [--profile name]
  tell reader-prompt --compare <a.txt> --intent <intent.txt> [--kind ...] [--profile name]
  tell spotcheck prepare <class> <number> | <course-slug> | --tape <file> --out <dir> [flags]
  tell spotcheck prepare-pair <class:n | slug> <class:n | slug> --out <dir> [flags]
  tell spotcheck score <dir> <a.txt> <b.txt> <c.txt> [--min-agreement F] [--min-correct F]
  tell reader-prompt <intent.txt> <narration.txt> [--profile heavy|fluid|kind|exact] [--checklist FILE]
flags: --seat N  --detail  --no-space  --no-screen  --no-time  --no-world
       --no-development  --no-safety  --no-plan  --no-help  --run-by script|bot|first-attempt
       --px N  --screen-size WxH  --save FILE";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("spotcheck") {
        std::process::exit(spotcheck(&args[1..]));
    }
    match go(&args) {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("tell: {e}");
            std::process::exit(2);
        }
    }
}

/// The value after a flag, if the flag is there.
fn value<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

fn has(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

/// The flags every narration takes.
const WITH_VALUE: [&str; 17] = [
    "--tape",
    "--out",
    "--min-agreement",
    "--min-correct",
    "--shift",
    "--press",
    "--limit",
    "--kind",
    "--profile",
    "--intent",
    "--run-by",
    "--seat",
    "--px",
    "--screen-size",
    "--skill",
    "--save",
    "--checklist",
];

/// What is left of the arguments once the flags and their values are gone.
fn plain(args: &[String]) -> Vec<&str> {
    let mut out = Vec::new();
    let mut skip = false;
    for a in args {
        if skip {
            skip = false;
        } else if WITH_VALUE.contains(&a.as_str()) {
            skip = true;
        } else if !a.starts_with("--") {
            out.push(a.as_str());
        }
    }
    out
}

fn options(args: &[String]) -> Result<Options, String> {
    let mut o = Options {
        detail: has(args, "--detail"),
        space: !has(args, "--no-space"),
        screen: !has(args, "--no-screen"),
        time: !has(args, "--no-time"),
        world: !has(args, "--no-world"),
        development: !has(args, "--no-development"),
        safety: !has(args, "--no-safety"),
        plan: !has(args, "--no-plan"),
        help: !has(args, "--no-help"),
        ..Options::default()
    };
    if let Some(s) = value(args, "--run-by") {
        o.run_by = Some(
            RunBy::parse(s)
                .ok_or_else(|| format!("--run-by is script, bot or first-attempt, not {s}"))?,
        );
    }
    if let Some(s) = value(args, "--seat") {
        let n: usize = s
            .parse()
            .map_err(|_| format!("--seat wants a number, not {s}"))?;
        if n == 0 {
            return Err("--seat counts from 1".to_string());
        }
        o.seat = n - 1;
    }
    if let Some(s) = value(args, "--px") {
        o.speck_px = s
            .parse()
            .map_err(|_| format!("--px wants a number, not {s}"))?;
    }
    if let Some(s) = value(args, "--screen-size") {
        let (w, h) = s
            .split_once(['x', 'X'])
            .ok_or_else(|| format!("--screen-size wants WxH, not {s}"))?;
        let both = (w.parse::<usize>(), h.parse::<usize>());
        match both {
            (Ok(w), Ok(h)) if w > 0 && h > 0 => o.size = (w, h),
            _ => return Err(format!("--screen-size wants WxH, not {s}")),
        }
    }
    Ok(o)
}

/// Said first when a class's own fight is asked for.
const RECRUITS: &str = "THE RECRUIT'S HUNT: the journey hunts before the class is taken, so these are the Recruit's blows with the wreck's spear, whichever class is named. For a class's own fight use `tell exchange --tape FILE` on a tape one was played on.";

fn go(args: &[String]) -> Result<String, String> {
    let Some(command) = args.first() else {
        return Err(USAGE.to_string());
    };
    let rest = &args[1..];
    match command.as_str() {
        "first-hour" => tell::first_hour::run(),
        "journey" => {
            let name = plain(rest).first().copied().ok_or(USAGE)?;
            let class = sim::replay::class_named(name)
                .filter(|c| sim::class::MOVERS.contains(c))
                .ok_or_else(|| {
                    format!("Choose one of the five camp hunters' classes, got {name}")
                })?;
            let (text, tape) = tell::journey::travel(
                class,
                !has(rest, "--skip-lesson"),
                has(rest, "--bank"),
                !has(rest, "--solo"),
            )?;
            if let Some(file) = value(rest, "--save") {
                std::fs::write(file, tape.to_text()).map_err(|e| format!("{file}: {e}"))?;
            }
            Ok(text)
        }
        "exchange" => {
            let mut of_class = false;
            let tape = match value(rest, "--tape") {
                Some(file) => {
                    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                    Tape::from_text(&text)?
                }
                None => {
                    let name = plain(rest).first().copied().ok_or(USAGE)?;
                    // The hunt is the Recruit's; whose hunter the plate goes
                    // to after it changes nothing in it.
                    of_class = !name.eq_ignore_ascii_case("recruit");
                    let name = if of_class { name } else { "champion" };
                    let class = sim::replay::class_named(name)
                        .filter(|c| sim::class::MOVERS.contains(c))
                        .ok_or_else(|| format!("Choose recruit or one of the five, got {name}"))?;
                    tell::journey::travel(
                        class,
                        !has(rest, "--skip-lesson"),
                        false,
                        !has(rest, "--solo"),
                    )?
                    .1
                }
            };
            if let Some(file) = value(rest, "--save") {
                std::fs::write(file, tape.to_text()).map_err(|e| format!("{file}: {e}"))?;
            }
            let told = tell::exchange::tell_exchanges(&tape)?;
            Ok(if of_class {
                format!("{RECRUITS}\n{told}")
            } else {
                told
            })
        }
        "camp" => {
            let file = value(rest, "--tape").ok_or(USAGE)?;
            let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            tell::camp::tell_camp(&Tape::from_text(&text)?)
        }
        "resets" => {
            let file = value(rest, "--tape").ok_or(USAGE)?;
            let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
            tell::resets::tell_resets(&Tape::from_text(&text)?)
        }
        "screentext" => {
            let name = plain(rest).first().copied().ok_or(USAGE)?;
            if name == "all" {
                let (train, company) = (!has(rest, "--skip-lesson"), !has(rest, "--solo"));
                let mut all = String::new();
                for class in sim::class::MOVERS {
                    all.push_str(&tell::screentext::report(class, train, company)?.brief());
                }
                return Ok(all);
            }
            let class = sim::replay::class_named(name)
                .filter(|c| sim::class::MOVERS.contains(c))
                .ok_or_else(|| {
                    format!("Choose one of the five camp hunters' classes, got {name}")
                })?;
            let report =
                tell::screentext::report(class, !has(rest, "--skip-lesson"), !has(rest, "--solo"))?;
            Ok(report.text(has(rest, "--all")))
        }
        "run" => {
            let o = options(rest)?;
            let path = *plain(rest).first().ok_or(USAGE)?;
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let tape = Tape::from_text(&text)?;
            narrate(&tape, &o)
        }
        "course" => {
            let o = options(rest)?;
            let p = plain(rest);
            let (which, number) = (p.first().ok_or(USAGE)?, p.get(1).copied());
            let skill = match value(rest, "--skill") {
                None | Some("good") => Skill::Good,
                Some("beginner") => Skill::Beginner,
                Some(other) => return Err(format!("--skill is good or beginner, not {other}")),
            };
            let n = course_number(which, number)?;
            let limit = if skill == Skill::Good {
                60 * 90
            } else {
                60 * 240
            };
            let ran = run(n, skill, limit);
            if let Some(file) = value(rest, "--save") {
                std::fs::write(file, ran.tape.to_text()).map_err(|e| format!("{file}: {e}"))?;
            }
            narrate(&ran.tape, &o)
        }
        "why" => {
            let p = plain(rest);
            let seat = options(rest)?.seat;
            let tape = match value(rest, "--tape") {
                Some(file) => {
                    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                    Tape::from_text(&text)?
                }
                None => {
                    let which = p.first().ok_or(USAGE)?;
                    let skill = match value(rest, "--skill") {
                        None | Some("good") => Skill::Good,
                        Some("beginner") => Skill::Beginner,
                        Some(other) => {
                            return Err(format!("--skill is good or beginner, not {other}"));
                        }
                    };
                    let n = course_number(which, p.get(1).copied())?;
                    let limit = match value(rest, "--limit") {
                        Some(l) => l
                            .parse()
                            .map_err(|_| format!("--limit wants frames, not {l}"))?,
                        None if skill == Skill::Good => 60 * 90,
                        None => 60 * 240,
                    };
                    run(n, skill, limit).tape
                }
            };
            // A handmade failure: every press of a button moved by N frames.
            let tape = match value(rest, "--shift") {
                Some(n) => {
                    let by: i32 = n
                        .parse()
                        .map_err(|_| format!("--shift wants frames, not {n}"))?;
                    let word = value(rest, "--press").unwrap_or("jump");
                    let bit = tell::why::button_named(word).ok_or_else(|| {
                        format!(
                            "--press is jump, left, right, middle, mechanic or dodge, not {word}"
                        )
                    })?;
                    tell::why::shifted(&tape, seat, bit, by)
                }
                None => tape,
            };
            Ok(tell::why::appendix(&tape, seat)
                .unwrap_or_else(|| "The run did not fail: nothing to explain.\n".to_string()))
        }
        "fair" => {
            let skill = match value(rest, "--skill") {
                None => None,
                Some("good") => Some(Skill::Good),
                Some("beginner") => Some(Skill::Beginner),
                Some(other) => return Err(format!("--skill is good or beginner, not {other}")),
            };
            let p = plain(rest);
            if has(rest, "--all-mechanic") {
                tell::fair::fair(None, skill)
            } else {
                tell::fair::fair(Some(p.first().ok_or(USAGE)?), skill)
            }
        }
        "walk" => {
            let o = options(rest)?;
            let tape = match value(rest, "--tape") {
                Some(file) => {
                    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                    Tape::from_text(&text)?
                }
                None => match plain(rest).first().copied() {
                    Some("underfall") => tell::walk::record_underfall()?,
                    _ => return Err(USAGE.to_string()),
                },
            };
            if let Some(file) = value(rest, "--save") {
                std::fs::write(file, tape.to_text()).map_err(|e| format!("{file}: {e}"))?;
            }
            tell::walk::tell_walk(&tape, &o).map(|(text, _)| text)
        }
        "sheet" => {
            let text = tell::sheet::sheet()?;
            match value(rest, "--out") {
                Some(file) => {
                    std::fs::write(file, &text).map_err(|e| format!("{file}: {e}"))?;
                    Ok(format!("wrote {file}\n"))
                }
                None => Ok(text),
            }
        }
        "verbs" => {
            let which = *plain(rest).first().ok_or(USAGE)?;
            let class = class_named(which).ok_or_else(|| {
                format!(
                    "{which} is not a class (champion, elementalist, dual, reaver, blood, bulwark)"
                )
            })?;
            Ok(tell::verbs::sheet(class).to_text())
        }
        "body" => {
            let which = *plain(rest).first().ok_or(USAGE)?;
            tell::body::tell_kind(which)
                .ok_or_else(|| format!("{which} is neither a cast creature nor a seed (33:5)"))
        }
        "reader-prompt" if has(rest, "--compare") => {
            // `--compare a.txt b.txt` (two narrations), or `--compare a.txt
            // --intent intent.txt` (one against the intent).
            let at = rest.iter().position(|a| a == "--compare").unwrap_or(0);
            let read = |f: &str| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"));
            let first = rest
                .get(at + 1)
                .filter(|f| !f.starts_with("--"))
                .ok_or(USAGE)?;
            let second = rest.get(at + 2).filter(|f| !f.starts_with("--"));
            let kind = value(rest, "--kind").unwrap_or("moment");
            let profile = value(rest, "--profile");
            match (second, value(rest, "--intent")) {
                (Some(b), _) => reader::compare(&read(first)?, &read(b)?, kind, profile),
                (None, Some(i)) => {
                    reader::compare_to_intent(&read(first)?, &read(i)?, kind, profile)
                }
                (None, None) => {
                    Err("--compare wants two narrations, or one with --intent FILE".to_string())
                }
            }
        }
        "reader-prompt" => {
            let p = plain(rest);
            let (intent, narration) = (p.first().ok_or(USAGE)?, p.get(1).ok_or(USAGE)?);
            let read = |f: &str| std::fs::read_to_string(f).map_err(|e| format!("{f}: {e}"));
            let mut list = match value(rest, "--checklist") {
                Some(f) => Some(read(f)?),
                None => None,
            };
            if let Some(name) = value(rest, "--profile") {
                let feel = tell::feel::Feel::shipped().section(Some(name))?;
                list = Some(match list {
                    Some(own) => format!("{feel}\nAND THE OWNER'S OWN LIST:\n{own}"),
                    None => feel,
                });
            }
            Ok(reader::prompt_with(
                &read(intent)?,
                &read(narration)?,
                list.as_deref(),
            ))
        }
        _ => Err(USAGE.to_string()),
    }
}

/// `spotcheck prepare` and `spotcheck score`: the exit code. A score below a
/// threshold flag prints its report and exits 1; a mistake exits 2.
fn spotcheck(args: &[String]) -> i32 {
    match spotcheck_go(args) {
        Ok((text, ok)) => {
            print!("{text}");
            i32::from(!ok)
        }
        Err(e) => {
            eprintln!("tell: {e}");
            2
        }
    }
}

fn spotcheck_go(args: &[String]) -> Result<(String, bool), String> {
    let (sub, rest) = args.split_first().ok_or(USAGE)?;
    let p = plain(rest);
    match sub.as_str() {
        "prepare" => {
            let o = options(rest)?;
            let dir = value(rest, "--out").ok_or("spotcheck prepare wants --out DIR")?;
            let tape = if let Some(file) = value(rest, "--tape") {
                let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
                Tape::from_text(&text)?
            } else {
                let n = course_number(p.first().ok_or(USAGE)?, p.get(1).copied())?;
                run(n, Skill::Good, 60 * 90).tape
            };
            let said = tell::spotcheck::prepare(&tape, &o, std::path::Path::new(dir))?;
            Ok((said, true))
        }
        "prepare-pair" => {
            let o = options(rest)?;
            let dir = value(rest, "--out").ok_or("spotcheck prepare-pair wants --out DIR")?;
            let [a, b] = p[..] else {
                return Err(USAGE.to_string());
            };
            let course = |spec: &str| -> Result<Tape, String> {
                let (which, n) = match spec.split_once([':', '+']) {
                    Some((w, n)) => (w, Some(n)),
                    None => (spec, None),
                };
                Ok(run(course_number(which, n)?, Skill::Good, 60 * 90).tape)
            };
            let (ta, tb) = (course(a)?, course(b)?);
            let said = tell::spotcheck::prepare_pair([&ta, &tb], &o, std::path::Path::new(dir))?;
            Ok((said, true))
        }
        "score" => {
            let [dir, a, b, c] = p[..] else {
                return Err(USAGE.to_string());
            };
            let at = |f: &str| std::path::Path::new(f).to_path_buf();
            let (a, b, c) = (at(a), at(b), at(c));
            let s = tell::spotcheck::score(std::path::Path::new(dir), [&a, &b, &c])?;
            let bar = |flag: &str| -> Result<f64, String> {
                value(rest, flag).map_or(Ok(0.0), |v| {
                    v.parse()
                        .map_err(|_| format!("{flag} wants a number from 0 to 1, not {v}"))
                })
            };
            let (need_a, need_c) = (bar("--min-agreement")?, bar("--min-correct")?);
            let mut text = s.report.clone();
            let mut ok = true;
            if s.agreement() + 1e-9 < need_a {
                text += &format!("BELOW --min-agreement {need_a}: {:.2}\n", s.agreement());
                ok = false;
            }
            if s.correctness() + 1e-9 < need_c {
                text += &format!("BELOW --min-correct {need_c}: {:.2}\n", s.correctness());
                ok = false;
            }
            Ok((text, ok))
        }
        _ => Err(USAGE.to_string()),
    }
}

/// The course a class and a number name: the class's nth course (from 1) in
/// the table's order; or a course's own slug, with no number.
fn course_number(which: &str, number: Option<&str>) -> Result<usize, String> {
    use sim::targetcourses::COURSES;
    if let Some(n) = sim::targets::named(which) {
        return Ok(n);
    }
    let class = class_named(which).ok_or_else(|| {
        format!("{which} is neither a class nor a course (courses: {})", {
            COURSES
                .iter()
                .map(|c| c.slug)
                .collect::<Vec<_>>()
                .join(", ")
        })
    })?;
    let mine: Vec<usize> = COURSES
        .iter()
        .enumerate()
        .filter(|(_, c)| c.class == class)
        .map(|(i, _)| i)
        .collect();
    let nth: usize = number
        .unwrap_or("1")
        .parse()
        .map_err(|_| "the course number is a number, from 1".to_string())?;
    mine.get(nth.wrapping_sub(1)).copied().ok_or_else(|| {
        format!(
            "{} has {} courses; {nth} is not one of them",
            class.name(),
            mine.len()
        )
    })
}
