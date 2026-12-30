//! A replay: a fight's start, and every frame's inputs.
//!
//! The simulation is a pure function of `(state, inputs)`, so a fight is
//! completely described by where it started and what was pressed. That is a
//! few kilobytes for a minute of play, it is exact, and it is what lets a
//! fight somebody played be put back through the harness that judges the
//! scripted hunter -- the inputs of a person, measured the way the bot's are.
//! See `docs/design/replays.md`.
//!
//! Two halves. A [`Start`] is a fight as the settings that start it -- both
//! classes, the creature, its temper, the arena, how many seats are played --
//! and [`Start::world`] is **the** way a world is built from those settings:
//! the game's picker and this file build the same world because they are the
//! same function. A [`Tape`] is a start and the inputs that followed it, with
//! the start world's checksum (so a tape whose start was edited outside the
//! settings -- a capture's `SHOT_BARS`, say -- is known not to replay) and the
//! end's (so a replay can prove it reproduced the fight, bit for bit).
//!
//! **Text, one line per frame**, so a replay can be read, diffed and pasted.
//! Eight hex words a line -- bits, aim, pitch and travel for each fighter --
//! and `xN` where a line repeats, which is most of any stretch without the
//! mouse moving. A ten-minute hunt is about a megabyte; a minute of versus a
//! hundred kilobytes.
//!
//! **Online, a tape also keeps the link** ([`Link`]): one `net` line a
//! second of how the connection and this machine were doing -- the ping, the
//! rollbacks, the frames spent waiting for the friend, the slowest frame --
//! so "it got laggy over there" can be found on the tape and put beside
//! where the two of you were. None of it is needed to rebuild the fight;
//! it is what the fight felt like from one side of the line.
//!
//! Nothing here runs inside a frame. Recording is the game's business
//! (`crates/game`), and it records *into* a `Vec` that grows -- which is why
//! this is the one module of `sim` that allocates, and why it is read by the
//! tools and the game's menu rather than by `World::advance`.

use crate::arena::{self, ArenaId};
use crate::class::ALL_CLASSES;
use crate::crowd::{Aggregate, MAX_STREAMS};
use crate::fixed::Fx;
use crate::input::{Input, Tune};
use crate::math::V3;
use crate::species::{self, SpeciesId};
use crate::state::MAX_PLAYERS;
use crate::{Class, World};

/// The format's version, the first line of every tape. Two added the link's
/// `online` and `net` lines; a version one tape still reads, with no link.
/// Three is four fighters: four inputs a frame, and `p3`/`p4` on the start
/// line. A frame line from an older tape holds two, and reads with the other
/// seats sending nothing. Four is a knob of the Oven moved in a match: an
/// `@frame tune seat cell value` line before the frame that carried it.
pub const VERSION: u32 = 4;

/// A fight as the settings that start it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Start {
    pub classes: [Class; MAX_PLAYERS],
    /// The creature hunted, or `None` for fighting each other.
    pub hunt: Option<SpeciesId>,
    /// Where. `None` is the fight's own place: the creature's arena, or the
    /// proving ground for versus.
    pub arena: Option<ArenaId>,
    pub temper: u8,
    /// How many fighters are played: one to four ([`World::seated`]).
    pub seats: u8,
    /// Versus rounds open with a pick and lock the classes after it
    /// ([`World::drafting`]): what the game plays, and not what a bare
    /// harness fight is.
    pub draft: bool,
    /// A developer's world (`World::dev`): the only one where a grant is
    /// heard. Written as `dev=1` only when set, so an older tape reads as
    /// it did, and a tape recorded in one plays back to the same checksum.
    pub dev: bool,
    /// A place set up by a flag that the other settings do not describe.
    /// Written as `scene=` only when set, so an older tape reads as it did.
    pub scene: Option<Scene>,
}

mod camp;
pub use camp::Camp;

/// A start of its own: see [`Start::scene`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// Broken ground to try (`--heave`, [`World::heave_range`]).
    Heave,
    /// A challenge course that is not the first (`--course`,
    /// [`World::yard`]).
    Course(u8),
    /// A saved hunter, back at the first hunt.
    Harrow(Camp),
    /// The opening rehearsal. Store the tail's initial random state, since
    /// two command-line seeds can produce the same state at birth.
    Opening(u32),
    /// A free hunt in the bowl. Standoff in metres and initial random state.
    Ambush { standoff: u8, luck: u32 },
    /// The column hauling the cart before the attack.
    Column,
    /// The same crew on the last bend of the trail.
    Approach,
}

impl Start {
    /// **The one way a world is built from its settings.** The game's picker
    /// calls this, and so does a replay, so the two cannot drift.
    pub fn world(&self) -> World {
        if let Some(Scene::Harrow(camp)) = self.scene {
            return camp.world(self);
        }
        if let Some(Scene::Ambush { standoff, luck }) = self.scene {
            let mut w = World::ambush_with_seats(self.classes, self.seats, standoff as i32, 1)
                .developer(self.dev);
            w.bred.live[0].brain.rng[0] = luck;
            return w;
        }
        if let Some(Scene::Opening(luck)) = self.scene {
            let mut w = if self.arena == Some(ArenaId::UNDERFALL) {
                World::bowl_intro(crate::scene::SHOWN)
            } else {
                World::intro_scene(crate::scene::SHOWN)
            }
            .developer(self.dev);
            w.bred.live[0].brain.rng[0] = luck;
            return w;
        }
        if self.scene == Some(Scene::Approach) {
            return crate::scene::column::approach().developer(self.dev);
        }
        if self.scene == Some(Scene::Column) {
            return crate::scene::column::world().developer(self.dev);
        }
        if self.scene == Some(Scene::Heave) {
            return World::heave_range([self.classes[0], self.classes[1]])
                .seated(self.seats)
                .developer(self.dev);
        }
        if let Some(Scene::Course(k)) = self.scene {
            return World::yard(self.classes, k as usize)
                .seated(self.seats)
                .developer(self.dev);
        }
        let w = match (self.hunt, self.arena) {
            (Some(s), Some(a)) => World::hunt_in(self.classes, herd_of(s), a),
            (Some(s), None) => World::hunt_of(self.classes, s),
            (None, Some(a)) => World::versus_in(self.classes, a),
            (None, None) => World::with_classes(self.classes),
        };
        w.tempered(self.temper)
            .seated(self.seats)
            .drafting(self.draft)
            .developer(self.dev)
    }

    /// The settings a world was started from, read back off it: the inverse
    /// of [`Start::world`] for any world a start can build. A world built
    /// some other way (the Pair with a third creature) comes out as the
    /// nearest start, which is what the tape's start checksum is for.
    pub fn of(w: &World) -> Start {
        // The Underfall's herd is the place's own (`underfall::stock`), not a
        // hunt it was started with.
        let hunt = w
            .hunted()
            .into_iter()
            .flatten()
            .next()
            .filter(|_| !crate::underfall::is(w.arena));
        let own = match hunt {
            Some(s) => arena::for_species(s).id,
            None => ArenaId::PROVING_GROUND,
        };
        Start {
            classes: w.players.map(|p| p.class),
            hunt,
            arena: (w.arena != own).then_some(w.arena),
            temper: w.temper(),
            seats: w.seats,
            draft: w.draft,
            dev: w.dev,
            scene: match w.standing_course() {
                Some(s) if s.number > 0 => Some(Scene::Course(s.number as u8)),
                _ if crate::scene::column::is(w) => Some(if crate::scene::column::at_bend(w) {
                    Scene::Approach
                } else {
                    Scene::Column
                }),
                _ if matches!(w.arena, ArenaId::HIGH_PLANE | ArenaId::UNDERFALL)
                    && w.cart.there
                    && w.players.map(|p| p.class) == crate::scene::CLASSES
                    && crate::breed::quarry::is(&w.bred.live[0]) =>
                {
                    Some(Scene::Opening(w.bred.live[0].brain.rng[0]))
                }
                _ => crate::breed::quarry::ambush(&w.bred.live[0])
                    .map(|standoff| Scene::Ambush {
                        standoff,
                        luck: w.bred.live[0].brain.rng[0],
                    })
                    .or_else(|| (w.heave.line == crate::heave::RANGE_LINE).then_some(Scene::Heave)),
            },
        }
        .tidied()
    }

    /// **The classes of seats nobody plays are the first seat's**, the way
    /// [`World::seats_of`] fills them -- so a start read off a world, and
    /// one read off a line that never names them, are the same start. The
    /// first two are always kept: versus stands two bodies up whatever the
    /// seats ([`World::present`]).
    pub fn tidied(mut self) -> Start {
        let named = (self.seats as usize).clamp(2, MAX_PLAYERS);
        let first = self.classes[0];
        for c in self.classes.iter_mut().skip(named) {
            *c = first;
        }
        self
    }

    /// `p1=champion p2=bulwark hunt=ridgeback temper=0 seats=1`, with
    /// `arena=<slug>` when the place is not the fight's own, and `p3`/`p4`
    /// when those seats are played. The names are the ones the game's flags
    /// take, so the line reads like a command.
    pub fn to_line(&self) -> String {
        let mut out = format!(
            "p1={} p2={}",
            class_slug(self.classes[0]),
            class_slug(self.classes[1])
        );
        for (i, class) in self.classes.iter().enumerate().skip(2) {
            if i < self.seats as usize {
                out.push_str(&format!(" p{}={}", i + 1, class_slug(*class)));
            }
        }
        if let Some(s) = self.hunt {
            out.push_str(&format!(" hunt={}", s.get().slug()));
        }
        if let Some(a) = self.arena {
            out.push_str(&format!(" arena={}", a.get().slug()));
        }
        out.push_str(&format!(" temper={} seats={}", self.temper, self.seats));
        if self.draft {
            out.push_str(" draft=1");
        }
        if self.dev {
            out.push_str(" dev=1");
        }
        match self.scene {
            Some(Scene::Harrow(camp)) => out.push_str(&format!(" scene=harrow-{}", camp.encode())),
            Some(Scene::Opening(luck)) => out.push_str(&format!(" scene=opening-{luck}")),
            Some(Scene::Ambush { standoff, luck }) => {
                out.push_str(&format!(" scene=ambush-{standoff}-{luck}"))
            }
            Some(Scene::Approach) => out.push_str(" scene=approach"),
            Some(Scene::Column) => out.push_str(" scene=column"),
            Some(Scene::Heave) => out.push_str(" scene=heave"),
            Some(Scene::Course(k)) => {
                out.push_str(" scene=");
                out.push_str(crate::targets::course(k as usize).slug);
            }
            None => {}
        }
        out
    }

    /// The inverse of [`Start::to_line`]. Unknown words are ignored, so a
    /// tape from a build with a flag this one lacks still opens.
    pub fn parse(line: &str) -> Result<Start, String> {
        let mut start = Start {
            classes: [Class::Bulwark; MAX_PLAYERS],
            hunt: None,
            arena: None,
            temper: 0,
            seats: 2,
            draft: false,
            dev: false,
            scene: None,
        };
        for word in line.split_whitespace() {
            let Some((key, value)) = word.split_once('=') else {
                continue;
            };
            match key {
                "p1" | "p2" | "p3" | "p4" | "p5" | "p6" | "p7" | "p8" => {
                    // A Recruit can be recorded without becoming a class
                    // that versus and the class picker offer players.
                    let class = if value == "recruit" {
                        Class::Recruit
                    } else {
                        class_named(value).ok_or_else(|| format!("no class is called {value:?}"))?
                    };
                    let seat = usize::from(key.as_bytes()[1] - b'1');
                    start.classes[seat.min(MAX_PLAYERS - 1)] = class;
                }
                "hunt" => {
                    start.hunt = Some(
                        species::named(value)
                            .ok_or_else(|| format!("no creature is called {value:?}"))?
                            .id,
                    );
                }
                "arena" => {
                    start.arena = Some(
                        arena::named(value)
                            .ok_or_else(|| format!("no arena is called {value:?}"))?
                            .id,
                    );
                }
                "temper" => start.temper = value.parse().map_err(|_| "bad temper")?,
                "seats" => start.seats = value.parse().map_err(|_| "bad seats")?,
                "draft" => start.draft = value == "1",
                "dev" => start.dev = value == "1",
                "scene" => {
                    start.scene = Some(match value {
                        "column" => Scene::Column,
                        name if name.starts_with("ambush-") => {
                            let (range, luck) = name["ambush-".len()..]
                                .split_once('-')
                                .ok_or("bad ambush")?;
                            let standoff =
                                range.parse::<u8>().map_err(|_| "bad ambush distance")?;
                            if !(1..=crate::underfall::bowl::TAIL_CLEAR / 100)
                                .contains(&(standoff as i32))
                            {
                                return Err("bad ambush distance".into());
                            }
                            Scene::Ambush {
                                standoff,
                                luck: luck.parse().map_err(|_| "bad ambush luck")?,
                            }
                        }
                        "approach" => Scene::Approach,
                        "heave" => Scene::Heave,
                        name if name.starts_with("harrow-") => {
                            Scene::Harrow(Camp::parse(&name[7..]).ok_or("bad camp")?)
                        }
                        other if other.starts_with("opening-") => Scene::Opening(
                            other["opening-".len()..]
                                .parse()
                                .map_err(|_| "bad opening luck")?,
                        ),
                        other => match crate::targets::named(other) {
                            Some(k) => Scene::Course(k as u8),
                            None => return Err(format!("no scene is called {value:?}")),
                        },
                    });
                }
                _ => {}
            }
        }
        Ok(start.tidied())
    }
}

/// As many of a species as its hunt holds: two for the Pair, one for the rest.
pub fn herd_of(species: SpeciesId) -> [Option<SpeciesId>; crate::monster::MAX_MONSTERS] {
    let mut herd = [None; crate::monster::MAX_MONSTERS];
    let bodies = (species.get().fight.bodies as usize).clamp(1, crate::monster::MAX_MONSTERS);
    for slot in herd.iter_mut().take(bodies) {
        *slot = Some(species);
    }
    herd
}

/// A class's name as a flag takes it: lower case, no space.
pub fn class_slug(c: Class) -> String {
    c.name().to_lowercase().replace(' ', "")
}

/// A class by its flag name, or any unambiguous prefix of one; the three
/// short names the game's flags also take.
pub fn class_named(name: &str) -> Option<Class> {
    let n = name.to_lowercase().replace([' ', '_', '-'], "");
    ALL_CLASSES
        .iter()
        .copied()
        .find(|c| class_slug(*c) == n)
        .or_else(|| match n.as_str() {
            "reaver" | "shadow" => Some(Class::ShadowReaver),
            "blood" => Some(Class::BloodMage),
            "dual" => Some(Class::DualMage),
            _ => ALL_CLASSES
                .iter()
                .copied()
                .find(|c| !n.is_empty() && class_slug(*c).starts_with(&n)),
        })
}

/// Something that changed outside the inputs, on a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// The number of played seats changed (the game's dummy keys), which
    /// takes effect at the next fresh fight.
    Seats(u8),
    /// **A seat is stood somewhere**, facing a way: how a harness starts a
    /// fight part of the way through a place (`play`'s `start underfall top`),
    /// on the tape so that the tape replays. Raw fixed point, the world's own
    /// frame: the feet, and the facing's `x` and `z`.
    Stand {
        seat: u8,
        at: [i32; 3],
        facing: [i32; 2],
    },
}

impl Event {
    /// Make the change.
    pub fn apply(self, w: &mut World) {
        match self {
            Event::Seats(n) => w.seats = n,
            Event::Stand { seat, at, facing } => {
                if let Some(p) = w.players.get_mut(seat as usize) {
                    let [x, y, z] = at.map(Fx::from_raw);
                    p.pos = V3::new(x, y, z);
                    p.vel = V3::ZERO;
                    p.facing = V3::new(Fx::from_raw(facing[0]), Fx::ZERO, Fx::from_raw(facing[1]));
                    // **As if she had stood here a while**: a fall is measured from
                    // here. Left as the spawn's, a harness that rehearses a hop
                    // before the first frame reads a drop from the top as free.
                    p.grounded = true;
                    p.falling_from(y);
                }
            }
        }
    }

    /// The event's words on its tape line.
    fn to_words(self) -> String {
        match self {
            Event::Seats(n) => format!("seats {n}"),
            Event::Stand { seat, at, facing } => format!(
                "stand {seat} {} {} {} {} {}",
                at[0], at[1], at[2], facing[0], facing[1]
            ),
        }
    }
}

/// **One second of a match against a person, as this machine saw it.** The
/// game fills one in as it plays (`crates/game/src/online.rs`) and puts it on
/// the tape when the second is up; `hunt --bin replay` lays them beside where
/// the fighters were. Counts are over the second; the rest are as they stood
/// at its end, or the worst of it where it says so.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// The world's frame when the second was up.
    pub frame: u32,
    /// The round trip to the friend's machine, in milliseconds.
    pub ping: u32,
    /// Frames this machine was ahead of the friend's (negative: behind).
    pub ahead: i32,
    /// Rollbacks: a frame reloaded because a guess about the friend was wrong.
    pub rollbacks: u32,
    /// Frames simulated again by them.
    pub resimulated: u32,
    /// The longest of them, in frames.
    pub deepest: u32,
    /// Ticks not played because the friend's inputs were too far behind --
    /// the game standing still waiting, which is what lag feels like.
    pub stalls: u32,
    /// Ticks held back on purpose for being ahead (`online::pace`).
    pub held: u32,
    /// The longest frame this machine drew, wall clock, in milliseconds.
    pub slowest: u32,
    /// The most time one tick spent simulating -- rollback and all -- in
    /// microseconds.
    pub sim_us: u32,
    /// Packets sent and not yet acknowledged, and the bandwidth sent.
    pub queue: u32,
    pub kbps: u32,
    /// The friend's game went silent at some point in the second.
    pub quiet: bool,
}

impl Link {
    /// `net <frame> ping=… ahead=…`: named, so a reader can skip a word it
    /// does not know and a person can read the line.
    fn to_line(self) -> String {
        format!(
            "net {} ping={} ahead={} rollbacks={} resimulated={} deepest={} stalls={} held={} slowest={} sim={} queue={} kbps={} quiet={}",
            self.frame,
            self.ping,
            self.ahead,
            self.rollbacks,
            self.resimulated,
            self.deepest,
            self.stalls,
            self.held,
            self.slowest,
            self.sim_us,
            self.queue,
            self.kbps,
            u8::from(self.quiet)
        )
    }

    fn parse(rest: &str) -> Option<Link> {
        let mut words = rest.split_whitespace();
        let mut link = Link {
            frame: words.next()?.parse().ok()?,
            ..Link::default()
        };
        for word in words {
            let Some((key, value)) = word.split_once('=') else {
                continue;
            };
            let n = || value.parse::<u32>().ok();
            match key {
                "ping" => link.ping = n()?,
                "ahead" => link.ahead = value.parse().ok()?,
                "rollbacks" => link.rollbacks = n()?,
                "resimulated" => link.resimulated = n()?,
                "deepest" => link.deepest = n()?,
                "stalls" => link.stalls = n()?,
                "held" => link.held = n()?,
                "slowest" => link.slowest = n()?,
                "sim" => link.sim_us = n()?,
                "queue" => link.queue = n()?,
                "kbps" => link.kbps = n()?,
                "quiet" => link.quiet = value != "0",
                _ => {}
            }
        }
        Some(link)
    }
}

/// **What a frame is fed beside its inputs**: the crowd field's aggregates
/// due at it (`World::advance_with`, [`crate::crowd`]). The game keeps them
/// on the region ledger, which is a crate above this one; a tape played
/// without them is a different fight from the one the game played as soon
/// as the first aggregate is due, so the judge plays it with the ledger
/// (`regions::Ledger`'s `Feed`) and [`Unfed`] is for a fight that was
/// never fed, the way a harness plays one.
pub trait Feed {
    /// The tape is about to be played from `start`.
    fn begin(&mut self, tape: &Tape, start: &World);
    /// What frame `before.frame + 1` is fed, as `before` is advanced by
    /// `inputs` into it.
    fn due(
        &mut self,
        before: &World,
        inputs: [Input; MAX_PLAYERS],
    ) -> ([Aggregate; MAX_STREAMS], usize);
    /// What the Meadow has due at frame `before.frame + 1` (`crate::meadow`),
    /// asked after [`Feed::due`]. Nothing, for a feed with no Meadow.
    fn reports(
        &mut self,
        _before: &World,
    ) -> ([crate::meadow::Report; crate::meadow::PER_DUE], usize) {
        (
            [crate::meadow::Report::default(); crate::meadow::PER_DUE],
            0,
        )
    }
    /// The frame was made: `after` is the world it made.
    fn kept(&mut self, after: &World);
}

/// Nothing fed: `World::advance`, frame after frame.
pub struct Unfed;

impl Feed for Unfed {
    fn begin(&mut self, _: &Tape, _: &World) {}
    fn due(&mut self, _: &World, _: [Input; MAX_PLAYERS]) -> ([Aggregate; MAX_STREAMS], usize) {
        ([Aggregate::NONE; MAX_STREAMS], 0)
    }
    fn kept(&mut self, _: &World) {}
}

/// A fight, recorded: where it started and what was pressed.
#[derive(Clone, Debug, PartialEq)]
pub struct Tape {
    pub start: Start,
    /// The frame the start world was at. Zero for a fight from the top; a
    /// tape begun mid-session keeps the frame count it found.
    pub first_frame: u32,
    /// `World::state_checksum` of the start world, as it was in the game.
    pub start_hash: u64,
    /// The Oven's hash when it was recorded. A different tuning is a
    /// different fight from the same inputs, and this is how a replay says
    /// so rather than merely failing to match.
    pub tuning: u64,
    /// The build that recorded it.
    pub build: String,
    /// `frames[i]` took the world from `first_frame + i` to the next frame.
    pub frames: Vec<[Input; MAX_PLAYERS]>,
    /// Changes outside the inputs, by the frame they happened before.
    pub events: Vec<(u32, Event)>,
    /// The frame and `state_checksum` the fight ended on, once finished.
    pub end: Option<(u32, u64)>,
    /// Against a person: which seat this machine played and its input
    /// delay, and the link a second at a time. `None` and empty offline.
    pub online: Option<(u8, u8)>,
    pub link: Vec<Link>,
}

/// About twenty minutes at 60 Hz: what a tape holds before it grows.
const RESERVED: usize = 72_000;

impl Tape {
    /// Begin recording from this world, as it is.
    pub fn begin(w: &World, build: &str) -> Tape {
        Tape {
            start: Start::of(w),
            first_frame: w.frame,
            start_hash: w.state_checksum(),
            tuning: crate::oven::hash(),
            build: build.to_string(),
            frames: Vec::with_capacity(RESERVED),
            events: Vec::new(),
            end: None,
            online: None,
            link: Vec::new(),
        }
    }

    /// Record the inputs that advance the world from `frame`. By frame rather
    /// than appended, so a rollback that re-advances a frame overwrites what
    /// it predicted with what was confirmed.
    ///
    /// As many inputs as the caller has seats for; the rest send nothing.
    pub fn record<const N: usize>(&mut self, frame: u32, wire: [Input; N]) {
        const { assert!(N >= 1 && N <= MAX_PLAYERS, "one to four inputs") };
        let mut inputs = [Input::default(); MAX_PLAYERS];
        inputs[..N].copy_from_slice(&wire);
        let Some(i) = frame.checked_sub(self.first_frame) else {
            return;
        };
        let i = i as usize;
        if i < self.frames.len() {
            self.frames[i] = inputs;
        } else {
            self.frames.resize(i, [Input::default(); MAX_PLAYERS]);
            self.frames.push(inputs);
        }
        self.end = None;
    }

    /// Forget everything from `frame` on: the world was rewound to it.
    pub fn rewind_to(&mut self, frame: u32) {
        let keep = frame.saturating_sub(self.first_frame) as usize;
        self.frames.truncate(keep);
        self.events.retain(|(f, _)| (*f as usize) < keep);
        self.link.retain(|l| l.frame <= frame);
        self.end = None;
    }

    /// Note a change made outside the inputs before `frame` is advanced.
    pub fn note(&mut self, frame: u32, event: Event) {
        if let Some(i) = frame.checked_sub(self.first_frame) {
            self.events.push((i, event));
        }
    }

    /// A second of the link is up: keep it.
    pub fn measure(&mut self, link: Link) {
        self.link.push(link);
    }

    /// Where the fight stands now, for the end line.
    pub fn finish(&mut self, w: &World) {
        self.end = Some((w.frame, w.state_checksum()));
    }

    /// How many frames are on it.
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// The start world, rebuilt from the settings and checked against the
    /// hash of the one the game had. `Err` when the two differ: the game's
    /// start was edited some way the settings do not describe.
    pub fn world(&self) -> Result<World, String> {
        let mut w = self.start.world();
        w.frame = self.first_frame;
        let have = w.state_checksum();
        // Earlier bowl tapes recorded an already discovered quarry. Only
        // accept that start if the whole old world matches its checksum.
        if have != self.start_hash
            && matches!(self.start.scene, Some(Scene::Opening(_)))
            && w.arena == ArenaId::UNDERFALL
        {
            crate::breed::quarry::convoy_lure(&mut w.bred.live[0], false);
            if w.state_checksum() == self.start_hash {
                return Ok(w);
            }
        }
        if have != self.start_hash
            && let Some(old) = self.champions_unseated()
        {
            return Ok(old);
        }
        if have != self.start_hash {
            return Err(format!(
                "the start world does not match: the tape says {:016x}, this build makes {:016x} from `{}`{}",
                self.start_hash,
                have,
                self.start.to_line(),
                if crate::oven::hash() != self.tuning {
                    " (the tuning differs too)"
                } else {
                    ""
                }
            ));
        }
        Ok(w)
    }

    /// **A tape saved before 2026-10-24**: the game filled the seats nobody
    /// plays with the Champion, where its line says player one's class, so
    /// its start is the line's with those seats the Champion. That world, if
    /// it is the one the tape's checksum names.
    fn champions_unseated(&self) -> Option<World> {
        let mut start = self.start;
        let named = (start.seats as usize).clamp(2, MAX_PLAYERS);
        for c in start.classes.iter_mut().skip(named) {
            *c = Class::Champion;
        }
        let mut w = start.world();
        w.frame = self.first_frame;
        (w.state_checksum() == self.start_hash).then_some(w)
    }

    /// Play the tape through, from its start world, showing every frame to
    /// `watch` as the world before, the inputs, and the world after. `feed`
    /// gives each frame what the game gave it beside its inputs: the crowd
    /// field's aggregates, off the region ledger (`regions::Ledger` is the
    /// one the game keeps). The world it ends on is returned;
    /// [`Tape::matched`] says whether it is the one the game ended on.
    pub fn play(
        &self,
        feed: &mut impl Feed,
        mut watch: impl FnMut(&World, [Input; MAX_PLAYERS], &World),
    ) -> Result<World, String> {
        let mut w = self.world()?;
        feed.begin(self, &w);
        let mut events = self.events.iter().peekable();
        for (i, inputs) in self.frames.iter().enumerate() {
            while let Some((at, event)) = events.peek() {
                if *at as usize > i {
                    break;
                }
                event.apply(&mut w);
                events.next();
            }
            let before = w.clone();
            let (due, n) = feed.due(&before, *inputs);
            let (reports, m) = feed.reports(&before);
            w.advance_fed(*inputs, &due[..n], &reports[..m]);
            feed.kept(&w);
            watch(&before, *inputs, &w);
        }
        Ok(w)
    }

    /// Did a replay reach the frame and state the game did? `None` for a
    /// tape with no end line.
    pub fn matched(&self, end: &World) -> Option<bool> {
        self.end
            .map(|(frame, hash)| frame == end.frame && hash == end.state_checksum())
    }

    // -----------------------------------------------------------------------
    // Text
    // -----------------------------------------------------------------------

    pub fn to_text(&self) -> String {
        let mut out = String::with_capacity(self.frames.len() * 40 + 512);
        out.push_str(&format!("replay {VERSION}\n"));
        out.push_str(
            "# An arena replay: a fight's start, then one line per frame -- bits aim pitch travel,\n\
             # in hex, for each fighter; xN where a line repeats. cargo run -p hunt --bin replay <file>\n",
        );
        out.push_str(&format!("build {}\n", self.build));
        out.push_str(&format!("tuning {:016x}\n", self.tuning));
        out.push_str(&format!("start {}\n", self.start.to_line()));
        out.push_str(&format!(
            "world {} {:016x}\n",
            self.first_frame, self.start_hash
        ));
        if let Some((seat, delay)) = self.online {
            out.push_str(&format!("online seat={} delay={delay}\n", seat + 1));
        }
        // **As many seats a line as the tape ever used**, two at the least:
        // eight slots of which two are played wrote six groups of noughts a
        // frame. A reader fills the rest with nothing pressed.
        let width = self
            .frames
            .iter()
            .filter_map(|f| f.iter().rposition(|i| *i != Input::default()))
            .max()
            .map_or(2, |k| (k + 1).max(2));
        let mut events = self.events.iter().peekable();
        let mut i = 0;
        while i < self.frames.len() {
            while let Some((at, event)) = events.peek() {
                if *at as usize > i {
                    break;
                }
                out.push_str(&format!("@{at} {}\n", event.to_words()));
                events.next();
            }
            // A knob moved on this frame, by whichever seats moved one: said
            // before it, the frame line having no room for it.
            for (seat, input) in self.frames[i].iter().enumerate() {
                if let Some((cell, raw)) = input.tune.edit() {
                    out.push_str(&format!(
                        "@{i} tune {} {cell} {raw}
",
                        seat + 1
                    ));
                }
            }
            let tuned = self.frames[i]
                .iter()
                .any(|input| input.tune.edit().is_some());
            // A run of identical frames, stopped short of the next event so
            // the event keeps its place. A frame that moved a knob is its own.
            let stop = events
                .peek()
                .map_or(self.frames.len(), |(at, _)| (*at as usize).max(i + 1));
            let mut n = 1;
            while !tuned && i + n < stop && self.frames[i + n] == self.frames[i] {
                n += 1;
            }
            write_frame(&mut out, &self.frames[i], width);
            if n > 1 {
                out.push_str(&format!(" x{n}"));
            }
            out.push('\n');
            i += n;
        }
        for (at, event) in events {
            out.push_str(&format!("@{at} {}\n", event.to_words()));
        }
        if !self.link.is_empty() {
            out.push_str(
                "# The link, a second at a time, as this machine saw it: ping in ms, frames ahead of the\n\
                 # friend, rollbacks and the frames they replayed, ticks stalled waiting and held back,\n\
                 # the slowest frame drawn (ms), the most one tick simulated (us).\n",
            );
            for link in &self.link {
                out.push_str(&link.to_line());
                out.push('\n');
            }
        }
        if let Some((frame, hash)) = self.end {
            out.push_str(&format!("end {frame} {hash:016x}\n"));
        }
        out
    }

    pub fn from_text(text: &str) -> Result<Tape, String> {
        let mut tape = Tape {
            start: Start::parse("")?,
            first_frame: 0,
            start_hash: 0,
            tuning: 0,
            build: String::new(),
            frames: Vec::new(),
            events: Vec::new(),
            end: None,
            online: None,
            link: Vec::new(),
        };
        let mut lines = text.lines().enumerate();
        // Knobs moved, by frame and seat: laid into the frames once read.
        let mut tunes: Vec<(u32, usize, Tune)> = Vec::new();
        let mut versioned = false;
        let mut version = 1;
        for (n, line) in &mut lines {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = || format!("line {}", n + 1);
            if let Some(rest) = line.strip_prefix('@') {
                let mut words = rest.split_whitespace();
                let frame: u32 = words
                    .next()
                    .and_then(|w| w.parse().ok())
                    .ok_or_else(|| format!("{}: an event wants a frame", at()))?;
                let kind = words.next();
                if kind == Some("tune") {
                    let mut num = || words.next().and_then(|w| w.parse::<i64>().ok());
                    let (Some(seat), Some(cell), Some(raw)) = (num(), num(), num()) else {
                        return Err(format!("{}: a tune wants a seat, a cell and a value", at()));
                    };
                    let seat = (seat.clamp(1, MAX_PLAYERS as i64) - 1) as usize;
                    tunes.push((frame, seat, Tune::set(cell as u16, raw as i32)));
                    continue;
                }
                if kind == Some("stand") {
                    let n: Vec<i32> = words.filter_map(|w| w.parse().ok()).collect();
                    let [seat, x, y, z, fx, fz] = n[..] else {
                        return Err(format!(
                            "{}: a stand wants a seat, a place and a facing",
                            at()
                        ));
                    };
                    tape.events.push((
                        frame,
                        Event::Stand {
                            seat: seat.clamp(0, MAX_PLAYERS as i32 - 1) as u8,
                            at: [x, y, z],
                            facing: [fx, fz],
                        },
                    ));
                    continue;
                }
                match (kind, words.next().and_then(|w| w.parse::<u8>().ok())) {
                    (Some("seats"), Some(n)) => tape.events.push((frame, Event::Seats(n))),
                    _ => return Err(format!("{}: unknown event {rest:?}", at())),
                }
                continue;
            }
            let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
            match word {
                "replay" => {
                    let v: u32 = rest
                        .trim()
                        .parse()
                        .map_err(|_| format!("{}: bad version", at()))?;
                    if !(1..=VERSION).contains(&v) {
                        return Err(format!(
                            "replay format {v}; this build reads 1 to {VERSION}"
                        ));
                    }
                    versioned = true;
                    version = v;
                }
                "build" => tape.build = rest.trim().to_string(),
                "online" => {
                    let mut seat = 1;
                    let mut delay = 0;
                    for word in rest.split_whitespace() {
                        match word.split_once('=') {
                            Some(("seat", v)) => seat = v.parse().unwrap_or(1),
                            Some(("delay", v)) => delay = v.parse().unwrap_or(0),
                            _ => {}
                        }
                    }
                    tape.online = Some((u8::max(seat, 1) - 1, delay));
                }
                "net" => tape
                    .link
                    .push(Link::parse(rest).ok_or_else(|| format!("{}: bad net line", at()))?),
                "tuning" => {
                    tape.tuning = hex(rest.trim()).ok_or_else(|| format!("{}: bad tuning", at()))?
                }
                "start" => tape.start = Start::parse(rest).map_err(|e| format!("{}: {e}", at()))?,
                "world" => {
                    let mut words = rest.split_whitespace();
                    tape.first_frame = words
                        .next()
                        .and_then(|w| w.parse().ok())
                        .ok_or_else(|| format!("{}: bad start frame", at()))?;
                    tape.start_hash = words
                        .next()
                        .and_then(hex)
                        .ok_or_else(|| format!("{}: bad start hash", at()))?;
                }
                "end" => {
                    let mut words = rest.split_whitespace();
                    let frame = words
                        .next()
                        .and_then(|w| w.parse().ok())
                        .ok_or_else(|| format!("{}: bad end frame", at()))?;
                    let hash = words
                        .next()
                        .and_then(hex)
                        .ok_or_else(|| format!("{}: bad end hash", at()))?;
                    tape.end = Some((frame, hash));
                }
                _ => {
                    if !versioned {
                        return Err("not a replay: no `replay <version>` line first".to_string());
                    }
                    let (inputs, repeat) =
                        read_frame(line, version).ok_or_else(|| format!("{}: bad frame", at()))?;
                    for _ in 0..repeat {
                        tape.frames.push(inputs);
                    }
                }
            }
        }
        if !versioned {
            return Err("not a replay: no `replay <version>` line".to_string());
        }
        tape.events.sort_by_key(|(f, _)| *f);
        for (frame, seat, tune) in tunes {
            let slot = tape.frames.get_mut(frame as usize);
            let Some(inputs) = slot else {
                return Err(format!("a tune at frame {frame}, past the last frame"));
            };
            inputs[seat].tune = tune;
        }
        Ok(tape)
    }
}

fn write_frame(out: &mut String, inputs: &[Input; MAX_PLAYERS], width: usize) {
    for (i, input) in inputs.iter().take(width).enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(&format!(
            "{:04x} {:04x} {:04x} {:02x}",
            input.bits, input.aim, input.pitch as u16, input.travel.0
        ));
    }
}

/// A frame line: one input per seat, as many seats as the tape's version
/// wrote (two before version three, whose class changes are read the way
/// they were written), and an optional `xN` repeat.
fn read_frame(line: &str, version: u32) -> Option<([Input; MAX_PLAYERS], u32)> {
    let mut words = line.split_whitespace().peekable();
    let mut inputs = [Input::default(); MAX_PLAYERS];
    let mut read = 0;
    for input in inputs.iter_mut() {
        if words.peek().is_none_or(|w| w.starts_with('x')) {
            break;
        }
        input.bits = u16::from_str_radix(words.next()?, 16).ok()?;
        input.aim = u16::from_str_radix(words.next()?, 16).ok()?;
        input.pitch = u16::from_str_radix(words.next()?, 16).ok()? as i16;
        let travel = u32::from_str_radix(words.next()?, 16).ok()?;
        input.travel = if version < 3 {
            crate::input::Travel::from_two_seats(travel as u8)
        } else {
            crate::input::Travel(travel)
        };
        read += 1;
    }
    if read == 0 {
        return None;
    }
    let repeat = match words.next() {
        None => 1,
        Some(w) => w.strip_prefix('x')?.parse().ok()?,
    };
    if words.next().is_some() {
        return None;
    }
    Some((inputs, repeat))
}

fn hex(word: &str) -> Option<u64> {
    u64::from_str_radix(word, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn script(frames: u32, seed: u64) -> Vec<[Input; MAX_PLAYERS]> {
        let mut rng = seed;
        let mut next = move || {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            rng
        };
        (0..frames)
            .map(|_| std::array::from_fn(|_| Input::aimed((next() & 0x1ff) as u16, next() as u16)))
            .collect()
    }

    #[test]
    fn a_tape_round_trips_through_its_text() {
        let w = World::hunt_of([Class::Champion, Class::Bulwark], SpeciesId::RIDGEBACK)
            .tempered(2)
            .seated(1);
        let mut tape = Tape::begin(&w, "test");
        let mut w = w;
        for (i, inputs) in script(300, 7).into_iter().enumerate() {
            if i == 100 {
                tape.note(w.frame, Event::Seats(2));
                w.seats = 2;
            }
            tape.record(w.frame, inputs);
            w.advance(inputs);
        }
        tape.finish(&w);
        let text = tape.to_text();
        let back = Tape::from_text(&text).expect("parses");
        assert_eq!(back, tape);
    }

    #[test]
    fn the_link_round_trips_and_a_first_version_tape_still_reads() {
        let w = World::with_classes([Class::Champion, Class::Bulwark]);
        let mut tape = Tape::begin(&w, "test");
        tape.online = Some((1, 2));
        let mut w = w;
        for (i, inputs) in script(130, 3).into_iter().enumerate() {
            tape.record(w.frame, inputs);
            w.advance(inputs);
            if i % 60 == 59 {
                tape.measure(Link {
                    frame: w.frame,
                    ping: 84,
                    ahead: -2,
                    rollbacks: 9,
                    resimulated: 31,
                    deepest: 6,
                    stalls: 4,
                    held: 1,
                    slowest: 71,
                    sim_us: 412,
                    queue: 5,
                    kbps: 12,
                    quiet: i > 100,
                });
            }
        }
        tape.finish(&w);
        let text = tape.to_text();
        assert!(text.contains("\nonline seat=2 delay=2\n"), "{text}");
        assert!(text.contains("\nnet 60 ping=84 ahead=-2 "), "{text}");
        let back = Tape::from_text(&text).expect("parses");
        assert_eq!(back, tape);
        // The same fight without its link, as the first version wrote it.
        let old: String = text
            .lines()
            .filter(|l| !l.starts_with("net ") && !l.starts_with("online "))
            .map(|l| if l == "replay 2" { "replay 1" } else { l })
            .flat_map(|l| [l, "\n"])
            .collect();
        let old = Tape::from_text(&old).expect("a version one tape reads");
        assert_eq!(old.frames, tape.frames);
        assert!(old.link.is_empty() && old.online.is_none());
    }

    #[test]
    fn a_replay_reproduces_the_fight() {
        let w = World::hunt_of([Class::Champion, Class::Bulwark], SpeciesId::RIDGEBACK).seated(1);
        let mut tape = Tape::begin(&w, "test");
        let mut w = w;
        for inputs in script(600, 99) {
            tape.record(w.frame, inputs);
            w.advance(inputs);
        }
        tape.finish(&w);
        let text = tape.to_text();
        let back = Tape::from_text(&text).expect("parses");
        let end = back
            .play(&mut Unfed, |_, _, _| {})
            .expect("the start is one a start describes");
        assert_eq!(back.matched(&end), Some(true));
        assert_eq!(end, w);
    }

    /// A knob moved in a match is on the tape, on its frame and its seat,
    /// and a run of frames around it keeps its length.
    #[test]
    fn a_knob_moved_is_kept_on_the_tape() {
        let w = World::new();
        let mut tape = Tape::begin(&w, "test");
        let walk = [Input::aimed(Input::W, 100), Input::default()];
        for f in 0..40 {
            let mut inputs = walk;
            if f == 17 {
                inputs[1] = inputs[1].tuning(Tune::set(321, -70_000));
            }
            tape.record(f, inputs);
        }
        let text = tape.to_text();
        assert!(text.contains("@17 tune 2 321 -70000"), "{text}");
        let back = Tape::from_text(&text).expect("parses");
        assert_eq!(back.frames, tape.frames);
        assert_eq!(back.frames[17][1].tune.edit(), Some((321, -70_000)));
        assert_eq!(back.frames[18][1].tune.edit(), None);
    }

    #[test]
    fn repeats_are_collapsed_and_expanded() {
        let w = World::new();
        let mut tape = Tape::begin(&w, "test");
        let same = [Input::aimed(Input::W, 100), Input::default()];
        for f in 0..50 {
            tape.record(f, same);
        }
        tape.record(50, [Input::default(); MAX_PLAYERS]);
        let text = tape.to_text();
        assert!(text.contains(" x50\n"), "{text}");
        assert_eq!(Tape::from_text(&text).expect("parses").frames.len(), 51);
    }

    #[test]
    fn a_rewind_forgets_the_frames_after_it() {
        let w = World::new();
        let mut tape = Tape::begin(&w, "test");
        for f in 0..40 {
            tape.record(f, [Input::default(); MAX_PLAYERS]);
        }
        tape.note(30, Event::Seats(1));
        tape.rewind_to(25);
        assert_eq!(tape.len(), 25);
        assert!(tape.events.is_empty());
    }

    #[test]
    fn a_frame_advanced_again_is_overwritten_not_appended() {
        let w = World::new();
        let mut tape = Tape::begin(&w, "test");
        for f in 0..10 {
            tape.record(f, [Input::default(); MAX_PLAYERS]);
        }
        let mut corrected = [Input::default(); MAX_PLAYERS];
        corrected[0] = Input::aimed(Input::LEFT, 5);
        tape.record(6, corrected);
        assert_eq!(tape.len(), 10);
        assert_eq!(tape.frames[6], corrected);
    }

    #[test]
    fn the_start_reads_back_off_every_world_a_start_builds() {
        for sp in species::all() {
            for seats in 1..=2u8 {
                let start = Start {
                    classes: World::seats_of([Class::DualMage, Class::ShadowReaver]),
                    hunt: Some(sp.id),
                    arena: None,
                    temper: 1,
                    seats,
                    draft: seats == 2,
                    dev: false,
                    scene: None,
                };
                let w = start.world();
                assert_eq!(Start::of(&w), start, "{}", sp.name);
                assert_eq!(Start::parse(&start.to_line()), Ok(start));
            }
        }
        for a in arena::all() {
            // A course casts its runner as its own class (`sim::targets`), and
            // none is the Bulwark's.
            let first = if a.id == ArenaId::YARD {
                Class::Champion
            } else {
                Class::Bulwark
            };
            let start = Start {
                classes: World::seats_of([first, Class::Elementalist]),
                hunt: None,
                arena: (a.id != ArenaId::PROVING_GROUND).then_some(a.id),
                temper: 0,
                seats: 2,
                draft: true,
                dev: false,
                scene: None,
            };
            let w = start.world();
            assert_eq!(Start::of(&w), start, "{}", a.name);
            assert_eq!(Start::parse(&start.to_line()), Ok(start));
        }
    }

    #[test]
    fn an_edited_start_is_refused_with_a_reason() {
        let mut w = World::new();
        w.players[0].health = 1;
        let tape = Tape::begin(&w, "test");
        let err = tape
            .world()
            .expect_err("a start the settings cannot describe");
        assert!(err.contains("does not match"), "{err}");
    }

    #[test]
    fn class_names_read_the_way_the_flags_take_them() {
        assert_eq!(class_named("champion"), Some(Class::Champion));
        assert_eq!(class_named("Shadow Reaver"), Some(Class::ShadowReaver));
        assert_eq!(class_named("shadowreaver"), Some(Class::ShadowReaver));
        assert_eq!(class_named("reaver"), Some(Class::ShadowReaver));
        assert_eq!(class_named("blood"), Some(Class::BloodMage));
        assert_eq!(class_named("ele"), Some(Class::Elementalist));
        assert_eq!(class_named("nobody"), None);
    }
}
