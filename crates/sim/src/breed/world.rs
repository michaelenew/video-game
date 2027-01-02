//! **Bred creatures in the world** (the Underfall's [`KINDS`] kinds and the
//! Great Wood's [`WOOD_KINDS`], in the same pool: [`kinds_of`] says which
//! place's rows may wake).
//!
//! A bred creature is two halves, and only one of them is state:
//!
//! - **The derived half** is what a genome builds -- the [`Actor`] (31 KB: its
//!   posture, its kit, every move's motion) and the [`Brain`] (2.4 KB: what each
//!   move was measured to do). It is a pure function of the genome and the Oven,
//!   it takes 4 ms to build, and it is **not in the snapshot**. It is kept
//!   outside the `World` in a per-thread table by kind, keyed by the Oven's edit
//!   count, as `Monster::rig` is: built when the Underfall is stocked
//!   ([`warm`]), and rebuilt only if a knob moves. A frame never builds it and
//!   never allocates; **a rollback cannot tell whether it was warm**, because
//!   every field of it a step reads is overwritten from the record first.
//! - **The state half** is a [`Live`] record: where it stands, its
//!   health, the move it is in, and the brain's [`Lean`] state -- three glances
//!   and a few words. The world holds four of them ([`LIVE`]) and a bit per
//!   kind for the ones that are dead ([`Pool::slain`], a `u64`), two bits a kind
//!   for the wounds they went to rest with ([`Pool::wounds`], two words) and
//!   [`CARCASSES`] carcasses: under the 512 B ceiling (`tests/bred_world.rs`).
//!
//! **Asleep and awake** go by the Meadow's rule at its smallest. A creature that
//! is not live is **dormant**, and dormant it is nothing but its row in
//! [`super::homes`]: a fixed point of the Underfall's map, so it has no
//! position in the snapshot at all (and none in `World::shift`: the point is in
//! the map's own coordinates, which a change of frame does not move). **It is
//! drawn all the same**, standing at its home ([`Pool::resting`]), and a
//! fighter coming within [`crate::tuning::bred_near`] of that home wakes the
//! creature there exactly as it stood.
//!
//! **Nobody sees one put back** ([`Pool::may_rest`]). A creature further than
//! [`crate::tuning::bred_far`] from every fighter, or whose slot a nearer
//! sleeper wants, goes back to rest only standing as its resting body stands,
//! or when neither it nor its home is on anybody's screen. Until then it keeps
//! its slot, walks home if it has nobody to fight, and the sleeper stays a
//! resting body.
//! **Both are decided in `advance`, from the snapshot alone** -- the fighters'
//! positions and this table -- so a rollback makes the same choice. A creature
//! that died stays dead ([`Pool::slain`]).
//!
//! **What is given up** for the bytes, honestly: a brain here remembers three
//! glances, not thirty-two, and glances no oftener than every
//! `ceil(15 / 2)` frames (so one a reaction old is always in the ring); it does
//! not keep how often it has thrown each move. A creature's hits on a fighter
//! go through the same `apply_hit` a species' do; a fighter's blows and
//! abilities reach it through [`Pool::hurt`] (`tests/bred_abilities.rs`).

use std::cell::RefCell;
use std::sync::{Arc, Mutex};

use super::actor::{Act, Actor, Surface};
use super::brain::{Brain, Choice, LEAN, Lean};
use super::bred::TABLE;
use super::build::{self, MoveSpec, proportions};
use super::homes;
use super::place::Place;
use super::quarry;
use super::senses::{Subject, Surroundings};
use super::stand;
use super::stone;
use super::strike::{self, Beat, Hit};
use super::{Genome, fx};
use crate::beast::MAX_PARTS;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::shelf::open::run;
use crate::tuning;

pub mod contact;
mod flight;

/// How many creatures are in the world at once. **Eight since 2026-12-28**
/// (the owner: "we need more than 4 animals live at once"), from four: the
/// pool went from 512 to 976 B (8 x 116 B and 48) and the snapshot cap from
/// 26 to 27 KiB; a save is a clone of 1 us at that size, so the cap costs
/// nothing a rollback notices, and eight awake cost 3 to 11 us an `advance`
/// of 347 (`budget.rs` `what_awake_animals_cost`). The Reaver tally adds
/// four bytes per animal, bringing the pool to 1,008 B of its 1 KiB.
pub const LIVE: usize = 8;
/// How many kinds the Underfall keeps: the first rows of [`TABLE`], the ones
/// the generator bred for place 0 (the stand-ins and the Great Wood's follow).
/// Round 4 grew it from twelve to the whole of the Underfall's table, so it is
/// counted, not written.
pub const KINDS: usize = {
    let mut n = 0;
    while n < TABLE.len() && TABLE[n].place == 0 && TABLE[n].name.is_empty() {
        n += 1;
    }
    n
};
/// How many kinds the Great Wood keeps: the rows of place 1 that follow the
/// Underfall's, counted.
pub const WOOD_KINDS: usize = {
    let mut n = 0;
    while KINDS + n < TABLE.len() && TABLE[KINDS + n].place == 1 {
        n += 1;
    }
    n
};
/// Every kind the pool can hold: the Underfall's rows, then the Wood's. **One
/// pool serves whichever place the fighters are in** ([`kinds_of`]): only that
/// place's rows are candidates to wake, so only one place's creatures are
/// live at a time and the four records are the same four.
pub const ALL: usize = KINDS + WOOD_KINDS;
// A bit a kind in `Pool::slain`, and a kind is a byte with `NONE` over it.
const _: () = assert!(ALL <= 64 && ALL < NONE as usize);
// The quarry's tail is past them all ([`quarry::QUARRY`]): no bit in either.
// Two bits a kind in `Pool::wounds`, thirty-two to a word.
const _: () = assert!(ALL <= 64);

/// **Which rows of [`TABLE`] live in a place**: the Underfall's for its own
/// arenas, the Great Wood's in the Wood, none anywhere else. Decided by the
/// arena alone, so it is the same on every machine and in every rollback.
pub fn kinds_of(arena: crate::arena::ArenaId) -> std::ops::Range<usize> {
    if crate::underfall::is(arena) {
        0..KINDS
    } else if arena == crate::arena::ArenaId::WOOD {
        KINDS..ALL
    } else {
        0..0
    }
}

/// **Which rows of [`TABLE`] are drawn in a place, awake or resting**: its own,
/// and from anywhere in the valley the Great Wood's, which is in sight before a
/// fighter crosses into it. Asked only where the pool is on ([`Pool::on`]).
pub fn drawn_in(arena: crate::arena::ArenaId) -> std::ops::Range<usize> {
    if crate::underfall::is(arena) {
        0..KINDS
    } else {
        KINDS..ALL
    }
}

/// **The row of [`TABLE`] a kind's body is**: its own, and the teacher's for
/// the first hunt's animal ([`homes::FIRST_HUNT`]), which is no row. What
/// indexes anything baked or painted a row.
pub const fn row_of(kind: usize) -> usize {
    if homes::is_first_hunt_kind(kind) {
        homes::TEACHER
    } else {
        kind
    }
}

/// How many derived halves there are: the rows, the quarry's tail and the
/// first hunt's animal.
const DERIVED: usize = ALL + 5;
/// `Live::surface` bit reserved for the first hunt's Harrowgate home frame.
const HARROW_HOME: u8 = 0x40;
const _: () = assert!(homes::FIRST_HUNT == ALL + 1);
const _: () = assert!(homes::FIRST_SMALL[0] == ALL + 2 && homes::FIRST_SMALL[2] == ALL + 4);
const _: () = assert!(homes::FIRST_SMALL[2] + 1 == DERIVED);

/// **How the first small hunt stands** in a world ([`Pool::first_hunt`]). Its
/// animal has no bit of [`Pool::slain`] (they are all rows'), so its death is
/// kept here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FirstHunt {
    /// Not laid: the world is what it was without it.
    Off,
    /// Laid: the animal may wake, and the South Bank's gnawers are away.
    Laid,
    /// Its animal is dead. The gnawers stay away: its carcass lies there.
    Won,
    /// The same quarry laid in Harrowgate's country.
    HarrowLaid,
    /// Its Harrowgate quarry is dead.
    HarrowWon,
    /// The loose plate has been lifted and can be shown to the hunter.
    HarrowPlate,
    /// The hunter has cut the first notch. The plate stays with the party.
    HarrowNotched,
}

impl FirstHunt {
    pub fn at_harrowgate(self) -> bool {
        matches!(
            self,
            Self::HarrowLaid | Self::HarrowWon | Self::HarrowPlate | Self::HarrowNotched
        )
    }
}

/// The most bodies there are to draw in one place: a row each, and the first
/// hunt's quarry and its three small ones past them ([`Pool::drawn`]). Short of
/// those four, the last of them were never drawn while their health bars were.
pub const MOST_DRAWN: usize = 4 + if KINDS > WOOD_KINDS {
    KINDS
} else {
    WOOD_KINDS
};

/// **How far off a creature is drawn, and counts as seen**, metres. It is past
/// the length of the Underfall, so nothing there is ever cut off; in the valley
/// it is well into the fog, where a two-metre animal is three pixels tall.
pub const SEEN_FROM: Fx = Fx::from_int(600);

/// How near its resting place (metres) and heading (turns) a creature stands
/// for the resting body to be the same to the eye.
const AS_IT_LAY: (Fx, Fx) = (Fx::ratio(1, 8), Fx::ratio(1, 128));

/// How much nearer (metres) than an awake one a sleeper has to be to take its
/// slot, so two at one distance do not change places every frame.
const NEARER_BY: Fx = Fx::ratio(1, 2);

/// **The Underfall's relicts**: a bit a row of the Underfall whose baked ecology
/// says it died out (`ecology_baked::Placed::lives`). The pool has no way to
/// remove a row, so what the web does not carry is not woken: it is asleep for
/// good, as a kind that is slain is, and costs nothing in the snapshot (a
/// const, so it is not hashed and moves no pin). **None while the table is
/// stocked with kinds the web carries** (the Underfall's, `tests/bred_world.rs`
/// holds it to that): this is the rule for when a re-bake lets one die. The
/// Great Wood's rows are not asked (the Underfall first, the owner's order).
pub const RELICTS: u64 = {
    let mut m = 0u64;
    let mut k = 0;
    while k < KINDS {
        if !super::ecology_baked::PLACED[k].lives {
            m |= 1u64 << k;
        }
        k += 1;
    }
    m
};
/// A slot with nobody in it.
pub const NONE: u8 = u8::MAX;

/// One live creature, as the snapshot keeps it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Live {
    /// Where it stands, `Fx` raw bits, in the world's coordinates.
    pub x: i32,
    pub y: i32,
    pub z: i32,
    /// How far it was aimed to throw, metres raw.
    pub dist: i32,
    /// Frames it has been stepped.
    pub age: i32,
    pub brain: Lean,
    /// Which way it faces, turns raw (`-1/2..1/2`).
    pub facing: i16,
    pub health: i16,
    /// A ball's roll, raw metres a frame, east and south.
    pub roll: [i16; 2],
    /// A walk's phase, a burrow's frames, a move's frame, or feeding time at rest.
    pub act_a: i16,
    /// A walk's or a burrow's turn (127ths), a move's bearing (raw turns).
    pub act_b: i16,
    /// A walk's share of its top speed, half raw bits.
    pub share: u16,
    /// The wall it holds, the turn its normal points.
    pub wall: u16,
    /// Its row of [`TABLE`], or [`NONE`].
    pub kind: u8,
    /// 0 standing, 1 walking, 2 under the floor, 3 in a move.
    pub act: u8,
    /// Which move of its kit. For a dead one, how many other carcasses its
    /// record holds ([`Pool::cleared`]).
    pub index: u8,
    /// 0 floor, 1 wall, 2 roof; bit 6 Harrow home frame, bit 7 in water.
    pub surface: u8,
    /// Which fighters its blow has landed on, one bit each.
    pub struck: u8,
    /// Which fighters' swings have landed on it, one bit each, for the swing
    /// in hand.
    pub swung: u8,
    /// Which fighters' once-a-pass effects have landed on it, one bit each,
    /// while that fighter has one out.
    pub seared: u8,
    pub tally: crate::shadow::Tally,
    /// Frames of flinch left: held where it is, no windup in hand.
    pub stun: u8,
    /// Frames left before another blow can flinch it.
    pub grace: u8,
    /// **Which member of its pack** (`homes::PACKS`), 0 for the first and for
    /// every kind with no pack. The size dial, the young and sex bits are
    /// derived from it ([`Live::dial`]), not kept.
    pub member: u8,
}

impl Live {
    pub const EMPTY: Live = Live {
        x: 0,
        y: 0,
        z: 0,
        dist: 0,
        age: 0,
        brain: Lean {
            seen: [super::brain::Seen {
                x: 0,
                y: 0,
                z: 0,
                vx: 0,
                vz: 0,
                frame: 0,
                size: 0,
                flags: 0,
            }; super::brain::LEAN],
            rng: [0; 2],
            last: Lean::NO_MOVE,
            rest: 0,
            flags: 0,
            base: 0,
            pursuit: crate::pursuit::Pursuit::NONE,
        },
        facing: 0,
        health: 0,
        roll: [0; 2],
        act_a: 0,
        act_b: 0,
        share: 0,
        wall: 0,
        kind: NONE,
        act: 0,
        index: 0,
        surface: 0,
        struck: 0,
        swung: 0,
        seared: 0,
        tally: crate::shadow::Tally::EMPTY,
        stun: 0,
        grace: 0,
        member: 0,
    };

    pub const fn here(&self) -> bool {
        self.kind != NONE
    }

    pub const fn alive(&self) -> bool {
        self.kind != NONE && self.health > 0
    }

    pub fn pos(&self) -> V3 {
        V3::new(
            Fx::from_raw(self.x),
            Fx::from_raw(self.y),
            Fx::from_raw(self.z),
        )
    }

    pub fn facing(&self) -> Fx {
        Fx::from_raw(self.facing as i32)
    }

    /// **How many frames ago it died**: from one, on the frame after, up to
    /// [`LAIN`], where it stops. `None` for a living one. The clock whatever draws
    /// the fall runs on, in the snapshot so that a frame made again falls the
    /// same; in a field a dead creature has no other use for, so no byte.
    pub fn died(&self) -> Option<u16> {
        (self.here() && self.health <= 0).then_some(self.act_a.max(0) as u16)
    }

    /// Which way a dead one was knocked, turns from `+x` toward `+z`: away
    /// from the fighter nearest it as it died.
    pub fn knocked(&self) -> Fx {
        Fx::from_raw(self.act_b as i32)
    }

    /// The frame a dead one died on: where a dead swarm's members stopped.
    pub fn stopped(&self) -> i32 {
        self.dist
    }

    /// **Whether it has been thrown** ([`THROWN`]), and what it is doing.
    pub fn tumble(&self) -> Option<Tumble> {
        if self.act != THROWN || !self.alive() {
            return None;
        }
        let left = self.act_a.max(0) as u16;
        Some(match self.index & 3 {
            TOSS_AIR => Tumble::Air(left),
            TOSS_FLOOR => Tumble::Floor(left),
            _ => Tumble::Rise(left),
        })
    }

    /// How hard it was thrown, as a fighter's fall is graded.
    pub fn tumble_strength(&self) -> u8 {
        self.index >> 2
    }
}

/// Where the death clock stops, frames: long after the longest fall.
pub const LAIN: u16 = 600;

/// **Thrown** (`Live::act`): a small animal a heavy blow has thrown and floored
/// ([`Pool::throw`]), with the fighter's fall's phases (`state::impact`). No
/// new byte: it lives in fields a thrown body has no other use for.
///
/// | field | while `act == THROWN` |
/// | --- | --- |
/// | `index` | bits 0-1 the phase (1 Air, 2 Floor, 3 Rise), bits 2-7 the strength (0-63, as `Fall`'s) |
/// | `act_a` | Air: frames aloft. Floor, Rise: frames left in the phase |
/// | `act_b` | the bearing it was thrown along, raw turns |
/// | `roll` | its flat velocity, east and south, in 1/512 m/s |
/// | `wall` | its vertical velocity, in 1/512 m/s (a floor animal has no other use of it) |
///
/// Nothing steps its brain or its body while it is thrown ([`tumble`]), and a
/// record's `load` reads it as a body standing where it is. It is never put
/// back to rest ([`Pool::may_rest`]), and a flinch cannot touch it.
pub const THROWN: u8 = 4;

/// A thrown animal's phase, as [`Live::tumble`] tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tumble {
    /// In the air, for this many frames so far.
    Air(u16),
    /// Lying, this many frames left.
    Floor(u16),
    /// Getting up, this many frames left.
    Rise(u16),
}

/// The most frames a thrown animal is in the air before it is put on the
/// floor wherever it is: a fall off the edge of the world ends.
const AIR_MOST: i16 = 5 * crate::TICK_HZ as i16;

const TOSS_AIR: u8 = 1;
const TOSS_FLOOR: u8 = 2;
const TOSS_RISE: u8 = 3;

/// A velocity (m/s) in sixteen bits: 1/512 m/s, at most 64 m/s.
fn pack_speed(v: Fx) -> i16 {
    (v.raw() >> 7).clamp(i16::MIN as i32, i16::MAX as i32) as i16
}

fn unpack_speed(v: i16) -> Fx {
    Fx::from_raw((v as i32) << 7)
}

/// How many carcasses outlast their records: what the pool's bytes leave.
pub const CARCASSES: usize = 2;

/// How far off the floor a carcass kept to a decimetre may read.
const DECIMETRE_SLACK: Fx = Fx::ratio(1, 8);

/// **A carcass with no record**: its row, which way it lies, and where, in
/// decimetres of the map, so a change of frame does not move it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Carcass {
    /// Its row, with bit 7 for the side it fell to; [`NONE`] for nobody.
    kind: u8,
    /// Which way it faced, in 256ths of a turn.
    yaw: u8,
    x: i16,
    y: i16,
    z: i16,
}

impl Carcass {
    pub const NONE: Carcass = Carcass {
        kind: NONE,
        yaw: 0,
        x: 0,
        y: 0,
        z: 0,
    };

    fn of(l: &Live, map_origin: V3) -> Carcass {
        let dm = |v: i32, o: Fx| {
            (((v as i64 + o.raw() as i64) * 10 + 32768) >> 16)
                .clamp(i16::MIN as i64, i16::MAX as i64) as i16
        };
        let off = crate::math::wrap_turns(l.knocked().sub(l.facing()));
        Carcass {
            kind: l.kind | if off < Fx::ZERO { 0x80 } else { 0 },
            yaw: ((l.facing as u16) >> 8) as u8,
            x: dm(l.x, map_origin.x),
            y: dm(l.y, map_origin.y),
            z: dm(l.z, map_origin.z),
        }
    }

    /// The same as a record, dead long since: what the drawing and the tools
    /// read, as they read one of the four.
    fn record(&self, map_origin: V3) -> Option<Live> {
        if self.kind == NONE {
            return None;
        }
        let m = |dm: i16, o: Fx| ((dm as i64 * 65536 / 10) - o.raw() as i64) as i32;
        let facing = ((self.yaw as u16) << 8) as i16;
        let quarter: i16 = if self.kind & 0x80 != 0 {
            -0x4000
        } else {
            0x4000
        };
        Some(Live {
            kind: self.kind & 0x7F,
            health: 0,
            x: m(self.x, map_origin.x),
            y: m(self.y, map_origin.y),
            z: m(self.z, map_origin.z),
            facing,
            act_a: LAIN as i16,
            act_b: facing.wrapping_add(quarter),
            ..Live::EMPTY
        })
    }
}

/// The most carcasses with no record of their own there can be.
pub const LYING: usize = CARCASSES + LIVE * LEAN;

/// A carcass and the frame it died on ([`Live::stopped`]): what fits where a
/// dead one's brain kept a glance.
#[derive(Clone, Copy)]
struct Laid {
    what: Carcass,
    stopped: i32,
    /// Which way it faced, whole: a swarm's members are strewn by it.
    facing: i16,
}

/// **The carcasses a dead one's record holds** where its brain was. None for the
/// quarry's tail, whose plates are there.
fn kept_by(l: &Live) -> &[super::brain::Seen] {
    if quarry::is(l) {
        return &[];
    }
    &l.brain.seen[..l.index as usize]
}

impl Laid {
    fn pack(&self) -> super::brain::Seen {
        super::brain::Seen {
            x: self.what.x,
            y: self.what.y,
            z: self.what.z,
            vx: i16::from_le_bytes([self.what.kind, self.what.yaw]),
            vz: (self.stopped >> 16) as i16,
            frame: self.stopped as u16,
            size: self.facing as u16,
            flags: 0,
        }
    }

    fn unpack(s: &super::brain::Seen) -> Laid {
        let [kind, yaw] = s.vx.to_le_bytes();
        Laid {
            what: Carcass {
                kind,
                yaw,
                x: s.x,
                y: s.y,
                z: s.z,
            },
            stopped: (s.vz as i32) << 16 | s.frame as i32,
            facing: s.size as i16,
        }
    }

    fn record(&self, map_origin: V3) -> Option<Live> {
        let l = self.what.record(map_origin)?;
        Some(Live {
            facing: self.facing,
            dist: self.stopped,
            ..l
        })
    }
}

/// What the snapshot holds of the dozen: eight live creatures, and which kinds
/// are dead.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pool {
    pub live: [Live; LIVE],
    /// A bit a row of [`TABLE`]: killed, and not to wake again. Sixty-four kinds
    /// at most ([`ALL`] is asserted under it).
    pub slain: u64,
    /// **Wounds outlast a rest**: two bits a row of [`TABLE`], how much of its
    /// health a creature sent back to rest had lost, in quarters, rounded to
    /// the nearest and never past three (a wounded creature is never one
    /// blow from dead on waking). Thirty-two rows to a word. It wakes with
    /// that much gone ([`Pool::wound_of`]); a kind that is slain needs none.
    /// It does not mend while it sleeps: a sleeper has no clock, and a clock
    /// a kind is bytes the pool has not got. A fresh world (a restart, the
    /// next match) is the only thing that heals them.
    pub wounds: [u64; 2],
    /// **Carcasses whose records were wanted for the living**
    /// ([`Pool::lying`]): they lie on where they fell until a later one takes
    /// the place of the furthest that nobody sees ([`Pool::cleared`]).
    pub carcasses: [Carcass; CARCASSES],
    /// The place keeps them (set as the Underfall is stocked).
    pub on: bool,
    /// **The first small hunt** (`World::begin_first_hunt`): whether
    /// [`homes::FIRST_HUNT`] may wake in this world of the valley, and whether
    /// it has been killed.
    pub first_hunt: FirstHunt,
    /// **Which of the first hunt's three small ones are dead**, a bit each
    /// ([`homes::FIRST_SMALL`]); cleared by `begin_first_hunt`. Hashed only
    /// when set.
    pub first_small: u8,
    /// **Which members of each pack are dead**, a bit a member, a byte a row of
    /// [`homes::PACKS`] (a member that dies stays dead, as a kind does; the
    /// kind's own `slain` bit is set when the last of them is). Hashed only
    /// when set.
    pub pack_dead: [u8; homes::PACKS.len()],
    /// **Swept out of the fight** (`tumble`): a bit a kind (`swept_bit`), set when a land
    /// animal that fell or was thrown landed in water deeper than it can
    /// stand in **with no fighter within `bred_far` of it**. Gone, not dead: not
    /// slain, no carcass. (With a fighter by, it is beaten instead: [`Pool::beaten`],
    /// the slain bit, no carcass, and this bit stays clear.) It does not
    /// wake again while a fighter stays within the waking distance of its
    /// home, and the bit clears as the rest of the awake ones are put back
    /// (`tend`: nobody within `bred_far` of its home), so it is there again
    /// when the fighters come back. Hashed only when set.
    ///
    /// **No byte**: thirty-two bits in the four the struct is padded by. The
    /// bit is `kind % 32`, so the Underfall's last row shares one with its
    /// first, which is a swarm and is never swept; the Wood's rows are never
    /// awake with the Underfall's. `tests/ledge_fall.rs` holds the rows that
    /// can be swept to a bit each in their place.
    pub swept: u32,
}

/// The bit of [`Pool::swept`] that is a kind's.
pub const fn swept_bit(kind: usize) -> u32 {
    1 << (kind % 32)
}

impl Pool {
    pub const NONE: Pool = Pool {
        live: [Live::EMPTY; LIVE],
        slain: 0,
        pack_dead: [0; homes::PACKS.len()],
        swept: 0,
        wounds: [0; 2],
        carcasses: [Carcass::NONE; CARCASSES],
        on: false,
        first_hunt: FirstHunt::Off,
        first_small: 0,
    };

    /// Whether anything of it need be hashed: a place that has woken nobody
    /// and lost nobody hashes as it did before there were any.
    pub fn stirring(&self) -> bool {
        self.first_hunt != FirstHunt::Off
            || self.first_small != 0
            || self.slain != 0
            || self.pack_dead != [0; homes::PACKS.len()]
            || self.swept != 0
            || self.wounds != [0; 2]
            || self.live.iter().any(Live::here)
    }

    /// Is this kind dead?
    pub fn is_slain(&self, kind: usize) -> bool {
        if kind == homes::FIRST_HUNT {
            matches!(
                self.first_hunt,
                FirstHunt::Won
                    | FirstHunt::HarrowWon
                    | FirstHunt::HarrowPlate
                    | FirstHunt::HarrowNotched
            )
        } else if let Some(i) = homes::first_small_index(kind) {
            self.first_small >> i & 1 != 0
        } else {
            kind < ALL && self.slain >> kind & 1 != 0
        }
    }

    /// [`drawn_in`], and the first hunt's animal where it is laid: what draws
    /// and tells of the creatures goes over these.
    pub fn drawn(&self, arena: crate::arena::ArenaId) -> impl Iterator<Item = usize> + use<> {
        let first = self.first_hunt != FirstHunt::Off && !crate::underfall::is(arena);
        drawn_in(arena).chain(
            first
                .then_some(homes::FIRST_HUNT)
                .into_iter()
                .chain(first.then_some(homes::FIRST_SMALL).into_iter().flatten()),
        )
    }

    /// **Which of the ones a scene is about are dead and done with**
    /// ([`run::Part::foe`]). One dead, the others finish the round they are
    /// in, for the frame of their score must not jump: from the start of the
    /// next they graze ([`Pool::lie`]). That it has started is kept in the dead
    /// one's own wound, which nothing else reads, so it is no byte.
    fn gone(&self) -> u64 {
        run::FOES & self.slain & {
            let mut m = 0;
            for p in &run::CAST {
                m |= ((self.wound_of(p.foe) != 0) as u64) << p.foe;
            }
            m
        }
    }

    fn hour(&self, now: i32) -> Hour {
        Hour {
            now,
            gone: self.gone(),
        }
    }

    /// **Forget a kind**: not dead, not awake, no carcass of it anywhere.
    pub(crate) fn forget(&mut self, kind: usize, map_origin: V3) {
        if kind < ALL {
            self.slain &= !(1u64 << kind);
            self.swept &= !swept_bit(kind);
        }
        for c in self.carcasses.iter_mut() {
            if c.kind != NONE && (c.kind & 0x7F) as usize == kind {
                *c = Carcass::NONE;
            }
        }
        // Those a dead one's record holds for it, first: its own record may
        // be the one forgotten after.
        for l in self.live.iter_mut().filter(|l| l.here() && !l.alive()) {
            let mut n = 0;
            for i in 0..kept_by(l).len() {
                let held = Laid::unpack(&l.brain.seen[i]);
                if held
                    .what
                    .record(map_origin)
                    .is_some_and(|r| r.kind as usize != kind)
                {
                    l.brain.seen[n] = l.brain.seen[i];
                    n += 1;
                }
            }
            if !quarry::is(l) {
                l.index = n as u8;
            }
        }
        for l in self.live.iter_mut() {
            if l.kind as usize == kind {
                *l = Live::EMPTY;
            }
        }
    }

    /// How many quarters of its health a resting kind is down (0 to 3).
    pub fn wound_of(&self, kind: usize) -> u8 {
        if kind >= ALL {
            return 0;
        }
        (self.wounds[kind / 32] >> (2 * (kind % 32)) & 3) as u8
    }

    fn set_wound(&mut self, kind: usize, quarters: u8) {
        if kind >= ALL {
            return;
        }
        let at = 2 * (kind % 32);
        let w = &mut self.wounds[kind / 32];
        *w = *w & !(3u64 << at) | (quarters.min(3) as u64) << at;
    }

    /// **Send a creature back to rest** with what it has lost kept: the
    /// wound rule. A dead one stays slain, and lies on without its record
    /// ([`Pool::cleared`]); if there is nowhere for it to, it keeps it.
    fn rest(&mut self, slot: usize, map_origin: V3, fighters: &[Subject], seen: Seen) {
        let l = self.live[slot];
        if l.alive() {
            self.set_wound(l.kind as usize, lost_of(&l));
            self.live[slot] = Live::EMPTY;
        } else if l.here()
            && let Some(p) = self.cleared(slot, map_origin, fighters, seen)
        {
            *self = p;
        }
    }

    /// **The pool with this dead one's record free**, or `None` if that would
    /// take a carcass out of somebody's sight. A carcass is never removed while it is
    /// on a screen: the ones whose records are wanted lie in the two places the
    /// pool keeps ([`Pool::carcasses`]), then in what another dead one's record
    /// has no use for (its brain: [`LEAN`] of them, [`Live::index`] how many),
    /// and only then over the furthest one nobody sees. So the dead hold one
    /// record until six lie in one view and two until ten do, and no more.
    fn cleared(
        &self,
        slot: usize,
        map_origin: V3,
        fighters: &[Subject],
        seen: Seen,
    ) -> Option<Pool> {
        let mut p = *self;
        let l = p.live[slot];
        // The quarry's tail lies where it fell: its record is its body.
        if quarry::is(&l) {
            return None;
        }
        p.live[slot] = Live::EMPTY;
        let own = Laid {
            what: Carcass::of(&l, map_origin),
            stopped: l.dist,
            facing: l.facing,
        };
        let held = kept_by(&l).iter().map(Laid::unpack);
        std::iter::once(own)
            .chain(held)
            .all(|b| p.lay(b, map_origin, fighters, seen))
            .then_some(p)
    }

    /// Find a carcass somewhere to lie: whether there was anywhere.
    fn lay(&mut self, b: Laid, map_origin: V3, fighters: &[Subject], seen: Seen) -> bool {
        let on = |l: Live| seen(l.pos(), girth_of(&l));
        let away = |l: Live| {
            fighters
                .iter()
                .map(|f| gap(f.at, l.pos()))
                .min_by_key(|d| d.raw())
                .unwrap_or(Fx::ZERO)
        };
        let Some(own) = b.record(map_origin) else {
            return true;
        };
        // The two places do not keep when it died, which is how a swarm's
        // members lie: one in sight would be strewn afresh.
        let shown = on(own);
        let strewn = shown && is_swarm(own.kind as usize);
        if !strewn && let Some(c) = self.carcasses.iter_mut().find(|c| c.kind == NONE) {
            *c = b.what;
            return true;
        }
        let keeps = |l: &&mut Live| l.here() && !l.alive() && !quarry::is(l);
        for l in self.live.iter_mut().filter(keeps) {
            if (l.index as usize) < LEAN {
                l.brain.seen[l.index as usize] = b.pack();
                l.index += 1;
                return true;
            }
        }
        // Somebody nobody sees goes, the furthest of them: this one, it may be.
        let mut goes = (!shown).then(|| (away(own), None));
        if !strewn {
            for (i, c) in self.carcasses.iter().enumerate() {
                let Some(l) = c.record(map_origin).filter(|l| !on(*l)) else {
                    continue;
                };
                if goes.is_none_or(|(d, _)| away(l) > d) {
                    goes = Some((away(l), Some(i)));
                }
            }
        }
        if let Some((_, Some(i))) = goes {
            self.carcasses[i] = b.what;
        }
        goes.is_some()
    }

    /// Every carcass with no record of its own, as a record dead long since.
    fn fallen(&self, map_origin: V3) -> impl Iterator<Item = Live> + '_ {
        let held = self
            .live
            .iter()
            .filter(|l| l.here() && !l.alive())
            .flat_map(|l| kept_by(l).iter().map(Laid::unpack));
        self.carcasses
            .iter()
            .filter_map(move |c| c.record(map_origin))
            .chain(held.filter_map(move |b| b.record(map_origin)))
    }

    /// **The carcasses that have no record left**, as records dead long since.
    pub fn lying(&self, map_origin: V3) -> [Option<Live>; LYING] {
        let mut out = [None; LYING];
        for (o, l) in out.iter_mut().zip(self.fallen(map_origin)) {
            *o = Some(l);
        }
        out
    }

    /// **The body a sleeper is drawn as**: standing at its home, exactly as it
    /// will be the frame it wakes. `None` for a kind that is awake (it has a
    /// record of its own), slain or a relict. A function of the table, the
    /// pool and the ground, so it is nothing in the snapshot; what draws an
    /// awake one ([`boxes`], [`swarm_in`]) draws this.
    ///
    /// `high`: asked from on the Underfall's lid, where some kinds have a second
    /// home (`crate::shelf::open`): there it is that one's body, and one of the
    /// run's is wherever it has got to by `now`, the world's frame.
    pub fn resting(
        &self,
        kind: usize,
        now: i32,
        map_origin: V3,
        place: &dyn Place,
        high: bool,
    ) -> Option<Live> {
        let lid = high && lid_flat(kind, map_origin).is_some();
        let gone = !self.on
            || self.is_slain(kind)
            || (kind < KINDS && RELICTS >> kind & 1 != 0)
            || (homes::is_first_hunt_kind(kind) && self.first_hunt == FirstHunt::Off);
        (!gone && self.slot_of(kind).is_none()).then(|| {
            born(
                kind,
                self.hour(now),
                map_origin,
                place,
                self.hunt_arena(),
                self.wound_of(kind),
                lid,
            )
        })
    }

    /// **The body of a kind, awake or resting**: what the pictures and the play
    /// tool ask, a kind at a time over [`drawn_in`].
    pub fn body_of(
        &self,
        kind: usize,
        now: i32,
        map_origin: V3,
        place: &dyn Place,
        high: bool,
    ) -> Option<Live> {
        match self.slot_of(kind) {
            Some(slot) => Some(self.live[slot]),
            None => self
                .resting(kind, now, map_origin, place, high)
                .or_else(|| {
                    // Or its carcass, if it is one of those that lie on.
                    self.fallen(map_origin).find(|l| l.kind as usize == kind)
                }),
        }
    }

    /// **May the creature in this slot be put back to rest, unseen?** Where it
    /// stands as its resting body does, or where neither it nor the home it
    /// would be drawn at is on anybody's screen. A carcass has no home to go
    /// to: it is asked only of where it lies.
    fn may_rest(
        &self,
        slot: usize,
        hour: Hour,
        place: &dyn Place,
        map_origin: V3,
        seen: Seen,
    ) -> bool {
        let l = &self.live[slot];
        let wide = girth_of(l);
        if !l.alive() {
            return !seen(l.pos(), wide);
        }
        // Not while it is in the air or on its back.
        if l.act == THROWN {
            return false;
        }
        let r = born(
            l.kind as usize,
            hour,
            map_origin,
            place,
            self.hunt_arena(),
            lost_of(l),
            up(l),
        );
        let turned = super::actor::wrap_half(l.facing().sub(r.facing())).abs();
        // Standing, or (one of the run's) in the same stride, and nearer for
        // that it is on the move already.
        let step = (l.act_a as u16).wrapping_sub(r.act_a as u16) as i16;
        let as_it_lay = l.act == r.act
            && (l.act == 0 || (l.act == 1 && (step as i32).abs() <= AS_IT_LAY.1.raw() * 8))
            && l.surface == r.surface
            && (!flocks(l.kind as usize) || l.wall == r.wall)
            && gap(l.pos(), r.pos())
                <= if l.act == 0 {
                    AS_IT_LAY.0
                } else {
                    AS_IT_LAY.0.mul(fx(1, 2))
                }
            && turned <= AS_IT_LAY.1;
        as_it_lay || !(seen(l.pos(), wide) || seen(r.pos(), wide))
    }

    /// The slot a kind is live in.
    pub fn slot_of(&self, kind: usize) -> Option<usize> {
        self.live.iter().position(|l| l.kind as usize == kind)
    }

    /// **Ground that moved under them** (`crate::heave`): `ride` is given each
    /// point standing on a floor, and how near the floor it has to be, and
    /// moves it. A wall or a roof holds its own, and a carcass with no record
    /// is kept to a decimetre. **Not the quarry's tail**, which is why the
    /// ground moves.
    pub(crate) fn ride(&mut self, map_origin: V3, mut ride: impl FnMut(&mut V3, Fx)) {
        let rides = |l: &&mut Live| l.here() && !quarry::is(l);
        for l in self.live.iter_mut().filter(rides) {
            if l.surface == 0 && l.act != 2 {
                let mut at = l.pos();
                ride(&mut at, crate::arena::SKIN);
                l.y = at.y.raw();
            }
        }
        for c in self.carcasses.iter_mut().filter(|c| c.kind != NONE) {
            let place = |dm: i16, o: Fx| Fx::ratio(dm as i32, 10).sub(o);
            let mut at = V3::new(
                place(c.x, map_origin.x),
                place(c.y, map_origin.y),
                place(c.z, map_origin.z),
            );
            let was = at.y;
            ride(&mut at, DECIMETRE_SLACK);
            if at.y != was {
                let y = at.y.add(map_origin.y).raw() as i64;
                c.y = ((y * 10 + 32768) >> 16).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
            }
        }
    }

    /// **A change of frame**: every position it holds moves by `d`. (A sleeper
    /// holds none: its home is a point of the map.)
    pub fn shift(&mut self, d: V3) {
        for l in self.live.iter_mut().filter(|l| l.here()) {
            l.x = l.x.wrapping_add(d.x.raw());
            l.y = l.y.wrapping_add(d.y.raw());
            l.z = l.z.wrapping_add(d.z.raw());
        }
    }

    /// Fold what it holds into a hash.
    pub fn fold(&self, mut put: impl FnMut(u64)) {
        put(self.slain);
        put(self.on as u64);
        // Only where it is laid, so no other world hashes differently.
        if self.first_hunt != FirstHunt::Off {
            put(0xF1257 | (self.first_hunt as u64) << 32);
        }
        if self.first_small != 0 {
            put(0xF1258 | (self.first_small as u64) << 32);
        }
        if self.pack_dead != [0; homes::PACKS.len()] {
            for (i, d) in self.pack_dead.iter().enumerate() {
                put(0xF1259 | (i as u64) << 8 | (*d as u64) << 32);
            }
        }
        if self.swept != 0 {
            put(0xF125B);
            put(self.swept as u64);
        }
        // A pool nobody has hurt and sent to rest hashes as it did.
        if self.wounds != [0; 2] {
            put(self.wounds[0]);
            put(self.wounds[1]);
        }
        for c in self.carcasses.iter().filter(|c| c.kind != NONE) {
            put(c.kind as u64
                | (c.yaw as u64) << 8
                | (c.x as u16 as u64) << 16
                | (c.y as u16 as u64) << 32
                | (c.z as u16 as u64) << 48);
        }
        for l in self.live.iter().filter(|l| l.here()) {
            put(l.kind as u64 | (l.health as u16 as u64) << 8 | (l.facing as u16 as u64) << 24);
            if l.tally.word() != 0 {
                put(l.tally.word());
            }
            // Only a pack member says which, so no one else hashes differently.
            if l.member != 0 {
                put(0xF125A | (l.member as u64) << 32);
            }
            put((l.x as u32 as u64) << 32 | l.z as u32 as u64);
            put((l.y as u32 as u64) << 32 | l.age as u32 as u64);
            put(l.dist as u32 as u64 | (l.share as u64) << 32 | (l.wall as u64) << 48);
            put((l.act_a as u16 as u64)
                | (l.act_b as u16 as u64) << 16
                | (l.roll[0] as u16 as u64) << 32
                | (l.roll[1] as u16 as u64) << 48);
            put(l.act as u64
                | (l.index as u64) << 8
                | (l.surface as u64) << 16
                | (l.struck as u64) << 24
                | (l.swung as u64) << 32
                | (l.seared as u64) << 40
                | (l.stun as u64) << 48
                | (l.grace as u64) << 56);
            for s in &l.brain.seen {
                put((s.x as u16 as u64) | (s.y as u16 as u64) << 16 | (s.z as u16 as u64) << 32);
                put((s.vx as u16 as u64)
                    | (s.vz as u16 as u64) << 16
                    | (s.frame as u64) << 32
                    | (s.size as u64) << 48);
                put(s.flags as u64);
            }
            put(l.brain.rng[0] as u64 | (l.brain.rng[1] as u64) << 32);
            put(l.brain.last as u64 | (l.brain.rest as u64) << 8 | (l.brain.flags as u64) << 24);
            // Only the first hunt's animal has one, so no other hashes differently.
            if l.brain.base != 0 {
                put(0xBA5E | (l.brain.base as u64) << 32);
            }
            // Only when a chase is running or cooling, so a creature that
            // never chased hashes as it did.
            let p = l.brain.pursuit;
            if p != crate::pursuit::Pursuit::NONE {
                put(0x9A5E
                    | (p.chase as u64) << 16
                    | (p.unseen as u64) << 32
                    | (p.cool as u64) << 48);
            }
        }
    }
}

impl Default for Pool {
    fn default() -> Pool {
        Pool::NONE
    }
}

// ---------------------------------------------------------------------------
// The derived half
// ---------------------------------------------------------------------------

/// What a kind is, built once: the body and kit, the brain's measure of it, and
/// what a fresh one starts as.
#[derive(Clone)]
struct Kind {
    actor: Actor,
    brain: Brain,
    fresh: Lean,
    health: i32,
    /// A sphere round its position that holds the body at any pose, metres:
    /// the coarse test a path makes before posing it.
    bound: Fx,
    /// Half the extents of the biggest of its parts at rest, along, across
    /// and up: what one member of a swarm is drawn as ([`member_half`]).
    member: V3,
    /// Its length and how tall it stands at rest, metres ([`size_of`]): kept,
    /// because every standing swing near it asks.
    size: (Fx, Fx),
    edits: u32,
    /// Its walk in the run, if it has a part in it: shared by every thread's
    /// copy.
    track: Option<Arc<Track>>,
    /// **The last body [`balls`] posed**, with what it was posed from: a
    /// record, a frame and a map origin, which are the whole of what the
    /// balls are a function of (the kind is the cell, the Oven's edits the
    /// build). Kept because a frame asks the same pose of the same creature
    /// again for every effect that might touch it -- a flurry's blows are
    /// dozens of them, each posing the whole body afresh (the great tree's
    /// foot, `tests/budget.rs`). Scratch like the rest of this half: it is
    /// never read except to give the answer working it out would, and a
    /// rollback that finds it stale, cold or from another world misses and
    /// works it out.
    posed: Option<Posed>,
}

#[derive(Clone, Copy)]
struct Posed {
    from: (Live, i32, V3),
    n: usize,
    balls: [(V3, Fx); MAX_BALLS],
}

/// **The lake's beast strikes from close, not from sixteen metres**: its rush
/// carries it only `BeastLunge` metres, after a windup of `BeastWind` frames
/// in which the body gathers. Its pace closes the distance, so the judgement
/// is the swimmer's (distance against swim speed), not a leap's.
fn beast_lunge(actor: &mut Actor) {
    let lunge = tuning::beast_lunge();
    let wind = tuning::beast_wind();
    for (spec, m) in actor.kit.iter_mut().flatten() {
        if spec.kind == build::MoveKind::Rush {
            spec.reach = lunge;
            spec.startup = spec.startup.max(wind);
            m.struck.surge = lunge;
        }
    }
}

impl Kind {
    fn build(kind: usize, edits: u32) -> Kind {
        crate::lazy::note();
        let genome = genome_of(kind);
        let mut actor = Actor::new(genome, V3::ZERO, Fx::ZERO);
        if homes::first_small_index(kind).is_some() {
            // **The small ones do nothing**: the teacher's body, with no
            // attack. The quarry keeps the kit its own genes give it.
            actor.kit.fill(None);
            actor.kit_len = 0;
        }
        if kind == homes::BEAST {
            beast_lunge(&mut actor);
        }
        if homes::on_route(kind) {
            actor.pace = tuning::route_pace();
        }
        let mut brain = Brain::new(&actor, 0x62_7265_6400 + kind as u64).lean();
        brain.route(homes::on_route(kind), kind == homes::SPITTER);
        if kind == homes::FIRST_HUNT {
            brain.rests_after(tuning::first_hunt_rest());
        }
        let fresh = brain.keep(0, V3::ZERO);
        let length = proportions(genome).len;
        let health = tuning::bred_health()
            .add(tuning::bred_health_length().mul(length))
            .to_int();
        let health = if homes::is_first_hunt_kind(kind) {
            // The flat base gives a small grazer too much staying power.
            // Weight the herd by relative length. The quarry keeps its full share.
            let quarry_length = proportions(genome_of(homes::FIRST_HUNT)).len;
            let share = if kind == homes::FIRST_HUNT {
                tuning::first_hunt_health()
            } else {
                tuning::first_small_health()
            };
            Fx::from_int(health)
                .mul(share)
                .mul(length.div(quarry_length))
                .to_int()
        } else if kind < KINDS {
            Fx::from_int(health)
                .mul(tuning::underfall_health_share())
                .to_int()
        } else {
            health
        }
        .clamp(1, i16::MAX as i32);
        let bound = {
            let body = build::body_in(&actor.genome, &actor.posture);
            let mut far = Fx::ZERO;
            for i in 0..body.part_count {
                let p = &body.parts[i];
                if strike::decoration(p.name) {
                    continue;
                }
                let half = p.shape.max.sub(p.shape.min).scale(fx(1, 2));
                far = far.max(body.centre(i).len().add(half.x.max(half.y).max(half.z)));
            }
            // A limb in a stride or a strike goes further than at rest; a
            // swarm is as wide as it spreads.
            let s = genome.mind.swarm;
            let spread = if s.count > 0 { s.spread } else { Fx::ZERO };
            far.add(length).add(Fx::ONE).max(spread.add(Fx::ONE))
        };
        let member = {
            let body = build::body_in(&actor.genome, &actor.posture);
            let (mut best, mut volume) = (V3::ZERO, Fx::ZERO);
            for p in &body.parts[..body.part_count] {
                if strike::decoration(p.name) {
                    continue;
                }
                let half = p.shape.max.sub(p.shape.min).scale(fx(1, 2));
                let v = half.x.mul(half.y).mul(half.z);
                if v >= volume {
                    (best, volume) = (half, v);
                }
            }
            best
        };
        let size = size_at_rest(&build::body_in(&actor.genome, &actor.posture));
        let mut k = Kind {
            actor,
            brain,
            fresh,
            health,
            bound,
            member,
            size,
            edits,
            track: None,
            posed: None,
        };
        k.track = run::part(kind).map(|p| Arc::new(Track::of(&mut k, p)));
        k
    }
}

thread_local! {
    /// The derived halves, by row of [`TABLE`], each with the Oven's edit
    /// count it was built under.
    ///
    /// **Boxed, so the table is sixty pointers**: sixty kinds of 33 KB each
    /// laid inline are two megabytes of a thread's own storage, built on its
    /// stack before they are put there, which a test thread's 2 MB does not
    /// have. A kind is boxed when it is built (`warm`, never in a frame).
    static BUILT: RefCell<[Option<Box<Kind>>; DERIVED]> =
        const { RefCell::new([const { None }; DERIVED]) };
}

/// **Each kind as it was first built**, never played on: what a second
/// thread copies (a microsecond) rather than builds again (4 ms). The game
/// steps and draws the world on whichever thread of its pool is free, so a
/// kind built on the one that loaded was built again, in a frame, by each of
/// the others (`docs/world/budgets/frame.md`, the first frame). The same
/// genome under the same edit count is the same kind, so which thread built
/// it changes nothing.
static MASTER: [Mutex<Option<Box<Kind>>>; DERIVED] = [const { Mutex::new(None) }; DERIVED];

/// A thread's own copy of a kind under `edits`, built if nobody has.
fn take(kind: usize, edits: u32) -> Box<Kind> {
    let mut master = MASTER[kind].lock().unwrap_or_else(|e| e.into_inner());
    match &*master {
        Some(k) if k.edits == edits => k.clone(),
        _ => {
            let k = Box::new(Kind::build(kind, edits));
            *master = Some(k.clone());
            k
        }
    }
}

/// Run `f` on a kind's derived half, taken first if it is not there or the
/// Oven has moved since.
fn with_kind<R>(kind: usize, f: impl FnOnce(&mut Kind) -> R) -> R {
    BUILT.with_borrow_mut(|all| {
        let slot = &mut all[kind];
        let edits = crate::oven::edits();
        if slot.as_ref().map(|k| k.edits) != Some(edits) {
            *slot = Some(take(kind, edits));
        }
        match slot {
            Some(k) => f(k),
            None => unreachable!("built just above"),
        }
    })
}

/// **Build the Underfall's kinds now**, so no frame does: what stocking the
/// Underfall calls. About 4 ms each, once a process (a copy after, a thread),
/// again only if a knob moves.
pub fn warm() {
    warm_rows(0..KINDS);
}

/// **Build the Great Wood's kinds now**: what a world of the valley does as it
/// is built, because a fighter may walk into the Wood on any frame.
pub fn warm_wood() {
    warm_rows(KINDS..ALL);
    // And the first hunt's animal, which a world of the valley may be asked
    // for on any frame (`World::begin_first_hunt`).
    for kind in homes::FIRST_HUNT..=homes::FIRST_SMALL[2] {
        with_kind(kind, |_| ());
    }
    genome_of(homes::FIRST_HUNT);
}

fn warm_rows(rows: std::ops::Range<usize>) {
    // Which of them hangs, asked as one wakes.
    homes::warm();
    for kind in rows {
        with_kind(kind, |_| ());
    }
}

/// **Warm for a world taken in**: if its place keeps creatures, build them
/// now. Every way a `World` arrives that is not `World::arrive` -- bytes off the
/// wire, a restart's copy, a merge, a replay's start -- calls this, so no
/// frame builds a kind (4 ms, and an allocation). Free when warm. The
/// Underfall's world builds the Underfall's kinds; a world of the valley the
/// Wood's, which any of its places may walk into.
pub fn warm_for(w: &crate::state::World) {
    if w.bred.on {
        if crate::underfall::is(w.arena) {
            warm();
        } else {
            warm_wood();
        }
    }
}

/// What the derived halves of every kind the Underfall keeps take on a thread
/// once built, bytes: [`KINDS`] of them, in the thread's own table. Not in
/// the snapshot.
pub const fn derived_bytes() -> usize {
    std::mem::size_of::<Kind>() * KINDS
}

/// Whether every kind of the Underfall is built on this thread, under the
/// Oven as it is.
pub fn is_warm() -> bool {
    is_warm_rows(0..KINDS)
}

/// [`is_warm`] for the Great Wood's kinds.
pub fn is_wood_warm() -> bool {
    is_warm_rows(KINDS..ALL)
}

fn is_warm_rows(rows: std::ops::Range<usize>) -> bool {
    let edits = crate::oven::edits();
    BUILT.with_borrow(|all| {
        all[rows]
            .iter()
            .all(|k| k.as_ref().map(|k| k.edits) == Some(edits))
    })
}

/// The radius of a sphere round a creature's position that holds it at any
/// pose.
pub fn bound_of(kind: usize) -> Fx {
    with_kind(kind, |k| k.bound)
}

/// The same for the one that `l` is: a herd's holds every animal of it, burst
/// out or moved off the lane.
pub fn bound_at(l: &Live) -> Fx {
    if quarry::is(l) {
        return quarry::bound();
    }
    if !super::herd::is(l.kind as usize, up(l)) {
        return bound_of(l.kind as usize);
    }
    tuning::herd_spread()
        .add(tuning::herd_burst().max(Fx::ZERO))
        .add(tuning::herd_lane())
        .add(tuning::herd_leap())
        .add(tuning::herd_long_each())
}

/// A creature's health at full.
pub fn health_of(kind: usize) -> i32 {
    with_kind(kind, |k| k.health)
}

/// How fast it goes flat out, metres a second, on dry ground.
pub fn top_speed(kind: usize) -> Fx {
    with_kind(kind, |k| {
        super::locomotion::at(&k.actor.genome, &k.actor.posture, Fx::ONE).speed
    })
}

/// **The lake's beast's genome** ([`homes::BEAST`], the owner 2027-01-02:
/// "something big and nasty in the water"): kind 15's own row with its size
/// slider raised from 1.9 m to about 5.5 m long (`build::length_m`), seen from
/// the apron as a large dark shape. The row itself is generated and unchanged.
pub const BEAST_GENOME: Genome = {
    let mut g = TABLE[homes::BEAST].genome;
    g.sliders.size = Fx::from_raw(38110);
    g
};

/// Its genome.
pub fn genome_of(kind: usize) -> &'static Genome {
    if kind == quarry::QUARRY {
        return &quarry::GENOME;
    }
    // A dev pick (`BredStand`) first: another body of the generator's in the
    // first hunt's places, for pictures.
    if homes::is_first_hunt_kind(kind)
        && let Some(g) = stand::genome_for(kind)
    {
        return g;
    }
    if kind == homes::FIRST_HUNT {
        return &super::first_hunt::GENOME;
    }
    if kind == homes::BEAST {
        return &BEAST_GENOME;
    }
    &TABLE[row_of(kind)].genome
}

/// A move of a kit.
pub type MoveSpecOf = MoveSpec;

/// What its kit can do, as the world's reader needs it.
pub fn moves_of(kind: usize) -> ([Option<MoveSpec>; build::MAX_MOVES], usize) {
    with_kind(kind, |k| {
        let mut out = [None; build::MAX_MOVES];
        for (o, e) in out.iter_mut().zip(k.actor.kit.iter()) {
            *o = e.map(|(s, _)| s);
        }
        (out, k.actor.kit_len)
    })
}

/// Its length and how tall it stands at rest, metres.
pub fn size_of(kind: usize) -> (Fx, Fx) {
    with_kind(kind, |k| k.size)
}

fn size_at_rest(body: &build::Body) -> (Fx, Fx) {
    let mut top = Fx::ZERO;
    for i in 0..body.part_count {
        if strike::decoration(body.parts[i].name) {
            continue;
        }
        // Its box as it lies: a long trunk is not as tall as it is long.
        let at = body.placed(i);
        let up = (at.u.y.abs().mul(at.half.x))
            .add(at.v.y.abs().mul(at.half.y))
            .add(at.w.y.abs().mul(at.half.z));
        top = top.max(at.centre.y.add(up));
    }
    (body.length, top)
}

/// The height of the highest of its weak parts (the ones the body builder
/// marks soft), at rest, and how many there are.
pub fn soft_places(kind: usize) -> (usize, Fx) {
    with_kind(kind, |k| {
        let body = build::body_in(&k.actor.genome, &k.actor.posture);
        let (mut n, mut top) = (0, Fx::ZERO);
        for i in 0..body.part_count {
            if body.parts[i].weak {
                n += 1;
                top = top.max(body.centre(i).y);
            }
        }
        (n, top)
    })
}

/// **A kind's second home, on the Underfall's lid** (`crate::shelf::open`):
/// the point, at the lid's top, in the world. A kind has one record, so it is
/// at whichever of its two homes a fighter is near: the basin's, or this.
fn lid_flat(kind: usize, origin: V3) -> Option<V3> {
    use crate::shelf::open::fauna;
    let home = fauna::home(kind).or(run::part(kind).map(|p| p.spot.1));
    home.map(|(x, z)| {
        V3::new(
            Fx::from_int(x).sub(origin.x),
            Fx::from_int(crate::underfall::layout::SHELF_TOP).sub(origin.y),
            Fx::from_int(z).sub(origin.z),
        )
    })
}

/// Whether a creature is one of the lid's now: by where it is, so the record
/// needs nothing more.
fn up(l: &Live) -> bool {
    l.y > Fx::from_int(crate::underfall::layout::UPPER_FROM).raw()
        && lid_flat(l.kind as usize, V3::ZERO).is_some()
}

/// **What a scene's score is read at**: the frame, and which kinds are dead
/// and done with, a bit each ([`Pool::gone`]).
#[derive(Clone, Copy, Debug)]
struct Hour {
    now: i32,
    gone: u64,
}

impl Hour {
    /// Whether a part still has the other one it is about.
    fn hunted(self, part: &run::Part) -> bool {
        self.gone >> part.foe & 1 == 0
    }

    fn after(self, frames: i32) -> Hour {
        Hour {
            now: self.now + frames,
            ..self
        }
    }
}

/// **How a kind lives on the lid** this frame: where it sleeps (a fixed home,
/// or its point in the run), and how many times the Oven's distances it wakes
/// and rests at.
fn lid_home(kind: usize, hour: Hour, origin: V3) -> Option<(V3, Fx)> {
    use crate::shelf::open::fauna;
    if run::part(kind).is_some() {
        return Some((on_track(kind, hour, origin)?, Fx::from_int(run::SEEN)));
    }
    let h = fauna::row(kind)?;
    Some((lid_flat(kind, origin)?, Fx::from_int(h.seen)))
}

/// Where the score of the run has an animal, in the world, on the lid.
fn run_flat(part: &run::Part, hour: Hour, origin: V3) -> V3 {
    let (x, z) = run::at(part, hour.now, hour.hunted(part));
    V3::new(
        x.sub(origin.x),
        Fx::from_int(crate::underfall::layout::SHELF_TOP).sub(origin.y),
        z.sub(origin.z),
    )
}

/// The lid's floor for a creature that is up there.
fn lid_of<'a>(l: &Live, place: &'a dyn Place) -> Option<Lid<'a>> {
    up(l).then(|| Lid {
        under: place,
        top: Fx::from_int(crate::underfall::layout::SHELF_TOP),
    })
}

/// **An animal of the run on its score** (`crate::shelf::open::run`): toward
/// where it is meant to be a moment from now, at the speed that brings it
/// there by then, at most its own top.
fn scored(
    brain: &mut Brain,
    me: &Actor,
    part: &run::Part,
    hour: Hour,
    map_origin: V3,
    place: &dyn Place,
) -> Choice {
    let to = run_flat(part, hour.after(run::LEAD), map_origin);
    let far = crate::math::wide_flat_dist(to, me.at);
    if far <= Fx::from_int(run::THERE) {
        return Choice::Stand;
    }
    // What it would take to be there in time, and no more than a little over
    // the score's own pace: one that is slow to turn round lopes after its
    // point rather than bolting for a few steps. Left far behind (it has been
    // in a fight), it comes back at a trot.
    let a_second = |d: Fx| {
        d.mul(Fx::from_int(crate::TICK_HZ as i32))
            .div(Fx::from_int(run::LEAD))
    };
    let top = me.gait_for(Fx::ONE).speed;
    let own = a_second(crate::math::wide_flat_dist(
        to,
        run_flat(part, hour, map_origin),
    ));
    let most = own
        .mul(run::HASTE)
        .add(Fx::ONE)
        .max(if far > Fx::from_int(run::ASTRAY) {
            top.mul(run::TROT)
        } else {
            Fx::ZERO
        });
    let speed = a_second(far).min(most);
    // A pace goes as the root of the share it is asked for at
    // (`locomotion::at`), so the share is its square.
    let pace = speed.div(top).min(Fx::ONE);
    brain.amble(me, to, pace.mul(pace), place)
}

/// One frame of a [`Track`]: what a record keeps of a body on its legs, as
/// that frame's step leaves it.
#[derive(Clone, Copy)]
struct Stride {
    x: i32,
    z: i32,
    facing: i16,
    act_a: i16,
    act_b: i16,
    share: u16,
    act: u8,
}

/// **The walk of an animal of the run, whole**: its body really stepped along
/// its score for a round, and written down a frame at a time, on the map. So
/// one asleep is drawn exactly where, and in the very stride, it would be in
/// awake, and waking it or putting it back to rest shows nothing. A function
/// of the genome, the score and the Oven, like the rest of the derived half,
/// and no part of the snapshot. One round with the hunter, one of the grazing
/// there is when it is dead.
struct Track {
    part: &'static run::Part,
    hunted: Vec<Stride>,
    quiet: Vec<Stride>,
}

impl Track {
    fn of(k: &mut Kind, part: &'static run::Part) -> Track {
        let mut one = |hunted| Track::round(k, part, hunted);
        Track {
            part,
            hunted: one(true),
            quiet: if part.quiet.is_empty() {
                Vec::new()
            } else {
                one(false)
            },
        }
    }

    /// The second time round, so that it begins as it ends.
    fn round(k: &mut Kind, part: &run::Part, hunted: bool) -> Vec<Stride> {
        let place = Lid {
            under: Surroundings::OPEN.place,
            top: Fx::from_int(crate::underfall::layout::SHELF_TOP),
        };
        let long = run::CYCLE;
        let mut l = Live::EMPTY;
        let gone = if hunted { 0 } else { 1 << part.foe };
        let at = run_flat(part, Hour { now: 0, gone }, V3::ZERO);
        (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        l.brain = k.fresh;
        let mut out = Vec::with_capacity(long as usize);
        for now in 0..2 * long {
            load(k, &l, now, at);
            let choice = scored(
                &mut k.brain,
                &k.actor,
                part,
                Hour { now, gone },
                V3::ZERO,
                &place,
            );
            let share = share_of(choice, &l);
            Brain::act(choice, &mut k.actor);
            k.actor.step_in(&place);
            store(k, &mut l, share, now, at);
            if now >= long {
                out.push(Stride {
                    x: l.x,
                    z: l.z,
                    facing: l.facing,
                    act_a: l.act_a,
                    act_b: l.act_b,
                    share: l.share,
                    act: l.act,
                });
            }
        }
        out
    }

    fn at(&self, hour: Hour) -> &Stride {
        let round = if hour.hunted(self.part) || self.quiet.is_empty() {
            &self.hunted
        } else {
            &self.quiet
        };
        &round[hour.now.rem_euclid(run::CYCLE) as usize]
    }
}

/// Where an animal of the run is asleep this frame, in the world.
fn on_track(kind: usize, hour: Hour, map_origin: V3) -> Option<V3> {
    with_kind(kind, |k| {
        let s = k.track.as_ref()?.at(hour);
        Some(
            V3::new(
                Fx::from_raw(s.x),
                Fx::from_int(crate::underfall::layout::SHELF_TOP),
                Fx::from_raw(s.z),
            )
            .sub(map_origin),
        )
    })
}

/// The share of its top speed a record keeps for what it is about to do.
fn share_of(choice: Choice, l: &Live) -> u16 {
    match choice {
        Choice::Go { share, .. } | Choice::Settle { share, .. } => {
            (share.raw() >> 1).clamp(0, u16::MAX as i32) as u16
        }
        _ => l.share,
    }
}

/// **The walk of an animal of the lid** with no fighter near: toward a point
/// going round its home, a function of the frame alone, so it costs the
/// snapshot nothing. `None` with a fighter near, or if it has no ring.
fn ambled(
    brain: &mut Brain,
    me: &Actor,
    now: i32,
    kind: usize,
    fighters: &[Subject],
    map_origin: V3,
    place: &dyn Place,
) -> Option<Choice> {
    use crate::shelf::open::fauna;
    let h = fauna::row(kind)?;
    let calm = Fx::from_int(fauna::CALM);
    if fighters.iter().any(|f| gap(f.at, me.at) <= calm) {
        return None;
    }
    let turn = Fx::ratio(now.rem_euclid(h.round), h.round);
    let beat = Fx::from_int(h.beat);
    let home = lid_flat(kind, map_origin)?;
    let to = V3::new(
        home.x.add(cos_turns(turn).mul(beat)),
        me.at.y,
        home.z.add(sin_turns(turn).mul(beat)),
    );
    // At the point's own pace a metre behind it, quicker from further back, up
    // to its amble. Never a stop on reaching it: it would catch the point up,
    // stop, and set off again from its first step, every other frame.
    let around = crate::math::turns_to_radians(Fx::ONE)
        .mul(beat)
        .mul(Fx::from_int(crate::TICK_HZ as i32))
        .div(Fx::from_int(h.round));
    // A pace goes as the root of the share it is asked for at
    // (`locomotion::at`), so the share is its square.
    let pace = around
        .mul(gap(to, me.at).min(Fx::from_int(fauna::CALM)))
        .div(me.gait_for(Fx::ONE).speed)
        .min(Fx::ONE);
    Some(brain.amble(
        me,
        to,
        pace.mul(pace).min(Fx::ratio(fauna::AMBLE, 100)),
        place,
    ))
}

/// How far from its position anything a kind is drawn as reaches: its body, or
/// the disc its swarm is spread on.
fn girth_of(l: &Live) -> Fx {
    bound_at(l).max(genome_of(l.kind as usize).mind.swarm.spread)
}

/// How much of its health a creature has lost, in the quarters a rest keeps.
fn lost_of(l: &Live) -> u8 {
    let full = health_of(l.kind as usize).max(1);
    let lost = (full - l.health as i32).clamp(0, full);
    ((lost * 4 + full / 2) / full).clamp(0, 3) as u8
}

/// **Which way a kind faces at rest**, turns: toward where walkers come into
/// its place from ([`homes::WAY_IN`]), up to a twelfth of a turn to either side
/// by its row, so a crowd of them is not on parade. Fixed, so a sleeper and the
/// creature that wakes are one body; and toward the way in because most of them
/// see only ahead: a sleeper with its back to the way never knows who passes.
fn heading(kind: usize, lid: bool, arena: crate::arena::ArenaId) -> Fx {
    // The first hunt's animal looks at the town's valley gate, where its
    // hunter comes from.
    if homes::is_first_hunt_kind(kind) {
        let harrow = crate::harrow::is(arena);
        let (mx, mz) = if harrow {
            homes::HARROW_HUNT_MARK
        } else {
            homes::FIRST_HUNT_MARK
        };
        let (gx, gz) = if harrow {
            homes::HARROW_HUNT_GATE
        } else {
            homes::FIRST_HUNT_GATE
        };
        let (dx, dz) = homes::home(kind);
        let (x, z) = if kind == homes::FIRST_HUNT {
            (mx, mz)
        } else {
            (
                mx + dx - homes::FIRST_HUNT_MARK.0,
                mz + dz - homes::FIRST_HUNT_MARK.1,
            )
        };
        return crate::math::atan2_turns(Fx::from_int(gz - z), Fx::from_int(gx - x));
    }
    let (x, z, wx, wz) = match crate::shelf::open::fauna::home(kind).filter(|_| lid) {
        // On the lid, toward where the climb comes out.
        Some((x, z)) => (x, z, homes::CLIMB_OUT.0, homes::CLIMB_OUT.1),
        None => {
            let (x, z) = homes::home(kind);
            let (wx, wz) = homes::WAY_IN[(kind >= KINDS) as usize];
            (x, z, wx, wz)
        }
    };
    let straight = crate::math::atan2_turns(Fx::from_int(wz - z), Fx::from_int(wx - x));
    // The golden ratio's share of a turn a row, which spreads any run of them.
    let off = super::actor::wrap_half(Fx::from_raw((kind as i32 * 40_503) & 0xFFFF));
    super::actor::wrap_half(straight.add(off.mul(fx(1, 6))))
}

/// Where a kind's home is in the world on the flat, no floor under it: what a
/// distance to it is taken to.
fn home_flat(kind: usize, origin: V3) -> V3 {
    home_flat_in(kind, origin, crate::arena::ArenaId::MOUTH)
}

fn home_flat_in(kind: usize, origin: V3, arena: crate::arena::ArenaId) -> V3 {
    let (x, z) = if homes::is_first_hunt_kind(kind) && crate::harrow::is(arena) {
        let (mx, mz) = homes::HARROW_HUNT_MARK;
        if kind == homes::FIRST_HUNT {
            (mx, mz)
        } else {
            let (dx, dz) = homes::home(kind);
            (
                mx + dx - homes::FIRST_HUNT_MARK.0,
                mz + dz - homes::FIRST_HUNT_MARK.1,
            )
        }
    } else {
        homes::home(kind)
    };
    V3::new(
        Fx::from_int(x).sub(origin.x),
        Fx::ZERO,
        Fx::from_int(z).sub(origin.z),
    )
}

/// **The floor of a creature that lives on the lid**: a [`Terrain`] answers
/// the basin's floor for any point under the roof, so this one answers the
/// lid's: the upper land's, where the map has one (`crate::atlas::Upper`), and
/// else the lid's top, flat. A creature up there falls off nothing: over a hole
/// it is the lid's top still (no home is near one).
///
/// [`Terrain`]: crate::arena::Terrain
struct Lid<'a> {
    under: &'a dyn Place,
    top: Fx,
}

impl Place for Lid<'_> {
    fn floor(&self, at: V3) -> Fx {
        self.upper(at.x, at.z)
            .map_or(self.top, |p| self.under.floor(p))
    }
    fn still(&self, at: V3) -> Fx {
        self.upper(at.x, at.z)
            .map_or(self.top, |p| self.under.still(p))
    }
    fn upper(&self, x: Fx, z: Fx) -> Option<V3> {
        self.under.upper(x, z)
    }
    fn top(&self, x: Fx, z: Fx, ceiling: Fx) -> Fx {
        self.upper(x, z)
            .map_or(self.top, |_| self.under.top(x, z, ceiling))
    }
    fn buried(&self, at: V3) -> bool {
        self.under.buried(at)
    }
    fn water(&self, at: V3) -> Option<Fx> {
        self.under.water(self.upper(at.x, at.z)?)
    }
    fn water_column(&self, at: V3) -> Option<(Fx, Fx)> {
        self.under.water_column(self.upper(at.x, at.z)?)
    }
    fn shot_run(&self, from: V3, dir: V3, budget: Fx) -> Fx {
        self.under.shot_run(from, dir, budget)
    }
    fn shot_cost(&self, a: V3, b: V3) -> Fx {
        self.under.shot_cost(a, b)
    }
    fn roof(&self, _: V3) -> Option<Fx> {
        None
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.under.wall(at, normal, height)
    }
    fn hems(&self, at: V3, reach: Fx, over: Fx, under: Fx, out: &mut [crate::arena::Hem]) -> usize {
        self.under.hems(at, reach, over, under, out)
    }
    fn clear(&self, from: V3, to: V3) -> bool {
        self.under.clear(from, to)
    }
    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        self.under.room(from, dir, reach)
    }
    fn out_of(&self, body: &[super::girth::Disc]) -> super::girth::Out {
        self.under.out_of(body)
    }
    fn touches(&self, body: &[super::girth::Disc]) -> bool {
        self.under.touches(body)
    }
    fn unmoving(&self, at: V3, reach: Fx) -> Option<super::place::Ground> {
        self.under.unmoving(at, reach)
    }
}

/// Where a kind's home is in the world: the map's point, less the origin the
/// world is run from, standing on its floor.
pub fn home_in(kind: usize, origin: V3, place: &dyn Place) -> V3 {
    home_in_arena(kind, origin, place, crate::arena::ArenaId::MOUTH)
}

/// The same home in a named arena. The generator's `Place` view intentionally
/// knows only floor geometry, so arena identity comes from the world caller.
pub fn home_in_arena(
    kind: usize,
    origin: V3,
    place: &dyn Place,
    arena: crate::arena::ArenaId,
) -> V3 {
    let flat = home_flat_in(kind, origin, arena);
    let (x, z) = (flat.x, flat.z);
    // A home is a point of the map with no height of its own: every one is
    // on the lower land.
    V3::new(x, place.floor(crate::atlas::lower_land(x, z)), z)
}

/// The home of the two a creature is at: the lid's, or its own.
fn home_of(
    kind: usize,
    origin: V3,
    place: &dyn Place,
    lid: bool,
    arena: crate::arena::ArenaId,
) -> V3 {
    match lid_flat(kind, origin) {
        Some(at) if lid => {
            let on = Lid {
                under: place,
                top: at.y,
            };
            V3::new(at.x, on.floor(at), at.z)
        }
        _ => home_in_arena(kind, origin, place, arena),
    }
}

/// **Is anybody here on the Underfall's lid?** What the drawing asks, to know
/// which of its two homes a kind is drawn asleep at.
pub fn on_the_lid(w: &crate::state::World) -> bool {
    use crate::underfall::layout::{SHELF_TOP, UPPER_FROM};
    // Flat, the lid is its top; a land up there dips and rolls.
    let from = match crate::atlas::of(w.arena).upper {
        Some(_) => UPPER_FROM,
        None => SHELF_TOP - 2,
    };
    crate::underfall::is(w.arena)
        && w.players[..w.present()]
            .iter()
            .any(|p| p.pos.y.add(w.map_origin().y) > Fx::from_int(from))
}

// ---------------------------------------------------------------------------
// Record <-> body
// ---------------------------------------------------------------------------

fn turn_of(v: i16) -> Fx {
    Fx::from_raw(((v as i64 * 65536) / 127) as i32)
}

fn turn_to(t: Fx) -> i16 {
    ((t.raw() as i64 * 127) / 65536).clamp(-127, 127) as i16
}

/// The brain's glances are centimetres off the creature's home; a point of the
/// world is the map's, so is its home.
fn origin_of(l: &Live, map_origin: V3) -> V3 {
    let kind = l.kind as usize;
    match lid_flat(kind, map_origin) {
        // (One of the run's: the middle of the scene. Where it is meant to be
        // moves, and a glance is kept against a point that does not.)
        Some(at) if up(l) => at,
        _ if l.surface & HARROW_HOME != 0 => {
            home_flat_in(kind, map_origin, crate::arena::ArenaId::YARD)
        }
        _ => home_flat(kind, map_origin),
    }
}

/// **Is this record the lake's beast**: kind 15 down in the Underfall; up on
/// the Shelf's lid it is somebody else. A function of the record alone, so a
/// cold thread and a warm one agree ([`load`] sets the body's flag from it).
pub fn is_beast(l: &Live) -> bool {
    l.kind as usize == homes::BEAST && !up(l)
}

/// Is a fighter on the lake's water (the lake beast is kept awake, and kept
/// in its slot, by anybody there).
fn on_its_lake(fighters: &[Subject], map_origin: V3) -> bool {
    fighters
        .iter()
        .any(|f| !f.fallen && super::beast::lake_has(f.at, map_origin, 30))
}

fn load(k: &mut Kind, l: &Live, now: i32, origin: V3) {
    let a = &mut k.actor;
    // Before anything reads the gait.
    a.beast = is_beast(l);
    a.hurrying = l.alive() && l.brain.pursuit.chase > 0;
    a.at = l.pos();
    a.facing = l.facing();
    a.surface = match l.surface & 3 {
        1 => {
            let t = Fx::from_raw(l.wall as i32);
            Surface::Wall {
                normal: V3::new(cos_turns(t), Fx::ZERO, sin_turns(t)),
            }
        }
        2 => Surface::Roof,
        _ => Surface::Floor,
    };
    a.in_water = l.surface & 0x80 != 0;
    // A thrown body's `roll` is its velocity, not a ball's (`THROWN`), and it
    // stands where it is.
    a.roll = if l.act == THROWN {
        V3::ZERO
    } else {
        V3::new(
            Fx::from_raw(l.roll[0] as i32),
            Fx::ZERO,
            Fx::from_raw(l.roll[1] as i32),
        )
    };
    a.age = l.age;
    // May it go over an edge by its own lunge? Not a herd's, the quarry's, the
    // first hunt's, a swarm's, the run's, or one on a wall or roof.
    let kind = l.kind as usize;
    a.may_fall = l.surface & 3 == 0
        && !is_herd(l)
        && run::part(kind).filter(|_| up(l)).is_none()
        && !homes::is_first_hunt_kind(kind)
        && a.genome.mind.swarm.count == 0;
    a.connected = l.struck != 0;
    a.feeding = if l.alive() && l.act == 0 { l.act_a } else { 0 };
    a.velocity = V3::ZERO;
    a.act = match l.act {
        1 => Act::Go {
            gait: a.gait_for(Fx::from_raw(l.share as i32 * 2)),
            phase: Fx::from_raw(l.act_a as u16 as i32),
            turn: turn_of(l.act_b),
        },
        2 => Act::Under {
            frames: l.act_a as i32,
            turn: turn_of(l.act_b),
        },
        3 => Act::Strike {
            index: l.index as usize,
            frame: l.act_a as i32,
            bearing: Fx::from_raw(l.act_b as i32),
            distance: Fx::from_raw(l.dist),
        },
        _ => Act::Stand,
    };
    // A guard holds its home, and what goes out to eat goes back to it.
    let mind = a.genome.mind;
    let den = (mind.den > Fx::ZERO || mind.flocks_to_the_dead() || mind.leaves_off_to_eat())
        .then_some(origin);
    k.brain.resume(&l.brain, now, origin, den);
    // What it is about, from what is kept, for how deep it swims.
    let full = k.health.max(1);
    let hurt = Fx::ratio(l.health.max(0) as i32, full) < tuning::breed_dive_hurt();
    a.attend(k.brain.believes(now), l.brain.pursuit.chase > 0, hurt);
}

fn store(k: &Kind, l: &mut Live, share: u16, now: i32, origin: V3) {
    let a = &k.actor;
    l.x = a.at.x.raw();
    l.y = a.at.y.raw();
    l.z = a.at.z.raw();
    l.facing = a.facing.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    l.age = a.age;
    let home_frame = l.surface & HARROW_HOME;
    l.surface = home_frame
        | match a.surface {
            Surface::Floor => 0,
            Surface::Wall { normal } => {
                l.wall = (crate::math::atan2_turns(normal.z, normal.x).raw() & 0xFFFF) as u16;
                1
            }
            Surface::Roof => 2,
        }
        | if a.in_water { 0x80 } else { 0 };
    l.roll = [
        a.roll.x.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16,
        a.roll.z.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16,
    ];
    (l.act, l.act_a, l.act_b, l.index, l.dist) = match a.act {
        Act::Stand => (0, 0, 0, 0, 0),
        Act::Go { phase, turn, .. } => {
            l.share = share;
            (1, phase.raw() as u16 as i16, turn_to(turn), 0, 0)
        }
        Act::Under { frames, turn } => (2, frames.min(i16::MAX as i32) as i16, turn_to(turn), 0, 0),
        Act::Strike {
            index,
            frame,
            bearing,
            distance,
        } => (
            3,
            frame.min(i16::MAX as i32) as i16,
            bearing.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16,
            index as u8,
            distance.raw(),
        ),
    };
    if !matches!(a.act, Act::Strike { .. }) {
        l.struck = 0;
    }
    // Kept as of the next frame, which is when it is read back.
    l.brain = k.brain.keep(now + 1, origin);
}

// ---------------------------------------------------------------------------
// The step
// ---------------------------------------------------------------------------

/// **A blow a creature has out this frame**: where it lands, and what it does.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub slot: usize,
    pub kind: u8,
    /// Which move of its kit.
    pub index: u8,
    pub damage: i32,
    /// Outward velocity delivered by the moving body, in metres per second.
    pub shove: Fx,
    /// Which way a charge or a rush is running, flat and unit: what knocks a
    /// body it meets aside out of its lane. Zero for any other blow.
    pub run: V3,
    pub hit: Hit,
}

/// A charge brings the full running body. A falling hoof or chest gets its
/// speed from the distance it drops. Scale the transferred impulse against
/// a fighter's size. A bite and a thrown barb retain their ordinary shove.
fn shove_of(k: &Kind, spec: &MoveSpec) -> Fx {
    use build::MoveKind::*;
    let (length, height) = k.size;
    let size = length.div(tuning::body_height().max(Fx::ONE));
    let fall = || tuning::gravity().abs().mul(height).sqrt();
    let shove = match spec.kind {
        Charge | Rush | Plough => {
            let speed = if spec.kind == Charge && homes::is_first_quarry(&k.actor.genome) {
                tuning::first_charge_speed()
            } else {
                spec.reach
                    .mul(Fx::from_int(crate::TICK_HZ as i32))
                    .div(Fx::from_int(spec.active.max(1)))
            };
            speed.mul(size)
        }
        Stomp => fall().mul(size.sqrt()),
        RearSlam | BellyFlop | SacSlam | Drop | BreachDive => fall().mul(size),
        _ => Fx::ZERO,
    };
    shove.max(tuning::bred_knock())
}

/// **The lane a runner is in**: which way a charge or a rush is going this
/// frame, flat and unit, read off the body the record was loaded into (its
/// root's step), so it is no state of its own. Zero for anything else, and for
/// a runner standing still.
fn run_of(k: &Kind, spec: &MoveSpec) -> V3 {
    use build::MoveKind::*;
    match spec.kind {
        Charge | Rush => {
            let v = V3::new(k.actor.velocity.x, Fx::ZERO, k.actor.velocity.z);
            if v.flat_len() > Fx::ZERO {
                v.normalized()
            } else {
                V3::ZERO
            }
        }
        _ => V3::ZERO,
    }
}

/// Its fighters and what it has to eat, as it senses them: at most eight
/// fighters and a body for each slot.
const SUBJECTS: usize = crate::state::MAX_PLAYERS + LIVE;

/// Does this kind stay on a carcass that has lost its record?
fn seeks_lying(kind: usize) -> bool {
    let mind = genome_of(kind).mind;
    mind.flocks_to_the_dead() || mind.leaves_off_to_eat()
}

/// Is this kind a scavenging swarm ([`super::Mind::flocks_to_the_dead`])?
fn flocks(kind: usize) -> bool {
    genome_of(kind).mind.flocks_to_the_dead()
}

/// **A scavenging swarm draws in over what it is on**, and spreads out again
/// off it, a member's edge no faster than the swarm itself walks. How far in
/// it is drawn is kept in millimetres in [`Live::wall`], which a swarm on the
/// floor has no other use for, so it is no byte of the snapshot
/// ([`swarm_of`] reads it).
fn draw_in(k: &Kind, l: &mut Live, subjects: &[Subject]) {
    if l.surface & 3 != 0 {
        return;
    }
    let mm = |m: Fx| ((m.raw() as i64 * 1000) >> 16).clamp(0, u16::MAX as i64) as u16;
    let on = subjects
        .iter()
        .any(|s| s.fallen && gap(s.at, l.pos()) <= tuning::breed_eat());
    let speed = super::locomotion::at(&k.actor.genome, &k.actor.posture, Fx::ONE).speed;
    let step = mm(speed.mul(crate::DT)).max(1);
    l.wall = if on {
        let most = mm(k.actor.genome.mind.swarm.spread.sub(tuning::breed_eat()));
        l.wall.saturating_add(step).min(most)
    } else {
        l.wall.saturating_sub(step)
    };
}

/// **A stamp's shivering ground**: where, and how wide. A fighter who moves
/// on it is staggered (`breed::stone`).
#[derive(Clone, Copy, Debug)]
pub struct Shiver {
    pub slot: usize,
    pub at: V3,
    pub radius: Fx,
}

/// What a frame of the pool did.
#[derive(Clone, Copy, Debug)]
pub struct Stepped {
    pub blows: [Option<Blow>; LIVE],
    pub shivers: [Option<Shiver>; LIVE],
}

impl Stepped {
    pub const NONE: Stepped = Stepped {
        blows: [None; LIVE],
        shivers: [None; LIVE],
    };
}

/// **Could anybody see a body this wide standing there?** What
/// [`Pool::step`] is handed to ask with: the world's answer is
/// `aim::on_screen`'s, of every fighter, within [`SEEN_FROM`].
pub type Seen<'a> = &'a dyn Fn(V3, Fx) -> bool;

/// What a creature told to go back to its home is told.
#[derive(Clone, Copy, Debug)]
struct Homeward {
    at: V3,
    facing: Fx,
    /// No fighter is within `bred_far` of it: what it remembers of one does
    /// not hold it.
    left: bool,
}

fn graze_period(kind: usize) -> i32 {
    330 + 23 * (kind - homes::FIRST_HUNT) as i32
}

/// Work round a patch of fresh shoots while nobody threatens the herd.
/// Follow the tangent into each stop so there is no turn back to face the
/// road between bites. Stagger both the stops and the pace across the herd.
fn graze(h: &mut Homeward, now: i32, kind: usize) {
    let calf = (kind - homes::FIRST_HUNT) as i32;
    let period = graze_period(kind);
    let patch = [(3, 1), (1, 4), (-3, 2), (-3, -2), (1, -3)];
    let step = (now.div_euclid(period) + calf).rem_euclid(patch.len() as i32) as usize;
    let (x, z) = patch[step];
    let (px, pz) = patch[(step + patch.len() - 1) % patch.len()];
    let scale = if calf == 0 { 1 } else { 2 };
    h.at.x = h.at.x.add(Fx::ratio(x, scale));
    h.at.z = h.at.z.add(Fx::ratio(z, scale));
    h.facing = crate::math::atan2_turns(Fx::from_int(z - pz), Fx::from_int(x - px));
}

impl Pool {
    fn hunt_arena(&self) -> crate::arena::ArenaId {
        if self.first_hunt.at_harrowgate() {
            crate::arena::ArenaId::YARD
        } else {
            crate::arena::ArenaId::MOUTH
        }
    }
    /// **One frame of every creature**: wake and rest them, then let each
    /// sense, decide, move and throw. `fighters` are those in the fight, alive
    /// (their `at` is where they stand); `map_origin` is the world's, so a
    /// creature's home is the table's map point in the world's coordinates.
    // The frame's inputs, borrowed apart from the world that owns this pool.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        now: i32,
        fighters: &[Subject],
        place: &dyn Place,
        map_origin: V3,
        kinds: std::ops::Range<usize>,
        seen: Seen,
        pull: &crate::irons::CartPull,
    ) -> Stepped {
        let mut out = Stepped::NONE;
        if !self.on {
            return out;
        }
        // Who wakes and who rests is settled on the bodies as they were left.
        let left = self.hour(now.wrapping_sub(1));
        self.lie(now, fighters);
        // **An unseen sweep does not strand a fight**: every `BredSweptReturn`
        // frames of the pool's clock (10 s) those swept away wake afresh at
        // home, fighter by or not, so one is gone for at most that long.
        if self.swept != 0 && now.rem_euclid(tuning::bred_swept_return()) == 0 {
            self.swept = 0;
        }
        let hour = self.hour(now);
        let homeward = self.tend(now, left, fighters, place, map_origin, kinds, seen);
        if !self.live.iter().any(Live::alive) {
            return out;
        }
        let alarm = flight::Alarm::hear(self, now, map_origin, place);
        // What they sense: the fighters, and the fallen of their own.
        let mut subjects = [Subject::standing(V3::ZERO, V3::ZERO); SUBJECTS];
        let mut n = 0;
        for f in fighters.iter().take(crate::state::MAX_PLAYERS) {
            subjects[n] = *f;
            n += 1;
        }
        let fallen = |l: &&Live| l.here() && l.health <= 0 && !quarry::is(l);
        for l in self.live.iter().filter(fallen) {
            let size = size_of(l.kind as usize).0;
            subjects[n] = Subject::carcass(l.pos(), size);
            n += 1;
        }
        // The carcasses with no record left: what goes to the dead is still
        // on them ([`Pool::lying`]).
        let lying = self
            .live
            .iter()
            .any(|l| l.alive() && seeks_lying(l.kind as usize))
            .then(|| self.lying(map_origin));
        for slot in 0..LIVE {
            let l = &mut self.live[slot];
            if !l.alive() {
                continue;
            }
            if quarry::is(l) {
                let mut at = [(0, V3::ZERO); crate::state::MAX_PLAYERS];
                let n = fighters.len().min(at.len());
                for (a, f) in at.iter_mut().zip(fighters) {
                    *a = (f.seat, f.at);
                }
                let lines = quarry::Lines::of(pull, slot);
                let still = |v| place.still(v);
                let rise = |v| place.floor(v).sub(place.still(v));
                out.blows[slot] = quarry::step(l, &at[..n], lines, map_origin, still, rise).map(
                    |(hit, damage)| Blow {
                        slot,
                        kind: l.kind,
                        index: 0,
                        damage,
                        shove: tuning::bred_knock(),
                        run: V3::ZERO,
                        hit,
                    },
                );
                continue;
            }
            let kind = l.kind as usize;
            let part = run::part(kind).filter(|_| up(l));
            let origin = origin_of(l, map_origin);
            let lid = lid_of(l, place);
            let place: &dyn Place = match &lid {
                Some(lid) => lid,
                None => place,
            };
            // Thrown: no brain and no moves, the floor and the air alone.
            if l.act == THROWN {
                if tumble(l, place) {
                    // Into water it cannot stand in: gone from the fight. With
                    // a fighter by, it is beaten: the kill is the fighters'
                    // (no carcass: the water has it). With none, it is gone
                    // for as long as a fighter stays by its home.
                    let kind = l.kind as usize;
                    let at = l.pos();
                    *l = Live::EMPTY;
                    let watched = fighters.iter().any(|f| gap(f.at, at) <= tuning::bred_far());
                    if watched {
                        self.beaten(kind);
                    } else {
                        self.swept |= swept_bit(kind);
                    }
                }
                continue;
            }
            let around = Surroundings { place, mates: &[] };
            // What this one has to sense: what goes to the dead, also the
            // nearest of the carcasses that have no record.
            let mut mine = [Subject::standing(V3::ZERO, V3::ZERO); SUBJECTS + 1];
            mine[..n].copy_from_slice(&subjects[..n]);
            let mut n = n;
            if seeks_lying(kind)
                && let Some(c) = lying
                    .iter()
                    .flatten()
                    .flatten()
                    .min_by_key(|c| gap(c.pos(), l.pos()).raw())
            {
                mine[n] = Subject::carcass(c.pos(), size_of(c.kind as usize).0);
                n += 1;
            }
            // **The lake's beast** goes for a swimmer, and for nobody on land.
            let beast = is_beast(l);
            if beast {
                n = super::beast::sees(&mut mine[..n], place);
            }
            let subjects = &mine[..n];
            let nearest = fighters
                .iter()
                .map(|f| crate::math::wide_flat_dist(f.at, l.pos()))
                .min();
            let top = if kind == homes::FIRST_HUNT {
                health_of(kind)
            } else {
                1
            };
            let flight = alarm.flight(l, origin, fighters);
            let stunned = l.stun > 0;
            if stunned {
                // A flinch: the windup in hand is lost, and it stands.
                l.stun -= 1;
                l.grace = l.grace.max(if l.stun == 0 {
                    tuning::bred_flinch_grace().clamp(0, u8::MAX as i32) as u8
                } else {
                    0
                });
                l.act = 0;
                l.index = 0;
                l.struck = 0;
            } else {
                l.grace = l.grace.saturating_sub(1);
            }
            out.blows[slot] = with_kind(kind, |k| {
                load(k, l, now, origin);
                k.brain
                    .mild(lid.is_some() && kind == crate::shelf::open::fauna::MILD);
                let herd = super::herd::is(kind, lid.is_some());
                let minds = if herd && !stunned {
                    super::herd::does(&mut k.brain, &k.actor, l.dist, fighters, place)
                } else {
                    None
                };
                if let Some(p) = part {
                    k.brain.anchor_at(run_flat(p, hour, map_origin));
                }
                if beast && subjects.is_empty() {
                    // **Nobody swimming**: what it was after is gone.
                    k.brain.lose_track();
                }
                k.brain.notice(now, &k.actor, subjects, &around);
                let by_it = fighters
                    .iter()
                    .filter(|f| gap(f.at, k.actor.at) <= run::by_it())
                    .min_by_key(|f| gap(f.at, k.actor.at).raw());
                if let (Some(_), Some(f)) = (part.filter(|p| p.minds), by_it) {
                    k.brain.minds(now, f);
                }
                // **One of the run's keeps its score** while nothing has it
                // and no fighter is by it. With one by it, it thinks, and
                // what it makes of him is what it does; if that is nothing
                // (he has not been noticed), or it has given him up, it goes on.
                let alone =
                    part.is_some() && !k.brain.engaged() && !k.brain.cooling() && by_it.is_none();
                let mut called = false;
                let own = if let Some(does) = minds {
                    does
                } else if stunned || alone {
                    Choice::Stand
                } else if beast
                    && let Some(way) =
                        super::beast::detour(&mut k.brain, &k.actor, map_origin, subjects, place)
                {
                    // **The lake's beast** goes round by its loop to a swimmer
                    // it cannot swim straight at.
                    way
                } else if let Some(threat) = flight.and_then(|n| n.him) {
                    k.brain.amble(&k.actor, l.pos().sub(threat), Fx::ONE, place)
                } else if homeward[slot].is_none() && flight::grazer(l) {
                    // Once clear, watch instead of closing like the teacher.
                    fighters
                        .iter()
                        .min_by_key(|f| gap(l.pos(), f.at))
                        .map_or(Choice::Stand, |f| {
                            let to = f.at.sub(l.pos());
                            super::herd::faces(
                                &k.actor,
                                crate::math::wide_normalized(V3::new(to.x, Fx::ZERO, to.z)),
                            )
                        })
                } else {
                    let roused = (l.kind as usize == homes::FIRST_HUNT)
                        .then(|| {
                            k.brain
                                .rouse(&k.actor, now, i32::from(l.health), top, nearest)
                        })
                        .flatten();
                    let choice = match roused {
                        Some(c) => c,
                        None => k.brain.think_in(&k.actor, now, &around),
                    };
                    let lies = homeward[slot].and_then(|mut h| {
                        if h.left && l.surface & HARROW_HOME != 0 {
                            graze(&mut h, now, l.kind as usize);
                        }
                        k.brain
                            .lie_down(&k.actor, now, h.at, h.facing, h.left, place)
                    });
                    called = lies.is_some();
                    lies.unwrap_or(choice)
                };
                // (Wanted back at rest, that is where it rests.)
                let choice = match (part, own) {
                    (Some(p), _)
                        if !stunned
                            && (called
                                || !k.brain.engaged()
                                    && (k.brain.cooling()
                                        || matches!(own, Choice::Hold | Choice::Stand))) =>
                    {
                        scored(&mut k.brain, &k.actor, p, hour, map_origin, place)
                    }
                    _ => own,
                };
                // One of the lid's with nobody about walks its ring.
                let choice = match choice {
                    Choice::Hold | Choice::Stand
                        if !stunned
                            && lid.is_some()
                            && k.actor.idle()
                            && minds.is_none()
                            && homeward[slot].is_none() =>
                    {
                        ambled(
                            &mut k.brain,
                            &k.actor,
                            now,
                            kind,
                            fighters,
                            map_origin,
                            place,
                        )
                        .unwrap_or(choice)
                    }
                    _ => choice,
                };
                // **The lake's beast** with nobody to go for cruises its ring,
                // back out of the water, where it can be seen from the shore.
                let choice = match choice {
                    Choice::Hold | Choice::Stand
                        if beast
                            && !stunned
                            && k.actor.idle()
                            && !k.brain.engaged()
                            && homeward[slot].is_none() =>
                    {
                        super::beast::cruise(&mut k.brain, &k.actor, map_origin, place)
                    }
                    _ => choice,
                };
                let share = share_of(choice, l);
                Brain::act(choice, &mut k.actor);
                if flight.is_some() && !stunned {
                    // Double-time footfalls. Both half strides settle on
                    // the ground and cost turn and phase, but only one
                    // frame elapses for breathing and alertness.
                    k.actor.step_in(place);
                    k.actor.age = l.age;
                }
                k.actor.step_in(place);
                // A stamp's ground shivers through its windup, and the
                // fighters it has staggered are forgotten the frame the
                // slab comes up, so one at its centre is still hit.
                out.shivers[slot] =
                    stone::shiver(&k.actor).map(|(at, radius)| Shiver { slot, at, radius });
                if stone::erupting_now(&k.actor) {
                    l.struck = 0;
                }
                let blow = match k.actor.striking() {
                    Some((spec, frame, _))
                        if strike::beat(&spec, frame) == Beat::Strike
                            || stone::blowing(&k.actor, place) =>
                    {
                        let hit = k.actor.hit_in(place);
                        (hit.count > 0).then_some(Blow {
                            slot,
                            kind: l.kind,
                            index: l.index,
                            damage: if beast {
                                Fx::from_int(stone::damage_of(&k.actor, &spec))
                                    .mul(tuning::beast_bite())
                                    .to_int()
                            } else {
                                stone::damage_of(&k.actor, &spec)
                            },
                            shove: shove_of(k, &spec),
                            // **Only the first hunt's animal knocks a body aside, for
                            // now** (2027-01-02): the same rule for every bred Charge or
                            // Rush threw a walker into the Underfall's lake by the ambusher
                            // (`underfall_water`, `underfall_land`); an aside throw does not
                            // know where the ground is. A design call, for the coordinator.
                            run: if usize::from(l.kind) == homes::FIRST_HUNT {
                                run_of(k, &spec)
                            } else {
                                V3::ZERO
                            },
                            hit,
                        })
                    }
                    _ => None,
                };
                let note = l.dist;
                store(k, l, share, now, origin);
                if l.surface & HARROW_HOME != 0
                    && l.act == 0
                    && called
                    && homeward[slot].is_some_and(|h| h.left)
                {
                    // Raise the muzzle before the next step. On an
                    // interruption the live reaction takes over at once.
                    let period = graze_period(l.kind as usize);
                    let left = period - now.rem_euclid(period);
                    let phase = k.actor.feeding % 108;
                    l.act_a = if left <= 32 {
                        let depth = phase.min(108 - phase).min(32);
                        depth.min((left - 1) as i16)
                    } else {
                        phase + 1
                    };
                }
                if k.actor.genome.mind.flocks_to_the_dead() {
                    draw_in(k, l, subjects);
                }
                if herd {
                    l.dist = super::herd::noted(note, l.pos(), fighters);
                } else if let Some(mut run) = flight {
                    if !stunned {
                        run.clock -= 1;
                    }
                    if run.clock > 0 {
                        l.dist = run.bits();
                    }
                }
                // **Over an edge it falls** (`Actor::fell`): a thrown animal
                // from where its body went over, at the speed it was going.
                if let Some(from) = k.actor.fell
                    && l.alive()
                    && !herd
                    && part.is_none()
                    && l.surface & 3 == 0
                    && !quarry::is(l)
                    && !homes::is_first_hunt_kind(kind)
                    && k.actor.genome.mind.swarm.count == 0
                {
                    let run =
                        super::locomotion::at(&k.actor.genome, &k.actor.posture, Fx::ONE).speed;
                    fall_from(l, from, k.actor.velocity, run);
                }
                // The blow knows which move: stored just above.
                blow.map(|b| Blow {
                    index: l.index,
                    ..b
                })
            });
        }
        out
    }

    /// **The dead lie**: their clocks run ([`Live::died`]), and on the first
    /// frame which way they were knocked is settled.
    fn lie(&mut self, now: i32, fighters: &[Subject]) {
        if now.rem_euclid(run::CYCLE) == 0 {
            for p in &run::CAST {
                if self.slain >> p.foe & 1 != 0 {
                    self.set_wound(p.foe, 1);
                }
            }
        }
        for l in self.live.iter_mut().filter(|l| l.here() && l.health <= 0) {
            if quarry::is(l) {
                // Its clock is its own: how far it has sunk to the ground.
                l.act_a = (l.act_a + 1).min(LAIN as i16);
                continue;
            }
            if l.act_a == 0 {
                let at = l.pos();
                let from = fighters
                    .iter()
                    .map(|f| f.at)
                    .min_by_key(|f| gap(*f, at).raw())
                    .unwrap_or(at);
                let way = crate::math::atan2_turns(at.z.sub(from.z), at.x.sub(from.x));
                l.act_b = crate::math::wrap_turns(way).raw().clamp(-32768, 32767) as i16;
                // Where they had scattered to goes where nothing is read of one
                // lying on a floor.
                if super::herd::is(l.kind as usize, up(l)) {
                    (l.share, l.wall) = (l.dist as u16, (l.dist >> 16) as u16);
                }
                l.dist = now;
            }
            l.act_a = (l.act_a + 1).min(LAIN as i16);
        }
    }

    /// **Wake and rest**: from the fighters' places, what they can see and this
    /// table alone.
    ///
    /// **The four nearest are the ones awake** (round 4: forty kinds, four
    /// slots). A sleeper whose home a fighter has come within `bred_near`
    /// of is a candidate; the nearest candidate to any fighter takes a free
    /// slot, and with none free it takes the place of whichever awake one is
    /// **farthest from a fighter** and may be put back unseen
    /// ([`Pool::may_rest`]), if the candidate's home is nearer than that. A
    /// carcass goes first: one nobody sees before any living one, and one that
    /// is seen last of all, so the dead never keep a sleeper from waking. Each
    /// swap lowers the sum of the awake ones' distances, so it ends, and a
    /// frame has at most `LIVE` of them. Ties go to the lower row.
    ///
    /// Returns who is wanted back at rest and could not be put there: they
    /// walk home, if they have nobody to fight.
    #[allow(clippy::too_many_arguments)] // the pool's one pass over the world: the frame, the hour, who and where
    fn tend(
        &mut self,
        now: i32,
        hour: Hour,
        fighters: &[Subject],
        place: &dyn Place,
        map_origin: V3,
        kinds: std::ops::Range<usize>,
        seen: Seen,
    ) -> [Option<Homeward>; LIVE] {
        let arena = self.hunt_arena();
        // Wake before the crest exposes the pasture. Beyond it the herd
        // still sleeps well short of the camp and practice grounds.
        let (near, far) = if crate::harrow::is(arena) {
            let near = tuning::pasture_wake();
            (near, tuning::pasture_sleep().max(near))
        } else {
            (tuning::bred_near(), tuning::bred_far())
        };
        let mut homeward = [None; LIVE];
        let send = |l: &Live, left: bool| {
            let kind = l.kind as usize;
            l.alive().then(|| Homeward {
                at: home_of(kind, map_origin, place, up(l), arena),
                facing: heading(kind, up(l), arena),
                left,
            })
        };
        // Rest those every fighter has left, wounds kept.
        for (slot, home) in homeward.iter_mut().enumerate() {
            let l = self.live[slot];
            let far = match lid_home(l.kind as usize, hour, map_origin) {
                Some((_, seen)) if up(&l) => far.mul(seen),
                _ => far,
            };
            // **The first hunt's animal mends slowly once it is left, and is
            // whole only when the hunters have truly gone** (the owner's
            // Dark Souls lean, 2027-01-02): nobody within `first_hunt_left`
            // of its mark is only *away*, and it regains `first_mend_hp` a
            // second; nobody within `first_reset_far` of it (the camp is
            // beyond that, so a seat stood up at the road too) and it is
            // whole, so that one knocked out meets it fresh. It walks home,
            // and rests like any other once it is far behind.
            if homes::is_first_hunt_kind(l.kind as usize) && l.alive() {
                let mark = home_flat_in(homes::FIRST_HUNT, map_origin, self.hunt_arena());
                let reach = tuning::first_hunt_left();
                // (Nor while one is still within its leash of it: a fight
                // drawn off its mark is a fight.)
                let at = l.pos();
                let by = tuning::first_hunt_leash();
                if !fighters.iter().any(|f| {
                    crate::math::wide_flat_dist(f.at, mark) <= reach
                        || crate::math::wide_flat_dist(f.at, at) <= by
                }) {
                    // A fresh bout resets the chase as well as health. A
                    // hunter downed here can walk back immediately.
                    self.live[slot].brain.pursuit = crate::pursuit::Pursuit::NONE;
                    let full = health_of(l.kind as usize) as i16;
                    let gone = !fighters.iter().any(|f| {
                        crate::math::wide_flat_dist(f.at, mark) <= tuning::first_reset_far()
                    });
                    self.live[slot].health = if gone {
                        full
                    } else if now % super::locomotion::FPS == 0 {
                        (l.health as i32 + tuning::first_mend_hp()).min(full as i32) as i16
                    } else {
                        l.health
                    };
                    *home = send(&self.live[slot], true);
                } else if l.kind as usize == homes::FIRST_HUNT && !l.brain.pursuit.chasing() {
                    // A returning hunter can be close behind the retreat.
                    // Finish settling towards the gate even then. Seeing a
                    // target or being struck still interrupts this walk.
                    *home = send(&l, false);
                }
            }
            // (The lake's beast is kept awake by anybody on its lake.)
            let kept = if is_beast(&l) {
                on_its_lake(fighters, map_origin)
            } else {
                fighters.iter().any(|f| gap(f.at, l.pos()) <= far)
            };
            if !l.here() || quarry::is(&l) || kept {
                continue;
            }
            if self.may_rest(slot, hour, place, map_origin, seen) {
                self.rest(slot, map_origin, fighters, seen);
            } else {
                *home = send(&l, true);
            }
        }
        // **Those swept away come back to their homes** once every fighter
        // has left them, as the awake are rested: they wake there afresh.
        // (The place's own rows, and not a swarm's, which is never swept and
        // shares its bit with the row thirty-two on.)
        for kind in kinds.clone() {
            if self.swept & swept_bit(kind) == 0 || is_swarm(kind) {
                continue;
            }
            let near_home = |at: V3| fighters.iter().any(|f| gap(f.at, at) <= far);
            let here = near_home(home_flat_in(kind, map_origin, arena))
                || lid_home(kind, hour, map_origin).is_some_and(|(at, seen)| {
                    fighters.iter().any(|f| gap(f.at, at) <= far.mul(seen))
                });
            if !here {
                self.swept &= !swept_bit(kind);
            }
        }
        // Which sleepers a fighter is within reach of, and how far the nearest
        // fighter is from each: once a frame (a swap changes who is awake, not
        // where a home is). A home that is further than `near` along either
        // axis is out before it costs a square root.
        let mut reach: [Option<(Fx, bool)>; DERIVED] = [None; DERIVED];
        for (kind, r) in reach.iter_mut().enumerate() {
            let here = kinds.contains(&kind)
                || (homes::is_first_hunt_kind(kind) && self.first_hunt != FirstHunt::Off);
            if !here
                || self.is_slain(kind)
                || (kind < ALL && self.swept & swept_bit(kind) != 0)
                || (kind < KINDS && RELICTS >> kind & 1 != 0)
            {
                continue;
            }
            let both = [
                Some((
                    home_flat_in(kind, map_origin, self.hunt_arena()),
                    near,
                    false,
                )),
                lid_home(kind, hour, map_origin).map(|(at, seen)| (at, near.mul(seen), true)),
            ];
            for (flat, near, lid) in both.into_iter().flatten() {
                // **The lake's beast** wakes for anybody on its lake, the
                // nearest taken as far as its loop's place this frame.
                if kind == homes::BEAST && !lid {
                    let (x, z) = super::beast::on_loop_at(hour.now);
                    let at = super::beast::world_of((x, z), Fx::ZERO, map_origin);
                    for f in fighters {
                        let d = gap(f.at, at);
                        if !f.fallen
                            && super::beast::lake_has(f.at, map_origin, 0)
                            && r.is_none_or(|(b, _)| d < b)
                        {
                            *r = Some((d, false));
                        }
                    }
                    continue;
                }
                for f in fighters {
                    if f.at.x.sub(flat.x).abs() > near || f.at.z.sub(flat.z).abs() > near {
                        continue;
                    }
                    let d = gap(f.at, flat);
                    if d <= near && r.is_none_or(|(b, _)| d < b) {
                        *r = Some((d, lid));
                    }
                }
            }
        }
        // Wake those a fighter has come to, the nearest to one first.
        for _ in 0..2 * LIVE {
            let mut best: Option<(Fx, usize, bool)> = None;
            for (kind, r) in reach.iter().enumerate() {
                let Some((d, lid)) = *r else { continue };
                if self.slot_of(kind).is_some() {
                    continue;
                }
                if best.is_none_or(|(b, _, _)| d < b) {
                    best = Some((d, kind, lid));
                }
            }
            let Some((d, kind, lid)) = best else {
                break;
            };
            let slot = match self.live.iter().position(|l| !l.here()) {
                Some(slot) => slot,
                None => {
                    // Full: of the awake ones further off than the newcomer,
                    // the farthest that nobody would see go.
                    let mut goes: Option<((u8, i32, u8), usize)> = None;
                    let mut wanted: Option<((i32, u8), usize)> = None;
                    for (slot, l) in self.live.iter().enumerate() {
                        let away = fighters
                            .iter()
                            .map(|f| gap(f.at, l.pos()))
                            .min_by_key(|d| d.raw())
                            .unwrap_or(Fx::ZERO);
                        // **The lake's beast is never the one sent to rest** while
                        // it is alive and anybody is on its lake: a beast
                        // detouring toward a far swimmer is the farthest thing from
                        // every fighter and unseen, and resting it would wake it
                        // again on its loop, a teleport that drops the chase.
                        if quarry::is(l)
                            || is_beast(l) && l.alive() && on_its_lake(fighters, map_origin)
                            || l.alive() && d.add(NEARER_BY) >= away
                        {
                            continue;
                        }
                        let rank = match (
                            l.alive(),
                            self.may_rest(slot, hour, place, map_origin, seen),
                        ) {
                            (false, true) => 2,
                            (true, true) => 1,
                            // In sight, and there is room for it to lie on.
                            (false, false)
                                if self.cleared(slot, map_origin, fighters, seen).is_some() =>
                            {
                                0
                            }
                            // It keeps its record, and so its place.
                            (false, false) => continue,
                            (true, false) => {
                                let key = (away.raw(), l.kind);
                                if wanted.is_none_or(|(k, _)| key > k) {
                                    wanted = Some((key, slot));
                                }
                                continue;
                            }
                        };
                        let key = (rank, away.raw(), l.kind);
                        if goes.is_none_or(|(k, _)| key > k) {
                            goes = Some((key, slot));
                        }
                    }
                    let Some((_, slot)) = goes else {
                        // Nobody may go: the newcomer stays the resting body
                        // it is, and the farthest starts for home.
                        if let Some((_, slot)) = wanted
                            && homeward[slot].is_none()
                        {
                            homeward[slot] = send(&self.live[slot], false);
                        }
                        break;
                    };
                    slot
                }
            };
            // It wakes as it lay, with the wounds it went to rest with; the
            // one it takes the place of goes back to rest with its.
            self.rest(slot, map_origin, fighters, seen);
            homeward[slot] = None;
            let wound = self.wound_of(kind);
            self.live[slot] = born(kind, hour, map_origin, place, arena, wound, lid);
        }
        homeward
    }

    /// **A small animal thrown by a heavy blow**: the fighter's fall
    /// (`state::impact`) for a body shorter than a fighter. `from` is where the
    /// blow came from, `shove` and `lift` its knockback and launch (m/s) and
    /// `hitstun` its frames. The weight is the animal's height over a fighter's
    /// (at least `BredThrownWeightMin`), the threshold the fighter's own; a tall
    /// animal, the quarry, a swarm, a herd, the first hunt's, one asleep, dead,
    /// under the floor, on a wall or in the water, or already thrown, is not.
    /// The fall costs time, not health. Whether it was thrown.
    pub fn throw(&mut self, slot: usize, from: V3, shove: Fx, lift: Fx, hitstun: u16) -> bool {
        let l = &mut self.live[slot];
        let kind = l.kind as usize;
        if !l.alive()
            || l.act == THROWN
            || l.act == 2
            || l.surface & 0x83 != 0
            || shove < Fx::ZERO
            || lift < Fx::ZERO
            || quarry::is(l)
            || homes::is_first_hunt_kind(kind)
            || swarm_of(l).is_some()
            || is_herd(l)
        {
            return false;
        }
        let height = size_of(kind).1;
        if height >= tuning::body_height() {
            return false;
        }
        // The vermin at the weight floor are thrown by anything that clears
        // it; every kind above the floor is as many times tougher as the
        // Oven says, so a thrust does not floor a fighting animal.
        let share = height.div(tuning::body_height().max(Fx::ONE));
        let weight = if share > tuning::bred_thrown_weight_min() {
            share.mul(tuning::bred_thrown_toughness())
        } else {
            tuning::bred_thrown_weight_min()
        };
        let Some(strength) =
            crate::state::impact::thrown_strength(shove.max(lift), hitstun, weight)
        else {
            return false;
        };
        let strength = strength.min(63);
        let (push, rise) = crate::state::impact::thrown_launch(strength, shove, lift);
        let away = l.pos().sub(from);
        let flat = V3::new(away.x, Fx::ZERO, away.z);
        let dir = if flat.flat_len() > Fx::ZERO {
            crate::math::wide_normalized(flat)
        } else {
            V3::ZERO
        };
        l.act = THROWN;
        l.index = strength << 2 | TOSS_AIR;
        l.act_a = 0;
        l.act_b = crate::math::atan2_turns(dir.z, dir.x)
            .raw()
            .clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        l.roll = [pack_speed(dir.x.mul(push)), pack_speed(dir.z.mul(push))];
        l.wall = pack_speed(rise) as u16;
        // Whatever it was doing is lost with its feet.
        l.stun = 0;
        l.struck = 0;
        true
    }

    /// Hurt a creature; the one that dies stays dead. What was taken.
    pub fn hurt(&mut self, slot: usize, damage: i32) -> i32 {
        let at = self.live[slot].pos();
        self.hurt_at(slot, damage, at)
    }

    /// **Lever the quarry's cracked plate at `point` open** by `share` of the
    /// way, as [`quarry::Tail::open_plate`] does. Nothing on anything else.
    pub(crate) fn pry(&mut self, slot: usize, point: V3, share: Fx) {
        let l = &mut self.live[slot];
        if !l.alive() || !quarry::is(l) {
            return;
        }
        let n = quarry::piece_at(l, point);
        let mut tail = quarry::Tail::of(l);
        if tail.open_plate(n, share) {
            tail.keep(l);
        }
    }

    /// [`Pool::hurt`] by a blow that met it at `point`: which of the quarry's
    /// plates it is on. Every other animal is one health, wherever it is hit.
    pub fn hurt_at(&mut self, slot: usize, damage: i32, point: V3) -> i32 {
        self.damage_at(slot, damage, point, false)
    }

    /// The landed blow has paid for these marks already. They pass
    /// through the guard but still count for death and hunt completion.
    pub(crate) fn cash_in(&mut self, slot: usize, damage: i32) -> i32 {
        self.damage_at(slot, damage, self.live[slot].pos(), true)
    }

    /// **A kind is beaten**: what every kill records, whoever did it and
    /// whether or not a carcass is left: the kind's slain bit (the first
    /// hunt's and its small ones have their own), and the run's foe its
    /// wound. It does not wake again until the pool is forgotten
    /// ([`Pool::forget`]). The one place a kill is written.
    fn beaten(&mut self, kind: usize) {
        if kind == homes::FIRST_HUNT {
            self.first_hunt = if self.first_hunt == FirstHunt::HarrowLaid {
                FirstHunt::HarrowWon
            } else {
                FirstHunt::Won
            };
        } else if let Some(i) = homes::first_small_index(kind) {
            self.first_small |= 1 << i;
        } else {
            self.slain |= 1u64 << kind;
            if run::FOES >> kind & 1 != 0 {
                self.set_wound(kind, 0);
            }
        }
    }

    fn damage_at(&mut self, slot: usize, damage: i32, point: V3, internal: bool) -> i32 {
        let l = &mut self.live[slot];
        if !l.alive() {
            return 0;
        }
        if quarry::is(l) {
            return quarry::hurt(l, damage, point);
        }
        let damage = if super::herd::is(l.kind as usize, up(l)) {
            super::herd::worth(l.dist, damage)
        } else {
            damage
        };
        // Resting plates, braced plates and the exposed recovery. The
        // strike latch and marks still register a positive blow even if
        // the braced share would round a small attack down to nothing.
        let damage = if !internal && l.kind as usize == homes::FIRST_HUNT {
            if open(l) {
                // **The window where more damage is dealt** (the owner,
                // 2027-01-02): a blow in the recovery of its own move is worth
                // more, and none is ever turned away.
                damage * tuning::first_opening_bonus() / 100
            } else {
                let share = if l.act == 3 {
                    tuning::first_brace_share()
                } else {
                    tuning::first_guard_share()
                };
                let scaled = Fx::from_int(damage).mul(share).to_int();
                scaled.max(i32::from(l.act == 3 && damage > 0 && share > Fx::ZERO))
            }
        } else {
            damage
        };
        let dealt = damage.clamp(0, l.health as i32);
        l.health -= dealt as i16;
        if l.health <= 0 {
            let kind = l.kind as usize;
            self.beaten(kind);
            let l = &mut self.live[slot];
            // Where it died: a rush had carried it on from its record's place.
            let at = stands(l);
            (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
            l.act = 0;
            l.index = 0;
            l.stun = 0;
            // The death clock, and the way it falls ([`Live::died`]).
            l.act_a = 0;
            l.act_b = 0;
        } else {
            if dealt > 0 {
                l.brain.strike();
                if super::herd::is(l.kind as usize, up(l)) {
                    l.dist = super::herd::struck(l.dist);
                }
            }
            self.flinch(slot, dealt);
        }
        dealt
    }

    /// **A flinch**: a hit that is worth enough of its health holds a creature
    /// for `base` frames and a share of `scale` for how much of it the blow
    /// was, at most `max`, and loses it any windup it was in -- but not a
    /// blow it has begun to throw (the active frames and what follows stand,
    /// as a species' flinch does not interrupt a live hitbox), and not twice
    /// within `grace` of the last. A tell is as long as it was drawn: this
    /// takes a move away, it never shortens one (M1).
    fn flinch(&mut self, slot: usize, dealt: i32) {
        let l = &mut self.live[slot];
        if l.act == THROWN || l.stun > 0 || l.grace > 0 || dealt <= 0 || l.brain.steady() {
            return;
        }
        let full = health_of(l.kind as usize).max(1);
        let share = Fx::ratio(dealt, full);
        if share.raw() < tuning::bred_flinch_least().raw() {
            return;
        }
        let kind = usize::from(l.kind);
        let mut answer = kind == homes::FIRST_HUNT;
        if l.act == 3 {
            let spec = with_kind(kind, |k| {
                k.actor
                    .kit
                    .get(l.index as usize)
                    .copied()
                    .flatten()
                    .map(|(s, _)| s)
            });
            if let Some(spec) = spec {
                if strike::beat(&spec, l.act_a as i32) != Beat::Windup {
                    return;
                }
                // The heavy forefoot can plant again after a flinch.
                answer |= kind < KINDS && spec.kind == build::MoveKind::Stomp && !up(l);
            }
        }
        let frames = tuning::bred_flinch_base()
            + share
                .mul(Fx::from_int(tuning::bred_flinch_scale()))
                .to_int();
        l.stun = frames
            .clamp(0, tuning::bred_flinch_max())
            .clamp(0, u8::MAX as i32) as u8;
        if l.stun > 0 && l.act == 3 && answer {
            // Interrupting a windup wins the flinch. Keeping the discarded
            // attack's recovery as well let repeated light swings interrupt
            // every fresh tell. Spend those frames as grace instead. The
            // next attack has to show its own warning from the beginning.
            l.grace = l.brain.rest.min(u16::from(u8::MAX)) as u8;
            l.brain.rest = 0;
        }
    }
}

/// A fresh creature at its home, facing the way it rests ([`heading`]): **a
/// clinger on the face of the cliff it hangs from** (`homes::perch`), high
/// above where a fighter walks at its foot, and everything else on its floor or
/// at its depth in the water. It is **where its first step would settle it**,
/// so what is drawn of a sleeper is what wakes.
/// One of the run's is on its [`Track`], in whatever stride it has got to.
fn born(
    kind: usize,
    hour: Hour,
    map_origin: V3,
    place: &dyn Place,
    arena: crate::arena::ArenaId,
    wound: u8,
    lid: bool,
) -> Live {
    let left = |k: &Kind| (k.health - k.health * wound as i32 / 4).max(1) as i16;
    let on_lid = Lid {
        under: place,
        top: Fx::from_int(crate::underfall::layout::SHELF_TOP).sub(map_origin.y),
    };
    if lid && let Some(at) = on_track(kind, hour, map_origin) {
        return with_kind(kind, |k| {
            let mut l = Live::EMPTY;
            l.kind = kind as u8;
            (l.x, l.y, l.z) = (at.x.raw(), on_lid.floor(at).raw(), at.z.raw());
            if let Some(track) = &k.track {
                let s = track.at(hour);
                l.facing = s.facing;
                (l.act, l.act_a, l.act_b, l.share) = (s.act, s.act_a, s.act_b, s.share);
            }
            l.age = hour.now;
            l.health = left(k);
            l.brain = k.fresh;
            l
        });
    }
    let home = home_of(kind, map_origin, place, lid, arena);
    // **The lake's beast wakes, and is drawn asleep, where its loop has it at
    // this frame** ([`super::beast::on_loop_at`]).
    let home = if kind == homes::BEAST && !lid {
        let (x, z) = super::beast::on_loop_at(hour.now);
        let at = super::beast::world_of((x, z), Fx::ZERO, map_origin);
        V3::new(
            at.x,
            place.floor(crate::atlas::lower_land(at.x, at.z)),
            at.z,
        )
    } else {
        home
    };
    let place: &dyn Place = if lid { &on_lid } else { place };
    let origin = home;
    let mut facing = heading(kind, lid, arena);
    with_kind(kind, |k| {
        let mut l = Live::EMPTY;
        l.kind = kind as u8;
        if homes::is_first_hunt_kind(kind) && crate::harrow::is(arena) {
            l.surface |= HARROW_HOME;
        }
        l.x = home.x.raw();
        l.y = home.y.raw();
        l.z = home.z.raw();
        if k.actor.caps.clings
            && !lid
            && let Some(((x, z, rise), normal)) = homes::perch(kind)
        {
            let cm = |v: i32| Fx::from_raw(((v as i64 * 65536) / 100) as i32);
            let (px, pz) = (cm(x).sub(map_origin.x), cm(z).sub(map_origin.z));
            l.x = px.raw();
            l.z = pz.raw();
            l.y = place
                .floor(crate::atlas::lower_land(px, pz))
                .add(cm(rise))
                .raw();
            l.surface = 1;
            l.wall = normal as u16;
            // It looks out from its wall.
            facing = super::actor::wrap_half(Fx::from_raw(normal));
        }
        l.health = left(k);
        l.facing = facing.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        l.brain = k.fresh;
        load(k, &l, 0, origin);
        k.actor.step_in(place);
        store(k, &mut l, 0, 0, origin);
        // The one step that settles the body must not carry the beast off its loop's
        // point: it swims toward the loop's nearest point, and a sleeper seen at
        // that point would jitter by half a metre a frame as the loop moved.
        if kind == homes::BEAST && !lid {
            (l.x, l.z) = (home.x.raw(), home.z.raw());
        }
        l.age = 0;
        l.brain = k.fresh;
        l
    })
}

/// **A creature that has gone over an edge** becomes a thrown one in its Air
/// phase ([`THROWN`]): from `from` (where its body went over, at the height it
/// was standing at), carrying the flat step it was taking (`velocity`, metres
/// a frame, at the most `run` metres a second) and no upward speed, and with no strength, so it lies as briefly
/// as a fall allows. The fall costs time, not health.
fn fall_from(l: &mut Live, from: V3, velocity: V3, run: Fx) {
    // Metres a second, the direction kept, at the most its run: a rush is a
    // lunge of several times that, and carrying it over an edge would throw
    // the body tens of metres (and more than `pack_speed` holds).
    let hz = Fx::from_int(crate::TICK_HZ as i32);
    let (mut vx, mut vz) = (velocity.x.mul(hz), velocity.z.mul(hz));
    let most = run.max(Fx::ONE).min(unpack_speed(i16::MAX));
    let speed = V3::new(vx, Fx::ZERO, vz).flat_len();
    if speed > most {
        (vx, vz) = (vx.mul(most).div(speed), vz.mul(most).div(speed));
    }
    let bearing = if velocity.flat_len() > Fx::ZERO {
        crate::math::atan2_turns(vz, vx)
    } else {
        l.facing()
    };
    (l.x, l.y, l.z) = (from.x.raw(), from.y.raw(), from.z.raw());
    l.act = THROWN;
    l.index = TOSS_AIR;
    l.act_a = 0;
    l.act_b = bearing.raw().clamp(i16::MIN as i32, i16::MAX as i32) as i16;
    l.roll = [pack_speed(vx), pack_speed(vz)];
    l.wall = 0;
    l.dist = 0;
    l.surface &= !0x83;
    l.stun = 0;
    l.struck = 0;
}

/// **How deep a fallen land body must land to be swept away**: over its head,
/// which is the depth the world already has a body swim at
/// (`tuning::water_swim_from`, 1.6 m), or all of its height if it is shorter
/// (a 0.6 m animal is swept at 0.6 m, a 2.17 m one at 1.6). Anything shallower it
/// lands in, lies, rises and wades back from.
pub fn swept_depth(height: Fx) -> Fx {
    height.min(tuning::water_swim_from())
}

/// **One frame of a thrown animal** ([`THROWN`]): carried by its velocity under
/// gravity over the floor the place has under it, stopped sideways by anything
/// solid; down, it lies for the fighter's prone window, and stands in the
/// fighter's time. Back on its feet it is a creature again, and cannot be
/// flinched for the flinch's own grace.
fn tumble(l: &mut Live, place: &dyn Place) -> bool {
    l.age = l.age.wrapping_add(1);
    l.stun = 0;
    let strength = l.index >> 2;
    match l.index & 3 {
        TOSS_AIR => {
            let mut at = l.pos();
            let fall = tuning::fall_cap().abs();
            let pull = tuning::gravity().abs().mul(crate::DT);
            let vy = unpack_speed(l.wall as i16).sub(pull).max(fall.neg());
            l.wall = pack_speed(vy) as u16;
            let step = V3::new(
                unpack_speed(l.roll[0]).mul(crate::DT),
                Fx::ZERO,
                unpack_speed(l.roll[1]).mul(crate::DT),
            );
            let far = step.flat_len();
            let mut step = step;
            if far > Fx::ZERO {
                let dir = V3::new(step.x.div(far), Fx::ZERO, step.z.div(far));
                let mid = size_of(l.kind as usize).1.mul(fx(1, 2));
                let from = V3::new(at.x, at.y.add(mid), at.z);
                let room = place.room(from, dir, far).max(Fx::ZERO);
                if room < far {
                    // Against something: it drops where it struck.
                    step = dir.scale(room);
                    l.roll = [0, 0];
                }
            }
            at.x = at.x.add(step.x);
            at.z = at.z.add(step.z);
            at.y = at.y.add(unpack_speed(l.wall as i16).mul(crate::DT));
            l.act_a += 1;
            let floor = place.floor(at);
            let falling = unpack_speed(l.wall as i16) <= Fx::ZERO;
            // **Into deep water**: a land body that reaches a surface it cannot
            // stand in is swept out of the fight.
            if falling
                && let Some((surface, bed)) = place.water_column(at)
                && at.y <= surface
                && surface.sub(bed) > Fx::ZERO
                && with_kind(l.kind as usize, |k| {
                    !k.actor.caps.swims
                        && k.actor.genome.form.medium == super::Medium::Land
                        && surface.sub(bed) >= swept_depth(k.actor.height())
                })
            {
                return true;
            }
            if at.y <= floor && falling || l.act_a >= AIR_MOST {
                at.y = floor;
                let (lying, _) = crate::state::impact::thrown_lying(strength);
                l.index = strength << 2 | TOSS_FLOOR;
                l.act_a = lying.min(i16::MAX as u16) as i16;
                l.roll = [0, 0];
                l.wall = 0;
            } else if at.y < floor {
                // Carried into a rise of the ground: up it.
                at.y = floor;
            }
            (l.x, l.y, l.z) = (at.x.raw(), at.y.raw(), at.z.raw());
        }
        TOSS_FLOOR => {
            l.act_a -= 1;
            if l.act_a <= 0 {
                let (_, rise) = crate::state::impact::thrown_lying(strength);
                l.index = strength << 2 | TOSS_RISE;
                l.act_a = rise.min(i16::MAX as u16) as i16;
            }
        }
        _ => {
            l.act_a -= 1;
            if l.act_a <= 0 {
                (l.act, l.index, l.act_a, l.act_b) = (0, 0, 0, 0);
                l.roll = [0, 0];
                l.wall = 0;
                l.grace = tuning::bred_flinch_grace().clamp(0, u8::MAX as i32) as u8;
            }
        }
    }
    false
}

/// Metres between two points, as the crow flies: the Lip over a creature is
/// not near it.
fn gap(a: V3, b: V3) -> Fx {
    crate::math::wide_len(a.sub(b))
}

// ---------------------------------------------------------------------------
// What the world and the game ask of a body
// ---------------------------------------------------------------------------

/// One box of a creature, in the world.
#[derive(Clone, Copy, Debug)]
pub struct PartBox {
    pub centre: V3,
    /// The box's three axes in the world: along, across, up.
    pub axes: [V3; 3],
    /// Half its length along each.
    pub half: V3,
    pub name: &'static str,
}

/// **How far under the surface a creature's back is**, metres (less than
/// nought showing): for the picture, the play tool and the tests. `None` out
/// of water, or for a slot with nobody alive.
pub fn back_under(l: &Live, place: &dyn Place) -> Option<Fx> {
    if !l.alive() {
        return None;
    }
    let at = l.pos();
    let (surface, bed) = place.water_column(at)?;
    let height = with_kind(l.kind as usize, |k| k.actor.height());
    (bed < surface).then(|| surface.sub(at.y.add(height)))
}

/// **Where a creature's body is this frame**, its posed root: the record's
/// position plus the travel its move has reached (`Actor::root`), which is
/// what `boxes` draws. For the tests and the play tool.
pub fn root_of(l: &Live, now: i32, map_origin: V3) -> V3 {
    let origin = origin_of(l, map_origin);
    with_kind(l.kind as usize, |k| {
        load(k, l, now, origin);
        k.actor.root()
    })
}

/// **A creature's boxes as it stands this frame**, posed by its own drive: the
/// body's parts, in the world. Returns how many were written.
pub fn boxes(l: &Live, now: i32, map_origin: V3, out: &mut [PartBox; MAX_PARTS]) -> usize {
    let n = unspent_boxes(l, now, map_origin, out);
    if let Some(cue) = spent_cue(l) {
        contact::rest(l, cue, &mut out[..n]);
    }
    n
}

/// For comparative tests of recovery only. Use `boxes` for contact and drawing.
pub fn unspent_boxes(l: &Live, now: i32, map_origin: V3, out: &mut [PartBox; MAX_PARTS]) -> usize {
    if quarry::is(l) {
        return quarry::boxes(l, out);
    }
    if !l.here() {
        return 0;
    }
    let origin = origin_of(l, map_origin);
    with_kind(l.kind as usize, |k| {
        load(k, l, now, origin);
        let a = &mut k.actor;
        let body = a.body();
        for i in 0..body.part_count {
            let p = &body.parts[i];
            let (v, w) = build::frame(body.axes[i]);
            let turn = |d: V3| super::actor::dir_of(a.surface, a.facing, d, Fx::ZERO);
            out[i] = PartBox {
                centre: a.to_world(body.centre(i)),
                axes: [turn(body.axes[i]), turn(v), turn(w)],
                half: p.shape.max.sub(p.shape.min).scale(fx(1, 2)),
                name: p.name,
            };
        }
        body.part_count
    })
}

// ---------------------------------------------------------------------------
// Swarms: one record, drawn as many
// ---------------------------------------------------------------------------

/// How many members every swarm of a place's kinds has, together.
const fn swarms_in(first: usize, end: usize) -> usize {
    let (mut n, mut total) = (first, 0);
    while n < end {
        total += TABLE[n].genome.mind.swarm.count as usize;
        n += 1;
    }
    total
}

/// How many swarm members can be drawn at once: the most of either place's
/// swarms together (only one place's creatures are live at a time), with all
/// of them awake.
pub const SWARM_TOTAL: usize = {
    let (a, b) = (swarms_in(0, KINDS), swarms_in(KINDS, ALL));
    if a > b { a } else { b }
};

/// **The swarm a live creature is**, if its genes say it is one
/// ([`super::swarm`], generator B7): its count and spread are its genome's,
/// its middle is where it stands and its heading is the way it faces. So the
/// record needs **no byte of the snapshot beyond the [`Live`] it already
/// is**: every member's place is a pure function of that, the frame and the
/// floor, and a rollback re-derives them.
///
/// **A swarm is hit anywhere it is, with one health**: the balls a blow is
/// tested against ([`balls`]) cover the disc its members are spread on. Members are not separately killable, and the ones drawn when it
/// dies are none: the body lies where it fell.
pub fn swarm_of(l: &Live) -> Option<super::swarm::SwarmRecord> {
    if !l.alive() {
        return None;
    }
    let s = genome_of(l.kind as usize).mind.swarm;
    // A herd keeps its places whichever way it turns.
    let herd = super::herd::is(l.kind as usize, up(l));
    let mut r = (s.count > 0).then(|| super::swarm::SwarmRecord {
        at: stands(l),
        heading: if herd { Fx::ZERO } else { l.facing() },
        spread: if herd {
            tuning::herd_spread()
        } else if flocks(l.kind as usize) && l.surface & 3 == 0 {
            // Drawn in over a carcass ([`draw_in`]).
            s.spread
                .sub(Fx::from_raw(((l.wall as i64 * 65536) / 1000) as i32))
        } else {
            s.spread
        },
        count: if herd { super::herd::many() } else { s.count },
        swims: genome_of(l.kind as usize).form.medium != super::Medium::Land,
        note: if herd { l.dist } else { 0 },
        herd,
        flies: super::swarm::winged(genome_of(l.kind as usize)),
        his: l.facing(),
    })?;
    if !herd {
        gather(l, &mut r);
    }
    Some(r)
}

/// How far ahead of its body a gathered cloud bunches, toward where it goes.
fn leans(from: V3, to: V3, spread: Fx, g: Fx) -> V3 {
    let go = V3::new(to.x.sub(from.x), Fx::ZERO, to.z.sub(from.z));
    crate::math::wide_normalized(go).scale(tuning::breed_swarm_lean().mul(spread).mul(g))
}

/// **A rush is told by the cloud** (`docs/design/monster-design.md` M1): in
/// its windup it draws in, bunches toward where it will go and rises, and it
/// stays so until it has arrived ([`super::swarm::gathered`]). Done to the
/// record, so what a blow strikes ([`balls`]) is what is drawn.
fn gather(l: &Live, r: &mut super::swarm::SwarmRecord) {
    if l.act != 3 || !l.here() {
        return;
    }
    let Some(spec) = moves_of(l.kind as usize).0[l.index as usize] else {
        return;
    };
    if spec.kind != super::build::MoveKind::Rush {
        return;
    }
    let g = super::swarm::gathered(l.act_a as i32, spec.startup, spec.active, spec.recovery);
    let keep = Fx::ONE.sub(tuning::breed_swarm_gather());
    r.spread = r.spread.mul(Fx::ONE.sub(keep.mul(g)));
    r.note = tuning::breed_swarm_rise().mul(g).raw();
    let way = with_kind(l.kind as usize, |k| {
        load(k, l, 0, l.pos());
        k.actor.carries()
    });
    if let Some((from, to, _)) = way {
        r.at = r.at.add(leans(from, to, r.spread, g));
    }
}

/// **A dead swarm's members where they stopped**, for the drawing: each at the
/// place it had on the frame the swarm died, over whatever is under it. How
/// far each has dropped since is the drawing's ([`Live::died`]).
pub fn swarm_fallen(l: &Live, place: &dyn Place, out: &mut [V3]) -> usize {
    let mut was = *l;
    was.health = 1;
    // Where a herd had scattered to ([`Pool::lie`]).
    was.dist = l.share as i32 | (l.wall as i32) << 16;
    let lid = lid_of(l, place);
    let place: &dyn Place = match &lid {
        Some(lid) => lid,
        None => place,
    };
    match l.died() {
        Some(_) => swarm_in(&was, place).map_or(0, |r| r.fill(l.stopped(), place, out)),
        None => 0,
    }
}

/// Is this kind drawn as many?
pub fn is_swarm(kind: usize) -> bool {
    genome_of(kind).mind.swarm.count > 0
}

/// The same swarm on its ground: in the middle of a rush its middle goes no
/// further than what is solid lets it, drawn back toward where it set off.
pub fn swarm_in(l: &Live, place: &dyn Place) -> Option<super::swarm::SwarmRecord> {
    let mut r = swarm_of(l)?;
    // A move's turn is told to the record only when it ends, and a cloud
    // turned all at once throws its rim across metres in a frame: it comes
    // round over the move instead.
    if l.act == 3 && l.here() && !r.herd {
        r.heading = with_kind(l.kind as usize, |k| {
            load(k, l, 0, l.pos());
            k.actor.swung()
        });
    }
    let from = l.pos();
    let up = V3::new(Fx::ZERO, fx(1, 2), Fx::ZERO);
    let to = r.at;
    // Where its body stands has been kept out of rock every frame of the way
    // there, round whatever it went round. The straight line back to where the
    // move began is not that way, and that point may itself be in the rock.
    let mut share = Fx::ONE;
    while share > Fx::ZERO {
        r.at = from.add(to.sub(from).scale(share));
        if r.at == from || !place.buried(r.at.add(up)) {
            return Some(r);
        }
        share = share.sub(fx(1, 16));
    }
    r.at = from;
    Some(r)
}

/// **Where every member of a live swarm is** at `now`, in the world: as many
/// as its count (at most `out.len()`). Returns how many; none for a creature
/// that is not a swarm, or is dead.
pub fn swarm_members(l: &Live, now: i32, place: &dyn Place, out: &mut [V3]) -> usize {
    // One of the lid's crawls on the lid.
    let lid = lid_of(l, place);
    let place: &dyn Place = match &lid {
        Some(lid) => lid,
        None => place,
    };
    let carried = if l.act == 3 && l.here() && !is_herd(l) {
        with_kind(l.kind as usize, |k| {
            load(k, l, 0, l.pos());
            k.actor.carries()
        })
    } else {
        None
    };
    swarm_in(l, place).map_or(0, |r| {
        // Its way is its middle's, which is ahead of its body by as much as
        // it has bunched.
        let carried = carried.map(|(from, to, share)| {
            let full = genome_of(l.kind as usize).mind.swarm.spread;
            let g = Fx::ONE.sub(r.spread.div(full)).max(Fx::ZERO);
            let g = g.div(Fx::ONE.sub(tuning::breed_swarm_gather()).max(fx(1, 100)));
            let by = leans(from, to, r.spread, g.min(Fx::ONE));
            super::swarm::Carried {
                from: from.add(by),
                to: to.add(by),
                share,
            }
        });
        r.fill_carried(now, place, carried, out)
    })
}

/// Half the extents (along, across, up), metres, of the one box a member of
/// the swarm of `kind` is drawn as: the biggest part of the creature's own
/// body at rest, so a member is the creature's torso and not a scaled copy
/// of all its boxes.
pub fn member_half(kind: usize) -> V3 {
    with_kind(kind, |k| k.member)
}

/// Is this one of the herds of the lid, whose members are whole animals
/// ([`super::herd`])?
pub fn is_herd(l: &Live) -> bool {
    super::herd::is(l.kind as usize, up(l))
}

/// **One animal of a herd**: the kind's own body at rest, every box of it, on the
/// floor at the origin looking along `+x`, as big as a herd's are. Returns how many
/// boxes.
pub fn herd_animal(kind: usize, out: &mut [PartBox; MAX_PARTS]) -> usize {
    let l = Live {
        kind: kind as u8,
        health: 1,
        ..Live::EMPTY
    };
    let n = boxes(&l, 0, V3::ZERO, out);
    let grown = tuning::herd_long_each().div(size_of(kind).0.max(fx(1, 10)));
    for b in &mut out[..n] {
        b.centre = b.centre.scale(grown);
        b.half = b.half.scale(grown);
    }
    n
}

/// How many balls a creature is struck by, at most: a few down each part.
pub const MAX_BALLS: usize = MAX_PARTS * 3;

/// **Where a creature stands this frame**, the move it is in and all: its
/// record's place is where the move *began* until it ends, and a rush carries
/// a body twelve metres in the meantime. What is asked how near it is, and
/// where a swarm is drawn, goes by this; by the record, a rushing creature could
/// not be struck past its own length from where it set off, and a swarm bit
/// from twelve metres away (2026-12-23).
pub fn stands(l: &Live) -> V3 {
    if quarry::is(l) {
        return l.pos();
    }
    if l.act != 3 || !l.here() {
        return l.pos();
    }
    with_kind(l.kind as usize, |k| {
        load(k, l, 0, l.pos());
        k.actor.root()
    })
}

/// **A swarm as balls**: one at its middle and two rings, six and twelve,
/// over the disc its members are spread on, so a blow that passes through what
/// is drawn strikes it wherever that is. It was struck only at the one body at
/// its middle, which is not drawn: a walker stood among them, bitten, and
/// nothing they did landed (2026-12-23).
fn cloud(r: &super::swarm::SwarmRecord, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    let girth = r.spread.mul(fx(1, 4));
    let mut n = 0;
    for (ring, count) in [(0, 1), (1, 6), (2, 12)] {
        let far = r.spread.mul(fx(3 * ring, 8));
        for i in 0..count {
            let t = r.heading.add(fx(i, count));
            let at = V3::new(cos_turns(t).mul(far), Fx::ZERO, sin_turns(t).mul(far));
            // As high as it has risen.
            out[n] = (
                r.at.add(at)
                    .add(V3::new(Fx::ZERO, Fx::from_raw(r.note), Fx::ZERO)),
                girth,
            );
            n += 1;
        }
    }
    n
}

fn fill_balls(
    out: &mut [(V3, Fx)],
    centre: V3,
    axis: V3,
    half: V3,
    to_world: impl Fn(V3) -> V3,
) -> usize {
    let thick = half.y.max(half.z).max(fx(1, 20));
    if half.x.raw() > thick.raw() * 2 {
        let along = axis.scale(half.x.sub(thick));
        out[0] = (to_world(centre.sub(along)), thick);
        out[1] = (to_world(centre), thick);
        out[2] = (to_world(centre.add(along)), thick);
        3
    } else {
        out[0] = (to_world(centre), thick);
        1
    }
}

/// Every animal on the ground where it is drawn, including the ones
/// parting round a rock or leaping away from a blow. A Shelf straggler
/// can stand several metres higher than the middle of the herd.
fn herd_balls(l: &Live, now: i32, place: &dyn Place, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    let mut feet = [V3::ZERO; super::mind::MAX_SWARM];
    let n = swarm_members(l, now, place, &mut feet).min(out.len());
    let girth = tuning::herd_long_each().mul(fx(1, 2));
    let lift = V3::new(Fx::ZERO, girth.mul(fx(1, 2)), Fx::ZERO);
    for (ball, foot) in out[..n].iter_mut().zip(feet) {
        *ball = (foot.add(lift), girth);
    }
    n
}

/// The live ground matters to a herd. For all other bodies the pose
/// alone determines the balls.
pub fn balls_in(
    l: &Live,
    now: i32,
    map_origin: V3,
    place: &dyn Place,
    out: &mut [(V3, Fx); MAX_BALLS],
) -> usize {
    if is_herd(l) {
        herd_balls(l, now, place, out)
    } else {
        balls(l, now, map_origin, out)
    }
}

/// **A creature's body as balls**, for a blow to be tested against: up to
/// three down each part's length, as thick as the part. Returns how many.
pub fn balls(l: &Live, now: i32, map_origin: V3, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    if !l.alive() {
        return 0;
    }
    if quarry::is(l) {
        return quarry::balls(l, out);
    }
    if let Some(r) = swarm_of(l) {
        if r.herd {
            // Snapshot readers without a scene see the fixed Shelf.
            let id = crate::arena::ArenaId::UNDERFALL;
            let ground = crate::arena::Terrain::placed(crate::atlas::of(id), id.get());
            return herd_balls(l, now, &ground, out);
        }
        return cloud(&r, out);
    }
    // Even the coarse aiming and effect proxies must follow the exposed head.
    if open(l) {
        let mut parts = [PartBox {
            centre: V3::ZERO,
            half: V3::ZERO,
            axes: [V3::ZERO; 3],
            name: "",
        }; MAX_PARTS];
        let count = boxes(l, now, map_origin, &mut parts);
        let mut n = 0;
        for b in &parts[..count] {
            if !strike::decoration(b.name) {
                n += fill_balls(&mut out[n..], b.centre, b.axes[0], b.half, |p| p);
            }
        }
        return n;
    }
    let origin = origin_of(l, map_origin);
    with_kind(l.kind as usize, |k| {
        if let Some(p) = &k.posed
            && p.from == (*l, now, origin)
        {
            *out = p.balls;
            return p.n;
        }
        load(k, l, now, origin);
        let a = &mut k.actor;
        let body = a.body();
        let mut n = 0;
        for i in 0..body.part_count {
            let p = &body.parts[i];
            // A school's indicator is not what a blow strikes
            // (`strike::decoration`).
            if strike::decoration(p.name) {
                continue;
            }
            let half = p.shape.max.sub(p.shape.min).scale(fx(1, 2));
            n += fill_balls(&mut out[n..], body.centre(i), body.axes[i], half, |p| {
                a.to_world(p)
            });
        }
        k.posed = Some(Posed {
            from: (*l, now, origin),
            n,
            balls: *out,
        });
        n
    })
}

/// **What a creature has out as the frame ended**, as the step worked it out
/// ([`Blow::hit`]): for what asks a snapshot rather than the step (a blow
/// breaking the water, `World::blows_in_water`). Empty for one not striking.
pub fn blow_out(l: &Live, now: i32, map_origin: V3, place: &dyn Place) -> Hit {
    if !l.alive() || l.act != 3 {
        return Hit::EMPTY;
    }
    let origin = origin_of(l, map_origin);
    with_kind(l.kind as usize, |k| {
        load(k, l, now, origin);
        k.actor.hit_in(place)
    })
}

/// **Is this creature running its Rush** (act 3 and the kit's Rush): what the
/// game asks before it draws the lane that kind tells on the floor
/// (`homes::tells_its_lane`, `stone::cue`).
pub fn rushing(l: &Live) -> bool {
    l.alive()
        && l.act == 3
        && with_kind(l.kind as usize, |k| {
            k.actor
                .kit
                .get(l.index as usize)
                .copied()
                .flatten()
                .is_some_and(|(s, _)| s.kind == build::MoveKind::Rush)
        })
}

/// **Is this one of the crossing's hunters playing a move told on the floor**
/// (`homes::tells_on_the_floor`): what the game asks before it draws the
/// lane or the disc of a heavy move of the ford's hunter, the den's guard,
/// the swimmer or the far shore's.
pub fn told_on_the_floor(l: &Live) -> bool {
    l.alive()
        && l.act == 3
        && homes::on_route(l.kind as usize)
        && with_kind(l.kind as usize, |k| {
            k.actor
                .kit
                .get(l.index as usize)
                .copied()
                .flatten()
                .is_some_and(|(s, _)| homes::tells_on_the_floor(&k.actor.genome, s.kind))
        })
}

/// **What a stone creature's move is showing**, for the picture (and the
/// tests): the floor marks, the slab, how far into the windup. `None` for a
/// creature that is not playing a stone move.
pub fn stone_cue(l: &Live, now: i32, map_origin: V3, place: &dyn Place) -> Option<stone::Cue> {
    if !l.alive() || l.act != 3 {
        return None;
    }
    let origin = origin_of(l, map_origin);
    let mut cue = with_kind(l.kind as usize, |k| {
        if k.actor.genome.organ.magic != super::Magic::Stone
            && !homes::is_first_quarry(&k.actor.genome)
            && !homes::tells_its_lane(&k.actor.genome)
            && !homes::is_route_body(&k.actor.genome)
        {
            return None;
        }
        load(k, l, now, origin);
        k.actor.stone(place)
    })?;
    // **The overlay draws what the hit test uses**: the first hunt's heavy
    // moves are told on the ground that their own spheres can reach.
    if (l.kind as usize == homes::FIRST_HUNT || homes::on_route(l.kind as usize))
        && cue.line.is_none()
        && cue.field.is_some()
        && let Some(area) = blow_area(l, now, map_origin, place)
    {
        cue.field = Some(area);
    }
    Some(cue)
}

/// **The ground a sweeping move can strike, as the wedge it is**: the tail's
/// sweep swings round its root, so its ground is a sector of a circle there,
/// not the circle round everything it touches. Returns where it pivots, how far
/// out it reaches, and the arc, as where it starts (turns, taken from the
/// animal's rear) and how wide it is, and the small circle round the root that
/// the parts too near it to make an arc still reach; nothing for any move that
/// is not a sweep. Whoever stands outside both cannot be struck.
pub fn blow_wedge(
    l: &Live,
    now: i32,
    map_origin: V3,
    place: &dyn Place,
) -> Option<(V3, Fx, Fx, Fx, Fx)> {
    if !l.alive() || l.act != 3 || l.kind as usize != homes::FIRST_HUNT {
        return None;
    }
    let (kind, from, to, root) = with_kind(l.kind as usize, |k| {
        let (spec, _) = k.actor.kit[l.index as usize]?;
        Some((
            spec.kind,
            spec.startup,
            spec.startup + spec.active,
            build::proportions(&k.actor.genome).front,
        ))
    })?;
    if kind != build::MoveKind::TailSweep {
        return None;
    }
    let behind = l.facing().add(Fx::from_raw(Fx::ONE.raw() >> 1));
    let pivot = l.pos().add(V3::from_turns(l.facing()).scale(root.neg()));
    let mut probe = *l;
    let (mut lo, mut hi, mut reach, mut inner, mut any) =
        (Fx::MAX, Fx::MIN, Fx::ZERO, Fx::ZERO, false);
    for f in from..to {
        probe.act_a = f as i16;
        let hit = blow_out(&probe, now, map_origin, place);
        for s in &hit.spheres[..hit.count] {
            let d = V3::new(s.at.x.sub(pivot.x), Fx::ZERO, s.at.z.sub(pivot.z));
            let dist = d.flat_len();
            let fat = s.radius.add(tuning::body_radius());
            // Too near the root to make an arc: a small circle round it.
            if dist <= fat.add(fat) {
                inner = inner.max(dist.add(fat));
                continue;
            }
            // The arc it covers, as seen from the pivot, and a little more
            // where a sphere and a fighter's body are wide.
            let mid = super::actor::wrap_half(crate::math::atan2_turns(d.z, d.x).sub(behind));
            let half = crate::math::atan2_turns(fat, dist);
            any = true;
            lo = lo.min(mid.sub(half));
            hi = hi.max(mid.add(half));
            reach = reach.max(dist.add(fat));
        }
    }
    (any || inner > Fx::ZERO).then(|| (pivot, reach.max(inner), behind.add(lo), hi.sub(lo), inner))
}

/// **The ground a move can strike**: the flat circle round every sphere the
/// move's hit is made of ([`blow_out`], the spheres [`reaches`] tests a
/// fighter against), over each of its live frames, widened by a fighter's
/// body. Whoever stands outside it cannot be struck by the move.
pub fn blow_area(l: &Live, now: i32, map_origin: V3, place: &dyn Place) -> Option<(V3, Fx)> {
    if !l.alive() || l.act != 3 {
        return None;
    }
    let (from, to) = with_kind(l.kind as usize, |k| {
        let (spec, _) = k.actor.kit[l.index as usize]?;
        Some((spec.startup, spec.startup + spec.active))
    })?;
    let at = |probe: &mut Live, f: i32| -> Hit {
        probe.act_a = f as i16;
        blow_out(probe, now, map_origin, place)
    };
    let mut probe = *l;
    // The box round every sphere, then the circle round that.
    let (mut lo, mut hi, mut any) = ((Fx::MAX, Fx::MAX), (Fx::MIN, Fx::MIN), false);
    for f in from..to {
        let hit = at(&mut probe, f);
        for s in &hit.spheres[..hit.count] {
            any = true;
            lo = (
                lo.0.min(s.at.x.sub(s.radius)),
                lo.1.min(s.at.z.sub(s.radius)),
            );
            hi = (
                hi.0.max(s.at.x.add(s.radius)),
                hi.1.max(s.at.z.add(s.radius)),
            );
        }
    }
    if !any {
        return None;
    }
    let mid = |a: Fx, b: Fx| Fx::from_raw((a.raw() >> 1) + (b.raw() >> 1));
    let centre = V3::new(mid(lo.0, hi.0), l.pos().y, mid(lo.1, hi.1));
    let mut radius = Fx::ZERO;
    for f in from..to {
        let hit = at(&mut probe, f);
        for s in &hit.spheres[..hit.count] {
            let d = V3::new(s.at.x.sub(centre.x), Fx::ZERO, s.at.z.sub(centre.z)).flat_len();
            radius = radius.max(d.add(s.radius));
        }
    }
    Some((centre, radius.add(tuning::body_radius())))
}

/// **What a light gland shows while its flash gathers and goes off**, for the
/// picture and for whoever is told of the dodge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct LightCue {
    /// Nought to one through the windup; one from the strike on.
    pub progress: Fx,
    /// The frame it goes off: the flash strikes now.
    pub live: bool,
    /// It has gone off, or is still striking: nothing more gathers.
    pub spent: bool,
    /// Which of the creature's boxes ([`boxes`]) is the gland.
    pub gland: Option<usize>,
    /// Where the flash comes from, and how far it reaches.
    pub burst: (V3, Fx),
}

/// The flash a creature of light is playing, if it is playing one. The burst
/// is the one that strikes ([`blow_out`] on the frame it goes off), told from
/// the first frame of the windup.
pub fn light_cue(l: &Live, now: i32, map_origin: V3, place: &dyn Place) -> Option<LightCue> {
    if !l.alive() || l.act != 3 {
        return None;
    }
    let origin = origin_of(l, map_origin);
    with_kind(l.kind as usize, |k| {
        if k.actor.genome.organ.magic != super::Magic::Light {
            return None;
        }
        load(k, l, now, origin);
        let (spec, frame, _) = k.actor.striking()?;
        if spec.kind != super::build::MoveKind::Conjure {
            return None;
        }
        let last = spec.startup + spec.active - 1;
        // Its burst, on the frame it goes off.
        let mut then = *l;
        then.act_a = last as i16;
        load(k, &then, now, origin);
        let hit = k.actor.hit_in(place);
        let burst = hit
            .iter()
            .map(|s| (s.at, s.radius))
            .max_by_key(|s| s.1.raw())?;
        load(k, l, now, origin);
        let body = k.actor.body();
        Some(LightCue {
            progress: Fx::ratio(frame, spec.startup.max(1)).min(Fx::ONE),
            live: frame == last,
            spent: frame > last,
            gland: body
                .parts()
                .iter()
                .position(|p| p.name.starts_with("gland")),
            burst,
        })
    })
}

/// **Whether a creature of light is resting from its flash**: its gland is
/// dull, from the frame after it struck. (The rest is counted from the throw,
/// so through the windup there is one already.)
pub fn light_spent(l: &Live) -> bool {
    if !l.alive() || l.brain.rest == 0 || l.brain.last == super::brain::Lean::NO_MOVE {
        return false;
    }
    with_kind(l.kind as usize, |k| {
        k.actor.genome.organ.magic == super::Magic::Light
            && matches!(k.actor.kit.get(l.brain.last as usize), Some(Some((s, _)))
                if s.kind == super::build::MoveKind::Conjure
                    && (l.act != 3 || i32::from(l.act_a) >= s.startup + s.active))
    })
}

/// **Whether the first hunt's quarry is in the recovery of a move of its
/// own**: the opening a dodge or a stood blow has earned (read off the record
/// alone).
pub fn open(l: &Live) -> bool {
    spent_cue(l).is_some()
}

/// The first quarry's opening: the recovery of a move of its own, a window where
/// a blow is worth more (`FirstOpeningBonus`). What follows it, the step back
/// and the pause before it chooses again, is not part of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spent {
    /// Frames since the last active frame, starting with zero.
    pub since: u16,
    /// Frames of full damage left including this one.
    pub left: u16,
}

/// Damage, the falling frill and the breath out read the same recovery.
/// A pause in the brain is neither necessary nor sufficient for an opening.
pub fn spent_cue(l: &Live) -> Option<Spent> {
    if l.kind as usize != homes::FIRST_HUNT || !l.alive() || l.act != 3 {
        return None;
    }
    let spec = moves_of(homes::FIRST_HUNT).0[l.index as usize]?;
    let since = i32::from(l.act_a) - spec.startup - spec.active;
    if since < 0 {
        return None;
    }
    Some(Spent {
        since: since as u16,
        left: (spec.recovery - since).max(1) as u16,
    })
}

/// **Why the first hunt's fighter in `seat` went down**, in one sentence, on
/// the one frame they are stood up again at the gate, read off two snapshots a
/// frame apart; `None` on every other frame and in every other fight. What the
/// game puts on the screen, so a fall says what to do next time.
pub fn downed_by(prev: &crate::World, cur: &crate::World, seat: usize) -> Option<&'static str> {
    let (was, me) = (&prev.players[seat], &cur.players[seat]);
    let stood = me.health > was.health && me.pos.sub(was.pos).flat_len() > Fx::ONE;
    if !stood || prev.bred.first_hunt == FirstHunt::Off {
        return None;
    }
    let l = prev.bred.live[prev.bred.slot_of(homes::FIRST_HUNT)?];
    let kind = (l.act == 3)
        .then(|| moves_of(homes::FIRST_HUNT).0[l.index as usize])
        .flatten()
        .map(|m| m.kind);
    Some(match kind {
        Some(super::build::MoveKind::Charge) => {
            "Step out of the purple lane, then strike while it is spent."
        }
        Some(super::build::MoveKind::RearSlam) => "Back off when it rears, then dodge the slam.",
        Some(super::build::MoveKind::Stomp) => {
            "Keep clear of its forefeet, then strike while it is spent."
        }
        _ => "Dodge its charge, then strike while it is spent.",
    })
}

/// **Whether the teacher's flash has just landed on the fighter in `seat`**:
/// true on the one frame it does, read off two snapshots a frame apart, for
/// whoever tells them of the dodge.
pub fn flash_landed(prev: &crate::World, cur: &crate::World, seat: usize) -> bool {
    let (was, me) = (&prev.players[seat], &cur.players[seat]);
    // Hurt, or stood up again whole somewhere else for having died of it.
    let hurt = me.health < was.health;
    let died = me.health > was.health && me.pos.sub(was.pos).flat_len() > Fx::ONE;
    if !hurt && !died {
        return false;
    }
    let taught = cur.bred.slot_of(homes::TEACHER);
    let Some(slot) = taught.or_else(|| cur.bred.slot_of(homes::FIRST_HUNT)) else {
        return false;
    };
    let ground = cur.terrain();
    let l = &cur.bred.live[slot];
    let (now, origin) = (cur.frame as i32, cur.map_origin());
    if light_cue(l, now, origin, &ground).is_none() {
        return false;
    }
    // What is out of it this frame: the burst, or for one who touches the
    // gland the gland itself, a frame or two before.
    let hit = blow_out(l, now, origin, &ground);
    hit.iter().any(|s| {
        crate::math::wide_flat_dist(s.at, was.pos)
            <= s.radius.add(crate::tuning::body_radius()).add(Fx::ONE)
    })
}

/// Whether one of a creature's blow spheres reaches a fighter's column.
pub fn reaches(s: &strike::Sphere, feet: V3, tall: Fx, wide: Fx) -> bool {
    let flat = crate::math::wide_flat_dist(s.at, feet);
    if flat > s.radius.add(wide) {
        return false;
    }
    if s.height > Fx::ZERO {
        return s.top() >= feet.y && s.bottom() <= feet.y.add(tall);
    }
    // At the shoulder and feet a sphere narrows. The old independent
    // horizontal and vertical tests granted every sphere square corners.
    let dx = i64::from(flat.sub(wide).max(Fx::ZERO).raw());
    let dy = i64::from(s.at.y.sub(s.at.y.clamp(feet.y, feet.y.add(tall))).raw());
    let r = i64::from(s.radius.raw());
    dx * dx + dy * dy <= r * r
}
