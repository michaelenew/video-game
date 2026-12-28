//! A run read back as a scene: space, screen, time and the world's answer.
//!
//! [`narrate`] replays a tape with `Tape::play` and, for every frame, is
//! shown the world before it, the inputs, and the world after. The
//! simulation keeps no event log, so a beat is found the way
//! `sound::cue::cues`, `view::hits` and `play::observe` find theirs: by
//! comparing the two worlds. The output is a pure function of the tape: the
//! same tape and options always give the same text.
//!
//! Four readers look at each frame pair, and each can be turned off
//! ([`Options`]):
//!
//! - **space**: metres from the fighter to what matters; how far a blow's
//!   volume ended from the middle of what it struck (`space::Volume`); the
//!   move's reach; the target's height against the fighter's.
//! - **screen**: where the target sits on the player's own screen, how many
//!   pixels across it is, whether it is off the screen or behind something,
//!   and what it lies under (`screen::Projected`).
//! - **time**: frames idle, a move's startup, active and recovery frames, the
//!   pause before a press, a press that changed nothing, a move thrown twice.
//! - **world**: the impact freeze, the damage number and where it rises, the
//!   sound cue, and what the target did in answer.
//!
//! Each beat is one sentence in the past tense with the measured cause inside
//! it. "Heavy" with no measure is a fault of the narrator.

use crate::screen::{self, Camera, Place};
use crate::space::{self, Volume};
use sim::critter::flag;
use sim::input::Input;
use sim::moves;
use sim::replay::{Tape, Unfed};
use sim::state::{Action, MAX_PLAYERS, World};
use sim::targets::{Click, Mark, Use};
use sim::{Class, TICK_HZ};
use view::hits::Hits;

/// What to narrate and how.
#[derive(Clone, Debug)]
pub struct Options {
    /// Whose camera, and whose run: the seat, from zero.
    pub seat: usize,
    /// Every blow, every target, shorter pauses, every move's frames.
    pub detail: bool,
    pub space: bool,
    pub screen: bool,
    pub time: bool,
    pub world: bool,
    /// A thing smaller than this many pixels across is a speck.
    pub speck_px: f32,
    /// The screen, in pixels.
    pub size: (usize, usize),
}

impl Default for Options {
    fn default() -> Options {
        Options {
            seat: 0,
            detail: false,
            space: true,
            screen: true,
            time: true,
            world: true,
            speck_px: screen::SPECK_PX,
            size: (1280, 760),
        }
    }
}

/// Frames a stretch with nothing in it must last to be told, by default,
/// and in detail: 0.4 s, and 0.1 s.
const PAUSE: u32 = 24;
const PAUSE_DETAIL: u32 = 6;
/// How often the screen is looked at for the next target coming or going.
const LOOK_EVERY: u32 = 6;
/// Looks a thing must keep its place for, to be told: 0.2 s, and one look.
const STEADY: u32 = 2;
/// Frames a press waits for its move to begin before it is a press that
/// changed nothing.
const PRESS_WAIT: u32 = 12;

/// One thing worth saying.
#[derive(Clone, Debug, PartialEq)]
struct Beat {
    /// The frame it began, from the start of the tape.
    at: u32,
    /// Told only with `--detail`.
    detail: bool,
    /// Said as a sentence of the line before it.
    attach: bool,
    text: String,
}

/// A body a blow can land on, as it stands.
#[derive(Clone, Debug)]
struct Subject {
    /// Who it is, as `view::hits` numbers its bodies (`Drawn::slot`).
    key: usize,
    /// What the narrator calls it.
    name: String,
    /// A course target, with its place in the course's table.
    role: Option<usize>,
    alive: bool,
    /// Blows left (a target) or health (anything else).
    health: i32,
    lo: [f32; 3],
    hi: [f32; 3],
    wave: u8,
    wrong: bool,
}

impl Subject {
    fn mid(&self) -> [f32; 3] {
        [
            (self.lo[0] + self.hi[0]) * 0.5,
            (self.lo[1] + self.hi[1]) * 0.5,
            (self.lo[2] + self.hi[2]) * 0.5,
        ]
    }

    fn width(&self) -> f32 {
        (self.hi[0] - self.lo[0]).max(self.hi[2] - self.lo[2])
    }

    fn height(&self) -> f32 {
        self.hi[1] - self.lo[1]
    }

    fn label(&self) -> &str {
        &self.name
    }
}

/// A box of `up` metres on a floor point, `half` each way.
fn column(foot: [f32; 3], half: f32, up: f32) -> ([f32; 3], [f32; 3]) {
    (
        [foot[0] - half, foot[1], foot[2] - half],
        [foot[0] + half, foot[1] + up, foot[2] + half],
    )
}

/// Everything in `w` a blow can land on: the course's targets as they
/// stand, the other fighters, and the creatures. A creature's box is a
/// plain column (3 m a side and tall): it is for where the number and the
/// blow sit, not for a hit test.
fn subjects(w: &World, seat: usize) -> Vec<Subject> {
    let mut out = Vec::new();
    if let Some(now) = w.standing_course() {
        let sp = w.critters.sp();
        for (slot, c) in w.critters.iter().enumerate() {
            if c.flags & flag::TARGET == 0 || !c.present() {
                continue;
            }
            let role = c.role as usize;
            let Some(t) = now.course.targets.get(role) else {
                continue;
            };
            let b = c.body(sp);
            let foot = screen::v3(b.foot);
            let (hl, hw) = (
                b.half_len.to_f32_for_render(),
                b.half_wid.to_f32_for_render(),
            );
            out.push(Subject {
                key: view::bars::CRITTERS_AT + slot,
                name: format!("target {}", role + 1),
                role: Some(role),
                alive: c.alive(),
                health: c.health as i32,
                lo: [foot[0] - hl, foot[1], foot[2] - hw],
                hi: [
                    foot[0] + hl,
                    foot[1] + b.height.to_f32_for_render(),
                    foot[2] + hw,
                ],
                wave: t.wave,
                wrong: t.wrong(),
            });
        }
    }
    for (i, m) in w.monsters.iter().enumerate() {
        let Some(m) = m else {
            continue;
        };
        let (lo, hi) = column(screen::v3(m.pos), 1.5, 3.0);
        out.push(Subject {
            key: i,
            name: format!("creature {}", i + 1),
            role: None,
            alive: m.health > 0,
            health: m.health,
            lo,
            hi,
            wave: 0,
            wrong: false,
        });
    }
    for (i, p) in w.players.iter().enumerate().take(w.present().max(1)) {
        if i == seat {
            continue;
        }
        let (lo, hi) = column(
            screen::v3(p.pos),
            screen::FIGHTER_WIDTH * 0.5,
            screen::FIGHTER_HEIGHT,
        );
        out.push(Subject {
            key: view::hits::FIGHTERS_AT + i,
            name: format!("fighter {}", i + 1),
            role: None,
            alive: p.health > 0,
            health: p.health,
            lo,
            hi,
            wave: 0,
            wrong: false,
        });
    }
    out
}

/// The target the fighter is after: the nearest of those standing in the
/// lowest wave left, not one that must not be struck.
fn next_of(subjects: &[Subject], feet: [f32; 3]) -> Option<usize> {
    let wave = subjects
        .iter()
        .filter(|s| s.alive && !s.wrong && s.role.is_some())
        .map(|s| s.wave)
        .min()?;
    subjects
        .iter()
        .enumerate()
        .filter(|(_, s)| s.alive && !s.wrong && s.role.is_some() && s.wave == wave)
        .min_by(|(_, a), (_, b)| {
            space::flat(a.mid(), feet)
                .partial_cmp(&space::flat(b.mid(), feet))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
}

/// A move's phase and kind: 0 startup, 1 active, 2 recovery.
fn phase(a: &Action) -> Option<(u8, u8)> {
    match *a {
        Action::Startup { kind, .. } => Some((kind, 0)),
        Action::Active { kind, .. } => Some((kind, 1)),
        Action::Recovery { kind, .. } => Some((kind, 2)),
        _ => None,
    }
}

/// A move under way, and what it has done so far.
#[derive(Clone, Debug)]
struct Going {
    kind: u8,
    /// The frame the button went down for it (or its first frame).
    pressed: u32,
    began: u32,
    landed: bool,
    /// The nearest its volume came to the middle of a standing target.
    nearest: Option<(f32, usize)>,
}

/// The click a mark asks for, in the class's own words.
fn click_name(class: Class, c: Click) -> &'static str {
    let i = match c {
        Click::Left => 0,
        Click::Middle => 1,
        Click::Right => 2,
    };
    moves::clicks(class).get(i).map_or("", |c| c.name)
}

/// What a mark asks of the fighter, in plain words.
pub fn asks(class: Class, mark: Mark) -> String {
    if mark.using == Use::Never {
        return "nothing: it must not be struck".to_string();
    }
    let Some(click) = mark.click else {
        return "any blow".to_string();
    };
    match mark.needs(class) {
        Some(n) => n.name.to_lowercase(),
        None => format!("the {}", click_name(class, click).to_lowercase()),
    }
}

fn secs(frames: u32) -> String {
    format!("{:.1} s", frames as f32 / TICK_HZ as f32)
}

fn sec(frames: u32) -> String {
    format!("{:.2} s", frames as f32 / TICK_HZ as f32)
}

fn metres(m: f32) -> String {
    format!("{m:.1} m")
}

fn pct(share: f32) -> String {
    format!("{:.0} %", share * 100.0)
}

fn digits(n: i32) -> usize {
    n.unsigned_abs().to_string().len()
}

/// The sound cue's wording: what struck, how hard, on what.
fn cue_words(p: &sound::Patch) -> Option<String> {
    match p {
        sound::Patch::Strike(s) => {
            let hard = if s.weight < 0.35 {
                "light"
            } else if s.weight < 0.7 {
                "middling"
            } else {
                "heavy"
            };
            Some(format!(
                "a {hard} {} strike (weight {:.2}, sharp {:.2})",
                format!("{:?}", s.material).to_lowercase(),
                s.weight,
                s.sharp
            ))
        }
        _ => None,
    }
}

/// Frames after a move ends in which a blow still counts as its own: what
/// it threw is in the air.
const GRACE: u32 = 90;

/// **The place where the verbs and the picture come from outside.** A beat
/// is told on three layers, in this order: the verbs (what the fighter did),
/// the picture (what is under and around her and how it is framed) and the
/// world (what the place forces, what answered). The readers in this file
/// are the material for all three; a `Hooks` adds sentences of another
/// maker's: a verb sheet's line for a move, and the surroundings of a
/// fighter. Both are optional: [`NoHooks`] says nothing.
pub trait Hooks {
    /// One sentence on what this move is in the class's verb sheet, told
    /// with a blow or a miss. `None`: nothing to add.
    fn verb(&self, _class: Class, _kind: u8, _move_name: &str) -> Option<String> {
        None
    }

    /// What is under and around the fighter in `world`: a pit, a floor,
    /// open sky, a wall. `None`: nothing to add.
    fn surroundings(&self, _world: &World, _seat: usize) -> Option<String> {
        None
    }
}

/// No hooks: the narrator's own readers only.
pub struct NoHooks;

impl Hooks for NoHooks {}

/// A move that ended with nothing struck, waiting out its grace.
#[derive(Clone, Debug)]
struct Missed {
    g: Going,
    ended: u32,
}

/// **Is the fighter doing nothing**: free to act, and pressing no button
/// that does anything (walking is allowed: it is nothing happening).
pub fn is_idle(bits: u16, action: &Action) -> bool {
    let acts = Input::LEFT
        | Input::MIDDLE
        | Input::RIGHT
        | Input::MECHANIC
        | Input::SHIFT
        | Input::SPACE
        | Input::CROUCH;
    bits & acts == 0 && matches!(action, Action::Free)
}

struct Narrator<'a> {
    o: &'a Options,
    hooks: &'a dyn Hooks,
    class: Class,
    first: u32,
    beats: Vec<Beat>,
    hits: Hits,
    heaviest: i32,
    prev_bits: u16,
    /// A press waiting to be answered by a move beginning.
    press: Option<(u32, u16)>,
    going: Option<Going>,
    pending: Vec<Missed>,
    /// The kind and nearest approach of the last move that missed.
    last_miss: Option<(u8, f32)>,
    last_blow: Option<u32>,
    next: Option<usize>,
    next_key: Option<usize>,
    /// Whether the next target was on the screen, as last settled; and a
    /// change being settled (state, first look, looks, words).
    shown: Option<bool>,
    settling: Option<(bool, u32, u32, String)>,
    quiet: Option<Quiet>,
    named: bool,
    blows: u32,
    misses: u32,
    stood: u32,
    last_clock: Option<u32>,
}

/// A stretch with nothing happening.
#[derive(Clone, Debug)]
struct Quiet {
    from: u32,
    frames: u32,
    walked: f32,
    from_gap: Option<f32>,
    to_gap: Option<f32>,
    last: [f32; 3],
}

/// The three layers of one beat's words, in the order they are told.
#[derive(Default)]
struct Layers {
    verbs: Vec<String>,
    picture: Vec<String>,
    world: Vec<String>,
}

impl Layers {
    /// Verbs first, then the picture, then the world.
    fn told(self, head: String) -> String {
        let parts: Vec<String> = [self.verbs, self.picture, self.world]
            .into_iter()
            .flatten()
            .collect();
        if parts.is_empty() {
            format!("{head}.")
        } else {
            format!("{head}: {}.", parts.join("; "))
        }
    }
}

impl<'a> Narrator<'a> {
    fn new(o: &'a Options, hooks: &'a dyn Hooks, first: u32) -> Narrator<'a> {
        Narrator {
            o,
            hooks,
            class: Class::Champion,
            first,
            beats: Vec::new(),
            hits: Hits::default(),
            heaviest: 1,
            prev_bits: 0,
            press: None,
            going: None,
            pending: Vec::new(),
            last_miss: None,
            last_blow: None,
            next: None,
            next_key: None,
            shown: None,
            settling: None,
            quiet: None,
            named: false,
            blows: 0,
            misses: 0,
            stood: 0,
            last_clock: None,
        }
    }

    fn say(&mut self, at: u32, detail: bool, text: String) {
        self.beats.push(Beat {
            at,
            detail,
            attach: false,
            text,
        });
    }

    fn camera(&self, w: &World, input: Input) -> Camera {
        Camera::of(w, self.o.seat, input, self.o.size.0, self.o.size.1)
    }

    fn at(&self, w: &World) -> u32 {
        w.frame.saturating_sub(self.first)
    }

    fn observe(&mut self, before: &World, inputs: [Input; MAX_PLAYERS], after: &World) {
        let seat = self.o.seat.min(MAX_PLAYERS - 1);
        let input = inputs[seat];
        let (b, a) = (&before.players[seat], &after.players[seat]);
        let t = self.at(after);
        let feet = screen::v3(a.pos);
        if !self.named {
            self.named = true;
            self.class = a.class;
            self.heaviest = moves::table(a.class)
                .iter()
                .map(|m| m.damage)
                .max()
                .unwrap_or(1)
                .max(1);
            self.introduce(before, input, self.at(before));
        }
        self.hits.frame(after, seat, self.heaviest);

        let subs_b = subjects(before, seat);
        let subs_a = subjects(after, seat);
        let volumes: Vec<Volume> = [space::volume(b), space::volume(a)]
            .into_iter()
            .flatten()
            .collect();

        // ---- presses --------------------------------------------------
        let watched = Input::LEFT | Input::MIDDLE | Input::RIGHT | Input::MECHANIC;
        let fresh = input.bits & !self.prev_bits & watched;
        if fresh != 0 && self.press.is_none() {
            self.press = Some((t, fresh));
        }
        self.prev_bits = input.bits;

        // ---- moves ----------------------------------------------------
        let (pb, pa) = (phase(&b.action), phase(&a.action));
        let begins = match (pb, pa) {
            (_, Some((_, 2))) | (_, None) => false,
            (None, Some(_)) => true,
            (Some((kb, fb)), Some((ka, fa))) => kb != ka || (fb == 2 && fa != 2),
        };
        if begins && let Some((kind, _)) = pa {
            let still_out = pb.is_some_and(|(_, f)| f != 2);
            self.move_begins(t, kind, still_out, &subs_b, feet);
        } else if pa.is_none() && self.going.is_some() {
            self.move_ends(t);
        }
        // How near the volume came to each body that stands.
        if let Some(g) = self.going.as_mut() {
            for s in subs_b.iter().filter(|s| s.alive && s.role.is_some()) {
                for v in &volumes {
                    let gap = v.gap(s.mid());
                    if g.nearest.is_none_or(|(n, _)| gap < n) {
                        g.nearest = Some((gap, s.role.unwrap_or(0)));
                    }
                }
            }
        }

        // ---- blows ----------------------------------------------------
        let mut cues = sound::cue::Cues::default();
        sound::cue::cues(before, after, &mut cues);
        for sb in &subs_b {
            let Some(sa) = subs_a.iter().find(|s| s.key == sb.key) else {
                continue;
            };
            if sa.health < sb.health || (sb.alive && !sa.alive) {
                self.blow(t, sb, sa, &volumes, feet, input, before, after, &cues);
            }
        }
        self.flush_misses(t, false);

        // ---- a press that changed nothing -----------------------------
        if let Some((at, bits)) = self.press {
            let answered = self.going.as_ref().is_some_and(|g| g.pressed >= at)
                || self.pending.iter().any(|m| m.g.pressed >= at)
                || self.last_blow.is_some_and(|f| f >= at);
            if answered {
                self.press = None;
            } else if t >= at + PRESS_WAIT {
                self.press = None;
                if self.o.time {
                    let what = self.button_words(bits);
                    let now = doing_words(&a.action);
                    self.say(
                        at,
                        false,
                        format!(
                            "At {} they pressed {what} and nothing began: {PRESS_WAIT} frames later they were still {now}.",
                            secs(at)
                        ),
                    );
                }
            }
        }

        // ---- quiet stretches ------------------------------------------
        let next_gap = self
            .next
            .and_then(|i| subs_a.get(i))
            .map(Subject::mid)
            .map(|m| space::flat(m, feet));
        if !is_idle(input.bits, &a.action) {
            self.end_quiet();
        } else {
            let q = self.quiet.get_or_insert(Quiet {
                from: t,
                frames: 0,
                walked: 0.0,
                from_gap: next_gap,
                to_gap: next_gap,
                last: feet,
            });
            q.frames += 1;
            q.walked += space::flat(q.last, feet);
            q.last = feet;
            q.to_gap = next_gap;
        }

        // ---- the next target ------------------------------------------
        let now = next_of(&subs_a, feet);
        let key = now.map(|i| subs_a[i].key);
        let changed = key != self.next_key;
        self.next = now;
        self.next_key = key;
        if changed && let Some(i) = now {
            self.target_comes_up(t, &subs_a[i], after, input, feet);
            self.shown = None;
            self.settling = None;
        }
        if let Some(i) = now
            && t % LOOK_EVERY == 0
        {
            self.glance(t, &subs_a[i], after, input);
        }

        // ---- the clock stopping ---------------------------------------
        let clock = after.standing_course().and_then(|s| s.time);
        if let Some(time) = clock
            && self.last_clock.is_none()
        {
            self.say(
                t,
                false,
                format!("The clock stopped at {} on the last target.", secs(time)),
            );
        }
        self.last_clock = clock;
    }

    fn button_words(&self, bits: u16) -> String {
        let mut names = Vec::new();
        for (bit, i) in [(Input::LEFT, 0), (Input::MIDDLE, 1), (Input::RIGHT, 2)] {
            if bits & bit != 0 {
                let n = moves::clicks(self.class).get(i).map_or("", |c| c.name);
                names.push(format!(
                    "the {} button ({})",
                    ["left", "middle", "right"][i],
                    n
                ));
            }
        }
        if bits & Input::MECHANIC != 0 {
            names.push("the class key".to_string());
        }
        names.join(" and ")
    }

    fn introduce(&mut self, w: &World, input: Input, at: u32) {
        let class = self.class;
        let mut text = format!("One {}", class.name());
        if let Some(s) = w.standing_course() {
            text += &format!(
                " ran the {} course (course {} of {}, {} targets). ",
                s.course.slug,
                s.number + 1,
                sim::targetcourses::COURSES.len(),
                s.course.targets.len()
            );
        } else {
            text += &format!(" played from frame {}. ", w.frame);
        }
        text += &format!(
            "The screen is {} by {} pixels, from seat {}'s own camera.",
            self.o.size.0,
            self.o.size.1,
            self.o.seat + 1
        );
        if let Some(s) = self.hooks.surroundings(w, self.o.seat) {
            text += &format!(" {s}");
        }
        self.say(at, false, text);
        if self.o.detail && self.o.screen {
            let hint = self.camera(w, input).hint_bar();
            self.say(
                at,
                true,
                format!(
                    "The hint bar fills {:.0} to {:.0} px across and {:.0} to {:.0} px down.",
                    hint.x0, hint.x1, hint.y0, hint.y1
                ),
            );
        }
        if self.o.detail {
            for s in subjects(w, self.o.seat).iter().filter(|s| s.role.is_some()) {
                self.say(
                    at,
                    true,
                    format!(
                        "{} stands {} up, {} wide and {} tall, in wave {}.",
                        s.label(),
                        metres(s.lo[1]),
                        metres(s.width()),
                        metres(s.height()),
                        s.wave + 1
                    ),
                );
            }
        }
    }

    /// The sentence for a target that has just become the next one: what is
    /// to be done (the verbs), where it stands and how it is framed (the
    /// picture), and what it asks (the world's demand).
    fn target_comes_up(&mut self, t: u32, s: &Subject, w: &World, input: Input, feet: [f32; 3]) {
        let mark = w.standing_course().and_then(|n| {
            let tg = n.course.targets.get(s.role?)?;
            Some(asks(self.class, tg.asks(s.health as i16)))
        });
        let mut l = Layers::default();
        if let Some(around) = self.hooks.surroundings(w, self.o.seat) {
            l.picture.push(around);
        }
        if self.o.space {
            let up = space::above(feet, s.mid()[1]) - screen::FIGHTER_HEIGHT * 0.5;
            l.picture.push(format!(
                "{} away along the floor, {} wide and {} tall, its middle {} {} the fighter's chest",
                metres(space::flat(s.mid(), feet)),
                metres(s.width()),
                metres(s.height()),
                metres(up.abs()),
                if up >= 0.0 { "above" } else { "below" }
            ));
        }
        if self.o.screen {
            let cam = self.camera(w, input);
            l.picture.push(self.screen_words(&cam, s, w, input));
        }
        if let Some(m) = mark {
            l.world.push(format!("it asks for {m}"));
        }
        let head = format!("At {} the next target was {}", secs(t), s.label());
        self.say(t, false, l.told(head));
    }

    /// Where a target sits on the screen, as clauses.
    fn screen_words(&self, cam: &Camera, s: &Subject, w: &World, input: Input) -> String {
        let p = cam.of_box(s.lo, s.hi);
        let mut out = match (p.place, p.share) {
            (Place::Behind, _) => "it was behind the camera".to_string(),
            (Place::Off(e), _) => format!(
                "it was off the screen, {} ({} px across)",
                e.word(),
                p.across.round()
            ),
            (_, Some([x, y])) => format!(
                "it sat {} across and {} down the screen, {} px across",
                pct(x),
                pct(y),
                p.across.round()
            ),
            _ => "it was not on the screen".to_string(),
        };
        if let Some(size) = p.size_word(cam.h as f32, self.o.speck_px) {
            out += &format!(
                " ({}: {:.1} % of the screen's height)",
                size.word(),
                p.across / cam.h as f32 * 100.0
            );
        }
        if let Some(r) = p.rect
            && p.seen()
        {
            let hint = cam.hint_bar();
            if hint.overlaps(&r) {
                out += &format!("; the hint bar covers {} of it", pct(r.covered_by(&hint)));
            }
            if let Some(own) = cam.own
                && own.overlaps(&r)
            {
                out += &format!(
                    "; the fighter's own body covers {} of it",
                    pct(r.covered_by(&own))
                );
            }
            if !screen::in_view(w, self.o.seat, input, screen::fx3(s.mid())) {
                out += "; something solid stood between the fighter and it";
            }
        }
        out
    }

    /// Every few frames: did the next target come onto the screen or leave it?
    fn glance(&mut self, t: u32, s: &Subject, w: &World, input: Input) {
        if !self.o.screen {
            return;
        }
        let cam = self.camera(w, input);
        let p = cam.of_box(s.lo, s.hi);
        let seen = p.seen() && screen::in_view(w, self.o.seat, input, screen::fx3(s.mid()));
        let words = match (p.place, seen) {
            (_, true) => format!(
                "{} came onto the screen, {} across and {} down, {} px across",
                s.label(),
                pct(p.share.map_or(0.0, |v| v[0])),
                pct(p.share.map_or(0.0, |v| v[1])),
                p.across.round()
            ),
            (Place::Off(e), _) => format!("{} went off the screen, {}", s.label(), e.word()),
            (Place::Behind, _) => format!("{} went behind the camera", s.label()),
            _ => format!("{} went out of sight behind something", s.label()),
        };
        let need = if self.o.detail { 1 } else { STEADY };
        match (&mut self.settling, self.shown) {
            (_, Some(now)) if now == seen => self.settling = None,
            (Some((state, _, count, _)), _) if *state == seen => *count += 1,
            _ => self.settling = Some((seen, t, 1, words)),
        }
        if let Some((state, since, count, text)) = self.settling.clone()
            && count >= need
        {
            let first = self.shown.is_none();
            self.shown = Some(state);
            self.settling = None;
            // The first look is told with the target; only a change after it.
            if !first {
                self.say(since, false, format!("At {} {}.", secs(since), text));
            }
        }
    }

    fn move_begins(&mut self, t: u32, kind: u8, still_out: bool, subs: &[Subject], feet: [f32; 3]) {
        let class = self.class;
        let m = moves::get(class, kind);
        if let Some(prev) = self.going.take() {
            // A second move begun while the first still had its hit to land.
            if self.o.time && still_out && !prev.landed && moves::get(class, prev.kind).strikes() {
                let first = moves::get(class, prev.kind);
                self.say(
                    t,
                    false,
                    format!(
                        "At {} they began {} while {} (begun at {}) had not landed: two moves thrown where one was still out.",
                        secs(t),
                        m.name,
                        first.name,
                        secs(prev.began)
                    ),
                );
            }
            self.close(prev, t);
        }
        let pressed = self.press.map_or(t, |(at, _)| at);
        self.going = Some(Going {
            kind,
            pressed,
            began: t,
            landed: false,
            nearest: None,
        });
        if self.o.detail {
            let mut text = format!("At {} they began {}", secs(t), m.name);
            if !m.strikes() {
                text += " (a move with no volume: movement)";
            }
            if self.o.time {
                let all = (m.startup + m.active + m.recovery) as u32;
                text += &format!(
                    ": {} frames of startup, {} active, {} of recovery ({} committed in all, {} from the press)",
                    m.startup,
                    m.active,
                    m.recovery,
                    sec(all),
                    sec(t.saturating_sub(pressed))
                );
            }
            if self.o.space && m.strikes() {
                text += &format!(
                    "; its reach is {} and its volume {} thick",
                    metres(m.reach.to_f32_for_render()),
                    metres(m.radius.to_f32_for_render() * 2.0)
                );
                if let Some(i) = self.next.and_then(|i| subs.get(i)) {
                    text += &format!(
                        ", with {} {} away",
                        i.label(),
                        metres(space::flat(i.mid(), feet))
                    );
                }
            }
            text.push('.');
            self.say(t, true, text);
        }
    }

    fn move_ends(&mut self, t: u32) {
        if let Some(g) = self.going.take() {
            self.close(g, t);
        }
    }

    /// A move is over: if it struck nothing yet, its effect may still be in
    /// the air, so it waits out [`GRACE`] before it is called a miss.
    fn close(&mut self, g: Going, t: u32) {
        if !g.landed && moves::get(self.class, g.kind).strikes() {
            self.pending.push(Missed { g, ended: t });
        }
    }

    /// Tell the misses whose grace has run out (all of them, at the end).
    fn flush_misses(&mut self, t: u32, all: bool) {
        let (old, keep): (Vec<Missed>, Vec<Missed>) = std::mem::take(&mut self.pending)
            .into_iter()
            .partition(|m| all || t.saturating_sub(m.ended) > GRACE);
        self.pending = keep;
        for m in old {
            self.miss(&m);
        }
    }

    fn miss(&mut self, miss: &Missed) {
        let g = &miss.g;
        self.misses += 1;
        let m = moves::get(self.class, g.kind);
        let mut l = Layers::default();
        if let Some(v) = self.hooks.verb(self.class, g.kind, m.name) {
            l.verbs.push(v);
        }
        if self.o.time {
            l.verbs.push(format!(
                "it held the fighter {} from the press to the end of its recovery",
                sec(miss.ended.saturating_sub(g.pressed))
            ));
            // The same move missing twice running.
            if let Some((kind, was)) = self.last_miss
                && kind == g.kind
            {
                l.verbs.push(format!(
                    "the second {} in a row to miss (the first came within {})",
                    m.name,
                    metres(was.max(0.0))
                ));
            }
        }
        if self.o.space
            && let Some((gap, role)) = g.nearest
        {
            l.picture.push(format!(
                "its volume came no nearer than {} to the middle of target {} (reach {}, radius {})",
                metres(gap.max(0.0)),
                role + 1,
                metres(m.reach.to_f32_for_render()),
                metres(m.radius.to_f32_for_render())
            ));
        }
        self.last_miss = Some((g.kind, g.nearest.map_or(0.0, |n| n.0)));
        let head = format!("At {} the {} struck nothing", secs(g.began), m.name);
        self.say(g.began, false, l.told(head));
    }

    #[allow(clippy::too_many_arguments)]
    fn blow(
        &mut self,
        t: u32,
        sb: &Subject,
        sa: &Subject,
        volumes: &[Volume],
        feet: [f32; 3],
        input: Input,
        before: &World,
        after: &World,
        cues: &sound::cue::Cues,
    ) {
        self.blows += 1;
        self.last_blow = Some(t);
        let class = self.class;
        let seat = self.o.seat.min(MAX_PLAYERS - 1);
        // Whose blow: the move out now, or one whose effect is in the air.
        let (by, thrown) = if let Some(g) = self.going.as_mut() {
            g.landed = true;
            (Some(g.clone()), false)
        } else if let Some(i) = self
            .pending
            .iter()
            .rposition(|m| t.saturating_sub(m.ended) <= GRACE)
        {
            (Some(self.pending.remove(i).g), true)
        } else {
            (None, false)
        };
        let m = by.as_ref().map(|g| moves::get(class, g.kind));
        let mut head = format!("At {} they struck {}", secs(t), sb.label());
        match (&m, &by) {
            (Some(m), Some(g)) if thrown => {
                head += &format!(
                    " with what the {} threw, {} after it began",
                    m.name,
                    sec(t.saturating_sub(g.began))
                )
            }
            (Some(m), _) => head += &format!(" with the {}", m.name),
            _ => head += " with something thrown earlier",
        }
        let mut l = Layers::default();

        // ---- the verbs ------------------------------------------------
        if let (Some(g), Some(m)) = (&by, &m)
            && let Some(v) = self.hooks.verb(class, g.kind, m.name)
        {
            l.verbs.push(v);
        }
        if self.o.time
            && let Some(g) = &by
            && !thrown
        {
            let mv = moves::get(class, g.kind);
            l.verbs.push(format!(
                "{} after the press, where the table has {} frames of startup",
                sec(t.saturating_sub(g.pressed)),
                mv.startup
            ));
        }

        // ---- the picture ----------------------------------------------
        if let Some(around) = self.hooks.surroundings(after, seat) {
            l.picture.push(around);
        }
        if self.o.space {
            let flat = space::flat(sb.mid(), feet);
            let up = sb.mid()[1] - feet[1] - screen::FIGHTER_HEIGHT * 0.5;
            let mut s = String::new();
            let near = volumes.iter().min_by(|a, b| {
                a.gap(sb.mid())
                    .partial_cmp(&b.gap(sb.mid()))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            if let (Some(v), false) = (near, thrown) {
                let gap = v.gap(sb.mid());
                s += &format!(
                    "the volume ended {} {} the middle of it, its tip {} from the fighter",
                    metres(gap.abs()),
                    if gap < 0.0 { "inside" } else { "short of" },
                    metres(space::distance(v.tip(feet), feet))
                );
                if let Some(m) = &m {
                    s += &format!(
                        " (reach {}, radius {})",
                        metres(m.reach.to_f32_for_render()),
                        metres(v.radius)
                    );
                }
                s += "; ";
            }
            s += &format!(
                "the target was {} away along the floor and {} tall against the fighter's {}, its middle {} {} the chest",
                metres(flat),
                metres(sb.height()),
                metres(screen::FIGHTER_HEIGHT),
                metres(up.abs()),
                if up >= 0.0 { "above" } else { "below" }
            );
            l.picture.push(s);
        }
        let number = self.hits.numbers(0.0).filter(|n| n.slot == sb.key).last();
        let cam = (self.o.screen || number.is_some()).then(|| self.camera(after, input));
        if self.o.screen
            && let Some(cam) = &cam
        {
            let p = cam.of_box(sb.lo, sb.hi);
            let mut s = match (p.place, p.share) {
                (Place::Behind, _) => "the target was behind the camera".to_string(),
                (Place::Off(e), _) => format!("the target was off the screen, {}", e.word()),
                (_, Some([x, y])) => format!(
                    "on the screen the target sat {} across and {} down, {} px across",
                    pct(x),
                    pct(y),
                    p.across.round()
                ),
                _ => String::new(),
            };
            if let Some(size) = p.size_word(cam.h as f32, self.o.speck_px) {
                s += &format!(" ({})", size.word());
            }
            l.picture.push(s);
            if let Some(n) = &number {
                l.picture.push(self.number_words(cam, sb, n));
            }
        }

        // ---- the world ------------------------------------------------
        if self.o.world {
            if let Some(n) = &number {
                l.world.push(format!(
                    "a {}{} came up",
                    n.amount,
                    if n.special { "!" } else { "" }
                ));
            }
            let (fb, fa) = (before.players[seat].frozen, after.players[seat].frozen);
            if fa > fb || fa > 0 {
                let hs = m.as_ref().map(|m| m.hitstop);
                l.world.push(format!(
                    "both bodies froze for {} frames{}",
                    fa,
                    hs.map_or(String::new(), |h| format!(
                        " (the move's impact freeze is {h})"
                    ))
                ));
            }
            if let Some(words) = cues.iter().find_map(|c| cue_words(&c.patch)) {
                l.world.push(format!("it sounded like {words}"));
            }
            l.world.push(if sb.role.is_some() {
                if !sa.alive {
                    format!("{} broke", sb.label())
                } else {
                    format!("{} had {} blows left", sb.label(), sa.health)
                }
            } else if !sa.alive {
                format!("{} went down", sb.label())
            } else {
                format!(
                    "{} lost {} health and had {} left",
                    sb.label(),
                    sb.health - sa.health,
                    sa.health
                )
            });
        }
        self.say(t, false, l.told(head));
    }

    /// Where the number started, how far it rises and what it lies under.
    fn number_words(&self, cam: &Camera, s: &Subject, n: &view::hits::Drawn) -> String {
        let k = cam.k();
        let at = n.at;
        let (Some(p), Some(q)) = (cam.project(at), cam.project([at[0], at[1] + 1.0, at[2]])) else {
            return "the number's start was behind the camera".to_string();
        };
        let metre = ((p.0 - q.0).powi(2) + (p.1 - q.1).powi(2)).sqrt() / k;
        let rise = n.rise(metre);
        let top = view::hits::THROW / view::hits::GRAVITY;
        let up = view::hits::THROW * top - 0.5 * view::hits::GRAVITY * top * top;
        let hop = [view::hits::DRIFT * top / view::hits::LIFE as f32, up];
        let low = p.1.max((rise + 70.0) * k);
        let peak = [p.0 + hop[0] * rise * k, low - hop[1] * rise * k];
        let tall = n.size(metre) * k;
        let figures = digits(n.amount) + n.special as usize;
        let rect = screen::number_rect(peak, tall, figures);
        let mut out = format!(
            "the {} rose {} px, from {} across and {} down to a peak {} across and {} down, {} px tall",
            n.amount,
            (hop[1] * rise).round(),
            pct(p.0 / cam.w as f32),
            pct(p.1 / cam.h as f32),
            pct(peak[0] / cam.w as f32),
            pct(peak[1] / cam.h as f32),
            tall.round()
        );
        if let Some(r) = cam.of_box(s.lo, s.hi).rect {
            let above = r.y0 - rect.y1;
            out += &format!(
                ", {} px {} the target's top",
                above.abs().round(),
                if above >= 0.0 { "above" } else { "inside" }
            );
        }
        if rect.y0 < 0.0 {
            out += ", running off the top of the screen";
        }
        if cam.hint_bar().overlaps(&rect) {
            out += ", lying over the hint bar";
        }
        if let Some(own) = cam.own
            && own.overlaps(&rect)
        {
            out += ", lying over the fighter's own body";
        }
        out
    }

    fn end_quiet(&mut self) {
        let Some(q) = self.quiet.take() else {
            return;
        };
        let walking = q.walked >= 0.3;
        if !walking {
            self.stood += q.frames;
        }
        let need = if self.o.detail { PAUSE_DETAIL } else { PAUSE };
        if q.frames < need || !self.o.time {
            return;
        }
        let mut text = if walking {
            format!("They then walked {} ({})", secs(q.frames), metres(q.walked))
        } else {
            format!("They then stood {}", secs(q.frames))
        };
        if self.o.space
            && let (Some(a), Some(b)) = (q.from_gap, q.to_gap)
            && (a - b).abs() >= 0.3
        {
            text += &format!(
                ", {} the next target from {} to {},",
                if b < a {
                    "closing on"
                } else {
                    "falling back from"
                },
                metres(a),
                metres(b)
            );
        }
        text += " with nothing happening.";
        self.beats.push(Beat {
            at: q.from,
            detail: q.frames < PAUSE,
            attach: true,
            text,
        });
    }

    fn finish(mut self, end: &World) -> String {
        let t = self.at(end);
        self.end_quiet();
        self.flush_misses(t, true);
        let mut beats = self.beats.clone();
        beats.sort_by_key(|b| b.at);
        let mut lines: Vec<String> = Vec::new();
        for b in beats.iter().filter(|b| self.o.detail || !b.detail) {
            match lines.last_mut() {
                Some(text) if b.attach => {
                    text.push(' ');
                    text.push_str(&b.text);
                }
                _ => lines.push(b.text.clone()),
            }
        }
        lines.push(format!(
            "The run lasted {}: {} blows landed, {} moves struck nothing, and the fighter stood still for {} in all.",
            secs(t),
            self.blows,
            self.misses,
            secs(self.stood)
        ));
        lines.join("\n") + "\n"
    }
}

fn doing_words(a: &Action) -> &'static str {
    match a {
        Action::Free => "free to act",
        Action::Startup { .. } => "in a move's startup",
        Action::Active { .. } => "in a move's active frames",
        Action::Recovery { .. } => "in a move's recovery",
        Action::Guard { .. } => "guarding",
        Action::BlockStun { .. } | Action::HitStun { .. } | Action::Stagger { .. } => "stunned",
        Action::Dodge { .. } => "dodging",
        Action::Held { .. } => "held",
        _ => "busy",
    }
}

/// **Narrate a recorded run**: the tape replayed, and what happened told as
/// a scene. The same tape and options always give the same text.
pub fn narrate(tape: &Tape, o: &Options) -> Result<String, String> {
    narrate_with(tape, o, &NoHooks)
}

/// [`narrate`], with a verb sheet's sentences and the fighter's surroundings
/// from outside ([`Hooks`]).
pub fn narrate_with(tape: &Tape, o: &Options, hooks: &dyn Hooks) -> Result<String, String> {
    let mut n = Narrator::new(o, hooks, tape.first_frame);
    let start = tape.world()?;
    let end = if start.standing_course().is_some() {
        tape.play(&mut Unfed, |b, i, a| n.observe(b, i, a))?
    } else {
        let mut books = regions::Ledger::for_tape(tape, &start, false);
        tape.play(&mut books, |b, i, a| n.observe(b, i, a))?
    };
    Ok(n.finish(&end))
}
