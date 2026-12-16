//! **The caravan's wreck, and the Novice's game around it** (systems cut C,
//! `docs/world/systems/cut-c.md`): what lies where in the Underfall, what is
//! in the hands and bag, and how a frame's events wear it.
//!
//! The kit's rules are [`crate::salvage`]; this is the player's own game's
//! part -- level data (where each piece lies), pickup, the salve, and reading
//! a frame for a blow that landed or a wound the armour turned. `play`
//! (`start underfall novice`) and the game (`--novice`) both use this one
//! copy and only word what it says. None of it is in the `World`: what the
//! world hears is the buttons ([`Camp::hands`]) and the word ([`Camp::word`]).
//! Fixed point only; it never runs inside a simulation frame.

use crate::fixed::Fx;
use crate::input::Travel;
use crate::math::V3;
use crate::salvage::{Armour, Broke, Carry, Piece, Refused, Weapon};
use crate::state::{Action, World};
use crate::tuning as t;

/// The wreck, in the Underfall's own coordinates. The caravan's wagon went
/// over the edge of the road onto the Lip behind where the Novice wakes
/// (what lies about it), and the cart behind it broke on the way down the
/// ledges and the plain: salve pots rolled from it, so a Novice who is hurt
/// below has one within a walk. Each place was walked to (`do goto`).
pub const WRECK: [(Piece, i32, i32); 8] = [
    (Piece::Armour(Armour::Jerkin), -14, 8),
    (Piece::Salve, -16, 12),
    (Piece::Weapon(Weapon::Spear), -2, -6),
    (Piece::Weapon(Weapon::Maul), 14, -14),
    (Piece::Armour(Armour::Mail), 30, -26),
    // Down the ledge, where the road came off the Lip.
    (Piece::Salve, -6, 57),
    // On the plain, short of the herd.
    (Piece::Salve, -4, 84),
    // Out on the plain, where the herd's grazing and the creature's hunt is:
    // the last of them, the nearest to a fight.
    (Piece::Salve, -30, 104),
];

/// Where the wagon itself is: the heart of what lies about the Lip.
pub const WAGON: (i32, i32) = (-4, 2);

/// How far a wagon's contents count as "about it", in metres.
pub const ABOUT_WAGON: i32 = 50;

/// What a Novice session holds.
#[derive(Clone, Debug)]
pub struct Camp {
    pub carry: Carry,
    /// What lies about, and where.
    pub ground: Vec<(Piece, V3)>,
    /// A salve taken, to be sent as a word on the next frame.
    pub mend_next: bool,
    pub wagon: V3,
}

/// Why a salve will not be taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoSalve {
    None,
    Down,
    Unhurt,
    Busy,
}

/// What a frame did to the kit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    Broke(Broke),
    /// The weapon has about five blows left.
    Cracked,
    /// The armour turned `back` of what would have been `of`.
    Turned {
        back: i32,
        of: i32,
    },
}

/// The squared flat gap between two points, in raw fixed units.
pub fn flat_gap2(a: V3, b: V3) -> i64 {
    let dx = a.x.sub(b.x).raw() as i64;
    let dz = a.z.sub(b.z).raw() as i64;
    dx * dx + dz * dz
}

/// The most health a Novice may have and still use a salve.
pub fn hurt_enough(full: i32) -> i32 {
    full - t::salvage_salve_heals() / 2
}

impl Camp {
    pub fn wake(w: &World) -> Camp {
        let terrain = w.terrain();
        let at = |x: i32, z: i32| {
            let (x, z) = (Fx::from_int(x), Fx::from_int(z));
            // From a little above where the floor is for the Lip, and from
            // the Lip's height for what lies below it: the highest floor
            // under a point four metres above the woken Novice's feet would
            // miss the plain, so the plain is asked from its own height.
            let from = w.players[0].pos.y.add(Fx::from_int(4));
            let y = terrain.ground_under(V3::new(x, from, z));
            V3::new(x, y, z)
        };
        Camp {
            carry: Carry::default(),
            ground: WRECK.iter().map(|&(p, x, z)| (p, at(x, z))).collect(),
            mend_next: false,
            wagon: at(WAGON.0, WAGON.1),
        }
    }

    /// A frame's buttons as the Novice's hands send them.
    pub fn hands(&mut self, bits: u16) -> u16 {
        self.carry.press(bits)
    }

    /// The word this frame carries: the armour worn, and a salve taken if one
    /// is (the world turns the share of every wound and mends, and the tape
    /// records the word).
    pub fn word(&mut self) -> Travel {
        let mend = std::mem::take(&mut self.mend_next);
        Travel::worn(self.carry.worn(), mend)
    }

    /// The pieces within pickup reach of `me` (and a floor of theirs, not a
    /// level above or below), nearest first: index into `ground`, gap squared.
    pub fn in_reach(&self, me: V3) -> Vec<(usize, i64)> {
        let reach = t::salvage_reach().raw() as i64;
        let tall = Fx::from_int(3).raw();
        let mut v: Vec<(usize, i64)> = self
            .ground
            .iter()
            .enumerate()
            .filter(|(_, (_, at))| at.y.sub(me.y).abs().raw() < tall)
            .map(|(i, (_, at))| (i, flat_gap2(*at, me)))
            .filter(|(_, g)| *g <= reach * reach)
            .collect();
        v.sort_by_key(|(_, g)| *g);
        v
    }

    /// Take `ground[i]`: what it set down where `me` stands, if anything.
    pub fn take_index(&mut self, i: usize) -> Result<(Piece, Option<Piece>), Refused> {
        let piece = self.ground[i].0;
        let set_down = self.carry.take(piece)?;
        let (_, at) = self.ground.remove(i);
        if let Some(old) = set_down {
            self.ground.push((old, at));
        }
        Ok((piece, set_down))
    }

    /// Take the nearest piece within reach (the game's key).
    pub fn take_nearest(&mut self, me: V3) -> Option<Result<(Piece, Option<Piece>), Refused>> {
        let (i, _) = *self.in_reach(me).first()?;
        Some(self.take_index(i))
    }

    /// Whether a salve would be taken now, and if so the health it brings.
    pub fn salve_check(&self, hp: i32, full: i32) -> Result<i32, NoSalve> {
        if self.carry.salves == 0 {
            return Err(NoSalve::None);
        }
        if hp <= 0 {
            return Err(NoSalve::Down);
        }
        if hp > hurt_enough(full) || hp >= full {
            return Err(NoSalve::Unhurt);
        }
        if self.mend_next {
            return Err(NoSalve::Busy);
        }
        Ok((hp + t::salvage_salve_heals()).min(full))
    }

    /// `use`: spend a pot; the mend goes to the world as a word next frame.
    pub fn use_salve(&mut self, hp: i32, full: i32) -> Result<i32, NoSalve> {
        let to = self.salve_check(hp, full)?;
        self.carry.drink();
        self.mend_next = true;
        Ok(to)
    }

    /// What this frame did to the kit: a blow of the weapon that landed, a hit
    /// the armour turned, and what broke. `before` is the world the frame
    /// started from, `now` what it made.
    pub fn after(&mut self, before: &World, now: &World, hp_before: i32) -> Vec<Note> {
        let mut out = Vec::new();
        // A blow landing: a creature or a small body near enough to have been
        // struck loses health on a frame the Novice's swing is out. (The blow
        // lands on the frame a swing turns from startup into active, so that
        // frame counts as well as the ones after it.)
        let out_swing = |a: Action| matches!(a, Action::Active { .. });
        let me = now.players[0].pos;
        if out_swing(before.players[0].action) || out_swing(now.players[0].action) {
            let near = Fx::from_int(8).raw() as i64;
            let near_creature = Fx::from_int(14).raw() as i64;
            let hit_creature = before
                .monsters
                .iter()
                .zip(now.monsters.iter())
                .any(|(b, a)| {
                    matches!((b, a), (Some(b), Some(a))
                        if a.health < b.health && flat_gap2(a.pos, me) < near_creature * near_creature)
                });
            let hit_critter = before
                .critters
                .all
                .iter()
                .zip(now.critters.all.iter())
                .any(|(b, a)| a.health < b.health && flat_gap2(a.pos, me) < near * near);
            if hit_creature || hit_critter {
                match self.carry.landed_blow() {
                    Some(b) => out.push(Note::Broke(b)),
                    None if self.carry.left().0 == Some(5) => out.push(Note::Cracked),
                    None => {}
                }
            }
        }
        let hp = now.players[0].health;
        if hp > 0 && hp < hp_before {
            // What got through the armour; the world turned the rest.
            let (back, broke) = self.carry.wear(hp_before - hp);
            if back > 0 {
                out.push(Note::Turned {
                    back,
                    of: hp_before - hp + back,
                });
            }
            if let Some(b) = broke {
                out.push(Note::Broke(b));
            }
        }
        out
    }

    /// The wagon is heard from here: while a piece of the wreck is out of
    /// sight about it, which is told by the caller, this says how near it is.
    pub fn wagon_heard(&self, me: V3) -> bool {
        let heard = t::salvage_heard().raw() as i64;
        flat_gap2(self.wagon, me) <= heard * heard
    }
}
