//! **The Novice, and what is salvaged from a wreck** (systems cut C, decision
//! 0108, `docs/world/systems/cut-c.md`; in the `World` since the bytes plan,
//! `docs/world/systems/bytes-plan-novice-kit.md`).
//!
//! Cut A's frame: the Novice is a body with the barest kit -- the stick, a
//! jump, a dodge and one click -- and what it finds in the wreck is
//! *equipment that changes its clicks*. Three things differ from A:
//!
//! * **Bare hands are slow, not weak.** A bare swing is the Champion's own
//!   Sword at its own damage, but the hands will not send another until
//!   [`t::salvage_hand_rest`] frames after the last.
//! * **A weapon lasts a fight.** It wears by blows that *land*, not by
//!   swings: a swing at nothing costs nothing, so what a weapon is worth is
//!   a number of hits and not a number of clicks.
//! * **A salve is carried.** Healing is loot: a clay pot a Novice carries
//!   (up to [`t::salvage_salve_carry`]) and takes with `Travel::MEND`. No
//!   clock runs on it.
//!
//! **The kit is in the `World`** (`Player::kit`, six bytes a seat; the owner
//! and the engine lead agreed it, 2026-12-16), because a rollback and a
//! second machine have to agree on what is carried: the sim refuses a `Mend`
//! with no salve, a `Take` with nothing near, and turns the armour's share
//! of every wound itself, in [`crate::state::Player::wound`]. The press of a
//! seat -- the click's remap, the bare hands' rest, the mail's dodge lock --
//! is the sim's own ([`Carry::press`]), and wear is counted from the hits the
//! sim resolves ([`Carry::landed_blow`]). A seat whose kit is
//! [`Carry::NONE`] -- every seat but a Novice's -- is touched by none of it.
//!
//! What lies in the wreck is `World::loose` ([`crate::keep::Item::Gear`]),
//! laid by the `Novice` word ([`crate::input::Travel::NOVICE`]) as the
//! Novice wakes; what the player's game says of it is the buttons, `Take`,
//! and `Mend`.

use crate::fixed::Fx;
use crate::input::Input;
use crate::keep::{Item, LOOSE, Lying};
use crate::math::V3;
use crate::state::World;
use crate::tuning as t;

/// A weapon: which of the body's swings the left click is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Weapon {
    /// Long and quick to point: the Champion's spear.
    Spear,
    /// Short and heavy: the Champion's hammer.
    Maul,
}

/// Something worn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Armour {
    /// Turns a little of every hit and costs nothing.
    Jerkin,
    /// Turns half of every hit and keeps the next dodge away.
    Mail,
}

/// Any one thing a wreck holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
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

    /// A small number for the checksum: nought is no piece.
    pub const fn code(self) -> u32 {
        match self {
            Piece::Weapon(Weapon::Spear) => 1,
            Piece::Weapon(Weapon::Maul) => 2,
            Piece::Armour(Armour::Jerkin) => 3,
            Piece::Armour(Armour::Mail) => 4,
            Piece::Salve => 5,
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
    /// This seat is nobody's Novice: it has no kit to put a piece in.
    NoKit,
}

/// **What a Novice has on, in hand and in the bag: six bytes a seat**
/// (`Player::kit`). All zero ([`Carry::NONE`], the default) is a seat that is
/// not a Novice, which is every seat but one in a Novice's session; none of
/// what follows touches it.
///
/// The first byte is packed: the weapon in the low two bits (0 no kit, 1 bare
/// hands, 2 spear, 3 maul), the armour in the next two (none, jerkin, mail),
/// the salves held in the next three, and in the top bit whether the dodge
/// was held last frame, for its edge.
///
/// **A graduate** (a Novice who took a class) has no salves, and those three
/// bits are its clicks: the ones **not yet given**, left, middle and right
/// ([`crate::moves::CLICK_LEFT`] and so on). Written as what is withheld so
/// that all three given is the byte [`Carry::GRADUATED`] has always been.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub struct Carry {
    packed: u8,
    /// Blows the weapon has landed.
    landed: u8,
    /// Damage the armour has turned.
    turned: u16,
    /// Frames until bare hands will send another swing.
    rest: u8,
    /// Frames until the dodge is ready again (mail).
    wait: u8,
}

const WEAPON: u8 = 0b11;
const ARMOUR_AT: u8 = 2;
const SALVES_AT: u8 = 4;
const HELD: u8 = 0x80;
/// The three clicks, as a set.
const ALL_CLICKS: u8 = crate::moves::ALL_CLICKS;
/// A graduate's withheld clicks sit where a Novice's salves do.
const WITHHELD_AT: u8 = SALVES_AT;
/// The most salves three bits hold, which the Oven's carry knob is capped at.
const MOST_SALVES: i32 = 7;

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

/// **The buttons of a graduate who has not all three clicks**: the stick,
/// the look, jump, crouch and dodge, and each click given. No `Q`, `E`, `F`,
/// `R` and no side button. Everything a given click does -- tapped, held, in
/// the air, off a jump -- is read from these, so nothing else is needed.
fn sieve(clicks: u8) -> u16 {
    let mut bits = has() & !Input::LEFT;
    for (click, button) in [
        (crate::moves::CLICK_LEFT, Input::LEFT),
        (crate::moves::CLICK_MIDDLE, Input::MIDDLE),
        (crate::moves::CLICK_RIGHT, Input::RIGHT),
    ] {
        if clicks & click != 0 {
            bits |= button;
        }
    }
    bits
}

/// A knob counted in frames or blows, held in a byte.
fn byte(n: i32) -> u8 {
    n.clamp(0, u8::MAX as i32) as u8
}

impl Carry {
    /// Nobody's Novice: the kit of every seat that is not one.
    pub const NONE: Carry = Carry {
        packed: 0,
        landed: 0,
        turned: 0,
        rest: 0,
        wait: 0,
    };

    /// **A seat that was a Novice and has taken a class** at the top of the
    /// climb ([`World::stepped_up`]): no weapon (so not a Novice, and nothing
    /// here touches its hands), and the dodge's bit set to mark it, so a
    /// second waking word cannot make a Novice of it again. No bytes of its
    /// own.
    pub const GRADUATED: Carry = Carry {
        packed: HELD,
        ..Carry::NONE
    };

    /// Whether this seat has left the Novice behind.
    pub const fn is_graduated(&self) -> bool {
        self.packed & WEAPON == 0 && self.packed & HELD != 0
    }

    /// **A graduate with these clicks** and no other: a set of
    /// [`crate::moves::CLICK_LEFT`], `CLICK_MIDDLE` and `CLICK_RIGHT`. All
    /// three is [`Carry::GRADUATED`].
    pub const fn graduate(clicks: u8) -> Carry {
        Carry {
            packed: HELD | (!clicks & ALL_CLICKS) << WITHHELD_AT,
            ..Carry::NONE
        }
    }

    /// **The clicks this seat's class has**, as a set. All three for every
    /// seat that is not a graduate (a Novice's one click is its weapon,
    /// [`Carry::press`], and is not one of a class's).
    pub const fn clicks(&self) -> u8 {
        if self.is_graduated() {
            !(self.packed >> WITHHELD_AT) & ALL_CLICKS
        } else {
            ALL_CLICKS
        }
    }

    /// **Whether the class is whole**: every click, and with them `Q`, `E`,
    /// `F`, `R` and the ability.
    pub const fn is_whole(&self) -> bool {
        self.clicks() == ALL_CLICKS
    }

    /// **Whether exactly one of the two outer clicks is had**, left or right:
    /// the Dual mage's two hands (`crate::dual`'s one rule for it). False for
    /// every seat that is whole.
    pub const fn has_one_hand(&self) -> bool {
        let c = self.clicks();
        (c & crate::moves::CLICK_LEFT == 0) != (c & crate::moves::CLICK_RIGHT == 0)
    }

    /// Give a graduate these clicks as well as what it has. Nothing for
    /// anybody else; giving a click twice is giving it once.
    pub fn give_clicks(&mut self, clicks: u8) {
        if self.is_graduated() {
            self.packed &= !((clicks & ALL_CLICKS) << WITHHELD_AT);
        }
    }

    /// The three bits as they are stored, for the checksum: a Novice's
    /// salves, or a graduate's withheld clicks.
    pub(crate) const fn bag_bits(&self) -> u32 {
        (self.packed >> SALVES_AT & 0b111) as u32
    }

    /// A Novice with nothing: bare hands, no armour, no salve.
    pub const fn novice() -> Carry {
        Carry {
            packed: 1,
            ..Carry::NONE
        }
    }

    /// **What a Novice keeps when it dies and wakes again.** The weapon in
    /// hand and the armour on (both are worn: the pieces the seat has on, and
    /// their wear so far, since it is the same piece) and the salves in the
    /// bag. The dodge's edge and the weapon's rest and the mail's wait are
    /// moments of a fight, not things carried, so they start again; so does
    /// the wear of a weapon or armour that is not on. A seat that is not a
    /// Novice keeps [`Carry::NONE`]. Nothing is added: a wake is the same
    /// kit, with its moments put back.
    pub fn kept_through_death(&self) -> Carry {
        if self.is_graduated() {
            return Carry::graduate(self.clicks());
        }
        if !self.is_novice() {
            return Carry::NONE;
        }
        let landed = if self.weapon().is_some() {
            self.landed
        } else {
            0
        };
        let turned = if self.armour().is_some() {
            self.turned
        } else {
            0
        };
        Carry {
            packed: self.packed & !HELD,
            landed,
            turned,
            rest: 0,
            wait: 0,
        }
    }

    /// Whether this seat is a Novice at all.
    pub const fn is_novice(&self) -> bool {
        self.packed & WEAPON != 0
    }

    /// The weapon in hand, if it is one (bare hands are none).
    pub const fn weapon(&self) -> Option<Weapon> {
        match self.packed & WEAPON {
            2 => Some(Weapon::Spear),
            3 => Some(Weapon::Maul),
            _ => None,
        }
    }

    /// The armour on.
    pub const fn armour(&self) -> Option<Armour> {
        match self.packed >> ARMOUR_AT & 0b11 {
            1 => Some(Armour::Jerkin),
            2 => Some(Armour::Mail),
            _ => None,
        }
    }

    /// **What the left click is, in words**: the weapon's name and two words
    /// for what it does, for the tile. The other clicks are empty for a
    /// Novice ([`Carry::press`]).
    pub const fn click_words(&self) -> (&'static str, &'static str) {
        match self.weapon() {
            Some(Weapon::Spear) => ("Spear", "long thrust"),
            Some(Weapon::Maul) => ("Maul", "heavy slam"),
            None => ("Bare hands", "short swing"),
        }
    }

    /// Pots of salve held. A graduate holds none: its bits are its clicks.
    pub const fn salves(&self) -> i32 {
        if !self.is_novice() {
            return 0;
        }
        (self.packed >> SALVES_AT & 0b111) as i32
    }

    /// Blows the weapon has landed since it was taken.
    pub const fn landed(&self) -> i32 {
        self.landed as i32
    }

    /// Damage the armour has turned since it was put on.
    pub const fn turned(&self) -> i32 {
        self.turned as i32
    }

    fn set_weapon(&mut self, w: Option<Weapon>) {
        let code = match w {
            None => 1,
            Some(Weapon::Spear) => 2,
            Some(Weapon::Maul) => 3,
        };
        self.packed = self.packed & !WEAPON | code;
    }

    fn set_armour(&mut self, a: Option<Armour>) {
        let code = match a {
            None => 0,
            Some(Armour::Jerkin) => 1,
            Some(Armour::Mail) => 2,
        };
        self.packed = self.packed & !(0b11 << ARMOUR_AT) | code << ARMOUR_AT;
    }

    fn set_salves(&mut self, n: i32) {
        self.packed =
            self.packed & !(0b111 << SALVES_AT) | (n.clamp(0, MOST_SALVES) as u8) << SALVES_AT;
    }

    /// **The buttons this Novice's hands send**: the left click is the weapon
    /// -- the plain swing bare-handed (and slow: one in [`t::salvage_hand_rest`]
    /// frames), the Champion's spear or hammer with one in hand -- and a
    /// dodge that mail holds off is not sent. Nobody's Novice is not touched.
    ///
    /// **A graduate who has not all three clicks** sends what [`sieve`] lets
    /// through: the clicks given and the body's own buttons.
    pub fn press(&mut self, mut bits: u16) -> u16 {
        if !self.is_whole() {
            return bits & sieve(self.clicks());
        }
        if !self.is_novice() {
            return bits;
        }
        let was = self.packed & HELD != 0;
        let held = bits & Input::SHIFT != 0;
        self.packed = self.packed & !HELD | if held { HELD } else { 0 };
        let pressed = held && !was;
        bits &= has();
        if self.rest > 0 {
            self.rest -= 1;
        }
        if bits & Input::LEFT != 0 {
            match self.weapon() {
                Some(Weapon::Spear) => bits = bits & !Input::LEFT | Input::RIGHT,
                Some(Weapon::Maul) => bits = bits & !Input::LEFT | Input::MIDDLE,
                None if self.rest > 0 => bits &= !Input::LEFT,
                None => self.rest = byte(t::salvage_hand_rest()),
            }
        }
        if self.wait > 0 {
            self.wait -= 1;
            bits &= !Input::SHIFT;
        } else if pressed && self.armour() == Some(Armour::Mail) {
            self.wait = byte(t::salvage_mail_lock());
        }
        bits
    }

    /// A blow of the weapon's landed: its wear, and what it broke if it was
    /// the last. The sim calls it for each blow it resolves as landed.
    pub fn landed_blow(&mut self) -> Option<Broke> {
        let w = self.weapon()?;
        self.landed = self.landed.saturating_add(1);
        if self.landed as i32 >= weapon_worth(w) {
            self.set_weapon(None);
            self.landed = 0;
            return Some(Broke::Weapon(w));
        }
        None
    }

    /// The share per cent of every wound the armour on turns. Zero with none.
    pub fn worn(&self) -> u8 {
        match self.armour() {
            Some(Armour::Jerkin) => t::salvage_jerkin_soak().clamp(0, 100) as u8,
            Some(Armour::Mail) => t::salvage_mail_soak().clamp(0, 100) as u8,
            None => 0,
        }
    }

    /// **A wound, as the armour lets it through** (`Player::wound`, after the
    /// ward): the Oven's share of it turned, whole numbers, rounded down the
    /// same way on every machine; no more than the armour has left in it;
    /// what was turned counted against it, and the armour gone once it is
    /// spent. What got through, and what gave out if it did.
    pub fn turn(&mut self, damage: i32) -> (i32, Option<Broke>) {
        let Some(a) = self.armour() else {
            return (damage, None);
        };
        if damage <= 0 {
            return (damage, None);
        }
        let worth = armour_worth(a);
        let left = (worth - self.turned as i32).max(0);
        let turned = ((damage as i64 * self.worn() as i64 / 100) as i32).min(left);
        self.turned = (self.turned as i32 + turned) as u16;
        if self.turned as i32 >= worth {
            self.set_armour(None);
            self.turned = 0;
            return (damage - turned, Some(Broke::Armour(a)));
        }
        (damage - turned, None)
    }

    /// What taking `piece` would set down: the piece in the slot it fills,
    /// if there is one. A salve fills no slot, so it never sets anything down.
    pub fn would_set_down(&self, piece: Piece) -> Option<Piece> {
        match piece {
            Piece::Weapon(_) => self.weapon().map(Piece::Weapon),
            Piece::Armour(_) => self.armour().map(Piece::Armour),
            Piece::Salve => None,
        }
    }

    /// Whether `piece` can be taken now, as [`Carry::take`] would say.
    pub fn refusal(&self, piece: Piece) -> Option<Refused> {
        if !self.is_novice() {
            return Some(Refused::NoKit);
        }
        match piece {
            Piece::Salve if self.salves() >= t::salvage_salve_carry().min(MOST_SALVES) => {
                Some(Refused::Full)
            }
            _ => None,
        }
    }

    /// Put `piece` on, in hand or in the bag. What it replaced, to be set down.
    pub fn take(&mut self, piece: Piece) -> Result<Option<Piece>, Refused> {
        if let Some(why) = self.refusal(piece) {
            return Err(why);
        }
        match piece {
            Piece::Weapon(w) => {
                self.landed = 0;
                let old = self.weapon().map(Piece::Weapon);
                self.set_weapon(Some(w));
                Ok(old)
            }
            Piece::Armour(a) => {
                self.turned = 0;
                self.wait = 0;
                let old = self.armour().map(Piece::Armour);
                self.set_armour(Some(a));
                Ok(old)
            }
            Piece::Salve => {
                self.set_salves(self.salves() + 1);
                Ok(None)
            }
        }
    }

    /// **Whether a salve may be taken** by somebody missing `missing`
    /// health: one is held, and the pot would not be mostly wasted -- the
    /// seat is missing at least [`t::salvage_salve_floor`] per cent of what
    /// it mends.
    pub fn may_drink(&self, missing: i32) -> bool {
        self.salves() > 0
            && missing as i64 * 100
                >= t::salvage_salve_heals() as i64 * t::salvage_salve_floor() as i64
            && missing > 0
    }

    /// The pot is spent here; the mend itself is the world's.
    pub fn drink(&mut self) -> bool {
        if self.salves() > 0 {
            self.set_salves(self.salves() - 1);
            return true;
        }
        false
    }

    /// The two clocks, for the checksum.
    pub const fn rest_and_wait(&self) -> u32 {
        (self.rest as u32) << 8 | self.wait as u32
    }

    /// Blows a weapon has left, and damage armour can still turn.
    pub fn left(&self) -> (Option<i32>, Option<i32>) {
        let w = self.weapon().map(|w| weapon_worth(w) - self.landed as i32);
        let a = self.armour().map(|a| armour_worth(a) - self.turned as i32);
        (w, a)
    }
}

/// Blows a weapon lasts, by the Oven.
pub fn weapon_worth(w: Weapon) -> i32 {
    match w {
        Weapon::Spear => t::salvage_spear_blows(),
        Weapon::Maul => t::salvage_maul_blows(),
    }
}

/// Damage a piece of armour turns before it gives, by the Oven.
pub fn armour_worth(a: Armour) -> i32 {
    match a {
        Armour::Jerkin => t::salvage_jerkin_worth(),
        Armour::Mail => t::salvage_mail_worth(),
    }
}

/// **What the caravan's wreck holds**, piece by piece, in the order of
/// [`crate::underfall::wreck::PIECES`] -- the one table of where they lie
/// (the Underfall's, at its hulk). The armour and the weapons are on the
/// landing round the hulk, where a Novice comes to them together a few steps
/// from where it woke; the salves were thrown down the terraces, one on each
/// tier and one at the foot, so the way down is the way past them. Eight pieces, and [`LOOSE`] is eight.
pub const WRECK: [Piece; 8] = [
    Piece::Armour(Armour::Jerkin),
    Piece::Weapon(Weapon::Spear),
    Piece::Weapon(Weapon::Maul),
    Piece::Armour(Armour::Mail),
    Piece::Salve,
    Piece::Salve,
    Piece::Salve,
    Piece::Salve,
];

/// Where the wagon itself is: the Underfall's hulk, `(x, z)` in map metres.
pub const WAGON: (i32, i32) = crate::underfall::wreck::HULK;

impl World {
    /// Where a map point is in the world's own coordinates
    /// (`underfall::wreck::pieces` is on the floor in map coordinates; the
    /// world runs in its place's, `World::map_origin`).
    fn wreck_at(&self, at: V3) -> V3 {
        at.sub(self.map_origin())
    }

    /// Where the wagon is (the hulk), as the world holds it. The hulk is a
    /// box, so its floor is read from a piece lying in its lee.
    pub fn wagon_at(&self, _from: usize) -> V3 {
        let lee = self.wreck_at(crate::underfall::wreck::pieces()[0]);
        let o = self.map_origin();
        V3::new(
            Fx::from_int(WAGON.0).sub(o.x),
            lee.y,
            Fx::from_int(WAGON.1).sub(o.z),
        )
    }

    /// **Seat `i` wakes as a Novice** (`Destination::Novice`): bare hands and
    /// nothing else, and in the Underfall the wreck laid about it, as many
    /// pieces as there is room on the floor for. Once only: a seat that is a
    /// Novice already, or a wreck already lying, changes nothing.
    pub(crate) fn woken(&mut self, i: usize) {
        if self
            .players
            .get(i)
            .is_none_or(|p| p.kit.is_novice() || p.kit.is_graduated())
        {
            return;
        }
        self.players[i].kit = Carry::novice();
        let lying = self
            .loose
            .iter()
            .flatten()
            .any(|l| matches!(l.item, Item::Gear(_)));
        if lying || !crate::underfall::is(self.arena) {
            return;
        }
        let spots = crate::underfall::wreck::pieces();
        for (piece, spot) in WRECK.into_iter().zip(spots) {
            let at = self.wreck_at(spot);
            self.lay(Item::Gear(piece), at);
        }
    }

    /// **Whether seat `i` may take its first class here**: a Novice, on its
    /// feet and alive, at the top of the Underfall's climb, on the lid or on
    /// the broken rock, within [`t::salvage_top_reach`] of that rock
    /// (`underfall::step_up`).
    pub fn may_step_up(&self, i: usize) -> bool {
        let Some(p) = self.players.get(i) else {
            return false;
        };
        if !p.kit.is_novice() || p.health <= 0 || !p.grounded {
            return false;
        }
        crate::underfall::is(self.arena)
            && crate::underfall::step_up::at_the_stop(
                p.pos.add(self.map_origin()),
                t::salvage_top_reach(),
            )
    }

    /// **Seat `i` becomes `class`** (`Destination::Become`), or nothing
    /// happens: it may not here ([`World::may_step_up`]), or the class is not
    /// one of the movers. The Novice's weapon, armour and salves stay behind;
    /// the body keeps its share of health and its morph.
    pub(crate) fn stepped_up(&mut self, i: usize, class: crate::Class) {
        if !self.may_step_up(i) || !crate::class::MOVERS.contains(&class) {
            return;
        }
        self.recast_in_place(i, class);
        self.players[i].kit = Carry::graduate(0);
        self.give_click(i, 1);
    }

    /// **Seat `i` has the first `nth` clicks of its class** by
    /// [`crate::moves::click_order`]: one as it takes the class, two when its
    /// first small hunt is won, three after. For a graduate only; a click it
    /// has already is left, so this may be called any number of times.
    pub fn give_click(&mut self, i: usize, nth: usize) {
        if let Some(p) = self.players.get_mut(i) {
            p.kit.give_clicks(crate::moves::first_clicks(p.class, nth));
        }
    }

    /// **A developer's set** (`Destination::Clicks`, heard in a developer's
    /// world only): seat `i` has exactly these clicks, whatever it was.
    pub(crate) fn clicks_set(&mut self, i: usize, clicks: u8) {
        let dev = self.dev;
        if let Some(p) = self.players.get_mut(i)
            && dev
            && !p.kit.is_novice()
        {
            p.kit = Carry::graduate(clicks);
        }
    }

    /// **The piece of the wreck nearest seat `i`** within [`t::salvage_reach`]
    /// of its feet, and on its own level: its slot in [`World::loose`], and
    /// what it is. The first of equals.
    pub fn piece_within_reach(&self, i: usize) -> Option<(usize, Piece)> {
        let p = self.players.get(i)?;
        let reach = t::salvage_reach();
        let mut best: Option<(usize, Piece, Fx)> = None;
        for (k, l) in self.loose.iter().enumerate().take(LOOSE) {
            let Some(Lying {
                item: Item::Gear(piece),
                at,
                ..
            }) = *l
            else {
                continue;
            };
            let flat = V3::new(at.x.sub(p.pos.x), Fx::ZERO, at.z.sub(p.pos.z)).len();
            let up = at.y.sub(p.pos.y).abs();
            if flat <= reach
                && up <= t::body_height()
                && best.is_none_or(|(_, _, d)| flat.raw() < d.raw())
            {
                best = Some((k, piece, flat));
            }
        }
        best.map(|(k, piece, _)| (k, piece))
    }

    /// **Seat `i` takes the piece nearest it** (`Destination::Take`), or
    /// nothing happens: it is down, it is nobody's Novice, nothing lies
    /// within reach, or the piece is a salve and its hands are full. A piece
    /// for a slot already filled sets the old one down where the seat stands,
    /// in the slot the new one has just left: a swap always has room.
    pub(crate) fn taken(&mut self, i: usize) {
        let Some(p) = self.players.get(i) else {
            return;
        };
        if p.health <= 0 {
            return;
        }
        // A piece of the Novice's wreck first; else a part of the morph's.
        let piece = if p.kit.is_novice() {
            self.piece_within_reach(i)
        } else {
            None
        };
        let Some((k, piece)) = piece else {
            self.take_part(i);
            return;
        };
        let feet = self.players[i].pos;
        if let Ok(old) = self.players[i].kit.take(piece) {
            self.loose[k] = old.map(|old| Lying {
                item: Item::Gear(old),
                at: feet,
                since: self.frame,
            });
        }
    }
}
