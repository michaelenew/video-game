//! **The intro's fight, playing itself** (`docs/world/intro/script.md`, scene
//! 2, beats 1 to 4): eight hunters against the quarry's tail, with the cart.
//!
//! Nothing here touches the fight. [`Crew`] is **not** part of the [`World`]:
//! each frame it reads the world as a player reads the screen and hands back
//! the eight [`Input`]s a player could have pressed. Every blow is the game's
//! own, the plate comes off because it was broken, and the cart moves because
//! two irons are in the tail and it runs.
//!
//! Each hunter has a list of [`Cue`]s. A cue does one thing until something
//! has **really happened** in the world. What touches the tail waits on what
//! the tail is doing -- down, held, a plate cracked, open or off, running --
//! and never on a count of frames; a time is only ever the latest limit, after
//! which the hunter tries again at the next chance. So a change of the tail's
//! timing shifts the scene rather than stopping it. Over the cues is one
//! reflex: get out from under the tail.
//!
//! The places and times here are level data, as an arena's table of boxes is.
//! What the fight *starts* with is [`World::intro_scene`], and only that.

pub mod column;

use crate::aim;
use crate::breed::quarry::{self, Doing, Plate, Tail};
use crate::cart::{FarEnd, IronState};
use crate::cart_shape as shape;
use crate::class::Class;
use crate::effects::EffectKind;
use crate::fixed::Fx;
use crate::input::{CrewWord, Input, Travel};
use crate::math::{V3, atan2_turns, wide_flat_len};
use crate::moves;
use crate::state::{Action, MAX_PLAYERS, World};
use crate::tuning as t;

/// **The seats** (`docs/world/intro/staging.md` section 4).
pub const CLASSES: [Class; MAX_PLAYERS] = [
    Class::Recruit,
    Class::Elementalist,
    // Dace.
    Class::Champion,
    Class::ShadowReaver,
    Class::BloodMage,
    // Maren.
    Class::DualMage,
    // The axe hands.
    Class::Champion,
    Class::BloodMage,
];

pub const NAMES: [&str; MAX_PLAYERS] = [
    "Recruit",
    "Elementalist",
    "Dace",
    "Reaver",
    "Blood mage",
    "Maren",
    "Axe hand A",
    "Axe hand B",
];

pub const RECRUIT: usize = 0;
pub const ELEMENTALIST: usize = 1;
pub const DACE: usize = 2;
pub const REAVER: usize = 3;
pub const BLOOD: usize = 4;
pub const MAREN: usize = 5;
pub const GUNNERS: [usize; 2] = [6, 7];

/// Frames for the axe hands to react to the blow and swing.
pub const CUT_AFTER: u32 = 144;

/// **The luck the scene is shown with** (`--scene`): the tail's own dice, one
/// draw of them that slams first and lies where the crew can work it.
pub const SHOWN: u32 = 2;

/// **The plate the drill opens**, of the tail's fourteen (root first): on the
/// part that lies along the ground.
pub const PLATE: usize = 10;
/// **The plate the Vise's fingers close on**, which they crack and the lance
/// takes off: the second socket.
pub const GRIPPED: usize = 12;
/// The two sockets the drill makes: each engine's iron goes into whichever of
/// them it has a clear shot at.
pub const SOCKETS: [usize; 2] = [PLATE, GRIPPED];

const fn dm(v: i32) -> Fx {
    Fx::ratio(v, 10)
}

/// Where the cart sets out from, and how far ahead of it the tail lies under
/// the ground: the head of the lane's near straight (`quarry::lane`), so that
/// a tail that runs from the cart runs along it.
/// Twelve metres to one side of it, so that the engines see along its flank
/// and not down its length.
const CART_AT: (Fx, Fx) = (dm(-800), dm(-940));
const TAIL_AT: (Fx, Fx) = (dm(-410), dm(-640));
/// Where each seat marches, in the cart's frame: the two who haul just ahead
/// of its nose, the rest ahead of them.
const COLUMN: [(Fx, Fx); MAX_PLAYERS] = [
    (dm(240), dm(130)),
    (dm(190), dm(-40)),
    (dm(230), dm(30)),
    (dm(220), dm(-20)),
    (dm(170), dm(-35)),
    (dm(210), dm(5)),
    // The two who haul walk further out than their lines are long.
    (dm(150), dm(14)),
    (dm(150), dm(-14)),
];

impl World {
    /// **The intro's fight, about to begin**: the cart shut and hauled, the
    /// column ahead of it, the tail under the ground further on.
    ///
    /// **Everything set here that the game would not set by itself**: where
    /// each thing stands, the two hauling lines already taken up, and the
    /// bare-handed Recruit. The tail has its whole health for eight and
    /// every plate whole.
    pub fn intro_scene(seed: u32) -> World {
        Self::column(seed, false)
    }

    /// The same hunters in the upper bowl, where the trail meets the run.
    pub fn bowl_intro(seed: u32) -> World {
        Self::column(seed, true)
    }

    /// The cut to the pit is earned only by the Recruit actually falling
    /// with the cart below the upper land's dividing height.
    pub fn into_the_pit(&self) -> bool {
        let lip = Fx::ratio(crate::underfall::bowl::ABOVE, 100);
        self.arena == crate::underfall::START
            && self.heave.breach().is_some()
            && self.cart.there
            && self.cart.pos.y < lip
            && self.players[RECRUIT].class == Class::Recruit
            && self.players[RECRUIT].health > 0
            && self.players[RECRUIT].pos.y < lip
    }

    fn column(seed: u32, bowl: bool) -> World {
        let mut w = World::quarry_hunt(CLASSES, 30, seed);
        if bowl {
            w.arena = crate::underfall::START;
            crate::heave::Heave::begin(crate::heave::BODY_LINE, 0);
        }
        let ground = w.terrain();
        let on =
            |x: Fx, z: Fx| V3::new(x, ground.floor_below(V3::new(x, Fx::from_int(1000), z)), z);
        let l = &mut w.bred.live[0];
        let (root, at, yaw) = if bowl {
            let (x, z) = crate::underfall::bowl::TAIL;
            let root = on(Fx::ratio(x, 100), Fx::ratio(z, 100));
            let at = on(root.x.add(dm(390)), root.z.add(dm(300)));
            (root, at, Fx::ratio(1, 2))
        } else {
            (on(TAIL_AT.0, TAIL_AT.1), on(CART_AT.0, CART_AT.1), Fx::ZERO)
        };
        (l.x, l.y, l.z) = (root.x.raw(), root.y.raw(), root.z.raw());
        if bowl {
            *l = quarry::born_on(
                crate::heave::BOWL_LINE,
                Fx::ZERO,
                seed,
                MAX_PLAYERS,
                V3::ZERO,
                |_| root.y,
            );
            quarry::convoy_lure(l, true);
        }
        w.put_cart(at, yaw);
        let cart = w.cart;
        let ahead = V3::from_turns(yaw);
        for (i, p) in w.players.iter_mut().enumerate() {
            let at = cart.at(V3::new(COLUMN[i].0, Fx::ZERO, COLUMN[i].1));
            p.pos = on(at.x, at.z);
            p.vel = V3::ZERO;
            p.facing = ahead;
            if let crate::class::Mechanic::Shadow(_) = p.mechanic {
                p.mechanic = crate::class::Mechanic::Shadow(crate::class::Shadow::attending(
                    p.pos, p.facing,
                ));
            }
        }
        for seat in GUNNERS {
            w.cart.hauling |= 1 << seat;
        }
        w
    }
}

/// **Where a cue sends somebody.**
#[derive(Clone, Copy, Debug)]
pub enum Place {
    /// A point of the cart's frame (`x` forward, `z` to its side): on the
    /// deck if it is inside the deck, else on the ground beside it.
    Cart(Fx, Fx),
    /// So far from the tail's root toward the cart, and so far to one side.
    Root(Fx, Fx),
    /// Beside a piece of the tail: so far out to one side (the sign is which),
    /// and so far along it toward its end.
    Piece(usize, Fx, Fx),
}

/// **What somebody looks at.**
#[derive(Clone, Copy, Debug)]
pub enum At {
    /// Plate `n`, or the socket under it once it is off.
    Plate(usize),
    /// The ground where piece `n` will lie, read off the wind-up of the blow
    /// that is coming down.
    Under(usize),
    /// The ground just short of piece `n`, the looker's side of it: where a
    /// skillshot is pointed to go through it. **Aimed at the plate itself a
    /// shot goes high**, over the tail: the crosshair passes through it to the
    /// ground behind, and a ground hit is raised to the middle of whatever
    /// stands there, which for this body is metres up.
    Short(usize),
    /// The tail's root.
    Root,
}

#[derive(Clone, Copy, Debug)]
pub enum Act {
    /// Keep your station by the cart as it is hauled.
    March,
    /// Walk or run there, jumping on to the cart if that is where it is.
    Go(Place),
    /// Stand, looking.
    Watch(At),
    /// **Your big move**: once `after` has happened and the moment is ripe,
    /// go to `from` (to within `near`) and press your class's ability, looking
    /// `at`. Until then, stand by.
    Strike {
        after: Until,
        from: Place,
        near: Fx,
        at: At,
    },
    /// Put down the hauling line.
    PutDown,
    /// Open the cart, from the mast.
    Open,
    /// Fire engine `k`'s iron at its socket.
    Fire(usize),
    /// Rope yourself to the mast.
    Lash,
}

/// **What a cue waits for**: something that has happened.
#[derive(Clone, Copy, Debug)]
pub enum Until {
    /// The thing this cue does is done: arrived, pressed and recovered, said.
    Done,
    /// The tail is breaking out.
    Burst,
    /// The tail is lying where it can be got at.
    Down,
    /// A blow of it is on its way down, or lying: it can be seen where.
    Blow,
    Held,
    Cracked(usize),
    /// Cracked and prised some way open, or off.
    Open(usize),
    /// The Reaver has wrenched the drill plate wider or torn it free.
    Pried,
    Off(usize),
    /// The plate is off and the thorns have been into where it was (or have
    /// had their chance, long since).
    Thorned,
    CartOpen,
    /// Engine `k`'s iron is fast in something.
    Fast(usize),
    /// Either iron is.
    AnyFast,
    /// Both irons are.
    BothFast,
}

/// One thing a hunter does: what, until when, and the most frames it may take.
#[derive(Clone, Copy, Debug)]
pub struct Cue {
    pub act: Act,
    pub until: Until,
    pub most: u16,
}

const fn cue(act: Act, until: Until, most: u16) -> Cue {
    Cue { act, until, most }
}

const fn go(place: Place) -> Cue {
    cue(Act::Go(place), Until::Done, 420)
}

const fn wait(at: At, until: Until, most: u16) -> Cue {
    cue(Act::Watch(at), until, most)
}

const fn cart(x: i32, z: i32) -> Place {
    Place::Cart(dm(x), dm(z))
}

const fn root(along: i32, side: i32) -> Place {
    Place::Root(dm(along), dm(side))
}

const fn piece(n: usize, out: i32, along: i32) -> Place {
    Place::Piece(n, dm(out), dm(along))
}

/// Off to the mast, and tied on: how everybody ends.
const ABOARD: Cue = cue(Act::Lash, Until::Done, 900);
/// The last cue: stay.
const STAY: Cue = wait(At::Root, Until::Done, u16::MAX);
const MARCH: Cue = cue(Act::March, Until::Burst, 900);

/// The recruit: on the cart and hold on to something.
static RECRUITS: [Cue; 5] = [
    MARCH,
    // Keep the path to the engines open. Still within reach of the mast.
    go(cart(-46, 8)),
    wait(At::Root, Until::AnyFast, 3600),
    ABOARD,
    STAY,
];

/// Scatter to a place, and leave it the moment a blow shows where the tail
/// will lie.
const fn scatter(place: Place) -> Cue {
    cue(Act::Go(place), Until::Blow, 900)
}

/// A big move from a station, for [`Act::Strike`].
const fn strike(after: Until, from: Place, near: i32, at: At, until: Until) -> Cue {
    cue(
        Act::Strike {
            after,
            from,
            near: dm(near),
            at,
        },
        until,
        u16::MAX,
    )
}

/// The Elementalist pins it.
static ELEMENTALISTS: [Cue; 4] = [
    MARCH,
    scatter(root(300, 110)),
    strike(
        Until::Burst,
        piece(GRIPPED, 100, 0),
        80,
        At::Under(GRIPPED),
        Until::Held,
    ),
    ABOARD,
];

/// Dace: the bear, and a plate cracks.
static DACES: [Cue; 4] = [
    MARCH,
    scatter(root(280, -90)),
    strike(
        Until::Held,
        piece(PLATE, -68, 0),
        8,
        At::Plate(PLATE),
        Until::Cracked(PLATE),
    ),
    ABOARD,
];

/// The Reaver: across by her shadow on to the crack, and the Lever in it.
static REAVERS: [Cue; 4] = [
    MARCH,
    scatter(root(220, 80)),
    strike(
        Until::Cracked(PLATE),
        piece(PLATE, 75, 0),
        25,
        At::Plate(PLATE),
        Until::Open(PLATE),
    ),
    ABOARD,
];

/// The Blood mage's thorns prise it.
static BLOODS: [Cue; 4] = [
    MARCH,
    scatter(root(320, -130)),
    strike(
        // The blade going in already widens a crack. Wait for the heave.
        Until::Pried,
        piece(PLATE, -80, -20),
        30,
        At::Short(PLATE),
        Until::Thorned,
    ),
    ABOARD,
];

/// Maren's lance takes a plate off.
static MARENS: [Cue; 4] = [
    MARCH,
    scatter(root(340, 90)),
    strike(
        Until::Thorned,
        piece(GRIPPED, -40, 0),
        12,
        At::Short(GRIPPED),
        Until::Off(GRIPPED),
    ),
    ABOARD,
];

/// An axe hand puts the line down, climbs on, opens the cart and works an
/// engine.
static GUNNER_ONE: [Cue; 9] = [
    MARCH,
    cue(Act::PutDown, Until::Done, 60),
    go(cart(-15, -18)),
    cue(Act::Open, Until::Done, 240),
    go(cart(30, -13)),
    wait(At::Root, Until::Off(SOCKETS[0]), u16::MAX),
    wait(At::Plate(SOCKETS[0]), Until::Off(SOCKETS[1]), u16::MAX),
    cue(Act::Fire(0), Until::Fast(0), u16::MAX),
    ABOARD,
];

static GUNNER_TWO: [Cue; 7] = [
    MARCH,
    cue(Act::PutDown, Until::Done, 60),
    go(cart(30, 13)),
    wait(At::Root, Until::Off(SOCKETS[0]), u16::MAX),
    wait(At::Plate(SOCKETS[1]), Until::Off(SOCKETS[1]), u16::MAX),
    cue(Act::Fire(1), Until::Fast(1), u16::MAX),
    ABOARD,
];

fn script(seat: usize) -> &'static [Cue] {
    match seat {
        RECRUIT => &RECRUITS,
        ELEMENTALIST => &ELEMENTALISTS,
        DACE => &DACES,
        REAVER => &REAVERS,
        BLOOD => &BLOODS,
        MAREN => &MARENS,
        6 => &GUNNER_ONE,
        _ => &GUNNER_TWO,
    }
}

/// One hunter's place in their script.
#[derive(Clone, Copy, Debug, Default)]
struct Hand {
    cue: u8,
    /// Frames on this cue.
    on: u16,
    /// Frames the jump is still held for.
    jump: u8,
    /// Frames until the key may go down again: a jump is a press.
    rest: u8,
    /// Frames since a button was last let go, so that a press is a press.
    pressed: u8,
    /// This cue's move has begun.
    begun: bool,
    /// Frames of walking without getting anywhere.
    stuck: u8,
    last: V3,
}

/// The latest after the tail has come down that the Vise is still worth
/// pressing: it takes over a second to close.
const JUST_DOWN: u16 = 20;
/// The latest after the plate is off that the lance waits for the thorns.
const THORNS_BY: u16 = 240;
/// Frames a jump is held: to clear the deck, and the tail.
const JUMP_HELD: u8 = 16;
/// Frames the key is up between two presses.
const KEY_UP: u8 = 10;
/// And for a hop over whatever is in the way.
const HOP_HELD: u8 = 5;
/// Frames the gunners hold out for a socket each, and then for one another.
const SHARES_AFTER: u16 = 45;
/// How near is there.
const THERE: Fx = dm(7);
/// And for a cue that only goes there: something may be in the last step.
const NEARLY: Fx = dm(12);
/// How near the deck somebody jumps for it.
const LEAPS_AT: Fx = dm(16);
/// How far clear of the tail's line somebody gets, beyond its thickness.
const CLEAR: Fx = dm(22);

/// **The eight players.**
#[derive(Clone, Copy, Debug, Default)]
pub struct Crew {
    hands: [Hand; MAX_PLAYERS],
    /// The drill's plate has been seen to stand open: it closes again in a
    /// moment, and is remembered.
    opened: bool,
    pried: bool,
    previous_gap: Fx,
    /// Frames the sockets have lain waiting for the irons.
    waited: u16,
    /// Frames the second engine holds its iron after the first is away, so
    /// that the two strike together: the first to bite sets the tail running.
    hold_fire: u16,
    /// The Blood mage's thorns have been seen to burst.
    thorned: bool,
    /// Frames since the drill's plate came off.
    off_for: u16,
    /// Frames since the tail last came down, nought while it is up.
    down_for: u16,
    /// The tail has got back up or rolled after its first slam.
    exchanged: bool,
    rolled: bool,
    drew_roll: bool,
    meeting: bool,
    rushed: bool,
    cut_ordered: bool,
    last_bear: bool,
}

impl Crew {
    pub fn new() -> Crew {
        Crew::default()
    }

    /// Which cue a seat is on, for a test and a timeline.
    pub fn cue_of(&self, seat: usize) -> usize {
        self.hands[seat].cue as usize
    }

    /// **This frame's eight inputs**, from what is on the screen.
    pub fn inputs(&mut self, w: &World) -> [Input; MAX_PLAYERS] {
        let quarry = &w.bred.live[0];
        let tail = Tail::of(quarry);
        if tail.doing() == Doing::Lure {
            // The gunners set down and deploy while the outrider inspects
            // the small moving quarry. Everybody watches the visible tip.
            let tip = quarry::pieces(quarry)[quarry::PLATES - 1].at;
            return std::array::from_fn(|seat| {
                if GUNNERS.contains(&seat) {
                    return self.play(w, seat);
                }
                let watch = look(w, seat, tip);
                if seat == REAVER && tail.frame() >= 25 {
                    watch.with(Input::W)
                } else {
                    watch
                }
            });
        }
        // At the eruption both gunners scramble back into formation
        // and make a fresh approach to their stations.
        let sprung = tail.lures() && tail.doing() == Doing::Burst;
        if sprung && tail.frame() == 0 {
            for seat in GUNNERS {
                self.hands[seat] = Hand::default();
            }
        }
        let gap = tail.open(PLATE);
        self.opened |= gap > Fx::ZERO;
        if gap > self.previous_gap || (tail.plate(PLATE) == Plate::Off && self.off_for == 0) {
            self.pried |= w.effects.iter().flatten().any(|e| {
                e.owner as usize == REAVER
                    && e.kind == EffectKind::Lever
                    && e.age == crate::effects::LeverPhase::wrenches()
                    && aim::LeverHold::from_code(e.banked) == aim::LeverHold::Plate(PLATE)
                    && quarry::piece_at(quarry, e.home.add(e.dir)) == PLATE
            });
        }
        self.previous_gap = gap;
        self.rolled |= matches!(tail.doing(), Doing::RollBack | Doing::RollOn);
        self.exchanged |= self.down_for > 0 && !tail.down();
        self.down_for = if tail.down() {
            self.down_for.saturating_add(1)
        } else {
            0
        };
        self.thorned |= w
            .effects
            .iter()
            .flatten()
            .any(|e| e.kind == EffectKind::Thorns && e.thorns_grown(e.age) > 0);
        if tail.plate(PLATE) == Plate::Off {
            self.off_for = self.off_for.saturating_add(1);
        }
        let mut inputs = std::array::from_fn(|seat| self.play(w, seat));
        if sprung && tail.after() == REAVER && tail.frame() < 35 {
            // Flinch, then dodge back out of the splitting soil.
            let back = match tail.frame() {
                0..=9 => 0,
                10 => Input::S | Input::SHIFT,
                _ => Input::S,
            };
            inputs[REAVER] = look(w, REAVER, quarry.pos()).with(back);
        }
        // When the quarry singles out the Reaver after the first roll,
        // keep the stone down until she can lead the next counter away.
        // The next attack on a different hunter can be pinned at once.
        if w.arena == crate::underfall::START && self.rolled && tail.after() == REAVER {
            if tail.doing() == Doing::Slam && tail.down() && !self.drew_roll {
                inputs[ELEMENTALIST] = Input::default();
            }
            if tail.doing().rolls().is_some() {
                self.drew_roll = true;
                // Run across its radius, retaining the ordinary jump reflex.
                let away = flat(w.players[REAVER].pos.sub(quarry.pos()));
                let across = V3::new(away.z.neg(), Fx::ZERO, away.x);
                let jump = inputs[REAVER].bits & Input::SPACE;
                inputs[REAVER] = Input::looking_at(Input::W | jump, yaw_to(across), 0);
            }
        }
        // After the roll, Dace takes the crossing sweep on a held Sword
        // instead of jumping with the others. Aim inside the socket so
        // Maren can still reach it. Read the wind-up, not the film clock.
        if self.rolled && tail.doing() == Doing::Sweep {
            let cock = t::quarry_cocks();
            let now = tail.frame();
            let p = &w.players[DACE];
            let meet = cock + 22;
            if now == cock + 2 && p.grounded && p.action.actionable() {
                self.meeting = quarry::pieces(&quarry::foreseen(quarry, meet - now))
                    .iter()
                    .skip(quarry::PLATES / 3)
                    .any(|q| {
                        wide_flat_len(flat(q.at.sub(p.pos)))
                            < q.girth.max(q.long).add(t::body_radius())
                    });
            }
            if self.meeting && now <= meet + 3 {
                let future = quarry::foreseen(quarry, (meet - now).max(0));
                let inside = quarry::pieces(&future)[PLATE - 1].at;
                inputs[DACE] = look(w, DACE, inside).with(Input::LEFT);
            }
            if tail.repelled_at().is_some()
                && self.meeting
                && !self.rushed
                && matches!(p.action, Action::Recovery { .. })
            {
                // Cancel recovery only after actual contact. Rush back out
                // to draw the slam lengthwise along the cart's line.
                let flank = where_is(w, root(280, 90));
                inputs[DACE] = Input::looking_at(Input::MECHANIC, yaw_to(flank.sub(p.pos)), 0);
                self.rushed = true;
            }
        } else {
            self.meeting = false;
            self.rushed = false;
        }
        // In the bowl Maren carries the low sweep out of reach, leaving
        // the Reaver in the gap. The tail's own dice decide whom it follows.
        if w.arena == crate::underfall::START
            && self.rolled
            && tail.doing() == Doing::Sweep
            && tail.after() == MAREN
        {
            let away = flat(w.players[MAREN].pos.sub(quarry.pos()));
            if wide_flat_len(away) < t::quarry_reach().add(dm(87)) {
                let jump = inputs[MAREN].bits & Input::SPACE;
                inputs[MAREN] = Input::looking_at(Input::W | jump, yaw_to(away), 0);
            }
        }
        // A gunner who dodges across the deck while the weapon still
        // follows him leads the tip straight into the prow. Draw it off
        // the gunwale first, then let the ordinary dodge carry him clear.
        if w.arena == crate::underfall::START
            && tail.after() == GUNNERS[1]
            && tail.doing() == Doing::Slam
            && tail.frame() < t::quarry_rear() - t::quarry_commits()
        {
            let (prow, side) = w.cart.axes();
            let out = prow
                .scale(Fx::from_int(25))
                .add(side.scale(Fx::from_int(10)));
            inputs[GUNNERS[1]] = Input::looking_at(Input::W, yaw_to(out), 0);
        }
        self.volley(w, &mut inputs);
        // The two axe hands try their own drums from where they're lashed.
        // Reach and the iron's actual state decide whether either parts.
        // Give them time to swing. Each axe hand tries once.
        if !self.cut_ordered
            && w.heave
                .breach()
                .is_some_and(|hit| w.frame.wrapping_sub(hit) >= CUT_AFTER)
        {
            self.cut_ordered = true;
            for (k, seat) in GUNNERS.into_iter().enumerate() {
                let iron = w.cart.irons[k];
                if matches!(iron.state, IronState::Fast | IronState::Taut) {
                    let cut = [CrewWord::CutOne, CrewWord::CutTwo][k];
                    inputs[seat].travel = Travel::crew(cut);
                }
            }
        }
        // Dace tries to cover the prow as the cart drops below the
        // broken ground. His actual cast must start and find a floor.
        if w.heave.breach().is_some()
            && w.cart.lashed & (1 << DACE) != 0
            && w.cart.pos.y < Fx::ratio(crate::underfall::bowl::DATUM, 100).sub(Fx::from_int(8))
        {
            inputs[DACE] = Input::looking_at(0, w.cart.heading.raw() as u16, 0);
            // Set his aim before the cast, close enough to impact
            // for the Bear to remain over the cart through the cut.
            if !self.last_bear
                && w.cart.pos.y
                    < Fx::ratio(crate::underfall::bowl::DATUM, 100).sub(Fx::from_int(11))
            {
                inputs[DACE].travel = Travel::ABILITY;
                self.last_bear = true;
            }
        }
        inputs
    }

    /// **\"Irons!\"** The two at the engines let go together, into a tail
    /// that lies still enough to be struck, each at a socket he has a clear
    /// shot at. From the cart's deck one socket often hides the other behind
    /// the tail's end, so after holding out a moment both take what they can
    /// see; and after a longer one whoever can shoots alone.
    fn volley(&mut self, w: &World, inputs: &mut [Input; MAX_PLAYERS]) {
        let tail = Tail::of(&w.bred.live[0]);
        let manned = |k: usize| {
            let seat = GUNNERS[k];
            let n = (self.hands[seat].cue as usize).min(script(seat).len() - 1);
            matches!(script(seat)[n].act, Act::Fire(e) if e == k)
                && w.cart.irons[k].state == IronState::Loose
                && w.cart.openness() >= Fx::ONE
                && at_engine(w, seat, k)
        };
        let still = tail.down() || (tail.doing() == Doing::Run && (fast(w, 0) || fast(w, 1)));
        if !(still && (manned(0) || manned(1))) {
            return;
        }
        self.waited = self.waited.saturating_add(1);
        let shares = self.waited > SHARES_AFTER;
        // The other iron's socket, if it is in one or on its way.
        let mut taken: Option<usize> = (0..2)
            .filter(|&k| fast(w, k))
            .map(|k| w.cart.irons[k].part as usize)
            .next();
        let mut shots: [Option<Input>; 2] = [None; 2];
        let mut flies = [0; 2];
        for k in [1, 0] {
            if !manned(k) {
                continue;
            }
            let seat = GUNNERS[k];
            for n in [SOCKETS[k], SOCKETS[1 - k]] {
                if !shares && Some(n) == taken {
                    continue;
                }
                let at = look(w, seat, target(w, seat, At::Plate(n)));
                if let Some((m, frames)) = w.iron_would_bite(k, seat, at)
                    && (shares || Some(m) != taken)
                {
                    (shots[k], flies[k]) = (Some(at), frames);
                    taken = Some(m);
                    break;
                }
            }
        }
        let both = (0..2).all(|k| {
            shots[k].is_some() || fast(w, k) || w.cart.irons[k].state == IronState::Flying
        });
        // Firing alone can turn the tail out of the second gunner’s line.
        // Give a paired shot as long as replacing a lost iron would take.
        if !both && i32::from(self.waited) <= t::cart_load_frames() {
            return;
        }
        // The longer flight goes first.
        if self.hold_fire > 0 {
            self.hold_fire -= 1;
            if self.hold_fire > 0 {
                return;
            }
        } else if let [Some(_), Some(_)] = shots
            && flies[0] != flies[1]
        {
            shots[usize::from(flies[1] < flies[0])] = None;
            self.hold_fire = flies[0].abs_diff(flies[1]);
        }
        for k in 0..2 {
            let seat = GUNNERS[k];
            if let Some(at) = shots[k]
                && self.hands[seat].pressed > 20
            {
                self.hands[seat].pressed = 0;
                let word = [CrewWord::FireOne, CrewWord::FireTwo][k];
                inputs[seat] = at.travelling(Travel::crew(word));
            }
        }
    }

    fn play(&mut self, w: &World, seat: usize) -> Input {
        let p = &w.players[seat];
        let cues = script(seat);
        let seen = Seen {
            opened: self.opened,
            pried: self.pried,
            thorned: self.off_for > 0 && (self.thorned || self.off_for > THORNS_BY),
            exchanged: self.exchanged,
            rolled: self.rolled,
            just_down: (1..=JUST_DOWN).contains(&self.down_for),
        };
        let hand = &mut self.hands[seat];
        let n = (hand.cue as usize).min(cues.len() - 1);
        let now = cues[n];
        hand.on = hand.on.saturating_add(1);
        hand.jump = hand.jump.saturating_sub(1);
        hand.rest = hand.rest.saturating_sub(1);
        hand.pressed = hand.pressed.saturating_add(1);
        if p.health <= 0 {
            return Input::default();
        }
        let (input, done) = hand.act(w, seat, now.act, seen);
        let met = match now.until {
            Until::Done => done,
            other => holds(w, other, seen),
        };
        if (met || hand.on >= now.most) && n + 1 < cues.len() {
            hand.cue += 1;
            hand.on = 0;
            hand.begun = false;
            hand.stuck = 0;
        }
        // Nobody stands under the tail for a cue.
        let input = hand.dodge(w, seat, input);
        if hand.jump > 0 {
            input.with(Input::SPACE)
        } else {
            input
        }
    }
}

/// What the crew remember of the last few moments.
#[derive(Clone, Copy)]
struct Seen {
    opened: bool,
    pried: bool,
    thorned: bool,
    /// The tail has this moment come down.
    just_down: bool,
    exchanged: bool,
    rolled: bool,
}

/// Has it happened?
fn holds(w: &World, until: Until, seen: Seen) -> bool {
    let l = &w.bred.live[0];
    let tail = Tail::of(l);
    let open = |n: usize| {
        tail.plate(n) == Plate::Off || tail.open(n) > Fx::ZERO || (n == PLATE && seen.opened)
    };
    match until {
        Until::Done => false,
        Until::Burst => tail.doing() != Doing::Under,
        Until::Down => tail.down(),
        Until::Blow => tail.down() || tail.doing() == Doing::Slam,
        Until::Held => tail.doing() == Doing::Held,
        Until::Cracked(n) => tail.plate(n) != Plate::Whole,
        Until::Open(n) => open(n),
        Until::Pried => seen.pried,
        Until::Off(n) => tail.plate(n) == Plate::Off,
        Until::Thorned => seen.thorned,
        Until::CartOpen => w.cart.openness() >= Fx::ONE,
        Until::Fast(k) => fast(w, k),
        Until::AnyFast => fast(w, 0) || fast(w, 1),
        Until::BothFast => fast(w, 0) && fast(w, 1),
    }
}

fn fast(w: &World, k: usize) -> bool {
    let i = &w.cart.irons[k];
    i.far == FarEnd::Bred && matches!(i.state, IronState::Fast | IronState::Taut)
}

/// Is `seat` near enough engine `k` to work it?
fn at_engine(w: &World, seat: usize, k: usize) -> bool {
    let at = w.cart.at(shape::ENGINES[k]);
    let p = w.players[seat].pos;
    wide_flat_len(flat(p.sub(at))) <= t::cart_engine_reach().sub(dm(3))
        && p.y.sub(at.y).abs() <= t::cart_engine_reach()
}

fn flat(v: V3) -> V3 {
    V3::new(v.x, Fx::ZERO, v.z)
}

fn yaw_to(d: V3) -> u16 {
    (atan2_turns(d.z, d.x).raw() as u32 & 0xFFFF) as u16
}

/// The look that puts `seat`'s crosshair on `at`.
fn look(w: &World, seat: usize, at: V3) -> Input {
    let p = &w.players[seat];
    let yaw = yaw_to(at.sub(p.pos));
    let pitch = aim::look_onto_closely(p.pos, yaw, p.aloft, p.clear, at);
    Input::looking_at(0, yaw, pitch)
}

fn target(w: &World, seat: usize, at: At) -> V3 {
    let l = &w.bred.live[0];
    let pieces = quarry::pieces(l);
    match at {
        At::Plate(n) => quarry::socket(l, n).unwrap_or(pieces[n].at),
        At::Under(n) => {
            let p = lying(l)[n].at;
            V3::new(p.x, l.pos().y, p.z)
        }
        At::Short(n) => {
            let piece = &pieces[n];
            let from = flat(piece.at.sub(w.players[seat].pos));
            let back = piece.girth.sub(dm(2));
            let mut p = piece.at.sub(from.normalized().scale(back));
            p.y = l.pos().y;
            p
        }
        At::Root => {
            let mut p = l.pos();
            p.y = p.y.add(Fx::from_int(2));
            p
        }
    }
}

/// Its pieces as they will lie once the blow it is winding up has landed, or
/// as they are.
fn lying(l: &crate::breed::world::Live) -> [quarry::Piece; quarry::PLATES] {
    let tail = Tail::of(l);
    let left = quarry::lands_at() + 4 - tail.frame();
    if tail.doing() == Doing::Slam && left > 0 {
        quarry::pieces(&quarry::foreseen(l, left))
    } else {
        quarry::pieces(l)
    }
}

/// **Is this the moment for `seat`'s big move?** The Vise as the tail comes
/// down, so that the stone closes while it still lies; the bear once it is
/// held; the rest while it is where it can be got at.
fn ripe(w: &World, seat: usize, seen: Seen) -> bool {
    let tail = Tail::of(&w.bred.live[0]);
    match seat {
        ELEMENTALIST => tail.may_be_held() && seen.just_down,
        DACE => tail.doing() == Doing::Held,
        _ => tail.down(),
    }
}

/// Where a place is this frame.
fn where_is(w: &World, place: Place) -> V3 {
    let l = &w.bred.live[0];
    let root = l.pos();
    match place {
        Place::Cart(x, z) => {
            let inside = x.abs() <= shape::DECK_HALF && z.abs() <= shape::DECK_HALF_WIDE;
            let y = if inside { shape::DECK } else { Fx::ZERO };
            w.cart.at(V3::new(x, y, z))
        }
        Place::Root(along, side) => {
            let d = flat(w.cart.pos.sub(root)).normalized();
            let across = V3::new(d.z.neg(), Fx::ZERO, d.x);
            root.add(d.scale(along)).add(across.scale(side))
        }
        Place::Piece(n, out, along) => {
            let p = lying(l)[n];
            let way = flat(p.along).normalized();
            // The sign picks a side of the tail, the same one whichever way it
            // lies: positive is the left of it looking out from its root.
            let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
            let mut at = p.at.add(across.scale(out)).add(way.scale(along));
            at.y = root.y;
            at
        }
    }
}

impl Hand {
    /// Do the cue's thing for a frame: what to press, and whether it is done.
    fn act(&mut self, w: &World, seat: usize, act: Act, seen: Seen) -> (Input, bool) {
        let p = &w.players[seat];
        let free = matches!(p.action, Action::Free);
        match act {
            Act::March => {
                let place = Place::Cart(COLUMN[seat].0, COLUMN[seat].1);
                (self.walk(w, seat, place).0, false)
            }
            Act::Go(place) => {
                let near = wide_flat_len(flat(where_is(w, place).sub(p.pos))) <= NEARLY;
                let (input, there) = self.walk(w, seat, place);
                (input, there || (near && self.stuck > 6 && p.grounded))
            }
            Act::Watch(at) => (look(w, seat, target(w, seat, at)), false),
            Act::Strike {
                after,
                from,
                near,
                at,
            } => {
                let looking = look(w, seat, target(w, seat, at));
                if p.action.attack_kind().is_some() {
                    self.begun = true;
                    return (looking, false);
                }
                let tail = Tail::of(&w.bred.live[0]);
                // Let the first slam play out. Cut at a lower plate while
                // the tail lies exposed. Close to sword range first, stop
                // on the crack or leave 40 ticks to recover before a roll.
                // A short slam recovery can beat the roll entirely.
                if !seen.exchanged && tail.down() {
                    const FLANK: usize = PLATE - 2;
                    if matches!(seat, DACE | REAVER)
                        && tail.plate(FLANK) == Plate::Whole
                        && tail.frame() - quarry::lands_at() <= t::quarry_roll_after() - 40
                    {
                        let at = target(w, seat, At::Plate(FLANK));
                        let gap = wide_flat_len(flat(at.sub(p.pos)));
                        let key = if gap <= dm(40) { Input::LEFT } else { Input::W };
                        return (look(w, seat, at).with(key), false);
                    }
                    if seat == ELEMENTALIST {
                        return (looking, false);
                    }
                }
                // Draw the next blow back towards the cart. After a roll
                // Dace crosses the sweep to bait it on the other flank,
                // leaving the engines a better angle at the sockets.
                if seen.exchanged
                    && !tail.down()
                    && tail.doing() != Doing::Slam
                    && let Some(Cue {
                        act: Act::Go(place),
                        ..
                    }) = script(seat).get(1).copied()
                {
                    let retreat = if seat == DACE && seen.rolled && tail.doing() == Doing::Sweep {
                        root(280, 90)
                    } else {
                        place
                    };
                    return (self.walk(w, seat, retreat).0, false);
                }
                // Go as soon as it can be seen where the tail will lie, to be
                // there when the moment comes.
                if !(tail.down() || tail.doing() == Doing::Slam) {
                    return (looking, false);
                }
                let there = wide_flat_len(flat(where_is(w, from).sub(p.pos))) <= near;
                // The moment does not wait: whoever can reach from where they
                // are does it from there.
                let reaches = ripe(w, seat, seen) && {
                    let slot = moves::ability(p.class);
                    let reach = slot.map_or(Fx::ZERO, |k| moves::get(p.class, k).reach);
                    (seat == ELEMENTALIST || seat == REAVER)
                        && wide_flat_len(flat(target(w, seat, at).sub(p.pos))) < reach.sub(dm(20))
                };
                if !(there || reaches) {
                    return (self.walk(w, seat, from).0, false);
                }
                if !holds(w, after, seen) {
                    return (looking, false);
                }
                // A move that did nothing is tried again, after a while.
                let again = self.pressed > 90 || (!self.begun && self.pressed > 20);
                if !(again && free && ripe(w, seat, seen)) {
                    return (looking, false);
                }
                self.pressed = 0;
                let input = match moves::ability(p.class) {
                    Some(_) => looking.travelling(Travel::ABILITY),
                    None => looking,
                };
                (input, false)
            }
            Act::PutDown => {
                let held = w.cart.hauling & (1 << seat) != 0;
                let input = Input::default();
                if held && self.pressed > 5 {
                    self.pressed = 0;
                    return (input.travelling(Travel::crew(CrewWord::Haul)), false);
                }
                (input, !held)
            }
            Act::Open => {
                let looking = look(w, seat, target(w, seat, At::Root));
                if !w.cart.opening && self.pressed > 10 {
                    self.pressed = 0;
                    return (looking.travelling(Travel::crew(CrewWord::Open)), false);
                }
                (looking, w.cart.openness() >= Fx::ONE)
            }
            // Laid on the sockets here; let go by the volley, both
            // together ([`Crew::volley`]).
            Act::Fire(k) => {
                // Knocked or dodged off the engine, back to it.
                if !at_engine(w, seat, k) && !fast(w, k) {
                    let e = shape::ENGINES[k];
                    let behind = Place::Cart(e.x.sub(dm(16)), e.z);
                    return (self.walk(w, seat, behind).0, false);
                }
                (
                    look(w, seat, target(w, seat, At::Plate(SOCKETS[k]))),
                    fast(w, k),
                )
            }
            Act::Lash => {
                let lashed = w.cart.lashed & (1 << seat) != 0;
                if lashed {
                    return (look(w, seat, target(w, seat, At::Root)), true);
                }
                let mast = w.cart.at(shape::MAST);
                // The Recruit waits aft, already standing still when
                // the first iron catches. Runners allow for overshoot.
                let margin = if seat == RECRUIT { dm(1) } else { dm(5) };
                let near = wide_flat_len(flat(p.pos.sub(mast))) <= t::cart_reach().sub(margin);
                if w.cart.under_foot(p) && near && p.grounded && free {
                    let looking = look(w, seat, target(w, seat, At::Root));
                    if self.pressed > 10 {
                        self.pressed = 0;
                        return (looking.travelling(Travel::crew(CrewWord::Lash)), false);
                    }
                    return (looking, false);
                }
                // To the mast from whichever side you are on, so as not to
                // have to go round it.
                let side = if w.cart.local(p.pos).z.raw() < 0 {
                    dm(-14)
                } else {
                    dm(14)
                };
                (self.walk(w, seat, Place::Cart(dm(-12), side)).0, false)
            }
        }
    }

    /// Press jump and hold it for `held` frames, if the key is up.
    fn leap(&mut self, held: u8) {
        if self.rest == 0 {
            self.jump = held;
            self.rest = held + KEY_UP;
        }
    }

    /// **Walk or run to a place**, jumping for the deck, and jumping if
    /// something has stopped them.
    fn walk(&mut self, w: &World, seat: usize, place: Place) -> (Input, bool) {
        let p = &w.players[seat];
        let to = where_is(w, place);
        let d = flat(to.sub(p.pos));
        let far = wide_flat_len(d);
        let on_deck = matches!(place, Place::Cart(x, z)
            if x.abs() <= shape::DECK_HALF && z.abs() <= shape::DECK_HALF_WIDE);
        let arrived = far <= THERE && (!on_deck || (w.cart.under_foot(p) && p.grounded));
        if arrived || far <= dm(2) {
            self.stuck = 0;
            return (look(w, seat, target(w, seat, At::Root)), arrived);
        }
        // Coming down on the spot: no further.
        // Hanging from the deck's edge: up and over, which is the stick held
        // into the wall.
        if p.ledge.is_some() {
            return (Input::looking_at(Input::W, yaw_to(p.facing), 0), false);
        }
        let over = !p.grounded && far <= dm(12);
        let mut input = Input::looking_at(if over { 0 } else { Input::W }, yaw_to(d), 0);
        let low = !w.cart.under_foot(p) || p.pos.y < to.y.sub(dm(5));
        if on_deck && low && p.grounded && self.jump == 0 {
            let local = w.cart.local(p.pos);
            let over_x = local.x.abs().sub(shape::DECK_HALF).max(Fx::ZERO);
            let over_z = local.z.abs().sub(shape::DECK_HALF_WIDE).max(Fx::ZERO);
            if over_x.max(over_z) <= LEAPS_AT {
                self.leap(JUMP_HELD);
            }
        }
        if wide_flat_len(flat(p.pos.sub(self.last))).raw() < dm(1).raw() / 2 {
            self.stuck = self.stuck.saturating_add(1);
        } else {
            self.stuck = 0;
        }
        self.last = p.pos;
        if self.stuck > 20 && p.grounded {
            self.leap(HOP_HELD);
            // And round it, to one side.
            input = input.with(if seat % 2 == 0 { Input::A } else { Input::D });
            if self.stuck > 45 {
                self.stuck = 0;
            }
        }
        (input, false)
    }

    /// **The reflex**: out from under a blow that is coming, and over one that
    /// sweeps. A player's own: what it reads is the tail's wind-up.
    fn dodge(&mut self, w: &World, seat: usize, input: Input) -> Input {
        let p = &w.players[seat];
        // Lashed, or in the middle of saying something that is aimed.
        if w.cart.lashed & (1 << seat) != 0 || input.travel != Travel::NONE {
            return input;
        }
        let l = &w.bred.live[0];
        let tail = Tail::of(l);
        let root = l.pos();
        match tail.doing() {
            Doing::Slam if tail.frame() < quarry::lands_at() + 4 => {
                let (aim, far) = tail.aimed_at();
                let way = V3::from_turns(aim);
                let from = flat(p.pos.sub(root));
                let along = from.dot(way);
                let across = V3::new(way.z.neg(), Fx::ZERO, way.x);
                let off = from.dot(across);
                let reach = far.max(Fx::from_int(24));
                let wide = t::quarry_thick().add(CLEAR);
                let under = along > Fx::from_int(4)
                    && along < reach.add(t::quarry_shock())
                    && off.abs() < wide;
                if !under {
                    return input;
                }
                // The ground shakes where the end of it lands: jumped.
                let left = quarry::lands_at() - tail.frame();
                if (1..=6).contains(&left) && p.grounded {
                    self.leap(JUMP_HELD);
                }
                let out = if off.raw() >= 0 {
                    across
                } else {
                    across.scale(Fx::ONE.neg())
                };
                Input {
                    bits: Input::W,
                    aim: yaw_to(out),
                    pitch: 0,
                    ..input
                }
            }
            Doing::Sweep | Doing::RollBack | Doing::RollOn => {
                // Where the swing will be in a moment: jumped as it arrives.
                let near = [12, 18].into_iter().any(|k| {
                    quarry::pieces(&quarry::foreseen(l, k)).iter().any(|q| {
                        let d = wide_flat_len(flat(p.pos.sub(q.at)));
                        d < q.girth.add(dm(14)) && q.at.y.sub(q.girth).sub(p.pos.y) < dm(20)
                    })
                });
                if near && p.grounded && self.jump == 0 {
                    self.leap(JUMP_HELD);
                }
                input
            }
            _ => input,
        }
    }
}
