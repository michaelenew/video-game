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
    /// The hunter whose line was said last, so it is said once a visit.
    met: Option<Class>,
    /// The class asked about once, waiting for the second press.
    pick: Option<Class>,
    /// The word to take a class has been sent; the frame it was seen taken.
    asked: bool,
    chosen: Option<u32>,
}

/// Somebody's words: who, and what.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Said {
    pub who: &'static str,
    pub says: &'static str,
}

/// What a press of the choosing key did at a hunter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pressed {
    /// Asked once: press again to confirm.
    Asked(Class),
    /// Confirmed: the word is on its way.
    Taking(Class),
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
            met: None,
            pick: None,
            asked: false,
            chosen: None,
        }
    }

    /// **What happened to be heard on this frame**, if anything: the dying
    /// hunter's next order, the captain's next line, a hunter's line on
    /// walking up to them, the captain's word after the choice. Once each.
    /// Also where walking away drops a question half asked.
    pub fn hear(&mut self, w: &World) -> Option<Said> {
        let at = w.at_hunter(0);
        if at != self.pick {
            self.pick = None;
        }
        let met = std::mem::replace(&mut self.met, at);
        if self.asked && self.chosen.is_none() && w.players[0].kit.is_graduated() {
            return Some(self.after_the_choice(w));
        }
        if let Some(class) = at.filter(|_| met != at) {
            return camp::hunter(class).map(|h| Said {
                who: class.name(),
                says: h.says,
            });
        }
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
                    who: camp::CAPTAIN_NAME,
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

    /// Which of the captain's lines is due, once he has hailed.
    fn captain_line(&self, w: &World) -> Option<usize> {
        let since = w.frame.checked_sub(self.hailed?)?;
        if since >= camp::DONE || !self.captain_within(w, camp::EARSHOT) {
            return None;
        }
        camp::LINES.iter().rposition(|l| since >= l.from)
    }

    /// The words on the screen now: a hunter's while stood before them, the
    /// captain's, or the dying hunter's last order while it is still due.
    pub fn saying(&self, w: &World) -> Option<Said> {
        if let Some(h) = w.at_hunter(0).and_then(camp::hunter) {
            return Some(Said {
                who: h.class.name(),
                says: h.says,
            });
        }
        if let Some(from) = self.chosen {
            return w
                .frame
                .checked_sub(from)
                .filter(|&s| s < camp::AFTER_FRAMES)
                .map(|_| Said {
                    who: camp::CAPTAIN_NAME,
                    says: camp::AFTER,
                });
        }
        if w.players[0].class == Class::Recruit
            && let Some(i) = self.captain_line(w)
        {
            return Some(Said {
                who: camp::CAPTAIN_NAME,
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

    /// The class asked about and not yet confirmed.
    pub fn pick(&self) -> Option<Class> {
        self.pick
    }

    /// **What the screen says the key does**, before a hunter: ask, then
    /// confirm.
    pub fn prompt(&self, w: &World) -> Option<String> {
        let class = w.at_hunter(0)?;
        Some(if self.pick == Some(class) {
            format!("Become the {}? X again, or walk away", class.name())
        } else {
            format!("[X] Choose the {}", class.name())
        })
    }

    /// **The choosing key**: before a hunter the first press asks and the
    /// second takes the class. Nothing anywhere else.
    pub fn choose(&mut self, w: &World) -> Option<Pressed> {
        let class = w.at_hunter(0)?;
        if self.pick != Some(class) {
            self.pick = Some(class);
            return Some(Pressed::Asked(class));
        }
        self.step_up(w, class).then_some(Pressed::Taking(class))
    }

    /// **The class has been taken.** The captain answers; what comes next (the
    /// dark screen and the town, `plan.md` step 3) starts here.
    fn after_the_choice(&mut self, w: &World) -> Said {
        self.chosen = Some(w.frame);
        self.pick = None;
        Said {
            who: camp::CAPTAIN_NAME,
            says: camp::AFTER,
        }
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

    /// Ask the world to make this Novice a `class`, on the next frame.
    /// False if the world would refuse it, or it is already asked.
    pub fn step_up(&mut self, w: &World, class: Class) -> bool {
        let sent = w.may_advance(0, class) && self.queue(Travel::step_up(class));
        self.asked |= sent;
        sent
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
