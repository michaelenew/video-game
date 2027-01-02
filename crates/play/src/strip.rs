//! **The review strip**: a numbered picture for every reply that ends game
//! time, what the reply said, and enough of the game to start again from it.
//!
//! Each run keeps its own pictures, numbered from 1 in the order they were
//! made, and keeps the last [`KEEP`] of them. A picture is a snapshot taken at
//! the end of the reply: the `World`, the Meadow beside it, the bot's memory of
//! what has been on the screen (`seen.rs`), the hand governors and the look.
//! A picture is drawn again from its snapshot on request (`shot`), so the
//! reply itself costs nothing more than the clone.
//!
//! `fork <n>` starts a new run from picture `n` (`r1.1`, a fork of `r1`; a
//! fork of `r1.1` is `r1.1.1`). The original runs are kept and can still be
//! reached as `r1:7`.
//!
//! **The intent in hand** ([`Held`]) is kept with each picture: the last `go`,
//! `climb`, `get away`, `do` or `fight` that was cut short (a wake, its time
//! running out) and has not finished -- arrived, done, cannot and a `do`'s
//! stuck are finished, and so is one ended by a death or a won hunt. `step`,
//! `raw`, `look` and `watch` leave it in hand. A fork says it in one line and
//! `go on` carries it on: the same target as it was resolved, with the time it
//! had left (all of it again if it had run out). The way there is planned
//! afresh. What a fork does not carry is the scripted hunter's plan: the
//! hunter is set up fresh at the fork's frame.

use std::path::PathBuf;

use sim::World;
use sim::meadow::Meadow;
use sim::replay::Tape;
use sim::tutorial::Progress;
use sim::{Class, V3};

use crate::bot::{Target, Verb};
use crate::observe::Ent;
use crate::{BUILD, Session, err, mmss_of};

/// The pictures kept per run.
pub const KEEP: usize = 200;

/// An intent cut short before it finished: what `go on` carries on.
#[derive(Clone)]
pub(crate) struct Held {
    /// The frames it had left.
    cap: u32,
    what: Resume,
    /// Where on the map it had walked to when it was cut short; none if it had not walked.
    walked: Option<V3>,
}

#[derive(Clone)]
enum Resume {
    Bot {
        verb: Verb,
        target: Option<Box<Target>>,
        swim: bool,
    },
    Do(Doing),
}

/// A `do` intent's words, read.
#[derive(Clone)]
pub(crate) struct Doing {
    pub name: String,
    pub target: Option<String>,
    pub extra: Option<String>,
    pub goal: Option<(f32, f32)>,
}

/// The time an intent cut after `ran` of `cap` frames has left.
fn left(cap: u32, ran: u32) -> u32 {
    if ran < cap { cap - ran } else { cap }
}

impl Held {
    pub(crate) fn bot(
        verb: Verb,
        target: Option<Target>,
        swim: bool,
        cap: u32,
        ran: u32,
        walked: Option<V3>,
    ) -> Held {
        Held {
            walked,
            cap: left(cap, ran),
            what: Resume::Bot {
                verb,
                target: target.map(Box::new),
                swim,
            },
        }
    }

    pub(crate) fn doing(what: Doing, cap: u32, ran: u32) -> Held {
        Held {
            walked: None,
            cap: left(cap, ran),
            what: Resume::Do(what),
        }
    }

    /// Was this a `go` to `target`, cut short when it had walked to `here` (map coordinates)?
    pub(crate) fn walked_here(&self, target: &Target, here: V3) -> bool {
        let same = matches!(&self.what, Resume::Bot { verb: Verb::Go, target: Some(t), .. }
            if t.words() == target.words());
        same && self.walked.is_some_and(|p| crate::flat_gap(p, here) < 1.0)
    }

    /// The command it was, in the tester's own words.
    fn words(&self) -> String {
        match &self.what {
            Resume::Bot { verb, target, swim } => {
                let name = target.as_ref().map(|t| t.words());
                let mut s = match (verb, name) {
                    (Verb::Go, Some(n)) => format!("go {n}"),
                    (Verb::Climb, Some(n)) => format!("climb {n}"),
                    (Verb::Away, Some(n)) => format!("get away from {n}"),
                    (_, None) => "get away".to_string(),
                };
                if *swim {
                    s.push_str(" swim");
                }
                s
            }
            Resume::Do(d) => {
                let mut s = format!("do {}", d.name);
                if let Some((x, z)) = d.goal {
                    s.push_str(&format!(" {x} {z}"));
                }
                for w in [&d.target, &d.extra].into_iter().flatten() {
                    s.push_str(&format!(" {w}"));
                }
                s
            }
        }
    }
}

/// Everything a fork needs to be the game as it was at the picture.
#[derive(Clone)]
pub(crate) struct Snap {
    pub w: World,
    pub meadow: Meadow,
    pub mem: crate::seen::Memory,
    pub gov: [hunt::hand::Governor; 2],
    pub governed: u32,
    pub aim: u16,
    pub pitch: i16,
    pub want: (u16, i16),
    pub class: Class,
    pub scn: String,
    pub started: bool,
    pub hp0: i32,
    pub bot_air: bool,
    pub bot_wet: (u32, u32),
    pub bot_spent: Vec<V3>,
    pub bot_swim: Option<(V3, f32, u32)>,
    pub camp: Option<crate::loot_c::Camp>,
    pub morph: Option<crate::morph::Play>,
    pub max_hp: Vec<(Ent, i32)>,
    pub last_seen: Vec<(Ent, u32, V3)>,
    pub lure_reached: Vec<&'static str>,
    pub lure_seen: Vec<&'static str>,
    pub lure_points: Vec<(&'static str, [f32; 3])>,
    pub progress: Progress,
    pub wake: u32,
    pub windup_within: f32,
    pub bolted: bool,
    pub stopped_kinds: Vec<String>,
    pub hostile_kinds: Vec<String>,
    pub heard: Vec<crate::Heard>,
    pub parked: Option<(u32, V3, crate::path::Path)>,
    pub over: Option<String>,
    pub held: Option<Held>,
}

/// One picture: what the reply said, and the game it was said of.
pub(crate) struct Entry {
    pub n: u32,
    pub frame: u32,
    /// The kick-out's reason (`arrived`, `hit`, `time`...), or the command.
    pub kind: String,
    /// The reason in words, as the reply said it.
    pub reason: String,
    /// The tester's annotation (`note`).
    pub note: Option<String>,
    pub snap: Box<Snap>,
}

/// A run: a walk from `start`, or a fork of another run at one of its pictures.
pub(crate) struct Run {
    pub id: String,
    /// The run it forks from, and the picture it forks at.
    pub from: Option<(String, u32)>,
    /// The number the last picture made got.
    pub next: u32,
    pub entries: Vec<Entry>,
}

/// Every run of the walk, and the one being played.
#[derive(Default)]
pub(crate) struct Strip {
    pub runs: Vec<Run>,
    pub cur: usize,
}

fn fork_id(runs: &[Run], parent: &str) -> String {
    let children = runs
        .iter()
        .filter(|r| r.from.as_ref().is_some_and(|f| f.0 == parent))
        .count();
    format!("{parent}.{}", children + 1)
}

impl Session {
    /// The game as it is now, for a picture.
    pub(crate) fn snapshot(&self) -> Snap {
        Snap {
            w: self.w.clone(),
            meadow: self.meadow().clone(),
            mem: self.mem.clone(),
            gov: self.gov,
            governed: self.governed,
            aim: self.aim,
            pitch: self.pitch,
            want: self.want,
            class: self.class,
            scn: self.scn.clone(),
            started: self.started,
            hp0: self.hp0,
            bot_air: self.bot_air,
            bot_wet: self.bot_wet,
            bot_spent: self.bot_spent.clone(),
            bot_swim: self.bot_swim,
            camp: self.camp.clone(),
            morph: self.morph.clone(),
            max_hp: self.max_hp.clone(),
            last_seen: self.last_seen.clone(),
            lure_reached: self.lure_reached.clone(),
            lure_seen: self.lure_seen.clone(),
            lure_points: self.lure_points.clone(),
            progress: self.progress,
            wake: self.wake,
            windup_within: self.windup_within,
            bolted: self.bolted,
            stopped_kinds: self.stopped_kinds.clone(),
            hostile_kinds: self.hostile_kinds.clone(),
            heard: self.heard.clone(),
            parked: self.parked.clone(),
            over: self.over.clone(),
            held: self.held.clone(),
        }
    }

    /// Keep a picture of the reply that just ended time. Returns its number.
    pub(crate) fn record_picture(&mut self, kind: String, reason: String) -> u32 {
        let snap = Box::new(self.snapshot());
        self.keep_picture(self.w.frame, kind, reason, snap)
            .unwrap_or(0)
    }

    /// Put a snapshot on the strip as the next picture of the run being played.
    pub(crate) fn keep_picture(
        &mut self,
        frame: u32,
        kind: String,
        reason: String,
        snap: Box<Snap>,
    ) -> Option<u32> {
        let run = self.strip.runs.get_mut(self.strip.cur)?;
        run.next += 1;
        let n = run.next;
        run.entries.push(Entry {
            n,
            frame,
            kind,
            reason,
            note: None,
            snap,
        });
        if run.entries.len() > KEEP {
            run.entries.remove(0);
        }
        Some(n)
    }

    /// A fresh first run, for a `start`.
    pub(crate) fn begin_strip(&mut self) {
        self.strip = Strip {
            runs: vec![Run {
                id: "r1".into(),
                from: None,
                next: 0,
                entries: Vec::new(),
            }],
            cur: 0,
        };
    }

    /// The run id the reply headers name.
    pub(crate) fn run_id(&self) -> String {
        self.strip
            .runs
            .get(self.strip.cur)
            .map(|r| r.id.clone())
            .unwrap_or_default()
    }

    /// Which run and which picture (indexes) an address names: `7` in the
    /// run being played, or `r1:7` (a run's own id, then its picture).
    fn find_picture(&self, spec: &str) -> Result<(usize, usize), String> {
        if self.strip.runs.is_empty() {
            return Err(err("no_walk", "there is no walk yet", "`start` begins one"));
        }
        let usage = "a picture number as `strip` lists it, or run:n such as r1:7";
        let (ri, num) = match spec.split_once(':') {
            Some((r, n)) => {
                let ri = self
                    .strip
                    .runs
                    .iter()
                    .position(|x| x.id == r)
                    .ok_or_else(|| err("no_run", format!("no run `{r}`"), "`runs` lists them"))?;
                (ri, n)
            }
            None => (self.strip.cur, spec),
        };
        let n: u32 = num
            .parse()
            .map_err(|_| err("usage", format!("`{spec}` is not a picture"), usage))?;
        let run = &self.strip.runs[ri];
        let ei = run.entries.iter().position(|e| e.n == n).ok_or_else(|| {
            err(
                "no_picture",
                format!("picture {n} of {} is not kept", run.id),
                "`strip` lists the pictures kept; the last 200 of a run are",
            )
        })?;
        Ok((ri, ei))
    }

    /// `strip [run]`: the pictures of a run, one short line each.
    pub(crate) fn strip_cmd(&self, args: &[&str]) -> String {
        if self.strip.runs.is_empty() {
            return err("no_walk", "there is no walk yet", "`start` begins one");
        }
        let ri = match args.first() {
            None => self.strip.cur,
            Some(id) => match self.strip.runs.iter().position(|r| r.id == *id) {
                Some(i) => i,
                None => return err("no_run", format!("no run `{id}`"), "`runs` lists them"),
            },
        };
        let run = &self.strip.runs[ri];
        let mut out = format!("strip {} ({} pictures kept)", run.id, run.entries.len());
        if run.entries.is_empty() {
            out.push_str("\n  no time has passed in this run yet");
        }
        for e in &run.entries {
            out.push_str(&format!(
                "\n  {:>3}  {}  {:<8} {}",
                e.n,
                mmss_of(e.frame),
                e.kind,
                e.reason
            ));
            if let Some(note) = &e.note {
                out.push_str(&format!("\n       note: {note}"));
            }
        }
        out
    }

    /// `note <n> <text>`: the tester's words on picture n.
    pub(crate) fn note_cmd(&mut self, args: &[&str]) -> String {
        let usage = "note <n> <text>, e.g. note 7 the gnawer came too soon";
        let Some((spec, text)) = args.split_first() else {
            return err("usage", "note wants a picture", usage);
        };
        if text.is_empty() {
            return err("usage", "note wants some words", usage);
        }
        match self.find_picture(spec) {
            Err(e) => e,
            Ok((ri, ei)) => {
                let id = self.strip.runs[ri].id.clone();
                let entry = &mut self.strip.runs[ri].entries[ei];
                entry.note = Some(text.join(" "));
                format!("noted {id}:{}", entry.n)
            }
        }
    }

    /// `shot <n>`: picture n again, drawn from its snapshot, and what it said.
    pub(crate) fn shot_cmd(&mut self, args: &[&str]) -> String {
        let Some(spec) = args.first() else {
            return err("usage", "shot wants a picture", "shot <n> or shot run:n");
        };
        let (ri, ei) = match self.find_picture(spec) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let (id, n, frame, kind, reason) = {
            let run = &self.strip.runs[ri];
            let e = &run.entries[ei];
            (
                run.id.clone(),
                e.n,
                e.frame,
                e.kind.clone(),
                e.reason.clone(),
            )
        };
        let snap = self.strip.runs[ri].entries[ei].snap.clone();
        match self.picture_of(&snap) {
            Ok(p) => format!(
                "pic {id}:{n} t={} {kind} {reason}\neye: {}",
                mmss_of(frame),
                p.display()
            ),
            Err(e) => err(
                "io",
                e,
                "--shots <dir> names a directory that can be written",
            ),
        }
    }

    /// The quick picture of a snapshot's game, as `sight` draws the live one.
    fn picture_of(&self, s: &Snap) -> Result<PathBuf, String> {
        let path = self.next_shot()?;
        let mut opts = eye::Options::new(480, 270);
        opts.game_lane = self.screen_on();
        opts.look = Some(eye::Look {
            aim: s.aim,
            pitch: s.pitch,
        });
        opts.names = false;
        opts.distant = eye::distant(&s.w, &s.meadow);
        let img = eye::draw_with(&s.w, 0, &opts);
        img.write_png(&path.to_string_lossy())
            .map_err(|e| format!("could not write {}: {e}", path.display()))?;
        Ok(path)
    }

    /// `runs`: each run, its parent and the picture it forks from.
    pub(crate) fn runs_cmd(&self) -> String {
        if self.strip.runs.is_empty() {
            return err("no_walk", "there is no walk yet", "`start` begins one");
        }
        let mut out = String::from("runs");
        for (i, r) in self.strip.runs.iter().enumerate() {
            let cur = if i == self.strip.cur {
                " (playing)"
            } else {
                ""
            };
            let from = match &r.from {
                None => "from start".to_string(),
                Some((p, n)) => format!("from {p}:{n}"),
            };
            out.push_str(&format!(
                "\n  {}  {from}, {} pictures{cur}",
                r.id,
                r.entries.len()
            ));
        }
        out
    }

    /// `fork <n|run:n> [then <command>]`: start a new run from picture n.
    pub(crate) fn fork_cmd(&mut self, args: &[&str]) -> String {
        let usage = "fork <n|run:n> [then <command>], e.g. fork 7 then go waterfall";
        let Some(spec) = args.first() else {
            return err("usage", "fork wants a picture", usage);
        };
        let then = match args.get(1) {
            None => None,
            Some(&"then") if args.len() > 2 => Some(args[2..].join(" ")),
            Some(&"then") => return err("usage", "then wants a command", usage),
            Some(other) => {
                return err("usage", format!("`{other}` is not `then`"), usage);
            }
        };
        let (ri, ei) = match self.find_picture(spec) {
            Ok(x) => x,
            Err(e) => return e,
        };
        let snap = (*self.strip.runs[ri].entries[ei].snap).clone();
        let n = self.strip.runs[ri].entries[ei].n;
        let parent = self.strip.runs[ri].id.clone();
        let id = fork_id(&self.strip.runs, &parent);
        self.restore(snap);
        self.strip.runs.push(Run {
            id: id.clone(),
            from: Some((parent.clone(), n)),
            next: 0,
            entries: Vec::new(),
        });
        self.strip.cur = self.strip.runs.len() - 1;
        let mut head = format!(
            "fork: run {id} from {parent}:{n} (t={})",
            mmss_of(self.w.frame)
        );
        if let Some(h) = self.in_hand() {
            head.push_str(&format!("\nin hand: {} (`go on` carries on)", h.words()));
        }
        match then {
            None => {
                // The screen as it was at the picture, with the observation.
                self.chain.need_obs = true;
                head
            }
            Some(cmd) => format!("{head}\n{}", self.command(&cmd)),
        }
    }

    /// The intent in hand, unless the body a `do` was about has since died.
    fn in_hand(&self) -> Option<&Held> {
        self.held.as_ref().filter(|h| match &h.what {
            Resume::Do(d) => !d
                .target
                .as_deref()
                .and_then(Ent::parse)
                .is_some_and(|e| self.has_fallen(e)),
            Resume::Bot { .. } => true,
        })
    }

    /// `go on [30s]`: carry on with the intent in hand.
    pub(crate) fn go_on(&mut self, args: &[&str]) -> String {
        let usage = "go on [30s]";
        if let Err(e) = self.can_run() {
            return e;
        }
        let Some(held) = self.in_hand().cloned() else {
            return err(
                "nothing_in_hand",
                "there is nothing to go on with",
                "say it: `go <target>`, `climb <target>`, `do <intent>`",
            );
        };
        let cap = match args {
            [] => held.cap,
            [t] if t.ends_with('s') => match crate::frames_of(t) {
                Some(n) => n,
                None => return err("usage", format!("`{t}` is not a time"), usage),
            },
            _ => return err("usage", "go on takes only a time", usage),
        };
        match held.what {
            Resume::Bot { verb, target, swim } => {
                let target = target.map(|mut t| {
                    // Which one a name came to was said when it was asked.
                    t.forget_said();
                    *t
                });
                self.run_bot(verb, target, swim, cap)
            }
            Resume::Do(d) => self.run_intent(d, cap),
        }
    }

    /// Put the game back to a snapshot: the World, its Meadow, and every
    /// piece of the bot's memory and the hand that was kept with it.
    fn restore(&mut self, s: Snap) {
        self.w = s.w;
        self.tape = Tape::begin(&self.w, BUILD);
        self.books = regions::Ledger::for_tape(&self.tape, &self.w, false);
        let _ = self.books.install_meadow(s.meadow);
        self.mem = s.mem;
        self.gov = s.gov;
        self.governed = s.governed;
        self.aim = s.aim;
        self.pitch = s.pitch;
        self.want = s.want;
        self.class = s.class;
        self.scn = s.scn;
        self.started = s.started;
        self.hp0 = s.hp0;
        self.bot_air = s.bot_air;
        self.bot_wet = s.bot_wet;
        self.bot_spent = s.bot_spent;
        self.bot_swim = s.bot_swim;
        self.camp = s.camp;
        self.morph = s.morph;
        self.max_hp = s.max_hp;
        self.last_seen = s.last_seen;
        self.lure_reached = s.lure_reached;
        self.lure_seen = s.lure_seen;
        self.lure_points = s.lure_points;
        self.progress = s.progress;
        self.wake = s.wake;
        self.windup_within = s.windup_within;
        self.bolted = s.bolted;
        self.stopped_kinds = s.stopped_kinds;
        self.hostile_kinds = s.hostile_kinds;
        self.heard = s.heard;
        self.parked = s.parked;
        self.over = s.over;
        self.held = s.held;
        self.intent = None;
        self.newcomers.clear();
        self.ran = 0;
        self.hunter = self.fresh_hunter();
    }
}

#[cfg(test)]
mod tests {
    use sim::V3;
    use sim::fixed::Fx;

    /// A fork has the swim memory its picture had: ground the bot gave up *after* the picture
    /// is not left alone in a fork from before it. Written into the memory by hand: it was a
    /// climb off a sunk stone, until the stone went (2026-12-24).
    #[test]
    fn a_fork_forgets_the_water_given_up_after_its_picture() {
        let at = |x: i32| V3::new(Fx::from_int(x), Fx::ZERO, Fx::ZERO);
        let mut s = crate::Session::new();
        s.run("start underfall novice");
        s.bot_spent.push(at(1));
        s.bot_swim = Some((at(2), 3.0, 4));
        let r = s.run("step 1");
        let pic: String = (r.split("pic=").nth(1))
            .unwrap_or_else(|| panic!("no picture: {r}"))
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        s.bot_spent.push(at(5));
        s.bot_swim = None;
        s.run(&format!("fork {pic}"));
        assert_eq!(s.bot_spent, vec![at(1)]);
        assert_eq!(s.bot_swim, Some((at(2), 3.0, 4)));
    }
}
