//! **The take** (`docs/world/creatures/brackenmaw.md`, C1; decision 0105): the
//! Brackenmaw takes a Lakestilt from the water while somebody watches, and the
//! herd reacts.
//!
//! It is the Brackenmaw's own life, one frame hook's worth ([`step`], called
//! from [`super::frame`] while it is on its loop), and it is *scripted* in the
//! one place the page says it is: the kill is the move calling the pack's hurt
//! on a chosen young. Every input to it is something a player can change:
//!
//! - **The stalk** ([`STALK`]): from its loop it goes at the chosen wader and
//!   *moves only while the sentinel's head is down*, stopping dead -- belly
//!   flat -- on the frame the head lifts. Its own approach brings every head up
//!   at [`Knob::TakeAlert`] (an alarm, not a bolt), and it waits for the herd
//!   to settle: it never takes into an Alert herd. It rushes on the sentinel's
//!   head-down with at least [`Knob::HeadLeft`] of it left.
//! - **The witness** ([`Knob::WitnessRange`]): the rush waits until a fighter
//!   has it, or the young, on their screen (`aim::in_view`, asked by the frame
//!   hook every [`Knob::WitnessEvery`] frames), then goes within
//!   [`Knob::WitnessWait`] of being at its stop and seen -- the sentinel's head
//!   or not. Looking away takes the sighting back. Unseen for
//!   [`Knob::WitnessCap`] it stops waiting and rushes as it always did, on the
//!   sentinel's next head-down.
//! - **Startled** (the herd bolts before the rush): the hunt is off. It holds,
//!   facing the nearest fighter, head up, for [`Knob::BluffFrames`] (the bluff);
//!   a fighter within its wary range wakes it to fight (the frame hook); if
//!   not, it goes back to the den hungry.
//! - **A dead sentinel**: no head to wait on, so it rushes at once from where
//!   it is -- upright, and with a longer tell and a longer recovery
//!   ([`Knob::ClumsyTell`], [`Knob::ClumsyRecover`]). Killed once it is within
//!   [`Knob::StalkStop`] of the young, the take stands as it was.
//! - **A jab** ([`JABS`]): at the strike, the adults within [`Knob::JabReach`]
//!   of it each take [`Knob::JabPercent`] of its health, read here, in its own
//!   hook, from the pack's positions; at most two. One and the Snap only
//!   hurts the young; two and it misses, staggers, and the take has failed.
//! - **The take** ([`RUSH`], [`STRIKE`]): the Snap, with the death declared at
//!   its first active frame by `pack::hurt`. The herd's startle is from the
//!   hunter ([`killer`]).
//! - **After** ([`DRAG`], [`FEED`]): it drags the kill toward its fern line,
//!   feeds ([`Knob::FeedFrames`]), then goes home leaving it lying
//!   ([`Knob::BodyLies`]); the herd, which has been kept from the body while
//!   the hunter was at it ([`feeder`]), comes back to mourn it.
//!
//! **Replayable.** The next take is [`Knob::TakeGap`] after one, or
//! [`Knob::TakeRetry`] after a hunt that was called off, counted only while the
//! herd is on its near rim and calm; the first is [`Knob::TakeFirst`] after the
//! place began (0 now), and **the hunter is put [`Knob::FirstOut`] from the
//! herd, already in its stalk with the alarm spent** (`underfall::stock`), so
//! the kill lands inside the first ten seconds, where a player coming down the
//! way sees it (blind testers leave the Lip by frame 900-1800).
//!
//! Its state is `Monster::own[3]` and the high half of `own[2]`; no position
//! is kept (the hunter's own is the body's; the target is a critter slot).

use super::{Knob, knob, knob_fx};
use crate::arena::Terrain;
use crate::critter::{Critters, flag, is};
use crate::fixed::Fx;
use crate::math::V3;
use crate::monster::{Doing, Herd, Monster};
use crate::pack::Pack;
use crate::species::SpeciesId;
use crate::species::lakestilts::{self, ADULT, YOUNG};

/// Not taking.
pub const NONE: i32 = 0;
/// Creeping at the chosen wader, a head-down at a time.
pub const STALK: i32 = 1;
/// The run at it.
pub const RUSH: i32 = 2;
/// The Snap, and what it did.
pub const STRIKE: i32 = 3;
/// Hauling the kill up toward its fern line.
pub const DRAG: i32 = 4;
/// At the kill, head down in it.
pub const FEED: i32 = 5;
/// A hunt called off by a startled herd: holding, facing the fighter.
pub const BLUFF: i32 = 6;
/// **Hurt, going home** by [`crate::underfall::WAY_HOME`], leaving its marks.
/// Not a take: it is what breaks one off, or a fight.
pub const HOME: i32 = 7;
/// **At its den, resting**, alive, to be found.
pub const REST: i32 = 8;
/// **Dead, lying where it fell**, for [`Knob::FallenLies`]: the word is
/// overwritten whole the first frame it is found dead, and the clock counts
/// the frames it has lain.
pub const FALLEN: i32 = 9;

const PHASE: i32 = 0xF;
const TARGET_AT: u32 = 4;
const ALERTED: i32 = 1 << 9;
const CLUMSY: i32 = 1 << 10;
const FROZEN: i32 = 1 << 11;
const APPLIED: i32 = 1 << 12;
const KILLED: i32 = 1 << 13;
const BUMPED: i32 = 1 << 14;
/// A fighter has it on their screen *now* (`Knob::WitnessRange`, as of the
/// frame hook's last look): lost the moment they look away, and the rush's own
/// short clock (`timer`) with it.
const WITNESSED: i32 = 1 << 15;
/// A test or a tool says the take is seen, whatever the frame hook finds
/// (`super::note_witness`).
const PRETEND: i32 = 1 << 18;
/// **The creep is spent**: it has gone [`Knob::CreepLen`] and lies flat, head
/// still down, for [`Knob::CreepRest`] before the next.
const CREPT: i32 = 1 << 19;
/// What the creep has done: the metres it has gone while the head is down (a
/// speed's own frames, [`CREEP_PER_METRE`] of them to a metre), or the frames
/// it has lain since it was spent. Eleven bits.
const CREEP_AT: u32 = 20;
const CREEP_MASK: i32 = 0x7FF;
/// A frame's speed, shifted down 14 bits, summed over a metre of ground:
/// `speed / 60` metres a frame is `speed * 4` of them, so 240 to the metre.
const CREEP_PER_METRE: i32 = 240;
const JABS: u32 = 16;
/// `Monster::own[1]` bit 20: its next take is the first, begun already under
/// way. Spent when that take starts (a jab's calm-health write also clears it,
/// and a jab is a take already begun).
const FIRST: i32 = 1 << 20;

/// What the frame hook lends the take: the herd's bodies and brain, where the
/// fighters stand, and the ground a kill is dragged over.
pub struct Ctx<'a> {
    pub critters: &'a mut Critters,
    pub pack: &'a mut Option<Pack>,
    pub players: &'a [Option<V3>; crate::state::MAX_PLAYERS],
    pub ground: Option<&'a Terrain>,
    pub trail: &'a mut crate::underfall::trail::Trail,
}

/// **A dead hunter's frame**: found dead, it becomes [`FALLEN`] with its clock
/// at nought; after that the clock counts, and this says `true` once it has
/// lain `lies` frames (never, if `lies` is nought) and the body is to go.
pub fn lie(m: &mut Monster, lies: i32) -> bool {
    if phase(m) != FALLEN {
        m.own[super::TAKE] = FALLEN;
        super::set_clock(m, 0);
        set_timer(m, 0);
        return false;
    }
    let lain = super::clock(m) + 1;
    super::set_clock(m, lain);
    lies > 0 && lain >= lies
}

pub fn phase(m: &Monster) -> i32 {
    m.own[super::TAKE] & PHASE
}

fn has(m: &Monster, f: i32) -> bool {
    m.own[super::TAKE] & f != 0
}

fn set_flag(m: &mut Monster, f: i32, on: bool) {
    if on {
        m.own[super::TAKE] |= f;
    } else {
        m.own[super::TAKE] &= !f;
    }
}

fn target(m: &Monster) -> usize {
    ((m.own[super::TAKE] >> TARGET_AT) & 31) as usize
}

fn jabs(m: &Monster) -> i32 {
    (m.own[super::TAKE] >> JABS) & 3
}

fn go(m: &mut Monster, phase: i32) {
    m.own[super::TAKE] =
        (m.own[super::TAKE] & !(PHASE | FROZEN | CREPT | (CREEP_MASK << CREEP_AT))) | phase;
    super::set_clock(m, 0);
}

fn creeped(m: &Monster) -> i32 {
    (m.own[super::TAKE] >> CREEP_AT) & CREEP_MASK
}

fn set_creeped(m: &mut Monster, v: i32) {
    m.own[super::TAKE] =
        (m.own[super::TAKE] & !(CREEP_MASK << CREEP_AT)) | (v.clamp(0, CREEP_MASK) << CREEP_AT);
}

fn timer(m: &Monster) -> i32 {
    (m.own[super::CLOCKS] >> 16) & 0xFFFF
}

fn set_timer(m: &mut Monster, frames: i32) {
    m.own[super::CLOCKS] = (m.own[super::CLOCKS] & 0xFFFF) | (frames.clamp(0, 0xFFFF) << 16);
}

/// **Its first take is a while off**: set as it is put in its den.
///
/// **When it is put out on the shore** ([`Knob::FirstOut`] over nought) its
/// first stalk is one it has already begun: the herd's heads were brought up
/// and settled before anybody came, so the first stalk does not wait out its
/// own alarm ([`FIRST`]). Later takes begin from the loop and do.
pub fn arm(m: &mut Monster) {
    let first = knob(m, Knob::TakeFirst);
    set_timer(m, first);
    if knob(m, Knob::FirstOut) > 0 {
        m.own[super::WAYPOINTS] |= FIRST;
    }
}

/// The hunt is off, from whatever it was: home to the den, hungry, to try
/// again after `retry`.
pub fn call_off(m: &mut Monster, retry: i32) {
    m.own[super::TAKE] = 0;
    super::set_clock(m, 0);
    super::set_waypoint(m, 0);
    set_timer(m, retry);
}

/// **A hurt hunter goes home**: off its fight (or its take), by the way home
/// from the nearest of its points ([`crate::underfall::WAY_HOME`]), calm at the
/// health it has so that only a new blow wakes it on the way.
pub fn go_home(m: &mut Monster) {
    m.own[super::AWAKE] = 0;
    m.own[super::TAKE] = 0;
    m.brain.grace = 0;
    m.doing = Doing::Prowl;
    let at = m.pos;
    let near = (0..crate::underfall::WAY_HOME.len() as i32)
        .min_by_key(|i| flat(way(*i), at).raw())
        .unwrap_or(0);
    super::set_waypoint(m, near);
    super::set_calm_health(m, m.health);
    go(m, HOME);
}

/// Point `i` of the way home, in the world.
fn way(i: i32) -> V3 {
    let (hx, hz) = crate::underfall::HERD_HOME;
    let (dx, dz) =
        crate::underfall::WAY_HOME[(i.max(0) as usize).min(crate::underfall::WAY_HOME.len() - 1)];
    V3::new(Fx::from_int(hx + dx), Fx::ZERO, Fx::from_int(hz + dz))
}

/// **A frame of the way home**: leave a mark every [`Knob::MarkEvery`] metres,
/// turn on to the next point when it is at this one, and rest at the last
/// (the den), or wherever it has got to when the way has taken too long.
fn home(m: &mut Monster, c: &mut Ctx) -> bool {
    let at = way(super::waypoint_of(m));
    m.brain.seen = at;
    let walked = super::clock(m) + 1;
    super::set_clock(m, walked);
    let every = knob_fx(m, Knob::MarkEvery);
    if c.trail
        .last()
        .is_none_or(|l| flat(l, m.pos).raw() >= every.raw())
    {
        let wide = knob_fx(m, Knob::MarkSize);
        // Blood, then the furrow of the withered leg.
        let (kind, size) = if c.trail.count() % 2 == 0 {
            (crate::underfall::trail::Kind::Blood, wide)
        } else {
            (crate::underfall::trail::Kind::Drag, wide.add(wide))
        };
        c.trail.lay(kind, m.pos, m.yaw, size);
    }
    if flat(m.pos, at).raw() <= knob_fx(m, Knob::LoopArrive).raw() {
        let next = super::waypoint_of(m) + 1;
        if next >= crate::underfall::WAY_HOME.len() as i32 {
            go(m, REST);
        } else {
            super::set_waypoint(m, next);
        }
    } else if walked > knob(m, Knob::StalkLimit) {
        go(m, REST);
    }
    true
}

/// **At its den, resting**: still, down, and nothing to do until somebody
/// comes ([`Knob::RestWake`], or a blow: the frame hook).
fn rest(m: &mut Monster) -> bool {
    m.brain.seen = m.pos;
    let rested = (super::clock(m) + 1).min(0xFFFF);
    super::set_clock(m, rested);
    true
}

/// Is any of them at its kill, needing the ground under it?
pub fn needs_ground(herd: &Herd) -> bool {
    herd.iter()
        .flatten()
        .any(|m| m.species == SpeciesId::BRACKENMAW && matches!(phase(m), DRAG | FEED))
}

/// **Where it is going**, if the take has it somewhere other than its loop.
pub fn goal(m: &Monster) -> Option<V3> {
    match phase(m) {
        STALK => {
            // Short of the young by the creep's stop, on the line from where
            // it stands.
            let stop = knob_fx(m, Knob::StalkStop).sub(Fx::ONE).max(Fx::ZERO);
            let to = m.pos.sub(m.brain.seen);
            let flat = V3::new(to.x, Fx::ZERO, to.z);
            if flat.flat_len().raw() <= stop.raw() {
                return Some(m.pos);
            }
            Some(m.brain.seen.add(flat.normalized().scale(stop)))
        }
        RUSH => Some(m.brain.seen),
        DRAG => Some(super::waypoint(super::waypoint_of(m))),
        HOME => Some(way(super::waypoint_of(m))),
        _ => None,
    }
}

/// **Its pace** in the take's phases (a multiple of its gallop).
pub fn pace(m: &Monster) -> Option<Fx> {
    match phase(m) {
        STALK if has(m, FROZEN) => Some(Fx::ZERO),
        STALK => Some(knob_fx(m, Knob::StalkPace)),
        RUSH => Some(knob_fx(m, Knob::RushPace)),
        // The Snap's own advance is its own.
        STRIKE => Some(Fx::ONE),
        DRAG => Some(knob_fx(m, Knob::DragPace)),
        HOME => Some(knob_fx(m, Knob::HomePace)),
        FEED | BLUFF | REST => Some(Fx::ZERO),
        _ => None,
    }
}

/// **How low it carries its head** in the take's phases: flat to the ground
/// frozen and at the carcass, level creeping, up in the rush and the bluff.
pub fn posture(m: &Monster) -> Option<Fx> {
    match phase(m) {
        STALK if has(m, FROZEN) => Some(knob_fx(m, Knob::FlatNeck)),
        STALK | DRAG | HOME => Some(Fx::ONE),
        FEED | REST => Some(knob_fx(m, Knob::FlatNeck)),
        RUSH | BLUFF => Some(Fx::ZERO),
        _ => None,
    }
}

/// **How far down it is**: nought on its feet, one with its belly to the
/// ground. It goes down over [`Knob::Settle`] frames as the stalk begins and
/// comes up over as many as the rush begins; the rest of the take is on its
/// feet (the feed is its own pose).
pub fn crouch(m: &Monster) -> Fx {
    let settle = knob(m, Knob::Settle).max(1);
    let share = |frames: i32| Fx::from_int(frames.min(settle)).div(Fx::from_int(settle));
    match phase(m) {
        STALK => share(super::clock(m)),
        RUSH => Fx::ONE.sub(share(super::clock(m))),
        REST => share(super::clock(m)),
        _ => Fx::ZERO,
    }
}

/// **How far gathered it is**: nought to one. Seen at its stop, it coils over
/// [`Knob::WitnessWait`] -- the wait the witness gate keeps is the tell -- off
/// the witness timer the rush already counts, so it is in the snapshot; and
/// the rush that follows lets it go over [`Knob::Settle`] as it rises, so the
/// pose does not jump.
pub fn gather(m: &Monster) -> Fx {
    let share = |num: i32, den: i32| Fx::from_int(num.clamp(0, den)).div(Fx::from_int(den));
    match phase(m) {
        STALK if has(m, WITNESSED) || has(m, PRETEND) => {
            share(timer(m), knob(m, Knob::WitnessWait).max(1))
        }
        RUSH => Fx::ONE.sub(share(super::clock(m), knob(m, Knob::Settle).max(1))),
        _ => Fx::ZERO,
    }
}

/// **How far up the fan stands out of the water**: nought flat along the back,
/// one upright. Stalking, it comes up with the creep and goes down with the
/// stillness -- off the speed the body already has, so it is a pulse in the
/// water and nothing is kept for it -- and is up whatever the speed once seen
/// at its stop, over the gather ([`gather`]); as the rush begins it falls
/// with the coil. Nought in every other phase: the fan is on its back when it
/// is down in the water, and upright when it stands ([`super::lower`]).
pub fn fin(m: &Monster) -> Fx {
    let up = knob_fx(m, Knob::FinUp);
    match phase(m) {
        STALK => {
            let full = knob_fx(m, Knob::FinSpeed);
            let moving = if has(m, FROZEN) {
                Fx::ZERO
            } else {
                m.speed.abs().div(full).min(Fx::ONE)
            };
            moving.max(gather(m)).mul(up)
        }
        RUSH => gather(m).mul(gather(m)).mul(up),
        _ => Fx::ZERO,
    }
}

/// **What it stirs in the water**: how hard it is going through it (nought to
/// one), while it wades and moves -- stalking, rushing, or limping home --
/// and `None` while it is still or on dry ground. What the Look lead draws a
/// ripple or a wake from, with the fin's place ([`super::fin_tip`]).
pub fn wake(m: &Monster) -> Option<Fx> {
    let wading = m.pos.y.raw() < Fx::from_int(crate::underfall::SURFACE).raw();
    let going = matches!(phase(m), STALK | RUSH | HOME);
    if !wading || !going {
        return None;
    }
    // A body that has all but stopped stirs nothing.
    if m.speed.abs().raw() <= knob_fx(m, Knob::WakeFloor).raw() {
        return None;
    }
    Some(m.speed.abs().div(m.sp().gallop().max(Fx::ONE)).min(Fx::ONE))
}

/// Is it stalking, with nobody having seen it yet: the frame hook asks.
pub fn waiting_for_witness(m: &Monster) -> bool {
    phase(m) == STALK
}

/// Where the young it stalks is.
pub fn young_at(m: &Monster, critters: &Critters) -> Option<V3> {
    critters.get(target(m)).filter(|c| c.alive()).map(|c| c.pos)
}

/// A fighter has seen the take: the rush may come within
/// [`Knob::WitnessWait`].
pub fn witnessed_by(m: &mut Monster, seen: bool) {
    if phase(m) != STALK {
        return;
    }
    if !seen {
        set_flag(m, WITNESSED, false);
        if !has(m, PRETEND) {
            set_timer(m, 0);
        }
    } else {
        set_flag(m, WITNESSED, true);
    }
}

/// Say it is seen, for a test or a tool: the frame hook's look does not
/// take it back.
pub fn pretend_witnessed(m: &mut Monster) {
    set_flag(m, PRETEND, true);
}

/// Is it at its kill, head down in it?
pub fn feeding(m: &Monster) -> bool {
    phase(m) == FEED
}

/// **What a watcher would see it doing**, in the words of the screen: the
/// pose and the pace and nothing of what is behind them.
pub fn looks(m: &Monster) -> Option<&'static str> {
    Some(match phase(m) {
        STALK if has(m, FROZEN) => "frozen flat",
        STALK => "stalking low",
        RUSH => "rushing",
        DRAG => "dragging its kill",
        FEED => "feeding",
        BLUFF => "head up, facing you",
        HOME => "limping away, bleeding",
        REST => "lying still, flank heaving",
        _ => return None,
    })
}

/// Where the hunter stands, if it has just killed or is at its kill.
pub fn killer(m: &Monster) -> Option<V3> {
    let at_kill = match phase(m) {
        STRIKE => has(m, KILLED),
        DRAG | FEED => true,
        _ => false,
    };
    at_kill.then_some(m.pos)
}

/// Where the hunter is, if it is dragging its kill or at it.
pub fn feeder(m: &Monster) -> Option<V3> {
    matches!(phase(m), DRAG | FEED).then_some(m.pos)
}

fn flat(a: V3, b: V3) -> Fx {
    crate::math::wide_flat_dist(a, b)
}

/// **The wader it chooses**: the nearest young that lives; failing one, the
/// nearest adult that is not the sentinel.
fn choose(critters: &Critters, from: V3) -> Option<usize> {
    let nearest = |kind: u8| {
        critters
            .iter()
            .enumerate()
            .filter(|(_, c)| c.alive() && c.kind == kind && !c.has(flag::LEADER))
            .min_by_key(|(_, c)| flat(c.pos, from).raw())
            .map(|(i, _)| i)
    };
    nearest(YOUNG).or_else(|| nearest(ADULT))
}

/// **A frame of the take.** True when the take has the hunter this frame (it
/// is not on its loop); false when it is.
pub fn step(m: &mut Monster, c: &mut Ctx) -> bool {
    // Hurt and going home, or home: neither needs the herd.
    match phase(m) {
        HOME => return home(m, c),
        REST => return rest(m),
        _ => {}
    }
    let Some(pack) = c
        .pack
        .as_ref()
        .filter(|p| p.species == SpeciesId::LAKESTILTS)
    else {
        // **The herd is out in the Meadow** (`crate::meadow`, decision 0007):
        // there is nothing in the world to stalk, and a hunt that was on is
        // off. The timer does not run while there is no herd to take from.
        if phase(m) != NONE {
            call_off(m, knob(m, Knob::TakeRetry));
        }
        return false;
    };
    let mood = lakestilts::mood(pack);
    let rim = lakestilts::at_rim(pack);
    match phase(m) {
        NONE => {
            m.own[super::TAKE] = 0;
            let calm = matches!(mood, lakestilts::Mood::Calm | lakestilts::Mood::Uneasy);
            if !(calm && rim) {
                return false;
            }
            let left = timer(m);
            if left > 0 {
                set_timer(m, left - 1);
                return false;
            }
            let Some(t) = choose(c.critters, m.pos) else {
                return false;
            };
            m.own[super::TAKE] = STALK | ((t as i32) << TARGET_AT);
            if m.own[super::WAYPOINTS] & FIRST != 0 {
                m.own[super::WAYPOINTS] &= !FIRST;
                set_flag(m, ALERTED, true);
            }
            super::set_clock(m, 0);
            m.brain.seen = c.critters[t].pos;
            true
        }
        STALK => stalk(m, c),
        RUSH => rush(m, c),
        STRIKE => strike(m, c),
        DRAG => drag(m, c),
        FEED => feed(m, c),
        _ => bluff(m, c),
    }
}

fn live_target(m: &Monster, critters: &Critters) -> Option<usize> {
    let t = target(m);
    critters.get(t).filter(|c| c.alive()).map(|_| t)
}

fn stalk(m: &mut Monster, c: &mut Ctx) -> bool {
    let Some(t) = live_target(m, c.critters) else {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    };
    let Some(pack) = c.pack.as_mut() else {
        return false;
    };
    let tp = c.critters[t].pos;
    m.brain.seen = tp;
    let waited = super::clock(m) + 1;
    super::set_clock(m, waited);
    if waited > knob(m, Knob::StalkLimit) {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    }
    // The herd has bolted before the rush: the hunt is off.
    if lakestilts::bolting(pack) {
        go(m, BLUFF);
        return true;
    }
    // **It waits for a witness** while somebody is in the place: no rush
    // until a fighter has had it on their screen, then within
    // `Knob::WitnessWait` -- not before: that wait is the gather
    // ([`gather`]), the tell -- on the sentinel's next head-down, or
    // `Knob::WitnessHold` later whatever the head does; or, unseen, once the
    // stalk has gone on `Knob::WitnessCap`.
    let watched = c.players.iter().any(Option::is_some);
    let seen = has(m, WITNESSED) || has(m, PRETEND);
    let unwatched = watched && !seen && waited < knob(m, Knob::WitnessCap);
    let sentinel = lakestilts::sentinel(c.critters);
    let dist = flat(m.pos, tp);
    // Counted from when it is at its stop with somebody having seen it: it
    // has crept the whole way, and now it gathers ([`gather`]); `ready` when
    // that is done, `hurry` when it has waited on the head long enough.
    let (ready, hurry) = if seen {
        let since = timer(m) + (dist.raw() <= knob_fx(m, Knob::StalkStop).raw()) as i32;
        set_timer(m, since);
        let wait = knob(m, Knob::WitnessWait);
        (since > wait, since > wait + knob(m, Knob::WitnessHold))
    } else {
        // Unseen to the cap: the gate opens, and the rush is the ordinary
        // one, on the sentinel's next head-down.
        (false, false)
    };
    let stop = knob_fx(m, Knob::StalkStop);
    // Its own approach brings every head up, once.
    if !has(m, ALERTED) {
        let reach = knob_fx(m, Knob::TakeAlert);
        let near = c
            .critters
            .iter()
            .any(|a| a.alive() && a.kind == ADULT && flat(a.pos, m.pos).raw() <= reach.raw());
        if near {
            set_flag(m, ALERTED, true);
            lakestilts::alarm(c.critters, pack, m.pos);
        }
    }
    let alert = lakestilts::mood(pack) == lakestilts::Mood::Alert;
    if hurry {
        // Seen long enough, or never: it goes, clumsily from afar.
        set_flag(m, CLUMSY, dist.raw() > stop.raw());
        go(m, RUSH);
        return true;
    }
    let Some(s) = sentinel else {
        if unwatched {
            set_flag(m, FROZEN, true);
            return true;
        }
        if seen && !ready {
            // Seen: it goes when the gather is done and not before, and
            // creeps in until then.
            set_flag(m, FROZEN, dist.raw() <= stop.raw());
            return true;
        }
        // No head to wait on: at once, and clumsy unless it was already close.
        set_flag(m, CLUMSY, dist.raw() > stop.raw());
        go(m, RUSH);
        return true;
    };
    let head = &c.critters[s];
    let down = lakestilts::head_is_down(head) && !alert;
    if !unwatched
        && (!seen || ready)
        && down
        && dist.raw() <= stop.raw()
        && head.timer as i32 >= knob(m, Knob::HeadLeft)
    {
        go(m, RUSH);
        return true;
    }
    // **Moving only while the lookout's head is down, in creeps**: a few
    // metres, then flat and still ([`Knob::CreepRest`]) with the head down
    // still, then another; the head up and it is flat at once, and the next
    // head-down is a whole creep again.
    let mut frozen = !down || dist.raw() <= stop.raw();
    if !down {
        set_flag(m, CREPT, false);
        set_creeped(m, 0);
    } else if !frozen && has(m, CREPT) {
        let lain = creeped(m) + 1;
        if lain >= knob(m, Knob::CreepRest) {
            set_flag(m, CREPT, false);
            set_creeped(m, 0);
        } else {
            set_creeped(m, lain);
        }
        frozen = true;
    } else if !frozen {
        let gone = creeped(m) + (m.speed.abs().raw() >> 14);
        let len = (knob_fx(m, Knob::CreepLen).raw() as i64 * CREEP_PER_METRE as i64) >> 16;
        if gone as i64 >= len {
            set_flag(m, CREPT, true);
            set_creeped(m, 0);
        } else {
            set_creeped(m, gone);
        }
    }
    set_flag(m, FROZEN, frozen);
    true
}

fn rush(m: &mut Monster, c: &mut Ctx) -> bool {
    let Some(t) = live_target(m, c.critters) else {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    };
    m.brain.seen = c.critters[t].pos;
    let ran = super::clock(m) + 1;
    super::set_clock(m, ran);
    if ran > 900 {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    }
    if flat(m.pos, c.critters[t].pos).raw() > knob_fx(m, Knob::RushRange).raw() {
        return true;
    }
    // The adults at the strike: each one jab, at most two, read off the pack's
    // own positions and taken from its own health.
    let reach = knob_fx(m, Knob::JabReach);
    let near = c
        .critters
        .iter()
        .filter(|a| a.alive() && a.kind == ADULT && flat(a.pos, m.pos).raw() <= reach.raw())
        .count()
        .min(2) as i32;
    if near > 0 {
        let lost = m.sp().health() * knob(m, Knob::JabPercent) / 100 * near;
        m.health = (m.health - lost).max(1);
        let calm = super::calm_health(m) - lost;
        super::set_calm_health(m, calm);
    }
    let attack = m.sp().attack(super::SNAP);
    let tell = if has(m, CLUMSY) {
        knob(m, Knob::ClumsyTell) as u16
    } else {
        0
    };
    m.doing = Doing::Startup {
        kind: super::SNAP,
        left: attack.startup.saturating_add(tell),
    };
    m.hit_used = false;
    m.own[super::TAKE] =
        (m.own[super::TAKE] & !(3 << JABS | APPLIED | KILLED | BUMPED | FROZEN)) | (near << JABS);
    go(m, STRIKE);
    true
}

fn strike(m: &mut Monster, c: &mut Ctx) -> bool {
    let t = target(m);
    let ran = super::clock(m) + 1;
    super::set_clock(m, ran);
    match m.doing {
        Doing::Active { .. } if !has(m, APPLIED) => {
            set_flag(m, APPLIED, true);
            if c.critters.get(t).is_some_and(|y| y.alive()) {
                let there =
                    flat(m.pos, c.critters[t].pos).raw() <= knob_fx(m, Knob::SnapReach).raw();
                let dir = c.critters[t].pos.sub(m.pos).normalized();
                match (jabs(m), there) {
                    (0, true) => {
                        crate::pack::hurt(
                            c.pack,
                            c.critters,
                            t,
                            30000,
                            dir,
                            Fx::ZERO,
                            Fx::ZERO,
                            crate::pack::By::NOBODY,
                        );
                        set_flag(m, KILLED, true);
                    }
                    // One jab and the Snap ends short: it is hurt and lives.
                    (1, true) => {
                        let hurt = (c.critters[t].health as i32 * 2 / 3).max(1);
                        crate::pack::hurt(
                            c.pack,
                            c.critters,
                            t,
                            hurt,
                            dir,
                            Fx::ZERO,
                            Fx::ZERO,
                            crate::pack::By::NOBODY,
                        );
                    }
                    _ => {}
                }
            }
        }
        Doing::Recovery { kind, left } if !has(m, BUMPED) => {
            set_flag(m, BUMPED, true);
            let mut more = 0;
            if has(m, CLUMSY) {
                more += knob(m, Knob::ClumsyRecover);
            }
            if jabs(m) >= 2 {
                more += knob(m, Knob::JabStagger);
            }
            m.doing = Doing::Recovery {
                kind,
                left: left.saturating_add(more as u16),
            };
        }
        Doing::Prowl => {
            if has(m, KILLED) && c.critters.get(t).is_some_and(|y| y.state == is::DEAD) {
                // Up the fern line, to the nearest of its waypoints.
                let wp = (1..super::waypoints())
                    .min_by_key(|i| flat(super::waypoint(*i), m.pos).raw())
                    .unwrap_or(1);
                super::set_waypoint(m, wp);
                go(m, DRAG);
                return true;
            }
            // The take failed. Wary at a fighter that is near, else home.
            let wake = knob_fx(m, Knob::WakeRange);
            let near = c
                .players
                .iter()
                .flatten()
                .any(|at| flat(*at, m.pos).raw() <= wake.add(wake).raw());
            call_off(m, knob(m, Knob::TakeRetry));
            if near {
                m.own[super::AWAKE] = 1;
                m.brain.grace = m.sp().hunt_grace();
            }
            return false;
        }
        _ => {}
    }
    if ran > 600 {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    }
    true
}

/// Hold the kill in its mouth: ahead of the chest, on the ground.
fn carry(m: &Monster, c: &mut Ctx) {
    let Some(body) = c
        .critters
        .get_mut(target(m))
        .filter(|b| b.state == is::DEAD)
    else {
        return;
    };
    let ahead = V3::from_turns(m.yaw).scale(knob_fx(m, Knob::MouthAhead));
    let at = m.pos.add(ahead);
    let y = c.ground.map_or(m.pos.y, |g| {
        // Asked from the floor, or on an upper land (`atlas::Upper`)
        // from where it stands.
        let from = if g.on_upper(m.pos) { m.pos.y } else { Fx::ZERO };
        g.ground_under(V3::new(at.x, from, at.z))
    });
    body.pos = V3::new(at.x, y, at.z);
    body.vel = V3::ZERO;
    // It does not fade while it is eaten.
    body.timer = body.timer.max(600);
    let at = body.pos;
    if let Some(pack) = c.pack.as_mut() {
        lakestilts::note_body_at(pack, at);
    }
}

fn drag(m: &mut Monster, c: &mut Ctx) -> bool {
    carry(m, c);
    m.brain.seen = super::waypoint(super::waypoint_of(m));
    let dragged = super::clock(m) + 1;
    super::set_clock(m, dragged);
    let arrived = flat(m.pos, m.brain.seen).raw() <= knob_fx(m, Knob::LoopArrive).raw();
    if dragged >= knob(m, Knob::DragFrames) || arrived {
        go(m, FEED);
    }
    true
}

fn feed(m: &mut Monster, c: &mut Ctx) -> bool {
    carry(m, c);
    let fed = super::clock(m) + 1;
    super::set_clock(m, fed);
    if fed < knob(m, Knob::FeedFrames) {
        return true;
    }
    // Done: it leaves the kill lying, and goes home fed.
    let lies = knob(m, Knob::BodyLies).clamp(0, 0xFFFF) as u16;
    if let Some(body) = c
        .critters
        .get_mut(target(m))
        .filter(|b| b.state == is::DEAD)
    {
        crate::critter::leave_lying(body, lies);
    }
    let gap = knob(m, Knob::TakeGap);
    call_off(m, gap);
    false
}

fn bluff(m: &mut Monster, c: &mut Ctx) -> bool {
    // Facing the nearest fighter, head up, for a while.
    let nearest = c
        .players
        .iter()
        .flatten()
        .min_by_key(|at| flat(**at, m.pos).raw());
    if let Some(at) = nearest {
        m.brain.seen = *at;
    }
    let held = super::clock(m) + 1;
    super::set_clock(m, held);
    if held >= knob(m, Knob::BluffFrames) {
        call_off(m, knob(m, Knob::TakeRetry));
        return false;
    }
    true
}
