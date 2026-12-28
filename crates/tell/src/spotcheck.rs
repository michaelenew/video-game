//! **The spot check**: one narration given to three fresh readers with the
//! same prompt and a short list of questions whose right answers are known
//! from the simulation (the owner, 2026-12-28: "Multiple agents should
//! generally say a right thing. This is measurable ... where there is a
//! split in interpretation ... there would be more than 1 right answer. We
//! need to be intentional about those moments.").
//!
//! The readers are model agents, so this program cannot call them. It
//! **prepares** (`prepare`: the narration, the prompt that is the readers'
//! whole world, and the questions with their known answers) and it
//! **scores** (`score`: what the three readers wrote, how far they agree and
//! how far they are right). The readers run through the Agent tool; the
//! steps are in `rig/spotcheck.md`.
//!
//! The known answers are read from [`Facts`], which the narrator takes off
//! the simulation while it replays the run, never from the narration's own
//! words: a narration that says the wrong thing then fails the question.
//! A `split` question has no single right answer (taste); it is scored for
//! agreement only, and says why it is split.

use std::fmt::Write as _;
use std::path::Path;

use sim::TICK_HZ;
use sim::replay::Tape;

use crate::narrate::{Break, Facts, Options};

// ---------------------------------------------------------------------------
// A small JSON, for the questions file only (this crate has no dependencies
// to spend on one)
// ---------------------------------------------------------------------------

/// The JSON values the questions file uses.
#[derive(Clone, Debug, PartialEq)]
pub enum Json {
    Null,
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(f) => f.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    fn text(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    fn write(&self, out: &mut String, depth: usize) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Num(n) => {
                let _ = write!(out, "{n}");
            }
            Json::Str(s) => {
                out.push('"');
                for c in s.chars() {
                    match c {
                        '"' => out.push_str("\\\""),
                        '\\' => out.push_str("\\\\"),
                        '\n' => out.push_str("\\n"),
                        '\t' => out.push_str("\\t"),
                        c if (c as u32) < 0x20 => {
                            let _ = write!(out, "\\u{:04x}", c as u32);
                        }
                        c => out.push(c),
                    }
                }
                out.push('"');
            }
            Json::Arr(items) => {
                out.push('[');
                for (i, v) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    v.write(out, depth);
                }
                out.push(']');
            }
            Json::Obj(fields) => {
                let pad = "  ".repeat(depth + 1);
                out.push_str("{\n");
                for (i, (k, v)) in fields.iter().enumerate() {
                    let _ = write!(out, "{pad}\"{k}\": ");
                    v.write(out, depth + 1);
                    out.push_str(if i + 1 < fields.len() { ",\n" } else { "\n" });
                }
                let _ = write!(out, "{}}}", "  ".repeat(depth));
            }
        }
    }
}

struct Parser<'a> {
    s: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.at < self.s.len() && self.s[self.at].is_ascii_whitespace() {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: u8) -> Result<(), String> {
        self.ws();
        if self.s.get(self.at) == Some(&c) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!(
                "questions file: expected '{}' at {}",
                c as char, self.at
            ))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.eat(b'"')?;
        let mut bytes: Vec<u8> = Vec::new();
        loop {
            let c = *self
                .s
                .get(self.at)
                .ok_or("questions file: string never ends")?;
            self.at += 1;
            match c {
                b'"' => break,
                b'\\' => {
                    let e = *self.s.get(self.at).ok_or("questions file: bad escape")?;
                    self.at += 1;
                    match e {
                        b'n' => bytes.push(b'\n'),
                        b't' => bytes.push(b'\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(
                                self.s.get(self.at..self.at + 4).ok_or("bad \\u escape")?,
                            )
                            .map_err(|_| "bad \\u escape")?;
                            let n = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u escape")?;
                            self.at += 4;
                            let ch = char::from_u32(n).unwrap_or('?');
                            let mut b = [0u8; 4];
                            bytes.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
                        }
                        other => bytes.push(other),
                    }
                }
                other => bytes.push(other),
            }
        }
        String::from_utf8(bytes).map_err(|_| "questions file: not utf-8".to_string())
    }

    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.s.get(self.at).copied() {
            Some(b'{') => {
                self.at += 1;
                let mut fields = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.at) == Some(&b'}') {
                        self.at += 1;
                        break;
                    }
                    if !fields.is_empty() {
                        self.eat(b',')?;
                    }
                    let k = self.string()?;
                    self.eat(b':')?;
                    fields.push((k, self.value()?));
                }
                Ok(Json::Obj(fields))
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                loop {
                    self.ws();
                    if self.s.get(self.at) == Some(&b']') {
                        self.at += 1;
                        break;
                    }
                    if !items.is_empty() {
                        self.eat(b',')?;
                    }
                    items.push(self.value()?);
                }
                Ok(Json::Arr(items))
            }
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'n') if self.s[self.at..].starts_with(b"null") => {
                self.at += 4;
                Ok(Json::Null)
            }
            Some(_) => {
                let from = self.at;
                while self.at < self.s.len()
                    && (self.s[self.at].is_ascii_digit() || b"+-.eE".contains(&self.s[self.at]))
                {
                    self.at += 1;
                }
                std::str::from_utf8(&self.s[from..self.at])
                    .ok()
                    .and_then(|t| t.parse::<f64>().ok())
                    .map(Json::Num)
                    .ok_or_else(|| format!("questions file: unexpected text at {from}"))
            }
            None => Err("questions file ends too soon".to_string()),
        }
    }
}

fn parse_json(text: &str) -> Result<Json, String> {
    let mut p = Parser {
        s: text.as_bytes(),
        at: 0,
    };
    p.value()
}

// ---------------------------------------------------------------------------
// The questions
// ---------------------------------------------------------------------------

/// One question and what is right.
#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub id: String,
    pub text: String,
    /// `exact`: one right answer (or a few spellings of it); `split`:
    /// reasonable readers differ, scored for agreement only.
    pub split: bool,
    /// The known answer, in words.
    pub answer: String,
    /// The answers that are right, normalised (see [`normal`]).
    pub accepted: Vec<String>,
    /// A number the answer must be near, with its tolerance.
    pub number: Option<(f64, f64)>,
    /// Where in the simulation the answer was read.
    pub read: String,
    /// For a split question, why it is split.
    pub why: String,
}

impl Question {
    fn to_json(&self) -> Json {
        let s = |t: &str| Json::Str(t.to_string());
        let mut f = vec![
            ("id".to_string(), s(&self.id)),
            ("text".to_string(), s(&self.text)),
            (
                "kind".to_string(),
                s(if self.split { "split" } else { "exact" }),
            ),
            ("answer".to_string(), s(&self.answer)),
            (
                "accepted".to_string(),
                Json::Arr(self.accepted.iter().map(|a| s(a)).collect()),
            ),
        ];
        if let Some((n, tol)) = self.number {
            f.push(("number".to_string(), Json::Num(n)));
            f.push(("tolerance".to_string(), Json::Num(tol)));
        }
        f.push(("read".to_string(), s(&self.read)));
        if self.split {
            f.push(("why".to_string(), s(&self.why)));
        }
        Json::Obj(f)
    }

    fn from_json(j: &Json) -> Result<Question, String> {
        let text = |k: &str| {
            j.get(k)
                .and_then(Json::text)
                .map(str::to_string)
                .ok_or_else(|| format!("questions file: a question has no \"{k}\""))
        };
        let split = match text("kind")?.as_str() {
            "exact" => false,
            "split" => true,
            other => {
                return Err(format!(
                    "questions file: kind is exact or split, not {other}"
                ));
            }
        };
        let accepted = match j.get("accepted") {
            Some(Json::Arr(a)) => a
                .iter()
                .filter_map(|v| v.text().map(normal))
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        let number = match (j.get("number"), j.get("tolerance")) {
            (Some(Json::Num(n)), Some(Json::Num(t))) => Some((*n, *t)),
            (Some(Json::Num(n)), _) => Some((*n, 0.0)),
            _ => None,
        };
        Ok(Question {
            id: text("id")?,
            text: text("text")?,
            split,
            answer: text("answer").unwrap_or_default(),
            accepted,
            number,
            read: text("read").unwrap_or_default(),
            why: text("why").unwrap_or_default(),
        })
    }
}

/// The questions file's text.
pub fn questions_to_text(qs: &[Question]) -> String {
    let mut out = String::new();
    Json::Obj(vec![(
        "questions".to_string(),
        Json::Arr(qs.iter().map(Question::to_json).collect()),
    )])
    .write(&mut out, 0);
    out.push('\n');
    out
}

/// The questions from a questions file's text.
pub fn questions_from_text(text: &str) -> Result<Vec<Question>, String> {
    match parse_json(text)?.get("questions") {
        Some(Json::Arr(items)) => items.iter().map(Question::from_json).collect(),
        _ => Err("questions file: no \"questions\" list".to_string()),
    }
}

/// An answer or a spelling of one, made comparable: lower case, brackets and
/// marks gone, no leading article.
pub fn normal(s: &str) -> String {
    plain_words(s, false)
}

/// As `normal`, but what stands in brackets is kept: "The Plunge (via its
/// shadow ring)" names both.
fn normal_all(s: &str) -> String {
    plain_words(s, true)
}

fn plain_words(s: &str, keep_brackets: bool) -> String {
    let mut plain = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' if !keep_brackets => depth += 1,
            ')' if !keep_brackets && depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            c if c.is_alphanumeric() || c == '.' || c == '-' => plain.extend(c.to_lowercase()),
            _ => plain.push(' '),
        }
    }
    plain
        .split_whitespace()
        .map(|w| w.trim_matches(['.', '-']))
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .iter()
        .enumerate()
        .filter(|(i, w)| !(*i == 0 && ["the", "a", "an"].contains(w)))
        .map(|(_, w)| *w)
        .collect::<Vec<_>>()
        .join(" ")
}

/// The first number in an answer.
fn number_in(s: &str) -> Option<f64> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_digit() {
            let from = i;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            return s[from..i].trim_end_matches('.').parse().ok();
        }
        i += 1;
    }
    None
}

fn secs(frames: u32) -> f64 {
    ((frames as f64 / TICK_HZ as f64) * 10.0).round() / 10.0
}

/// The questions a run's facts can answer, in the order they are asked.
/// Questions the run has nothing to say to are left out.
pub fn questions(f: &Facts) -> Vec<Question> {
    let mut qs: Vec<Question> = Vec::new();
    let mut add = |split: bool,
                   text: &str,
                   answer: &str,
                   accepted: &[&str],
                   number: Option<(f64, f64)>,
                   read: &str,
                   why: &str| {
        qs.push(Question {
            id: String::new(),
            text: text.to_string(),
            split,
            answer: answer.to_string(),
            accepted: accepted.iter().map(|a| normal(a)).collect(),
            number,
            read: read.to_string(),
            why: why.to_string(),
        });
    };

    // (a) What broke a target: one told with its own line, the world's own
    // effect where there is one.
    let named = |b: &&Break| b.by.is_some() || b.effect.is_some();
    let pick = f
        .breaks
        .iter()
        .filter(named)
        .find(|b| b.told_effect && !b.same_frame)
        .or_else(|| f.breaks.iter().filter(named).find(|b| !b.same_frame))
        .or_else(|| f.breaks.iter().find(named));
    if let Some(b) = pick {
        let mut ok: Vec<String> = Vec::new();
        ok.extend(b.by.clone());
        ok.extend(b.effect.clone());
        ok.dedup_by(|x, y| normal(x) == normal(y));
        let ok_refs: Vec<&str> = ok.iter().map(String::as_str).collect();
        add(
            false,
            &format!("Which move or effect broke target {}? Name it.", b.target),
            &ok.join(" or "),
            &ok_refs,
            None,
            "the move out at the blow, and `narrate::breaker`: the effect the world's own table has reaching the target",
            "",
        );
    }

    // (b) A fall into a pit.
    match f.falls.first() {
        None => add(
            false,
            "Did she fall into a pit during the run? Answer yes or no.",
            "no",
            &["no"],
            None,
            "`course[seat].falls` never rose over the run (`sim::course::step`)",
            "",
        ),
        Some((t, under)) => {
            add(
                false,
                "Did she fall into a pit during the run? Answer yes or no.",
                "yes",
                &["yes"],
                None,
                &format!(
                    "`course[seat].falls` rose {} time(s) (`sim::course::step`)",
                    f.falls.len()
                ),
                "",
            );
            let at = secs(*t);
            add(
                false,
                "At what time, in seconds, did she first fall? Give a number.",
                &format!("{at}"),
                &[],
                Some((at, 0.3)),
                &format!(
                    "the frame `course[seat].falls` first rose; under her just before: {under}"
                ),
                "",
            );
        }
    }

    // (c) Moves that struck nothing.
    let n = f.misses.len();
    add(
        false,
        "How many moves struck nothing? Give a number.",
        &n.to_string(),
        &[],
        Some((n as f64, 0.0)),
        "the moves the narrator counted as misses (`Narrator::miss`)",
        "",
    );
    if let Some((_, name)) = f.misses.iter().min_by_key(|(began, _)| *began) {
        add(
            false,
            "Which move was the first to strike nothing? Name it.",
            name,
            &[name],
            None,
            "the earliest-beginning miss (`Narrator::miss`)",
            "",
        );
    }

    // (d) The first target the account calls a speck or small. The default
    // account says so only of a target that is (`bands`), so what is asked is
    // which, if any, and the answer is read from the size the simulation gave
    // it (`Facts::small`), not from the words.
    match f.small.first() {
        Some(t) => add(
            false,
            "Which target, if any, is called a speck or small in the account? Give the number of the first such target, or answer none.",
            &t.to_string(),
            &[&t.to_string(), &format!("target {t}")],
            None,
            "`screen::Projected::size_word` on the first target the narration tells as a speck or small (`Narrator::note_small`)",
            "",
        ),
        None => add(
            false,
            "Which target, if any, is called a speck or small in the account? Give the number of the first such target, or answer none.",
            "none",
            &["none"],
            None,
            "no target was told as a speck or small (`Narrator::note_small`)",
            "",
        ),
    }

    // (d2) A target that broke though the move that was out had not reached
    // it: told only when it happened (`bands::OUTSIDE_SLACK`).
    let q_outside = "Did anything break that the move did not touch? Name the target (for example `target 9`), or answer none.";
    match f.outside.first() {
        Some(t) => {
            let names: Vec<String> = f
                .outside
                .iter()
                .flat_map(|n| [n.to_string(), format!("target {n}")])
                .collect();
            let accepted: Vec<&str> = names.iter().map(String::as_str).collect();
            let list: Vec<String> = f.outside.iter().map(|n| n.to_string()).collect();
            add(
                false,
                q_outside,
                &format!("target {t}"),
                &accepted,
                None,
                &format!(
                    "every target the account tells as broke though the move did not reach it ({}); any one of them is right, because many targets can qualify and not only the first (`Narrator::blow`, `Facts::outside`)",
                    list.join(", ")
                ),
                "",
            );
        }
        None => add(
            false,
            q_outside,
            "none",
            &["none"],
            None,
            "no target broke from outside the volume or reach of the move that was out (`Facts::outside`)",
            "",
        ),
    }

    // (e) The first stretch that was not the quickest on the verb sheet.
    let (answer, accepted): (String, Vec<&str>) = match &f.first_slower {
        Some(w) => (w.clone(), vec![w.as_str()]),
        None => ("none".to_string(), vec!["none"]),
    };
    add(
        false,
        "Some clauses end \"(sheet: X, ...)\" or \"(off the sheet)\". What is X in the first of these? Answer just X: the words after `sheet:` up to the first comma. Answer \"off the sheet\" if the first is that, or \"none\" if there are none.",
        &answer,
        &accepted,
        None,
        "`stretch::Stretch::compare_as` verdict of the first stretch the short form told (`hooks::TellHooks::tell`)",
        "",
    );

    // (f) The longest pause told.
    match f.pauses.iter().max() {
        Some(p) => {
            let s = secs(*p);
            add(
                false,
                "Some lines say \"They then walked/stood N s\", or, for a long run folded into one clause, \"the longest N s\". What is the longest N of either kind, in seconds? Give a number, or \"none\" if there are none.",
                &format!("{s}"),
                &[],
                Some((s, 0.1)),
                "the longest stretch with nothing happening that the narrator told (`Narrator::end_quiet`)",
                "",
            );
            add(
                true,
                "Is the longest of those pauses too long to feel right? Answer yes or no.",
                "no single answer",
                &["yes", "no"],
                None,
                "none: a matter of taste",
                "how long a pause is too long depends on what the player was waiting for; a reader may fairly say either, so only whether the three agree is scored",
            );
        }
        None => add(
            false,
            "Some lines say \"They then walked/stood N s\", or, for a long run folded into one clause, \"the longest N s\". What is the longest N of either kind, in seconds? Give a number, or \"none\" if there are none.",
            "none",
            &["none", "0"],
            None,
            "no stretch with nothing happening reached the told length (`Narrator::end_quiet`)",
            "",
        ),
    }

    // A split on purpose: a judgement of the whole.
    add(
        true,
        "Is the account engaging or lackluster as a run to play? Answer with one word.",
        "no single answer",
        &["engaging", "lackluster"],
        None,
        "none: a matter of taste",
        "whether a measured run is engaging is a judgement; both words are fair readings of the same numbers, so only whether the three agree is scored",
    );

    for (i, q) in qs.iter_mut().enumerate() {
        q.id = format!("Q{}", i + 1);
    }
    qs
}

// ---------------------------------------------------------------------------
// Prepare
// ---------------------------------------------------------------------------

/// What a split question asks of a reader beyond its answer.
const CITES_NOTE: &str = "A question marked [judgement] also gets a second line, `cites: <the line numbers of the account that decided your answer>`, e.g. `cites: 4, 7`.";

/// The account's lines numbered from 1 as `1| text`, blank lines left out of
/// the count, so a reader can say which sentences decided an answer.
pub fn numbered(narration: &str) -> String {
    narration
        .lines()
        .filter(|l| !l.trim().is_empty())
        .enumerate()
        .map(|(i, l)| format!("{}| {}\n", i + 1, l.trim_end()))
        .collect()
}

/// The text a fresh reader is given for one account: no label, `ACCOUNT`.
pub fn prompt(narration: &str, qs: &[Question]) -> String {
    prompt_of(&[("", narration)], qs)
}

/// The text a fresh reader is given for one or more accounts: the fixed
/// lines, each account with its lines numbered, and the questions. A split
/// question carries `[judgement]` and asks for the cited lines.
pub fn prompt_of(accounts: &[(&str, &str)], qs: &[Question]) -> String {
    let first = qs.first().map_or("Q1", |q| q.id.as_str());
    let mut out = format!(
        "Read the {} of a game run, then answer the QUESTIONS using only the {}. Reply with one line per question, exactly `{first}: <answer>`, as short as you can: a name, a number, yes or no, or one word. {CITES_NOTE} Add nothing else.\n\n",
        if accounts.len() > 1 {
            "ACCOUNTS"
        } else {
            "ACCOUNT"
        },
        if accounts.len() > 1 {
            "accounts"
        } else {
            "account"
        },
    );
    for (name, narration) in accounts {
        let _ = writeln!(
            out,
            "ACCOUNT{}{name}",
            if name.is_empty() { "" } else { " " }
        );
        out.push_str(&numbered(narration));
        out.push('\n');
    }
    out.push_str("QUESTIONS\n");
    for q in qs {
        let _ = writeln!(
            out,
            "{}: {}{}",
            q.id,
            q.text,
            if q.split { " [judgement]" } else { "" }
        );
    }
    out
}

/// Course `which` of the pair: question ids `A1..`, each text naming its
/// account, so two accounts' questions cannot be mixed up.
pub fn relabel(qs: Vec<Question>, name: &str) -> Vec<Question> {
    qs.into_iter()
        .map(|mut q| {
            let n = q.id.trim_start_matches('Q').to_string();
            q.id = format!("{name}{n}");
            q.text = format!("(account {name}) {}", q.text);
            q
        })
        .collect()
}

/// Narrate a tape and write `narration.txt`, `prompt.txt` and
/// `questions.json` into `dir`. Returns what to tell the person.
pub fn prepare(tape: &Tape, o: &Options, dir: &Path) -> Result<String, String> {
    let (narration, facts) = crate::hooks::narrate_facts(tape, o)?;
    let qs = questions(&facts);
    let prompt = prompt(&narration, &qs);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let put = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
    };
    put("narration.txt", &narration)?;
    put("prompt.txt", &prompt)?;
    put("questions.json", &questions_to_text(&qs))?;
    let split = qs.iter().filter(|q| q.split).count();
    Ok(format!(
        "wrote {d}/narration.txt (about {n} tokens), {d}/prompt.txt (about {p} tokens), {d}/questions.json ({q} questions, {split} split)\n",
        d = dir.display(),
        n = tokens(&narration),
        p = tokens(&prompt),
        q = qs.len(),
    ))
}

/// The pair form: two runs, one prompt holding both accounts and both sets of
/// questions (labelled `A1..` and `B1..`), so one reader call measures two
/// courses. Writes `narration-a.txt`, `narration-b.txt`, `prompt.txt` and
/// `questions.json`.
pub fn prepare_pair(tapes: [&Tape; 2], o: &Options, dir: &Path) -> Result<String, String> {
    let mut accounts: Vec<String> = Vec::new();
    let mut qs: Vec<Question> = Vec::new();
    for (tape, name) in tapes.iter().zip(["A", "B"]) {
        let (narration, facts) = crate::hooks::narrate_facts(tape, o)?;
        qs.extend(relabel(questions(&facts), name));
        accounts.push(narration);
    }
    let prompt = prompt_of(&[("A", &accounts[0]), ("B", &accounts[1])], &qs);
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let put = |name: &str, text: &str| {
        let p = dir.join(name);
        std::fs::write(&p, text).map_err(|e| format!("{}: {e}", p.display()))
    };
    put("narration-a.txt", &accounts[0])?;
    put("narration-b.txt", &accounts[1])?;
    put("prompt.txt", &prompt)?;
    put("questions.json", &questions_to_text(&qs))?;
    let split = qs.iter().filter(|q| q.split).count();
    Ok(format!(
        "wrote {d}/prompt.txt (about {p} tokens, two accounts), {d}/questions.json ({q} questions, {split} split), {d}/narration-a.txt, {d}/narration-b.txt\n",
        d = dir.display(),
        p = tokens(&prompt),
        q = qs.len(),
    ))
}

fn tokens(s: &str) -> usize {
    s.chars().count() / 4
}

// ---------------------------------------------------------------------------
// Score
// ---------------------------------------------------------------------------

/// The id a line starts with: `Q3`, `A12`, `B1` (a course's letter and a
/// number), normalised to upper case.
fn id_of(id: &str) -> Option<String> {
    let id = id.trim().trim_matches(['*', '`']);
    let mut cs = id.chars();
    let letter = cs.next()?.to_ascii_uppercase();
    let digits = cs.as_str();
    (['Q', 'A', 'B'].contains(&letter)
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit()))
    .then(|| format!("{letter}{digits}"))
}

/// The line numbers in a `cites:` text.
fn line_numbers(s: &str) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    let mut n: Option<u32> = None;
    for c in s.chars().chain(Some(' ')) {
        match (c.to_digit(10), n) {
            (Some(d), cur) => n = Some(cur.unwrap_or(0).saturating_mul(10).saturating_add(d)),
            (None, Some(v)) => {
                out.push(v);
                n = None;
            }
            _ => {}
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Where a `cites` clause starts in a line, if there is one.
fn cites_at(l: &str) -> Option<usize> {
    l.to_ascii_lowercase().find("cites")
}

/// The answers a reader wrote, `(id, answer)` in order. A `cites:` line, or a
/// `cites:` clause after the answer, is not part of the answer.
pub fn answers_of(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let l = line.trim().trim_start_matches(['-', '*', '`', '>', ' ']);
        let Some((id, rest)) = l.split_once(':') else {
            continue;
        };
        let Some(id) = id_of(id) else {
            continue;
        };
        let rest = &rest[..cites_at(rest).unwrap_or(rest.len())];
        let a = rest
            .trim()
            .trim_end_matches([';', ',', '(', '-', ' '])
            .trim_matches(['*', '`'])
            .trim();
        out.push((id, a.to_string()));
    }
    out
}

/// The lines each answer cited, `(id, line numbers)`: from a `cites:` line
/// after the answer, or a clause on the answer's own line.
pub fn cites_of(text: &str) -> Vec<(String, Vec<u32>)> {
    let mut out: Vec<(String, Vec<u32>)> = Vec::new();
    let mut last: Option<String> = None;
    for line in text.lines() {
        let l = line.trim().trim_start_matches(['-', '*', '`', '>', ' ']);
        let head = l.split_once(':').and_then(|(id, _)| id_of(id));
        if let Some(id) = head {
            last = Some(id.clone());
            if let Some(at) = cites_at(l) {
                let rest = l[at..].split_once(':').map_or("", |(_, r)| r);
                out.push((id, line_numbers(rest)));
            }
        } else if l.to_ascii_lowercase().starts_with("cites") {
            let rest = l.split_once(':').map_or("", |(_, r)| r);
            if let Some(id) = &last {
                out.push((id.clone(), line_numbers(rest)));
            }
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct Scored {
    pub report: String,
    pub agreed: usize,
    pub total: usize,
    /// Exact questions all three got right.
    pub right: usize,
    pub exact: usize,
}

impl Scored {
    pub fn agreement(&self) -> f64 {
        self.agreed as f64 / self.total.max(1) as f64
    }

    pub fn correctness(&self) -> f64 {
        self.right as f64 / self.exact.max(1) as f64
    }
}

/// The accepted answers (by index) an answer names: each one that stands in
/// it as whole words, after case and marks are set aside.
fn matched(q: &Question, answer: &str) -> Vec<usize> {
    let hay = format!(" {} ", normal_all(answer));
    q.accepted
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            let a = normal(a);
            !a.is_empty() && hay.contains(&format!(" {a} "))
        })
        .map(|(i, _)| i)
        .collect()
}

fn is_right(q: &Question, answer: &str) -> bool {
    if let Some((n, tol)) = q.number {
        return number_in(answer).is_some_and(|a| (a - n).abs() <= tol + 1e-9);
    }
    !matched(q, answer).is_empty()
}

fn agree(q: &Question, answers: &[String; 3]) -> bool {
    if let Some((_, tol)) = q.number {
        let nums: Vec<Option<f64>> = answers.iter().map(|a| number_in(a)).collect();
        if nums.iter().all(Option::is_some) {
            let v: Vec<f64> = nums.into_iter().flatten().collect();
            let (lo, hi) = v
                .iter()
                .fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
            return hi - lo <= tol + 1e-9;
        }
    }
    if !q.split {
        // Exact: they agree when one accepted answer is named by all three.
        let m: Vec<Vec<usize>> = answers.iter().map(|a| matched(q, a)).collect();
        if m.iter().any(|x| !x.is_empty()) {
            return m[0].iter().any(|i| m[1].contains(i) && m[2].contains(i));
        }
    }
    let n: Vec<String> = answers.iter().map(|a| normal(a)).collect();
    n[0] == n[1] && n[1] == n[2]
}

/// Score three readers' answer texts against the questions. The sizes are
/// the narration's and the prompt's, in characters.
pub fn score_texts(
    questions_text: &str,
    sizes: (usize, usize),
    replies: [&str; 3],
) -> Result<Scored, String> {
    let qs = questions_from_text(questions_text)?;
    let by_reader: Vec<Vec<(String, String)>> = replies.iter().map(|r| answers_of(r)).collect();
    let cited: Vec<Vec<(String, Vec<u32>)>> = replies.iter().map(|r| cites_of(r)).collect();
    // (course letter, agreed, total, all-three-right, exact): one row for a
    // single course (`Q`), one a course for a pair (`A`, `B`).
    let mut groups: Vec<(char, usize, usize, usize, usize)> = Vec::new();
    let mut report = String::new();
    let (mut agreed, mut right, mut exact) = (0, 0, 0);
    let mut each_right = [0usize; 3];
    let mut splits: Vec<String> = Vec::new();
    let mut misses: Vec<String> = Vec::new();
    for q in &qs {
        let a: [String; 3] = std::array::from_fn(|i| {
            by_reader[i]
                .iter()
                .find(|(id, _)| *id == q.id)
                .map_or_else(|| "(no answer)".to_string(), |(_, t)| t.clone())
        });
        let same = agree(q, &a);
        agreed += usize::from(same);
        let letter = q.id.chars().next().unwrap_or('Q');
        if !groups.iter().any(|g| g.0 == letter) {
            groups.push((letter, 0, 0, 0, 0));
        }
        let g = groups.iter_mut().find(|g| g.0 == letter).expect("pushed");
        g.1 += usize::from(same);
        g.2 += 1;
        let _ = writeln!(
            report,
            "{} {}: {}",
            q.id,
            if q.split { "split" } else { "exact" },
            q.text
        );
        let _ = writeln!(report, "   A: {} | B: {} | C: {}", a[0], a[1], a[2]);
        if q.split {
            let _ = writeln!(
                report,
                "   agree: {}   (split on purpose, agreement only)",
                if same { "yes" } else { "no" }
            );
            splits.push(format!(
                "{} {} ({})",
                q.id,
                if same { "agreed" } else { "did not agree" },
                q.why
            ));
            let lines: [Vec<u32>; 3] = std::array::from_fn(|i| {
                cited[i]
                    .iter()
                    .filter(|(id, _)| *id == q.id)
                    .flat_map(|(_, n)| n.iter().copied())
                    .collect()
            });
            if lines.iter().all(Vec::is_empty) {
                let _ = writeln!(report, "   cites: none given");
            } else {
                let show = |v: &Vec<u32>| {
                    if v.is_empty() {
                        "none".to_string()
                    } else {
                        v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
                    }
                };
                let _ = writeln!(
                    report,
                    "   cites: A [{}] B [{}] C [{}]",
                    show(&lines[0]),
                    show(&lines[1]),
                    show(&lines[2])
                );
                let shared = |x: &Vec<u32>, y: &Vec<u32>| -> Vec<u32> {
                    x.iter().copied().filter(|n| y.contains(n)).collect()
                };
                let pairs = [("A&B", 0, 1), ("A&C", 0, 2), ("B&C", 1, 2)];
                let said: Vec<String> = pairs
                    .iter()
                    .map(|(name, i, j)| {
                        let s = shared(&lines[*i], &lines[*j]);
                        if s.is_empty() {
                            format!("{name} none")
                        } else {
                            format!(
                                "{name} {}",
                                s.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
                            )
                        }
                    })
                    .collect();
                let any = pairs
                    .iter()
                    .any(|(_, i, j)| !shared(&lines[*i], &lines[*j]).is_empty());
                let _ = writeln!(
                    report,
                    "   cites overlap: {} (shared lines: {})",
                    if any { "yes" } else { "no" },
                    said.join("; ")
                );
            }
        } else {
            exact += 1;
            let ok: [bool; 3] = std::array::from_fn(|i| is_right(q, &a[i]));
            for i in 0..3 {
                each_right[i] += usize::from(ok[i]);
            }
            let all = ok.iter().all(|b| *b);
            right += usize::from(all);
            if let Some(g) = groups.iter_mut().find(|g| g.0 == letter) {
                g.3 += usize::from(all);
                g.4 += 1;
            }
            let _ = writeln!(
                report,
                "   agree: {}   correct: {} of 3 (known: {}; read from {})",
                if same { "yes" } else { "no" },
                ok.iter().filter(|b| **b).count(),
                q.answer,
                q.read
            );
            let name = |a: &str| {
                let m = matched(q, a);
                if m.is_empty() {
                    if q.number.is_some() && is_right(q, a) {
                        "number in range".to_string()
                    } else {
                        "none".to_string()
                    }
                } else {
                    m.iter()
                        .map(|i| q.accepted[*i].as_str())
                        .collect::<Vec<_>>()
                        .join(" + ")
                }
            };
            let _ = writeln!(
                report,
                "   matched: A [{}] B [{}] C [{}]",
                name(&a[0]),
                name(&a[1]),
                name(&a[2])
            );
            if !all || !same {
                misses.push(q.id.clone());
            }
        }
    }
    let total = qs.len();
    let _ = writeln!(report);
    let _ = writeln!(report, "agreement {agreed} of {total} questions");
    let _ = writeln!(
        report,
        "correct {right} of {exact} exact questions (all three right); right per reader: A {} of {exact}, B {} of {exact}, C {} of {exact}",
        each_right[0], each_right[1], each_right[2]
    );
    if groups.len() > 1 {
        for (l, ag, tot, ri, ex) in &groups {
            let _ = writeln!(
                report,
                "course {l}: agreement {ag} of {tot}; correct {ri} of {ex} exact questions"
            );
        }
    }
    if !misses.is_empty() {
        let _ = writeln!(report, "exact questions to look at: {}", misses.join(", "));
    }
    if splits.is_empty() {
        let _ = writeln!(report, "split questions: none");
    } else {
        let _ = writeln!(report, "split questions, apart from the totals:");
        for s in &splits {
            let _ = writeln!(report, "  {s}");
        }
    }
    let _ = writeln!(
        report,
        "tokens: the narration is about {}, the prompt each reader is given about {} (it holds the narration); add each reader's reply and what the Agent tool reports",
        sizes.0 / 4,
        sizes.1 / 4
    );
    Ok(Scored {
        report,
        agreed,
        total,
        right,
        exact,
    })
}

/// Score the three reply files against the questions in `dir`.
pub fn score(dir: &Path, files: [&Path; 3]) -> Result<Scored, String> {
    let read = |p: &Path| std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()));
    let questions_text = read(&dir.join("questions.json"))?;
    let size =
        |name: &str| std::fs::read_to_string(dir.join(name)).map_or(0, |t| t.chars().count());
    let (a, b, c) = (read(files[0])?, read(files[1])?, read(files[2])?);
    score_texts(
        &questions_text,
        (size("narration.txt"), size("prompt.txt")),
        [&a, &b, &c],
    )
}
