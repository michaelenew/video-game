//! **The Brackenmaw** (id 16): a long, low, blue-black hunter with a withered
//! left foreleg, the first full creature on the Underfall's lake shore
//! (`docs/world/creatures/brackenmaw.md`).
//!
//! **The fight in one line**: it strikes only from its right, it turns fast
//! to its right and slowly to its left, so the fight is getting to its left
//! -- and the left is not a safe place (a Flank Snap and a Haunch Swing cover
//! it).
//!
//! - **Its body** is a cut of the low-hunter family ([`crate::family::hound`]):
//!   the bones, parts and legs are functions of [`CUT`]; nothing is baked, and
//!   its gait and its moves' poses are solved ([`pose`]).
//! - **The withered leg** is the left forefoot, a breakable foot that is
//!   *already broken*: the shared turn rule (a broken leg on a side slows a
//!   turn toward that side, `Monster::steer`) then makes it slow to the left
//!   and fast to the right, and the lame layer carries the leg tucked. The
//!   frame hook keeps it broken ([`frame`]).
//! - **It strikes from its right**: every move's volume sits at a positive
//!   `Hit, sideways` (its right) except the two that cover the left
//!   ([`FLANK_SNAP`], [`HAUNCH_SWING`]); the appetite hook ([`appetite`]) keeps
//!   the right-hand moves for a target on its right.
//! - **One breakable part**: the neck plate. Broken, the Snap reaches
//!   [`Knob::SnapCut`] less ([`radius`]) and the plate stops being a roof
//!   over the neck.
//! - **Its life** ([`frame`], `prowl_to`, `pace`): until woken it works a loop
//!   along the lake's fern edge and back to its den, at a walk
//!   ([`crate::underfall::DEN`], [`crate::underfall::LOOP`], offsets from the
//!   herd's home). A fighter within [`Knob::WakeRange`], or a blow, wakes it;
//!   with nobody near for [`Knob::CalmFrames`] it goes back to the loop. It is
//!   left so a later step can aim it at a critter: its target is
//!   `brain.seen`, which nothing here assumes is a fighter.
//!
//! Its state is `Monster::own`: word 0 awake, word 1 the loop's waypoint,
//! word 2 a dwell or calm clock. No position is kept, so `World::shift` has
//! nothing to move.
//!
//! Not built yet (the page's, a later step): the take of a Lakestilt, the
//! stalk, the musk screen and its glands, the spore puff, the fed mood and its
//! moves, Wounded and Defending.

mod take;
mod tuned;

use crate::family::hound::{self, Cut, Vulns, b, p};
use crate::fixed::Fx;
use crate::monster::{Doing, Monster};
use crate::oven::KnobDecl;
use crate::species::{FightDecl, MoveDecl, Species, SpeciesId, Stock};
use crate::state::World;

/// Raw helper for the knob bounds below.
const fn fx(num: i32, den: i32) -> i32 {
    Fx::ratio(num, den).raw()
}

/// **The cut**: 5.5 m nose to tail knob (neck 1.4 m, tail 1.6 m), 1.5 m at the
/// shoulder, plates 1.6 to 2.0 m and the fan to 2.6 m (the page's table said
/// 2.4: the fan is the fin it shows over the water, [`take::fin`], and 0.2 m
/// more of it is what clears a stalk in a knee of water).
pub const CUT: Cut = Cut {
    name: "Brackenmaw",
    hips: 135,
    back: [85, 85],
    wide: 28,
    fore: [60, 50, 25],
    hind: [55, 45, 25],
    neck: [55, 55, 50],
    neck_girth: 9,
    tail: [80, 80],
    plates: [172, 157, 155],
    plate_thick: 22,
    fan: 62,
    fan_span: 38,
    swing: 110,
    lift: 160,
};

pub static BONES: [crate::beast::Bone; b::COUNT] = hound::bones(&CUT);

const VULNS: Vulns = Vulns {
    skull: Knob::VulnSkull as u16,
    throat: Knob::VulnThroat as u16,
    neck: Knob::VulnNeck as u16,
    plate: Knob::VulnPlate as u16,
    fan: Knob::VulnFan as u16,
    body: Knob::VulnBody as u16,
    flank: Knob::VulnFlank as u16,
    belly: Knob::VulnBelly as u16,
    tail_root: Knob::VulnTailRoot as u16,
    tail_knob: Knob::VulnTailKnob as u16,
    leg: Knob::VulnLeg as u16,
    wrist: Knob::VulnWrist as u16,
};

pub static PARTS: [crate::beast::Part; p::COUNT] = hound::parts(&CUT, &VULNS);

/// The moves, by index. Each strikes from its right but the two that cover
/// its left.
pub const RAKE: u8 = 0;
pub const RAKE_SECOND: u8 = 1;
pub const SHOULDER_CHECK: u8 = 2;
pub const SNAP: u8 = 3;
pub const POUNCE: u8 = 4;
pub const REAR_UP_STOMP: u8 = 5;
pub const FLANK_SNAP: u8 = 6;
pub const HAUNCH_SWING: u8 = 7;
pub const MOVE_COUNT: usize = 8;

/// The moves it throws from its right (a target on its left is the wrong
/// side for them), and the ones that cover its left.
const fn from_right(kind: u8) -> bool {
    !matches!(kind, FLANK_SNAP | HAUNCH_SWING | REAR_UP_STOMP)
}

const fn covers_left(kind: u8) -> bool {
    matches!(kind, FLANK_SNAP | HAUNCH_SWING)
}

/// Every move's clip is the one that is not there: nothing is baked, the pose
/// is solved from the move's phase ([`pose`]).
pub const MOVES: [MoveDecl; MOVE_COUNT] = [
    MoveDecl::new("Rake", 0).then(RAKE_SECOND),
    MoveDecl::new("Second rake", 0).never_chosen(),
    MoveDecl::new("Shoulder check", 0),
    MoveDecl::new("Snap", 0),
    MoveDecl::new("Pounce", 0).lobbed(),
    MoveDecl::new("Rear-up stomp", 0),
    MoveDecl::new("Flank snap", 0),
    MoveDecl::new("Haunch swing", 0),
];

/// The one clip every move names: a phased attack that was never baked, so it
/// reads as the rest pose and the pose is solved from the move's phase
/// ([`pose`]). It is here so a move's clip is a clip, as the table check asks.
pub const CLIPS: [crate::beast::ClipDecl; 1] = [crate::beast::ClipDecl {
    name: "Solved",
    looping: false,
    phased: true,
}];

crate::species_knobs! {
    /// What is its own: its hide, and how it lives.
    pub enum Knob;
    VulnSkull,    "hide", "Skull (x damage)",        Fixed,   0, fx(3,1);
    VulnThroat,   "hide", "Throat (x damage)",       Fixed,   0, fx(4,1);
    VulnNeck,     "hide", "Neck (x damage)",         Fixed,   0, fx(3,1);
    VulnPlate,    "hide", "Plates (x damage)",       Fixed,   0, fx(3,1);
    VulnFan,      "hide", "Fan (x damage)",          Fixed,   0, fx(3,1);
    VulnBody,     "hide", "Shoulders and barrel (x damage)", Fixed, 0, fx(3,1);
    VulnFlank,    "hide", "Left flank (x damage)",   Fixed,   0, fx(4,1);
    VulnBelly,    "hide", "Belly (x damage)",        Fixed,   0, fx(4,1);
    VulnTailRoot, "hide", "Tail root (x damage)",    Fixed,   0, fx(4,1);
    VulnTailKnob, "hide", "Tail knob (x damage)",    Fixed,   0, fx(3,1);
    VulnLeg,      "hide", "Legs (x damage)",         Fixed,   0, fx(3,1);
    VulnWrist,    "hide", "Right wrist (x damage)",  Fixed,   0, fx(3,1);
    WakeRange,    "life", "A fighter this near wakes it",   Fixed,  0, fx(60,1);
    CalmFrames,   "life", "Nobody near this long: back to its loop", Frames, 0, 7200;
    LoopPace,     "life", "Its loop's pace (x walk)",       Fixed,  0, fx(1,1);
    LoopArrive,   "life", "Arrived at a waypoint within",   Fixed,  fx(1,2), fx(10,1);
    LoopDwell,    "life", "Rests at each waypoint for",     Frames, 0, 3600;
    DenDwell,     "life", "Rests at its den for",           Frames, 0, 7200;
    SnapCut,      "parts", "A broken neck plate shortens the Snap by", Fixed, 0, fx(3,1);
    RightBias,    "mind", "A move from its right, target on its left (%)", Percent, 0, 100;
    LeftBias,     "mind", "A move that covers its left, target on its right (%)", Percent, 0, 100;
    TakeFirst,    "take", "The first take is possible after (from the place's start)", Frames, 0, 36000;
    FirstOut,     "take", "The first stalk is already under way, this far from the herd's home (0: from the den)", Fixed, 0, fx(120,1);
    TakeGap,      "take", "After a take, the next is possible after", Frames, 0, 60000;
    TakeRetry,    "take", "After a hunt called off, it tries again after", Frames, 0, 60000;
    TakeAlert,    "take", "Its approach brings every head up within", Fixed, 0, fx(60,1);
    StalkPace,    "take", "Its stalk's pace (x gallop)",     Fixed,  0, fx(1,1);
    StalkStop,    "take", "It stops creeping this far from the young", Fixed, 0, fx(30,1);
    StalkLimit,   "take", "A stalk that has not got there in this gives up", Frames, 0, 14400;
    HeadLeft,     "take", "It rushes on a head-down with at least this left", Frames, 0, 600;
    RushPace,     "take", "Its rush's pace (x gallop)",      Fixed,  0, fx(1,1);
    RushRange,    "take", "It strikes from this near",       Fixed,  0, fx(10,1);
    SnapReach,    "take", "The Snap takes a young within",   Fixed,  0, fx(10,1);
    ClumsyTell,   "take", "A rush with no clock: the tell is longer by", Frames, 0, 120;
    ClumsyRecover,"take", "...and the recovery is longer by", Frames, 0, 120;
    JabReach,     "take", "An adult this near the strike jabs it", Fixed, 0, fx(10,1);
    JabPercent,   "take", "...and each jab takes (% of its health)", Percent, 0, 100;
    JabStagger,   "take", "Two jabs and the Snap misses; it staggers for", Frames, 0, 240;
    BluffFrames,  "take", "A called-off hunt holds, facing the fighter, for", Frames, 0, 3600;
    DragFrames,   "take", "It drags the kill toward its fern line for", Frames, 0, 3600;
    DragPace,     "take", "...at a pace (x gallop) of",      Fixed,  0, fx(1,1);
    FeedFrames,   "take", "It feeds for",                    Frames, 0, 14400;
    BodyLies,     "take", "What it leaves lies for",         Frames, 0, 30000;
    MouthAhead,   "take", "The kill is held this far ahead of its chest", Fixed, 0, fx(5,1);
    FlatNeck,     "take", "Frozen or feeding, its head is carried this low (x creep)", Fixed, 0, fx(3,1);
    CreepLen,     "take", "A creep, head down, goes this far before it lies flat", Fixed, fx(1,1), fx(8,1);
    CreepRest,    "take", "...and lies flat for, before the next creep (the head still down)", Frames, 0, 600;
    StalkDrop,    "take", "Stalking, its body is carried this far lower, belly to the ground", Fixed, 0, fx(2,1);
    Settle,       "take", "It goes down into the stalk, and up out of it, in", Frames, 1, 120;
    WitnessRange, "take", "A fighter sees the take only with it or the young this near", Fixed, 0, fx(200,1);
    WitnessWait,  "take", "Seen at its stop, it gathers this long (the tell), then rushes on a head-down", Frames, 0, 3600;
    WitnessCap,   "take", "Nobody sees it: it rushes anyway after this long a stalk", Frames, 0, 36000;
    WitnessEvery, "take", "It looks for a watcher every", Frames, 1, 60;
    GatherRise,   "take", "Seen, it gathers: the hips come up this far out of the stalk, over the wait", Fixed, 0, fx(2,1);
    GatherUnfold, "take", "...the hind legs unfold this much of their fold (haunches up)", Fixed, 0, fx(1,1);
    GatherDraw,   "take", "...and the neck is drawn back into an S, by this many turns", Fixed, 0, fx(1,4);
    GatherShuffle,"take", "...and the haunches work from side to side by this much", Fixed, 0, fx(1,2);
    GatherBeat,   "take", "...once in this many frames", Frames, 1, 120;
    WitnessHold,  "take", "Gathered, it rushes this much later, head down or not", Frames, 0, 3600;
    FinUp,        "fin",  "Creeping, the fan stands this much of the way up out of the water, a fin (1: upright)", Fixed, 0, fx(1,1);
    FinSpeed,     "fin",  "...fully up at this speed (m/s): a pulse with every creep, slow or not", Fixed, fx(1,10), fx(9,1);
    FinShiver,    "fin",  "Gathering, the fan shivers by this many turns", Fixed, 0, fx(1,10);
    FinBeat,      "fin",  "...once in this many frames", Frames, 1, 60;
    WakeFloor,    "fin",  "Slower than this (m/s) it stirs no wake", Fixed, 0, fx(2,1);
    BreakOff,     "thread", "Hurt to this much of its health (%), it breaks off and goes home to its den", Percent, 0, 100;
    LostFrames,   "thread", "Hurt, and no fighter near for this long, it goes home", Frames, 0, 500;
    LostRange,    "thread", "...near being within", Fixed, 0, fx(120,1);
    HomePace,     "thread", "Going home hurt, its pace (x gallop)", Fixed, 0, fx(1,1);
    RestWake,     "thread", "Resting at its den, a fighter this near wakes it to fight", Fixed, 0, fx(60,1);
    MarkEvery,    "thread", "Going home it leaves a mark every", Fixed, fx(1,1), fx(16,1);
    MarkSize,     "thread", "...a blood mark this wide (a drag mark twice)", Fixed, fx(1,10), fx(3,1);
    FallenLies,   "after",  "A fallen hunter lies for, then is gone (0: for ever)", Frames, 0, 30000;
    Leash,        "pursuit", "A chase goes no further than this from its den", Fixed, 0, fx(400,1);
    Stamina,      "pursuit", "A chase lasts this long unless it lands a blow", Frames, 0, 36000;
    Memory,       "pursuit", "Out of its senses this long, it has lost the fighter", Frames, 0, 3600;
    Cooldown,     "pursuit", "After giving up, it starts no new chase for", Frames, 0, 36000;
    SightRange,   "pursuit", "It sees a fighter in the open to", Fixed, 0, fx(300,1);
    Ceiling,      "pursuit", "No chase lasts longer than this, blows landed or not", Frames, 0, 36000;
    Draught,      "water", "Swims where the water is over this share of its height at the shoulders, its feet that far under", Fixed, 0, fx(3,1);
    SwimPace,     "water", "Afloat, moves at (x its pace on foot)", Fixed, fx(1,10), fx(1,1);
    PounceRest,   "water", "It or its fighter swimming, waits this long between pounces", Frames, 0, 3600;
    PounceTell,   "water", "It or its fighter swimming, a pounce is wound up this much longer", Frames, 0, 120;
    PounceShort,  "leap",  "Its pounce pulls up this far short of its mark (its middle to the mark's)", Fixed, 0, fx(9,1);
    RestNear,     "thread", "Resting, a fighter this near wakes it even when it has just given a chase up", Fixed, 0, fx(20,1);
    HurtUnder,    "thread", "It is hurt, and limps home rather than back to its loop, under this much of its health (%)", Percent, 0, 100;
    BadlyUnder,   "worn", "Under this much of its health (%) it is badly hurt", Percent, 0, 100;
    WornStagger,  "worn", "The blow that wears it down a stage staggers it for", Frames, 0, 240;
    WornSink,     "worn", "Each stage, its body dips this far on the bad foreleg's step", Fixed, 0, fx(1,2);
    WornBreath,   "worn", "Each stage, its neck heaves this much more at rest (turns)", Fixed, 0, fx(1,10);
    WornBlood,    "worn", "Hurt, on its feet, it leaves blood every", Fixed, fx(1,1), fx(40,1);
}

const OWN: &[KnobDecl] = Knob::DECLS;

/// One of its own knobs, live.
pub fn knob(m: &Monster, k: Knob) -> i32 {
    m.sp().own_raw(k as usize)
}

fn knob_fx(m: &Monster, k: Knob) -> Fx {
    Fx::from_raw(knob(m, k))
}

// ---------------------------------------------------------------------------
// Its state
// ---------------------------------------------------------------------------

/// `Monster::own[0]`: awake (fighting) rather than working its loop.
const AWAKE: usize = 0;
/// `Monster::own[0]` bit 1, awake only: it has flinched since its last blow
/// came out ([`sting`]).
const STUNG: i32 = 1 << 1;
/// `Monster::own[1]`: bits 0..4 the loop's waypoint it is walking to, bits
/// 4..20 the health it is calm at (nought: its full health), which a jab at
/// a take moves down with it so a jab is not a blow that wakes it.
const WAYPOINTS: usize = 1;
/// `Monster::own[2]`: bits 0..16 frames rested at a waypoint, frames of calm
/// or frames in a phase of the take; bits 16..32 frames until it may take.
const CLOCKS: usize = 2;
/// `Monster::own[3]`: the take ([`take`]).
const TAKE: usize = 3;

/// `Monster::own[1]` bit 21: it has broken off once, hurt, and went home: a
/// second time it fights on, cornered.
const BROKE: i32 = 1 << 21;
/// `Monster::own[1]` bits 22..31: frames hurt with no fighter near.
const LOST_AT: u32 = 22;
const LOST_MASK: i32 = 0x1FF;

fn lost_for(m: &Monster) -> i32 {
    (m.own[WAYPOINTS] >> LOST_AT) & LOST_MASK
}

fn set_lost(m: &mut Monster, v: i32) {
    m.own[WAYPOINTS] =
        (m.own[WAYPOINTS] & !(LOST_MASK << LOST_AT)) | (v.clamp(0, LOST_MASK) << LOST_AT);
}

fn waypoint_of(m: &Monster) -> i32 {
    m.own[WAYPOINTS] & 15
}

fn set_waypoint(m: &mut Monster, i: i32) {
    m.own[WAYPOINTS] = (m.own[WAYPOINTS] & !15) | (i & 15);
}

fn clock(m: &Monster) -> i32 {
    m.own[CLOCKS] & 0xFFFF
}

fn set_clock(m: &mut Monster, v: i32) {
    m.own[CLOCKS] = (m.own[CLOCKS] & !0xFFFF) | v.clamp(0, 0xFFFF);
}

/// The health it is calm at: below it, something has struck it.
fn calm_health(m: &Monster) -> i32 {
    match (m.own[WAYPOINTS] >> 4) & 0xFFFF {
        0 => m.sp().health(),
        h => h,
    }
}

fn set_calm_health(m: &mut Monster, h: i32) {
    m.own[WAYPOINTS] =
        (m.own[WAYPOINTS] & (15 | BROKE | (LOST_MASK << LOST_AT))) | (h.clamp(1, 0xFFFF) << 4);
}

/// Is it on its loop, not fighting?
pub fn at_its_loop(m: &Monster) -> bool {
    m.own[AWAKE] == 0
}

/// **Is it after somebody?** Awake on a fighter, or in a take (stalk, rush,
/// strike, drag, feed). Not while calm on its loop. What the Meadow reads to
/// decide the creature asks for the animals round it
/// (`crate::meadow::Meadow::confirm`); `World::resident` draws the loop
/// side of the same line with [`at_its_loop`].
pub fn hunting(m: &Monster) -> bool {
    !at_its_loop(m) || !matches!(take::phase(m), take::NONE | take::REST)
}

/// Where its loop is in the world, as waypoint `i` of [`crate::underfall::LOOP`]
/// beyond the den: index 0 is the den.
fn waypoint(i: i32) -> crate::math::V3 {
    let (hx, hz) = crate::underfall::HERD_HOME;
    let (dx, dz) = if i <= 0 {
        crate::underfall::DEN
    } else {
        crate::underfall::LOOP[(i as usize - 1).min(crate::underfall::LOOP.len() - 1)]
    };
    crate::math::V3::new(Fx::from_int(hx + dx), Fx::ZERO, Fx::from_int(hz + dz))
}

fn waypoints() -> i32 {
    crate::underfall::LOOP.len() as i32 + 1
}

/// **What it does to the place every frame**: it keeps its left foreleg
/// withered, wakes when somebody is near or it has been struck, works its loop
/// until then, and goes back to the loop when nobody has been near for a
/// while. Called by the lore's owner's frame (a hunt of its own) or by the
/// Lakestilts' (the lake's shore): see [`crate::species::lakestilts::rules`].
pub fn frame(w: &mut World) {
    let present = w.present();
    let on_shore = crate::underfall::is(w.arena);
    // The fighters on their feet, as flat points.
    let mut near_of = [None; crate::state::MAX_PLAYERS];
    for (i, p) in w.players[..present].iter().enumerate() {
        if p.health > 0 {
            near_of[i] = Some(p.pos);
        }
    }
    // The ground only when it is dragging a kill over it.
    let ground = (on_shore && take::needs_ground(&w.monsters)).then(|| w.terrain());
    let World {
        monsters,
        critters,
        pack,
        trail,
        ..
    } = &mut *w;
    for slot in monsters.iter_mut() {
        let Some(m) = slot.as_mut() else { continue };
        if m.species != SpeciesId::BRACKENMAW {
            continue;
        }
        if !m.alive() {
            // **Dead, it leaves no thread**: nothing is going home any more,
            // and a mark with no hunter is a trail to nowhere.
            trail.clear();
            // **And it lies a while, then it is gone** (`Knob::FallenLies`),
            // on the shore only: the clock is the hunter's own word, so the
            // body's age costs the snapshot nothing.
            if on_shore && take::lie(m, knob(m, Knob::FallenLies)) {
                *slot = None;
            }
            continue;
        }
        // The withered foreleg is a foot that never had any health.
        if let Some(slot) = m.sp().break_slot(p::FOREFOOT_L) {
            m.breaks[slot] = 0;
        }
        let wake = knob_fx(m, Knob::WakeRange);
        let nearest = near_of
            .iter()
            .flatten()
            .map(|at| crate::math::wide_flat_dist(*at, m.pos))
            .min_by_key(|d| d.raw());
        if at_its_loop(m) {
            // **Going home beaten it does not turn**: at the health it breaks
            // off at ([`Knob::BreakOff`]) a blow on the way does not wake it
            // to fight, nor anybody near (a fighter who catches it kills it;
            // one who lets it go finds it at its den). **One that only gave a
            // chase up has its fight left**, and a blow turns it on whoever is
            // there: it used to be let off the same way, and stood at nine
            // tenths of its health for fifty blows. Resting at its den, a blow
            // or a fighter close to it wakes it.
            if take::phase(m) == take::HOME {
                let beaten = m.health * 100 <= m.sp().health() * knob(m, Knob::BreakOff);
                let there = nearest.is_some_and(|d| d.raw() <= knob_fx(m, Knob::LostRange).raw());
                if beaten || !there {
                    set_calm_health(m, m.health);
                }
            }
            let struck = m.health < calm_health(m);
            // The cool-down runs on its loop; and while it does, a fighter
            // being near is no reason to wake (only a blow is).
            let t = terms(m);
            m.pursuit.stand_down();
            m.pursuit.step(&t, false);
            let reach = match take::phase(m) {
                take::HOME => None,
                // Given a chase up, it leaves alone who is near -- but not
                // somebody who comes and stands beside where it lies.
                take::REST if m.pursuit.cooling() => Some(knob_fx(m, Knob::RestNear)),
                _ if m.pursuit.cooling() => None,
                take::REST => Some(knob_fx(m, Knob::RestWake)),
                _ => Some(wake),
            };
            if struck || reach.is_some_and(|r| nearest.is_some_and(|d| d.raw() <= r.raw())) {
                // Struck, or a fighter within the wary distance: the hunt is
                // off, whatever it was doing, and the fight is on.
                take::call_off(m, knob(m, Knob::TakeRetry));
                m.own[AWAKE] = 1;
                set_clock(m, 0);
                m.brain.grace = m.sp().hunt_grace();
                continue;
            }
            // Nobody is its target: its attention is where it stands.
            m.brain.seen = m.pos;
            m.brain.seen_vel = crate::math::V3::ZERO;
            m.brain.grace = 0;
            if !on_shore {
                continue;
            }
            let mut ctx = take::Ctx {
                critters,
                pack,
                players: &near_of,
                ground: ground.as_ref(),
                trail,
            };
            if take::step(m, &mut ctx) {
                continue;
            }
            let at = waypoint(waypoint_of(m));
            let arrive = knob_fx(m, Knob::LoopArrive);
            if crate::math::wide_flat_dist(at, m.pos).raw() > arrive.raw() {
                continue;
            }
            let rest = if waypoint_of(m) == 0 {
                knob(m, Knob::DenDwell)
            } else {
                knob(m, Knob::LoopDwell)
            };
            let c = clock(m) + 1;
            set_clock(m, c);
            if c >= rest {
                set_clock(m, 0);
                set_waypoint(m, (waypoint_of(m) + 1) % waypoints());
            }
        } else {
            // **Hurt, it breaks off**: to this much of its health, once; or
            // hurt and with nobody near for a few seconds. Never in the middle
            // of a blow, or stunned: a wound is not what it breaks off on.
            if on_shore
                && matches!(
                    m.doing,
                    Doing::Prowl | Doing::Startup { .. } | Doing::Recovery { .. }
                )
            {
                let max = m.sp().health();
                let low = m.health * 100 <= max * knob(m, Knob::BreakOff);
                let lost = nearest.is_none_or(|d| d.raw() > knob_fx(m, Knob::LostRange).raw());
                let gone = if lost && is_hurt(m) {
                    let n = lost_for(m) + 1;
                    set_lost(m, n);
                    n >= knob(m, Knob::LostFrames)
                } else {
                    set_lost(m, 0);
                    false
                };
                if (low && m.own[WAYPOINTS] & BROKE == 0) || gone {
                    if low {
                        m.own[WAYPOINTS] |= BROKE;
                    }
                    set_lost(m, 0);
                    trail.clear();
                    take::go_home(m);
                    continue;
                }
            }
            // Hurt, it bleeds where it goes.
            if on_shore && worn(m) >= Worn::Hurt && m.speed.raw() > 0 {
                let every = knob_fx(m, Knob::WornBlood);
                if trail
                    .last()
                    .is_none_or(|l| crate::math::wide_flat_dist(l, m.pos).raw() >= every.raw())
                {
                    let size = knob_fx(m, Knob::MarkSize);
                    trail.lay(crate::underfall::trail::Kind::Blood, m.pos, m.yaw, size);
                }
            }
            // **A chase ends** (`crate::pursuit`): too far from its den, too
            // long without landing a blow, or out of its senses too long.
            // Not in the middle of a blow.
            if on_shore
                && matches!(
                    m.doing,
                    Doing::Prowl | Doing::Startup { .. } | Doing::Recovery { .. }
                )
            {
                let t = terms(m);
                m.pursuit.begin();
                let far =
                    crate::pursuit::Pursuit::beyond_leash(&t, waypoint(0), m.pos, m.brain.seen);
                if m.pursuit.step(&t, far).is_some() {
                    give_up(m, trail);
                    continue;
                }
            }
            if !on_shore {
                nose_out(m, &near_of);
            }
            sting(m);
            // Awake: nobody within twice the waking distance for a while, and
            // it goes back to its loop -- to the nearest of its waypoints; or,
            // having broken off before, to its den.
            let far = wake.add(wake);
            if nearest.is_none_or(|d| d.raw() > far.raw()) {
                let c = clock(m) + 1;
                set_clock(m, c);
                if on_shore && c >= knob(m, Knob::CalmFrames) {
                    if m.own[WAYPOINTS] & BROKE != 0 {
                        trail.clear();
                        take::go_home(m);
                        continue;
                    }
                    m.own[AWAKE] = 0;
                    set_clock(m, 0);
                    set_waypoint(m, nearest_waypoint(m.pos));
                    // Calm at the health it has: a fight's wounds are not a
                    // blow to wake to.
                    set_calm_health(m, m.health);
                }
            } else {
                set_clock(m, 0);
            }
        }
    }
}

fn nearest_waypoint(at: crate::math::V3) -> i32 {
    (0..waypoints())
        .min_by_key(|i| crate::math::wide_flat_dist(waypoint(*i), at).raw())
        .unwrap_or(0)
}

/// **One flinch, then a blow of its own.** Nearly every fighter's blow is
/// over its flinch threshold and comes quicker than a flinch and a windup
/// together, so whoever stood at it and never stopped swinging kept it
/// flinching out of every windup and killed it in half a minute
/// (2026-12-23). Now a flinch leaves it stung, and stung it comes on through
/// the next blows until one of its own has come out ([`braced`]).
fn sting(m: &mut Monster) {
    match m.doing {
        Doing::Flinch { .. } => m.own[AWAKE] |= STUNG,
        Doing::Active { .. } => m.own[AWAKE] &= !STUNG,
        _ => {}
    }
}

fn braced(m: &Monster) -> bool {
    m.own[AWAKE] & STUNG != 0
}

/// **In a hunt with no chase to give up, it noses its fighter out.** On the
/// shore a fighter out of its senses for its memory ([`Knob::Memory`]) is lost
/// and the chase ends. In a hunt of its own there is nowhere to give up to,
/// and it went on clawing at the last place it saw her for as long as she
/// stayed out of its sight, behind a rock or at its tail. Here the same memory
/// ends that: past it, it goes to where the nearest fighter on their feet is,
/// until it senses somebody for itself ([`crate::monster::Monster`]'s glance
/// starts the memory over).
fn nose_out(m: &mut Monster, near_of: &[Option<crate::math::V3>]) {
    m.pursuit.unseen = m.pursuit.unseen.saturating_add(1);
    if m.pursuit.unseen as i32 <= knob(m, Knob::Memory).max(1) {
        return;
    }
    if let Some(at) = near_of
        .iter()
        .flatten()
        .min_by_key(|at| crate::math::wide_flat_dist(**at, m.pos).raw())
    {
        m.brain.seen = *at;
        m.brain.seen_vel = crate::math::V3::ZERO;
    }
}

/// **What it perceives**: nobody while it works its loop (the fighters are not
/// its business until it is woken, by [`frame`]); awake, a fighter it **sees**
/// -- within [`Knob::SightRange`], in its sight cone, with a clear line from
/// its head ([`crate::aim::sight_clear`], through the shared perception
/// pieces) -- or one it **feels** underfoot at the row's `FeelRadius`. It saw
/// through every wall before, and a chase could not be broken; now a fighter
/// who gets behind something solid and stays there is out of its senses, and
/// [`crate::pursuit`] says how long before it is lost.
fn perceives(p: &crate::perception::Perceiver) -> bool {
    if at_its_loop(p.monster) {
        return false;
    }
    crate::perception::felt(p)
        || (crate::perception::in_sight_cone(p)
            && crate::perception::within_reach(
                p.head,
                p.quarry.pos,
                knob_fx(p.monster, Knob::SightRange),
            )
            && crate::perception::in_line_of_sight(p))
}

/// **How its chase ends** ([`crate::pursuit`]): its own knobs.
fn terms(m: &Monster) -> crate::pursuit::Terms {
    crate::pursuit::Terms {
        leash: knob_fx(m, Knob::Leash),
        stamina: knob(m, Knob::Stamina).max(1),
        memory: knob(m, Knob::Memory).max(1),
        cooldown: knob(m, Knob::Cooldown).max(1),
        ceiling: knob(m, Knob::Ceiling).max(1),
    }
}

/// **Is it hurt?** Under [`Knob::HurtUnder`] of its health: a scratch is not.
/// One point off sent it limping home by its thread (a blind walk,
/// 2026-12-23).
fn is_hurt(m: &Monster) -> bool {
    m.health * 100 < m.sp().health() * knob(m, Knob::HurtUnder)
}

/// **It gives up the chase**: unhurt it goes back to its loop, at the nearest
/// of its waypoints, as calm as it is; hurt it limps home by its thread
/// ([`take::go_home`]). Either way the cool-down is already running
/// ([`crate::pursuit::Pursuit::step`]), so the fighter it left is nothing to
/// it for a while.
fn give_up(m: &mut Monster, trail: &mut crate::underfall::trail::Trail) {
    if is_hurt(m) {
        trail.clear();
        take::go_home(m);
        return;
    }
    m.own[AWAKE] = 0;
    set_clock(m, 0);
    set_lost(m, 0);
    m.brain.grace = 0;
    m.doing = Doing::Prowl;
    set_waypoint(m, nearest_waypoint(m.pos));
    set_calm_health(m, m.health);
}

/// **Where it walks when it is free**: along its loop, until it is woken.
fn prowl_to(m: &Monster, mind: &crate::monster::Mind) -> Option<crate::math::V3> {
    if !at_its_loop(m) || !crate::underfall::is(mind.ground.den.arena.id) {
        return None;
    }
    Some(take::goal(m).unwrap_or_else(|| waypoint(waypoint_of(m))))
}

/// **Its pace**: a walk on its loop, its own when awake.
fn pace(m: &Monster) -> Fx {
    if at_its_loop(m) {
        take::pace(m).unwrap_or_else(|| knob_fx(m, Knob::LoopPace))
    } else {
        Fx::ONE
    }
}

/// **Which side**: positive when what it is after is on its right, negative
/// on its left, nought within a quarter of the way to either hand (about
/// fifteen degrees) of dead ahead.
fn side_of(m: &Monster) -> i32 {
    let to = m.brain.seen.sub(m.pos);
    let right = crate::math::V3::from_turns(m.yaw.add(crate::math::QUARTER_TURN));
    let across = to.dot(right);
    let dead = to
        .flat_len()
        .mul(crate::math::half(crate::math::half(Fx::ONE)));
    if across.abs().raw() <= dead.raw() {
        0
    } else {
        across.raw().signum()
    }
}

/// **Its appetite**: none on its loop; a move from its right is for a target
/// on its right, and the two that cover its left are for a target there.
fn appetite(m: &Monster, kind: u8, score: i32, _: &crate::monster::Mind) -> i32 {
    if at_its_loop(m) {
        return 0;
    }
    let side = side_of(m);
    if from_right(kind) && side < 0 {
        score * knob(m, Knob::RightBias) / 100
    } else if covers_left(kind) && side > 0 {
        score * knob(m, Knob::LeftBias) / 100
    } else {
        score
    }
}

/// **A pounce over water is seldom, and long in the tell**
/// ([`Knob::PounceRest`], [`Knob::PounceTell`]): it is what closes on a swimmer, who has half a walk's pace and no ground to jump from. On
/// land its wait is the move's own.
fn commit(m: &mut Monster, kind: u8, mind: &crate::monster::Mind) {
    if kind != POUNCE {
        return;
    }
    // Where its mark is, up or down the hill from it: the floor there, or in
    // water the depth it floats at.
    let at = m.aimed_at();
    let over = crate::math::V3::new(at.x, m.brain.seen.y.add(crate::tuning::step_over()), at.z);
    let floor = mind
        .ground
        .floor_below(over)
        .max(crate::valley::roam::held_to(
            mind.ground,
            at.x,
            at.z,
            m.swim(),
        ));
    m.brain.aim_up = crate::lore::to_cm(floor);
    // **Whose water it is**: its own, or the fighter's it is after. A swimmer
    // is as slow with the hunter wading beside them as with it afloat, and
    // had half the warning for it (two blind walks, the first pounce of each,
    // 2026-12-23).
    let seen = m.brain.seen;
    let swimmer = mind
        .ground
        .water_depth_at(seen.x, seen.z)
        .is_some_and(|d| d.raw() >= crate::tuning::water_swim_from().raw());
    if swimmer || m.floating(mind.ground) {
        let rest = knob(m, Knob::PounceRest) as u16;
        let tell = knob(m, Knob::PounceTell) as u16;
        let wait = &mut m.brain.cooldown[POUNCE as usize];
        *wait = rest.max(*wait);
        // Its mark is set as it commits, so a longer windup is longer to be
        // out from under it.
        if let crate::monster::Doing::Startup { left, .. } = &mut m.doing {
            *left += tell;
        }
    }
}

/// **Its pounce lands on the ground under its mark.** A lobbed move lands at
/// nought unless its species says, and the Underfall's ground does not lie
/// there: anywhere over two metres up, the pounce went by under her feet.
fn pounce_height(m: &Monster) -> Fx {
    crate::lore::from_cm(m.brain.aim_up)
}

/// **Its pounce comes down where its mark is**, and not as far as ten frames
/// at its speed would carry it. It flew over her: in its own arena the wall
/// cut it short, on the open shore nothing did (`shore-hunt.md`, 2026-12-23).
fn pounce_stops(m: &Monster, kind: u8) -> Option<Fx> {
    (kind == POUNCE).then(|| knob_fx(m, Knob::PounceShort))
}

/// **What a hit did to a breakable part**: the neck plate takes it and goes,
/// with no stumble (a plate is not a leg); anything else is the shared
/// ladder's.
fn struck(m: &mut Monster, part: usize, dealt: i32) -> bool {
    // **The blow that wears it down a stage staggers it** ([`worn`]): so the
    // fighter sees that 7000 is being spent. Not off a topple, which is more.
    if worn_at(m, m.health) != worn_at(m, m.health + dealt)
        && !matches!(m.doing, Doing::Toppled { .. })
    {
        m.stumble_for(knob(m, Knob::WornStagger).clamp(0, u16::MAX as i32) as u16);
        return true;
    }
    if part != p::PLATE_NECK {
        return false;
    }
    if let Some(slot) = m.sp().break_slot(part) {
        m.breaks[slot] = (m.breaks[slot] - dealt).max(0);
    }
    true
}

/// **How worn down it is**, from its health alone, so it costs the snapshot
/// nothing. What the pose, the blood it leaves, the play tool and whatever
/// draws or tells it read: three of five blind walkers left the fight because
/// its health "did not seem to move" (2026-12-23).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Worn {
    Fresh,
    /// Under [`Knob::HurtUnder`]: it bleeds, and goes down on a foreleg as it walks.
    Hurt,
    /// Under [`Knob::BadlyUnder`]: it sags.
    Badly,
    /// At [`Knob::BreakOff`], where on the shore it goes home.
    Beaten,
}

fn worn_at(m: &Monster, health: i32) -> Worn {
    let share = |k: Knob| m.sp().health() * knob(m, k);
    let now = health * 100;
    if now <= share(Knob::BreakOff) {
        Worn::Beaten
    } else if now < share(Knob::BadlyUnder) {
        Worn::Badly
    } else if now < share(Knob::HurtUnder) {
        Worn::Hurt
    } else {
        Worn::Fresh
    }
}

pub fn worn(m: &Monster) -> Worn {
    worn_at(m, m.health)
}

/// The same, in the words of the screen: nothing for a fresh one.
pub fn wounds(m: &Monster) -> Option<&'static str> {
    match worn(m) {
        Worn::Fresh => None,
        Worn::Hurt => Some("bleeding, favouring a foreleg"),
        Worn::Badly => Some("badly hurt, sagging"),
        Worn::Beaten => Some("nearly done, dragging itself"),
    }
}

/// Is the neck plate gone?
pub fn plate_broken(m: &Monster) -> bool {
    m.broken(p::PLATE_NECK)
}

/// **The Snap's reach**: shorter by [`Knob::SnapCut`] with the neck plate
/// broken, in the hit and in the telegraph.
fn radius(m: &Monster, kind: u8, r: Fx) -> Fx {
    if kind == SNAP && plate_broken(m) {
        r.sub(knob_fx(m, Knob::SnapCut)).max(Fx::ZERO)
    } else {
        r
    }
}

// ---------------------------------------------------------------------------
// The pose
// ---------------------------------------------------------------------------

/// A move's pose: for each move, the bones it winds and strikes, as
/// `(bone, pitch at the end of the wind-up, pitch at the end of the strike)`
/// in thousandths of a turn.
const STRIKES: [&[(usize, i32, i32)]; MOVE_COUNT] = [
    // Rake: the right paw lifts and cocks, then sweeps.
    &[(b::SHOULDER_R, 220, -120), (b::FOREARM_R, 160, -60)],
    &[(b::SHOULDER_R, 220, -120), (b::FOREARM_R, 160, -60)],
    // Shoulder check: the shoulder leans in.
    &[(b::CHEST, 0, 0), (b::SHOULDER_R, -60, 80)],
    // Snap: the neck coils into an S and throws out.
    &[
        (b::NECK1, 180, -140),
        (b::NECK2, -260, 60),
        (b::HEAD, 160, -120),
    ],
    // Pounce: crouched, then the hind legs drive.
    &[(b::THIGH_L, -160, 120), (b::THIGH_R, -160, 120)],
    // Rear-up: the whole front comes up.
    &[(b::ROOT, 150, 220), (b::NECK1, 120, 100)],
    // Flank snap: the head curls back along the left.
    &[(b::NECK1, 40, 0), (b::NECK2, 60, 30)],
    // Haunch swing: the quarters swing round.
    &[(b::THIGH_L, 40, -80), (b::THIGH_R, 40, -80)],
];

fn turns(milli: i32) -> Fx {
    Fx::ratio(milli, 1000)
}

/// **Belly to the ground**, as `(bone, pitch)` in thousandths of a turn at
/// full depth ([`take::crouch`]): the forelegs forward and folded under the
/// shoulders, the hind legs gathered under the haunches, the fan laid down
/// along the back, the tail trailing. Added to whatever the gait has put there.
const LOW: &[(usize, i32)] = &[
    (b::SHOULDER_R, 150),
    (b::FOREARM_R, -300),
    (b::THIGH_L, 180),
    (b::SHIN_L, -330),
    (b::THIGH_R, 180),
    (b::SHIN_R, -330),
    (b::TAIL1, 30),
];

/// The fan's lean when it is laid down along the back, thousandths of a turn,
/// at full depth: what [`take::fin`] stands it up out of.
const FAN_FLAT: i32 = 380;

/// Put `pose` down by `depth` (nought on its feet, one belly to the ground):
/// the legs' stride shortens to a creeping one and they fold ([`LOW`]), and
/// the hips sink by [`Knob::StalkDrop`].
///
/// `gather` (nought to one, [`take::gather`]) is the coil that comes before the
/// rush, on top of that: the hips rise out of the stalk ([`Knob::GatherRise`]),
/// the hind legs unfold under them ([`Knob::GatherUnfold`]), the neck draws
/// back into an S with the head still down on its mark ([`Knob::GatherDraw`]),
/// and the haunches work from side to side ([`Knob::GatherShuffle`], once in
/// [`Knob::GatherBeat`] frames).
fn lower(m: &Monster, mut pose: crate::beast::Pose, depth: Fx, gather: Fx) -> crate::beast::Pose {
    if depth.raw() <= 0 {
        return pose;
    }
    let short = Fx::ONE.sub(crate::math::half(depth));
    for leg in [
        b::SHOULDER_R,
        b::FOREARM_R,
        b::THIGH_L,
        b::SHIN_L,
        b::THIGH_R,
        b::SHIN_R,
    ] {
        pose.bone[leg].x = pose.bone[leg].x.mul(short);
    }
    let unfold = knob_fx(m, Knob::GatherUnfold).mul(gather);
    for &(bone, milli) in LOW {
        let hind = matches!(bone, b::THIGH_L | b::SHIN_L | b::THIGH_R | b::SHIN_R);
        let fold = if hind { Fx::ONE.sub(unfold) } else { Fx::ONE };
        pose.bone[bone].x = pose.bone[bone].x.add(turns(milli).mul(depth).mul(fold));
    }
    let drop = knob_fx(m, Knob::StalkDrop)
        .sub(knob_fx(m, Knob::GatherRise).mul(gather))
        .max(Fx::ZERO)
        .mul(depth);
    let beat = knob(m, Knob::GatherBeat).max(1) as i64;
    let at = Fx::from_raw((((m.beat as i64) * 65536 / beat) & 0xFFFF) as i32);
    let shuffle = knob_fx(m, Knob::GatherShuffle)
        .mul(gather)
        .mul(crate::fixed::sin_turns(at));
    pose.hips = pose
        .hips
        .sub(crate::math::V3::new(Fx::ZERO, drop, Fx::ZERO))
        .add(crate::math::V3::new(Fx::ZERO, Fx::ZERO, shuffle));
    // The neck draws back into an S: the root of it up, the head down on its
    // mark.
    let draw = knob_fx(m, Knob::GatherDraw).mul(gather);
    pose.bone[b::NECK1].x = pose.bone[b::NECK1].x.add(draw);
    pose.bone[b::NECK2].x = pose.bone[b::NECK2].x.sub(draw);
    // **The fan is the fin**: laid along the back as the body goes down, less
    // by how far it stands up out of the water ([`take::fin`]), and shivering
    // as it gathers.
    let fin = take::fin(m).min(Fx::ONE);
    let shiver = knob_fx(m, Knob::FinShiver)
        .mul(gather)
        .mul(crate::fixed::sin_turns(Fx::from_raw(
            (((m.beat as i64) * 65536 / knob(m, Knob::FinBeat).max(1) as i64) & 0xFFFF) as i32,
        )));
    pose.bone[b::FAN].x = pose.bone[b::FAN]
        .x
        .add(turns(FAN_FLAT).mul(depth).mul(Fx::ONE.sub(fin)))
        .add(shiver);
    pose
}

/// **What it looks like**: a walk when it moves, standing with its head low
/// when it works its loop and a little higher when it does not, and each move
/// wound up, struck and let go. `None` for what the shared poses (flinch,
/// topple, dead) answer.
fn pose(m: &Monster) -> Option<crate::beast::Pose> {
    let sp = m.sp();
    match m.doing {
        Doing::Prowl => {
            // How low the head is carried: the loop's walk, the creep and
            // the feed at the ground, the rush and the bluff up.
            let low = match take::posture(m) {
                Some(carry) => carry,
                None if at_its_loop(m) => Fx::ONE,
                None => crate::math::half(Fx::ONE),
            };
            // Worn down, its body sags and heaves. Not its head: hung lower it
            // came between the flank and a pair of fists, and the bare-handed
            // Novice lost a third of the hunts they had won.
            let stage = Fx::from_int(worn(m) as i32);
            let sag = stage.mul(knob_fx(m, Knob::WornSink));
            let depth = take::crouch(m);
            let gather = take::gather(m);
            if m.speed.abs().raw() <= 0 {
                let mut stand = hound::stand(&CUT, low);
                // A breath: the neck rises and falls a little; at the carcass
                // it is the tearing.
                let (swing, rate) = if take::feeding(m) { (60, 5) } else { (12, 1) };
                stand.bone[b::NECK1].x =
                    stand.bone[b::NECK1]
                        .x
                        .add(turns(swing).mul(crate::fixed::sin_turns(Fx::from_raw(
                            (m.beat as i32).wrapping_mul(rate),
                        ))));
                // And worn down, it heaves with it, and stands half sagged.
                stand.hips.y = stand.hips.y.sub(crate::math::half(sag));
                stand.bone[b::NECK1].x =
                    stand.bone[b::NECK1]
                        .x
                        .add(
                            stage
                                .mul(knob_fx(m, Knob::WornBreath))
                                .mul(crate::fixed::sin_turns(Fx::from_raw(
                                    (m.beat as i32).wrapping_mul(2),
                                ))),
                        );
                return Some(lower(m, stand, depth, gather));
            }
            let mut walk = hound::walk(&CUT, Fx::from_raw(m.stride as i32));
            walk.bone[b::NECK1].x = walk.bone[b::NECK1].x.add(turns(-60).mul(low));
            walk.bone[b::NECK2].x = walk.bone[b::NECK2].x.add(turns(-90).mul(low));
            // Worn down, it goes down on the bad foreleg once in a stride.
            let step = crate::fixed::sin_turns(Fx::from_raw(m.stride as i32)).max(Fx::ZERO);
            walk.hips.y = walk.hips.y.sub(sag.mul(step));
            Some(lower(m, walk, depth, gather))
        }
        Doing::Startup { kind, left }
        | Doing::Active { kind, left }
        | Doing::Recovery { kind, left } => {
            let a = sp.attack(kind);
            let (which, span) = match m.doing {
                Doing::Startup { .. } => (0, a.startup),
                Doing::Active { .. } => (1, a.active),
                _ => (2, a.recovery),
            };
            let done = if span == 0 {
                Fx::ONE
            } else {
                Fx::from_int(span.saturating_sub(left) as i32).div(Fx::from_int(span as i32))
            };
            let mut pose = hound::stand(&CUT, Fx::ZERO);
            for &(bone, wind, strike) in STRIKES[(kind as usize).min(MOVE_COUNT - 1)] {
                let (wind, strike) = (turns(wind), turns(strike));
                // Wound up through the startup, struck through the active,
                // let go through the recovery.
                let at = match which {
                    0 => wind.mul(done),
                    1 => wind.add(strike.sub(wind).mul(done)),
                    _ => strike.mul(Fx::ONE.sub(done)),
                };
                pose.bone[bone].x = pose.bone[bone].x.add(at);
            }
            Some(pose)
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------

pub static SPECIES: Species = Species {
    id: SpeciesId::BRACKENMAW,
    name: "Brackenmaw",
    bones: &BONES,
    mirror: &hound::MIRROR,
    neck: &hound::NECK_CHAIN,
    follows: &hound::FOLLOWS,
    parts: &PARTS,
    breakable: crate::beast::breakables(&PARTS),
    legs: &hound::LEGS,
    moves: &MOVES,
    clips: &CLIPS,
    stock: Stock {
        idle: 0,
        walk: 0,
        gallop: 0,
        flinch: 0,
        stumble: 0,
        topple: 0,
        dead: 0,
    },
    span: &[(0, 0)],
    rows: 0,
    row: |_| &[],
    own: OWN,
    tuned: &tuned::KNOBS,
    tuned_path: "crates/sim/src/species/brackenmaw/tuned.rs",
    pack: None,
    fight: &FIGHT,
};

/// A body against the solids, awake or on its loop, its own sight and its own
/// appetite.
pub static FIGHT: FightDecl = FightDecl {
    row: true,
    collides: true,
    perceives,
    frame: Some(frame),
    prowl_to: Some(prowl_to),
    pace: Some(pace),
    appetite: Some(appetite),
    commit: Some(commit),
    lob_height: Some(pounce_height),
    pulls_up: Some(pounce_stops),
    braced: Some(braced),
    struck: Some(struck),
    radius: Some(radius),
    clip: Some(pose),
    swims: Some(swims),
    ..FightDecl::PLAIN
};

/// **It swims** (the owner: animals can dive; nowhere is perfectly safe).
/// After a fighter it follows into any water; on its loop, stalking the herd
/// and going home it keeps out of the deep as a walker does, and gets out if
/// it finds itself there. Where it is is worked out from where it is.
fn swims(m: &Monster) -> crate::valley::roam::Swim {
    // Its height at the shoulders: the plates, as it is cut.
    let height = Fx::ratio(CUT.plates[0], 100);
    crate::valley::roam::Swim {
        draught: height.mul(knob_fx(m, Knob::Draught)),
        enters: !at_its_loop(m),
        pace: knob_fx(m, Knob::SwimPace),
    }
}

/// **Where the hunter stands, if it has just killed or is at its kill**: what
/// the herd's startle is from (`lakestilts::rules`), so it bolts away from the
/// hunter and not from whoever stands nearest.
pub fn killer_at(w: &World) -> Option<crate::math::V3> {
    w.monsters
        .iter()
        .flatten()
        .filter(|m| m.species == SpeciesId::BRACKENMAW && m.alive())
        .find_map(take::killer)
}

/// **Where the hunter is feeding**, dragging its kill or at it: the herd does
/// not go back to the body while it is there.
pub fn feeding_at(w: &World) -> Option<crate::math::V3> {
    w.monsters
        .iter()
        .flatten()
        .filter(|m| m.species == SpeciesId::BRACKENMAW && m.alive())
        .find_map(take::feeder)
}

/// **Does anybody see the take?** Every [`Knob::WitnessEvery`] frames, for a
/// hunter that is stalking and not yet seen: a fighter on their feet, within
/// [`Knob::WitnessRange`] of the hunter or the young, with either on their
/// screen (`aim::in_view`, from the look they are sending). Kept on the
/// hunter ([`take::witnessed_by`], and taken back at the next look that finds
/// nobody); the rush reads it.
pub fn witness(w: &mut World, looks: &[crate::input::Input; crate::state::MAX_PLAYERS]) {
    let present = w.present();
    let waiting =
        w.monsters.iter().flatten().any(|m| {
            m.species == SpeciesId::BRACKENMAW && m.alive() && take::waiting_for_witness(m)
        });
    if !waiting {
        return;
    }
    let every = w.monsters.iter().flatten().find_map(|m| {
        (m.species == SpeciesId::BRACKENMAW).then(|| knob(m, Knob::WitnessEvery).max(1))
    });
    if every.is_none_or(|e| w.frame % e as u32 != 0) {
        return;
    }
    let field = crate::stones::gather(&w.players);
    let ground = w.terrain();
    let scene = crate::aim::Scene {
        stones: &field,
        players: &w.players,
        effects: &w.effects,
        quarry: &w.monsters,
        critters: &w.critters,
        bred: Default::default(),
        arena: &ground,
    };
    let mut seen = [false; crate::monster::MAX_MONSTERS];
    let mut asked = [false; crate::monster::MAX_MONSTERS];
    for (slot, m) in w.monsters.iter().enumerate() {
        let Some(m) = m.as_ref().filter(|m| {
            m.species == SpeciesId::BRACKENMAW && m.alive() && take::waiting_for_witness(m)
        }) else {
            continue;
        };
        asked[slot] = true;
        let Some(young) = take::young_at(m, &w.critters) else {
            continue;
        };
        let reach = knob_fx(m, Knob::WitnessRange);
        let up = crate::math::V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO);
        let points = [m.pos.add(up), young.add(up)];
        seen[slot] = w.players[..present].iter().enumerate().any(|(who, p)| {
            p.health > 0
                && points.iter().any(|at| {
                    crate::math::wide_flat_dist(p.pos, *at).raw() <= reach.raw()
                        && crate::aim::in_view(
                            who,
                            looks[who],
                            *at,
                            crate::tuning::SCREEN_HALF_VIEW,
                            &scene,
                        )
                })
        });
    }
    for (slot, m) in w.monsters.iter_mut().enumerate() {
        if let Some(m) = m.as_mut().filter(|_| asked[slot]) {
            take::witnessed_by(m, seen[slot]);
        }
    }
}

/// **What a watcher would see it doing**, in the screen's words, while it
/// takes: `None` on its loop or in a fight.
pub fn looks(m: &Monster) -> Option<&'static str> {
    take::looks(m)
}

/// **What the place's herd is to make of the hunter**, from the hunter alone
/// (`lakestilts::rules` asks): nothing here is kept.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Standing {
    /// No Brackenmaw in the world: it fell and is gone, or never was.
    Absent,
    /// Alive and not resting: on its loop, in a take, in a fight, going home.
    Abroad,
    /// Alive, hurt, at its den, to be found ([`TakePhase::Rest`]).
    Resting,
    /// Dead and lying. `just` is the frame it was first found fallen, the one
    /// frame the herd asks who was there to see it.
    Fallen { just: bool },
}

/// **Where the hunter stands**, over every Brackenmaw in the world: abroad
/// wins over resting, which wins over fallen.
pub fn standing(w: &World) -> Standing {
    let mut out = Standing::Absent;
    for m in w
        .monsters
        .iter()
        .flatten()
        .filter(|m| m.species == SpeciesId::BRACKENMAW)
    {
        let this = if m.alive() {
            if take::phase(m) == take::REST {
                Standing::Resting
            } else {
                return Standing::Abroad;
            }
        } else if take::phase(m) == take::FALLEN {
            Standing::Fallen {
                just: clock(m) == 0,
            }
        } else {
            continue;
        };
        if matches!(out, Standing::Absent | Standing::Fallen { .. }) {
            out = this;
        }
    }
    out
}

/// **The plain line for a change in the hunter**, from the creature before a
/// frame and after it: what the play tool tells as `ev`, and what a HUD would
/// say. Nothing is kept for it; the change is the line, so it is said once.
pub fn said(before: &Monster, after: &Monster) -> Option<&'static str> {
    if before.species != SpeciesId::BRACKENMAW || after.species != SpeciesId::BRACKENMAW {
        return None;
    }
    if before.alive() && !after.alive() {
        return Some("the brackenmaw falls");
    }
    if after.alive() && take::phase(before) != take::HOME && take::phase(after) == take::HOME {
        return Some("the brackenmaw limps away to its den");
    }
    if worn(after) <= worn(before) {
        return None;
    }
    match worn(after) {
        Worn::Fresh => None,
        Worn::Hurt => Some("the brackenmaw staggers: it is bleeding now"),
        Worn::Badly => Some("the brackenmaw staggers: it is badly hurt, sagging as it stands"),
        Worn::Beaten => Some("the brackenmaw staggers: it is nearly done"),
    }
}

/// Where it is in the take, for whatever draws or tells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TakePhase {
    /// On its loop, or in a fight.
    None,
    Stalk,
    Rush,
    Strike,
    Drag,
    Feed,
    Bluff,
    /// Hurt, limping home by the way, leaving marks.
    Home,
    /// At its den, resting, alive, to be found.
    Rest,
    /// Dead, lying where it fell.
    Fallen,
}

/// **The phase of the take** the hunter is in.
pub fn take_phase(m: &Monster) -> TakePhase {
    match take::phase(m) {
        take::STALK => TakePhase::Stalk,
        take::RUSH => TakePhase::Rush,
        take::STRIKE => TakePhase::Strike,
        take::DRAG => TakePhase::Drag,
        take::FEED => TakePhase::Feed,
        take::BLUFF => TakePhase::Bluff,
        take::HOME => TakePhase::Home,
        take::REST => TakePhase::Rest,
        take::FALLEN => TakePhase::Fallen,
        _ => TakePhase::None,
    }
}

/// **Its hunt is off**, from whatever it was: home to its loop, to try again
/// after `retry` frames. What a test or a tool asks to have it calm.
pub fn call_off(m: &mut Monster, retry: i32) {
    take::call_off(m, retry);
}

/// **It is hurt and goes home**, from wherever it is, by
/// [`crate::underfall::WAY_HOME`]: what the frame hook does when it breaks
/// off ([`Knob::BreakOff`], [`Knob::LostFrames`]), asked for by a test or a
/// tool. The marks it leaves are the world's ([`crate::underfall::trail`]),
/// which the caller clears if it wants a fresh thread.
pub fn go_home(m: &mut Monster) {
    take::go_home(m);
}

/// **Is it resting at its den**, alive, to be found?
pub fn resting(m: &Monster) -> bool {
    at_its_loop(m) && take::phase(m) == take::REST
}

/// **Is it limping home**, hurt, from a fight?
pub fn going_home(m: &Monster) -> bool {
    at_its_loop(m) && take::phase(m) == take::HOME
}

/// **A fighter has it on their screen**, as the frame hook finds it: what a
/// test that is not about the watching asks, to have a stalk go on to its rush.
pub fn note_witness(m: &mut Monster) {
    take::pretend_witnessed(m);
}

/// Its first take is a while off ([`Knob::TakeFirst`]): set as it is put in
/// its den.
pub fn arm(m: &mut Monster) {
    take::arm(m);
}

/// **How far up the fan stands out of the water** (nought flat, one upright):
/// the fin that follows the creep and shivers as it gathers
/// ([`Knob::FinUp`], [`take::fin`]).
pub fn fin(m: &Monster) -> Fx {
    take::fin(m)
}

/// **What it stirs in the water** (nought to one) while it wades and moves,
/// `None` still or on dry ground: the cue for a ripple or a wake.
pub fn wake(m: &Monster) -> Option<Fx> {
    take::wake(m)
}

/// **The tip of the fan**, in the world: where the fin breaks the water, and
/// what a wake is drawn behind. From the posed skeleton.
pub fn fin_tip(m: &Monster) -> crate::math::V3 {
    let top = crate::math::V3::new(Fx::ZERO, Fx::ratio(CUT.fan, 100), Fx::ZERO);
    m.rig().part_to_world(p::FAN, top)
}

/// **How far gathered it is for the rush** (nought to one): what the tell has
/// done to its pose.
pub fn gathered(m: &Monster) -> Fx {
    take::gather(m)
}
