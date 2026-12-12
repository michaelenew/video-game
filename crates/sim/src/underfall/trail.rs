//! **The thread**: what a hurt hunter leaves on its way home.
//!
//! The first sign of the herd ([`super::signs`]) is data -- a table of marks
//! that is the same on every machine and so keeps nothing. These are not:
//! where a wounded Brackenmaw has walked is a fact of the fight, so the marks
//! it leaves are kept, in a small ring in the snapshot ([`Trail`], on the
//! `World`), laid by the hunter as it goes
//! ([`crate::species::brackenmaw`], `home`) and read by whatever draws them
//! ([`marks`]) or names them (the play tool).
//!
//! **A ring, not a list**: [`MARKS`] places, the oldest overwritten. A fixed
//! array, so nothing is allocated; six bytes a mark, so the whole of it is
//! [`Trail::BYTES`] of the snapshot. Positions are decimetres in the world's
//! own frame, and are moved with it ([`Trail::shift`], from the hunter's
//! `FightDecl::shift`), which is what `tests/valley.rs`
//! (`a_change_of_frame_changes_nothing`) holds.
//!
//! The marks are for the Look lead to draw as decals on the ground, as
//! [`super::signs`] are: a dark wet patch for [`Kind::Blood`], a scraped
//! furrow along its yaw for [`Kind::Drag`] (the withered leg trailing).

use crate::fixed::Fx;
use crate::math::V3;
use crate::state::World;

/// How many marks the ring holds. The way home is about ninety metres and a
/// mark is laid every few; this is the way and a good part of a second.
pub const MARKS: usize = 32;

/// What a mark is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A dark wet patch where it bled, a hand to a foot across.
    Blood,
    /// A furrow in the mud where the withered leg trailed, along its yaw.
    Drag,
}

/// One mark as it is read: where it is on the map, in centimetres, its yaw (a
/// 16-bit turn, 0 along `+x`) and its size across, in centimetres -- the shape
/// of [`super::signs::Sign`], with its own kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub kind: Kind,
    pub x: i32,
    pub z: i32,
    pub yaw: u16,
    pub size: i32,
}

/// A mark as it is kept: decimetres in the world's frame, a yaw in 256ths of a
/// turn, and a kind and a size in one byte (bit 7 the kind, the rest the size
/// in decimetres). All zero is no mark.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Slot {
    x: i16,
    z: i16,
    yaw: u8,
    kind_size: u8,
}

/// The ring, in the snapshot. All zero until a hunter has bled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trail {
    slots: [Slot; MARKS],
    /// Where the next mark goes.
    next: u8,
    /// How many marks have ever been laid, to the cap of the ring.
    laid: u8,
}

impl Default for Trail {
    fn default() -> Trail {
        Trail::NONE
    }
}

fn dm(v: Fx) -> i16 {
    (((v.raw() as i64) * 10 + 32768) >> 16).clamp(i16::MIN as i64, i16::MAX as i64) as i16
}

impl Trail {
    /// No marks.
    pub const NONE: Trail = Trail {
        slots: [Slot {
            x: 0,
            z: 0,
            yaw: 0,
            kind_size: 0,
        }; MARKS],
        next: 0,
        laid: 0,
    };

    /// What the ring costs the snapshot, bytes.
    pub const BYTES: usize = std::mem::size_of::<Trail>();

    /// Nothing laid: what the checksum leaves out.
    pub fn is_blank(&self) -> bool {
        self.laid == 0
    }

    /// How many marks are on the ground.
    pub fn count(&self) -> usize {
        self.laid as usize
    }

    /// Forget every mark.
    pub fn clear(&mut self) {
        *self = Trail::NONE;
    }

    /// **Lay a mark** at `at` (world frame), pointing along `yaw` (a turn),
    /// `size` metres across (up to about twelve), the oldest going when the
    /// ring is full.
    pub fn lay(&mut self, kind: Kind, at: V3, yaw: Fx, size: Fx) {
        let big = ((size.raw() as i64 * 10) >> 16).clamp(1, 127) as u8;
        let flag = match kind {
            Kind::Blood => 0,
            Kind::Drag => 0x80,
        };
        self.slots[self.next as usize] = Slot {
            x: dm(at.x),
            z: dm(at.z),
            yaw: ((yaw.raw() >> 8) & 0xFF) as u8,
            kind_size: flag | big,
        };
        self.next = (self.next + 1) % MARKS as u8;
        self.laid = (self.laid + 1).min(MARKS as u8);
    }

    /// The most recent mark's place, if any: how far the hunter has gone since
    /// it bled is asked of this, so no position of the hunter's own is kept.
    pub fn last(&self) -> Option<V3> {
        if self.laid == 0 {
            return None;
        }
        let i = (self.next as usize + MARKS - 1) % MARKS;
        let s = self.slots[i];
        let metres = |dm: i16| Fx::from_raw((dm as i64 * 65536 / 10) as i32);
        Some(V3::new(metres(s.x), Fx::ZERO, metres(s.z)))
    }

    /// Every mark, oldest first, in the world's frame (`x`, `z` in
    /// centimetres) -- [`marks`] puts them on the map.
    pub fn each(&self) -> impl Iterator<Item = Mark> + '_ {
        let n = self.laid as usize;
        let start = (self.next as usize + MARKS - n) % MARKS;
        (0..n).map(move |k| {
            let s = self.slots[(start + k) % MARKS];
            Mark {
                kind: if s.kind_size & 0x80 != 0 {
                    Kind::Drag
                } else {
                    Kind::Blood
                },
                x: s.x as i32 * 10,
                z: s.z as i32 * 10,
                yaw: (s.yaw as u16) << 8,
                size: (s.kind_size & 0x7F) as i32 * 10,
            }
        })
    }

    /// **Move every mark by `d`**: a change of frame (`World::shift`).
    pub fn shift(&mut self, d: V3) {
        let (dx, dz) = (dm(d.x), dm(d.z));
        for s in self.slots[..].iter_mut() {
            if s.kind_size != 0 {
                s.x = s.x.wrapping_add(dx);
                s.z = s.z.wrapping_add(dz);
            }
        }
    }
}

/// **The marks on the ground now**, oldest first, in centimetres on the map
/// (the frame [`super::signs::SIGNS`] are in): what the renderer lays as
/// decals and the play tool names. Empty until a hurt hunter has gone home.
pub fn marks(w: &World) -> impl Iterator<Item = Mark> + '_ {
    let o = w.map_origin();
    let (ox, oz) = (
        ((o.x.raw() as i64 * 100) >> 16) as i32,
        ((o.z.raw() as i64 * 100) >> 16) as i32,
    );
    w.trail.each().map(move |m| Mark {
        x: m.x + ox,
        z: m.z + oz,
        ..m
    })
}
