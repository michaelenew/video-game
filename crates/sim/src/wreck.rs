//! **The caravan's wreck, as a game reads it** (systems cut C,
//! `docs/world/systems/cut-c.md`): what lies where, what is carried, and what
//! a frame did to it -- all read off the `World`, which owns them since the
//! kit went in the snapshot (`Player::kit`, `World::loose`,
//! `docs/world/systems/bytes-plan-novice-kit.md`).
//!
//! **No rule is here.** Whether a take or a mend is allowed, the click's
//! remap, the armour's share and the wear are the world's
//! ([`crate::salvage`]); `play` (`start underfall novice`) and the game
//! (`--novice`) share this one reader, which checks what the world will say
//! so a player can be told, queues the words a Novice sends beside its
//! buttons (`Novice` on the first frame, `Take`, `Mend`), and words what a
//! frame did by comparing the world before and after. Fixed point only.

use crate::class::Class;
use crate::input::Travel;
use crate::keep::Item;
use crate::math::V3;
use crate::salvage::{Broke, Piece, Refused};
use crate::state::World;
use crate::tuning as t;
use crate::underfall::{self, camp, orders};

pub use crate::salvage::{WAGON, WRECK};

/// How far a wagon's contents count as "about it", in metres.
pub const ABOUT_WAGON: i32 = 50;

/// What a Novice session holds: only the words it has yet to send, and where
/// the wagon is.
#[derive(Clone, Debug)]
pub struct Camp {
    /// Queued for the next frames, oldest first: one a frame.
    words: Vec<Travel>,
    pub wagon: V3,
    /// How many of the dying hunter's lines have been said
    /// (`underfall::orders`): a line is never said twice, whatever the
    /// world's frame does.
    heard: usize,
    /// The frame the captain hailed this recruit, and how many of his lines
    /// have been said (`underfall::camp`).
    hailed: Option<u32>,
    /// The frame the recruit first stood in the open at the summit
    /// ([`camp::BREATH`]).
    breath: Option<u32>,
    told: usize,
}

/// Somebody's words: who, and what.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Said {
    pub who: &'static str,
    pub says: &'static str,
}

/// Why a salve will not be taken (the world would refuse it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoSalve {
    None,
    Down,
    Unhurt,
    Busy,
}

/// Why nothing is taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoTake {
    /// No piece within reach.
    Nothing,
    /// A salve, and the hands are full.
    Full,
    /// Already asked this frame.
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

/// The most health a Novice may have and still take a salve: the world's own
/// floor ([`crate::salvage::Carry::may_drink`]), rounded up.
pub fn hurt_enough(full: i32) -> i32 {
    let need = (t::salvage_salve_heals() as i64 * t::salvage_salve_floor() as i64 + 99) / 100;
    full - need as i32
}

/// What lies of the wreck, and where: the world's own floor.
pub fn ground(w: &World) -> Vec<(Piece, V3)> {
    w.loose
        .iter()
        .flatten()
        .filter_map(|l| match l.item {
            Item::Gear(p) => Some((p, l.at)),
            _ => None,
        })
        .collect()
}

impl Camp {
    /// A Novice's session beginning from `w`: the first frame wakes the seat.
    pub fn wake(w: &World) -> Camp {
        Camp {
            words: vec![Travel::NOVICE],
            wagon: w.wagon_at(0),
            heard: 0,
            hailed: None,
            breath: None,
            told: 0,
        }
    }

    /// **What happened to be heard on this frame**, if anything: the dying
    /// hunter's next order, the captain's next line. Once each.
    pub fn hear(&mut self, w: &World) -> Option<Said> {
        let p = &w.players[0];
        if p.class == Class::Recruit && underfall::is(w.arena) {
            if self.hailed.is_none() {
                let feet = p.pos.add(w.map_origin());
                if self.breath.is_none() && feet.y >= crate::arena::cm(underfall::bowl::ABOVE) {
                    self.breath = Some(w.frame);
                }
                let rested = self.breath.is_some_and(|b| w.frame - b >= camp::BREATH);
                if rested && self.captain_within(w, camp::CAPTAIN.radius / 100)
                    || self.captain_within(w, camp::PAST)
                {
                    self.hailed = Some(w.frame);
                }
            }
            if let Some(i) = self.captain_line(w).filter(|&i| i >= self.told) {
                self.told = i + 1;
                return Some(Said {
                    who: camp::LINES[i].who,
                    says: camp::LINES[i].says,
                });
            }
        }
        let i = orders::due(w, 0).filter(|&i| i >= self.heard)?;
        self.heard = i + 1;
        Some(Said {
            who: orders::SPEAKER,
            says: orders::LINES[i].says,
        })
    }

    /// The captain, near enough to be heard from where seat 0 stands.
    fn captain_within(&self, w: &World, metres: i32) -> bool {
        let feet = w.players[0].pos.add(w.map_origin());
        feet.y >= crate::arena::cm(underfall::bowl::ABOVE)
            && camp::gap(feet, camp::CAPTAIN.at) <= crate::fixed::Fx::from_int(metres)
    }

    /// Which line of the summit exchange is due after the hail.
    fn captain_line(&self, w: &World) -> Option<usize> {
        let since = w.frame.checked_sub(self.hailed?)?;
        if since >= camp::DONE || !self.captain_within(w, camp::EARSHOT) {
            return None;
        }
        camp::LINES.iter().rposition(|l| since >= l.from)
    }

    /// The words on the screen now: the captain's, or the dying hunter's last
    /// order while it is still due.
    pub fn saying(&self, w: &World) -> Option<Said> {
        if w.players[0].class == Class::Recruit
            && let Some(i) = self.captain_line(w)
        {
            return Some(Said {
                who: camp::LINES[i].who,
                says: camp::LINES[i].says,
            });
        }
        orders::due(w, 0)
            .filter(|&i| i + 1 == self.heard)
            .map(|i| Said {
                who: orders::SPEAKER,
                says: orders::LINES[i].says,
            })
    }

    /// **May the recruit leave the summit now**: a Recruit in the Underfall,
    /// on its feet, within the captain's mark after his exchange is done
    /// ([`camp::DONE`] frames after the hail). Nobody is chosen there: the
    /// class is earned at Harrowgate (`docs/context/first-hour.md`).
    pub fn can_leave(&self, w: &World) -> bool {
        let p = &w.players[0];
        p.class == Class::Recruit
            && underfall::is(w.arena)
            && p.health > 0
            && p.grounded
            && self
                .hailed
                .is_some_and(|h| w.frame.saturating_sub(h) >= camp::DONE)
            && self.captain_within(w, camp::CAPTAIN.radius / 100)
    }

    /// **What the screen says the key does** at the captain once he is done.
    pub fn prompt(&self, w: &World) -> Option<&'static str> {
        self.can_leave(w).then_some(camp::LEAVE)
    }

    /// **The leaving key** (X, the ordinary Take word): queue the Recruit's
    /// travel to Harrowgate, class, kit and morph kept -- not graduated. The
    /// world lays the first hunt there on the transition
    /// (`World::step`, `Destination::Arena`). False if it may not leave.
    pub fn leave(&mut self, w: &World) -> bool {
        self.can_leave(w) && self.queue(Travel::arena(crate::arena::ArenaId::YARD))
    }

    /// The word this frame carries, if one is queued.
    pub fn word(&mut self) -> Travel {
        if self.words.is_empty() {
            Travel::NONE
        } else {
            self.words.remove(0)
        }
    }

    fn queue(&mut self, word: Travel) -> bool {
        if self.words.contains(&word) {
            return false;
        }
        self.words.push(word);
        true
    }

    /// What taking the nearest piece would do, as the world will do it.
    pub fn take_check(&self, w: &World) -> Result<(Piece, Option<Piece>), NoTake> {
        let Some((_, piece)) = w.piece_within_reach(0) else {
            return Err(NoTake::Nothing);
        };
        let kit = w.players[0].kit;
        if let Some(Refused::Full) = kit.refusal(piece) {
            return Err(NoTake::Full);
        }
        if kit.refusal(piece).is_some() {
            return Err(NoTake::Nothing);
        }
        Ok((piece, kit.would_set_down(piece)))
    }

    /// Ask the world to take the nearest piece, on the next frame.
    pub fn take_nearest(&mut self, w: &World) -> Result<(Piece, Option<Piece>), NoTake> {
        let r = self.take_check(w)?;
        if !self.queue(Travel::TAKE) {
            return Err(NoTake::Busy);
        }
        Ok(r)
    }

    /// Whether a salve would be taken now, and if so the health it brings.
    pub fn salve_check(&self, w: &World) -> Result<i32, NoSalve> {
        let p = &w.players[0];
        let full = p.full_health();
        if p.kit.salves() == 0 {
            return Err(NoSalve::None);
        }
        if p.health <= 0 {
            return Err(NoSalve::Down);
        }
        if !p.kit.may_drink(full - p.health) {
            return Err(NoSalve::Unhurt);
        }
        if self.words.contains(&Travel::MEND) {
            return Err(NoSalve::Busy);
        }
        Ok((p.health + t::salvage_salve_heals()).min(full))
    }

    /// Ask the world for a salve, on the next frame.
    pub fn use_salve(&mut self, w: &World) -> Result<i32, NoSalve> {
        let to = self.salve_check(w)?;
        self.queue(Travel::MEND);
        Ok(to)
    }

    /// What this frame did to the kit, read off the world before and after.
    pub fn after(&self, before: &World, now: &World, hp_before: i32) -> Vec<Note> {
        let mut out = Vec::new();
        let (was, kit) = (before.players[0].kit, now.players[0].kit);
        // What a class step leaves behind did not break.
        if kit.is_graduated() {
            return out;
        }
        if let Some(w) = was.weapon() {
            match (kit.weapon(), kit.left().0) {
                (None, _) => out.push(Note::Broke(Broke::Weapon(w))),
                (Some(_), Some(5)) if kit.landed() != was.landed() => out.push(Note::Cracked),
                _ => {}
            }
        }
        if let Some(a) = was.armour() {
            let back = match kit.armour() {
                Some(_) => kit.turned() - was.turned(),
                None => was.left().1.unwrap_or(0),
            };
            let hp = now.players[0].health;
            if back > 0 {
                out.push(Note::Turned {
                    back,
                    of: (hp_before - hp).max(0) + back,
                });
            }
            if kit.armour().is_none() {
                out.push(Note::Broke(Broke::Armour(a)));
            }
        }
        out
    }

    /// The wagon is heard from here.
    pub fn wagon_heard(&self, me: V3) -> bool {
        let heard = t::salvage_heard().raw() as i64;
        flat_gap2(self.wagon, me) <= heard * heard
    }
}
