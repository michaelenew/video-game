//! **The Novice, and what is salvaged from a wreck** (systems cut C, decision
//! 0108, `docs/world/systems/cut-c.md`).
//!
//! Cut A's frame: the Novice is a body with the barest kit -- the stick, a
//! jump, a dodge and one click -- and what it finds in the wreck is
//! *equipment that changes its clicks*. Three things differ from A:
//!
//! * **Bare hands are slow, not weak.** A bare swing is the Champion's own
//!   Sword at its own damage, but the hands will not send another until
//!   [`t::salvage_hand_rest`] frames after the last. That is a mask on the
//!   buttons, like every other thing here that changes a click, so a tape of
//!   the frames the body was given replays it exactly; A took 60 % of every
//!   blow's damage back off the creature after the fact, which a tape could
//!   not replay and a tester could not see.
//! * **A weapon lasts a fight.** It wears by blows that *land*, not by
//!   swings: a swing at nothing costs nothing, so what a weapon is worth is
//!   a number of hits and not a number of clicks.
//! * **A salve is carried.** Healing is loot: a clay pot a Novice carries
//!   (up to [`t::salvage_salve_carry`]) and takes with `Travel::MEND`, a word
//!   the world reads on the frame it arrives ([`crate::input::Destination::Mend`]).
//!   No clock runs on it.
//!
//! **None of the kit is in the `World`** (the owner, 2026-10-19): it is what
//! a player's own game carries, like `game::bag`. What the world hears of it
//! is the buttons it is given, the `Mend` word, and the `Worn` word, said every
//! frame armour is on, which the world turns that share of every wound by
//! (`World::advance`): all of it on the wire and so on a tape.

use crate::input::Input;
use crate::tuning as t;

/// A weapon: which of the body's swings the left click is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Weapon {
    /// Long and quick to point: the Champion's spear.
    Spear,
    /// Short and heavy: the Champion's hammer.
    Maul,
}

/// Something worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Armour {
    /// Turns a little of every hit and costs nothing.
    Jerkin,
    /// Turns half of every hit and keeps the next dodge away.
    Mail,
}

/// Any one thing a wreck holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Weapon(Weapon),
    Armour(Armour),
    /// A clay pot of drover's salve: mends, once.
    Salve,
}

impl Piece {
    pub fn name(self) -> &'static str {
        match self {
            Piece::Weapon(Weapon::Spear) => "guard's spear",
            Piece::Weapon(Weapon::Maul) => "wheelwright's maul",
            Piece::Armour(Armour::Jerkin) => "boiled jerkin",
            Piece::Armour(Armour::Mail) => "mail coat",
            Piece::Salve => "pot of drover's salve",
        }
    }
}

/// What wear took.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Broke {
    Weapon(Weapon),
    Armour(Armour),
}

/// Why a piece cannot be taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Salves only: the hands hold as many as they can.
    Full,
}

/// What the Novice has on, in hand and in the bag.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Carry {
    pub weapon: Option<Weapon>,
    pub armour: Option<Armour>,
    /// Pots of salve.
    pub salves: i32,
    /// Blows the weapon has landed.
    pub landed: i32,
    /// Damage the armour has turned.
    pub turned: i32,
    /// Frames until bare hands will send another swing.
    rest: i32,
    /// Frames until the dodge is ready again (mail).
    wait: i32,
    /// Last frame's buttons, for edges.
    held: u16,
}

/// The buttons a Novice has: the stick, jump, crouch, dodge and the left
/// click. Every other button is not there to press.
fn has() -> u16 {
    Input::LEFT
        | Input::SHIFT
        | Input::W
        | Input::A
        | Input::S
        | Input::D
        | Input::SPACE
        | Input::CROUCH
}

impl Carry {
    /// **The buttons this Novice's hands send**: the left click is the weapon
    /// -- the plain swing bare-handed (and slow: one in [`t::salvage_hand_rest`]
    /// frames), the Champion's spear or hammer with one in hand -- and a
    /// dodge that mail holds off is not sent.
    pub fn press(&mut self, mut bits: u16) -> u16 {
        let pressed = bits & !self.held;
        self.held = bits;
        bits &= has();
        if self.rest > 0 {
            self.rest -= 1;
        }
        if bits & Input::LEFT != 0 {
            match self.weapon {
                Some(Weapon::Spear) => bits = bits & !Input::LEFT | Input::RIGHT,
                Some(Weapon::Maul) => bits = bits & !Input::LEFT | Input::MIDDLE,
                None if self.rest > 0 => bits &= !Input::LEFT,
                None => self.rest = t::salvage_hand_rest(),
            }
        }
        if self.wait > 0 {
            self.wait -= 1;
            bits &= !Input::SHIFT;
        } else if pressed & Input::SHIFT != 0 && self.armour == Some(Armour::Mail) {
            self.wait = t::salvage_mail_lock();
        }
        bits
    }

    /// A blow of the weapon's landed: its wear, and what it broke if it was
    /// the last.
    pub fn landed_blow(&mut self) -> Option<Broke> {
        let w = self.weapon?;
        self.landed += 1;
        let worth = match w {
            Weapon::Spear => t::salvage_spear_blows(),
            Weapon::Maul => t::salvage_maul_blows(),
        };
        if self.landed >= worth {
            self.weapon = None;
            self.landed = 0;
            return Some(Broke::Weapon(w));
        }
        None
    }

    /// The share per cent of every wound the armour on turns: what the
    /// player's game says on the wire each frame (`Travel::worn`), and what
    /// the world then does. Zero with none.
    pub fn worn(&self) -> u8 {
        match self.armour {
            Some(Armour::Jerkin) => t::salvage_jerkin_soak().clamp(0, 100) as u8,
            Some(Armour::Mail) => t::salvage_mail_soak().clamp(0, 100) as u8,
            None => 0,
        }
    }

    /// A wound got through the armour for `landed`, so the armour turned
    /// `landed * share / (100 - share)` more than that, which is what it
    /// wears by: how much that was, and the armour if it was its last.
    pub fn wear(&mut self, landed: i32) -> (i32, Option<Broke>) {
        let share = self.worn() as i32;
        let worth = match self.armour {
            Some(Armour::Jerkin) => t::salvage_jerkin_worth(),
            Some(Armour::Mail) => t::salvage_mail_worth(),
            None => return (0, None),
        };
        let turned = if share >= 100 {
            0
        } else {
            landed.max(0) * share / (100 - share)
        };
        self.turned += turned;
        if self.turned >= worth {
            let gone = self.armour.take();
            self.turned = 0;
            return (turned, gone.map(Broke::Armour));
        }
        (turned, None)
    }

    /// What taking `piece` would set down: the piece in the slot it fills,
    /// if there is one. A salve fills no slot, so it never sets anything down.
    pub fn would_set_down(&self, piece: Piece) -> Option<Piece> {
        match piece {
            Piece::Weapon(_) => self.weapon.map(Piece::Weapon),
            Piece::Armour(_) => self.armour.map(Piece::Armour),
            Piece::Salve => None,
        }
    }

    /// Put `piece` on, in hand or in the bag. What it replaced, to be set down.
    pub fn take(&mut self, piece: Piece) -> Result<Option<Piece>, Refused> {
        match piece {
            Piece::Weapon(w) => {
                self.landed = 0;
                Ok(self.weapon.replace(w).map(Piece::Weapon))
            }
            Piece::Armour(a) => {
                self.turned = 0;
                self.wait = 0;
                Ok(self.armour.replace(a).map(Piece::Armour))
            }
            Piece::Salve if self.salves >= t::salvage_salve_carry() => Err(Refused::Full),
            Piece::Salve => {
                self.salves += 1;
                Ok(None)
            }
        }
    }

    /// Whether there is a salve to take. The pot is spent here; the mend
    /// itself is the world's, on the `Mend` word.
    pub fn drink(&mut self) -> bool {
        if self.salves > 0 {
            self.salves -= 1;
            return true;
        }
        false
    }

    /// Blows a weapon has left, and damage armour can still turn.
    pub fn left(&self) -> (Option<i32>, Option<i32>) {
        let w = self.weapon.map(|w| {
            (match w {
                Weapon::Spear => t::salvage_spear_blows(),
                Weapon::Maul => t::salvage_maul_blows(),
            }) - self.landed
        });
        let a = self.armour.map(|a| {
            (match a {
                Armour::Jerkin => t::salvage_jerkin_worth(),
                Armour::Mail => t::salvage_mail_worth(),
            }) - self.turned
        });
        (w, a)
    }
}
