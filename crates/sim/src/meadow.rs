//! **The Meadow: the middle tier of animals** (exploration 0039, decision
//! `docs/world/decisions/0007_the_middle_tier_is_the_meadow.md`).
//!
//! An animal further than [`tuning::meadow_near_cm`] from every fighter is not
//! a body in the world: it is a [`Record`] of thirty-two bytes in a [`Meadow`]
//! that is **not in the snapshot**. The snapshot holds one [`Link`], sixteen
//! bytes, hashed only when it is on.
//!
//! **How the world and the Meadow talk**, and why it agrees between peers:
//!
//! - The Meadow is stepped only on a **confirmed** frame -- one every peer has
//!   all the inputs of, which a rollback never re-runs -- in order, from the
//!   world as it stood at that frame ([`Meadow::confirm`], driven by
//!   `regions::Ledger`, which already sees every confirmed frame).
//! - What it decides to say to the world is a [`Report`] (*bring this one in*,
//!   *take that one back*), **due at `confirmed + `[`LAG`]**. It stays on the
//!   animal's own record until then (`pending`, with its due frame, which is
//!   the Meadow's tape: an animal has at most one in flight, a pack is one
//!   herd, so sixteen at most), and [`Meadow::due`] reads the reports due at
//!   a frame off it. The world takes those for the frame it is making
//!   ([`World::advance_fed`]); a rollback that makes the frame again reads
//!   the same bytes, because the Meadow has only stepped through a frame no
//!   rollback can reach.
//! - The 14 frames of lag are the rollback window (12) and two spare: a
//!   report is never due at a frame this peer has already made.
//! - A **middle step reads no fighter and no world** ([`step_mid`]'s signature
//!   is the guarantee). Fighters enter only through the distance test in
//!   [`Meadow::confirm`], on the confirmed world.
//!
//! **What the middle rule is**: one shared sway per herd, and every animal an
//! offset in the herd's formation, so a herd keeps its spacing however it
//! drifts (a free sway per animal popped a body 0.85-0.92 m when promoted; the
//! shared one 0.21 m). **A herd comes in whole and goes back whole**: when one
//! of its animals is near every record of it is promoted on the same frame,
//! standing in formation; one at a time they came in among bodies that had
//! wandered, and the near pack's keep-apart shoved the new one.
//!
//! **The near tier's limit stands**: the world has one `Pack` of one species
//! (`docs/design/exploration/0039_many_lives.md` section 5). A second herd
//! cannot come in while a first is in; it stays a record until the first has
//! gone back ([`Meadow::deferred`] counts the frames it waited).
//!
//! **What a late joiner needs** is [`Meadow::checkpoint`]: the records and the
//! frame (the reports still in flight are on the records), which travels with
//! the world's bytes on every path that sends them (`net::raw::carry_bytes`).
//!
//! No floats, no allocation in a frame, no I/O.

use crate::arena::ArenaId;
use crate::critter::{Critter, CritterField, Critters, is};
use crate::fixed::{Fx, sin_turns};
use crate::lore::Lore;
use crate::math::V3;
use crate::pack::{self, Pack};
use crate::species::SpeciesId;
use crate::state::{MAX_PLAYERS, World};
use crate::tuning;

/// The most herds the Meadow holds.
pub const MAX_HERDS: usize = 4;
/// The most animals a herd holds: one pack's critter slots, half a world's.
pub const HERD: usize = 16;
/// The most animals the Meadow holds.
pub const MAX_ANIMALS: usize = MAX_HERDS * HERD;
/// The delivery lag: the 12-frame rollback window plus two.
pub const LAG: u32 = 14;
/// Reports one frame can have due: a pack is one herd, and an animal has one
/// in flight.
pub const PER_DUE: usize = HERD;

/// Where an animal is in its life with the world.
pub mod tier {
    /// A record: stepped by the formation rule.
    pub const MID: u8 = 0;
    /// A promotion is on the tape; the record walks on until it is due.
    pub const PROMOTING: u8 = 1;
    /// A body in the world.
    pub const NEAR: u8 = 2;
    /// A demotion is on the tape; the body is still in the world until due.
    pub const DEMOTING: u8 = 3;
    /// Died as a body. It stays dead.
    pub const DEAD: u8 = 4;
}

/// What the snapshot holds of the Meadow: that it is on, and a fold of every
/// report the world has taken, so a Meadow that told two peers different
/// things shows in the checksum at once.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Link {
    pub on: bool,
    pub fed: u64,
}

impl Link {
    pub const OFF: Link = Link { on: false, fed: 0 };
}

pub const PROMOTE: u8 = 1;
pub const DEMOTE: u8 = 2;

/// One thing the Meadow tells the world, due at a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Report {
    pub due: u32,
    pub what: u8,
    pub herd: u8,
    /// Which of the herd's critter slots.
    pub slot: u8,
    pub kind: u8,
    /// Map centimetres, already carried forward to the due frame.
    pub x: i32,
    pub z: i32,
    pub yaw: u16,
}

impl Report {
    const NONE: Report = Report {
        due: 0,
        what: 0,
        herd: 0,
        slot: 0,
        kind: 0,
        x: 0,
        z: 0,
        yaw: 0,
    };

    fn word(&self) -> u64 {
        (self.due as u64)
            ^ (self.what as u64) << 32
            ^ (self.herd as u64) << 40
            ^ (self.slot as u64) << 44
            ^ (self.kind as u64) << 52
            ^ (self.x as u32 as u64).rotate_left(7)
            ^ (self.z as u32 as u64).rotate_left(23)
            ^ (self.yaw as u64) << 48
    }
}

/// One animal, thirty-two bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(C)]
pub struct Record {
    /// Map centimetres.
    pub x: i32,
    pub z: i32,
    /// Centimetres a frame, as of its last step.
    pub vx: i16,
    pub vz: i16,
    pub yaw: u16,
    pub id: u16,
    /// Frames at rest (a body) or frames left to a hand-over (pending).
    pub aux: u16,
    pub herd: u8,
    /// Its critter slot in the world, and its place in the formation.
    pub slot: u8,
    pub kind: u8,
    pub tier: u8,
    /// Health, a whole percent of its species' (a body that is handed back
    /// is whole, so a record's is 100 today; carried so a reader never has
    /// to assume it).
    pub hp: u8,
    /// What it is doing, coarsely: [`mood`].
    pub mood: u8,
    /// **The report in flight**, when `tier` is promoting or demoting: where
    /// a promoted animal is to stand when it is due (`aux` frames after
    /// `Meadow::through`). Map centimetres.
    pub px: i32,
    pub pz: i32,
}

/// **A record's mood**, the coarsest honest version of the Lakestilts'
/// head-up and bolting: set by the Meadow as it steps, from nothing but
/// confirmed positions.
pub mod mood {
    /// Nobody asking anywhere near: head down.
    pub const CALM: u8 = 0;
    /// An asker (a fighter, a hunter) inside twice the promote line: head up.
    pub const ALERT: u8 = 1;
    /// Walking back to its place at more than the sway asks, as a herd that
    /// has just been handed back does: moving off in a hurry.
    pub const FLEEING: u8 = 2;
}

const _: () = assert!(std::mem::size_of::<Record>() <= 32);

/// **A herd the Meadow keeps**, level data: where it lives, what it is, how
/// it stands and how it drifts. Judged by looking and by `tests/meadow.rs`.
#[derive(Clone, Copy, Debug)]
pub struct Herd {
    pub species: SpeciesId,
    /// Map metres.
    pub home: (i32, i32),
    /// The way it faces, a direction on the map.
    pub facing: (i32, i32),
    /// Rows of three this far apart, centimetres.
    pub spacing: i32,
    /// How far the shared sway carries the formation either way, centimetres.
    pub sway: i32,
}

/// The Underfall's three herds: the near shallows, where the way down ends
/// (`underfall::HERD_HOME`, 101 m from the Lip: inside the near line, so it
/// is in the world from the first frames and is the herd watched from
/// cover), and two more on the lake's ring far off it, west and south-east,
/// which the Lip does not see. 480 m and more apart, so no fighter is
/// within the near line of two.
static UNDERFALL: [Herd; 3] = [
    Herd {
        species: SpeciesId::LAKESTILTS,
        home: crate::underfall::HERD_HOME,
        facing: (0, -1),
        spacing: 300,
        sway: 1800,
    },
    Herd {
        species: SpeciesId::LAKESTILTS,
        // Clear of the giant tree's west root, which came down through (-262, 530)
        // where the herd stood until 2026-12-24.
        home: (-227, 545),
        facing: (1, 0),
        spacing: 300,
        sway: 1800,
    },
    Herd {
        species: SpeciesId::LAKESTILTS,
        home: (160, 700),
        facing: (0, -1),
        spacing: 300,
        sway: 1800,
    },
];

/// The herds a place keeps in the Meadow.
pub fn herds_of(arena: ArenaId) -> &'static [Herd] {
    if crate::underfall::is(arena) {
        &UNDERFALL
    } else {
        &[]
    }
}

/// How many animals a herd has: its species' muster.
pub fn count_of(herd: &Herd) -> usize {
    let sp = herd.species.get();
    sp.pack.map_or(0, |d| {
        d.muster
            .iter()
            .map(|(_, n)| *n as usize)
            .sum::<usize>()
            .min(HERD)
    })
}

/// The kind of critter in a herd's `slot`: its place in the muster table.
fn kind_of(herd: &Herd, slot: usize) -> u8 {
    let Some(decl) = herd.species.get().pack else {
        return 0;
    };
    let mut n = 0usize;
    for (kind, count) in decl.muster {
        for _ in 0..*count {
            if n == slot {
                return *kind;
            }
            n += 1;
        }
    }
    0
}

/// **One record as a reader sees it** ([`Meadow::records`]).
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The record's id: stable across promotion and demotion.
    pub id: u16,
    pub herd: u8,
    pub slot: u8,
    pub kind: u8,
    pub species: SpeciesId,
    /// Feet, in the world's coordinates, on the ground.
    pub pos: V3,
    /// Metres a second, flat.
    pub vel: V3,
    pub yaw: u16,
    /// Whole percent of its health.
    pub hp: u8,
    /// [`mood`].
    pub mood: u8,
}

/// The Meadow, held beside `regions::Ledger` (in it), outside the snapshot.
#[derive(Clone)]
pub struct Meadow {
    /// Whether it is running a place at all.
    pub live: bool,
    pub animals: [Record; MAX_ANIMALS],
    pub n: usize,
    /// Herd homes, map centimetres, and each herd's formation.
    herds: [HerdCm; MAX_HERDS],
    pub herd_count: usize,
    /// The last confirmed frame stepped.
    pub through: u32,
    /// Reports in flight: the animals promoting or demoting. Derived, kept
    /// so a frame with none costs nothing to ask.
    flying: u8,
    // Counters, not state: never hashed, never sent. A test asks they are 0.
    pub promoted: u32,
    pub demoted: u32,
    /// A report whose due frame was not past the head: it would have been late.
    pub late: u32,
    /// Something the rules say cannot happen did.
    pub violations: u32,
    /// Frames a herd that wanted in waited for another to go out.
    pub deferred: u32,
}

#[derive(Clone, Copy, Default)]
struct HerdCm {
    x: i32,
    z: i32,
    spacing: i32,
    sway: i32,
    yaw: u16,
    count: u8,
    species: u8,
}

/// Where the formation says animal `slot` of a herd is on `frame`: the herd's
/// home, its place in the rows, and one slow sway the whole herd shares.
/// **A function of its arguments alone: no fighter, no world.**
fn target(h: &HerdCm, herd: u8, slot: u8, frame: u32) -> (i32, i32) {
    let row = (slot / 3) as i32 * h.spacing;
    let col = (slot % 3) as i32 * h.spacing - h.spacing;
    let a = frame.wrapping_mul(29).wrapping_add(herd as u32 * 4999) & 0xFFFF;
    let b = frame.wrapping_mul(17).wrapping_add(herd as u32 * 2711) & 0xFFFF;
    let sx = sin_turns(Fx::from_raw(a as i32)).raw() as i64;
    let sz = sin_turns(Fx::from_raw(b as i32)).raw() as i64;
    (
        h.x + col + ((sx * h.sway as i64) >> 16) as i32,
        h.z - row + ((sz * h.sway as i64) >> 16) as i32,
    )
}

/// The farthest a record is moved in one step toward where the formation says
/// it should be, centimetres: well over what the sway asks (about 20), so the
/// sway is never held back, and little enough that a body just handed back
/// walks to its place rather than jumping to it.
const CATCH_UP: i64 = 32;

/// **The middle step.** One animal, one frame. It takes no `World` and no
/// fighter: the type is the guarantee that a middle animal's future does not
/// depend on anyone's input.
fn step_mid(r: &mut Record, h: &HerdCm, frame: u32) {
    if (frame.wrapping_add(r.id as u32)) & 3 != 0 {
        return;
    }
    let (tx, tz) = target(h, r.herd, r.slot, frame);
    let dx = ((tx - r.x) as i64).clamp(-CATCH_UP, CATCH_UP) as i32;
    let dz = ((tz - r.z) as i64).clamp(-CATCH_UP, CATCH_UP) as i32;
    r.vx = (dx / 4) as i16;
    r.vz = (dz / 4) as i16;
    r.x += dx;
    r.z += dz;
}

/// The frame an animal's record was last stepped at, as of `frame`.
fn stamp(id: u16, frame: u32) -> u32 {
    // Wrapping: in the first three frames the last step was "before frame 0",
    // and `at` subtracts wrapping too, so the difference comes out right.
    frame.wrapping_sub(frame.wrapping_add(id as u32) & 3)
}

/// **Where a middle animal is at `at`**, given its record as of `frame`: the
/// one extrapolation, used by a report and by what is drawn.
pub fn at(r: &Record, frame: u32, at: u32) -> (i32, i32) {
    let d = at.wrapping_sub(stamp(r.id, frame)) as i32;
    (r.x + r.vx as i32 * d, r.z + r.vz as i32 * d)
}

fn cm(v: Fx) -> i64 {
    (v.raw() as i64 * 100) >> 16
}

/// Squared flat speed in raw units, small so a body at rest reads zero.
fn cm_len2(v: V3) -> i64 {
    let (x, z) = (v.x.raw() as i64 >> 10, v.z.raw() as i64 >> 10);
    x * x + z * z
}

impl Meadow {
    /// A Meadow running nothing.
    pub fn blank() -> Meadow {
        Meadow {
            live: false,
            animals: [Record::default(); MAX_ANIMALS],
            n: 0,
            herds: [HerdCm::default(); MAX_HERDS],
            herd_count: 0,
            through: 0,
            flying: 0,
            promoted: 0,
            demoted: 0,
            late: 0,
            violations: 0,
            deferred: 0,
        }
    }

    /// **The Meadow of the place a world is in**, as it stands at the world's
    /// frame: every herd of the place in formation, all of them records. A
    /// pure function of the arena and the frame, so every peer that opens it
    /// from the same world has the same one.
    pub fn open(w: &World) -> Meadow {
        let mut m = Meadow::blank();
        let herds = herds_of(w.arena);
        m.live = w.meadow.on && !herds.is_empty();
        m.through = w.frame;
        if !m.live {
            return m;
        }
        for (hi, herd) in herds.iter().take(MAX_HERDS).enumerate() {
            let facing = V3::new(
                Fx::from_int(herd.facing.0),
                Fx::ZERO,
                Fx::from_int(herd.facing.1),
            );
            m.herds[hi] = HerdCm {
                x: herd.home.0 * 100,
                z: herd.home.1 * 100,
                spacing: herd.spacing,
                sway: herd.sway,
                yaw: pack::yaw_of(facing),
                count: count_of(herd) as u8,
                species: herd.species.0,
            };
            m.herd_count = hi + 1;
            for slot in 0..count_of(herd) {
                let h = m.herds[hi];
                let (x, z) = target(&h, hi as u8, slot as u8, w.frame);
                m.animals[m.n] = Record {
                    x,
                    z,
                    vx: 0,
                    vz: 0,
                    yaw: h.yaw,
                    id: m.n as u16,
                    aux: 0,
                    herd: hi as u8,
                    slot: slot as u8,
                    kind: kind_of(herd, slot),
                    tier: tier::MID,
                    px: 0,
                    pz: 0,
                    hp: 100,
                    mood: mood::CALM,
                };
                m.n += 1;
            }
        }
        m
    }

    /// **Keep the Meadow for a confirmed world**: open it if the world has
    /// one and this does not match, close it if the world has none, and step
    /// it over `w`'s frame. What `regions::Ledger` calls for every confirmed
    /// frame, in order. `head` is the newest frame this peer has made.
    pub fn keep(&mut self, w: &World, head: u32) {
        if !w.meadow.on {
            if self.live {
                *self = Meadow::blank();
            }
            return;
        }
        // A fresh fight (the world's frame went back), or one that never had
        // a Meadow here: open it as the world stands.
        if !self.live || w.frame < self.through {
            *self = Meadow::open(w);
        }
        self.confirm(w.frame, w, head);
    }

    /// **Step the Meadow over one confirmed frame**, `frame`, from `w`, the
    /// world as it stood at that frame once confirmed. A frame already stepped
    /// is nothing (a checkpoint begins at one). `head` is the newest frame
    /// this peer has made: a report due at or before the next frame it will
    /// make would be late, and is counted.
    ///
    /// The hand-over decisions read the world (fighters, the near bodies);
    /// [`step_mid`] reads nothing.
    pub fn confirm(&mut self, frame: u32, w: &World, head: u32) {
        if frame <= self.through {
            return;
        }
        if frame != self.through + 1 {
            // A frame skipped is a Meadow that missed what happened in it.
            self.violations += 1;
        }
        self.through = frame;
        // The knobs as the confirmed world had them, not the head's.
        crate::oven::adopt(&w.edits);
        let (near, far, rest) = (
            tuning::meadow_near_cm(),
            tuning::meadow_far_cm(),
            tuning::meadow_rest(),
        );
        let origin = w.map_origin();
        let mut fighters = [(0i64, 0i64); MAX_PLAYERS + crate::monster::MAX_MONSTERS];
        let mut nf = 0;
        // **A hunter is an asker too**: a creature of the world, alive, asks
        // for the animals round it exactly as a fighter does, so a herd it is
        // hunting is stepped in full wherever the players are. **Only while
        // it hunts**: the Brackenmaw calm on its loop is the place's
        // (`World::resident`) and asks for nothing, or the home herd would
        // never go back to records.
        for mon in w.monsters.iter().flatten() {
            let hunting = mon.species != crate::species::SpeciesId::BRACKENMAW
                || crate::species::brackenmaw::hunting(mon);
            if mon.alive() && hunting {
                let q = mon.pos.add(origin);
                fighters[nf] = (cm(q.x), cm(q.z));
                nf += 1;
            }
        }
        for (i, p) in w.players.iter().enumerate() {
            if w.is_present(i) {
                let q = p.pos.add(origin);
                fighters[nf] = (cm(q.x), cm(q.z));
                nf += 1;
            }
        }
        let fighters = &fighters[..nf];
        let nearest = |x: i64, z: i64| {
            fighters
                .iter()
                .map(|&(fx, fz)| (fx - x).pow(2) + (fz - z).pow(2))
                .min()
                .unwrap_or(i64::MAX)
        };
        // Which herd has bodies in the world, if any: one pack at a time.
        let mut busy: Option<u8> = None;
        for r in &self.animals[..self.n] {
            if matches!(r.tier, tier::PROMOTING | tier::NEAR | tier::DEMOTING) {
                busy = Some(r.herd);
                break;
            }
        }
        // **A herd comes in whole**: when any animal of it is nearer than the
        // line, every record of it still in the Meadow is promoted on the
        // same frame, standing in formation. One at a time they came in
        // among bodies that had already wandered, and the near pack's
        // keep-apart shoved the new one by up to 0.9 m.
        let mut wake: Option<u8> = None;
        for r in &self.animals[..self.n] {
            if r.tier == tier::MID
                && (frame.wrapping_add(r.id as u32)) & 3 == 0
                && nearest(r.x as i64, r.z as i64) < near * near
            {
                if busy.is_some_and(|b| b != r.herd) {
                    self.deferred += 1;
                } else if wake.is_none() {
                    wake = Some(r.herd);
                }
            }
        }
        let herds = self.herds;
        // Per herd: a whole body still near somebody, and a whole one that has
        // rested far from everybody.
        let mut kept = [false; MAX_HERDS];
        let mut going = [false; MAX_HERDS];
        for i in 0..self.n {
            let r = &mut self.animals[i];
            let h = &herds[r.herd as usize];
            match r.tier {
                tier::MID => {
                    step_mid(r, h, frame);
                    if (frame.wrapping_add(r.id as u32)) & 3 == 0 {
                        r.mood = if nearest(r.x as i64, r.z as i64) < 4 * near * near {
                            mood::ALERT
                        } else if r.vx.abs().max(r.vz.abs()) > 6 {
                            mood::FLEEING
                        } else {
                            mood::CALM
                        };
                    }
                    if wake == Some(r.herd) {
                        // Where this record will stand when the body does: run
                        // the same rule on a copy over the frames between.
                        // Not a straight line on its velocity, which a record
                        // still walking back to its place (just demoted)
                        // does not keep (a metre of pop, seen).
                        let mut ahead = *r;
                        for f in frame + 1..=frame + LAG {
                            step_mid(&mut ahead, h, f);
                        }
                        r.px = ahead.x;
                        r.pz = ahead.z;
                        r.tier = tier::PROMOTING;
                        r.aux = LAG as u16;
                        self.promoted += 1;
                        self.flying += 1;
                        if frame + LAG <= head + 1 {
                            self.late += 1;
                        }
                    }
                }
                tier::PROMOTING => {
                    step_mid(r, h, frame);
                    r.aux -= 1;
                    if r.aux == 0 {
                        self.flying -= 1;
                        if w.critters[r.slot as usize].present() {
                            r.tier = tier::NEAR;
                            r.aux = 0;
                        } else {
                            r.tier = tier::MID;
                            self.violations += 1;
                        }
                    }
                }
                tier::NEAR => {
                    let c = &w.critters[r.slot as usize];
                    if !c.present() || !c.alive() {
                        r.tier = tier::DEAD;
                        continue;
                    }
                    let still = c.state == is::PROWL && cm_len2(c.vel) < 25;
                    r.aux = if still { r.aux.saturating_add(1) } else { 0 };
                    // Never a hurt body: a hurt one is left out and stays. One
                    // whole body at rest for the rest, and every whole one
                    // far from everyone, and the herd goes (below).
                    let whole = c.health as i32
                        >= crate::critter::stat(c_species(w), c.kind, CritterField::Health);
                    if whole {
                        let p = c.pos.add(origin);
                        let far_enough = nearest(cm(p.x), cm(p.z)) > far * far;
                        if !far_enough {
                            kept[r.herd as usize] = true;
                        } else if r.aux as u32 >= rest {
                            going[r.herd as usize] = true;
                        }
                    }
                }
                tier::DEMOTING => {
                    r.aux -= 1;
                    if r.aux == 0 {
                        self.flying -= 1;
                        if w.critters[r.slot as usize].present() {
                            self.violations += 1;
                        }
                        r.tier = tier::MID;
                    }
                }
                _ => {}
            }
        }
        // **A herd goes back whole**, as it came in: when one whole body of it
        // has stood at rest for the Oven's rest, far from everyone, and every
        // whole body is far from everyone, all of them are handed back on the
        // same frame, so none is left behind to be stood among when the herd
        // next comes in.
        for herd in 0..MAX_HERDS {
            if !going[herd] || kept[herd] {
                continue;
            }
            for r in self.animals[..self.n].iter_mut() {
                if r.herd as usize != herd || r.tier != tier::NEAR {
                    continue;
                }
                let c = &w.critters[r.slot as usize];
                let whole = c.health as i32
                    >= crate::critter::stat(c_species(w), c.kind, CritterField::Health);
                if !whole {
                    continue;
                }
                let p = c.pos.add(origin);
                r.x = cm(p.x) as i32;
                r.z = cm(p.z) as i32;
                r.yaw = c.yaw;
                r.vx = 0;
                r.vz = 0;
                r.hp = 100;
                r.mood = mood::CALM;
                r.tier = tier::DEMOTING;
                r.aux = LAG as u16;
                self.demoted += 1;
                self.flying += 1;
                if frame + LAG <= head + 1 {
                    self.late += 1;
                }
            }
        }
    }

    /// **The reports due at `frame`**, the frame about to be made, in animal
    /// order: what the world takes. The Meadow's tape, read off the records
    /// that still have one in flight. A pure function of the Meadow, which
    /// has stepped only through frames no rollback can reach.
    pub fn due(&self, frame: u32) -> ([Report; PER_DUE], usize) {
        let mut out = [Report::NONE; PER_DUE];
        let mut n = 0;
        if self.flying == 0 {
            return (out, 0);
        }
        for r in &self.animals[..self.n] {
            if matches!(r.tier, tier::PROMOTING | tier::DEMOTING)
                && self.through + r.aux as u32 == frame
                && n < PER_DUE
            {
                out[n] = Report {
                    due: frame,
                    what: if r.tier == tier::PROMOTING {
                        PROMOTE
                    } else {
                        DEMOTE
                    },
                    herd: r.herd,
                    slot: r.slot,
                    kind: r.kind,
                    x: r.px,
                    z: r.pz,
                    yaw: r.yaw,
                };
                n += 1;
            }
        }
        (out, n)
    }

    /// **What is drawn** for animal `i` at head frame `g`: the confirmed
    /// record carried forward.
    pub fn drawn(&self, i: usize, g: u32) -> (i32, i32) {
        at(&self.animals[i], self.through, g)
    }

    /// **Is this animal a record, not a body, at `frame`?** The one rule:
    /// not once the report that brings it in is due, and again once the
    /// report that takes it back is.
    pub fn is_record(&self, r: &Record, frame: u32) -> bool {
        let due = self.through + r.aux as u32;
        match r.tier {
            tier::MID => true,
            tier::PROMOTING => due > frame,
            tier::DEMOTING => due <= frame,
            _ => false,
        }
    }

    /// **Every animal that is a record now, as a reader sees it** (the
    /// renderer, the rig's eye, `obs`): in the world's coordinates, carried to
    /// the world's frame, set on the ground, with its step as a velocity. The
    /// one source; nothing allocates.
    pub fn records<'a>(&'a self, w: &'a World) -> impl Iterator<Item = Seen> + 'a {
        let herds = herds_of(w.arena);
        let live = self.live && w.meadow.on;
        let origin = w.map_origin();
        let ground = w.terrain();
        let frame = w.frame;
        let n = if live { self.n } else { 0 };
        self.animals[..n]
            .iter()
            .enumerate()
            .filter_map(move |(i, r)| {
                if r.herd as usize >= MAX_HERDS.min(herds.len())
                    || r.slot as usize >= HERD
                    || !self.is_record(r, frame)
                {
                    return None;
                }
                let (x, z) = self.drawn(i, frame);
                let (x, z) = (
                    crate::arena::cm(x).sub(origin.x),
                    crate::arena::cm(z).sub(origin.z),
                );
                let y = ground.ground_under(V3::new(x, Fx::ZERO, z));
                // A record's step, in metres a second.
                let per_second = |v: i16| Fx::from_raw(v as i32 * 60 * 65536 / 100);
                Some(Seen {
                    id: r.id,
                    herd: r.herd,
                    slot: r.slot,
                    kind: r.kind,
                    species: herds[r.herd as usize].species,
                    pos: V3::new(x, y, z),
                    vel: V3::new(per_second(r.vx), Fx::ZERO, per_second(r.vz)),
                    yaw: r.yaw,
                    hp: r.hp,
                    mood: r.mood,
                })
            })
    }

    /// A hash of everything the Meadow holds that peers must agree on.
    pub fn digest(&self) -> u64 {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut put = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x100_0000_01b3);
        };
        put(self.live as u64);
        put(self.through as u64);
        put(self.n as u64);
        put(self.herd_count as u64);
        for h in &self.herds[..self.herd_count] {
            put(h.x as u32 as u64 | (h.z as u32 as u64) << 32);
            put(h.spacing as u32 as u64 | (h.sway as u32 as u64) << 32);
            put(h.yaw as u64 | (h.count as u64) << 16 | (h.species as u64) << 24);
        }
        for r in &self.animals[..self.n] {
            put(r.x as u32 as u64 | (r.z as u32 as u64) << 32);
            put(r.vx as u16 as u64 | (r.vz as u16 as u64) << 16 | (r.yaw as u64) << 32);
            put(r.id as u64
                | (r.aux as u64) << 16
                | (r.herd as u64) << 32
                | (r.slot as u64) << 40
                | (r.kind as u64) << 48
                | (r.tier as u64) << 56);
            put(r.px as u32 as u64 | (r.pz as u32 as u64) << 32);
            put(r.hp as u64 | (r.mood as u64) << 8);
        }
        h
    }

    /// **The late-join message**: the Meadow as it stands, to bytes. The
    /// frame, the herds, the records (the reports still in flight are on them),
    /// and the digest of all of it to be checked at
    /// the far end. Not a frame path: it allocates.
    pub fn checkpoint(&self, out: &mut Vec<u8>) {
        out.clear();
        out.push(self.live as u8);
        out.extend_from_slice(&self.through.to_le_bytes());
        out.push(self.herd_count as u8);
        for h in &self.herds[..self.herd_count] {
            out.extend_from_slice(&h.x.to_le_bytes());
            out.extend_from_slice(&h.z.to_le_bytes());
            out.extend_from_slice(&h.spacing.to_le_bytes());
            out.extend_from_slice(&h.sway.to_le_bytes());
            out.extend_from_slice(&h.yaw.to_le_bytes());
            out.push(h.count);
            out.push(h.species);
        }
        out.extend_from_slice(&(self.n as u16).to_le_bytes());
        for r in &self.animals[..self.n] {
            out.extend_from_slice(&r.x.to_le_bytes());
            out.extend_from_slice(&r.z.to_le_bytes());
            out.extend_from_slice(&r.vx.to_le_bytes());
            out.extend_from_slice(&r.vz.to_le_bytes());
            out.extend_from_slice(&r.yaw.to_le_bytes());
            out.extend_from_slice(&r.id.to_le_bytes());
            out.extend_from_slice(&r.aux.to_le_bytes());
            out.extend_from_slice(&[r.herd, r.slot, r.kind, r.tier]);
            out.extend_from_slice(&r.px.to_le_bytes());
            out.extend_from_slice(&r.pz.to_le_bytes());
            out.extend_from_slice(&[r.hp, r.mood]);
        }
        out.extend_from_slice(&self.digest().to_le_bytes());
    }

    /// The other end of [`Meadow::checkpoint`]; `None` for anything that is
    /// not exactly one, or whose digest is not what was said.
    pub fn from_checkpoint(bytes: &[u8]) -> Option<Meadow> {
        let mut m = Meadow::blank();
        let mut at = 0usize;
        let mut take = |n: usize| {
            let s = bytes.get(at..at + n)?;
            at += n;
            Some(s)
        };
        m.live = match take(1)?[0] {
            0 => false,
            1 => true,
            _ => return None,
        };
        m.through = u32::from_le_bytes(take(4)?.try_into().ok()?);
        m.herd_count = take(1)?[0] as usize;
        if m.herd_count > MAX_HERDS {
            return None;
        }
        for i in 0..m.herd_count {
            let h = &mut m.herds[i];
            h.x = i32::from_le_bytes(take(4)?.try_into().ok()?);
            h.z = i32::from_le_bytes(take(4)?.try_into().ok()?);
            h.spacing = i32::from_le_bytes(take(4)?.try_into().ok()?);
            h.sway = i32::from_le_bytes(take(4)?.try_into().ok()?);
            h.yaw = u16::from_le_bytes(take(2)?.try_into().ok()?);
            let cs = take(2)?;
            h.count = cs[0];
            h.species = cs[1];
        }
        m.n = u16::from_le_bytes(take(2)?.try_into().ok()?) as usize;
        if m.n > MAX_ANIMALS {
            return None;
        }
        for i in 0..m.n {
            let r = &mut m.animals[i];
            r.x = i32::from_le_bytes(take(4)?.try_into().ok()?);
            r.z = i32::from_le_bytes(take(4)?.try_into().ok()?);
            r.vx = i16::from_le_bytes(take(2)?.try_into().ok()?);
            r.vz = i16::from_le_bytes(take(2)?.try_into().ok()?);
            r.yaw = u16::from_le_bytes(take(2)?.try_into().ok()?);
            r.id = u16::from_le_bytes(take(2)?.try_into().ok()?);
            r.aux = u16::from_le_bytes(take(2)?.try_into().ok()?);
            let t = take(4)?;
            (r.herd, r.slot, r.kind, r.tier) = (t[0], t[1], t[2], t[3]);
            r.px = i32::from_le_bytes(take(4)?.try_into().ok()?);
            r.pz = i32::from_le_bytes(take(4)?.try_into().ok()?);
            let hm = take(2)?;
            (r.hp, r.mood) = (hm[0], hm[1]);
            if r.herd as usize >= m.herd_count.max(1) || r.slot as usize >= HERD {
                return None;
            }
            if matches!(r.tier, tier::PROMOTING | tier::DEMOTING) {
                m.flying += 1;
            }
        }
        let said = u64::from_le_bytes(take(8)?.try_into().ok()?);
        if at != bytes.len() || said != m.digest() {
            return None;
        }
        Some(m)
    }
}

fn c_species(w: &World) -> &'static crate::species::Species {
    w.critters.sp()
}

/// **The world's half**: take what is due this frame. Called before the
/// frame's step; a pure function of the snapshot and the reports.
pub fn apply(w: &mut World, reports: &[Report]) {
    for r in reports {
        w.meadow.fed = w.meadow.fed.rotate_left(5) ^ r.word();
        let Some(herd) = herds_of(w.arena).get(r.herd as usize) else {
            continue;
        };
        let sp = herd.species.get();
        let Some(decl) = sp.pack else { continue };
        let slot = r.slot as usize;
        if slot >= crate::critter::MAX_CRITTERS {
            continue;
        }
        match r.what {
            PROMOTE => {
                let origin = w.map_origin();
                // Exact division: centimetres to 16.16 metres.
                let fx = |cm: i32| Fx::from_raw(((cm as i64) * 65536 / 100) as i32);
                let (x, z) = (fx(r.x).sub(origin.x), fx(r.z).sub(origin.z));
                let ground = w.terrain().ground_under(V3::new(x, Fx::ZERO, z));
                if w.pack.is_none() {
                    let (hx, hz) = (
                        Fx::from_int(herd.home.0).sub(origin.x),
                        Fx::from_int(herd.home.1).sub(origin.z),
                    );
                    let home = V3::new(hx, w.terrain().ground_under(V3::new(hx, Fx::ZERO, hz)), hz);
                    w.pack = Some(Pack::new(herd.species, home));
                    w.critters = Critters {
                        species: herd.species,
                        all: [Critter::EMPTY; crate::critter::MAX_CRITTERS],
                    };
                    w.lore = Lore::of(herd.species);
                }
                let mut c = Critter::new(sp, r.kind, V3::new(x, ground, z), r.yaw);
                // The clock from the frame and the slot, as `begin_hunt` does,
                // so a herd does not move in unison.
                c.clock = (w.frame.wrapping_add(slot as u32 * 37)) as u16;
                w.critters[slot] = c;
                if let Some(p) = w.pack.as_mut() {
                    p.mustered = p.mustered.saturating_add(1);
                    if decl.leader == Some(r.kind) && p.leader == pack::NONE {
                        p.leader = slot as u8;
                        w.critters[slot].set(crate::critter::flag::LEADER, true);
                    }
                }
            }
            DEMOTE => {
                if w.critters[slot].present() {
                    w.critters[slot] = Critter::EMPTY;
                    if let Some(p) = w.pack.as_mut() {
                        p.mustered = p.mustered.saturating_sub(1);
                        if p.leader as usize == slot {
                            p.leader = pack::NONE;
                        }
                    }
                }
                if !w.critters.any() {
                    w.pack = None;
                    w.critters = Critters::NONE;
                    w.lore = Lore::NONE;
                }
            }
            _ => {}
        }
    }
}

impl World {
    /// [`World::advance_with`], **fed the Meadow's reports due this frame**
    /// (`Meadow::due`, by way of `regions::Ledger::reports`). A world with no
    /// Meadow on takes none.
    pub fn advance_fed<const N: usize>(
        &mut self,
        wire: [crate::Input; N],
        due: &[crate::crowd::Aggregate],
        reports: &[Report],
    ) {
        if self.meadow.on && !reports.is_empty() {
            // The rules before anything reads a knob, as `advance_with` does.
            crate::oven::adopt(&self.edits);
            apply(self, reports);
        }
        self.advance_with(wire, due);
    }
}
