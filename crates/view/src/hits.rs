//! **What a hit looks like in numbers**, the pure half, for trying (the owner,
//! 2026-12-24: "fighting well and missing every shot feel mostly the same
//! until the thing dies", then "I like the animation the 'the body shows it' a
//! lot ... I actually like the numbers too. Show me a mockup with both").
//! Behind one switch, `--hits` ([`Show`]), and off without it: every hit
//! throws its number up beside the body it struck, a bigger blow a bigger
//! number, so nine fast hits are a column. The crosshair answers too: it warms
//! for a hit, and does nothing for a miss. The body's own
//! reaction is Look's, and the creatures' bars go slim (`bars::SLIM`).
//!
//! **A fighter struck is shown as a creature struck is** (the owner,
//! 2026-12-25: "Combat looks the same both ways"): after the creatures' slots
//! comes one a seat ([`FIGHTERS_AT`]), through the same loop. What differs is
//! only who may be named (`fighter`), and the watched seat's own body, which
//! has no number and no total.
//!
//! **A special blow** (`sim::special`, the simulation's say and never a guess
//! from the figure) is a "!" number: bigger, snapping into place, in its own
//! colour. The Champion's true link is one.
//!
//! **A cash-in's marks** (`sim::pops`) are numbers of their own, after the
//! blow's: a falling line, each a little larger than the last, the one that
//! filled the tally a "!" number.
//!
//! A hit is a creature's health going below the least it has lately been, the
//! rule `bars::Memory` has, so a rollback that lands a hit again shows it
//! once. Fed every simulated frame, so two hits in one picture are two
//! numbers. Nothing here is in the `World` and nothing allocates.

use crate::bars::{self, CRITTERS_AT, Creature, REWIND, SLOTS};
use sim::World;
use sim::breed::world::LIVE;
use sim::effects::{MAX_EFFECTS, Struck};
use sim::monster::MAX_MONSTERS;
use sim::state::{Action, MAX_PLAYERS};

mod fighter;
mod place;
use fighter::{Named, Seat, Since};
pub use place::{Place, place, place_from};

/// Where the fighters' slots start, a seat each, after every creature's.
pub const FIGHTERS_AT: usize = bars::SLOTS;
/// A slot for every body that can be struck.
pub const BODIES: usize = SLOTS + MAX_PLAYERS;

/// What `--hits` asked for: the one place the word is read.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Show {
    #[default]
    Off,
    /// The body's reaction alone.
    Body,
    /// The numbers and the slim bars alone.
    Stream,
    Both,
}

impl Show {
    pub fn parse(word: &str) -> Show {
        match word {
            "body" => Show::Body,
            "stream" => Show::Stream,
            "both" => Show::Both,
            _ => Show::Off,
        }
    }

    /// The struck body shows it.
    pub fn body(self) -> bool {
        matches!(self, Show::Body | Show::Both)
    }

    /// Numbers, the crosshair's answer and the slim bars.
    pub fn numbers(self) -> bool {
        matches!(self, Show::Stream | Show::Both)
    }
}

// --- Every number of the look, in one place: pixels on a screen 760 tall, --
// --- simulated frames, and "rises": the height a number hops, which is ------
// --- about the struck body's own. ------------------------------------------

/// Numbers in the air at once; the oldest goes first.
pub const NUMBERS: usize = 32;
/// **The hop** (Ragnarok Online's): thrown up at `THROW` rises a frame and
/// pulled down by `GRAVITY` rises a frame a frame, so it tops out one rise up
/// (`THROW² / 2 GRAVITY`) after `THROW / GRAVITY` frames.
pub const THROW: f32 = 0.08;
pub const GRAVITY: f32 = 0.0032;
/// How long one is up.
pub const LIFE: u32 = 52;
/// A heavy blow's hangs this long at the top, and is up so much longer.
pub const HANG: u32 = 14;
/// **One stream, whatever the body**: every number starts at one place and
/// follows one path, to the camera's right (the owner: on a big body the
/// numbers scattered and read as chaos). The hop is `HOP` metres at the
/// struck body, the same for a gnawer and a Ridgeback, so it shrinks with
/// distance and not with anything else; held in pixels between `RISE`.
pub const HOP: f32 = 1.5;
pub const RISE: [f32; 2] = [48.0, 150.0];
/// How far to the right it has drifted when it goes, in hops.
pub const DRIFT: f32 = 1.1;
/// It starts its body's half-width right of where the blow met it, so the
/// blow's own drawing stays clear, and never more than this (pixels).
pub const START_MOST: f32 = 70.0;
/// And never less than this many of its body's number-heights from the
/// middle, where the total stands over the bar.
pub const CLEAR: f32 = 1.6;
/// Where the stream starts follows the blows this much of the way at each, so
/// that a string is one stream though the blows land about the body.
pub const FOLLOW: f32 = 0.25;
/// **How big a number is**: `OF_BODY` of the struck body's size as it is
/// seen -- its height, or half its length where it is long and low, or a
/// lizard in the grass had numbers for ants -- held between `METRES` at the
/// body, and in pixels between `SIZE`, the floor the least that reads. So far
/// off as near a number is never more than that share of its body, but at the
/// floor.
pub const OF_BODY: f32 = 0.5;
pub const METRES: [f32; 2] = [0.3, 1.3];
pub const SIZE: [f32; 2] = [17.0, 54.0];
/// And none shrinks under this: a far Ridgeback's fourteens were specks.
pub const LEAST: f32 = 13.0;
/// A light blow's share of that, to a heavy one's whole.
pub const WEIGHT: [f32; 2] = [0.8, 1.0];
/// **The blow that kills**: its number this much bigger than any other's (the
/// one that goes past what the body allows), red, hanging twice as long, and
/// the total jumps once, this much, over these frames.
pub const KILL: f32 = 1.45;
pub const JUMP: f32 = 0.6;
pub const JUMPS: u32 = 12;
/// It holds its size for `SETTLE` frames and then shrinks to `END` of it,
/// soonest first, so the older in a stream are the smaller; fading out, so
/// that none is left a speck.
pub const SETTLE: f32 = 9.0;
pub const END: f32 = 0.5;
/// The sizes of the straight rise it replaces (`--hits rise`).
const RISING_SIZE: [f32; 2] = [21.0, 42.0];
/// **A special number** is this much of what its body allows, never less than
/// `SPECIAL_LEAST` pixels, and **snaps** in: it lands `SNAP[0]` times its
/// size, is at `SNAP[1]` of it `SNAP_IN` frames on, and settles as long again.
pub const SPECIAL: f32 = 1.35;
pub const SPECIAL_LEAST: f32 = 25.0;
pub const SNAP: [f32; 2] = [1.75, 0.9];
pub const SNAP_IN: f32 = 4.0;
/// **The falling line a cash-in's marks make**: it starts `FALL_FROM` rises
/// right of where the stream does and above it, each number so many of the
/// last one's heights on (`FALL_STEP`, right and down), and each of
/// `FALL_WEIGHT[0]` of its body's size and `FALL_WEIGHT[1]` more than the one
/// before. It drops the last `FALL_DROP` of its height into place.
pub const FALL_FROM: [f32; 2] = [0.9, 1.7];
pub const FALL_STEP: [f32; 2] = [0.55, 0.9];
pub const FALL_WEIGHT: [f32; 2] = [0.66, 0.09];
pub const FALL_DROP: f32 = 0.8;
pub const FALL_IN: f32 = 4.0;
/// How long each stands, how much of the end of that it goes over, and what
/// size it goes at.
pub const FALL_LIFE: u32 = 60;
pub const FALL_FADE: u32 = 14;
pub const FALL_END: f32 = 0.7;
/// From this share of the heaviest blow it is a heavy one, and coloured so.
pub const HEAVY: f32 = 0.6;
/// The running total: shown from the second hit, stands this long after the
/// last one and fades over the end of it.
pub const TOTAL_STAND: u32 = 48;
pub const TOTAL_FADE: u32 = 12;
/// How long the crosshair is warm after a hit. A miss changes nothing.
pub const TICK: u32 = 16;

// The straight rise it replaces, kept to be compared (`--hits rise`).
/// How long one is up, and how far it rises a frame.
pub const UP: u32 = 55;
pub const UP_A_FRAME: f32 = 2.6;
const FARTHEST: f32 = 2.5;
const ASIDE: [f32; 6] = [0.0, 24.0, -20.0, 12.0, -30.0, 32.0];

#[derive(Clone, Copy, Debug)]
struct Number {
    at: [f32; 3],
    beside: f32,
    born: u32,
    amount: i32,
    share: f32,
    /// Its place in the column going up, from nought.
    column: u32,
    /// The struck body's height, metres.
    tall: f32,
    /// Where the stream started when it was born, and how far right of that
    /// it begins, metres.
    stream: [f32; 3],
    half: f32,
    killed: bool,
    slot: usize,
    special: bool,
    /// Its place in a cash-in's falling line, from one; nought for a blow's.
    fall: u8,
}

/// One number to paint: from a point in the world, moved `hop` hops to the
/// right and up ([`Drawn::off`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub at: [f32; 3],
    pub hop: [f32; 2],
    /// Where it starts right of the point, metres.
    pub from: f32,
    /// The struck body's height, metres.
    pub tall: f32,
    pub amount: i32,
    /// Its share of the size its body allows, and how far it has shrunk.
    pub weight: f32,
    pub shrink: f32,
    pub alpha: f32,
    pub heavy: bool,
    pub killed: bool,
    /// The body's slot ([`BODIES`]), whose total the stream passes.
    pub slot: usize,
    /// A "!" number, and the snap it lands with: 1 once it has.
    pub special: bool,
    pub snap: f32,
    /// Its place in a falling line, from one, and how far of its own height
    /// it has still to drop into it; noughts for a blow's.
    pub fall: u8,
    pub drop: f32,
}

/// What a body `tall` metres high allows a number, pixels at 760 tall, when a
/// metre there is `metre` such pixels.
fn allowed(tall: f32, metre: f32) -> f32 {
    ((tall * OF_BODY).clamp(METRES[0], METRES[1]) * metre).clamp(SIZE[0], SIZE[1])
}

impl Drawn {
    /// Its height in pixels at 760 tall.
    pub fn size(&self, metre: f32) -> f32 {
        self.settled(metre) * self.snap
    }

    fn settled(&self, metre: f32) -> f32 {
        // The floor is what it begins at, a light blow's too.
        let floor = if self.special { SPECIAL_LEAST } else { SIZE[0] };
        ((allowed(self.tall, metre) * self.weight).max(floor) * self.shrink).max(LEAST)
    }

    /// How far above its point the number goes at its highest, pixels: the
    /// room a painter leaves it under the top of the screen.
    pub fn headroom(&self, metre: f32) -> f32 {
        if self.fall > 0 {
            self.rise(metre) * FALL_FROM[1] + allowed(self.tall, metre)
        } else {
            self.rise(metre)
        }
    }

    /// The height of its hop, the same for every body at that distance.
    pub fn rise(&self, metre: f32) -> f32 {
        (HOP * metre).clamp(RISE[0], RISE[1])
    }

    /// Where it is from its point, pixels right and down at 760 tall.
    pub fn off(&self, metre: f32) -> [f32; 2] {
        let rise = self.rise(metre);
        // Never so near the middle that it would cross the total.
        let start = (self.from * metre)
            .min(START_MOST)
            .max(allowed(self.tall, metre) * CLEAR);
        if self.fall == 0 {
            return [start + self.hop[0] * rise, -self.hop[1] * rise];
        }
        // The line: past every number above it, each at the size it was born.
        let step = |place: u8| {
            let weight = FALL_WEIGHT[0] + FALL_WEIGHT[1] * f32::from(place - 1);
            (allowed(self.tall, metre) * weight).max(SIZE[0])
        };
        let mut above: f32 = (1..self.fall).map(step).sum();
        // A "!" is taller than its place, and stands clear of the one above.
        if self.special {
            let over = (allowed(self.tall, metre) * SPECIAL).max(SPECIAL_LEAST);
            above += (over - step(self.fall)).max(0.0) * 0.5;
        }
        [
            start + FALL_FROM[0] * rise + above * FALL_STEP[0],
            -FALL_FROM[1] * rise + above * FALL_STEP[1] - self.drop * step(self.fall),
        ]
    }
}

/// The old straight rise (`--hits rise`): at a point in the world, `beside`
/// metres to the camera's right of it, moved from there by `off` pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rising {
    pub at: [f32; 3],
    pub beside: f32,
    pub off: [f32; 2],
    pub amount: i32,
    pub size: f32,
    pub alpha: f32,
    pub heavy: bool,
    pub special: bool,
}

/// What the blows of one flurry add up to, to stand over the creature.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Total {
    /// The body's slot ([`BODIES`]), to stand it over that bar.
    pub slot: usize,
    pub crown: [f32; 3],
    pub amount: i32,
    pub alpha: f32,
    /// The body's height, and the one jump of a kill: 1, or more for a moment.
    pub tall: f32,
    pub jump: f32,
}

/// The most a total is, pixels at 760 tall, before a kill's jump: what keeps
/// the room left for it over every bar small.
pub const TOTAL_MOST: f32 = 40.0;
/// The gap between a bar and its total.
pub const TOTAL_GAP: f32 = 4.0;
/// **The room left over every bar while the numbers are on**, whether or not
/// a total is showing, so that a bar does not move when one comes: the biggest
/// there is, at the top of its jump.
pub const TOTAL_ROOM: f32 = TOTAL_MOST * (1.0 + JUMP) + TOTAL_GAP + 2.0;

impl Total {
    /// Its height in pixels at 760 tall, held against its body as the numbers
    /// are.
    pub fn size(&self, metre: f32) -> f32 {
        allowed(self.tall, metre).min(TOTAL_MOST) * self.jump
    }
}

/// Who struck a blow, and with what.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct By {
    pub seat: u8,
    /// The move, in that fighter's class's table.
    pub kind: u8,
    /// Its slot in `World::effects`, when it was something thrown or left on
    /// the ground rather than the fighter's own arm.
    pub effect: Option<u16>,
}

/// The last blow a creature took.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blow {
    /// Simulated frames ago.
    pub ago: u32,
    pub amount: i32,
    /// Its share of the heaviest blow: 0 to 1.
    pub share: f32,
    /// Nobody, for what has no striker: a burn, another creature.
    pub by: Option<By>,
    /// The creature (`bars`' slot) whose blow met a fighter.
    pub beast: Option<u8>,
    /// A tick of a burn or a bleed somebody laid on a fighter: `by` says whose.
    pub tick: bool,
    /// It took the last of the creature's health.
    pub killed: bool,
}

/// What is remembered of one creature.
#[derive(Clone, Copy, Debug, Default)]
struct Track {
    key: u32,
    low: i32,
    low_frame: u32,
    seen: u32,
    /// Where on it a number starts, when last seen alive.
    at: [f32; 3],
    /// And how far from its middle is clear of it.
    beside: f32,
    /// Hits in the column now going up, for standing them aside.
    column: u32,
    /// The last blow, and the last thing counted into the total: a mark's pop
    /// is counted and is no blow.
    last: Option<u32>,
    counted: Option<u32>,
    /// Where the falling line of marks now popping hangs from.
    line: [f32; 3],
    /// The last blow, but for how long ago it was.
    amount: i32,
    share: f32,
    by: Option<By>,
    beast: Option<u8>,
    tick: bool,
    killed: bool,
    /// The flurry: its sum, how many blows, and the creature's crown.
    total: i32,
    count: u32,
    crown: [f32; 3],
    tall: f32,
    /// The stream's start, from the middle of the body.
    lean: [f32; 3],
}

#[derive(Clone, Debug)]
pub struct Hits {
    tracks: [Track; BODIES],
    numbers: [Option<Number>; NUMBERS],
    next: usize,
    frame: u32,
    /// The heaviest blow yet, which the others are measured against.
    heaviest: i32,
    hit: Option<u32>,
    /// Every seat a frame ago, and the one watched.
    seats: [Seat; MAX_PLAYERS],
    watched: usize,
    /// Whose blow had met something, and what each effect had struck, a frame
    /// ago: what has changed is what struck now.
    met: [bool; MAX_PLAYERS],
    monsters_met: [bool; MAX_MONSTERS],
    bred_met: [u8; LIVE],
    caught: [(u16, Struck); MAX_EFFECTS],
}

impl Default for Hits {
    fn default() -> Hits {
        Hits {
            tracks: [Track::default(); BODIES],
            numbers: [None; NUMBERS],
            next: 0,
            frame: 0,
            heaviest: 1,
            hit: None,
            seats: [Seat::default(); MAX_PLAYERS],
            watched: 0,
            met: [false; MAX_PLAYERS],
            monsters_met: [false; MAX_MONSTERS],
            bred_met: [0; LIVE],
            caught: [(0, Struck::EMPTY); MAX_EFFECTS],
        }
    }
}

/// The body in this slot has died and still lies there: the blow that killed
/// it took all it had left.
fn dead(w: &World, slot: usize) -> bool {
    if slot >= FIGHTERS_AT {
        let seat = slot - FIGHTERS_AT;
        w.is_present(seat) && w.players[seat].health <= 0
    } else if slot < CRITTERS_AT {
        w.monsters[slot].is_some_and(|m| !m.alive())
    } else if slot < bars::BRED_AT {
        let c = &w.critters[slot - CRITTERS_AT];
        w.pack.is_some() && c.present() && !c.alive()
    } else {
        let l = &w.bred.live[slot - bars::BRED_AT];
        w.bred.on && l.here() && !l.alive()
    }
}

/// Where a body's numbers start: two thirds up it, and how far from its
/// middle is beside it, never far from a very large one.
fn start(c: &Creature) -> ([f32; 3], f32) {
    let at = [
        (c.lo[0] + c.hi[0]) * 0.5,
        c.lo[1] + (c.hi[1] - c.lo[1]) * 0.66,
        (c.lo[2] + c.hi[2]) * 0.5,
    ];
    let half = ((c.hi[0] - c.lo[0]) + (c.hi[2] - c.lo[2])) * 0.25;
    (at, half.min(FARTHEST))
}

impl Hits {
    /// Whose blow landed this frame: an arm that has just met something, or
    /// something thrown that has just caught somebody; failing both, a
    /// fighter whose move is out.
    fn striker(&mut self, w: &World, since: &mut Since) -> Option<By> {
        let (mut arm, mut thrown, mut out) = (None, None, None);
        for (seat, p) in w.players.iter().enumerate() {
            let kind = p.action.attack_kind();
            if let Some(kind) = kind {
                let by = By {
                    seat: seat as u8,
                    kind,
                    effect: None,
                };
                if p.hit_used && !self.met[seat] {
                    arm = arm.or(Some(by));
                    since.arm[seat] = true;
                }
                if matches!(p.action, Action::Active { .. }) {
                    out = out.or(Some(by));
                }
            }
            self.met[seat] = p.hit_used && kind.is_some();
        }
        for (slot, e) in w.effects.iter().enumerate() {
            let was = self.caught[slot];
            self.caught[slot] = e.as_ref().map_or((0, Struck::EMPTY), |e| (e.age, e.struck));
            let Some(e) = e else {
                continue;
            };
            // A younger one is another in the same slot: it had struck nobody.
            let had = if e.age > was.0 { was.1 } else { Struck::EMPTY };
            since.caught(w, slot, had);
            if (e.struck.0.iter().zip(had.0)).any(|(now, had)| now & !had != 0) {
                thrown = thrown.or(Some(By {
                    seat: e.owner,
                    kind: e.slot,
                    effect: Some(slot as u16),
                }));
            }
        }
        arm.or(thrown).or(out)
    }

    /// The creatures whose blow has just met somebody.
    fn beasts(&mut self, w: &World, since: &mut Since) {
        for (i, m) in w.monsters.iter().enumerate() {
            let used = m.as_ref().is_some_and(|m| m.hit_used);
            since.monsters[i] = used && !self.monsters_met[i];
            self.monsters_met[i] = used;
        }
        for (i, l) in w.bred.live.iter().enumerate() {
            let struck = if w.bred.on && l.here() { l.struck } else { 0 };
            let new = struck & !self.bred_met[i];
            self.bred_met[i] = struck;
            for (v, by) in since.bred.iter_mut().enumerate() {
                if new >> v & 1 != 0 {
                    *by = Some(i);
                }
            }
        }
    }

    /// One simulated frame. `heaviest` is the hardest blow the fighter in
    /// `seat` has, so a light one looks light before a heavy one has landed.
    pub fn frame(&mut self, w: &World, seat: usize, heaviest: i32) {
        // Far back is a new fight, not a rollback.
        if w.frame + REWIND < self.frame {
            *self = Hits::default();
        }
        // Ground not yet seen: nothing here is a rollback's.
        let forward = w.frame > self.frame;
        self.watched = seat;
        self.frame = self.frame.max(w.frame);
        self.heaviest = self.heaviest.max(heaviest);
        let now = self.frame;
        let creatures = bars::collect(w, w, 1.0);
        let mut since = Since::default();
        let by = self.striker(w, &mut since);
        self.beasts(w, &mut since);
        let bodies = creatures
            .into_iter()
            .chain((0..MAX_PLAYERS).map(|s| fighter::creature(w, s)));
        for (slot, c) in bodies.enumerate() {
            let fought = slot.checked_sub(FIGHTERS_AT);
            let t = &mut self.tracks[slot];
            // **The one rule of a kill**: this blow leaves it no health --
            // seen on the body at nothing, or on the body gone dead.
            let (lost, killed) = match &c {
                Some(c) => {
                    if t.key != c.key || now.saturating_sub(t.seen) > REWIND {
                        *t = Track {
                            key: c.key,
                            low: c.health,
                            low_frame: now,
                            ..Track::default()
                        };
                    }
                    // A fighter healed, drinking or standing up again: from
                    // here a fall is a new blow. A creature heals seldom, and
                    // is left to the rule below.
                    if let Some(s) = fought
                        && forward
                        && c.health > self.seats[s].health
                    {
                        if fighter::stood_up(w, s, &self.seats[s]) {
                            (t.total, t.count, t.last, t.counted) = (0, 0, None, None);
                        }
                        (t.low, t.low_frame) = (c.health, now);
                    }
                    t.seen = now;
                    (t.at, t.beside) = start(c);
                    t.crown = c.crown;
                    let long = (c.hi[0] - c.lo[0]).max(c.hi[2] - c.lo[2]);
                    t.tall = (c.hi[1] - c.lo[1]).max(long * 0.5);
                    let lost = t.low - c.health;
                    if lost >= 0 {
                        t.low = c.health;
                        t.low_frame = now;
                    } else if now - t.low_frame > REWIND {
                        // Up again for longer than any rollback: healed.
                        t.low = c.health;
                        t.low_frame = now;
                    }
                    (lost, c.health <= 0)
                }
                None if t.key != 0 && t.low > 0 && dead(w, slot) => {
                    (std::mem::take(&mut t.low), true)
                }
                None => (0, false),
            };
            // **The marks popping** on this body come out of what it lost
            // first: each is a number of its own, and no blow.
            let mut lost = lost;
            let on = match fought {
                Some(seat) => Some(seat),
                None => (slot < CRITTERS_AT).then_some(MAX_PLAYERS + slot),
            };
            let popping = w
                .pops
                .iter()
                .filter(|p| forward && t.key != 0 && Some(usize::from(p.on)) == on);
            for pop in popping {
                let Some(mark) = pop.popped() else {
                    continue;
                };
                let worth = pop.worth(mark);
                let took = worth.min(lost.max(0));
                lost -= took;
                let killed_it = took > 0 && killed;
                // A ward or armour may turn a share; a body already dead
                // takes nothing, and the mark is shown all the same.
                let shown = if took > 0 && !killed_it { took } else { worth };
                let place = mark - pop.first() + 1;
                if place == 1 {
                    t.line = [0, 1, 2].map(|k| t.at[k] + t.lean[k]);
                }
                if t.counted.is_none_or(|last| now - last >= TOTAL_STAND) {
                    (t.total, t.count) = (0, 0);
                }
                t.total += took;
                t.count += 1;
                t.counted = Some(now);
                if killed_it {
                    // It dies of this one: the picture of a kill is its.
                    let by = self.seats[usize::from(pop.by)].kind;
                    t.last = Some(now);
                    (t.amount, t.killed, t.beast, t.tick) = (shown, true, None, false);
                    t.by = Some(By {
                        seat: pop.by,
                        kind: by,
                        effect: None,
                    });
                }
                if fought == Some(seat) {
                    continue;
                }
                self.numbers[self.next] = Some(Number {
                    at: t.at,
                    beside: t.beside,
                    born: now,
                    amount: shown,
                    share: shown as f32 / self.heaviest as f32,
                    column: 0,
                    tall: t.tall,
                    stream: t.line,
                    half: t.beside,
                    killed: killed_it,
                    slot,
                    special: sim::pops::Pop::special(mark),
                    fall: place,
                });
                self.next = (self.next + 1) % NUMBERS;
            }
            if lost <= 0 {
                continue;
            }
            let special = w.special & sim::special::body(slot) != 0;
            // **Who**: a creature's is whoever's blow is out; a fighter's must
            // be somebody, or it is no blow.
            let (lost, who) = match fought {
                None => (
                    lost,
                    Named {
                        by,
                        beast: None,
                        tick: false,
                    },
                ),
                Some(v) => {
                    let lost = fighter::not_paid(w, v, &self.seats[v], lost);
                    let who = (lost > 0)
                        .then(|| fighter::named(w, v, &self.seats, &since, lost))
                        .flatten();
                    let Some(who) = who else {
                        continue;
                    };
                    (lost, who)
                }
            };
            t.column = match t.last {
                Some(last) if now - last < LIFE => t.column + 1,
                _ => 0,
            };
            if t.counted.is_none_or(|last| now - last >= TOTAL_STAND) {
                (t.total, t.count) = (0, 0);
            }
            // **Where the stream starts**: where this blow met the body
            // (`place`, what is drawn there), followed a part of the way from
            // where the string has had it; today's place when it has none.
            let middle = t.at;
            let met = match who.beast {
                Some(beast) => place_from(w, slot, usize::from(beast)),
                None => place(w, slot, who.by.filter(|_| !who.tick)),
            }
            .map_or(middle, |p| p.at);
            let follow = if t.count == 0 { 1.0 } else { FOLLOW };
            for k in 0..3 {
                t.lean[k] += (met[k] - middle[k] - t.lean[k]) * follow;
            }
            t.total += lost;
            t.count += 1;
            t.last = Some(now);
            t.counted = Some(now);
            self.heaviest = self.heaviest.max(lost);
            (t.amount, t.by, t.killed) = (lost, who.by, killed);
            (t.beast, t.tick) = (who.beast, who.tick);
            t.share = lost as f32 / self.heaviest as f32;
            // The crosshair: any blow on a creature, and on a fighter only the
            // watched seat's own.
            let mine = who.by.is_some_and(|b| usize::from(b.seat) == seat) && !who.tick;
            if fought.is_none() || mine {
                self.hit = Some(now);
            }
            // Your own body has no number: you see what it shows.
            if fought == Some(seat) {
                continue;
            }
            self.numbers[self.next] = Some(Number {
                at: t.at,
                beside: t.beside,
                born: now,
                amount: lost,
                share: t.share,
                column: t.column,
                tall: t.tall,
                stream: [0, 1, 2].map(|k| middle[k] + t.lean[k]),
                half: t.beside,
                killed,
                slot,
                special,
                fall: 0,
            });
            self.next = (self.next + 1) % NUMBERS;
        }
        for (s, was) in self.seats.iter_mut().enumerate() {
            was.keep(w, s);
        }
    }

    /// The numbers in the air, `alpha` of a frame on, oldest first so that
    /// the newest is painted over the others.
    pub fn numbers(&self, alpha: f32) -> impl Iterator<Item = Drawn> + '_ {
        self.ring().filter_map(move |n| {
            let age = self.frame.saturating_sub(n.born);
            if n.fall > 0 {
                return line(n, age, alpha);
            }
            let heavy = n.share >= HEAVY;
            let hang = match (n.killed, heavy) {
                (true, _) => 2 * HANG,
                (_, true) => HANG,
                _ => 0,
            };
            if age >= LIFE + hang {
                return None;
            }
            let age = age as f32 + alpha;
            // The time it has been in motion: the hang stops the clock at the
            // top.
            let top = THROW / GRAVITY;
            let t = if age < top {
                age
            } else {
                (age - hang as f32).max(top)
            };
            let up = THROW * t - 0.5 * GRAVITY * t * t;
            let gone = ((t - SETTLE) / (LIFE as f32 - SETTLE)).clamp(0.0, 1.0);
            Some(Drawn {
                at: n.stream,
                hop: [DRIFT * t / LIFE as f32, up],
                from: n.half,
                tall: n.tall,
                amount: n.amount,
                weight: match (n.killed, n.special) {
                    (true, true) => KILL * 1.1,
                    (true, false) => KILL,
                    (false, true) => SPECIAL,
                    (false, false) => WEIGHT[0] + (WEIGHT[1] - WEIGHT[0]) * n.share,
                },
                shrink: 1.0 - (1.0 - END) * gone.powf(0.6),
                alpha: ((1.0 - gone) * 2.5).min(1.0),
                heavy,
                killed: n.killed,
                slot: n.slot,
                special: n.special,
                snap: if n.special { snap(age) } else { 1.0 },
                fall: 0,
                drop: 0.0,
            })
        })
    }

    /// The straight rise, for comparison.
    pub fn rising(&self, alpha: f32) -> impl Iterator<Item = Rising> + '_ {
        self.ring().filter_map(move |n| {
            let age = self.frame.saturating_sub(n.born);
            if age >= UP {
                return None;
            }
            let age = age as f32 + alpha;
            let left = 1.0 - age / UP as f32;
            // It lands large and settles in five frames.
            let pop = 1.0 + 0.35 * (1.0 - age / 5.0).max(0.0);
            Some(Rising {
                at: n.at,
                beside: n.beside,
                off: [ASIDE[n.column as usize % ASIDE.len()], -UP_A_FRAME * age],
                amount: n.amount,
                size: (RISING_SIZE[0] + (RISING_SIZE[1] - RISING_SIZE[0]) * n.share) * pop,
                alpha: (left * 3.0).min(1.0),
                heavy: n.share >= HEAVY,
                special: n.special,
            })
        })
    }

    fn ring(&self) -> impl Iterator<Item = &Number> + '_ {
        let (new, old) = self.numbers.split_at(self.next);
        old.iter().chain(new).flatten()
    }

    /// The running totals: a body struck twice or more, lately, but your own.
    pub fn totals(&self) -> impl Iterator<Item = Total> + '_ {
        let own = FIGHTERS_AT + self.watched;
        self.tracks.iter().enumerate().filter_map(move |(slot, t)| {
            let ago = self.frame.saturating_sub(t.counted?);
            (slot != own && t.count >= 2 && ago < TOTAL_STAND).then(|| Total {
                slot,
                crown: t.crown,
                amount: t.total,
                alpha: ((TOTAL_STAND - ago) as f32 / TOTAL_FADE as f32).min(1.0),
                tall: t.tall,
                jump: if t.killed && ago < JUMPS {
                    1.0 + JUMP * (1.0 - ago as f32 / JUMPS as f32)
                } else {
                    1.0
                },
            })
        })
    }

    /// The last blow on the body in this slot ([`BODIES`]). What the
    /// body's own reaction starts from, so that it and the number are one
    /// event. Two in one frame are one blow of both their weights.
    pub fn struck(&self, slot: usize) -> Option<Blow> {
        let t = self.tracks.get(slot)?;
        Some(Blow {
            ago: self.frame.saturating_sub(t.last?),
            amount: t.amount,
            share: t.share,
            by: t.by,
            beast: t.beast,
            tick: t.tick,
            killed: t.killed,
        })
    }

    /// How warm the crosshair is for a hit, one as it lands and falling to
    /// nought.
    pub fn tick(&self) -> f32 {
        fading(self.hit, self.frame, TICK)
    }
}

/// **Where a number of `half` width and height may be**, at `at`, on a screen
/// whose bottom edge for it is `floor`: held above that, and put under any of
/// the `taken` rectangles (left, top, right, bottom) it would lie on. Pixels.
pub fn keep_off(at: [f32; 2], half: [f32; 2], floor: f32, taken: &[[f32; 4]]) -> [f32; 2] {
    let [x, mut y] = at;
    for &[left, top, right, bottom] in taken {
        if x + half[0] > left && x - half[0] < right && y + half[1] > top && y - half[1] < bottom {
            y = bottom + half[1];
        }
    }
    [x, y.min(floor - half[1])]
}

/// How much bigger than itself a special number is, `age` frames old.
fn snap(age: f32) -> f32 {
    if age < SNAP_IN {
        SNAP[0] + (SNAP[1] - SNAP[0]) * age / SNAP_IN
    } else {
        SNAP[1] + (1.0 - SNAP[1]) * ((age - SNAP_IN) / SNAP_IN).min(1.0)
    }
}

/// A mark's number in its falling line: it drops into place and stands.
fn line(n: &Number, age: u32, alpha: f32) -> Option<Drawn> {
    if age >= FALL_LIFE {
        return None;
    }
    let age = age as f32 + alpha;
    let left = (FALL_LIFE as f32 - age).max(0.0);
    let going = 1.0 - (left / FALL_FADE as f32).min(1.0);
    let weight = if n.special {
        SPECIAL
    } else {
        FALL_WEIGHT[0] + FALL_WEIGHT[1] * f32::from(n.fall - 1)
    };
    Some(Drawn {
        at: n.stream,
        hop: [0.0, 0.0],
        from: n.half,
        tall: n.tall,
        amount: n.amount,
        weight: if n.killed { weight.max(KILL) } else { weight },
        shrink: 1.0 - (1.0 - FALL_END) * going,
        alpha: (left / FALL_FADE as f32).min(1.0),
        heavy: false,
        killed: n.killed,
        slot: n.slot,
        special: n.special,
        snap: if n.special { snap(age) } else { 1.0 },
        fall: n.fall,
        drop: FALL_DROP * (1.0 - age / FALL_IN).max(0.0),
    })
}

fn fading(at: Option<u32>, now: u32, over: u32) -> f32 {
    at.map_or(0.0, |at| {
        1.0 - now.saturating_sub(at).min(over) as f32 / over as f32
    })
}
