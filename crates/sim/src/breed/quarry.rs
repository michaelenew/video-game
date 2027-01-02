//! **The quarry's tail** (`docs/world/creatures/quarry/design.md`, step 1): the
//! last forty metres of one long burrower, up out of the ground and fighting.
//!
//! It is a body of the generator's ([`GENOME`]: limbless, plated, a burrower)
//! that lies along a curve instead of a straight chain, with its hide as
//! fourteen **plates** that crack, are opened and come off.
//!
//! **It is one of the pool's four records** ([`super::world::Live`]), and no byte
//! of the snapshot beyond it: a tail has no eyes to remember a glance with, so
//! what it is doing and how its plates are lie where an animal keeps those
//! ([`Tail::of`], [`Tail::keep`]). Everything that meets a creature of the pool
//! -- a swing, a shot, a stone, the hit's flash -- meets this one.
//!
//! **Where it is, is a function**: the move, its frame, where it was aimed and
//! what it was doing before give four points, and the points a curve
//! ([`points`]). What is drawn, what is struck and what strikes are all read
//! off that.

use super::strike::{Hit, Sphere};
use super::world::{Live, MAX_BALLS, PartBox};
use super::*;
use crate::beast::MAX_PARTS;
use crate::burrow;
use crate::cart::FarEnd;
use crate::fixed::{cos_turns, sin_turns};
use crate::heave;
use crate::irons::CartPull;
use crate::math::{TAU, V3, atan2_turns, smoothstep, wide_flat_dist, wide_flat_len, wide_len};
use crate::tuning as t;

/// Its row: past every animal's of the table, which it is not one of.
pub const QUARRY: usize = super::world::ALL;

/// What it is made of.
pub const GENOME: Genome = Genome {
    stance: Stance::Limbless,
    head: HeadKind::Merged,
    segments: Segments {
        thorax: false,
        abdomen: false,
        tail: super::Tail::Level,
    },
    limbs: [None; STATIONS],
    minors: Minors {
        jaw: Jaw::Maw,
        crown: Crown::None,
        tail_tip: TailTip::Blade,
        hide: Hide::Plates,
        back: Back::Ridge,
    },
    sliders: Sliders {
        size: Fx::ONE,
        mass: fx(7, 10),
        pitch: Fx::ZERO,
        speed: fx(3, 5),
        reaction: fx(2, 5),
        aggression: fx(1, 4),
        tempo: fx(3, 10),
        guard: fx(3, 10),
    },
    form: Form {
        burrow: Burrow::Always,
        ..Form::NONE
    },
    mind: Mind::NONE,
    organ: Organ::NONE,
    menace: Menace::NONE,
};

/// Is this record the quarry's?
pub fn is(l: &Live) -> bool {
    l.kind as usize == QUARRY
}

/// How many pieces the tail is, and so how many plates.
pub const PLATES: usize = 14;

/// What it is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Doing {
    /// Under the ground, on its way to somebody.
    Under = 0,
    /// Breaking out: the ground works, then it is up.
    Burst = 1,
    /// Up, over whoever is there, choosing.
    Loom = 2,
    /// Reared, brought down along its aim, and lying there.
    Slam = 3,
    /// Swung low from one side to the other.
    Sweep = 4,
    /// Something has it fast to the ground.
    Held = 5,
    /// Going under.
    Dive = 6,
    /// Dead, and down.
    Dead = 7,
    /// **Irons in it, and running**, its tail behind it toward the cart.
    Run = 8,
    /// Spent, going under as it runs: a whale sounding.
    Sinks = 9,
    /// **Lying after a slam with a crowd at it, it rolls** over to one side:
    /// this way is a quarter turn back from its aim, and [`Doing::RollOn`] a
    /// quarter turn on.
    RollBack = 10,
    RollOn = 11,
    /// The tip alone breaks the turf. A bite at it wakes the rest.
    Lure = 12,
}

impl Doing {
    fn of(n: u8) -> Doing {
        match n {
            1 => Doing::Burst,
            2 => Doing::Loom,
            3 => Doing::Slam,
            4 => Doing::Sweep,
            5 => Doing::Held,
            6 => Doing::Dive,
            7 => Doing::Dead,
            8 => Doing::Run,
            9 => Doing::Sinks,
            10 => Doing::RollBack,
            11 => Doing::RollOn,
            12 => Doing::Lure,
            _ => Doing::Under,
        }
    }

    /// Which side a roll goes to, one or less one; `None` for anything else.
    pub fn rolls(self) -> Option<Fx> {
        match self {
            Doing::RollOn => Some(Fx::ONE),
            Doing::RollBack => Some(Fx::ONE.neg()),
            _ => None,
        }
    }
}

/// How a plate is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plate {
    Whole,
    Cracked,
    /// The socket under it shows.
    Off,
}

/// One thing it was doing: the move, how far into it, and its aim.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Stage {
    doing: Doing,
    frame: i32,
    /// Which way, turns, and how far, metres.
    aim: Fx,
    far: Fx,
}

/// **The tail as it is worked with**: the record, unpacked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tail {
    /// How far from the ambush the hunters started, for a retry.
    /// Zero for an already discovered animal (the old rehearsal and ranges).
    /// CONVOY when the approach comes from the march instead of a retry distance.
    ambush: u8,
    now: Stage,
    was: Stage,
    /// How much of each plate is left, 255 whole; and how far it is open.
    plate: [u8; PLATES],
    open: [u8; PLATES],
    /// Frames it is still held, and until it can be held again.
    hold: u16,
    again: u16,
    /// Frames of rest it owes; on the run, frames it has left once its wind
    /// is gone.
    rests: u16,
    /// Its wind, [`FULL`] when fresh. It never comes back from nought.
    wind: u16,
    /// Which way its root is going on the run, raw turns.
    heading: i16,
    /// Which way round the lane it went.
    clockwise: bool,
    /// What it has taken inside its sockets, and whether that was too much.
    pain: u16,
    roused: bool,
    /// How many were hunting it when it woke.
    seats: u8,
    /// The move before this one, so it is not a third time the same.
    twice: bool,
    /// The seat it is after, and how many blows running it has chosen them.
    after: u8,
    times: u8,
    rng: u32,
    /// The line it goes along, and how far.
    way: Way,
    /// How far the ground under its middle and its end has been lifted, in
    /// parts of a metre ([`OVER`]).
    over: [i8; 2],
}

fn low(v: i16) -> [u8; 2] {
    v.to_le_bytes()
}

impl Tail {
    pub fn of(l: &Live) -> Tail {
        let s = &l.brain.seen;
        let mut bytes = [0u8; 2 * PLATES];
        for (n, g) in s[..2].iter().enumerate() {
            let words = [
                low(g.x),
                low(g.y),
                low(g.z),
                low(g.vx),
                low(g.vz),
                g.frame.to_le_bytes(),
                g.size.to_le_bytes(),
            ];
            for (k, w) in words.iter().enumerate() {
                bytes[n * PLATES + 2 * k] = w[0];
                bytes[n * PLATES + 2 * k + 1] = w[1];
            }
        }
        let mut plate = [0; PLATES];
        let mut open = [0; PLATES];
        plate.copy_from_slice(&bytes[..PLATES]);
        open.copy_from_slice(&bytes[PLATES..]);
        Tail {
            ambush: s[0].flags,
            now: Stage {
                doing: Doing::of(l.brain.last),
                frame: l.act_a as i32,
                aim: Fx::from_raw(l.act_b as i32),
                far: Fx::from_raw(l.dist),
            },
            was: Stage {
                doing: Doing::of(l.index),
                frame: l.share as i32,
                aim: Fx::from_raw(l.wall as i16 as i32),
                far: Fx::from_raw((l.roll[0] as i32) << 8),
            },
            plate,
            open,
            hold: s[2].frame,
            again: s[2].size,
            rests: s[2].x as u16,
            wind: s[2].vx as u16,
            heading: s[2].vz,
            twice: s[2].flags & 1 != 0,
            roused: s[2].flags & 2 != 0,
            clockwise: s[2].flags & 4 != 0,
            seats: (s[2].flags >> 4) + 1,
            pain: l.roll[1] as u16,
            after: s[2].y as u8,
            times: s[2].z as u8,
            over: [s[2].y, s[2].z].map(|w| (w >> 8) as i8),
            rng: l.brain.rng[0],
            way: Way::of(l.brain.rng[1]),
        }
    }

    pub fn keep(&self, l: &mut Live) {
        let mut bytes = [0u8; 2 * PLATES];
        bytes[..PLATES].copy_from_slice(&self.plate);
        bytes[PLATES..].copy_from_slice(&self.open);
        let word = |k: usize| [bytes[2 * k], bytes[2 * k + 1]];
        for (n, g) in l.brain.seen[..2].iter_mut().enumerate() {
            let at = n * PLATES / 2;
            g.x = i16::from_le_bytes(word(at));
            g.y = i16::from_le_bytes(word(at + 1));
            g.z = i16::from_le_bytes(word(at + 2));
            g.vx = i16::from_le_bytes(word(at + 3));
            g.vz = i16::from_le_bytes(word(at + 4));
            g.frame = u16::from_le_bytes(word(at + 5));
            g.size = u16::from_le_bytes(word(at + 6));
        }
        // The plates occupy two records except for their flag bytes.
        l.brain.seen[0].flags = self.ambush;
        let s = &mut l.brain.seen[2];
        s.frame = self.hold;
        s.size = self.again;
        s.x = self.rests as i16;
        s.vx = self.wind as i16;
        s.vz = self.heading;
        s.flags = self.twice as u8
            | (self.roused as u8) << 1
            | (self.clockwise as u8) << 2
            | (self.seats.saturating_sub(1).min(15)) << 4;
        l.roll[1] = self.pain as i16;
        // The seat and the count in the low halves, what it lies over in the
        // high ones.
        let word = |low: u8, high: i8| (high as i16) << 8 | low as i16;
        s.y = word(self.after, self.over[0]);
        s.z = word(self.times, self.over[1]);
        l.brain.last = self.now.doing as u8;
        l.act_a = self.now.frame.min(i16::MAX as i32) as i16;
        l.act_b = turn16(self.now.aim);
        l.dist = self.now.far.raw();
        l.index = self.was.doing as u8;
        l.share = self.was.frame.clamp(0, u16::MAX as i32) as u16;
        l.wall = turn16(self.was.aim) as u16;
        l.roll[0] = (self.was.far.raw() >> 8).clamp(0, i16::MAX as i32) as i16;
        l.brain.rng[0] = self.rng;
        l.brain.rng[1] = self.way.word();
        l.facing = l.act_b;
    }

    /// A Champion has caught this low sweep. Record the actual contact
    /// stage as the start of the recoil. The tail must still recover before
    /// choosing its next attack. No hit on the ground is undone.
    pub(crate) fn repel_sweep(l: &mut Live) -> bool {
        if !is(l) {
            return false;
        }
        let mut tail = Self::of(l);
        if tail.now.doing != Doing::Sweep || tail.repelled_at().is_some() {
            return false;
        }
        tail.was = tail.now;
        tail.keep(l);
        true
    }

    /// A normal sweep starts from Loom. A snapshot of a live sweep followed
    /// by the same sweep means the two bodies met partway through the arc.
    pub fn repelled_at(&self) -> Option<i32> {
        let from = t::quarry_cocks();
        (self.now.doing == Doing::Sweep
            && self.was.doing == Doing::Sweep
            && (from + 3..from + SWINGS - 3).contains(&self.was.frame))
        .then_some(self.was.frame)
    }

    /// This animal hunts by deception, including on subsequent dives.
    pub fn lures(&self) -> bool {
        self.ambush != 0
    }

    pub fn doing(&self) -> Doing {
        self.now.doing
    }

    pub fn frame(&self) -> i32 {
        self.now.frame
    }

    /// **Which way it is laying itself**, turns, and how far off: what its
    /// wind-up shows.
    pub fn aimed_at(&self) -> (Fx, Fx) {
        (self.now.aim, self.now.far)
    }

    /// The seat it is after.
    pub fn after(&self) -> usize {
        self.after as usize
    }

    /// **Who the next blow is for**: anybody it can reach, by its own dice,
    /// and nobody three times running while there is somebody else. The
    /// nearest of a crew would otherwise be the only one it ever fought.
    fn choose(&mut self, root: V3, fighters: &[(u8, V3)]) {
        let reach = t::quarry_reach().add(PAST);
        let may = |&(seat, at): &(u8, V3), after: u8, times: u8| {
            wide_flat_dist(root, at) <= reach && (seat != after || times < 2)
        };
        let (after, times) = (self.after, self.times);
        let among = fighters.iter().filter(|f| may(f, after, times)).count();
        // No dice for one: there is nothing to choose.
        let pick = if among > 1 {
            self.roll(among as u32)
        } else {
            0
        };
        let chosen = fighters
            .iter()
            .filter(|f| may(f, after, times))
            .nth(pick as usize)
            .map(|f| f.0);
        if let Some(seat) = chosen {
            self.times = if seat == after {
                times.saturating_add(1)
            } else {
                1
            };
            self.after = seat;
        }
    }

    /// Turn to something else, from the pose it is in.
    fn turn_to(&mut self, doing: Doing) {
        // Cut short having hardly left the one before, it is still nearer that
        // one's pose than its own.
        if self.now.frame >= BLENDS / 2 {
            self.was = self.now;
        }
        self.now = Stage {
            doing,
            frame: 0,
            ..self.now
        };
    }

    pub fn plate(&self, n: usize) -> Plate {
        match self.plate[n] {
            0 => Plate::Off,
            1..=127 => Plate::Cracked,
            _ => Plate::Whole,
        }
    }

    /// How far plate `n` stands open, nought to one.
    pub fn open(&self, n: usize) -> Fx {
        Fx::ratio(self.open[n] as i32, 255)
    }

    /// What is left of its wind, nought to one.
    pub fn wind(&self) -> Fx {
        Fx::ratio(self.wind as i32, FULL as i32)
    }

    /// **It has run itself out.** The body's part of the fight starts here.
    pub fn spent(&self) -> bool {
        self.wind == 0
    }

    /// **It has been hurt past what it will bear**, once and for good: the
    /// body's rising will hang on it.
    pub fn roused(&self) -> bool {
        self.roused
    }

    /// The slam it is beating the ground with on the run, if it is in one:
    /// frames into it, and which side of the cart.
    fn beat(&self) -> Option<(i32, Fx)> {
        if self.now.doing != Doing::Run {
            return None;
        }
        beat_at(self.now.frame)
    }

    /// **The frame of it that warns**, and lands: frames into a slam on the
    /// run. For a test and a picture.
    pub fn beating(&self) -> Option<i32> {
        self.beat().map(|b| b.0)
    }

    /// **How fast its root is ploughing the ground**, metres a second, while
    /// it is running along it: on the run, going under as it runs, and pulling
    /// up out of one. `None` otherwise. For what is heard of it.
    pub fn ploughing(&self) -> Option<Fx> {
        let f = self.now.frame;
        let left = |over: i32| Fx::ONE.sub(Fx::ratio(f.clamp(0, over), over.max(1)));
        match self.now.doing {
            Doing::Run => Some(self.speed()),
            Doing::Sinks if f < SINKS => Some(self.speed().mul(left(SINKS))),
            Doing::Loom if self.was.doing == Doing::Run && f < t::quarry_stops() => {
                Some(self.speed().mul(left(t::quarry_stops())))
            }
            // A pass breaker's back, cresting: at the run's own pace, by how
            // much of it is out.
            // Heard the whole pass, buried or not: the ground is felt going
            // before the back is seen ([`LEAD`]).
            Doing::Under => self
                .cresting()
                .map(|c| t::quarry_runs().mul(c.max(LEAD_HEARD))),
            _ => None,
        }
    }

    /// **A pass breaker's back riding the floor**, how much of it is out,
    /// nought to one: `Some` only while the pit's clock is running it along a
    /// pass (`crate::underfall::clock`), under the ground otherwise. For what is
    /// drawn, ploughed and heard of it.
    pub fn cresting(&self) -> Option<Fx> {
        crest_of(&self.now)
    }

    /// **Which way a pass is going**, flat and unit, while one is on: where
    /// the ground ahead of its head swells and is heard ([`LEAD`]).
    pub fn going(&self) -> Option<V3> {
        self.cresting().map(|_| V3::from_turns(self.now.aim))
    }

    /// Ready to be ridden: standing, its end toward `aim`, turns. For
    /// [`crate::World::quarry_ride`].
    pub(crate) fn stand_toward(&mut self, aim: Fx) {
        self.now = Stage {
            doing: Doing::Loom,
            frame: 2 * BLENDS,
            aim,
            far: fx(20, 1),
        };
        self.was = self.now;
    }

    /// Is any of it lying where it can be got at?
    pub fn down(&self) -> bool {
        match self.now.doing {
            Doing::Held | Doing::Dead => true,
            Doing::Slam => {
                let at = self.now.frame - t::quarry_rear() - STRIKES;
                (0..t::quarry_down()).contains(&at)
            }
            _ => false,
        }
    }

    /// What its roll deals: more for each hunter after the third.
    fn roll_deals(&self) -> i32 {
        t::quarry_roll() + t::quarry_roll_more() * (self.seats as i32 - 3).max(0)
    }

    /// Is the ground shaking where it has just landed?
    fn shakes(&self) -> bool {
        let into = match self.now.doing {
            Doing::Slam => self.now.frame,
            Doing::Run => self.beat().map_or(0, |b| b.0),
            _ => 0,
        };
        let land = lands_at();
        (land + 1..land + 4).contains(&into)
    }

    /// How far the ground under its middle and under its end has been lifted,
    /// metres, as it lies over it.
    pub fn risen(&self) -> [Fx; 2] {
        self.over.map(|o| Fx::ratio(o as i32, OVER))
    }

    /// **It lies on broken ground and not in it**: what it is over follows the
    /// ground under it, no faster than its weight allows. Never down into a
    /// hole: it bridges one. Under the ground it is over nothing.
    fn rides(&mut self, root: V3, rise: impl Fn(V3) -> Fx) {
        let up = !matches!(
            self.now.doing,
            Doing::Under | Doing::Burst | Doing::Dive | Doing::Sinks | Doing::Dead
        );
        let p = flat_points(self);
        let most = ((t::quarry_climbs().mul(crate::DT).raw() * OVER) >> 16).max(1);
        for (over, u) in self.over.iter_mut().zip([MIDDLE, Fx::ONE]) {
            let want = if up {
                let under = along(&p, u);
                rise(root.add(V3::new(under.x, Fx::ZERO, under.z))).max(Fx::ZERO)
            } else {
                Fx::ZERO
            };
            // Up to the next step of what it is kept in, so never sunk in.
            let want = ((want.raw() * OVER + 0xFFFF) >> 16).min(i8::MAX as i32);
            let by = (want - *over as i32).clamp(-most, most);
            *over = (*over as i32 + by) as i8;
        }
    }

    /// **May it be held?** Only while it is down, and not again too soon.
    pub fn may_be_held(&self) -> bool {
        self.now.doing != Doing::Dead
            && self.now.doing != Doing::Held
            && self.down()
            && self.again == 0
    }

    /// Hold it: whether it is.
    pub fn hold(&mut self) -> bool {
        if !self.may_be_held() {
            return false;
        }
        self.turn_to(Doing::Held);
        self.hold = t::quarry_hold().clamp(0, u16::MAX as i32) as u16;
        true
    }

    /// Let it go, if it is held.
    pub fn free(&mut self) {
        if self.now.doing == Doing::Held {
            self.hold = 0;
        }
    }

    /// Take plate `n` off: the developer's hook, and a test's.
    pub fn strip(&mut self, n: usize) {
        self.plate[n] = 0;
    }

    /// Crack plate `n`, if it is whole: the developer's hook.
    pub fn crack(&mut self, n: usize) {
        if self.plate(n) == Plate::Whole {
            self.plate[n] = 100;
        }
    }

    /// Force a cracked plate open by `share` of the way. Whether it gave.
    pub fn open_plate(&mut self, n: usize, share: Fx) -> bool {
        if self.plate(n) != Plate::Cracked {
            return false;
        }
        let more = share.mul(Fx::from_int(255)).to_int().clamp(0, 255) as u8;
        self.open[n] = self.open[n].saturating_add(more);
        true
    }

    fn roll(&mut self, of: u32) -> u32 {
        // A step of a linear generator; its high bits are the good ones.
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.rng >> 16) % of
    }
}

fn turn16(v: Fx) -> i16 {
    v.raw() as i16
}

// ---------------------------------------------------------------------------
// Where it is
// ---------------------------------------------------------------------------

/// Frames from reared to down: a blow is quick, its warning is not.
pub const STRIKES: i32 = 13;
/// Frames of the swing, and of coming up after a blow.
pub const SWINGS: i32 = 38;
const RISES: i32 = 40;
/// Frames of the roll itself.
pub const ROLLS: i32 = 30;
/// How far the other way it gathers before it rolls, turns.
const GATHERED: Fx = fx(1, 40);
/// **How high it gathers itself**: what its curve's three outer points are
/// lifted by, metres. Low enough that somebody under its end still sees it.
const GATHER_LIFTS: [Fx; 3] = [fx(3, 2), fx(5, 1), fx(2, 1)];
/// What they are lifted by as it goes over, and from how many frames before
/// that its middle heaves up to it: the last thing it does before it rolls,
/// done by the time it strikes anybody ([`out`]).
const THROWN_LIFTS: [Fx; 3] = [fx(3, 1), fx(11, 1), fx(7, 2)];
const HEAVES: i32 = 10;
/// **The wound spring**: how far its end has turned about its own length,
/// away from the side it will go, when it has gathered, turns. The root turns
/// only [`ROOT_WINDS`] of that, so its plates make a spiral.
const WOUND: Fx = fx(7, 20);
const ROOT_WINDS: Fx = fx(1, 4);
/// How far round it is when it has gone across, turns: its belly up. It makes
/// the whole turn as it comes back up.
const OVERTURNED: Fx = fx(1, 2);
/// How far it trembles while it holds wound, turns, and how often, frames.
const TREMBLES: Fx = fx(1, 50);
const TREMBLE: i32 = 9;
/// Frames the ground works before it breaks out is a knob; frames it is
/// breaking out, and going under.
const BREAKS: i32 = 24;
const DIVES: i32 = 50;
/// Frames in which it leaves the pose it was in for the next move's.
const BLENDS: i32 = 14;

/// Four points of a curve off the root: ahead, up and to the side, metres.
type Pose = [V3; 4];

const fn at(x: i32, y: i32, z: i32) -> V3 {
    V3::new(fx(x, 10), fx(y, 10), fx(z, 10))
}

/// **A pass breaker's back, riding the floor** (`crate::underfall::clock`):
/// trailing behind its root (which is its head, going the way it goes), the
/// plates' middle line a hand over the ground by the head and a man's height
/// under it at the end. The clock sinks it by [`CREST_DEPTH`] less what it
/// lets show, so that a pass is a body that comes up through the floor along
/// its length and goes down again.
const CRESTS: Pose = [at(0, 6, 0), at(-120, 9, 0), at(-240, 5, 0), at(-330, -8, 0)];
/// **How far ahead of a pass's head the ground swells and splits**, metres
/// (about a second at its pace), and how much of the run's loudness is heard
/// of it before any of its back is out.
pub const LEAD: Fx = fx(20, 1);
const LEAD_HEARD: Fx = fx(1, 2);

/// How far under that a back is when it shows none of itself, metres.
const CREST_DEPTH: Fx = fx(6, 1);

/// **A pass's back is a coil, not a run** (2027-01-02, the lead's reading of
/// the first two sets: "a long tan wall with a flat top line"): the ground
/// holds a hump every [`HUMP_EVERY`] metres of the lane, and the body goes
/// through them, so that only a stretch of it (about two and a half of its
/// fourteen plates) is out at once and the top line is a curve, up by
/// [`HUMP_PEAK`] over its flat line and down by [`HUMP_DIP`] under it. Which
/// plates are up is a function of how far the head has run (`run`, kept in the
/// stage's frame by [`pass_to`]) and how far behind the head the plate is.
pub const HUMP_EVERY: Fx = fx(16, 1);
///
/// **One body, low-high-low** (2027-01-02, the fourth set: the humps read as
/// two boulders with a gap, because the troughs dipped 3.4 m under the floor):
/// between humps the back stays [`LOW_BACK`] proud of the floor (its plates'
/// tops, so the line of it is seen and joined), and a hump crowns
/// [`HUMP_SPAN`] over that. A low plate's sphere is its girth, so it reaches
/// the floor in a patch about a metre across and no wider: the swell ahead is
/// still the tell, and a fighter beside the low back is hit only if the sphere
/// reaches him.
pub const LOW_BACK: Fx = fx(12, 10);
pub const HUMP_SPAN: Fx = fx(18, 10);
/// How fast the crests travel along the lane, of the body's pace.
pub const HUMP_PACE: Fx = fx(3, 5);
/// How much of each hump's length is up: the sine must pass this (of one).
const HUMP_EDGE: Fx = fx(3, 10);

/// **How far up the lane's hump is at a lane point**, nought (buried) to one
/// (the crown), for the plate `behind` metres back of a head that has run
/// `run`.
pub fn hump(run: Fx, behind: Fx) -> Fx {
    // The crests travel on the ground at [`HUMP_PACE`] of the body's own pace,
    // so every point of the lane is crossed by one during a pass.
    let turns = run.mul(Fx::ONE.sub(HUMP_PACE)).sub(behind).div(HUMP_EVERY);
    let wave = sin_turns(Fx::from_raw(turns.raw() & 0xFFFF));
    smoothstep(
        wave.sub(HUMP_EDGE)
            .div(Fx::ONE.sub(HUMP_EDGE))
            .clamp(Fx::ZERO, Fx::ONE),
    )
}

/// **How high a back's joint is** for its hump, metres over the floor it rides,
/// as the centre of a plate of this `girth`: its top [`LOW_BACK`] over the floor
/// in a trough, [`HUMP_SPAN`] more at a crown.
pub fn hump_centre(run: Fx, behind: Fx, girth: Fx) -> Fx {
    LOW_BACK.sub(girth).add(hump(run, behind).mul(HUMP_SPAN))
}

/// How far a pass's head has run, metres: kept in the stage a pass does not
/// use (`was`), as the turn it has no other use for, in sixteenths of a metre.
/// (Not `now.frame`: the step reads that as the under-ground clock.)
fn run_of(tail: &Tail) -> Fx {
    Fx::from_raw(tail.was.aim.raw() << 12)
}

/// **How high a pass's back rides**, nought (under the floor) to one (its
/// plates standing out of it), if the stage is a pass's: it is carried in a
/// length the animal never has under the ground, `far` below minus one.
fn crest_of(s: &Stage) -> Option<Fx> {
    (s.doing == Doing::Under && s.far < Fx::ZERO)
        .then(|| s.far.neg().sub(Fx::ONE).clamp(Fx::ZERO, Fx::ONE))
}

/// The pose of a pass at crest `c`.
fn crested(c: Fx) -> Pose {
    let sunk = Fx::ONE.sub(c).mul(CREST_DEPTH);
    CRESTS.map(|p| V3::new(p.x, p.y.sub(sunk), p.z))
}

/// **The floor a pass's back rides over**, metres above its root, at the
/// body's middle (half way along it) and at its end: the clock samples the
/// ground there each frame ([`pass_to`]) and they are kept in the stage the
/// pass does not use (`was`), offset so that a fall is as good as a rise. The
/// plates between lie on the line through the root and those two.
fn pass_floors(s: &Stage) -> [Fx; 2] {
    let mid = Fx::from_raw((s.frame - 32_768) << 8);
    let end = s.far.sub(PASS_BIAS);
    [mid, end]
}

/// Added to the end's floor so it is kept as a length, which is never below
/// nought (metres; a pass's floor may fall this far under its root).
const PASS_BIAS: Fx = fx(64, 1);

/// How far the floor under a pass is above its root, `behind` metres back
/// along it: the line through the root and the two samples.
fn floor_behind(floors: [Fx; 2], behind: Fx) -> Fx {
    let [mid, end] = floors;
    let half = along(&CRESTS, Fx::ratio(1, 2)).x.neg();
    let whole = CRESTS[3].x.neg();
    let behind = behind.max(Fx::ZERO);
    if behind <= half {
        mid.mul(behind.div(half.max(fx(1, 10))))
    } else {
        mid.add(
            end.sub(mid)
                .mul(behind.sub(half).div(whole.sub(half).max(fx(1, 10)))),
        )
    }
}

const BURIED: Pose = [
    at(0, -70, 0),
    at(-30, -90, 0),
    at(-60, -110, 0),
    at(-90, -130, 0),
];
/// **Up, and coiled**: leant back and bent to one side, its end brought round
/// the other way and hanging over whoever it is after. A post seen end-on is a
/// stick; this shows its curve from where he stands. `far` is how far off it
/// takes him to be, and `f` the frame of standing there, over which the coil
/// tightens and slackens. It never goes across: on the way it would be the
/// straight post again, and it did, in the film.
fn looms(far: Fx, f: i32) -> Pose {
    let bend = fx(9, 10).add(cos_turns(Fx::ratio(f % COILS, COILS)).mul(fx(1, 10)));
    let bob = sin_turns(Fx::ratio(f % 97, 97));
    // Short of him, so its end is in front of his eyes and not over his head.
    let out = far.mul(fx(13, 20)).max(fx(12, 1)).min(fx(20, 1));
    [
        ROOT,
        V3::new(fx(-4, 1), fx(13, 1), bend.mul(fx(10, 1))),
        V3::new(out.mul(fx(7, 20)), fx(17, 1), bend.mul(fx(15, 2))),
        V3::new(out, fx(17, 2).add(bob), bend.mul(fx(-7, 2))),
    ]
}
/// Where every pose of it that stands starts from: under the floor.
const ROOT: V3 = at(0, -40, 0);
/// Frames it takes to tighten and slacken.
const COILS: i32 = 90;
/// How fast its end draws in and out after him while it stands there, metres
/// a frame: it does not leap to somebody else.
const FOLLOWS: Fx = fx(1, 10);
const REARS: Pose = [
    at(0, -40, 0),
    at(-90, 150, 0),
    at(-60, 280, 0),
    at(70, 270, 0),
];
/// Down by the root and along at a man's middle: somebody standing anywhere
/// from nine metres out is struck, and past the middle a jump clears it.
const LOW: Pose = [at(0, -40, 0), at(40, 80, 0), at(180, 8, 0), at(330, 13, 0)];
const LIES: Pose = [
    at(0, -40, 0),
    at(80, 34, 10),
    at(200, 9, 40),
    at(330, 7, -20),
];

/// Brought down `far` metres ahead: **steeply by the root, and lying along the
/// ground for its outer half**, so there is a length of it to work on and not
/// a tip. It cannot be laid shorter than it is long: somebody nearer than
/// [`LAID`] is under the middle of it and not its end.
fn downed(far: Fx) -> Pose {
    let out = far.max(LAID);
    // Short of its whole reach it arches higher, so there is as much of it
    // either way.
    let over = fx(31, 1).sub(out).max(Fx::ZERO);
    [
        ROOT,
        V3::new(
            out.mul(fx(1, 20)),
            fx(10, 1).add(over.mul(fx(3, 10))),
            Fx::ZERO,
        ),
        // Under the floor, so the curve comes down to it early and stays.
        V3::new(out.mul(fx(3, 10)), fx(-2, 1), Fx::ZERO),
        V3::new(out, fx(9, 10), Fx::ZERO),
    ]
}

/// The shortest it lays itself, metres.
const LAID: Fx = fx(24, 1);

fn mixed(a: &Pose, b: &Pose, k: Fx) -> Pose {
    std::array::from_fn(|i| a[i].add(b[i].sub(a[i]).scale(k)))
}

/// A pose turned about its root by `by` turns.
fn swung(p: &Pose, by: Fx) -> Pose {
    let (s, c) = (sin_turns(by), cos_turns(by));
    p.map(|v| V3::new(v.x.mul(c).sub(v.z.mul(s)), v.y, v.x.mul(s).add(v.z.mul(c))))
}

/// How far to the side a sweep is drawn back, turns.
const DRAWN: Fx = fx(7, 25);

/// The pose of a stage, off the root, ahead along its aim.
fn pose(s: &Stage, wind: Fx) -> Pose {
    let f = s.frame;
    let to = |from: i32, over: i32| smoothstep(Fx::ratio((f - from).clamp(0, over), over.max(1)));
    let sway = |every: i32, by: Fx| sin_turns(Fx::ratio(f % every, every)).mul(by);
    match s.doing {
        Doing::Under => match crest_of(s) {
            Some(c) => crested(c),
            None => BURIED,
        },
        Doing::Lure => {
            // A low, feeding shape. Two quick tugs followed by a long pause,
            // then a glance the other way. Only the last plates are exposed.
            // The hidden bend brings the tip back above the root, within the
            // existing eruption disc even when the hunter stands beside it.
            let tuck = f % COILS;
            let tug = if tuck < COILS / 3 {
                sin_turns(Fx::ratio(tuck * 6, COILS))
            } else {
                Fx::ZERO
            };
            let glance = sway(COILS * 2, fx(7, 10));
            [
                BURIED[0],
                at(-110, -110, 0),
                at(-30, -25, 0),
                V3::new(
                    fx(1, 1).add(tug.mul(fx(1, 4))),
                    fx(9, 10).add(sway(COILS, fx(1, 5))).sub(tug.mul(fx(1, 5))),
                    glance,
                ),
            ]
        }
        Doing::Burst => mixed(&BURIED, &looms(s.far, 0), to(t::quarry_warns(), BREAKS)),
        Doing::Dive => mixed(&looms(s.far, 0), &BURIED, to(0, DIVES)),
        Doing::Loom => looms(s.far, f),
        Doing::Slam => {
            let rear = t::quarry_rear();
            let down = downed(s.far);
            if f < rear {
                // Up in the first half, and hanging there.
                mixed(&looms(s.far, 0), &REARS, to(0, rear * 2 / 3))
            } else if f < rear + STRIKES {
                // Faster and faster.
                let k = Fx::ratio(f - rear, STRIKES);
                mixed(&REARS, &down, k.mul(k))
            } else {
                mixed(
                    &down,
                    &looms(s.far, 0),
                    to(rear + STRIKES + t::quarry_down(), RISES),
                )
            }
        }
        Doing::Sweep => {
            let cock = t::quarry_cocks();
            if f < cock {
                mixed(&looms(s.far, 0), &swung(&LOW, DRAWN), to(0, cock * 2 / 3))
            } else {
                let turn = DRAWN.sub(DRAWN.add(DRAWN).mul(to(cock, SWINGS)));
                mixed(
                    &swung(&LOW, turn),
                    &looms(s.far, 0),
                    to(cock + SWINGS, RISES),
                )
            }
        }
        Doing::Held => {
            // It bucks: the middle heaves, the end stays where it is pinned.
            let mut p = downed(s.far);
            let heave = |every: i32| sin_turns(Fx::ratio(f % every, every)).abs();
            p[1].y = p[1].y.add(heave(46).mul(fx(5, 2)));
            p[2].y = p[2].y.add(heave(34).mul(fx(3, 2)));
            p[2].z = sway(58, fx(3, 2));
            p
        }
        Doing::RollBack | Doing::RollOn => {
            // **It gathers, then goes over.** First the length of it comes up
            // off the ground, draws a little the other way and twists about
            // itself the other way too ([`twist`]); then it is flung down and
            // across to its side, turning over; then up over them again.
            let warns = t::quarry_roll_warns();
            let side = s.doing.rolls().unwrap_or(Fx::ONE);
            let down = downed(s.far);
            let mut up = down;
            let heaved = to(warns - HEAVES, HEAVES + 3);
            for (point, (low, high)) in up[1..]
                .iter_mut()
                .zip(GATHER_LIFTS.iter().zip(THROWN_LIFTS))
            {
                point.y = point.y.add(crate::math::lerp(*low, high, heaved));
            }
            let back = side.mul(GATHERED).neg();
            let over = side.mul(t::quarry_roll_turns());
            if f < warns {
                mixed(&down, &swung(&up, back), to(0, warns * 2 / 3))
            } else if f < warns + ROLLS {
                let k = to(warns, ROLLS);
                swung(
                    &mixed(&up, &down, to(warns, ROLLS / 3)),
                    crate::math::lerp(back, over, k),
                )
            } else {
                mixed(
                    &swung(&down, over),
                    &looms(s.far, 0),
                    to(warns + ROLLS, RISES),
                )
            }
        }
        Doing::Dead => LIES,
        Doing::Run => {
            let run = runs(f, wind);
            match beat_at(f) {
                Some((into, side)) => beats(&run, into, side),
                None => run,
            }
        }
        Doing::Sinks => BURIED,
    }
}

/// **How far round it is turned about its own length** at `u` of it, in a
/// stage, turns: more than nought is toward where a roll goes, its back going
/// that way first. Nought for everything but a roll.
///
/// A roll is one whole turn: wound back while it gathers (more at the end than
/// at the root), unwound past its back and half way round as it goes across,
/// and home as it comes up. It moves only which way its plates face, and not
/// where any of it is, so it takes nothing from what a roll strikes.
fn twist(s: &Stage, u: Fx) -> Fx {
    let Some(side) = s.doing.rolls() else {
        return Fx::ZERO;
    };
    let f = s.frame;
    let to = |from: i32, over: i32| smoothstep(Fx::ratio((f - from).clamp(0, over), over.max(1)));
    let warns = t::quarry_roll_warns();
    let wound = WOUND
        .mul(ROOT_WINDS.add(Fx::ONE.sub(ROOT_WINDS).mul(u)))
        .neg();
    let turned = if f < warns {
        // Wound, it holds there and trembles.
        let held = to(warns / 2, warns / 4);
        let tremble = sin_turns(Fx::ratio(f % TREMBLE, TREMBLE))
            .mul(TREMBLES)
            .mul(held);
        wound.mul(to(0, warns * 2 / 3)).add(tremble)
    } else if f < warns + ROLLS {
        crate::math::lerp(wound, OVERTURNED, to(warns, ROLLS))
    } else {
        crate::math::lerp(OVERTURNED, Fx::ONE, to(warns + ROLLS, RISES))
    };
    turned.mul(side)
}

/// The turn at `u` this frame: the stage's, come out of the one before as the
/// pose is ([`blend`]). A whole turn is no turn.
fn twisted(tail: &Tail, u: Fx) -> Fx {
    let now = twist(&tail.now, u);
    let Some(k) = blend(tail) else {
        return now;
    };
    let was = twist(&tail.was, u).raw() & 0xFFFF;
    let was = if was > 0x8000 { was - 0x10000 } else { was };
    crate::math::lerp(Fx::from_raw(was), now, k)
}

/// How far out of the pose it was in and into its move's it is, nought to
/// one; `None` once it is there.
fn blend(tail: &Tail) -> Option<Fx> {
    // A pass holds its clock at nought and is always in the pose it is in.
    if crest_of(&tail.now).is_some() {
        return None;
    }
    // A fall is slower than a change of mind, and the run's comings and goings
    // slower yet: a line is made fast to it through them.
    let over = match (tail.now.doing, tail.was.doing) {
        (Doing::Dead, _) => DIVES,
        (Doing::Run, _) => RUNS_IN,
        (Doing::Sinks, _) => SINKS,
        (Doing::Loom, Doing::Run) => PULLS_UP,
        _ => BLENDS,
    };
    (tail.now.frame < over).then(|| smoothstep(Fx::ratio(tail.now.frame, over)))
}

/// **The four points of its curve this frame**, off the root, in the world's
/// axes: the pose of what it is doing, come out of the one it was in.
fn points(tail: &Tail) -> Pose {
    let mut p = flat_points(tail);
    // **A pass's back follows the floor it rides** ([`pass_to`]).
    if crest_of(&tail.now).is_some() {
        let floors = pass_floors(&tail.was);
        for (q, c) in p.iter_mut().zip(CRESTS).skip(1) {
            q.y = q.y.add(floor_behind(floors, c.x.neg()));
        }
        return p;
    }
    // **And over the ground that has risen**: the end of it raised by what it
    // has under it, and the two points between so that the curve is over what
    // its middle has ([`MIDDLE`]).
    let [middle, end] = tail.risen();
    if middle != Fx::ZERO || end != Fx::ZERO {
        let bow = middle.mul(fx(27, 15)).sub(end.mul(fx(8, 15)));
        let bow = bow.max(Fx::ZERO);
        p[1].y = p[1].y.add(bow.mul(fx(1, 2)));
        p[2].y = p[2].y.add(bow);
        p[3].y = p[3].y.add(end);
    }
    // On the final bend the lure hooks in and drives through the turf.
    // The same curve carries its shells, the harpoons and the striking
    // boxes. Leaving the run before contact aborts the drilling stroke.
    if tail.way.line == crate::heave::BOWL_LINE
        && let Some(into) = tail.beating()
    {
        let remaining = crate::heave::length(tail.way.line).sub(tail.way.far);
        let bend = smoothstep(
            fx(55, 1)
                .sub(remaining)
                .div(fx(15, 1))
                .clamp(Fx::ZERO, Fx::ONE),
        );
        let beat = (STRIKES - (lands_at() - into).abs()).max(0);
        let dig = bend.mul(smoothstep(Fx::ratio(beat, STRIKES)));
        let curl = Fx::ONE.sub(dig.mul(fx(1, 16)));
        p[3].x = p[3].x.mul(curl);
        p[3].z = p[3].z.mul(curl);
        p[3].y = p[3].y.sub(dig.mul(fx(14, 5)));
    }
    p
}

/// How far along it the ground under its middle is asked for. The weights of
/// a curve's four points there are in 27ths: one, six, twelve and eight.
const MIDDLE: Fx = fx(2, 3);
/// What the ground it lies over is kept in, parts of a metre.
const OVER: i32 = 16;

/// [`points`], as if the ground were still.
fn flat_points(tail: &Tail) -> Pose {
    let wind = tail.wind();
    if let Some(contact) = tail.repelled_at() {
        // Hold the actual point of impact through shared hitstop, then
        // withdraw from that side. The same curve drives mesh and contacts.
        let end = t::quarry_cocks() + SWINGS + RISES;
        let pause = (t::clash_freeze() as i32).min((end - contact) / 2);
        let elapsed = (tail.now.frame - contact - pause).max(0);
        let t = smoothstep(Fx::ratio(elapsed, end - contact - pause).min(Fx::ONE));
        let raised = looms(tail.now.far, 0);
        return swung(&mixed(&pose(&tail.was, wind), &raised, t), tail.now.aim);
    }
    let now = swung(&pose(&tail.now, wind), tail.now.aim);
    let Some(k) = blend(tail) else {
        return now;
    };
    let was = swung(&pose(&tail.was, wind), tail.was.aim);
    mixed(&was, &now, k)
}

/// The curve at `u` of its length.
fn along(p: &Pose, u: Fx) -> V3 {
    let v = Fx::ONE.sub(u);
    let three = Fx::from_int(3);
    let w = [
        v.mul(v).mul(v),
        three.mul(v).mul(v).mul(u),
        three.mul(v).mul(u).mul(u),
        u.mul(u).mul(u),
    ];
    let mut out = V3::ZERO;
    for (k, at) in w.iter().zip(p) {
        out = out.add(at.scale(*k));
    }
    out
}

/// Half its thickness at `u`: a cart's width at the root, a man's at the tip.
pub fn girth(u: Fx) -> Fx {
    t::quarry_thick().sub(t::quarry_tapers().mul(u).mul(u))
}

/// One piece of it: its middle, which way it runs, its back, and its sizes.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub at: V3,
    pub along: V3,
    pub up: V3,
    pub long: Fx,
    pub girth: Fx,
}

/// **The pieces it is this frame**, root first, in the world.
pub fn pieces(l: &Live) -> [Piece; PLATES] {
    let tail = Tail::of(l);
    let p = points(&tail);
    let root = l.pos();
    // **A pass's joints ride its humps** ([`hump`]).
    let crest = crest_of(&tail.now);
    let run = crest.map(|_| run_of(&tail));
    let sunk = crest.map_or(Fx::ZERO, |c| Fx::ONE.sub(c).mul(CREST_DEPTH));
    let floors = pass_floors(&tail.was);
    let joint = |u: Fx| {
        let at = along(&p, u);
        match run {
            // On its floor, low back and humps (the line of the flat pose is
            // not used), sunk as far as the clock sinks a pass surfacing or
            // diving.
            Some(run) => {
                let behind = along(&CRESTS, u).x.neg();
                let up = floor_behind(floors, behind)
                    .add(hump_centre(run, wide_flat_len(at), girth(u)))
                    .sub(sunk);
                V3::new(at.x, up, at.z)
            }
            None => at,
        }
    };
    let mut from = joint(Fx::ZERO);
    std::array::from_fn(|i| {
        let to = joint(Fx::ratio(i as i32 + 1, PLATES as i32));
        let way = to.sub(from);
        let long = wide_len(way);
        let ahead = way.scale(Fx::ONE.div(long.max(fx(1, 10))));
        let middle = from.add(to).scale(fx(1, 2));
        from = to;
        // Its back is the outside of the bend: up where it lies, and behind
        // where it stands.
        let aim = tail.now.aim;
        let side = V3::new(sin_turns(aim).neg(), Fx::ZERO, cos_turns(aim));
        let up = side.cross(ahead).normalized();
        let up = if up == V3::ZERO {
            V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO)
        } else {
            up
        };
        let u = Fx::ratio(2 * i as i32 + 1, 2 * PLATES as i32);
        // Turned about its own length, in a roll.
        let turn = twisted(&tail, u);
        let up = if turn == Fx::ZERO {
            up
        } else {
            up.scale(cos_turns(turn))
                .add(ahead.cross(up).scale(sin_turns(turn)))
                .normalized()
        };
        Piece {
            at: root.add(middle),
            along: ahead,
            up: if long > Fx::ZERO { up } else { V3::ZERO },
            long: long.mul(fx(1, 2)),
            girth: girth(u),
        }
    })
}

impl Piece {
    fn core_half(&self) -> V3 {
        let g = self.girth.mul(fx(43, 50));
        V3::new(self.long.mul(fx(27, 25)), g, g)
    }
}

/// Where the solid core cuts a horizontal surface, in the piece's space.
/// Join opposite supporting points of its oriented box. A horizontal axis
/// contributes no offset, so a level tail ploughs down the centre.
pub fn ground_contact(piece: &Piece, ground_y: Fx) -> Option<V3> {
    let half = piece.core_half();
    let rising = |axis: V3, size: Fx| match axis.y.cmp(&Fx::ZERO) {
        std::cmp::Ordering::Greater => axis.scale(size),
        std::cmp::Ordering::Less => axis.scale(size.neg()),
        std::cmp::Ordering::Equal => V3::ZERO,
    };
    let high = rising(piece.along, half.x)
        .add(rising(piece.along.cross(piece.up), half.y))
        .add(rising(piece.up, half.z));
    let dy = ground_y.sub(piece.at.y);
    if high.y == Fx::ZERO || dy.abs() > high.y {
        return None;
    }
    let mut hit = piece.at.add(high.scale(dy.div(high.y)));
    hit.y = ground_y;
    Some(hit)
}

/// How many boxes it is drawn as, always the same number.
pub const BOXES: usize = PLATES * 3 + 4;
const _: () = assert!(BOXES <= MAX_PARTS);

/// Half a plate's thickness and how far out its middle stands, of the girth.
const PLATE_THICK: Fx = fx(7, 25);
const PLATE_OUT: Fx = fx(49, 50);

/// **The plate down one flank of a piece**, `s` the side, one or less one. The
/// picture draws one on every piece; the boxes have room for the thick half.
pub fn flank(p: &Piece, s: Fx) -> PartBox {
    let side = p.along.cross(p.up);
    // Seven tenths of the way round from the back.
    let (c, k) = (fx(17, 50), fx(47, 50).mul(s));
    let out = p.up.scale(c).add(side.scale(k));
    PartBox {
        centre: p.at.add(out.scale(p.girth.mul(PLATE_OUT))),
        axes: [p.along, p.along.cross(out), out],
        half: V3::new(
            p.long.mul(fx(23, 25)),
            p.girth.mul(fx(11, 20)),
            p.girth.mul(PLATE_THICK),
        ),
        name: "shell",
    }
}

/// **It as boxes**, for the picture: a core and a back plate a piece, plates down
/// both flanks of the thick half, and four spines. A plate that is off is a
/// box of nothing, so the count never changes.
pub fn boxes(l: &Live, out: &mut [PartBox; MAX_PARTS]) -> usize {
    let tail = Tail::of(l);
    let pieces = pieces(l);
    let mut n = 0;
    let mut put = |centre: V3, axes: [V3; 3], half: V3, name: &'static str| {
        out[n] = PartBox {
            centre,
            axes,
            half,
            name,
        };
        n += 1;
    };
    for p in &pieces {
        let side = p.along.cross(p.up);
        put(p.at, [p.along, side, p.up], p.core_half(), "tail");
    }
    for (i, p) in pieces.iter().enumerate() {
        let side = p.along.cross(p.up);
        // It stands off as it is opened.
        let off = p
            .girth
            .mul(PLATE_OUT)
            .add(tail.open(i).mul(p.girth).mul(fx(1, 2)));
        let gone = tail.plate(i) == Plate::Off;
        let size = V3::new(
            p.long.mul(fx(23, 25)),
            p.girth.mul(fx(31, 50)),
            p.girth.mul(PLATE_THICK),
        );
        put(
            p.at.add(p.up.scale(off)),
            [p.along, side, p.up],
            if gone { V3::ZERO } else { size },
            "shell",
        );
    }
    for p in &pieces[..PLATES / 2] {
        for s in [Fx::ONE.neg(), Fx::ONE] {
            let b = flank(p, s);
            put(b.centre, b.axes, b.half, b.name);
        }
    }
    for i in [1, 4, 7, 10] {
        let p = &pieces[i];
        let gone = tail.plate(i) == Plate::Off;
        let half = V3::new(
            p.long.mul(fx(3, 10)),
            p.girth.mul(fx(3, 25)),
            p.girth.mul(fx(2, 5)),
        );
        put(
            p.at.add(p.up.scale(p.girth.mul(fx(29, 20)))),
            [p.along, p.along.cross(p.up), p.up],
            if gone { V3::ZERO } else { half },
            "ridge",
        );
    }
    n
}

/// **It as balls**, for a blow to be tested against: two a piece, and none of
/// what is under the ground.
pub fn balls(l: &Live, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    let mut n = 0;
    let tail = Tail::of(l);
    for (i, p) in pieces(l).iter().enumerate() {
        for s in [fx(-1, 2), fx(1, 2)] {
            let c = p.at.add(p.along.scale(p.long.mul(s)));
            if burrow::reaches_surface(c, p.girth, ground_of(l, &tail, i)) {
                out[n] = (c, p.girth);
                n += 1;
            }
        }
    }
    n
}

/// The floor under piece `i` of it: its root's, or under a pass's back the
/// floor that back rides over.
fn ground_of(l: &Live, tail: &Tail, i: usize) -> Fx {
    if crest_of(&tail.now).is_none() {
        return l.pos().y;
    }
    let u = Fx::ratio(2 * i as i32 + 1, 2 * PLATES as i32);
    let floors = pass_floors(&tail.was);
    l.pos()
        .y
        .add(floor_behind(floors, along(&CRESTS, u).x.neg()))
}

/// A ball round its root that holds it in any pose.
pub fn bound() -> Fx {
    fx(48, 1)
}

/// The piece nearest a point: whose plate a blow that met it there is on.
pub fn piece_at(l: &Live, point: V3) -> usize {
    let mut best = (0, Fx::MAX);
    for (i, p) in pieces(l).iter().enumerate() {
        let d = wide_len(p.at.sub(point)).sub(p.girth);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// **The nearest plate that is down and not off**, from somewhere: what a crew
/// works on. `None` while it is up.
pub fn workable(l: &Live, from: V3) -> Option<usize> {
    let tail = Tail::of(l);
    if !tail.down() {
        return None;
    }
    let lies = lies_at(l);
    pieces(l)
        .iter()
        .enumerate()
        .filter(|(i, p)| tail.plate(*i) != Plate::Off && p.at.y.sub(p.girth).sub(lies) < fx(4, 1))
        .min_by_key(|(_, p)| wide_len(p.at.sub(from)).raw())
        .map(|(i, _)| i)
}

/// **It as it would lie over ground lifted this far**: for whoever has to judge
/// where a blow of its will come down on a ridge.
pub fn laid_over(l: &Live, lift: Fx) -> Live {
    let mut tail = Tail::of(l);
    let kept = ((lift.max(Fx::ZERO).raw() * OVER) >> 16).min(i8::MAX as i32);
    tail.over = [kept as i8; 2];
    let mut l = *l;
    tail.keep(&mut l);
    l
}

/// **The height of the ground its end is over**: the root's, and what that has
/// been lifted.
pub fn lies_at(l: &Live) -> Fx {
    l.pos().y.add(Tail::of(l).risen()[1])
}

/// **It as its wind-up says it will be `frames` from now**, going on with what
/// it is doing: what somebody who has read it expects.
pub fn foreseen(l: &Live, frames: i32) -> Live {
    let mut tail = Tail::of(l);
    tail.now.frame += frames;
    let mut l = *l;
    tail.keep(&mut l);
    l
}

/// **The outer face of plate `n`** and which way it faces: where a blade
/// goes into it. With the plate off, the hide under it.
pub fn plate_face(l: &Live, n: usize) -> (V3, V3) {
    let tail = Tail::of(l);
    let p = pieces(l)[n.min(PLATES - 1)];
    let out = if tail.plate(n.min(PLATES - 1)) == Plate::Off {
        p.girth.mul(fx(43, 50))
    } else {
        p.girth
            .mul(PLATE_OUT)
            .add(tail.open(n.min(PLATES - 1)).mul(p.girth).mul(fx(1, 2)))
            .add(p.girth.mul(PLATE_THICK))
    };
    (p.at.add(p.up.scale(out)), p.up)
}

/// **The socket under plate `n`**, once it is off: where an iron holds.
pub fn socket(l: &Live, n: usize) -> Option<V3> {
    if Tail::of(l).plate(n) != Plate::Off {
        return None;
    }
    let p = pieces(l)[n];
    Some(p.at.add(p.up.scale(p.girth.mul(fx(3, 5)))))
}

// ---------------------------------------------------------------------------
// The run
// ---------------------------------------------------------------------------

/// Its wind when fresh.
const FULL: u16 = u16::MAX;
/// Frames in which it goes from how it stood to how it runs, from running to
/// standing again, and under at the end.
const RUNS_IN: i32 = 90;
const PULLS_UP: i32 = 60;
const SINKS: i32 = 100;
/// Frames a slam on the run takes to come back up from.
const BEAT_UP: i32 = 40;
/// A run's clock goes back by this once it gets this far.
const WRAPS_AT: i32 = 30_000;
const WRAPS_BY: i32 = 24_000;
/// How far ahead on the lane its root steers for, metres.
const AHEAD: Fx = fx(30, 1);

/// **What the irons' lines are doing to it this frame.**
#[derive(Clone, Copy, Debug, Default)]
pub struct Lines {
    /// Irons fast in its sockets.
    pub fast: u8,
    /// How many of them are taut, and so pulling on it.
    pub taut: u8,
    /// Where the cart is.
    pub cart: V3,
}

impl Lines {
    /// Those of the lines that are in the record in `slot` of the pool.
    pub fn of(pull: &CartPull, slot: usize) -> Lines {
        let mut out = Lines {
            cart: pull.pos,
            ..Lines::default()
        };
        for i in &pull.irons {
            if !i.whole || i.far != FarEnd::Bred || i.slot as usize != slot {
                continue;
            }
            out.fast += 1;
            out.taut += i.taut as u8;
        }
        out
    }
}

/// **The lane it runs**: the point `dist` metres along it, on the flat, and
/// which way it heads there, turns, gone round one way or the other. On the
/// test plain a long ring, two straights and two half circles, laid where
/// nothing of the plain's rocks stands in a dragged cart's way; a set line
/// takes its place when there is country to set one in.
pub fn lane(dist: Fx, clockwise: bool) -> (V3, Fx) {
    let (r, turn) = (t::quarry_ring(), t::quarry_ring().mul(TAU));
    let half = turn.mul(fx(1, 2));
    let straight = LANE_EAST.sub(LANE_WEST);
    let round = turn.add(straight.add(straight));
    let way = if clockwise { Fx::ONE.neg() } else { Fx::ONE };
    let mut d = Fx::from_raw(dist.mul(way).raw().rem_euclid(round.raw()));
    // Which of the four it is on, and how far into that one.
    let part = |d: &mut Fx, long: Fx| {
        let on = d.raw() < long.raw();
        if !on {
            *d = d.sub(long);
        }
        on
    };
    let about = |x: Fx, angle: Fx| {
        let out = V3::new(cos_turns(angle), Fx::ZERO, sin_turns(angle)).scale(r);
        (V3::new(x, Fx::ZERO, Fx::ZERO).add(out), angle.add(fx(1, 4)))
    };
    let (at, heading) = if part(&mut d, straight) {
        (V3::new(LANE_WEST.add(d), Fx::ZERO, r.neg()), Fx::ZERO)
    } else if part(&mut d, half) {
        about(LANE_EAST, d.div(turn).sub(fx(1, 4)))
    } else if part(&mut d, straight) {
        (V3::new(LANE_EAST.sub(d), Fx::ZERO, r), fx(1, 2))
    } else {
        about(LANE_WEST, d.div(turn).add(fx(1, 4)))
    };
    let back = if clockwise { fx(1, 2) } else { Fx::ZERO };
    (at, heading.add(back))
}

/// Where the two half circles of the plain's lane are centred, east and west.
const LANE_EAST: Fx = fx(28, 1);
const LANE_WEST: Fx = fx(-30, 1);

/// How far along the lane the nearest of it to `p` is.
pub fn lane_at(p: V3, clockwise: bool) -> Fx {
    let turn = t::quarry_ring().mul(TAU);
    let half = turn.mul(fx(1, 2));
    let straight = LANE_EAST.sub(LANE_WEST);
    let d = if p.x.raw() > LANE_EAST.raw() {
        let angle = atan2_turns(p.z, p.x.sub(LANE_EAST));
        straight.add(angle.add(fx(1, 4)).mul(turn))
    } else if p.x.raw() < LANE_WEST.raw() {
        // From the far straight round to the near one, a quarter turn to
        // three quarters.
        let angle = atan2_turns(p.z, p.x.sub(LANE_WEST));
        let angle = Fx::from_raw((angle.raw() - fx(1, 4).raw()).rem_euclid(Fx::ONE.raw()));
        straight.add(half).add(straight).add(angle.mul(turn))
    } else if p.z.raw() < 0 {
        p.x.sub(LANE_WEST)
    } else {
        straight.add(half).add(LANE_EAST.sub(p.x))
    };
    if clockwise { d.neg() } else { d }
}

/// `v` brought toward `want` by no more than `most`, both in turns.
fn turned(v: Fx, want: Fx, most: Fx) -> Fx {
    let off = crate::math::wrap_turns(want.sub(v));
    v.add(off.max(most.neg()).min(most))
}

/// Where in a slam on the run frame `f` of a run is, if it is in one.
fn beat_at(f: i32) -> Option<(i32, Fx)> {
    let every = t::quarry_beats().max(1);
    let since = f - RUNS_IN;
    let into = since % every;
    let long = t::quarry_rear() + STRIKES + BEAT_UP;
    let side = if since / every % 2 == 0 {
        Fx::ONE
    } else {
        Fx::ONE.neg()
    };
    (since >= every && into < long).then_some((into, side))
}

impl Tail {
    /// Off it goes: straight away from the cart, to begin with.
    fn tear_loose(&mut self, root: V3, cart: V3) {
        let away = root.sub(cart);
        let heading = atan2_turns(away.z, away.x);
        self.turn_to(Doing::Run);
        self.heading = turn16(heading);
        // Round the lane whichever way it is already going.
        let (_, along) = lane(lane_at(root, false), false);
        self.clockwise = cos_turns(along.sub(heading)).raw() < 0;
        self.rests = 0;
    }

    /// Its speed on the run, m/s: by its wind, and worked up to.
    fn speed(&self) -> Fx {
        let fresh = t::quarry_runs();
        let spent = t::quarry_runs_spent();
        let up = t::quarry_runs_up().max(1);
        // How far into the run it was, if it is pulling up or going under.
        let f = if self.now.doing == Doing::Run {
            self.now.frame
        } else {
            self.was.frame
        };
        let worked = smoothstep(Fx::ratio(f.clamp(0, up), up));
        crate::math::lerp(spent, fresh, self.wind()).mul(worked)
    }

    /// A frame of its root along the lane, at `share` of its speed.
    /// On a line of breaking ground it is that it runs along, to its end.
    fn run(&mut self, l: &mut Live, share: Fx, origin: V3, floor: &impl Fn(V3) -> Fx) {
        if self.way.line != 0 {
            // It can have chased a hunter off the escape line underground.
            // Swim back to the line under its own power before following it.
            if self.way.line == heave::BOWL_LINE {
                let target = heave::along(self.way.line, self.way.far).0.sub(origin);
                let root = l.pos();
                // Distance squared rounds to zero inside a few mm. Do not
                // spend every stroke correcting the packed line's rounding.
                if wide_flat_dist(root, target) > fx(1, 100) {
                    let step = self.speed().mul(share).mul(crate::DT);
                    let to = burrow::approach(root, target, step, Fx::ZERO);
                    self.heading = turn16(atan2_turns(target.z.sub(root.z), target.x.sub(root.x)));
                    (l.x, l.y, l.z) = (to.x.raw(), floor(to).raw(), to.z.raw());
                    return;
                }
            }
            self.way = self.way.on(self.speed().mul(share));
            let along = heave::along(self.way.line, self.way.far).1;
            self.heading = turn16(atan2_turns(along.z, along.x));
            put(l, self.way, origin, floor);
            return;
        }
        let step = self.speed().mul(share).mul(crate::DT);
        let root = l.pos();
        let (next, _) = lane(lane_at(root, self.clockwise).add(AHEAD), self.clockwise);
        let want = atan2_turns(next.z.sub(root.z), next.x.sub(root.x));
        let most = step.div(TAU.mul(t::quarry_bend()));
        let heading = turned(Fx::from_raw(self.heading as i32), want, most);
        self.heading = turn16(heading);
        let to = root.add(V3::from_turns(heading).scale(step));
        (l.x, l.z) = (to.x.raw(), to.z.raw());
        l.y = floor(to).raw();
    }

    /// Its end comes round after the cart, no faster than its weight allows.
    fn trail(&mut self, root: V3, cart: V3) {
        let to = cart.sub(root);
        let want = atan2_turns(to.z, to.x);
        let most = t::quarry_trails().mul(crate::DT);
        self.now.aim = turned(self.now.aim, want, most);
    }

    /// **A frame of its wind.** Every taut line takes of it, and the
    /// running itself while a line is on it; slack lines give a little back.
    /// Nothing gives it back once it is gone.
    fn tire(&mut self, lines: Lines) {
        if self.wind == 0 {
            return;
        }
        let units = |a_second: Fx| {
            ((a_second.raw() as i64 * FULL as i64 / crate::TICK_HZ as i64) >> 16) as i32
        };
        let takes = if lines.taut == 0 {
            -units(t::quarry_recovers())
        } else {
            let pace = self.speed().div(t::quarry_runs().max(Fx::ONE));
            units(
                t::quarry_tires_line()
                    .mul(Fx::from_int(lines.taut as i32))
                    .add(t::quarry_tires_run().mul(pace)),
            )
        };
        self.wind = (self.wind as i32 - takes).clamp(0, FULL as i32) as u16;
        if self.wind == 0 {
            self.rests = t::quarry_runs_on().clamp(0, u16::MAX as i32) as u16;
        }
    }
}

/// **How it runs**: the last of it behind the root toward the cart, arched
/// high, its end a man's height and more over the ground, whipping from side
/// to side. `f` is the run's clock, `wind` what is left of it, which the whip
/// goes with.
fn runs(f: i32, wind: Fx) -> Pose {
    let every = t::quarry_whip_every().max(1);
    let wide = t::quarry_whips().mul(fx(2, 5).add(fx(3, 5).mul(wind)));
    // It comes to its whip as it gets going.
    let wide = wide.mul(smoothstep(Fx::ratio(f.clamp(0, 2 * RUNS_IN), 2 * RUNS_IN)));
    // A wave down it: each point a little behind the one before.
    let z = |behind: i32, share: Fx| {
        let at = (f - behind * every / 8).rem_euclid(every);
        sin_turns(Fx::ratio(at, every)).mul(wide).mul(share)
    };
    [
        ROOT,
        V3::new(fx(12, 1), fx(14, 1), z(0, Fx::ONE)),
        V3::new(fx(27, 1), fx(10, 1), z(1, fx(8, 9))),
        V3::new(fx(38, 1), fx(3, 1), z(2, fx(4, 9))),
    ]
}

/// The run with its end lifted and brought down to one side of the cart.
fn beats(run: &Pose, into: i32, side: Fx) -> Pose {
    let rear = t::quarry_rear();
    let mut high = *run;
    high[2] = V3::new(fx(26, 1), fx(13, 1), side.mul(fx(4, 1)));
    high[3] = V3::new(fx(30, 1), fx(22, 1), side.mul(fx(7, 1)));
    let mut down = *run;
    down[2] = V3::new(fx(27, 1), fx(4, 1), side.mul(fx(7, 1)));
    down[3] = V3::new(fx(36, 1), fx(7, 10), side.mul(fx(11, 1)));
    let to =
        |from: i32, over: i32| smoothstep(Fx::ratio((into - from).clamp(0, over), over.max(1)));
    if into < rear {
        mixed(run, &high, to(0, rear * 2 / 3))
    } else if into < rear + STRIKES {
        let k = Fx::ratio(into - rear, STRIKES);
        mixed(&high, &down, k.mul(k))
    } else {
        mixed(&down, run, to(rear + STRIKES, BEAT_UP))
    }
}

// ---------------------------------------------------------------------------
// What it does
// ---------------------------------------------------------------------------

/// **How much more of a thing it is for a crew of `seats`**: one for one
/// hunter, and `more` again for each after.
fn crewed(seats: u8, more: Fx) -> Fx {
    Fx::ONE.add(more.mul(Fx::from_int(seats.max(1) as i32 - 1)))
}

/// **How much more of it there is to cut** for a crew of `seats`: the second
/// hunter adds a share of his own, so that two can be kept light, and every
/// one after him adds [`t::quarry_more`].
fn bulk(seats: u8) -> Fx {
    let seats = seats.max(1) as i32;
    Fx::ONE
        .add(t::quarry_second().mul(Fx::from_int((seats - 1).min(1))))
        .add(t::quarry_more().mul(Fx::from_int((seats - 2).max(0))))
}

/// Its whole health for a crew of `seats`.
pub fn health_for(seats: usize) -> i32 {
    let share = bulk(seats.min(16) as u8);
    Fx::from_int(t::quarry_health())
        .mul(share)
        .to_int()
        .clamp(1, i16::MAX as i32)
}

/// A fresh one, under the ground at `root`, woken by `seats` hunters.
pub fn born(root: V3, seed: u32, seats: usize) -> Live {
    let seats = seats.clamp(1, 16);
    let mut l = Live {
        x: root.x.raw(),
        y: root.y.raw(),
        z: root.z.raw(),
        kind: QUARRY as u8,
        health: health_for(seats) as i16,
        ..Live::EMPTY
    };
    let under = Stage {
        doing: Doing::Under,
        frame: 0,
        aim: Fx::ZERO,
        far: fx(20, 1),
    };
    Tail {
        ambush: 0,
        now: under,
        was: under,
        plate: [255; PLATES],
        open: [0; PLATES],
        hold: 0,
        again: 0,
        rests: 0,
        wind: FULL,
        heading: 0,
        clockwise: false,
        pain: 0,
        roused: false,
        seats: seats as u8,
        twice: false,
        after: 0,
        times: 0,
        way: Way::NONE,
        over: [0; 2],
        rng: seed.wrapping_mul(2_654_435_769) | 1,
    }
    .keep(&mut l);
    l
}

/// A hunter who reads the false quarry can shoot it from outside the
/// eruption. The same plate, damage and cooldowns carry into the fight.
pub(crate) fn baited(root: V3, seed: u32, seats: usize, standoff: u8) -> Live {
    let mut l = born(root, seed, seats);
    let mut tail = Tail::of(&l);
    tail.ambush = standoff;
    tail.keep(&mut l);
    l
}

/// **A fresh one on a pass** (`crate::underfall::clock`): buried at `root`,
/// going `heading` turns. The heading lives in the record's run heading, which
/// nothing reads while it is under. It is the same animal; it is only not let
/// to choose yet (`pass_to` holds its under-ground clock at nought).
pub fn passing(root: V3, heading: Fx, seed: u32, seats: usize) -> Live {
    let mut l = born(root, seed, seats);
    let mut tail = Tail::of(&l);
    tail.heading = turn16(heading);
    tail.keep(&mut l);
    l
}

/// Which way a pass is going, turns.
pub fn pass_heading(l: &Live) -> Fx {
    Fx::from_raw(Tail::of(l).heading as i32)
}

/// **A frame of a pass**: its root put at `root`, and its choosing held off
/// (the under-ground clock at nought), wherever the frame's own step had
/// carried it. Its body lies along the way it goes (`heading`, turns), and
/// `crest`, nought to one, is how much of its back rides out of the floor
/// ([`Tail::cresting`]) and `run` how far the head has run (its humps); all are put in the stage's own aim and length,
/// which the step under the ground has just written toward whoever it swims
/// after, and which nothing else reads on a pass.
pub fn pass_to(l: &mut Live, root: V3, heading: Fx, crest: Fx, run: Fx, floor: impl Fn(V3) -> Fx) {
    (l.x, l.y, l.z) = (root.x.raw(), root.y.raw(), root.z.raw());
    let mut tail = Tail::of(l);
    tail.now.frame = 0;
    // How far the head has run, in sixteenths of a metre ([`hump`]).
    tail.was.aim = Fx::from_raw((run.raw() >> 12).clamp(0, 30_000));
    tail.now.aim = heading;
    tail.now.far = Fx::ONE.add(crest.clamp(Fx::ZERO, Fx::ONE)).neg();
    // **The floor under its middle and its end**, so that the back lies on
    // the ground it goes over and not a level through its head.
    let away = swung(&CRESTS, heading);
    let most = Fx::from_int(60);
    let [mid, end] = [Fx::ratio(1, 2), Fx::ONE].map(|u| {
        let at = root.add(along(&away, u));
        floor(V3::new(at.x, root.y, at.z))
            .sub(root.y)
            .clamp(most.neg(), most)
    });
    tail.was.frame = 32_768 + (mid.raw() >> 8);
    tail.was.far = PASS_BIAS.add(end);
    tail.keep(l);
}

/// **A pass's run is over**: what it kept in the stage it does not use is let
/// go, and it is no longer cresting, so that what it does next is the
/// hunt's.
pub fn pass_over(l: &mut Live) {
    let mut tail = Tail::of(l);
    if crest_of(&tail.now).is_some() {
        tail.now.far = fx(20, 1);
    }
    tail.was = tail.now;
    tail.keep(l);
}

/// **What a pass's back deals to whoever it runs over**, and throws them
/// with: the quarry's own rolled-on blow (`quarry_roll`), from every plate that
/// is out of the floor, at the shove a run of its weight has -- its run speed
/// and its girth against a fighter's height, as a Rush's is
/// (`breed::world::shove_of`). `None` while the back is under.
pub(crate) fn pass_blow(l: &Live, slot: usize) -> Option<super::world::Blow> {
    let tail = Tail::of(l);
    tail.cresting().filter(|c| *c > Fx::ZERO)?;
    let mut hit = Hit::EMPTY;
    let floors = pass_floors(&tail.was);
    let me = l.pos();
    for (i, p) in pieces(l).iter().enumerate() {
        let u = Fx::ratio(2 * i as i32 + 1, 2 * PLATES as i32);
        let ground = me.y.add(floor_behind(floors, along(&CRESTS, u).x.neg()));
        if burrow::reaches_surface(p.at, p.girth, ground) && hit.count < hit.spheres.len() {
            hit.spheres[hit.count] = Sphere {
                at: p.at,
                radius: p.girth,
                height: Fx::ZERO,
            };
            hit.count += 1;
        }
    }
    (hit.count > 0).then(|| super::world::Blow {
        slot,
        kind: l.kind,
        index: 0,
        damage: tail.roll_deals(),
        shove: pass_shove(),
        run: V3::from_turns(tail.now.aim),
        hit,
    })
}

/// **How hard a pass throws**, metres a second: its run speed, times how many
/// fighters thick it is.
pub fn pass_shove() -> Fx {
    t::quarry_runs().mul(
        t::quarry_thick()
            .mul(fx(2, 1))
            .div(t::body_height().max(Fx::ONE)),
    )
}

/// **A fighter at its root, the pit's clock only** (`crate::underfall::clock`):
/// a blow down does not reach the ground by its root (its plates there are
/// not blows), so a fighter standing on it would be safe for ever. If it is
/// looming with `him` within `within` of its root it dives instead, to come up
/// under him with the burst's own warning. `true` if it did.
pub(crate) fn dive_under(l: &mut Live, him: V3, within: Fx) -> bool {
    let mut tail = Tail::of(l);
    let far = wide_flat_dist(l.pos(), him);
    if tail.now.doing != Doing::Loom || far > within {
        return false;
    }
    tail.turn_to(Doing::Dive);
    tail.now.far = far;
    tail.keep(l);
    l.struck = 0;
    true
}

// Solo standoffs are 1..=40. A convoy also meets an undiscovered
// quarry, but must never restart as a solo ambush.
const CONVOY: u8 = u8::MAX;

pub(crate) fn convoy_lure(l: &mut Live, enabled: bool) {
    l.brain.seen[0].flags = if enabled { CONVOY } else { 0 };
}

/// A replay and a retry need to recognise this hunt even after a kill.
pub(crate) fn ambush(l: &Live) -> Option<u8> {
    let distance = l.brain.seen[0].flags;
    (is(l) && distance != 0 && distance != CONVOY).then_some(distance)
}

/// The radius of the earth that will break. The tail waits for its prey
/// to be standing on that very ground. No invisible extra detection range.
fn eruption() -> Fx {
    t::quarry_thick().mul(fx(3, 2))
}

/// How far past where it can lay itself somebody is still worth staying for,
/// metres.
const PAST: Fx = fx(8, 1);

/// The nearest it lays itself down from its root, and the furthest, metres.
const NEAREST: Fx = fx(13, 1);

fn aimed(root: V3, him: V3) -> (Fx, Fx) {
    let d = him.sub(root);
    let far = wide_flat_dist(root, him);
    (
        atan2_turns(d.z, d.x),
        far.max(NEAREST).min(t::quarry_reach()),
    )
}

/// **Where a tail on a line is**: which one, one more than its index and
/// nought for none, and how far along it. A word of the record: five bits and
/// twenty-seven, 1/1024 m.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Way {
    line: u8,
    far: Fx,
}

impl Way {
    const NONE: Way = Way {
        line: 0,
        far: Fx::ZERO,
    };

    fn of(word: u32) -> Way {
        Way {
            line: (word >> 27) as u8,
            far: Fx::from_raw(((word & 0x7FF_FFFF) << 6) as i32),
        }
    }

    fn word(self) -> u32 {
        (self.line as u32) << 27 | (self.far.raw().max(0) as u32 >> 6) & 0x7FF_FFFF
    }

    /// A frame further on at `pace` metres a second, or at the end.
    fn on(self, pace: Fx) -> Way {
        let far = self.far.add(pace.mul(crate::DT));
        Way {
            far: far.min(heave::length(self.line)),
            ..self
        }
    }

    /// Is it on a line, and at the end of it?
    fn done(self) -> bool {
        self.line != 0 && self.far.add(fx(1, 100)) >= heave::length(self.line)
    }

    /// Is there too little of its line left to pull up in from `pace` metres a
    /// second? Never, on no line.
    fn runs_out(self, pace: Fx) -> bool {
        let stops = pace
            .mul(Fx::from_int(t::quarry_stops()))
            .mul(crate::DT)
            .mul(fx(1, 2));
        self.line != 0 && heave::length(self.line).sub(self.far) <= stops
    }
}

/// The most it goes at on a line with people over it, whatever the knob says:
/// the pace the ground was made to lift them at.
const UNDER_PEOPLE: Fx = fx(11, 1);

/// Its root where `way` says.
fn put(l: &mut Live, way: Way, origin: V3, floor: &impl Fn(V3) -> Fx) {
    let to = heave::along(way.line, way.far).0.sub(origin);
    (l.x, l.z) = (to.x.raw(), to.z.raw());
    let was = l.pos().y;
    let ground = floor(V3::new(to.x, was, to.z));
    l.y = if way.line == heave::BOWL_LINE {
        ground.max(was.sub(t::quarry_swims().mul(crate::DT)))
    } else {
        ground
    }
    .raw();
}

/// **Is it through the ground**, this frame or since it last was under? What
/// opens the hole it stands in (`crate::heave::Heave::open`).
pub fn breaks_out(l: &Live) -> bool {
    let tail = Tail::of(l);
    match tail.doing() {
        Doing::Under => false,
        Doing::Burst => tail.frame() >= t::quarry_warns(),
        _ => l.alive(),
    }
}

/// **Which line it goes along and how far its root has come**, metres, if it
/// goes along one: what the ground breaks by ([`crate::heave`]).
pub fn on_the_line(l: &Live) -> Option<(u8, Fx)> {
    let way = Way::of(l.brain.rng[1]);
    (is(l) && way.line != 0).then_some((way.line, way.far))
}

/// **A fresh one under a line** ([`crate::heave::Heave::line`]), `far` metres
/// along it, at the height `floor` gives.
pub fn born_on(
    line: u8,
    far: Fx,
    seed: u32,
    seats: usize,
    origin: V3,
    floor: impl Fn(V3) -> Fx,
) -> Live {
    let mut l = born(V3::ZERO, seed, seats);
    let mut tail = Tail::of(&l);
    tail.way = Way {
        line,
        far: far.max(Fx::ZERO).min(heave::length(line)),
    };
    tail.keep(&mut l);
    let way = Way::of(l.brain.rng[1]);
    put(&mut l, way, origin, &floor);
    l
}

/// **A frame of it**: go on with what it is doing, or choose. `fighters` are
/// where the living ones stand; `floor` is the ground's height. What it has
/// out, and what that does.
///
/// `floor` is the ground as it lay, which its root stands on; `rise` is how
/// far it has been lifted since (`crate::heave`), which the rest of it lies
/// over. `lines` is what the irons are doing to it, and `origin` where this place is
/// on the map, which its line is laid on.
pub fn step(
    l: &mut Live,
    fighters: &[(u8, V3)],
    lines: Lines,
    origin: V3,
    floor: impl Fn(V3) -> Fx,
    rise: impl Fn(V3) -> Fx,
) -> Option<(Hit, i32)> {
    let mut tail = Tail::of(l);
    l.age = l.age.wrapping_add(1);
    let root = l.pos();
    // Who it is after, or with them gone, whoever is nearest.
    let him = fighters
        .iter()
        .find(|f| f.0 == tail.after)
        .or_else(|| {
            fighters
                .iter()
                .min_by_key(|f| wide_flat_dist(root, f.1).raw())
        })
        .copied();
    if let Some((seat, _)) = him
        && seat != tail.after
    {
        (tail.after, tail.times) = (seat, 0);
    }
    let him = him.map(|f| f.1);
    tail.now.frame += 1;
    tail.again = tail.again.saturating_sub(1);
    tail.rests = tail.rests.saturating_sub(1);
    // An opened plate closes, unless something keeps at it.
    let shuts = (255 / t::quarry_shuts().max(1)).max(1) as u8;
    for o in tail.open.iter_mut() {
        *o = o.saturating_sub(shuts);
    }
    // **An iron in it, and nothing holding it: it tears loose and runs**, with
    // line left to run along. At the end of it it stands and fights.
    if lines.fast > 0
        && tail.wind > 0
        && !tail.way.runs_out(t::quarry_runs())
        && matches!(
            tail.now.doing,
            Doing::Loom
                | Doing::Slam
                | Doing::Sweep
                | Doing::Dive
                | Doing::RollBack
                | Doing::RollOn
        )
    {
        tail.tear_loose(root, lines.cart);
    }
    let f = tail.now.frame;
    match tail.now.doing {
        Doing::Run => {
            let ends = tail.way.runs_out(tail.speed());
            if ends && tail.wind == 0 {
                // Spent, and nowhere left to run on to.
                tail.turn_to(Doing::Sinks);
            } else if lines.fast == 0 || ends {
                // Both lines gone, or its own at an end: it pulls up, turns
                // and fights again.
                tail.turn_to(Doing::Loom);
                tail.rests = t::quarry_stops().clamp(0, u16::MAX as i32) as u16;
            } else if tail.wind == 0 && tail.rests == 0 && tail.beat().is_none() {
                tail.turn_to(Doing::Sinks);
            } else {
                tail.tire(lines);
                // Round at a whole number of whips and beats, long after any
                // real run is over.
                if tail.now.frame >= WRAPS_AT {
                    tail.now.frame -= WRAPS_BY;
                }
                tail.trail(root, lines.cart);
                tail.run(l, Fx::ONE, origin, &floor);
                if tail.beat().is_some_and(|b| b.0 == 0) {
                    l.struck = 0;
                }
            }
        }
        Doing::Sinks => {
            if f >= SINKS {
                tail.turn_to(Doing::Under);
            } else {
                tail.run(l, Fx::ONE.sub(Fx::ratio(f, SINKS)), origin, &floor);
            }
        }
        // **Spent, with a line still in it, it lies low**: it does not come
        // up, nor drag anybody anywhere, until the lines are cut.
        // If the last cable parts in mid-descent, the animal still has
        // to reach the lower floor before it can swim towards anyone.
        Doing::Under
            if tail.wind == 0
                && (lines.fast > 0
                    || (tail.way.line == heave::BOWL_LINE && root.y > floor(root))) =>
        {
            tail.now.frame = 0;
            // It can cease swimming forward over the rent while the floor
            // is still below it. Finish the descent, keeping both sockets.
            if tail.way.line == heave::BOWL_LINE {
                put(l, tail.way, origin, &floor);
            }
        }
        Doing::Under => {
            // On a line it goes where that goes, so it is whoever it comes to.
            let nearest = || {
                fighters
                    .iter()
                    .min_by_key(|f| wide_flat_dist(root, f.1).raw())
            };
            // The bowl is an escape route. Before the chase it hunts freely.
            let on_a_line = tail.way.line != 0 && tail.way.line != heave::BOWL_LINE;
            let him = match nearest().filter(|_| on_a_line) {
                Some(&(seat, at)) => {
                    tail.after = seat;
                    Some(at)
                }
                None => him,
            };
            if let Some(him) = him {
                let (aim, _) = aimed(root, him);
                let far = wide_flat_dist(root, him);
                (tail.now.aim, tail.now.far) = (aim, far);
                // On a line, under him and past, so that he stands on the ground
                // it has broken: up once he is far enough behind.
                let ends = tail.way.far >= heave::length(tail.way.line.max(1));
                let past = on_a_line && {
                    let way = heave::along(tail.way.line, tail.way.far).1;
                    let to = him.sub(root);
                    to.x.mul(way.x).add(to.z.mul(way.z)) < Fx::ZERO && far >= t::quarry_passes()
                };
                let short = on_a_line && !past && !ends;
                // To a good way off him, and up.
                if (far > t::quarry_comes_up() || short) && on_a_line {
                    // On its line, as far as that goes, and never back.
                    tail.way = tail.way.on(t::quarry_swims().min(UNDER_PEOPLE));
                    put(l, tail.way, origin, &floor);
                } else if far > t::quarry_comes_up() {
                    let step = t::quarry_swims().mul(crate::DT);
                    // Preserve the normal swim heading. With a very short
                    // surfacing range a single stroke can carry the root
                    // through the target and make it turn back forever.
                    let to = if far <= step {
                        burrow::approach(root, him, step, t::quarry_comes_up())
                    } else {
                        root.add(V3::new(cos_turns(aim), Fx::ZERO, sin_turns(aim)).scale(step))
                    };
                    (l.x, l.z) = (to.x.raw(), to.z.raw());
                    l.y = floor(to).raw();
                } else if f > t::quarry_stays_under() {
                    tail.turn_to(if tail.lures() {
                        Doing::Lure
                    } else {
                        Doing::Burst
                    });
                }
            }
        }
        Doing::Lure => {
            // The first hunter to close can be anyone, even when the
            // animal originally approached somebody else. No tracking
            // once it commits. Retreating out of reach makes it try again.
            if let Some(&(seat, at)) = fighters
                .iter()
                .min_by_key(|(_, at)| wide_flat_dist(root, *at))
            {
                let gap = wide_flat_dist(root, at);
                if gap <= eruption() && at.y.sub(root.y).abs() <= t::body_height() {
                    tail.after = seat;
                    tail.turn_to(Doing::Burst);
                    (tail.now.aim, tail.now.far) = aimed(root, at);
                    l.struck = 0;
                } else if gap > t::quarry_reach().add(PAST) {
                    tail.after = seat;
                    tail.turn_to(Doing::Under);
                } else if f >= 4 * COILS {
                    // Stay alive indefinitely without saturating the stage clock.
                    tail.now.frame -= 2 * COILS;
                }
            }
        }
        Doing::Burst if f >= t::quarry_warns() + BREAKS => {
            tail.turn_to(Doing::Loom);
            tail.choose(root, fighters);
        }
        Doing::Dive if f >= DIVES => tail.turn_to(Doing::Under),
        Doing::Loom => {
            let stops = t::quarry_stops();
            if tail.was.doing == Doing::Run && f < stops {
                tail.run(l, Fx::ONE.sub(Fx::ratio(f, stops)), origin, &floor);
            }
            if let Some(him) = him {
                let (aim, far) = aimed(root, him);
                // Turning to him, no faster than its weight allows.
                let off = crate::math::wrap_turns(aim.sub(tail.now.aim));
                let most = t::quarry_turns().mul(crate::DT);
                tail.now.aim = tail.now.aim.add(off.max(most.neg()).min(most));
                let nearer = far.sub(tail.now.far).max(FOLLOWS.neg()).min(FOLLOWS);
                tail.now.far = tail.now.far.add(nearer);
                let gone = wide_flat_dist(root, him) > t::quarry_reach().add(PAST);
                // At its line's end there is nowhere to go on to.
                let stays = gone && tail.way.done();
                let looms = Fx::from_int(t::quarry_looms())
                    .div(crewed(tail.seats, t::quarry_hastes()))
                    .to_int();
                if f > looms && tail.rests == 0 && !stays {
                    // Near its root a blow down does not reach him.
                    let sweeps = far <= NEAREST || tail.roll(100) < 45;
                    let last = tail.was.doing;
                    let next = match (gone, sweeps) {
                        (true, _) => Doing::Dive,
                        (_, true) => Doing::Sweep,
                        _ => Doing::Slam,
                    };
                    // Not a third time the same.
                    let next = match (next == last && tail.twice, next) {
                        (true, Doing::Slam) => Doing::Sweep,
                        (true, Doing::Sweep) => Doing::Slam,
                        _ => next,
                    };
                    tail.twice = next == last;
                    tail.turn_to(next);
                    // After the turn, so the pose it leaves is the one seen.
                    tail.now.far = far;
                    l.struck = 0;
                }
            }
        }
        Doing::Slam => {
            // It follows him while it is reared, and commits a beat before.
            if f < t::quarry_rear() - t::quarry_commits()
                && let Some(him) = him
            {
                let (aim, far) = aimed(root, him);
                (tail.now.aim, tail.now.far) = (aim, far);
            }
            if f >= t::quarry_rear() + STRIKES + t::quarry_down() + RISES {
                loom_again(&mut tail, Doing::Slam);
                tail.choose(root, fighters);
            } else if f == t::quarry_rear() + STRIKES + t::quarry_roll_after()
                && t::quarry_roll_after() < t::quarry_down()
                && tail.seats as i32 >= t::quarry_roll_crew()
                && let Some(side) = crowd(l, &mut tail, fighters)
            {
                tail.turn_to(side);
                l.struck = 0;
            }
        }
        Doing::RollBack | Doing::RollOn if f >= t::quarry_roll_warns() + ROLLS + RISES => {
            let was = tail.now.doing;
            loom_again(&mut tail, was);
            tail.choose(root, fighters);
        }
        Doing::Sweep if f >= t::quarry_cocks() + SWINGS + RISES => {
            loom_again(&mut tail, Doing::Sweep);
            tail.choose(root, fighters);
        }
        Doing::Held => {
            tail.hold = tail.hold.saturating_sub(1);
            if tail.hold == 0 {
                tail.again = t::quarry_held_again().clamp(0, u16::MAX as i32) as u16;
                loom_again(&mut tail, Doing::Held);
                tail.choose(root, fighters);
            }
        }
        _ => {}
    }
    tail.rides(l.pos(), &rise);
    tail.keep(l);
    let (mut hit, damage) = out(l, &tail)?;
    // **On broken ground it shakes under each of them**, at the height the
    // piece of it he is on has been left: a spot at his feet for everybody the
    // one disc of level ground would reach, had it his height.
    if tail.shakes() && fighters.iter().any(|f| rise(f.1) != Fx::ZERO) {
        let disc = hit.spheres[0];
        let reach = disc.radius.add(t::body_radius());
        hit.count = 0;
        for (_, at) in fighters {
            if hit.count < hit.spheres.len() && wide_flat_dist(disc.at, *at) < reach {
                hit.spheres[hit.count] = Sphere {
                    at: V3::new(at.x, l.pos().y.add(rise(*at)), at.z),
                    radius: fx(1, 10),
                    ..disc
                };
                hit.count += 1;
            }
        }
    }
    Some((hit, damage))
}

/// **Is there a crowd at it where it lies**, and if so which way does it
/// roll: toward the side with more of them, and by its dice if neither has.
fn crowd(l: &Live, tail: &mut Tail, fighters: &[(u8, V3)]) -> Option<Doing> {
    let within = t::quarry_roll_within();
    let lies = pieces(l);
    let way = V3::from_turns(tail.now.aim);
    let side = V3::new(way.z.neg(), Fx::ZERO, way.x);
    let (mut near, mut on) = (0, 0);
    for (_, at) in fighters {
        let by = lies[PLATES / 3..]
            .iter()
            .any(|p| wide_flat_dist(p.at, *at) < p.girth.add(within));
        if by {
            near += 1;
            on += if side.dot(at.sub(l.pos())).raw() > 0 {
                1
            } else {
                -1
            };
        }
    }
    if near == 0 || near < t::quarry_roll_near() {
        return None;
    }
    let on = on > 0 || (on == 0 && tail.roll(2) == 0);
    Some(if on { Doing::RollOn } else { Doing::RollBack })
}

/// Back up over them, remembering what it was at.
fn loom_again(tail: &mut Tail, was: Doing) {
    tail.turn_to(Doing::Loom);
    tail.was.doing = was;
    tail.rests = Fx::from_int(t::quarry_rests())
        .div(crewed(tail.seats, t::quarry_hastes()))
        .to_int()
        .clamp(0, u16::MAX as i32) as u16;
}

/// The frame of a slam on which it lands.
pub fn lands_at() -> i32 {
    t::quarry_rear() + STRIKES
}

/// What it has out this frame. **A slam is the body first**: it strikes as it
/// comes down and as it lands, and only from the frame after does the ground it
/// landed on shake, so whoever it falls on is struck by the tail and not by
/// the dust.
fn out(l: &Live, tail: &Tail) -> Option<(Hit, i32)> {
    if tail.repelled_at().is_some() {
        return None;
    }
    let f = tail.now.frame;
    let mut slam = tail.now.doing == Doing::Slam;
    let (first, damage) = match tail.now.doing {
        Doing::Run => {
            let into = tail.beat()?.0;
            let land = lands_at();
            slam = true;
            if (land - 3..=land).contains(&into) {
                (PLATES / 2, t::quarry_slam())
            } else if tail.shakes() {
                (PLATES, t::quarry_shake())
            } else {
                return None;
            }
        }
        Doing::Slam => {
            let land = lands_at();
            if (land - 3..=land).contains(&f) {
                (PLATES / 3, t::quarry_slam())
            } else if tail.shakes() {
                (PLATES, t::quarry_shake())
            } else {
                return None;
            }
        }
        Doing::Sweep => {
            let from = t::quarry_cocks();
            (from + 3..from + SWINGS - 3)
                .contains(&f)
                .then_some((PLATES / 3, t::quarry_sweep()))?
        }
        Doing::RollBack | Doing::RollOn => {
            let from = t::quarry_roll_warns();
            (from + 3..from + ROLLS - 2)
                .contains(&f)
                .then_some((PLATES / 3, tail.roll_deals()))?
        }
        Doing::Burst => {
            let from = t::quarry_warns();
            (from..from + 8)
                .contains(&f)
                .then_some((0, t::quarry_bursts()))?
        }
        _ => return None,
    };
    let mut hit = Hit::EMPTY;
    let mut put = |s: Sphere| {
        if hit.count < hit.spheres.len() {
            hit.spheres[hit.count] = s;
            hit.count += 1;
        }
    };
    if tail.now.doing == Doing::Burst {
        put(Sphere {
            at: l.pos(),
            radius: eruption(),
            height: fx(4, 1),
        });
        return Some((hit, damage));
    }
    let pieces = pieces(l);
    if slam && first == PLATES {
        // The ground it landed on: jumped, or stood well off.
        put(Sphere {
            at: V3::new(pieces[PLATES - 1].at.x, lies_at(l), pieces[PLATES - 1].at.z),
            radius: t::quarry_shock(),
            height: super::strike::SHOCK_HEIGHT,
        });
    }
    for p in &pieces[first..] {
        put(Sphere {
            at: p.at,
            radius: p.girth.max(p.long),
            height: Fx::ZERO,
        });
    }
    Some((hit, damage))
}

/// **A blow on it**, that met it at `point`: on the plate there, and through
/// it. What it took of its health.
///
/// **Its plates are its health too**: one coming off takes a set share, once,
/// so a class that can break plates gets somewhere, and how far is written on
/// its back. A cracked one is opened a little by each blow, so following up at
/// once pays.
pub fn hurt(l: &mut Live, damage: i32, point: V3) -> i32 {
    if l.health <= 0 || damage <= 0 {
        return 0;
    }
    let n = piece_at(l, point);
    let mut tail = Tail::of(l);
    let open = tail.open(n);
    let through = match tail.plate(n) {
        Plate::Whole => t::quarry_through_whole(),
        Plate::Cracked => {
            t::quarry_through_cracked().add(Fx::ONE.sub(t::quarry_through_cracked()).mul(open))
        }
        Plate::Off => t::quarry_through_off(),
    };
    // On the plate, twice over while it stands open.
    let on = damage.min(100_000) * 255 / t::quarry_plate().max(1);
    let on = on + Fx::from_int(on.min(255)).mul(open).to_int();
    let on = on.clamp(1, 255) as u8;
    let whole = tail.plate(n) == Plate::Whole;
    let was_off = tail.plate(n) == Plate::Off;
    // A plate cracks before it breaks: one blow never does both.
    let left = tail.plate[n].saturating_sub(on);
    tail.plate[n] = if whole { left.max(1) } else { left };
    let mut dealt = Fx::from_int(damage).mul(through).to_int().max(1);
    // Only the blow that takes it off.
    if !was_off && tail.plate(n) == Plate::Off {
        dealt += Fx::from_int(t::quarry_plate_takes())
            .mul(bulk(tail.seats))
            .to_int();
    }
    if !whole {
        tail.open_plate(n, t::quarry_blow_opens());
    }
    let dealt = dealt.min(l.health as i32);
    l.health -= dealt as i16;
    // Inside an open socket it is pain as well: irons and blows add up.
    if was_off {
        tail.pain = tail.pain.saturating_add(damage.min(u16::MAX as i32) as u16);
        tail.roused |= tail.pain as i32 >= t::quarry_roused();
    }
    if l.health <= 0 {
        tail.turn_to(Doing::Dead);
    } else if tail.doing() == Doing::Lure {
        // A blow, even from outside the trap, spoils the deception.
        tail.turn_to(Doing::Burst);
        l.struck = 0;
    }
    tail.keep(l);
    dealt
}
