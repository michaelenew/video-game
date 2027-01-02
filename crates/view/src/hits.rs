//! **What a hit looks like in numbers**, the pure half, for trying (the owner,
//! 2026-12-24: "fighting well and missing every shot feel mostly the same
//! until the thing dies", then "I like the animation the 'the body shows it' a
//! lot ... I actually like the numbers too. Show me a mockup with both").
//! Behind one switch, `--hits` ([`Show`]), both by default: every hit
//! throws its number up beside the body it struck, a bigger blow a bigger
//! number, so nine fast hits are a column. The crosshair answers too: it warms
//! for a hit, and does nothing for a miss. The body's own
//! reaction is Look's, and the creatures' bars go slim (`bars::SLIM`).
//!
//! **A fighter struck is shown as a creature struck is** (the owner,
//! 2026-12-25: "Combat looks the same both ways"): after the creatures' slots
//! comes one a seat ([`FIGHTERS_AT`]), through the same loop. What differs is
//! only who may be named (`fighter`), and the watched seat's own body, which
//! has no number.
//!
//! A hit is a creature's health going below the least it has lately been, the
//! rule `bars::Memory` has, so a rollback that lands a hit again shows it
//! once. Fed every simulated frame, so two hits in one picture are two
//! numbers. Nothing here is in the `World` and nothing allocates.
//!
//! **Numbers have one place, the waterfall on the body struck**, a normal one
//! or a "!"; and there is one running total, the watched player's, at the top
//! of the screen ([`Hits::run`]). Nobody adds another without the owner's word.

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

/// A struck animal can recoil while winding up. Settle the skin back
/// on the bones before contact. A blow during a live strike gets its
/// flash immediately and never jerks the feet loose as recovery begins.
pub fn recoil(l: &sim::breed::world::Live, age: f32) -> f32 {
    use sim::breed::{quarry, world};
    if !l.alive() || l.act != 3 || quarry::is(l) || world::swarm_of(l).is_some() {
        return 1.0;
    }
    let Some(m) = world::moves_of(l.kind as usize)
        .0
        .get(l.index as usize)
        .copied()
        .flatten()
    else {
        return 1.0;
    };
    let until = m.startup - i32::from(l.act_a);
    if until > 0 {
        return (until as f32 / 6.0).min(1.0);
    }
    let into_recovery = -until - m.active;
    if into_recovery < 0 || (into_recovery as f32) < age.floor() {
        0.0
    } else {
        1.0
    }
}

/// **The recoil**: out in `OUT` frames and back over the rest of `ROCK`, about
/// its feet; the least turn, radians, and what a blow of a third of its health
/// or more adds. The clock is the blow's age in simulated frames (`Blow::ago`
/// plus the picture's share of a frame), which the snapshot history gives, so
/// a rollback cannot pop it.
pub const OUT: f32 = 2.0;
pub const ROCK: f32 = 14.0;
pub const ROCKS: [f32; 2] = [0.09, 0.2];

/// How far out the recoil is, 0 to 1, `ago` frames after the blow: fast out,
/// slow back, and exactly zero from `ROCK` on.
pub fn gone(ago: f32) -> f32 {
    gone_over(ago, ROCK)
}

/// The same recoil over `long` frames instead of `ROCK`.
pub fn gone_over(ago: f32, long: f32) -> f32 {
    if ago < OUT {
        (ago + 1.0) / (OUT + 1.0)
    } else {
        let back = (1.0 - (ago - OUT) / (long - OUT)).max(0.0);
        back * back
    }
}

/// **The first hunt's animal in its opening rocks harder** (2027-01-02: the
/// film at play size could not show the ordinary recoil, which is about the
/// blow's own line and so turns the animal away from a camera behind the
/// striker, a few degrees of foreshortening). Here the turn is `OPEN_SCALE`
/// times the ordinary, capped at `OPEN_TURN` radians (15 degrees), it lasts
/// `OPEN_ROCK` frames, there is a sideways lean about the blow's own line as
/// much again, and the shove is `OPEN_SHOVE` times the ordinary.
pub const OPEN_SCALE: f32 = 2.0;
pub const OPEN_TURN: f32 = 0.26;
pub const OPEN_ROCK: f32 = 22.0;
pub const OPEN_SHOVE: f32 = 3.0;

/// The turn, radians, away along the blow, and the lean sideways, of the
/// opening's rock for a blow of this weight `ago` frames on.
pub fn opening_turn(heavy: f32, ago: f32) -> f32 {
    if ago >= OPEN_ROCK {
        return 0.0;
    }
    ((ROCKS[0] + ROCKS[1] * heavy) * OPEN_SCALE).min(OPEN_TURN) * gone_over(ago, OPEN_ROCK)
}

/// The turn, radians, of a blow of this weight (0.1 to 1) `ago` frames on.
pub fn rock_angle(heavy: f32, ago: f32) -> f32 {
    if ago >= ROCK {
        return 0.0;
    }
    (ROCKS[0] + ROCKS[1] * heavy) * gone(ago)
}

/// **Does the first hunt's animal rock in its own opening?** Its recovery
/// after a move, in which a blow is neither a flinch nor a fall: it pays the
/// damage and, until now, showed nothing (`docs/context/creatures/first-hunt.md`).
pub fn opens_to_rock(l: &sim::breed::world::Live) -> bool {
    l.kind as usize == sim::breed::homes::FIRST_HUNT && sim::breed::world::open(l)
}

/// The whole body's turn, radians, for the first hunt's animal struck `ago`
/// frames ago by a blow of weight `heavy`: zero anywhere but its opening, and
/// zero for a blow that landed before the opening began (`recoil`).
pub fn opening_rock(l: &sim::breed::world::Live, ago: f32, heavy: f32) -> f32 {
    if !opens_to_rock(l) {
        return 0.0;
    }
    rock_angle(heavy, ago) * recoil(l, ago)
}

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
/// **It starts at the hit, and every number after it takes the same path**
/// (the owner: "Do it like RO"): a blow that lands within this of where the
/// stream starts, metres, starts there too; one further off starts its own.
pub const SAME: f32 = 1.5;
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
/// one that goes past what the body allows), red, hanging twice as long.
pub const KILL: f32 = 1.45;
/// **A "!" number** (a true link, the fifth mark): this much of what its body
/// allows, never less than `SPECIAL_LEAST` pixels, and it snaps in: `SNAP[0]`
/// times its size, `SNAP[1]` of it `SNAP_IN` frames on, settling as long again.
pub const SPECIAL: f32 = 1.35;
pub const SPECIAL_LEAST: f32 = 25.0;
pub const SNAP: [f32; 2] = [1.75, 0.9];
pub const SNAP_IN: f32 = 4.0;
/// It holds its size for `SETTLE` frames and then shrinks to `END` of it,
/// soonest first, so the older in a stream are the smaller; fading out, so
/// that none is left a speck.
pub const SETTLE: f32 = 9.0;
pub const END: f32 = 0.5;
/// The sizes of the straight rise it replaces (`--hits rise`).
const RISING_SIZE: [f32; 2] = [21.0, 42.0];
/// From this share of the heaviest blow it is a heavy one, and coloured so.
pub const HEAVY: f32 = 0.6;
/// The running total: shown from the second hit, stands this long after the
/// last one and fades over the end of it. Its height, pixels at 760 tall.
/// Longer than the slowest wait inside a string: the Champion's third hammer
/// after his second, on the beat, is about 75 frames.
pub const TOTAL_STAND: u32 = 90;
pub const TOTAL_FADE: u32 = 12;
pub const TOTAL_SIZE: f32 = 44.0;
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
    /// Where the stream started when it was born.
    stream: [f32; 3],
    killed: bool,
    slot: usize,
    special: bool,
}

/// One number to paint: from a point in the world, moved `hop` hops to the
/// right and up ([`Drawn::off`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub at: [f32; 3],
    pub hop: [f32; 2],
    /// The struck body's height, metres.
    pub tall: f32,
    pub amount: i32,
    /// Its share of the size its body allows, and how far it has shrunk.
    pub weight: f32,
    pub shrink: f32,
    pub alpha: f32,
    pub heavy: bool,
    pub killed: bool,
    pub slot: usize,
    /// A "!" number, and the snap it lands with: 1 once it has.
    pub special: bool,
    pub snap: f32,
}

/// What a body `tall` metres high allows a number, pixels at 760 tall, when a
/// metre there is `metre` such pixels.
fn allowed(tall: f32, metre: f32) -> f32 {
    ((tall * OF_BODY).clamp(METRES[0], METRES[1]) * metre).clamp(SIZE[0], SIZE[1])
}

impl Drawn {
    /// Its height in pixels at 760 tall.
    pub fn size(&self, metre: f32) -> f32 {
        // The floor is what it begins at, a light blow's too.
        let floor = if self.special { SPECIAL_LEAST } else { SIZE[0] };
        ((allowed(self.tall, metre) * self.weight).max(floor) * self.shrink).max(LEAST) * self.snap
    }

    /// The height of its hop, the same for every body at that distance.
    pub fn rise(&self, metre: f32) -> f32 {
        (HOP * metre).clamp(RISE[0], RISE[1])
    }

    /// Where it is from its point, pixels right and down at 760 tall.
    pub fn off(&self, metre: f32) -> [f32; 2] {
        let rise = self.rise(metre);
        [self.hop[0] * rise, -self.hop[1] * rise]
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

/// **The watched player's run**: everything their own doing has taken off
/// every body, while hits keep landing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub amount: i32,
    pub alpha: f32,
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
    /// The raised plate turned a direct strike. Keep this with the blow
    /// even when the frill has dropped by the next rendered frame.
    pub glanced: bool,
    /// A jet or ground wave draws its impact on the surface it touched.
    pub surface_impact: bool,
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
    last: Option<u32>,
    /// The last blow, but for how long ago it was.
    amount: i32,
    share: f32,
    by: Option<By>,
    beast: Option<u8>,
    tick: bool,
    killed: bool,
    raised: bool,
    glanced: bool,
    surface_impact: bool,
    /// How many blows in the flurry.
    count: u32,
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
    /// The heaviest fighter blow yet. Creature attacks use their own units.
    heaviest: i32,
    hit: Option<u32>,
    /// Every seat a frame ago, and the one watched.
    seats: [Seat; MAX_PLAYERS],
    watched: usize,
    /// The run: its sum, how many numbers, and the last of them.
    run: i32,
    run_hits: u32,
    run_at: Option<u32>,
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
            run: 0,
            run_hits: 0,
            run_at: None,
            met: [false; MAX_PLAYERS],
            monsters_met: [false; MAX_MONSTERS],
            bred_met: [0; LIVE],
            caught: [(0, Struck::EMPTY); MAX_EFFECTS],
        }
    }
}

/// Her mark going off on the body in this slot on this frame: whose, and
/// whether it is the fifth. A creature has nobody else to be named for it,
/// and only the fifth is a "!".
fn mark_going_off(w: &World, slot: usize) -> Option<(u8, bool)> {
    let (cashed, cashed_for) = if let Some(seat) = slot.checked_sub(FIGHTERS_AT) {
        let p = &w.players[seat];
        (p.cashed, p.cashed_for)
    } else if slot >= bars::BRED_AT {
        let tally = w.bred.live[slot - bars::BRED_AT].tally;
        (tally.cashed, tally.cashed_for)
    } else if slot >= CRITTERS_AT {
        let tally = w.critters[slot - CRITTERS_AT].tally;
        (tally.cashed, tally.cashed_for)
    } else {
        let m = w.monsters.get(slot).copied().flatten()?;
        (m.cashed, m.cashed_for)
    };
    let mark = sim::shadow::going_off(cashed, cashed_for)?;
    Some((
        sim::shadow::cashed_by(cashed),
        sim::shadow::full_tally(mark),
    ))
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

    /// One simulated frame. `heaviest` is the hardest fighter-on-fighter
    /// blow available to the player in `seat`.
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
        // Compare jobs in the same health units. A heavy hit starts near
        // two scavenged hammer blows (HEAVY × 3). A large cash-in can
        // fill the scale without shrinking every subsequent click.
        let recruit = sim::Class::Recruit;
        let hammer = sim::moves::get(recruit, sim::moves::champion::HAMMER_GROUND);
        let creature_peak = (3 * sim::tuning::creature_worth(recruit, hammer.damage)).max(1);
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
            // As in the sound cue, the plate that took the blow is the
            // one *before* the step. The last guarded frame can land a
            // glancing cut while the animal is entering recovery.
            let raised = t.raised;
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
                            (t.count, t.last) = (0, None);
                        }
                        (t.low, t.low_frame) = (c.health, now);
                    }
                    if forward && (bars::BRED_AT..FIGHTERS_AT).contains(&slot) {
                        let l = &w.bred.live[slot - bars::BRED_AT];
                        t.raised = l.kind as usize == sim::breed::homes::FIRST_HUNT
                            && !sim::breed::world::open(l);
                    }
                    t.seen = now;
                    (t.at, t.beside) = start(c);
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
            if lost <= 0 {
                continue;
            }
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
            if t.last.is_none_or(|last| now - last >= TOTAL_STAND) {
                t.count = 0;
            }
            // **Where the stream starts**: where this blow met the body
            // (`place`, what is drawn there); a string's blows close by start
            // where its first did, moving only as the body does.
            let middle = t.at;
            let met = match who.beast {
                Some(beast) => place_from(w, slot, usize::from(beast)),
                None => place(w, slot, who.by.filter(|_| !who.tick)),
            }
            .map_or(middle, |p| p.at);
            let lean = [0, 1, 2].map(|k| met[k] - middle[k]);
            let off: f32 = (0..3).map(|k| (lean[k] - t.lean[k]).powi(2)).sum();
            if t.count == 0 || off > SAME * SAME {
                t.lean = lean;
            }
            t.count += 1;
            t.last = Some(now);
            let peak = if fought.is_some() {
                self.heaviest = self.heaviest.max(lost);
                self.heaviest
            } else {
                creature_peak
            };
            (t.amount, t.by, t.killed) = (lost, who.by, killed);
            (t.beast, t.tick) = (who.beast, who.tick);
            t.surface_impact = who
                .beast
                .and_then(|b| usize::from(b).checked_sub(bars::BRED_AT))
                .and_then(|i| w.bred.live.get(i))
                .is_some_and(|l| {
                    l.act == 3
                        && sim::breed::world::moves_of(l.kind as usize)
                            .0
                            .get(l.index as usize)
                            .copied()
                            .flatten()
                            .is_some_and(|m| {
                                m.kind == sim::breed::build::MoveKind::Spit
                                    || (sim::breed::strike::shockwave(m.kind)
                                        && i32::from(l.act_a) == m.startup + m.active - 1)
                            })
                });
            t.share = lost.min(peak) as f32 / peak as f32;
            // A true link, from who struck it; or her mark going off.
            let mark = mark_going_off(w, slot);
            t.glanced = raised && !killed && mark.is_none() && !who.tick;
            let who = match mark {
                Some((seat, _)) if fought.is_none() => Named {
                    by: Some(By {
                        seat,
                        kind: sim::moves::reaver::REAVE,
                        effect: None,
                    }),
                    beast: None,
                    tick: true,
                },
                _ => who,
            };
            let linked = who.by.filter(|_| !who.tick).is_some_and(|b| {
                let p = &w.players[usize::from(b.seat)];
                b.effect.is_none()
                    && (slot < CRITTERS_AT || fought.is_some())
                    && matches!(p.mechanic, sim::class::Mechanic::Forms { fury, .. } if fury.true_link)
            });
            let special = linked || mark.is_some_and(|m| m.1);
            // What nobody can be named for, on a creature, is the watched
            // player's when they are the only one there (a burn, a bleed).
            let mine = match who.by {
                Some(b) => usize::from(b.seat) == seat,
                None => fought.is_none() && w.present() == 1,
            };
            // The crosshair: any blow on a creature, and on a fighter only the
            // watched seat's own.
            if fought.is_none() || (mine && !who.tick) {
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
                killed,
                slot,
                special,
            });
            self.next = (self.next + 1) % NUMBERS;
            if mine {
                self.add_to_the_run(now, lost);
            }
        }
        for (s, was) in self.seats.iter_mut().enumerate() {
            was.keep(w, s);
        }
    }

    /// Take a number of the watched player's into their run.
    fn add_to_the_run(&mut self, now: u32, amount: i32) {
        if self.run_at.is_none_or(|last| now - last >= TOTAL_STAND) {
            (self.run, self.run_hits) = (0, 0);
        }
        self.run += amount;
        self.run_hits += 1;
        self.run_at = Some(now);
    }

    /// The numbers in the air, `alpha` of a frame on, oldest first so that
    /// the newest is painted over the others.
    pub fn numbers(&self, alpha: f32) -> impl Iterator<Item = Drawn> + '_ {
        self.ring().filter_map(move |n| {
            let age = self.frame.saturating_sub(n.born);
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
                tall: n.tall,
                amount: n.amount,
                weight: if n.killed {
                    KILL
                } else {
                    WEIGHT[0] + (WEIGHT[1] - WEIGHT[0]) * n.share
                },
                shrink: 1.0 - (1.0 - END) * gone.powf(0.6),
                alpha: ((1.0 - gone) * 2.5).min(1.0),
                heavy,
                killed: n.killed,
                slot: n.slot,
                special: n.special,
                snap: if n.special { snap(age) } else { 1.0 },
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

    /// The watched player's run, from the second hit.
    pub fn run(&self) -> Option<Run> {
        let ago = self.frame.saturating_sub(self.run_at?);
        (self.run_hits >= 2 && ago < TOTAL_STAND).then(|| Run {
            amount: self.run,
            alpha: ((TOTAL_STAND - ago) as f32 / TOTAL_FADE as f32).min(1.0),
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
            glanced: t.glanced,
            surface_impact: t.surface_impact,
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

/// How much bigger than itself a "!" number is, `age` frames old.
fn snap(age: f32) -> f32 {
    if age < SNAP_IN {
        SNAP[0] + (SNAP[1] - SNAP[0]) * age / SNAP_IN
    } else {
        SNAP[1] + (1.0 - SNAP[1]) * ((age - SNAP_IN) / SNAP_IN).min(1.0)
    }
}

fn fading(at: Option<u32>, now: u32, over: u32) -> f32 {
    at.map_or(0.0, |at| {
        1.0 - now.saturating_sub(at).min(over) as f32 / over as f32
    })
}
