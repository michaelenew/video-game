//! **The verb sheet**: what each class can do with its hands and feet, measured
//! by running the real simulation, never typed in.
//!
//! The owner's point (docs/context/intent.md, "The game told in prose"): an
//! agent told "two moves where one would do" has to compare many pairs of moves
//! or do geometry from positions, which is what it is bad at. So the narrator's
//! unit is the **verb**, and the code does the comparing. This file is the
//! first half of that: for each of the five classes about a dozen verbs (a
//! single move, or a chain a player knows by name), each played in a real
//! [`World`] on an open flat floor with nothing in the way, and measured:
//!
//! - how far it carries her along the floor, flat, in metres;
//! - how high she gets (the peak above where she started) and where she ends;
//! - how long until she is standing and free again (`settle`), and how long
//!   until she can act at all (`acts`);
//! - the state it leaves her in, and what it spent (health, a charge, a bar);
//! - which other verbs can start straight after it.
//!
//! **The scripts are declarations, the numbers are measurements.** A script is
//! only which buttons are held for how many frames, looking at what; every
//! number on the sheet is read off the world after it ran. A change to the
//! Oven changes the sheet, which is the point of generating it.
//!
//! [`sheet`] builds one; [`Sheet::to_text`] prints it, one plain line a verb.
//! Output is deterministic: the simulation is, and nothing here reads a clock.
//! This crate is outside the simulation, so floats are allowed here.

use std::collections::BTreeSet;

use sim::arena::ArenaId;
use sim::class::{Class, Mechanic};
use sim::envelope;
use sim::fixed::Fx;
use sim::input::Input;
use sim::math::V3;
use sim::moves;
use sim::state::{Action, Player, World};

// ---------------------------------------------------------------------------
// Scripts
// ---------------------------------------------------------------------------

/// What the crosshair is on during a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    /// Level, straight along the way she faces.
    Level,
    /// A fixed pitch, in turns of 1/65536 (negative is down).
    Pitch(i16),
    /// The floor this many centimetres ahead of her feet.
    Floor(i32),
    /// Her own shadow, wherever it stands (the Reaver).
    Shadow,
}

/// One step of a verb's script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// These buttons, held for this many frames.
    Hold(u16, u16, Look),
    /// Nothing, until she is free to act again (at most this many frames).
    Free(u16),
    /// The word that asks for her class's ability (`Travel::ABILITY`), sent
    /// for two frames. It is on no button yet.
    Ability,
    /// These buttons, held until her feet are on the floor (at least a few
    /// frames, at most this many).
    Land(u16, u16, Look),
}

/// Which family a verb belongs to: what a stretch of play is matched against.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    /// Walking: a rate, so it scales with the distance asked.
    Walk,
    /// Everything else: one fixed measured thing.
    Fixed,
}

/// One verb: a name and the script that plays it.
#[derive(Clone, Debug)]
pub struct Verb {
    pub name: &'static str,
    /// A known chain of moves (as against one move).
    pub chain: bool,
    pub family: Family,
    /// What is true before it starts, when the verb needs something the
    /// stage does not give (the Dual mage's bars filled).
    pub prep: Prep,
    pub steps: Vec<Step>,
}

/// A premise a verb is measured under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prep {
    None,
    /// Both of the Dual mage's bars filled to the top: a major (Abyss on Q,
    /// Judgement on E) needs its bar at `tuning::major_needs`, a full bar.
    BarsFull,
    /// The Blood mage's heart meter full: `E` plants a Heart only then
    /// (`Player::heart_ready`).
    HeartFull,
    /// Standing six metres from the far wall, which something thrown can bite.
    NearWall,
}

const W: u16 = Input::W;

fn hold(frames: u16, bits: u16) -> Step {
    Step::Hold(frames, bits, Look::Level)
}

fn verb(name: &'static str, steps: Vec<Step>) -> Verb {
    Verb {
        name,
        chain: false,
        family: Family::Fixed,
        prep: Prep::None,
        steps,
    }
}

fn chain(name: &'static str, steps: Vec<Step>) -> Verb {
    Verb {
        chain: true,
        ..verb(name, steps)
    }
}

/// The verbs every class has: the stick, the jump and the dodge.
fn shared() -> Vec<Verb> {
    vec![
        Verb {
            family: Family::Walk,
            ..verb("Walk", vec![hold(30, W)])
        },
        verb(
            "Jump",
            vec![hold(24, W | Input::SPACE), Step::Land(W, 0, Look::Level)],
        ),
        verb("Dodge", vec![hold(2, Input::SHIFT | W), Step::Free(60)]),
        chain(
            "Jump into airdodge",
            vec![
                hold(14, W | Input::SPACE),
                hold(2, W | Input::SHIFT),
                Step::Land(W, 0, Look::Level),
            ],
        ),
    ]
}

/// The class's own verbs, in the order the sheet prints them.
pub fn verbs(class: Class) -> Vec<Verb> {
    let mut all = shared();
    let tap = |bits: u16| vec![hold(2, bits), Step::Free(120)];
    let air = |bits: u16| {
        vec![
            hold(16, W | Input::SPACE),
            hold(2, bits),
            Step::Land(W, 0, Look::Level),
        ]
    };
    let rise = |bits: u16| vec![hold(2, Input::SPACE | bits), Step::Land(W, 0, Look::Level)];
    let (l, m, r) = (Input::LEFT, Input::MIDDLE, Input::RIGHT);
    let (q, e) = (Input::SPECIAL, Input::MECHANIC);
    match class {
        Class::Champion => {
            let swing = |bits: u16| hold(2, bits);
            all.extend([
                verb("Sword", tap(l)),
                verb("Hammer", tap(m)),
                verb("Spear", tap(r)),
                chain(
                    "Sword then sword then sword",
                    vec![
                        swing(l),
                        Step::Free(120),
                        swing(l),
                        Step::Free(120),
                        swing(l),
                        Step::Free(120),
                    ],
                ),
                chain(
                    "Sword then sword then the third attack held",
                    vec![
                        swing(l),
                        Step::Free(120),
                        swing(l),
                        Step::Free(120),
                        hold(70, l),
                        Step::Free(180),
                    ],
                ),
                chain(
                    "Spear, spear, then the third attack held (Heaven-piercer)",
                    vec![
                        swing(r),
                        Step::Free(120),
                        swing(r),
                        Step::Free(120),
                        hold(70, r),
                        Step::Free(180),
                    ],
                ),
                verb("Rush", vec![hold(2, e), Step::Free(120)]),
                chain(
                    "Rush then pole vault",
                    vec![
                        hold(6, e),
                        Step::Hold(2, r, Look::Pitch(-(1 << 13))),
                        Step::Land(0, 0, Look::Level),
                    ],
                ),
                verb("Rising cut (jump with sword)", rise(l)),
                chain("Jump then aerial hammer", air(m)),
                verb("Bear (the ability)", vec![Step::Ability, Step::Free(240)]),
            ]);
        }
        Class::ShadowReaver => {
            let send = Step::Hold(2, r, Look::Floor(800));
            let send_and_wait = Step::Hold(30, r, Look::Floor(800));
            all.extend([
                verb("Reave", tap(l)),
                verb("Shuriken", tap(m)),
                verb("Sentence", tap(e)),
                verb("Send the shadow", vec![send, Step::Free(120)]),
                chain(
                    "Send the shadow then dash to it",
                    vec![
                        send_and_wait,
                        Step::Hold(7, Input::SHIFT | W, Look::Shadow),
                        Step::Free(120),
                    ],
                ),
                chain(
                    "Send the shadow then dash to it then jump out of the dash",
                    vec![
                        send_and_wait,
                        Step::Hold(7, Input::SHIFT | W, Look::Shadow),
                        hold(8, Input::SPACE | W),
                        Step::Land(W, 0, Look::Level),
                    ],
                ),
                verb("Gallows (jump with left click)", rise(l)),
                verb("Tumble (jump with middle click)", rise(m)),
                chain("Jump then plunge", air(l)),
                chain("Jump then fan of blades", air(m)),
                verb("Lotus", tap(q)),
                verb("Lever (the ability)", vec![Step::Ability, Step::Free(240)]),
            ]);
        }
        Class::Elementalist => {
            let raise = Step::Hold(2, l, Look::Floor(250));
            all.extend([
                verb("Raise a stone ahead", vec![raise, Step::Free(60)]),
                chain(
                    "Raise a stone ahead then jump onto it",
                    vec![
                        raise,
                        hold(24, 0),
                        hold(20, W | Input::SPACE),
                        Step::Land(W, 0, Look::Level),
                    ],
                ),
                verb("Fire pillar", tap(m)),
                verb("Air ball", tap(r)),
                verb("Bolt", tap(q)),
                verb("Cataclysm", tap(e)),
                verb("Earth jump (jump with left click)", rise(l)),
                verb("Fire fountain (jump with middle click)", rise(m)),
                verb("Updraft (jump with right click)", rise(r)),
                chain("Jump then fire carpet", air(m)),
                chain("Jump then landfall", air(l)),
                verb("Vise (the ability)", vec![Step::Ability, Step::Free(240)]),
            ]);
        }
        Class::BloodMage => {
            all.extend([
                verb("Rend", tap(l)),
                verb("Black spike", tap(m)),
                verb("Sweep", tap(r)),
                verb(
                    "Cast (sweep held)",
                    vec![Step::Hold(40, r, Look::Floor(1000)), Step::Free(180)],
                ),
                Verb {
                    prep: Prep::NearWall,
                    ..chain(
                        "Cast then dash to the scythe",
                        vec![
                            Step::Hold(40, r, Look::Pitch(0)),
                            Step::Hold(30, 0, Look::Pitch(0)),
                            Step::Hold(2, l, Look::Pitch(0)),
                            Step::Free(240),
                        ],
                    )
                },
                Verb {
                    prep: Prep::HeartFull,
                    ..verb("Heart (needs a full heart meter first)", tap(e))
                },
                verb("Coagulate", tap(q)),
                verb("Rising rend (jump with left click)", rise(l)),
                verb("Rising reap (jump with right click)", rise(r)),
                chain("Jump then rising spike", air(m)),
                verb("Thorns (the ability)", vec![Step::Ability, Step::Free(240)]),
            ]);
        }
        Class::DualMage => {
            all.extend([
                verb("Dark auto", tap(l)),
                verb("Light auto", tap(r)),
                verb("Chain", tap(m)),
                verb("Chain held", vec![hold(70, m), Step::Free(180)]),
                chain(
                    "Chain then jump out of it",
                    vec![
                        hold(2, m),
                        hold(10, 0),
                        hold(24, W | Input::SPACE),
                        Step::Land(W, 0, Look::Level),
                    ],
                ),
                chain(
                    "Chain held then jump out of it",
                    vec![
                        hold(70, m),
                        hold(24, W | Input::SPACE),
                        Step::Land(W, 0, Look::Level),
                    ],
                ),
                verb("Annihilation (both clicks)", tap(l | r)),
                Verb {
                    prep: Prep::BarsFull,
                    ..verb("Abyss (needs a full dark bar first)", tap(q))
                },
                Verb {
                    prep: Prep::BarsFull,
                    ..verb("Judgement (needs a full light bar first)", tap(e))
                },
                verb(
                    "Twin lance (the ability)",
                    vec![Step::Ability, Step::Free(240)],
                ),
                chain("Jump then dark auto", air(l)),
            ]);
        }
        _ => {}
    }
    all
}

// ---------------------------------------------------------------------------
// The stage and the runner
// ---------------------------------------------------------------------------

/// Facing along +z, the way the open column of the proving ground runs.
const FACING: u16 = Input::QUARTER_TURN;
/// Where she starts: the far end of the clear column, centimetres.
const START: (i32, i32) = (0, -1250);

/// The open flat stage: the proving ground's middle column, clear of its two
/// platforms and its walls, the other fighter put far into a corner.
fn stage(class: Class) -> World {
    let mut w = World::versus_in([class, Class::Champion], ArenaId::PROVING_GROUND);
    w.players[1].health = i32::MAX / 2;
    let cm = |n: i32| Fx::from_int(n).div(Fx::from_int(100));
    w.players[1].pos = V3::new(cm(1300), Fx::ZERO, cm(1300));
    let p = &mut w.players[0];
    p.pos = V3::new(cm(START.0), Fx::ZERO, cm(START.1));
    p.vel = V3::ZERO;
    p.facing = V3::new(Fx::ZERO, Fx::ZERO, Fx::ONE);
    p.grounded = true;
    if let Mechanic::Shadow(_) = p.mechanic {
        p.mechanic = Mechanic::Shadow(sim::class::Shadow::attending(p.pos, p.facing));
    }
    // A few quiet frames, so nothing she starts is half done.
    for _ in 0..8 {
        envelope::tick(&mut w, Input::aimed(0, FACING));
    }
    w
}

/// Metres, from the simulation's fixed point.
pub fn metres(x: Fx) -> f64 {
    x.raw() as f64 / 65536.0
}

/// Seconds for a number of frames.
pub fn seconds(frames: u32) -> f64 {
    frames as f64 / sim::TICK_HZ as f64
}

/// The first thing a frame began: the beat a verb is recognised by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Beat {
    /// A move began; its slot.
    Attack(u8),
    /// A dodge began.
    Dodge,
    /// Her feet left the floor.
    Liftoff,
    /// A stone was set down.
    Place,
}

fn stones(p: &Player) -> usize {
    match p.mechanic {
        Mechanic::Structures(s) => s.iter().filter(|x| x.is_some()).count(),
        _ => 0,
    }
}

/// What began between two frames of one fighter, if anything.
pub fn beat_of(before: &Player, after: &Player) -> Option<Beat> {
    let began = |a: Action| match a {
        Action::Startup { kind, .. } | Action::Channel { kind, .. } => Some(kind),
        _ => None,
    };
    if let Some(k) = began(after.action)
        && began(before.action) != Some(k)
    {
        return Some(Beat::Attack(k));
    }
    if matches!(after.action, Action::Dodge { .. })
        && !matches!(before.action, Action::Dodge { .. })
    {
        return Some(Beat::Dodge);
    }
    if stones(after) > stones(before) {
        return Some(Beat::Place);
    }
    if before.grounded && !after.grounded && after.vel.y.raw() > 0 {
        return Some(Beat::Liftoff);
    }
    None
}

/// The input for one frame of a step, looking where it says.
fn input_for(w: &World, bits: u16, look: Look) -> Input {
    let p = &w.players[0];
    let at = |ahead_cm: i32| {
        let cm = |n: i32| Fx::from_int(n).div(Fx::from_int(100));
        let flat = V3::new(p.facing.x, Fx::ZERO, p.facing.z);
        let spot = p.pos.add(flat.scale(cm(ahead_cm)));
        let floor = w.terrain().ground_under(V3::new(spot.x, p.pos.y, spot.z));
        V3::new(spot.x, floor, spot.z)
    };
    match look {
        Look::Level => Input::aimed(bits, FACING),
        Look::Pitch(pitch) => Input::looking_at(bits, FACING, pitch),
        Look::Floor(ahead) => {
            let (_, pitch) = envelope::look_at(w, at(ahead));
            Input::looking_at(bits, FACING, pitch)
        }
        Look::Shadow => match sim::shadow::of(p) {
            Some(s) => {
                let (yaw, pitch) = envelope::look_at(w, s.pos);
                Input::looking_at(bits, yaw, pitch)
            }
            None => Input::aimed(bits, FACING),
        },
    }
}

/// Everything one run of a verb measured.
#[derive(Clone)]
pub struct Measure {
    /// Frames from the first press until she is standing and free again.
    pub settle: u32,
    /// Frames from the first press until she can act, after the last press began.
    pub acts: u32,
    /// Flat distance from where she started to where she settled.
    pub flat: f64,
    /// The highest she got above where she started.
    pub peak: f64,
    /// Where she ended, above where she started (negative is a drop).
    pub net: f64,
    /// Standing or airborne at the moment she could act again.
    pub airborne_when_free: bool,
    /// What it cost, in words.
    pub spent: BTreeSet<&'static str>,
    /// The moves that began, by slot, in order.
    pub began: Vec<u8>,
    /// The first beat, and the frame it came on.
    pub first: Option<(u32, Beat)>,
    /// The world on the frame she could act again.
    pub free_world: Option<World>,
}

/// What a verb has spent so far, read off a fighter: the words for the sheet.
fn spent_between(start: &Player, now: &Player, spent: &mut BTreeSet<&'static str>) {
    if now.health < start.health {
        spent.insert("health");
    }
    if now.grey > start.grey {
        spent.insert("grey health");
    }
    match (start.mechanic, now.mechanic) {
        (Mechanic::Forms { .. }, Mechanic::Forms { recharge, .. }) if recharge > 0 => {
            spent.insert("the Rush charge");
        }
        (
            Mechanic::Meter {
                dark: d0,
                light: l0,
                ..
            },
            Mechanic::Meter { dark, light, .. },
        ) => {
            if (dark.raw() - d0.raw()).abs() > 65536 {
                spent.insert("the dark bar");
            }
            if (light.raw() - l0.raw()).abs() > 65536 {
                spent.insert("the light bar");
            }
        }
        (Mechanic::Shadow(_), Mechanic::Shadow(s)) if s.doing != sim::class::Ghost::Attending => {
            spent.insert("the shadow sent out");
        }
        _ => {}
    }
}

/// Make the premise of a verb true of a world.
fn prepare(w: &mut World, prep: Prep) {
    if prep == Prep::NearWall {
        let p = &mut w.players[0];
        p.pos = V3::new(p.pos.x, p.pos.y, Fx::from_int(8));
        // The shadow, if she has one, goes with her.
        if let Mechanic::Shadow(_) = p.mechanic {
            p.mechanic = Mechanic::Shadow(sim::class::Shadow::attending(p.pos, p.facing));
        }
    }
    if prep == Prep::BarsFull
        && let Mechanic::Meter { dark, light, .. } = &mut w.players[0].mechanic
    {
        // The top of the bar, and never under what a major needs.
        let top = sim::tuning::meter_max().max(sim::tuning::major_needs());
        *dark = Fx::from_int(top);
        *light = Fx::from_int(top);
    }
    if prep == Prep::HeartFull {
        w.players[0].heart_meter = sim::tuning::heart_meter_full().clamp(0, u16::MAX as i32) as u16;
    }
}

/// Play a verb from the start of the open stage and measure it.
pub fn measure(class: Class, v: &Verb) -> Measure {
    let mut w = stage(class);
    prepare(&mut w, v.prep);
    play(w, v)
}

/// One run in progress: the world and everything read off it so far.
struct Run {
    w: World,
    start: Player,
    frame: u32,
    /// The frame the last press began on; she can act again after it.
    pressed: Option<u32>,
    m: Measure,
}

impl Run {
    fn tick(&mut self, bits: u16, look: Look, ability: bool) {
        let mut input = input_for(&self.w, bits, look);
        if ability {
            input.travel = sim::input::Travel::ABILITY;
        }
        let was = self.w.players[0];
        envelope::tick(&mut self.w, input);
        let now = self.w.players[0];
        self.frame += 1;
        // Every move that ran, by slot: not the channel in front of one.
        if !matches!(now.action, Action::Channel { .. })
            && let Some(k) = now.action.attack_kind()
            && (matches!(was.action, Action::Channel { .. }) || was.action.attack_kind() != Some(k))
            && self.m.began.last() != Some(&k)
        {
            self.m.began.push(k);
        }
        if let Some(b) = beat_of(&was, &now) {
            if self.m.first.is_none() {
                self.m.first = Some((self.frame, b));
            }
        }
        self.m.peak = self.m.peak.max(metres(now.pos.y.sub(self.start.pos.y)));
        spent_between(&self.start, &now, &mut self.m.spent);
        // Free to act on a frame after the last press began.
        if self.m.free_world.is_none()
            && self.pressed.is_some_and(|at| self.frame > at)
            && now.action.actionable()
        {
            self.m.acts = self.frame;
            self.m.airborne_when_free = !now.grounded;
            self.m.free_world = Some(self.w.clone());
        }
    }

    /// A press begins: she must be free again after it.
    fn press(&mut self) {
        self.pressed = Some(self.frame);
        self.m.free_world = None;
    }

    fn settled(&self) -> bool {
        let p = &self.w.players[0];
        let still = p.vel.x.abs().raw() + p.vel.z.abs().raw() < 6000;
        p.grounded && p.action.actionable() && still
    }
}

fn play(w: World, v: &Verb) -> Measure {
    let start = w.players[0];
    let mut run = Run {
        w,
        start,
        frame: 0,
        pressed: None,
        m: Measure {
            settle: 0,
            acts: 0,
            flat: 0.0,
            peak: 0.0,
            net: 0.0,
            airborne_when_free: false,
            spent: BTreeSet::new(),
            began: Vec::new(),
            first: None,
            free_world: None,
        },
    };
    for step in &v.steps {
        match *step {
            Step::Hold(n, bits, look) => {
                if bits != 0 {
                    run.press();
                }
                for _ in 0..n {
                    run.tick(bits, look, false);
                }
            }
            Step::Land(bits, most, look) => {
                if bits != 0 {
                    run.press();
                }
                for i in 0..(if most == 0 { 240 } else { most }) {
                    run.tick(bits, look, false);
                    if i > 2 && run.w.players[0].grounded {
                        break;
                    }
                }
            }
            Step::Free(most) => {
                for i in 0..most {
                    // Two quiet frames at least: a press is let go on one.
                    if i >= 2 && run.w.players[0].action.actionable() && run.w.players[0].grounded {
                        break;
                    }
                    run.tick(0, Look::Level, false);
                }
            }
            Step::Ability => {
                run.press();
                for _ in 0..2 {
                    run.tick(0, Look::Level, true);
                }
            }
        }
    }
    // A rate verb is read where its script ends; everything else, once she is
    // standing still and free.
    if v.family == Family::Fixed {
        for _ in 0..240 {
            if run.settled() {
                break;
            }
            run.tick(0, Look::Level, false);
        }
    }
    let mut m = run.m;
    if m.free_world.is_none() {
        m.acts = run.frame;
        m.airborne_when_free = !run.w.players[0].grounded;
        m.free_world = Some(run.w.clone());
    }
    let end = run.w.players[0].pos;
    m.settle = run.frame;
    m.flat = metres(V3::new(end.x.sub(start.pos.x), Fx::ZERO, end.z.sub(start.pos.z)).flat_len());
    m.net = metres(end.y.sub(start.pos.y));
    m
}

/// Does `v`'s first press do something within a few frames of this world?
fn starts_from(w: &World, v: &Verb) -> bool {
    let mut w = w.clone();
    let mut frames = 0;
    for step in &v.steps {
        let (n, bits, look) = match *step {
            Step::Hold(n, bits, look) => (n, bits, look),
            Step::Land(bits, _, look) => (6, bits, look),
            Step::Free(_) => return false,
            Step::Ability => (2, 0, Look::Level),
        };
        for _ in 0..n {
            let mut input = input_for(&w, bits, look);
            if *step == Step::Ability {
                input.travel = sim::input::Travel::ABILITY;
            }
            let was = w.players[0];
            envelope::tick(&mut w, input);
            if beat_of(&was, &w.players[0]).is_some() {
                return true;
            }
            frames += 1;
            if frames >= 6 {
                return false;
            }
        }
    }
    false
}

// ---------------------------------------------------------------------------
// The sheet
// ---------------------------------------------------------------------------

/// What state a verb leaves her in at the moment she can act again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaves {
    Standing,
    Airborne,
}

/// One measured line of the sheet.
#[derive(Clone, Debug)]
pub struct Line {
    pub name: &'static str,
    pub chain: bool,
    pub family: Family,
    /// Flat distance covered, metres.
    pub flat: f64,
    /// The highest she gets above where she began, metres.
    pub peak: f64,
    /// Where she ends above where she began, metres.
    pub net: f64,
    /// Seconds until she is standing and free again.
    pub settle: f64,
    /// Seconds until she can act again.
    pub acts: f64,
    pub leaves: Leaves,
    pub spent: Vec<&'static str>,
    /// The names of the moves that began, by the game's own names.
    pub moves: Vec<&'static str>,
    /// Which verbs can start straight after this one.
    pub then: Vec<&'static str>,
    /// Which verbs cannot (the other half of the same list).
    pub not_then: Vec<&'static str>,
}

/// A class's whole sheet.
#[derive(Clone, Debug)]
pub struct Sheet {
    pub class: Class,
    pub lines: Vec<Line>,
}

/// The walking speed on the sheet, metres a second (the sheet's own Walk line).
pub fn pace(lines: &[Line]) -> f64 {
    lines
        .iter()
        .find(|l| l.family == Family::Walk)
        .map_or(0.0, |l| l.flat / l.settle.max(1e-9))
}

/// Build the sheet for a class by running the simulation. Takes under a
/// second or two; deterministic.
pub fn sheet(class: Class) -> Sheet {
    let all = verbs(class);
    let start = stage(class);
    let ran: Vec<Measure> = all.iter().map(|v| measure(class, v)).collect();
    let can_start: Vec<bool> = all.iter().map(|_| true).collect();
    let _ = can_start;
    let mut lines = Vec::new();
    for (i, v) in all.iter().enumerate() {
        let m = &ran[i];
        let mut then = Vec::new();
        let mut not_then = Vec::new();
        if let Some(free) = &m.free_world {
            for (j, b) in all.iter().enumerate() {
                if b.family == Family::Walk || j == i {
                    continue;
                }
                // B must do something from rest too, or its first press means nothing.
                // A gated verb is on no follow-up list: it follows nothing
                // unless its gate is met, and its own line says what it needs.
                if matches!(b.prep, Prep::BarsFull | Prep::HeartFull) || !starts_from(&start, b) {
                    continue;
                }
                if starts_from(free, b) {
                    then.push(b.name);
                } else {
                    not_then.push(b.name);
                }
            }
        }
        lines.push(Line {
            name: v.name,
            chain: v.chain,
            family: v.family,
            flat: m.flat,
            peak: m.peak,
            net: m.net,
            settle: seconds(m.settle),
            acts: seconds(m.acts),
            leaves: if m.airborne_when_free {
                Leaves::Airborne
            } else {
                Leaves::Standing
            },
            spent: m.spent.iter().copied().collect(),
            moves: m.began.iter().map(|k| moves::get(class, *k).name).collect(),
            then,
            not_then,
        });
    }
    Sheet { class, lines }
}

/// A length in metres for a sentence: one decimal, no trailing ".0".
pub fn m(x: f64) -> String {
    let s = format!("{:.1}", x);
    s.strip_suffix(".0").map_or(s.clone(), str::to_string)
}

/// Seconds for a sentence: one decimal.
pub fn s(x: f64) -> String {
    format!("{:.1}", x)
}

impl Line {
    /// The line in plain words.
    pub fn to_text(&self) -> String {
        let covers = if self.flat < 0.15 {
            format!("stays where she stands for {} s", s(self.settle))
        } else {
            format!("covers {} m flat in {} s", m(self.flat), s(self.settle))
        };
        let height = if self.net > 0.3 {
            format!("ends {} m higher", m(self.net))
        } else if self.peak < 0.15 {
            "climbs nothing".to_string()
        } else {
            format!("climbs up to {} m", m(self.peak))
        };
        let acts = if self.acts < 0.05 {
            "she can act at once".to_string()
        } else {
            format!("she can act again after {} s", s(self.acts))
        };
        let leaves = match self.leaves {
            Leaves::Standing => "standing",
            Leaves::Airborne => "in the air",
        };
        let mut out = format!(
            "{}: {}, {}, {}, leaves her {}",
            self.name, covers, height, acts, leaves
        );
        if !self.spent.is_empty() {
            out.push_str(&format!(", spends {}", self.spent.join(" and ")));
        }
        out.push_str("; ");
        if self.family == Family::Walk {
            out.push_str("any verb can follow it.");
        } else if self.not_then.is_empty() {
            out.push_str("any other verb can follow it at once.");
        } else if self.then.len() > self.not_then.len() {
            out.push_str(&format!(
                "any verb can follow it at once except: {}.",
                self.not_then.join(", ")
            ));
        } else if self.then.is_empty() {
            out.push_str("no other verb can follow it at once.");
        } else {
            out.push_str(&format!("can be followed by: {}.", self.then.join(", ")));
        }
        out
    }
}

impl Sheet {
    /// The whole sheet: a heading and one plain line a verb.
    pub fn to_text(&self) -> String {
        let mut out = format!(
            "Verb sheet for the {} (measured by running the game on open flat ground):\n",
            self.class.name()
        );
        for l in &self.lines {
            out.push_str(&l.to_text());
            out.push('\n');
        }
        out
    }

    /// The walking pace on this sheet, metres a second.
    pub fn pace(&self) -> f64 {
        pace(&self.lines)
    }
}
