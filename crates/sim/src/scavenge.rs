//! **The Novice, and what the wreck lends it** (systems cut B,
//! `docs/world/systems/cut-b.md`).
//!
//! The Novice is the Champion's body under a mask: a sword on the left
//! click, a jump, a dodge and the walk. Every other button is a class's, and
//! does nothing. A find from the caravan's wreck **lends one masked button
//! back** for a few uses or a short while, and is used up doing it. A resin
//! pot mends instead.
//!
//! **Nothing here is in the `World`.** The pack and what is lent are the
//! game's own, as the bag is (`crate::keep`, 2026-10-19); [`Gear::mask`] takes
//! the frame's input and returns the input to send, so what is on the tape is
//! what the Novice could press and a walk replays from it. Only a mend reaches
//! into a fighter (the caller's `World::players[..].health`), and that is the
//! one thing a tape cannot carry.
//!
//! Level data: where the wreck's finds lie is a table of metres from where
//! the Novice wakes, judged by walking to each (`play`), not by feel. The
//! magnitudes that are feel are the Oven's "Scraps" knobs.

use crate::fixed::Fx;
use crate::input::Input;
use crate::math::V3;
use crate::tuning as t;

/// The most finds a pack can ever hold; the Oven's `ScrapPack` sets how many
/// of those places a Novice may use.
pub const PACK_SLOTS: usize = 4;
/// The most finds lying in a wreck.
pub const WRECK_SLOTS: usize = 8;

/// What can be found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Find {
    /// A snapped drover's lance: the Champion's Spear, on the right click.
    Lance,
    /// A wheel-chock mallet: the Champion's Hammer, on the middle click.
    Mallet,
    /// Hauling traces: the Champion's Rush, on E.
    Traces,
    /// A pot of resin: mends once.
    Resin,
}

impl Find {
    pub const ALL: [Find; 4] = [Find::Lance, Find::Mallet, Find::Traces, Find::Resin];

    pub fn name(self) -> &'static str {
        match self {
            Find::Lance => "lance",
            Find::Mallet => "mallet",
            Find::Traces => "traces",
            Find::Resin => "resin pot",
        }
    }

    /// What it is, in a sentence a tester can act on.
    pub fn what(self) -> &'static str {
        match self {
            Find::Lance => {
                "a snapped drover's lance; armed, lends the right click (a spear thrust)"
            }
            Find::Mallet => "a wheel-chock mallet; armed, lends the middle click (a hammer swing)",
            Find::Traces => "hauling traces; armed, lends E (a rush: one extra movement)",
            Find::Resin => "a pot of resin; use it to mend, at once",
        }
    }

    /// The masked button it hands back, if it lends one.
    pub fn lends(self) -> Option<u16> {
        match self {
            Find::Lance => Some(Input::RIGHT),
            Find::Mallet => Some(Input::MIDDLE),
            Find::Traces => Some(Input::MECHANIC),
            Find::Resin => None,
        }
    }

    /// Uses it lends (the Oven's).
    pub fn charges(self) -> i32 {
        match self {
            Find::Lance => t::scrap_lance(),
            Find::Mallet => t::scrap_mallet(),
            Find::Traces => t::scrap_traces(),
            Find::Resin => 0,
        }
    }

    /// The word the wire and the logs use for it.
    pub fn named(s: &str) -> Option<Find> {
        Find::ALL
            .into_iter()
            .find(|f| f.name().starts_with(s) || s.starts_with(f.name()))
    }
}

/// A find that has been armed: its button is the Novice's for now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lent {
    pub find: Find,
    /// Presses of its button still to be had.
    pub charges: i32,
    /// Frames before it is taken back.
    pub left: i32,
}

/// What a frame did to the gear, for the caller to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spent {
    /// A charge was used; this many are left.
    Used(Find, i32),
    /// The last charge went: the find is gone.
    Gone(Find),
    /// Its time ran out unused or half used: gone.
    Lapsed(Find),
}

/// Why a command was refused, in words.
pub type Refused = &'static str;

/// The Novice's pack and what is lent: the game's, outside the `World`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Gear {
    pub pack: [Option<Find>; PACK_SLOTS],
    pub lent: Option<Lent>,
    /// The masked buttons held last frame, to count a press once.
    held: u16,
}

/// Every button a class has and the Novice has not.
const MASKED: u16 = Input::RIGHT
    | Input::MIDDLE
    | Input::SPECIAL
    | Input::MECHANIC
    | Input::SIDE_A
    | Input::SIDE_B
    | Input::KEY_F
    | Input::KEY_R;

impl Gear {
    /// How many places the pack has.
    pub fn room(&self) -> usize {
        (t::scrap_pack().max(1) as usize).min(PACK_SLOTS)
    }

    pub fn carried(&self) -> usize {
        self.pack[..self.room()].iter().flatten().count()
    }

    /// Pick `find` up, if there is a place for it.
    pub fn take(&mut self, find: Find) -> Result<usize, Refused> {
        let room = self.room();
        match self.pack[..room].iter().position(|p| p.is_none()) {
            Some(k) => {
                self.pack[k] = Some(find);
                Ok(k)
            }
            None => Err("the pack is full: drop one first"),
        }
    }

    /// Put slot `k` down: what was in it, for the caller to lay at the feet.
    pub fn drop_slot(&mut self, k: usize) -> Result<Find, Refused> {
        match self.pack.get_mut(k).and_then(|p| p.take()) {
            Some(f) => Ok(f),
            None => Err("nothing in that place"),
        }
    }

    /// Use slot `k`. A pot mends (the amount returned, for the caller to
    /// apply); anything else is armed, if the hands are free.
    pub fn arm(&mut self, k: usize) -> Result<Armed, Refused> {
        let Some(find) = self.pack.get(k).copied().flatten() else {
            return Err("nothing in that place");
        };
        if find == Find::Resin {
            self.pack[k] = None;
            return Ok(Armed::Mend(t::scrap_mend()));
        }
        if self.lent.is_some() {
            return Err("something is already lent: spend it or wait for it to lapse");
        }
        self.pack[k] = None;
        let lent = Lent {
            find,
            charges: find.charges(),
            left: t::scrap_lent(),
        };
        self.lent = Some(lent);
        Ok(Armed::Lent(lent))
    }

    /// **The Novice**: the input a frame may send. A masked button is cleared
    /// unless a lent find hands it back; a press of a lent button is counted
    /// once, and the find is gone with its last.
    pub fn mask(&mut self, want: Input) -> (Input, Option<Spent>) {
        let mut out = want;
        let mut spent = None;
        let mut open = 0;
        if let Some(l) = self.lent.as_mut() {
            open = l.find.lends().unwrap_or(0);
            l.left -= 1;
        }
        out.bits &= !(MASKED & !open);
        // A press of the lent button, counted on the frame it goes down.
        if let Some(l) = self.lent {
            let down = out.bits & open & !self.held;
            let mut now = l;
            if down != 0 {
                now.charges -= 1;
                spent = Some(if now.charges <= 0 {
                    Spent::Gone(l.find)
                } else {
                    Spent::Used(l.find, now.charges)
                });
            }
            if now.charges <= 0 {
                self.lent = None;
            } else if now.left <= 0 {
                self.lent = None;
                spent = Some(Spent::Lapsed(l.find));
            } else {
                self.lent = Some(now);
            }
        }
        self.held = out.bits & MASKED;
        (out, spent)
    }
}

/// What using a slot did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Armed {
    Mend(i32),
    Lent(Lent),
}

/// One find lying in the wreck.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Lying {
    pub find: Find,
    pub at: V3,
}

pub type Wreck = [Option<Lying>; WRECK_SLOTS];

/// **The wreck**: where the finds lie, as metres east and south of where the
/// Novice wakes -- spread over the back of the Lip (the broken front edge,
/// `z` over 8, and the corner slopes are avoided: `play`'s `grid` example),
/// nearest twenty metres off and farthest seventy, so the walk is the looting. `ground` gives the floor under
/// a point at the height of the Novice's feet (`Terrain::floor_below`).
pub fn wreck(wake: V3, ground: impl Fn(V3) -> Fx) -> Wreck {
    let table: [(Find, i32, i32); 6] = [
        (Find::Lance, -9, -20),
        (Find::Resin, 16, -30),
        (Find::Mallet, -30, -38),
        (Find::Traces, 22, -58),
        (Find::Resin, -14, -70),
        (Find::Lance, 41, -50),
    ];
    let mut out: Wreck = [None; WRECK_SLOTS];
    for (k, (find, dx, dz)) in table.into_iter().enumerate() {
        let flat = V3::new(
            wake.x.add(Fx::from_int(dx)),
            wake.y,
            wake.z.add(Fx::from_int(dz)),
        );
        let at = V3::new(flat.x, ground(flat), flat.z);
        out[k] = Some(Lying { find, at });
    }
    out
}

/// The find, if any, a Novice at `at` is standing on: the nearest within the
/// Oven's `ScrapReach`.
pub fn underfoot(wreck: &Wreck, at: V3) -> Option<usize> {
    let reach = t::scrap_reach();
    let mut best: Option<(usize, Fx)> = None;
    for (k, l) in wreck.iter().enumerate() {
        let Some(l) = l else { continue };
        let flat = V3::new(l.at.x.sub(at.x), Fx::ZERO, l.at.z.sub(at.z)).len();
        let up = l.at.y.sub(at.y).abs();
        if flat <= reach && up <= t::body_height() && best.is_none_or(|(_, d)| flat.raw() < d.raw())
        {
            best = Some((k, flat));
        }
    }
    best.map(|b| b.0)
}
