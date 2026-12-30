//! Player input for one tick.
//!
//! Mirrors `docs/design/controls.md`. Click means attack, WASD means move,
//! space means jump, and **shift means dodge and nothing else**. It used to
//! also be the attack modifier -- shift plus a click threw the committed
//! version of that attack -- and the two meanings needed the click to tell them
//! apart, which is a modifier whose meaning depends on what else your hand is
//! doing. One key, one verb.
//!
//! Buttons are packed into a `u16` because inputs are what cross the wire every
//! frame, and rollback sends several at once.
//!
//! **Aim rides along with them.** Movement and attacks resolve relative to
//! where the player is looking, which makes the look direction gameplay state,
//! not presentation -- and every peer has to agree on it bit for bit or the
//! simulations diverge. Sending it as input is what makes that free: it arrives
//! by the same path as the buttons, gets predicted and rolled back by the same
//! machinery, and the camera itself stays out of the snapshot entirely.

use crate::fixed::{Fx, cos_turns, sin_turns};
use crate::math::V3;
use crate::species::SpeciesId;

/// One tick of input from one player.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct Input {
    pub bits: u16,
    /// Where the player is looking, in 1/65536 of a turn, measured in the
    /// horizontal plane.
    ///
    /// **On the wire this is the mouse; inside a frame it is the whole look.**
    /// `state::World::advance` folds the creature's turning into it (see
    /// [`Input::turned`]) before anything reads it, so every part of the
    /// simulation that asks where a fighter is looking -- the eye, the ray out
    /// of it, the facing, the walk -- gets the same angle from the same field.
    ///
    /// Integer turns rather than radians, for two reasons. It cannot drift or
    /// wrap wrong -- every `u16` is a valid angle and adding past a full turn
    /// wraps exactly, for free. And because `Fx` is 16.16, the raw `u16` *is*
    /// the fractional part of a turn already, so `aim_turns` is a widening
    /// cast rather than a conversion with rounding to disagree about.
    ///
    pub aim: u16,
    /// How far above or below the horizon the player is looking, in the same
    /// 1/65536 of a turn, signed.
    ///
    /// It used to be renderer-local, on the grounds that it moved the camera
    /// and nothing else. That stopped being true the moment abilities started
    /// landing **where the crosshair is**: the crosshair is a line in space, a
    /// line needs two angles, and where an ability lands is as much gameplay as
    /// where you walk. So it rides along with the yaw, by the same path, and
    /// rollback predicts and corrects it with the same machinery.
    ///
    /// Signed rather than wrapped, because pitch does not wrap -- it is clamped
    /// to a little under a quarter turn either way, and a pitch that wrapped
    /// past vertical would be a camera nobody could use.
    pub pitch: i16,
    /// A request to go somewhere else: the arena picker. Zero, nearly always.
    ///
    /// **On the wire because it is the only thing both peers agree on per
    /// frame.** Changing arena or creature is a fresh fight, and a fresh fight
    /// built by one client on the frame it pressed the key would be built on a
    /// different frame by the other, or never. Sent as input, it is predicted,
    /// confirmed and rolled back like a button, and `World::advance_class` acts on it
    /// on the same frame on both machines. See `docs/design/arenas.md`.
    pub travel: Travel,
    /// **A knob of the Oven moved in a match**: nothing, nearly always. On
    /// the wire for the reason `travel` is -- a rule changed on one machine
    /// on the frame its player let go of a slider is a different game from
    /// the next frame on -- and taken into the world as the frame is made
    /// (`crate::oven::Edits`).
    pub tune: Tune,
}

/// One knob set to one value: `cell` is the knob's [`crate::oven::Knob::cell`]
/// plus one, and nought is no edit, which is what the default is.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct Tune {
    pub cell: u16,
    pub raw: i32,
}

impl Tune {
    pub const NONE: Tune = Tune { cell: 0, raw: 0 };

    /// The knob numbered `cell` set to `raw`.
    pub const fn set(cell: u16, raw: i32) -> Tune {
        Tune {
            cell: cell.wrapping_add(1),
            raw,
        }
    }

    /// The knob and its value, if this is an edit.
    pub const fn edit(self) -> Option<(u16, i32)> {
        match self.cell {
            0 => None,
            c => Some((c - 1, self.raw)),
        }
    }
}

/// Where a [`Input::travel`] request goes. One byte, and a second for seats.
///
/// **Sixteen bits and, for a class past the seventh, eight more** (2026-12-28:
/// `Travel`'s bits 16 to 23, the class code above its low three -- see
/// `class_code`). Every other request is the sixteen bits it always was.
///
/// `0` is no request and `1` is versus. `2`, `3` and `4` are restart, pause
/// and step. `001s sccc` is a class change: seat `s` becomes class `c` where
/// it stands (`c` seven, a class there is not, is seat `s` ready to fight)
/// -- the seat's low two bits there and the rest in
/// the high byte, which every other request leaves zero. One byte held four
/// seats, and an assertion stopped the build at a fifth; the high byte holds
/// every seat there can be, and a byte written before it reads the same. A hunt sets the top bit, keeps the
/// species in the low five and its **temper** in the two between
/// (`crate::temper`): `1tt sssss`. So the temper travels with the creature, on
/// the same frame, and a rollback that crosses the start of a tempered hunt
/// replays it at the same temper -- there is no second message to agree on.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub struct Travel(pub u32);

// Five bits of species in a hunt's travel byte: every id there is has to fit.
const _: () = assert!(crate::species::COUNT <= Travel::SPECIES as usize + 1);

/// What a [`Travel`] byte means.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Destination {
    /// Fight each other, in the proving ground.
    Versus,
    /// Hunt a creature, in its own arena, at a temper.
    Hunt(SpeciesId, u8),
    /// No creature, in a chosen arena: a jump course (`crate::course`).
    Arena(crate::arena::ArenaId),
    /// The same fight, restarted, as it is: Backspace.
    Restart,
    /// Pause, or carry on: P. Stays paused through a trip.
    Pause,
    /// Pause if running, and play exactly this frame: `]`.
    Step,
    /// This seat's fighter becomes this class, where it stands: nobody else
    /// is touched. Tab, and the class pickers: on the wire for the reason
    /// every trip is, so a class can change mid-match against a person. In
    /// a versus round the classes are locked, and the request is only heard
    /// in the pick before it ([`crate::state::Phase::Picking`]).
    Class { seat: usize, class: crate::Class },
    /// **This seat is done choosing**: Enter, in the pick before a versus
    /// round. The round starts as soon as every seat in it has said so.
    Ready { seat: usize },
    /// **The valley** (`crate::valley`): Hearth's square, with the journey so
    /// far kept. What a run starts in, and what `V` goes back to.
    Valley,
    /// **This seat's player has left the match**: their connection is gone.
    /// Not sent by anybody -- the rollback session writes it into a seat's
    /// input from the frame it gives the seat up as disconnected, which it
    /// does on the same frame on every machine (`net::ggrs_glue`). The seat's
    /// fighter is taken out of the world for as long as it is said, exactly
    /// as an empty seat is ([`crate::state::World::away`]).
    Left,
    /// **This creature has been beaten**, on the sender's record: what a
    /// player's trophies light the valley's waystones by. Not a trip; it sets
    /// a bit of the journey on the frame it arrives, on both machines, which
    /// is how two players who have each beaten different things share a
    /// valley that is open as far as the more travelled of them has been.
    Credit(SpeciesId),
    /// **Feed the morph this item** (`crate::keep`), chosen from the bag.
    /// It names the item, not where it was in a bag: the bag is the
    /// sender's own, and the other machine only has to agree it was used.
    Feed(crate::keep::Item),
    /// **Set this item down from the bag** (`crate::morph_seat`): onto the
    /// floor ahead of the sender, as a part is picked up from it. Refused
    /// unless the sender's bag holds it.
    SetDown(crate::keep::Item),
    /// **A dev's grant** from the `--dev` item panel: an egg carried, a
    /// trophy handed to the sender's game through `World::picked`. **Heard
    /// only in a developer's world** (`World::dev`, [`crate::keep`]'s
    /// `granted`): a play world ignores it, whoever sent it. **Only the dev
    /// panel sends it**: a level's own parts are never granted (they are
    /// taken, `Destination::Take`, which names nothing), so nothing in play
    /// needs it. The flag, not the word, is what makes it a dev's.
    Grant(crate::keep::Item),
    /// **Fast travel**: everybody stood on this cairn of the valley, by its
    /// place in [`crate::valley::cairns`], and it made their checkpoint --
    /// out of a fight only. Which cairns a player may pick is their game's
    /// to say (the ones they have touched; every one in `--dev`); the world
    /// only checks it is a cairn.
    Cairn(u8),
    /// **Somebody joins the fight in progress** at this seat, as this class
    /// ([`crate::state::World::seat_join`]): sent by the room's host, once
    /// the newcomer has a line to everybody, so every machine seats them on
    /// the same frame -- the frame the match's lineup then changes at.
    Admit { seat: usize, class: crate::Class },
    /// **"Start match"**, pressed or taken back: this seat's flag flips
    /// ([`crate::state::World::starting`]). When every seat in the fight has
    /// it the world starts the match itself, on the same frame on every
    /// machine. Not [`Destination::Ready`], which is done choosing a class in
    /// a round's pick.
    Start,
    /// **The sender takes a salve** from what they carry (`crate::salvage`):
    /// refused by the world unless they hold one and are missing at least
    /// half of what it mends; otherwise the world spends the pot and mends
    /// them by the Oven's amount, on the frame it arrives, on every machine.
    Mend,
    /// **The sender takes the piece of the wreck nearest them**
    /// (`crate::salvage`): within the Oven's reach, from `World::loose`, into
    /// what they carry -- a full slot sets the old piece down where they
    /// stand -- or nothing happens.
    Take,
    /// **The sender wakes as a Novice** (`crate::salvage`): bare hands and
    /// nothing else, and the caravan's wreck laid about them in the Underfall.
    /// Once; the first frame of a Novice's tape.
    Novice,
    /// **The sender, a Recruit before that class's hunter at the camp on the
    /// top of the climb, becomes this class** (`crate::advance`,
    /// `World::advance_class`): refused from anywhere else, by anybody else,
    /// and for the Bulwark, which has no hunter.
    Become(crate::Class),
    /// **The sender wakes with a morph** (`crate::morph_seat`): a young,
    /// formless one with an empty bag. Once; the first frame of a morph
    /// session's tape, so that the tape reproduces it.
    Morph,
    /// Hold out a hand to the little creature beside the wreck.
    Befriend,
    /// **The sender presses their class's ability** (`crate::moves::ability`):
    /// begun on the frame it arrives if their fighter could begin a move then,
    /// and dropped if not -- it is not kept through an impact freeze or a
    /// buffer. A word because every button bit is taken. A class with no
    /// ability ignores it.
    Ability,
    /// **The sender's word to the yard of targets** (`crate::targets`): again
    /// from the start mark, the next course, or the one before. Heard only
    /// there.
    Course(CourseWord),
    /// **The sender's word to the cart's crew** (`crate::cart`): obeyed only
    /// from within reach of the thing it names.
    Crew(CrewWord),
}

/// What a runner asks of the yard of targets.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CourseWord {
    Again,
    Next,
    Previous,
}

impl CourseWord {
    pub const ALL: [CourseWord; 3] = [CourseWord::Again, CourseWord::Next, CourseWord::Previous];
}

/// What a hunter does with the cart: no button is free, so each is a word.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CrewWord {
    /// Take up the hauling line, or put it down.
    Haul,
    /// Open the cart.
    Open,
    /// Lash yourself to the mast, or unlash.
    Lash,
    FireOne,
    FireTwo,
    CutOne,
    CutTwo,
}

impl CrewWord {
    pub const ALL: [CrewWord; 7] = [
        CrewWord::Haul,
        CrewWord::Open,
        CrewWord::Lash,
        CrewWord::FireOne,
        CrewWord::FireTwo,
        CrewWord::CutOne,
        CrewWord::CutTwo,
    ];
}

// Every creature's credit byte lies below the mend byte. A twenty-third
// species would collide with it (`docs/world/systems/bytes-plan-novice-kit.md`).
const _: () =
    assert!(crate::species::COUNT + Travel::CREDIT as usize <= Travel::MEND_BYTE as usize);

const _: () = assert!(
    crate::state::MAX_PLAYERS <= 4 << 8,
    "a class change carries ten bits of seat"
);

/// **A class on the wire** (2026-12-28, the owner: "a little extra room in the
/// network for classes ... when and if we tackle subclasses"): its place in
/// [`crate::class::ALL_CLASSES`], counted past seven, which is the code
/// `ready` already uses -- so the six there are, and a seventh, are written
/// as they were, and an eighth is code eight. The code's low three bits are
/// where the three class bits of every class word always were; the rest are
/// `Travel`'s bits 16 to 23, nought for every code under eight. Two thousand
/// classes.
const fn class_code(class: crate::Class) -> u32 {
    let index = class as u32;
    if index >= Travel::READY_INDEX as u32 {
        index + 1
    } else {
        index
    }
}

/// The class a wire code names, if there is one: not `ready`, and not past
/// the last.
const fn class_of_code(code: u32) -> Option<crate::Class> {
    if code == Travel::READY_INDEX as u32 {
        return None;
    }
    let index = if code > Travel::READY_INDEX as u32 {
        code - 1
    } else {
        code
    };
    if (index as usize) < crate::class::ALL_CLASSES.len() {
        Some(crate::class::ALL_CLASSES[index as usize])
    } else {
        None
    }
}

impl Travel {
    /// A word of the low sixteen bits, which is every request but a class
    /// word with a class past the seventh.
    const fn low(word: u16) -> Travel {
        Travel(word as u32)
    }
    /// The class code's bits above the three in the low word: `Travel`'s
    /// bits 16 to 23.
    const MORE_SHIFT: u32 = 16;
    const MORE: u32 = 0xFF;
    /// **Does a word with this low half carry more bits above it?** Only a
    /// class word does (change, admit, become): what a packet that writes the
    /// high half only where there is one reads to know whether it is there.
    pub const fn carries_more(low: u16) -> bool {
        let high = low >> 8;
        let l = low & Travel::LOW;
        (l == Travel::MEND_BYTE && high & !Travel::CLASS_INDEX == Travel::BECOME_HIGH)
            || (l == Travel::START_BYTE && high & Travel::ADMIT != 0)
            || l & (Travel::HUNT | Travel::ARENA | Travel::CLASS) == Travel::CLASS
    }
    /// The high half of a word, as the byte it is, and a word put back
    /// together from its low half and that byte.
    pub const fn more_byte(self) -> u8 {
        (self.0 >> Travel::MORE_SHIFT & Travel::MORE) as u8
    }
    pub const fn with_more(low: u16, more: u8) -> Travel {
        Travel(low as u32 | (more as u32) << Travel::MORE_SHIFT)
    }
    /// `class`'s bits above the low three, in place.
    const fn more_of(class: crate::Class) -> u32 {
        (class_code(class) >> 3 & Travel::MORE) << Travel::MORE_SHIFT
    }
    /// The class code a word names: its low three bits and the more bits.
    const fn code_of(low3: u16, word: u32) -> u32 {
        low3 as u32 | (word >> Travel::MORE_SHIFT & Travel::MORE) << 3
    }
    pub const NONE: Travel = Travel::low(0);
    pub const VERSUS: Travel = Travel::low(1);
    /// The training controls, on the wire so they work against a person the
    /// way they work for two people at one keyboard: see [`Destination`].
    pub const RESTART: Travel = Travel::low(2);
    pub const PAUSE: Travel = Travel::low(3);
    pub const STEP: Travel = Travel::low(4);
    /// See [`Destination::Valley`].
    pub const VALLEY: Travel = Travel::low(5);
    /// See [`Destination::Left`].
    pub const LEFT: Travel = Travel::low(6);
    /// See [`Destination::Start`]: the last byte of the credits' range,
    /// which no creature reaches ([`Travel::credit`] refuses it).
    pub const START: Travel = Travel::low(Travel::START_BYTE);
    const START_BYTE: u16 = Travel::CLASS - 1;
    /// See [`Destination::Mend`]: the byte below the ready byte, which the
    /// credits' range would reach only with a twenty-third creature. Its high
    /// byte says which word it is: nothing for a mend, `1` for a take, `2`
    /// for a Novice's waking.
    const MEND_BYTE: u16 = Travel::START_BYTE - 1;
    const TAKE_HIGH: u16 = 1;
    const NOVICE_HIGH: u16 = 2;
    const MORPH_HIGH: u16 = 3;
    const BEFRIEND_HIGH: u16 = 5;
    const ABILITY_HIGH: u16 = 4;
    /// `0x10` and the class's index: [`Destination::Become`].
    const BECOME_HIGH: u16 = 0x10;
    /// See [`Destination::Mend`].
    pub const MEND: Travel = Travel::low(Travel::MEND_BYTE);
    /// See [`Destination::Take`].
    pub const TAKE: Travel = Travel::low(Travel::MEND_BYTE | Travel::TAKE_HIGH << 8);
    /// See [`Destination::Novice`].
    pub const NOVICE: Travel = Travel::low(Travel::MEND_BYTE | Travel::NOVICE_HIGH << 8);
    pub const BEFRIEND: Travel = Travel::low(Travel::MEND_BYTE | Travel::BEFRIEND_HIGH << 8);
    /// See [`Destination::Morph`].
    pub const MORPH: Travel = Travel::low(Travel::MEND_BYTE | Travel::MORPH_HIGH << 8);
    /// See [`Destination::Ability`].
    pub const ABILITY: Travel = Travel::low(Travel::MEND_BYTE | Travel::ABILITY_HIGH << 8);
    /// `0x20` and the word's place in [`CrewWord::ALL`], on the mend byte.
    const CREW_HIGH: u16 = 0x20;
    /// `0x30` and the word's place in [`CourseWord::ALL`], on the mend byte.
    const COURSE_HIGH: u16 = 0x30;
    /// See [`Destination::Course`].
    pub const fn course(word: CourseWord) -> Travel {
        Travel::low(Travel::MEND_BYTE | (Travel::COURSE_HIGH + word as u16) << 8)
    }
    /// See [`Destination::Crew`].
    pub const fn crew(word: CrewWord) -> Travel {
        Travel::low(Travel::MEND_BYTE | (Travel::CREW_HIGH + word as u16) << 8)
    }
    /// See [`Destination::Become`].
    pub const fn step_up(class: crate::Class) -> Travel {
        let index = class_code(class) as u16 & Travel::CLASS_INDEX;
        Travel(
            Travel::low(Travel::MEND_BYTE | (Travel::BECOME_HIGH | index) << 8).0
                | Travel::more_of(class),
        )
    }
    /// `7`, the cairn in the high byte: see [`Destination::Cairn`].
    const CAIRN: u16 = 7;
    /// `000c cccc` from eight: a creature credited, see [`Destination::Credit`].
    /// With a high byte, one of that creature's items: `0iii iiii` granted
    /// ([`Travel::grant`]), `1iii iiii` fed ([`Travel::feed`]) -- one for
    /// its egg, two and up for a trophy by its kind.
    const CREDIT: u16 = 8;
    /// The high byte's mark of a feeding.
    const FED: u16 = 0x80;
    /// The high byte's mark of a part set down.
    const SET: u16 = 0x40;
    const HUNT: u16 = 0x80;
    /// `01aa aaaa`: no creature, in arena `a` -- its low six bits, the rest
    /// in the high byte.
    const ARENA: u16 = 0x40;
    const ARENA_LOW: u16 = 0x3F;
    const ARENA_SHIFT: u16 = 6;
    /// `001s sccc`: seat `s` (its low two bits) becomes class `c` (three:
    /// there are six), the seat's higher bits in the high byte. It was `001s
    /// cccc` while there were two seats; [`Travel::from_two_seats`] reads a
    /// byte written that way.
    const CLASS: u16 = 0x20;
    /// The high byte's mark of an admission, on [`Travel::START`]'s byte.
    const ADMIT: u16 = 0x40;
    /// An admission's seat bits in the high byte: seats up to eight.
    const ADMIT_SEATS: u16 = 0x38;
    const SEAT_SHIFT: u16 = 3;
    const SEATS: u16 = 0x18;
    const CLASS_INDEX: u16 = 0x07;
    /// The class index no class has: `001s s111` is seat `s` ready.
    const READY_INDEX: u16 = 0x07;
    const SPECIES: u16 = 0x1F;
    const TEMPER_SHIFT: u16 = 5;
    const TEMPER: u16 = 0x03;
    /// The request itself: everything but a class change's high seat bits.
    const LOW: u16 = 0xFF;

    /// Hunt a creature as tuned.
    pub const fn hunt(species: SpeciesId) -> Travel {
        Travel::tempered(species, 0)
    }

    /// Hunt a creature at a temper. A temper past what two bits hold is the
    /// highest they do.
    pub const fn tempered(species: SpeciesId, temper: u8) -> Travel {
        let t = if temper as u16 > Travel::TEMPER {
            Travel::TEMPER
        } else {
            temper as u16
        };
        Travel::low(Travel::HUNT | t << Travel::TEMPER_SHIFT | (species.0 as u16 & Travel::SPECIES))
    }

    /// Go to an arena with nobody in it to hunt: a jump course, a stage, a
    /// tutorial hall. The id's low six bits are in the byte and the rest in
    /// the high byte, so an id under sixty-four is written as it always was
    /// -- and one past it (the halls) is not silently no request, which it
    /// was until 2026-10-23.
    pub const fn arena(id: crate::arena::ArenaId) -> Travel {
        let id = id.0 as u16;
        Travel::low(Travel::ARENA | (id & Travel::ARENA_LOW) | (id >> Travel::ARENA_SHIFT) << 8)
    }

    /// Credit a creature to the valley's journey. A species past what the
    /// byte holds is no request.
    pub const fn credit(species: SpeciesId) -> Travel {
        if species.0 as u32 + Travel::CREDIT as u32 >= Travel::MEND_BYTE as u32 {
            Travel::NONE
        } else {
            Travel::low(Travel::CREDIT + species.0 as u16)
        }
    }

    /// Seat `seat` is taken, mid-fight, by a newcomer playing `class`:
    /// [`Travel::START`]'s byte with `01ss sccc` in the high byte -- every
    /// other byte's high byte is spoken for, a class change's by seats up to
    /// a thousand.
    pub const fn admit(seat: usize, class: crate::Class) -> Travel {
        Travel(
            Travel::low(
                Travel::START_BYTE
                    | (Travel::ADMIT
                        | ((seat as u16) << Travel::SEAT_SHIFT & Travel::ADMIT_SEATS)
                        | (class_code(class) as u16 & Travel::CLASS_INDEX))
                        << 8,
            )
            .0 | Travel::more_of(class),
        )
    }

    /// Seat `seat`'s fighter becomes `class`, where it stands.
    pub const fn class(seat: usize, class: crate::Class) -> Travel {
        Travel(
            Travel::seat_word(seat, class_code(class) as u16 & Travel::CLASS_INDEX).0
                | Travel::more_of(class),
        )
    }

    /// Seat `seat` is done choosing its class: see [`Destination::Ready`].
    pub const fn ready(seat: usize) -> Travel {
        Travel::seat_word(seat, Travel::READY_INDEX)
    }

    /// A class change's word for `seat`, with `index` in the class bits.
    const fn seat_word(seat: usize, index: u16) -> Travel {
        Travel::low(
            Travel::CLASS
                | ((seat as u16) << Travel::SEAT_SHIFT & Travel::SEATS)
                | index
                | ((seat as u16 >> 2) & Travel::LOW) << 8,
        )
    }

    /// A byte as it was written while there were two seats: a class change
    /// carried one seat bit (`0x10`) and four of class. Anything else reads
    /// the same in both.
    pub const fn from_two_seats(b: u8) -> Travel {
        let b = b as u16;
        if b & (Travel::HUNT | Travel::ARENA | Travel::CLASS) == Travel::CLASS {
            let seat = (b >> 4) & 1;
            Travel::low(
                Travel::CLASS | seat << Travel::SEAT_SHIFT | (b & 0x0F & Travel::CLASS_INDEX),
            )
        } else {
            Travel::low(b)
        }
    }

    /// Fast travel to the `k`th cairn of [`crate::valley::cairns`].
    pub const fn cairn(k: u8) -> Travel {
        Travel::low(Travel::CAIRN | (k as u16) << 8)
    }

    /// Feed the morph `item` from the sender's bag.
    pub const fn feed(item: crate::keep::Item) -> Travel {
        Travel::item(item, Travel::FED)
    }

    /// Set `item` down from the sender's bag.
    pub const fn set_down(item: crate::keep::Item) -> Travel {
        Travel::item(item, Travel::SET)
    }

    /// Give the sender `item` (`--dev`).
    pub const fn grant(item: crate::keep::Item) -> Travel {
        Travel::item(item, 0)
    }

    /// An item on the wire: the creature's credit byte, and in the high
    /// byte one for its egg, two and up for a trophy by its kind, under
    /// `mark`. A creature past what the byte holds is no request.
    const fn item(item: crate::keep::Item, mark: u16) -> Travel {
        let (s, what) = match item {
            crate::keep::Item::Egg(s) => (s, 1u16),
            crate::keep::Item::Trophy(k, s) => (s, 2 + k as u16),
            // The wreck is taken with `Take`, and is nothing to feed.
            crate::keep::Item::Gear(_) => return Travel::NONE,
        };
        match Travel::credit(s) {
            Travel::NONE => Travel::NONE,
            Travel(b) => Travel::low(b as u16 | (what | mark) << 8),
        }
    }

    pub const fn destination(self) -> Option<Destination> {
        let w = self.0 as u16;
        let more = self.0 >> Travel::MORE_SHIFT;
        let low = w & Travel::LOW;
        // **Only a class word has bits past sixteen**: anything else with them
        // is no request, as a high byte on one has always been.
        if more != 0 && !Travel::carries_more(w) {
            return None;
        }
        // The salvage words: the mend byte, and in the high one which.
        if low == Travel::MEND_BYTE {
            return match w >> 8 {
                0 => Some(Destination::Mend),
                Travel::TAKE_HIGH => Some(Destination::Take),
                Travel::NOVICE_HIGH => Some(Destination::Novice),
                Travel::BEFRIEND_HIGH => Some(Destination::Befriend),
                Travel::MORPH_HIGH => Some(Destination::Morph),
                Travel::ABILITY_HIGH => Some(Destination::Ability),
                h if h & !Travel::CLASS_INDEX == Travel::BECOME_HIGH => {
                    match class_of_code(Travel::code_of(h & Travel::CLASS_INDEX, self.0)) {
                        Some(class) => Some(Destination::Become(class)),
                        None => None,
                    }
                }
                h if h >= Travel::COURSE_HIGH
                    && ((h - Travel::COURSE_HIGH) as usize) < CourseWord::ALL.len() =>
                {
                    Some(Destination::Course(
                        CourseWord::ALL[(h - Travel::COURSE_HIGH) as usize],
                    ))
                }
                h if h >= Travel::CREW_HIGH
                    && ((h - Travel::CREW_HIGH) as usize) < CrewWord::ALL.len() =>
                {
                    Some(Destination::Crew(
                        CrewWord::ALL[(h - Travel::CREW_HIGH) as usize],
                    ))
                }
                _ => None,
            };
        }
        // An item, fed or granted: a credit's byte with the item in the
        // high byte.
        if w >> 8 != 0 && low >= Travel::CREDIT && low < Travel::MEND_BYTE {
            let s = SpeciesId((low - Travel::CREDIT) as u8);
            let high = w >> 8;
            // Both marks at once is nothing.
            if high & Travel::FED != 0 && high & Travel::SET != 0 {
                return None;
            }
            let item = match (high & !(Travel::FED | Travel::SET)) as usize {
                1 => crate::keep::Item::Egg(s),
                k if k >= 2 && k - 2 < crate::breed::cross::TrophyKind::ALL.len() => {
                    crate::keep::Item::Trophy(crate::breed::cross::TrophyKind::ALL[k - 2], s)
                }
                _ => return None,
            };
            return Some(if high & Travel::FED != 0 {
                Destination::Feed(item)
            } else if high & Travel::SET != 0 {
                Destination::SetDown(item)
            } else {
                Destination::Grant(item)
            });
        }
        // A cairn, by the high byte.
        if low == Travel::CAIRN {
            return Some(Destination::Cairn((w >> 8) as u8));
        }
        // An admission, by its high byte on the ready byte.
        let high = w >> 8;
        if low == Travel::START_BYTE && high != 0 {
            let class = class_of_code(Travel::code_of(high & Travel::CLASS_INDEX, self.0));
            if high & !(Travel::ADMIT | Travel::ADMIT_SEATS | Travel::CLASS_INDEX) != 0
                || high & Travel::ADMIT == 0
            {
                return None;
            }
            return match class {
                Some(class) => Some(Destination::Admit {
                    seat: ((high & Travel::ADMIT_SEATS) >> Travel::SEAT_SHIFT) as usize,
                    class,
                }),
                None => None,
            };
        }
        // An arena, its id's high bits in the high byte.
        if low & Travel::HUNT == 0 && low & Travel::ARENA != 0 {
            let id = (low & Travel::ARENA_LOW) | high << Travel::ARENA_SHIFT;
            if id > u8::MAX as u16 {
                return None;
            }
            return Some(Destination::Arena(crate::arena::ArenaId(id as u8)));
        }
        // A high byte on anything but a class change is no request at all.
        if high != 0 && w & (Travel::HUNT | Travel::ARENA | Travel::CLASS) != Travel::CLASS {
            return None;
        }
        match w & Travel::LOW {
            0 => None,
            1 => Some(Destination::Versus),
            2 => Some(Destination::Restart),
            3 => Some(Destination::Pause),
            4 => Some(Destination::Step),
            5 => Some(Destination::Valley),
            6 => Some(Destination::Left),
            Travel::START_BYTE => Some(Destination::Start),
            b if b >= Travel::CREDIT && b < Travel::MEND_BYTE => {
                Some(Destination::Credit(SpeciesId((b - Travel::CREDIT) as u8)))
            }
            b if b & (Travel::HUNT | Travel::ARENA | Travel::CLASS) == Travel::CLASS => {
                let code = Travel::code_of(b & Travel::CLASS_INDEX, self.0);
                let seat = ((b & Travel::SEATS) >> Travel::SEAT_SHIFT | high << 2) as usize;
                if code == Travel::READY_INDEX as u32 {
                    return Some(Destination::Ready { seat });
                }
                match class_of_code(code) {
                    Some(class) => Some(Destination::Class { seat, class }),
                    None => None,
                }
            }
            b if b & Travel::HUNT != 0 => Some(Destination::Hunt(
                SpeciesId((b & Travel::SPECIES) as u8),
                ((b >> Travel::TEMPER_SHIFT) & Travel::TEMPER) as u8,
            )),
            _ => None,
        }
    }
}

impl Input {
    pub const LEFT: u16 = 1 << 0;
    pub const RIGHT: u16 = 1 << 1;
    /// The class special -- **Q**. Its own button rather than a modifier on a
    /// click, because it is one of the three attacks and reading it should not
    /// require reading a modifier first.
    pub const SPECIAL: u16 = 1 << 2;
    pub const SHIFT: u16 = 1 << 3;
    pub const W: u16 = 1 << 4;
    pub const A: u16 = 1 << 5;
    pub const S: u16 = 1 << 6;
    pub const D: u16 = 1 << 7;
    pub const SPACE: u16 = 1 << 8;
    /// Crouch. Lowers your hurtbox and slows you -- the answer to a high
    /// attack, and the reason not every whiff is free.
    pub const CROUCH: u16 = 1 << 9;
    /// The class mechanic -- **E**. Throw the shield, Rush, raise a structure.
    /// Not an attack, so it is not a click -- except on the three classes whose
    /// mechanic is nothing you can press, where the key carries an ability
    /// instead: see `moves::on_e`.
    pub const MECHANIC: u16 = 1 << 10;
    /// Middle click -- the scroll wheel pressed down.
    ///
    /// A third attack button, and it exists because the Champion needs three.
    /// The class special and the class mechanic were deliberately moved *off*
    /// middle click (see `controls.md`) on the grounds that it is not a button
    /// you can find reliably mid-fight -- but that argument was about a button
    /// nobody presses often. A weapon you swing constantly is the opposite
    /// case: it is found by use rather than by aim, and the option table in
    /// `controls.md` has always counted `M` among the attack buttons. There is
    /// a keyboard stand-in for it either way.
    pub const MIDDLE: u16 = 1 << 11;
    /// The two mouse **side buttons** -- the right thumb's, and the only two
    /// buttons in the scheme that cost no finger anything. Aimed abilities
    /// want the hand that aims, and this is the hand that aims. See
    /// `docs/design/exploration/0001_control_budget.md`.
    pub const SIDE_A: u16 = 1 << 12;
    pub const SIDE_B: u16 = 1 << 13;
    /// `F` and `R`: the left index finger's two keys, one row up from `D`,
    /// which is exactly the price `Q` and `E` pay for being one row up from
    /// `A` and `W`. Unaimed things live here -- state, stance, self-casts --
    /// because this is the hand that does not aim.
    pub const KEY_F: u16 = 1 << 14;
    pub const KEY_R: u16 = 1 << 15;

    /// Every button that means something on the frame it goes down -- the
    /// attacks, the mechanic, the jump and the dodge -- as against the stick
    /// and the crouch, which only mean anything while they are held. What an
    /// impact freeze keeps for the frame after it; see `state::thaw`.
    pub const PRESSES: u16 = Input::LEFT
        | Input::RIGHT
        | Input::MIDDLE
        | Input::SPECIAL
        | Input::MECHANIC
        | Input::SPACE
        | Input::SHIFT
        | Input::SIDE_A
        | Input::SIDE_B
        | Input::KEY_F
        | Input::KEY_R;

    /// The current player loadout. Keep clicks (including chords), movement
    /// and world interactions. Recorded hunters can still speak the complete
    /// wire language, including the higher-level moves used in the opening.
    #[must_use]
    pub fn player_controls(mut self) -> Self {
        self.bits &= !(Self::SPECIAL
            | Self::MECHANIC
            | Self::KEY_F
            | Self::KEY_R
            | Self::SIDE_A
            | Self::SIDE_B);
        if self.travel == Travel::ABILITY {
            self.travel = Travel::NONE;
        }
        self
    }

    /// Buttons only, looking down the positive X axis, level.
    pub const fn new(bits: u16) -> Input {
        Input {
            bits,
            aim: 0,
            pitch: 0,
            travel: Travel::NONE,
            tune: Tune::NONE,
        }
    }

    /// Buttons and a yaw, level. Most tests want exactly this.
    pub const fn aimed(bits: u16, aim: u16) -> Input {
        Input {
            bits,
            aim,
            pitch: 0,
            travel: Travel::NONE,
            tune: Tune::NONE,
        }
    }

    /// Buttons and a full look direction.
    pub const fn looking_at(bits: u16, aim: u16, pitch: i16) -> Input {
        Input {
            bits,
            aim,
            pitch,
            travel: Travel::NONE,
            tune: Tune::NONE,
        }
    }

    /// A quarter turn, as the aim unit. Handy for tests and for turning a
    /// forward vector into a rightward one.
    pub const QUARTER_TURN: u16 = 1 << 14;

    /// Aim as a fraction of a turn, ready for `sin_turns` / `cos_turns`.
    ///
    /// Exact: the `u16` is already the low 16 bits of a 16.16 value.
    pub const fn aim_turns(self) -> Fx {
        Fx::from_raw(self.aim as i32)
    }

    /// Pitch as a fraction of a turn. Negative is below the horizon.
    pub const fn pitch_turns(self) -> Fx {
        Fx::from_raw(self.pitch as i32)
    }

    /// The same look, turned by `by` of a turn.
    ///
    /// **One thing turns a look the player did not turn: the ground.** Stand on
    /// the creature and it walks a curve under you, and the whole frame of
    /// reference goes with it -- see `state::Player::carry_yaw`. Folding that
    /// into the input, once, is what keeps the camera, the ray out of it, the
    /// facing and the movement on the same angle. Adding it at some of those
    /// and not the others is a camera pointed away from the fighter, which is
    /// exactly the bug this exists to make unwriteable.
    ///
    /// Exact, and it wraps for free: `aim` is the fraction of a turn in its own
    /// right, so this is an integer addition, and `sin_turns` reads the
    /// fractional bits and nothing else.
    pub const fn turned(self, by: Fx) -> Input {
        Input {
            bits: self.bits,
            aim: self.aim.wrapping_add(by.raw() as u16),
            ..self
        }
    }

    /// The line the player is looking along, as a unit vector.
    ///
    /// **This is the aiming primitive.** Everything a player places or throws
    /// is placed or thrown along it, so there is one direction in the game
    /// rather than one per ability -- see `crate::aim`.
    pub fn look_dir(self) -> V3 {
        let pitch = self.pitch_turns();
        let flat = cos_turns(pitch);
        V3::new(
            cos_turns(self.aim_turns()).mul(flat),
            sin_turns(pitch),
            sin_turns(self.aim_turns()).mul(flat),
        )
    }

    pub const fn has(self, bit: u16) -> bool {
        self.bits & bit != 0
    }

    pub const fn with(self, bit: u16) -> Input {
        Input {
            bits: self.bits | bit,
            ..self
        }
    }

    pub const fn looking(self, aim: u16, pitch: i16) -> Input {
        Input { aim, pitch, ..self }
    }

    /// The same input, moving a knob of the Oven.
    pub const fn tuning(self, tune: Tune) -> Input {
        Input { tune, ..self }
    }

    /// The same input, asking to go somewhere else.
    pub const fn travelling(self, to: Travel) -> Input {
        Input { travel: to, ..self }
    }

    /// Both buttons at once is its own input, per the control scheme.
    pub const fn both_clicks(self) -> bool {
        self.has(Input::LEFT) && self.has(Input::RIGHT)
    }

    pub const fn any_click(self) -> bool {
        self.bits & (Input::LEFT | Input::RIGHT | Input::MIDDLE | Input::SPECIAL) != 0
    }

    /// Movement axis in {-1, 0, 1} per component, in *stick* space: `x` is
    /// strafe, `z` is forward. Turning this into a world direction needs the
    /// aim angle -- see `state::move_dir`.
    pub const fn move_axis(self) -> (i32, i32) {
        let x = (self.has(Input::D) as i32) - (self.has(Input::A) as i32);
        let z = (self.has(Input::W) as i32) - (self.has(Input::S) as i32);
        (x, z)
    }
}
