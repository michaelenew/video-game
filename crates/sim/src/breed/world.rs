//! **Bred creatures in the world** (the Underfall's kinds: a dozen in the first
//! slice, [`KINDS`] since round four; the Great Wood's [`WOOD_KINDS`] since round five,
//! in the same pool: [`kinds_of`] says which place's rows may wake).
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
//! - **The state half** is a [`Live`] record, 108 bytes: where it stands, its
//!   health, the move it is in, and the brain's [`Lean`] state -- three glances
//!   and a few words. The world holds four of them ([`LIVE`]) and a bit per
//!   kind for the ones that are dead ([`Pool::slain`], a `u64`), and two bits a kind
//!   for the wounds they went to rest with ([`Pool::wounds`], two words): 464 bytes in all.
//!
//! **Asleep and awake** go by the Meadow's rule at its smallest. A creature that
//! is not live is **dormant**, and dormant it is nothing but its row in
//! [`super::homes`]: a fixed point of the Underfall's map, so it has no
//! position in the snapshot at all (and none in `World::shift`: the point is in
//! the map's own coordinates, which a change of frame does not move). A
//! fighter coming within [`crate::tuning::bred_near`] of a home wakes the
//! creature there, whole, in the frame it comes, at its full health and at
//! rest; every fighter further than [`crate::tuning::bred_far`] puts it back.
//! **Both are decided in `advance`, from the snapshot alone** -- the fighters'
//! positions and this table -- so a rollback makes the same choice. A creature
//! that died stays dead ([`Pool::slain`]).
//!
//! **What is given up** for the bytes, honestly: a brain here remembers three
//! glances, not thirty-two, and glances no oftener than every
//! `ceil(15 / 2)` frames (so one a reaction old is always in the ring); it does
//! not keep how often it has thrown each move. A creature's hits on a fighter
//! go through the same `apply_hit` a species' do; a fighter's **melee blows**
//! hit it, and its other abilities (effects, bolts, gusts) do not yet.

use std::cell::RefCell;
use std::sync::Mutex;

use super::actor::{Act, Actor, Surface};
use super::brain::{Brain, Choice, Lean};
use super::bred::TABLE;
use super::build::{self, MoveSpec, proportions};
use super::homes;
use super::place::Place;
use super::senses::{Subject, Surroundings};
use super::stone;
use super::strike::{self, Beat, Hit};
use super::{Genome, fx};
use crate::beast::MAX_PARTS;
use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::shelf::open::run;
use crate::tuning;

/// How many creatures are in the world at once.
pub const LIVE: usize = 4;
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
    /// What it is doing: a walk's phase, a burrow's frames, a move's frame.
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
    /// Which move of its kit.
    pub index: u8,
    /// 0 floor, 1 wall, 2 roof; bit 7 in water.
    pub surface: u8,
    /// Which fighters its blow has landed on, one bit each.
    pub struck: u8,
    /// Which fighters' swings have landed on it, one bit each, for the swing
    /// in hand.
    pub swung: u8,
    /// Which fighters' once-a-pass effects have landed on it, one bit each,
    /// while that fighter has one out.
    pub seared: u8,
    /// Frames of flinch left: held where it is, no windup in hand.
    pub stun: u8,
    /// Frames left before another blow can flinch it.
    pub grace: u8,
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
        stun: 0,
        grace: 0,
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
}

/// What the snapshot holds of the dozen: four live creatures, and which kinds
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
    /// The place keeps them (set as the Underfall is stocked).
    pub on: bool,
}

impl Pool {
    pub const NONE: Pool = Pool {
        live: [Live::EMPTY; LIVE],
        slain: 0,
        wounds: [0; 2],
        on: false,
    };

    /// Whether anything of it need be hashed: a place that has woken nobody
    /// and lost nobody hashes as it did before there were any.
    pub fn stirring(&self) -> bool {
        self.slain != 0 || self.wounds != [0; 2] || self.live.iter().any(Live::here)
    }

    /// How many quarters of its health a resting kind is down (0 to 3).
    pub fn wound_of(&self, kind: usize) -> u8 {
        (self.wounds[kind / 32] >> (2 * (kind % 32)) & 3) as u8
    }

    fn set_wound(&mut self, kind: usize, quarters: u8) {
        let at = 2 * (kind % 32);
        let w = &mut self.wounds[kind / 32];
        *w = *w & !(3u64 << at) | (quarters.min(3) as u64) << at;
    }

    /// **Send a creature back to rest** with what it has lost kept: the
    /// wound rule. A carcass is not kept (it is slain, and stays so).
    fn rest(&mut self, slot: usize) {
        let l = self.live[slot];
        if l.alive() {
            let kind = l.kind as usize;
            let full = health_of(kind).max(1);
            let lost = (full - l.health as i32).clamp(0, full);
            let quarters = ((lost * 4 + full / 2) / full).clamp(0, 3) as u8;
            self.set_wound(kind, quarters);
        }
        self.live[slot] = Live::EMPTY;
    }

    /// The slot a kind is live in.
    pub fn slot_of(&self, kind: usize) -> Option<usize> {
        self.live.iter().position(|l| l.kind as usize == kind)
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
        // A pool nobody has hurt and sent to rest hashes as it did.
        if self.wounds != [0; 2] {
            put(self.wounds[0]);
            put(self.wounds[1]);
        }
        for l in self.live.iter().filter(|l| l.here()) {
            put(l.kind as u64 | (l.health as u16 as u64) << 8 | (l.facing as u16 as u64) << 24);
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
    edits: u32,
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

impl Kind {
    fn build(kind: usize, edits: u32) -> Kind {
        crate::lazy::note();
        let genome = &TABLE[kind].genome;
        let actor = Actor::new(genome, V3::ZERO, Fx::ZERO);
        let brain = Brain::new(&actor, 0x62_7265_6400 + kind as u64).lean();
        let fresh = brain.keep(0, V3::ZERO);
        let length = proportions(genome).len;
        let health = tuning::bred_health()
            .add(tuning::bred_health_length().mul(length))
            .to_int()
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
            // A limb in a stride or a strike goes further than at rest.
            far.add(length).add(Fx::ONE)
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
        Kind {
            actor,
            brain,
            fresh,
            health,
            bound,
            member,
            edits,
            posed: None,
        }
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
    static BUILT: RefCell<[Option<Box<Kind>>; ALL]> =
        const { RefCell::new([const { None }; ALL]) };
}

/// **Each kind as it was first built**, never played on: what a second
/// thread copies (a microsecond) rather than builds again (4 ms). The game
/// steps and draws the world on whichever thread of its pool is free, so a
/// kind built on the one that loaded was built again, in a frame, by each of
/// the others (`docs/world/budgets/frame.md`, the first frame). The same
/// genome under the same edit count is the same kind, so which thread built
/// it changes nothing.
static MASTER: [Mutex<Option<Box<Kind>>>; ALL] = [const { Mutex::new(None) }; ALL];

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

/// Its genome.
pub fn genome_of(kind: usize) -> &'static Genome {
    &TABLE[kind].genome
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
    with_kind(kind, |k| {
        let body = build::body_in(&k.actor.genome, &k.actor.posture);
        let mut top = Fx::ZERO;
        for i in 0..body.part_count {
            let c = body.centre(i);
            let p = &body.parts[i];
            if strike::decoration(p.name) {
                continue;
            }
            let half = p.shape.max.sub(p.shape.min).scale(fx(1, 2));
            top = top.max(c.y.add(half.x.max(half.y).max(half.z)));
        }
        (body.length, top)
    })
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
    let home = fauna::home(kind).or(run::part(kind).map(|_| run::SPOT.1));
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
    l.y > Fx::from_int(crate::underfall::layout::SHELF_TOP - 1).raw()
        && lid_flat(l.kind as usize, V3::ZERO).is_some()
}

/// **How a kind lives on the lid** this frame: where it sleeps (a fixed
/// home, or its point on the score of the run), how many times the Oven's
/// distances it wakes and rests at, and how many times nearer than it is it
/// counts for a place among the four. From the tables, the frame and which
/// are slain, so a rollback agrees.
fn lid_home(kind: usize, now: i32, slain: u64, origin: V3) -> Option<(V3, Fx, Fx)> {
    use crate::shelf::open::fauna;
    if let Some(p) = run::part(kind) {
        let at = run_flat(p, now, slain, origin);
        return Some((at, Fx::from_int(run::SEEN), Fx::from_int(run::FIRST)));
    }
    let h = fauna::row(kind)?;
    Some((lid_flat(kind, origin)?, Fx::from_int(h.seen), Fx::ONE))
}

/// Where the score of the run has an animal, in the world, on the lid.
fn run_flat(part: &run::Part, now: i32, slain: u64, origin: V3) -> V3 {
    let (x, z) = run::at(part, now, run::hunted(slain));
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
    brain: &Brain,
    me: &Actor,
    now: i32,
    part: &run::Part,
    slain: u64,
    map_origin: V3,
) -> Choice {
    let to = run_flat(part, now + run::LEAD, slain, map_origin);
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
        run_flat(part, now, slain, map_origin),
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
    brain.amble(me, to, pace.mul(pace))
}

/// **The walk of an animal of the lid** with no fighter near: toward a point
/// going round its home, a function of the frame alone, so it costs the
/// snapshot nothing. `None` with a fighter near, or if it has no ring.
fn ambled(
    brain: &Brain,
    me: &Actor,
    now: i32,
    kind: usize,
    fighters: &[Subject],
    map_origin: V3,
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
    Some(if gap(to, me.at) <= Fx::ONE {
        Choice::Stand
    } else {
        brain.amble(me, to, Fx::ratio(fauna::AMBLE, 100))
    })
}

/// Where a kind's home is in the world on the flat, no floor under it: what a
/// distance to it is taken to.
fn home_flat(kind: usize, origin: V3) -> V3 {
    let (x, z) = homes::home(kind);
    V3::new(
        Fx::from_int(x).sub(origin.x),
        Fx::ZERO,
        Fx::from_int(z).sub(origin.z),
    )
}

/// **The floor of a creature that lives on the lid**: a [`Terrain`] answers
/// the basin's floor for any point under the roof, so this one answers the
/// lid's top, flat. A creature up there steps onto nothing and falls off
/// nothing: over a hole it is the lid still (no home is near one).
///
/// [`Terrain`]: crate::arena::Terrain
struct Lid<'a> {
    under: &'a dyn Place,
    top: Fx,
}

impl Place for Lid<'_> {
    fn floor(&self, _: Fx, _: Fx) -> Fx {
        self.top
    }
    fn top(&self, _: Fx, _: Fx, _: Fx) -> Fx {
        self.top
    }
    fn buried(&self, at: V3) -> bool {
        self.under.buried(at)
    }
    fn water(&self, _: Fx, _: Fx) -> Option<Fx> {
        None
    }
    fn water_column(&self, _: Fx, _: Fx) -> Option<(Fx, Fx)> {
        None
    }
    fn shot_run(&self, from: V3, dir: V3, budget: Fx) -> Fx {
        self.under.shot_run(from, dir, budget)
    }
    fn shot_cost(&self, a: V3, b: V3) -> Fx {
        self.under.shot_cost(a, b)
    }
    fn roof(&self, _: Fx, _: Fx) -> Option<Fx> {
        None
    }
    fn wall(&self, at: V3, normal: V3, height: Fx) -> Fx {
        self.under.wall(at, normal, height)
    }
    fn clear(&self, from: V3, to: V3) -> bool {
        self.under.clear(from, to)
    }
    fn room(&self, from: V3, dir: V3, reach: Fx) -> Fx {
        self.under.room(from, dir, reach)
    }
}

/// Where a kind's home is in the world: the map's point, less the origin the
/// world is run from, standing on its floor.
pub fn home_in(kind: usize, origin: V3, place: &dyn Place) -> V3 {
    let (x, z) = homes::home(kind);
    let (x, z) = (Fx::from_int(x).sub(origin.x), Fx::from_int(z).sub(origin.z));
    V3::new(x, place.floor(x, z), z)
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
        _ => home_flat(kind, map_origin),
    }
}

fn load(k: &mut Kind, l: &Live, now: i32, origin: V3) {
    let a = &mut k.actor;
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
    a.roll = V3::new(
        Fx::from_raw(l.roll[0] as i32),
        Fx::ZERO,
        Fx::from_raw(l.roll[1] as i32),
    );
    a.age = l.age;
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
    let den = (a.genome.mind.den > Fx::ZERO).then_some(origin);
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
    l.surface = match a.surface {
        Surface::Floor => 0,
        Surface::Wall { normal } => {
            l.wall = (crate::math::atan2_turns(normal.z, normal.x).raw() & 0xFFFF) as u16;
            1
        }
        Surface::Roof => 2,
    } | if a.in_water { 0x80 } else { 0 };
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
    pub hit: Hit,
}

/// Its fighters and what it has to eat, as it senses them: at most eight
/// fighters and a body for each slot.
const SUBJECTS: usize = crate::state::MAX_PLAYERS + LIVE;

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

impl Pool {
    /// **One frame of every creature**: wake and rest them, then let each
    /// sense, decide, move and throw. `fighters` are those in the fight, alive
    /// (their `at` is where they stand); `map_origin` is the world's, so a
    /// creature's home is the table's map point in the world's coordinates.
    pub fn step(
        &mut self,
        now: i32,
        fighters: &[Subject],
        place: &dyn Place,
        map_origin: V3,
        kinds: std::ops::Range<usize>,
    ) -> Stepped {
        let mut out = Stepped::NONE;
        if !self.on {
            return out;
        }
        self.tend(now, fighters, place, map_origin, kinds);
        if !self.live.iter().any(Live::alive) {
            return out;
        }
        // What they sense: the fighters, and the fallen of their own.
        let mut subjects = [Subject::standing(V3::ZERO, V3::ZERO); SUBJECTS];
        let mut n = 0;
        for f in fighters.iter().take(crate::state::MAX_PLAYERS) {
            subjects[n] = *f;
            n += 1;
        }
        for l in self.live.iter().filter(|l| l.here() && l.health <= 0) {
            let size = size_of(l.kind as usize).0;
            subjects[n] = Subject::carcass(l.pos(), size);
            n += 1;
        }
        let slain = self.slain;
        for slot in 0..LIVE {
            let l = &mut self.live[slot];
            if !l.alive() {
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
            let around = Surroundings { place, mates: &[] };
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
                if let Some(p) = part {
                    k.brain.anchor_at(run_flat(p, now, slain, map_origin));
                }
                k.brain.notice(now, &k.actor, &subjects[..n], &around);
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
                let own = if stunned || alone {
                    Choice::Stand
                } else {
                    k.brain.think_in(&k.actor, now, &around)
                };
                let choice = match (part, own) {
                    (Some(p), _)
                        if !stunned
                            && !k.brain.engaged()
                            && (k.brain.cooling()
                                || matches!(own, Choice::Hold | Choice::Stand)) =>
                    {
                        scored(&k.brain, &k.actor, now, p, slain, map_origin)
                    }
                    _ => own,
                };
                // One of the lid's with nobody about walks its ring.
                let choice = match choice {
                    Choice::Hold | Choice::Stand if !stunned && lid.is_some() && k.actor.idle() => {
                        ambled(&k.brain, &k.actor, now, kind, fighters, map_origin)
                            .unwrap_or(choice)
                    }
                    _ => choice,
                };
                let share = match choice {
                    Choice::Go { share, .. } => (share.raw() >> 1).clamp(0, u16::MAX as i32) as u16,
                    _ => l.share,
                };
                Brain::act(choice, &mut k.actor);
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
                            damage: stone::damage_of(&k.actor, &spec),
                            hit,
                        })
                    }
                    _ => None,
                };
                if blow.is_some() {
                    k.brain.landed();
                }
                store(k, l, share, now, origin);
                // The blow knows which move: stored just above.
                blow.map(|b| Blow {
                    index: l.index,
                    ..b
                })
            });
        }
        out
    }

    /// **Wake and rest**: from the fighters' places and this table alone.
    ///
    /// **The four nearest are the ones awake** (round 4: forty kinds, four
    /// slots). A sleeper whose home a fighter has come within `bred_near`
    /// of is a candidate; the nearest candidate to any fighter takes a free
    /// slot, and with none free it takes the place of whichever awake one is
    /// **farthest from a fighter** (a carcass first, then by where the
    /// creature stands now) if the candidate's home is nearer than that: the
    /// farthest goes back to rest whole, as one the fighters left does. Each
    /// swap lowers the sum of the awake ones' distances, so it ends, and a
    /// frame has at most `LIVE` of them. Ties go to the lower row.
    fn tend(
        &mut self,
        now: i32,
        fighters: &[Subject],
        place: &dyn Place,
        map_origin: V3,
        kinds: std::ops::Range<usize>,
    ) {
        let near = tuning::bred_near();
        let far = tuning::bred_far();
        // Rest those every fighter has left, wounds kept.
        let mut gone = [0usize; LIVE];
        let mut n_gone = 0;
        for (i, l) in self.live.iter().enumerate().filter(|(_, l)| l.here()) {
            let at = l.pos();
            let far = match lid_home(l.kind as usize, now, self.slain, map_origin) {
                Some((_, seen, _)) if up(l) => far.mul(seen),
                _ => far,
            };
            if !fighters.iter().any(|f| gap(f.at, at) <= far) {
                gone[n_gone] = i;
                n_gone += 1;
            }
        }
        for &slot in &gone[..n_gone] {
            self.rest(slot);
        }
        // Which sleepers a fighter is within reach of, and the nearest fighter
        // to each: once a frame (a swap changes who is awake, not where a
        // home is). A home that is further than `near` along either axis is
        // out before it costs a square root. The distance kept is what it
        // counts for (`lid_home`), with the home on the lid if it wakes there.
        let mut reach: [Option<(Fx, V3, Option<V3>)>; ALL] = [None; ALL];
        for (kind, r) in reach.iter_mut().enumerate() {
            if !kinds.contains(&kind) || (self.slain | RELICTS) >> kind & 1 != 0 {
                continue;
            }
            let both = [
                Some((home_flat(kind, map_origin), near, Fx::ONE, None)),
                lid_home(kind, now, self.slain, map_origin)
                    .map(|(at, seen, first)| (at, near.mul(seen), first, Some(at))),
            ];
            for (flat, near, first, lid) in both.into_iter().flatten() {
                for f in fighters {
                    if f.at.x.sub(flat.x).abs() > near || f.at.z.sub(flat.z).abs() > near {
                        continue;
                    }
                    let d = gap(f.at, flat);
                    let counts = d.div(first);
                    if d <= near && r.is_none_or(|(b, _, _)| counts < b) {
                        *r = Some((counts, f.at, lid));
                    }
                }
            }
        }
        // Wake those a fighter has come to, the nearest to one first.
        for _ in 0..2 * LIVE {
            let mut best: Option<(Fx, usize, V3, Option<V3>)> = None;
            for (kind, r) in reach.iter().enumerate() {
                let Some((d, who, lid)) = *r else { continue };
                if self.slot_of(kind).is_some() {
                    continue;
                }
                if best.is_none_or(|(b, _, _, _)| d < b) {
                    best = Some((d, kind, who, lid));
                }
            }
            let Some((d, kind, who, lid)) = best else {
                break;
            };
            let slot = match self.live.iter().position(|l| !l.here()) {
                Some(slot) => slot,
                None => {
                    // Full: the farthest awake one, if the newcomer is nearer.
                    let mut farthest: Option<((bool, i32, u8), usize)> = None;
                    for (slot, l) in self.live.iter().enumerate() {
                        let away = fighters
                            .iter()
                            .map(|f| gap(f.at, l.pos()))
                            .min_by_key(|d| d.raw())
                            .unwrap_or(Fx::ZERO);
                        let away = match lid_home(l.kind as usize, now, self.slain, map_origin) {
                            Some((_, _, first)) if up(l) => away.div(first),
                            _ => away,
                        };
                        let key = (!l.alive(), away.raw(), l.kind);
                        if farthest.is_none_or(|(k, _)| key > k) {
                            farthest = Some((key, slot));
                        }
                    }
                    let Some(((dead, away, _), slot)) = farthest else {
                        break;
                    };
                    if !dead && d.raw() >= away {
                        break;
                    }
                    slot
                }
            };
            // It wakes facing whoever woke it, with the wounds it went to rest
            // with; the one it takes the place of goes back to rest with its.
            let home = lid.unwrap_or_else(|| home_in(kind, map_origin, place));
            let (x, z) = match run::part(kind).filter(|_| lid.is_some()) {
                // One of the run's faces the way its score has it going.
                Some(p) => run::heading(p, now, run::hunted(self.slain)),
                None => (who.x.sub(home.x), who.z.sub(home.z)),
            };
            let facing = crate::math::atan2_turns(z, x);
            self.rest(slot);
            let wound = self.wound_of(kind);
            self.live[slot] = born(kind, home, facing, place, map_origin, wound);
        }
    }

    /// Hurt a creature; the one that dies stays dead. What was taken.
    pub fn hurt(&mut self, slot: usize, damage: i32) -> i32 {
        let l = &mut self.live[slot];
        if !l.alive() {
            return 0;
        }
        let dealt = damage.clamp(0, l.health as i32);
        l.health -= dealt as i16;
        if l.health <= 0 {
            self.slain |= 1u64 << l.kind;
            l.act = 0;
            l.index = 0;
            l.stun = 0;
        } else {
            if dealt > 0 {
                l.brain.strike();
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
        if l.stun > 0 || l.grace > 0 || dealt <= 0 {
            return;
        }
        let full = health_of(l.kind as usize).max(1);
        let share = Fx::ratio(dealt, full);
        if share.raw() < tuning::bred_flinch_least().raw() {
            return;
        }
        if l.act == 3 {
            let spec = with_kind(l.kind as usize, |k| {
                k.actor
                    .kit
                    .get(l.index as usize)
                    .copied()
                    .flatten()
                    .map(|(s, _)| s)
            });
            if let Some(spec) = spec
                && strike::beat(&spec, l.act_a as i32) != Beat::Windup
            {
                return;
            }
        }
        let frames = tuning::bred_flinch_base()
            + share
                .mul(Fx::from_int(tuning::bred_flinch_scale()))
                .to_int();
        l.stun = frames
            .clamp(0, tuning::bred_flinch_max())
            .clamp(0, u8::MAX as i32) as u8;
    }
}

/// A fresh creature at its home, facing `facing`: **a clinger on the face
/// of the cliff it hangs from** (`homes::perch`), high above where a fighter
/// walks at its foot, and everything else on its floor.
fn born(kind: usize, home: V3, facing: Fx, place: &dyn Place, map_origin: V3, wound: u8) -> Live {
    with_kind(kind, |k| {
        let mut l = Live::EMPTY;
        l.kind = kind as u8;
        l.x = home.x.raw();
        l.y = home.y.raw();
        l.z = home.z.raw();
        if k.actor.caps.clings
            && home.y < Fx::from_int(crate::underfall::layout::SHELF_TOP - 1)
            && let Some(((x, z, rise), normal)) = homes::perch(kind)
        {
            let cm = |v: i32| Fx::from_raw(((v as i64 * 65536) / 100) as i32);
            let (px, pz) = (cm(x).sub(map_origin.x), cm(z).sub(map_origin.z));
            l.x = px.raw();
            l.z = pz.raw();
            l.y = place.floor(px, pz).add(cm(rise)).raw();
            l.surface = 1;
            l.wall = normal as u16;
        }
        l.health = (k.health - k.health * wound as i32 / 4).max(1) as i16;
        l.facing = super::actor::wrap_half(facing)
            .raw()
            .clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        l.brain = k.fresh;
        l
    })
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
    let (surface, bed) = place.water_column(at.x, at.z)?;
    let height = with_kind(l.kind as usize, |k| k.actor.height());
    (bed < surface).then(|| surface.sub(at.y.add(height)))
}

/// **A creature's boxes as it stands this frame**, posed by its own drive: the
/// body's parts, in the world. Returns how many were written.
pub fn boxes(l: &Live, now: i32, map_origin: V3, out: &mut [PartBox; MAX_PARTS]) -> usize {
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
/// **A swarm is hit as one body**: the balls a blow is tested against
/// ([`balls`]) are the creature's single body at the swarm's middle, with one
/// health. Members are not separately killable, and the ones drawn when it
/// dies are none: the body lies where it fell.
pub fn swarm_of(l: &Live) -> Option<super::swarm::SwarmRecord> {
    if !l.alive() {
        return None;
    }
    let s = TABLE[l.kind as usize].genome.mind.swarm;
    (s.count > 0).then_some(super::swarm::SwarmRecord {
        at: l.pos(),
        heading: l.facing(),
        spread: s.spread,
        count: s.count,
        swims: TABLE[l.kind as usize].genome.form.medium != super::Medium::Land,
    })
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
    swarm_of(l).map_or(0, |r| r.fill(now, place, out))
}

/// Half the extents (along, across, up), metres, of the one box a member of
/// the swarm of `kind` is drawn as: the biggest part of the creature's own
/// body at rest, so a member is the creature's torso and not a scaled copy
/// of all its boxes.
pub fn member_half(kind: usize) -> V3 {
    with_kind(kind, |k| k.member)
}

/// How many balls a creature is struck by, at most: a few down each part.
pub const MAX_BALLS: usize = MAX_PARTS * 3;

/// **A creature's body as balls**, for a blow to be tested against: up to
/// three down each part's length, as thick as the part. Returns how many.
pub fn balls(l: &Live, now: i32, map_origin: V3, out: &mut [(V3, Fx); MAX_BALLS]) -> usize {
    if !l.alive() {
        return 0;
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
            let thick = half.y.max(half.z).max(fx(1, 20));
            let c = body.centre(i);
            let u = body.axes[i];
            let along = half.x.sub(thick).max(Fx::ZERO);
            let count = if half.x.raw() > thick.raw() * 2 { 3 } else { 1 };
            for j in 0..count {
                let at = match (count, j) {
                    (3, 0) => c.sub(u.scale(along)),
                    (3, 2) => c.add(u.scale(along)),
                    _ => c,
                };
                out[n] = (a.to_world(at), thick);
                n += 1;
            }
        }
        k.posed = Some(Posed {
            from: (*l, now, origin),
            n,
            balls: *out,
        });
        n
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
    with_kind(l.kind as usize, |k| {
        if k.actor.genome.organ.magic != super::Magic::Stone {
            return None;
        }
        load(k, l, now, origin);
        k.actor.stone(place)
    })
}

/// Whether one of a creature's blow spheres reaches a fighter's column.
pub fn reaches(s: &strike::Sphere, feet: V3, tall: Fx, wide: Fx) -> bool {
    let flat = crate::math::wide_flat_dist(s.at, feet);
    if flat > s.radius.add(wide) {
        return false;
    }
    s.top() >= feet.y && s.bottom() <= feet.y.add(tall)
}
