//! **The Novice, and what is looted from a wreck** (systems cut A, 2026-12-16;
//! `docs/world/systems/cut-a.md`).
//!
//! The Novice is a body with the barest kit: it moves, jumps, dodges and
//! swings one plain swing on the left click. Nothing else it has pressed does
//! anything. What it finds in a wreck *replaces or extends a slot*: a
//! weapon changes what the left click is, armour changes how a hit lands.
//!
//! **None of it is in the `World`** (the owner, 2026-10-19: no bloat in what
//! two machines must agree on). A [`Kit`] is what a player's own game carries,
//! like `game::bag`; it acts on the player's *input* before the frame is
//! sent ([`Kit::press`]) and on the *damage* after it ([`Kit::soak`]). Both
//! are pure functions of the kit and the numbers they are given, so the
//! machines agree as long as the kit does; carrying it over the wire, as
//! `Destination::Feed` carries an item, is what is left to build.

use crate::input::Input;
use crate::tuning as t;

/// A weapon: which of the body's three swings the left click is.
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
pub enum Gear {
    Weapon(Weapon),
    Armour(Armour),
}

impl Gear {
    pub fn name(self) -> &'static str {
        match self {
            Gear::Weapon(Weapon::Spear) => "guard's spear",
            Gear::Weapon(Weapon::Maul) => "wheelwright's maul",
            Gear::Armour(Armour::Jerkin) => "boiled jerkin",
            Gear::Armour(Armour::Mail) => "mail coat",
        }
    }
}

/// What the Novice has on: two slots and how worn they are.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Kit {
    pub weapon: Option<Weapon>,
    pub armour: Option<Armour>,
    /// Swings the weapon has made.
    pub swung: i32,
    /// Damage the armour has turned.
    pub turned: i32,
    /// Frames until the dodge is ready again (mail).
    wait: i32,
    /// Last frame's buttons, for edges.
    held: u16,
}

/// What a frame of wear broke.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Broke {
    Weapon(Weapon),
    Armour(Armour),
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

impl Kit {
    /// **The buttons this Novice's hands can press**: the left click is the
    /// weapon -- the plain swing bare-handed, the Champion's spear or hammer
    /// with one in hand -- and a dodge held off by mail is not sent. What is
    /// returned is what the body is given, and a weapon that has made its
    /// last swing is reported.
    pub fn press(&mut self, mut bits: u16) -> (u16, Option<Broke>) {
        let pressed = bits & !self.held;
        self.held = bits;
        bits &= has();
        let mut broke = None;
        if bits & Input::LEFT != 0 {
            if pressed & Input::LEFT != 0 && self.weapon.is_some() {
                self.swung += 1;
                let last = match self.weapon {
                    Some(Weapon::Spear) => t::novice_spear_swings(),
                    _ => t::novice_maul_swings(),
                };
                if self.swung > last {
                    broke = self.weapon.map(Broke::Weapon);
                    self.weapon = None;
                    self.swung = 0;
                }
            }
            match self.weapon {
                Some(Weapon::Spear) => bits = bits & !Input::LEFT | Input::RIGHT,
                Some(Weapon::Maul) => bits = bits & !Input::LEFT | Input::MIDDLE,
                None => {}
            }
        }
        if self.wait > 0 {
            self.wait -= 1;
            bits &= !Input::SHIFT;
        } else if pressed & Input::SHIFT != 0 && self.armour == Some(Armour::Mail) {
            self.wait = t::novice_mail_lock();
        }
        (bits, broke)
    }

    /// **A hit of `damage` landed**: how much of it the armour turned, which
    /// the body is given back, and the armour if that was its last.
    pub fn soak(&mut self, damage: i32) -> (i32, Option<Broke>) {
        let (pct, worth) = match self.armour {
            Some(Armour::Jerkin) => (t::novice_jerkin_soak(), t::novice_jerkin_worth()),
            Some(Armour::Mail) => (t::novice_mail_soak(), t::novice_mail_worth()),
            None => return (0, None),
        };
        let back = damage.max(0) * pct / 100;
        self.turned += back;
        if self.turned >= worth {
            let gone = self.armour.take();
            self.turned = 0;
            return (back, gone.map(Broke::Armour));
        }
        (back, None)
    }

    /// **Bare hands**: the share of a blow's damage that lands, in percent
    /// -- a plain swing with nothing in the hand is a poor thing. A weapon
    /// lands all of it.
    pub fn landing(&self) -> i32 {
        if self.weapon.is_some() {
            100
        } else {
            t::novice_bare_share()
        }
    }

    /// Put `gear` on or in hand; what it replaced, to be set down.
    pub fn take(&mut self, gear: Gear) -> Option<Gear> {
        match gear {
            Gear::Weapon(w) => {
                self.swung = 0;
                self.weapon.replace(w).map(Gear::Weapon)
            }
            Gear::Armour(a) => {
                self.turned = 0;
                self.wait = 0;
                self.armour.replace(a).map(Gear::Armour)
            }
        }
    }

    /// The swings a weapon has left, and the damage armour can still turn.
    pub fn left(&self) -> (Option<i32>, Option<i32>) {
        let w = self.weapon.map(|w| {
            (match w {
                Weapon::Spear => t::novice_spear_swings(),
                Weapon::Maul => t::novice_maul_swings(),
            }) - self.swung
        });
        let a = self.armour.map(|a| {
            (match a {
                Armour::Jerkin => t::novice_jerkin_worth(),
                Armour::Mail => t::novice_mail_worth(),
            }) - self.turned
        });
        (w, a)
    }
}
