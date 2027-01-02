//! What the Siegeshell does to the valley, its riders and the wall, run once a
//! frame from its `FightDecl::frame` hook -- and the hooks the shared machinery
//! calls it by when a blow lands on it.
//!
//! **The walk** is here: it holds its body still against the shared walk
//! (`rooted`, as the Pair and the Veilstalker do) and moves it itself, at the
//! pace [`gait::pace`] gives, toward the siege line; the stride advances with
//! the ground covered, and a stride that crosses a tripod's landing phase is
//! **a footfall** -- the pads come down, and a shockwave ring sweeps out from
//! each of the three feet over the next dozen frames.
//!
//! **Its health is its anchors** ([`struck`]): no blow on the shell, the legs
//! or the head takes any (the hit is refunded, after the strain it buys), and
//! the health that remains is always the share of the three anchors' health
//! still standing, so the strain thresholds fall as the anchors go and the
//! last anchor's break is its death. Ankles and anchors keep their own health
//! in `Monster::breaks`; a broken ankle's goes on below zero, and every
//! `BuckleHealth` of it there is a buckle.
//!
//! The four words on its body (`Monster::own`, [`body`]) are what the hooks
//! without a world read: the stumble's side, the open anchor, the legs'
//! channel and its aim. Everything else is the lore's ([`word`]).

use super::gait;
use super::{
    ANCHOR_COUNT, FOOTFALL, Knob, LEG_COUNT, PAD0, PART_COUNT, SPECIES, anchor_of, anchor_part,
    ankle_of, ankle_part, leg_side, thigh_part, tripod,
};
use crate::DT;
use crate::fixed::Fx;
use crate::hazard::{HazardDecl, reach};
use crate::lore::{self, Layout};
use crate::math::{self, V3};
use crate::monster::{Doing, Monster};
use crate::objective::ObjectiveDecl;
use crate::sign::{Says, Sign, Signs};
use crate::species::{FightDecl, SpeciesId};
use crate::state::{self, Hit, MAX_PLAYERS, QUARRY, World};

// ---------------------------------------------------------------------------
// The floor's kinds, and the wall
// ---------------------------------------------------------------------------

/// A vent's grate between blasts: drawn, and nothing else.
pub const GRATE: u8 = 0;
/// A vent blowing: scalds and lifts whoever stands in its column.
pub const BLAST: u8 = 1;
/// The gate's rubble, after the first breach: a solid in the valley's end.
pub const RUBBLE: u8 = 2;

pub const HAZARDS: [HazardDecl; 3] = [
    HazardDecl::disc("grate").reaching(reach::FIGHTERS),
    HazardDecl::disc("vent").reaching(reach::FIGHTERS),
    HazardDecl::disc("rubble").solid(crate::arena::Material::Rock),
];

/// The town wall, at the valley's end: the hunt is lost when it falls.
pub const WALL: usize = 0;

pub const OBJECTIVES: [ObjectiveDecl; 1] = [ObjectiveDecl::wall("the wall", 0)];

// ---------------------------------------------------------------------------
// Its state
// ---------------------------------------------------------------------------

/// Its own words in the hunt's lore.
pub mod word {
    use crate::lore::per_fighter;

    /// Bits: [`super::flag`].
    pub const FLAGS: usize = 0;
    /// The last footfall: frames since it (low half) and which tripod (bit
    /// 16). The fighters its ring has struck are [`RING_STRUCK`].
    pub const RING: usize = 1;
    /// The siege: beams fired (low byte).
    pub const SIEGE: usize = 2;
    /// Each leg's stamp lockout, two legs a word (low half, high half).
    pub const STAMP_LOCK0: usize = 3;
    /// Frames each fighter has clung to one ankle (a half each), and which
    /// ankle each clings to (a nibble each, plus one) in the words after.
    ///
    /// **Every per-fighter field is a run as long as the seats need**
    /// (`lore::per_fighter`), read with `Lore::field`. They were one word
    /// each while there were two fighters, read as "fighter nought low,
    /// anybody else high" -- so with four, fighters one, two and three were
    /// one counter, and the ring's and the legs' struck bits had room for
    /// two.
    pub const CLING: usize = 6;
    pub const CLING_AT: usize = CLING + per_fighter(16);
    /// Frames each fighter has stood under the belly (a half each).
    pub const ROOST: usize = CLING_AT + per_fighter(4);
    /// Frames each fighter has straggled behind the tail (a half each).
    pub const STRAGGLE: usize = ROOST + per_fighter(16);
    /// The brood's clock: frames since the last parasite crawled out.
    pub const BROOD: usize = STRAGGLE + per_fighter(16);
    /// The legs' channel's pause after a move, and the frame the body's last
    /// active window ended (for the channel gap).
    pub const LEG_REST: usize = BROOD + 1;
    pub const BODY_ENDED: usize = LEG_REST + 1;
    /// The body move under way: the fighters it has struck (a bit each).
    pub const BODY_STRUCK: usize = BODY_ENDED + 1;
    /// The footfall's ring: the fighters it has struck (a bit each).
    pub const RING_STRUCK: usize = BODY_STRUCK + per_fighter(1);
    /// The legs' move under way: the fighters it has struck (a bit each).
    pub const LEG_STRUCK: usize = RING_STRUCK + per_fighter(1);
    /// The vents' clocks: where each grate is in its cycle (a half each).
    pub const VENT0: usize = LEG_STRUCK + per_fighter(1);
}

/// The bits of [`word::FLAGS`].
pub mod flag {
    /// The round has been set up: the anchors' health, the vents, the brood.
    pub const SET_UP: u32 = 1;
    /// The gate is down: the first breach.
    pub const GATE_DOWN: u32 = 1 << 1;
}

/// Its four words on the body (`Monster::own`): what the hit path and the
/// rig read without a world.
pub mod body {
    use crate::monster::Monster;

    /// The stumble's side (bits 0-1: 0 none, 1 left, 2 right), the open
    /// anchor plus one (bits 2-3), a stumble begun and not yet looked at by
    /// the frame (bit 4), halted at the siege line (bit 5), an anchor broken
    /// and not yet looked at (bit 6).
    pub const FLAGS: usize = 0;
    /// The legs' channel: see [`super::leg`].
    pub const LEG: usize = 1;
    /// Where the legs' move is aimed, in centimetres (`lore::halves`).
    pub const LEG_AIM: usize = 2;
    /// What the frame tells its parasites: bit 0, the pack is called down.
    /// Bits 8 up: frames before a buckle can put it down again
    /// (`StumbleRest`), counted down by the frame.
    pub const PACK: usize = 3;
    pub const REST_SHIFT: u32 = 8;

    pub const SIDE_MASK: u32 = 0b11;
    pub const OPEN_SHIFT: u32 = 2;
    pub const OPEN_MASK: u32 = 0b11 << 2;
    pub const STUMBLE_NEW: u32 = 1 << 4;
    pub const SIEGE: u32 = 1 << 5;
    pub const ANCHOR_NEW: u32 = 1 << 6;
    /// Set up for one hunter: its anchors are `AnchorAlone`, not
    /// `AnchorHealth` (tier 5 is built for two, and one in twenty alone).
    pub const ALONE: u32 = 1 << 7;

    pub fn flags(m: &Monster) -> u32 {
        m.own[FLAGS] as u32
    }

    pub fn set(m: &mut Monster, bits: u32, on: bool) {
        let f = flags(m);
        m.own[FLAGS] = if on { f | bits } else { f & !bits } as i32;
    }
}

/// **The legs' channel** (§5): a stamp or a drag, on one leg, with its own
/// frames -- beside whatever the body is doing. Packed into one word on the
/// body because the pose reads it: a stamping foot is collision geometry.
pub mod leg {
    use super::body;
    use crate::fixed::Fx;
    use crate::math::V3;
    use crate::monster::Monster;

    /// Nothing.
    pub const NONE: u32 = 0;
    pub const STAMP: u32 = 1;
    pub const DRAG: u32 = 2;

    /// Winding up, out, recovering, and the foot going home.
    pub const STARTUP: u32 = 0;
    pub const ACTIVE: u32 = 1;
    pub const RECOVERY: u32 = 2;
    pub const RETURN: u32 = 3;

    /// The channel as it stands: which move, which leg, which phase, frames
    /// left. The fighters it has struck are in the lore
    /// (`super::word::LEG_STRUCK`): they need a bit per seat, and the body's
    /// word had two.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub struct Channel {
        pub kind: u32,
        pub leg: usize,
        pub phase: u32,
        pub left: u16,
    }

    pub fn get(m: &Monster) -> Channel {
        let w = m.own[body::LEG] as u32;
        Channel {
            kind: w & 0b11,
            leg: ((w >> 2) & 0b111) as usize,
            phase: (w >> 5) & 0b11,
            left: ((w >> 7) & 0x7FF) as u16,
        }
    }

    pub fn set(m: &mut Monster, c: Channel) {
        let w = (c.kind & 0b11)
            | ((c.leg as u32 & 0b111) << 2)
            | ((c.phase & 0b11) << 5)
            | ((c.left as u32 & 0x7FF) << 7);
        m.own[body::LEG] = w as i32;
    }

    pub fn clear(m: &mut Monster) {
        m.own[body::LEG] = 0;
        m.own[body::LEG_AIM] = 0;
    }

    /// The legs' aim point, on the floor.
    pub fn aim(m: &Monster) -> V3 {
        let w = m.own[body::LEG_AIM] as u32;
        V3::new(
            crate::lore::from_cm(crate::lore::lo(w)),
            Fx::ZERO,
            crate::lore::from_cm(crate::lore::hi(w)),
        )
    }

    pub fn aim_at(m: &mut Monster, at: V3) {
        m.own[body::LEG_AIM] =
            crate::lore::halves(crate::lore::to_cm(at.x), crate::lore::to_cm(at.z)) as i32;
    }

    /// **Where the legs' channel has leg `leg`'s pad**, if it has it: the
    /// underside's middle, in the world. `None` leaves it to the gait.
    pub fn moving(m: &Monster, leg: usize) -> Option<V3> {
        let c = get(m);
        if c.kind == NONE || c.leg != leg {
            return None;
        }
        super::super::mind::foot_in_move(m, c)
    }
}

/// The side a stumble is putting down: `-1` left, `+1` right, `0` none.
pub fn stumble_side(m: &Monster) -> i32 {
    match body::flags(m) & body::SIDE_MASK {
        1 => -1,
        2 => 1,
        _ => 0,
    }
}

/// The anchor its plates have parted from, if one is open.
pub fn open_anchor(m: &Monster) -> Option<usize> {
    match (body::flags(m) & body::OPEN_MASK) >> body::OPEN_SHIFT {
        0 => None,
        n => Some(n as usize - 1),
    }
}

/// Frames before a buckle can bring it down again.
pub fn resting(m: &Monster) -> u32 {
    (m.own[body::PACK] as u32) >> body::REST_SHIFT
}

/// Is the pack called down off the shell? See `mind::Roost`.
pub fn called(m: &Monster) -> bool {
    m.own[body::PACK] & 1 != 0
}

/// Halted at the siege line.
pub fn at_siege_line(m: &Monster) -> bool {
    body::flags(m) & body::SIEGE != 0
}

/// How many anchors are broken.
pub fn anchors_broken(m: &Monster) -> usize {
    (0..ANCHOR_COUNT)
        .filter(|a| m.broken(anchor_part(*a)))
        .count()
}

/// Its phase (§4): 0 walking, 1 roused, 2 hurried, 3 dead.
pub fn phase(m: &Monster) -> usize {
    anchors_broken(m)
}

/// How many times a broken ankle has buckled.
pub fn buckles(m: &Monster, leg: usize) -> i32 {
    let part = ankle_part(leg);
    let h = m.part_health(part);
    let every = Knob::BuckleHealth.raw().max(1);
    if h >= 0 { 0 } else { (-h) / every }
}

// ---------------------------------------------------------------------------
// The table
// ---------------------------------------------------------------------------

/// Its own cells: every word in [`word`], with the vents' four after them.
const OWN_CELLS: u8 = 8;
const _: () = assert!(
    word::VENT0 + 4 <= OWN_CELLS as usize * 4,
    "the Siegeshell's own words outgrew its cells: per-fighter runs grow with the seats"
);

pub static FIGHT: FightDecl = FightDecl {
    layout: Layout {
        hazards: 10,
        noises: 0,
        objectives: 1,
        own: OWN_CELLS,
    },
    // A body against the solids, with a footing of its own, since
    // 2026-10-21 (`crate::climb`): its senses row is there for its body
    // radius and its step.
    row: true,
    collides: true,
    hazards: &HAZARDS,
    objectives: &OBJECTIVES,
    frame: Some(frame),
    struck: Some(struck),
    hide: Some(hide),
    presence: Some(presence),
    signs: Some(signs),
    appetite: Some(super::mind::appetite),
    prowl_to: Some(super::mind::prowl_to),
    commit: Some(super::mind::commit),
    clip: Some(super::mind::posture),
    repose: Some(gait::repose),
    camera_passes: true,
    ..FightDecl::PLAIN
};

// ---------------------------------------------------------------------------
// The body's hooks
// ---------------------------------------------------------------------------

/// The health it has: its anchors' share of what they started with. See the
/// module docs.
pub fn health_of(m: &Monster) -> i32 {
    let most = anchor_health(m) * ANCHOR_COUNT as i32;
    let left: i32 = (0..ANCHOR_COUNT)
        .map(|a| m.part_health(anchor_part(a)).max(0))
        .sum();
    ((m.sp().health() as i64 * left.min(most) as i64) / most as i64) as i32
}

/// An anchor's health when whole: `AnchorHealth` for the pair it is built
/// for, `AnchorAlone` for one hunter.
pub fn anchor_health(m: &Monster) -> i32 {
    if body::flags(m) & body::ALONE != 0 {
        Knob::AnchorAlone.raw().max(1)
    } else {
        Knob::AnchorHealth.raw().max(1)
    }
}

/// **A blow has landed** (`FightDecl::struck`): what it did, decided here and
/// nowhere else. The shared ladder -- a flinch, a topple, the break of a leg
/// -- is the Ridgeback's, and none of it is this animal's.
pub fn struck(m: &mut Monster, part: usize, dealt: i32) -> bool {
    let sp = m.sp();
    if let Some(a) = anchor_of(part) {
        if let Some(slot) = sp.break_slot(part) {
            if m.breaks[slot] > 0 {
                m.breaks[slot] = (m.breaks[slot] - dealt).max(0);
                if m.breaks[slot] == 0 {
                    anchor_broke(m, a);
                }
            }
        }
    } else if let Some(leg) = ankle_of(part) {
        if let Some(slot) = sp.break_slot(part) {
            let was_broken = m.breaks[slot] <= 0;
            let buckled = buckles(m, leg);
            m.breaks[slot] -= dealt;
            if !was_broken && m.breaks[slot] <= 0 {
                // Broken: it drags, and the next on its side brings it down.
                m.breaks[slot] = 0;
                ankle_broke(m, leg);
            } else if was_broken && buckles(m, leg) > buckled && resting(m) == 0 {
                // A buckle: a broken ankle folding once more. On a side with
                // two broken, it is another stumble -- once it has been up
                // for `StumbleRest` since the last.
                ankle_broke(m, leg);
            }
        }
        // **The interrupt, for the legs**: enough strain stops a stamp.
        if m.strain >= m.interrupt_bar() && leg::get(m).kind != leg::NONE {
            m.strain = 0;
            leg::clear(m);
        }
    }
    m.health = health_of(m).max(1);
    if anchors_broken(m) >= ANCHOR_COUNT {
        m.health = 0;
        m.doing = Doing::Dead;
    }
    true
}

/// An ankle broke or buckled on leg `leg`: with two broken on its side, the
/// side goes down.
fn ankle_broke(m: &mut Monster, leg: usize) {
    let side = leg_side(leg);
    let (l, r) = gait::broken_sides(m);
    let broken = if side < 0 { l } else { r };
    if broken >= 2 && !matches!(m.doing, Doing::Toppled { .. } | Doing::Dead) {
        stumble(m, side);
    }
    // A leg that has gone is out of the legs' channel.
    if leg::get(m).leg == leg {
        leg::clear(m);
    }
}

/// **The side goes down**: twelve seconds of a stumble, the walk halted, the
/// broken legs splayed into a stair. The frame looks next at who is at an
/// anchor (the Opening).
pub fn stumble(m: &mut Monster, side: i32) {
    m.doing = Doing::Stumble {
        left: m.sp().stumble_frames(),
        front: true,
    };
    let f = body::flags(m) & !body::SIDE_MASK & !body::OPEN_MASK;
    let s = if side < 0 { 1 } else { 2 };
    m.own[body::FLAGS] = (f | s | body::STUMBLE_NEW) as i32;
    m.speed = Fx::ZERO;
    m.yaw_rate = Fx::ZERO;
    m.strain = 0;
    leg::clear(m);
}

/// An anchor broke: it kneels for twenty seconds, whatever it was doing --
/// a beam charging included -- and its phase is one on.
fn anchor_broke(m: &mut Monster, _anchor: usize) {
    if anchors_broken(m) >= ANCHOR_COUNT {
        return;
    }
    m.doing = Doing::Toppled {
        left: m.sp().topple_frames(),
    };
    m.speed = Fx::ZERO;
    m.yaw_rate = Fx::ZERO;
    m.strain = 0;
    let f = body::flags(m) & !body::SIDE_MASK & !body::OPEN_MASK;
    m.own[body::FLAGS] = (f | body::ANCHOR_NEW) as i32;
    leg::clear(m);
}

/// **What its hide is worth on a part** (`FightDecl::hide`): an open anchor
/// takes `OpenDamage` times.
pub fn hide(m: &Monster, part: usize) -> Fx {
    match (anchor_of(part), open_anchor(m)) {
        (Some(a), Some(open)) if a == open => Knob::OpenDamage.fx(),
        _ => Fx::ONE,
    }
}

/// **What of it can be stood on this frame** (`FightDecl::presence`): a thigh
/// only splayed -- a stair -- and a broken anchor not at all: it is a stump.
pub fn presence(m: &Monster, _rig: &crate::beast::Rig) -> crate::beast::Presence {
    let mut p = crate::beast::Presence::default();
    for leg in 0..LEG_COUNT {
        if gait::splayed(m, leg).raw() < Fx::ratio(1, 2).raw() {
            p.unmountable |= 1u64 << thigh_part(leg);
        }
    }
    for a in 0..ANCHOR_COUNT {
        if m.broken(anchor_part(a)) {
            p.buried |= 1u64 << anchor_part(a);
        }
    }
    let _ = PART_COUNT;
    p
}

// ---------------------------------------------------------------------------
// Once a frame
// ---------------------------------------------------------------------------

/// The slot it stands in, if it is in this world.
pub fn slot_of(w: &World) -> Option<usize> {
    w.monsters
        .iter()
        .position(|m| m.is_some_and(|m| m.species == SpeciesId::SIEGESHELL))
}

/// **Its rules, once a frame** (`FightDecl::frame`).
pub fn frame(w: &mut World) {
    let Some(slot) = slot_of(w) else { return };
    if w.lore.word(word::FLAGS) & flag::SET_UP == 0 {
        set_up(w, slot);
    }
    // Dead, it settles into the valley as a hill, and what lived on it
    // scatters into the rocks: the hunt is over.
    if w.monsters[slot].is_some_and(|m| !m.alive()) {
        for c in w.critters.iter_mut() {
            if c.alive() {
                c.state = crate::critter::is::GONE;
            }
        }
        return;
    }
    walk(w, slot);
    footfall(w, slot);
    super::mind::legs(w, slot);
    events(w, slot);
    vents(w, slot);
    body_hits(w, slot);
    roost(w, slot);
    brood(w, slot);
}

/// The round's first frame: every anchor at its own health, the grates on
/// the shell, and the first parasites roosting on the plateau.
fn set_up(w: &mut World, slot: usize) {
    for (i, (part, x, z)) in VENTS.iter().enumerate() {
        let local = V3::new(cm(*x), part_top(*part), cm(*z));
        let h = crate::hazard::Hazard::on_part(GRATE, slot, *part, local, Knob::VentRadius.fx());
        crate::hazard::set(&mut w.lore, i, h);
    }
    for _ in 0..Knob::BroodAtStart.raw().max(0) {
        hatch(w, slot);
    }
    let Some(m) = w.monsters[slot].as_mut() else {
        return;
    };
    let sp = m.sp();
    let alone = w.players.iter().filter(|p| p.health > 0).count() < 2;
    body::set(m, body::ALONE, alone);
    for a in 0..ANCHOR_COUNT {
        if let Some(s) = sp.break_slot(anchor_part(a)) {
            m.breaks[s] = anchor_health(m);
        }
    }
    m.health = health_of(m).max(1);
    // No beat yet: the ring is long out.
    w.lore.set_word(word::RING, 0xFFFF);
    w.lore.set_word(word::RING_STRUCK, 0);
    let f = w.lore.word(word::FLAGS);
    w.lore.set_word(word::FLAGS, f | flag::SET_UP);
}

/// **The walk**: its own pace, along its own heading, the stride with it. The
/// shared walk is held (`rooted`), so this is the only thing that moves it.
fn walk(w: &mut World, slot: usize) {
    let Some(mut m) = w.monsters[slot] else {
        return;
    };
    // What the shared walk did this frame, taken back: it is held (rooted)
    // and braking, but a body this slow brakes over many frames, and in
    // those it would walk -- and stride -- a second time beside this one.
    let gait_len = m.sp().gait_stride().max(Fx::ratio(1, 2));
    let shared = m.speed;
    m.pos = m.pos.sub(V3::from_turns(m.yaw).scale(shared.mul(DT)));
    let undo = shared.mul(DT).div(gait_len);
    m.stride = m.stride.wrapping_sub(undo.raw().clamp(0, 65535) as u16);
    m.rooted = m.rooted.max(2);
    // The siege line: its head this far from the wall.
    if !at_siege_line(&m) && to_wall(w, &m).raw() <= Knob::SiegeLine.fx().raw() {
        body::set(&mut m, body::SIEGE, true);
    }
    let speed = gait::pace(&m, phase(&m));
    let forward = V3::from_turns(m.yaw);
    let was = m.pos;
    m.pos = m.pos.add(forward.scale(speed.mul(DT)));
    // Against the solids and on the floor under its legs, as the shared walk
    // it holds would have put it, and up or down what is across its march
    // (2026-10-21, `Monster::keep_to_the_ground`): it was set to nought,
    // through whatever stood in the valley.
    let past = crate::climb::probe(m.sp()).add(crate::climb::advance(m.sp()));
    let ahead = m.pos.add(forward.scale(past));
    m.keep_to_the_ground(&w.terrain(), was, Some(ahead));
    let before = m.stride;
    let covered = speed.mul(DT).div(gait_len);
    m.stride = m.stride.wrapping_add(covered.raw().clamp(0, 65535) as u16);
    m.speed = speed;
    if let Some(t) = gait::landed(before, m.stride) {
        // A beat: the ring starts again from these three feet.
        w.lore.set_word(word::RING, (t as u32) << 16);
        w.lore.set_word(word::RING_STRUCK, 0);
    } else {
        let r = w.lore.word(word::RING);
        let age = (r & 0xFFFF).saturating_add(1).min(0xFFFF);
        w.lore.set_word(word::RING, (r & !0xFFFF) | age);
    }
    w.monsters[slot] = Some(m);
}

/// How far its head is from the wall, along the valley.
pub fn to_wall(w: &World, m: &Monster) -> Fx {
    let Some(site) = w.arena().sites.first() else {
        return Fx::MAX;
    };
    let (wall, _) = site.at(Fx::ZERO);
    let half = site.extent().x;
    let head = gait::flat_world(m, V3::new(head_reach(), Fx::ZERO, Fx::ZERO));
    wall.x.sub(half).sub(head.x)
}

/// How far ahead of its middle its head reaches, standing.
pub fn head_reach() -> Fx {
    let sp = &SPECIES;
    let neck = sp.rest(super::bones::NECK).x;
    let head = sp.rest(super::bones::HEAD).x;
    neck.add(head).add(sp.shape(super::HEAD_PART).max.x)
}

// ---------------------------------------------------------------------------
// The anchors, the Opening and the kneel
// ---------------------------------------------------------------------------

/// **What the hit path told the frame**: a stumble begun with somebody at an
/// anchor opens that anchor for the stumble (§4, the Opening); an open
/// anchor closes when the stumble ends; an anchor broken is taken in.
fn events(w: &mut World, slot: usize) {
    let Some(mut m) = w.monsters[slot] else {
        return;
    };
    let f = body::flags(&m);
    if f & body::STUMBLE_NEW != 0 {
        body::set(&mut m, body::STUMBLE_NEW, false);
        if let Some(a) = anchor_tended(w, &m) {
            let f = body::flags(&m) & !body::OPEN_MASK;
            m.own[body::FLAGS] = (f | ((a as u32 + 1) << body::OPEN_SHIFT)) as i32;
        }
    }
    if open_anchor(&m).is_some() && !matches!(m.doing, Doing::Stumble { .. }) {
        let f = body::flags(&m) & !body::OPEN_MASK;
        m.own[body::FLAGS] = f as i32;
    }
    if f & body::ANCHOR_NEW != 0 {
        body::set(&mut m, body::ANCHOR_NEW, false);
        // A beam cut off is a beam cancelled: its tell starts again from
        // nothing when it rises.
        m.brain.cooldown[super::BEAM as usize] = 0;
    }
    w.monsters[slot] = Some(m);
}

/// The unbroken anchor a fighter stands within `OpenRadius` of, if anybody
/// does.
pub fn anchor_tended(w: &World, m: &Monster) -> Option<usize> {
    let rig = m.rig();
    let near = Knob::OpenRadius.fx();
    (0..ANCHOR_COUNT)
        .filter(|a| !m.broken(anchor_part(*a)))
        .find(|a| {
            let part = anchor_part(*a);
            let sh = m.sp().shape(part);
            let mid = rig.part_to_world(part, sh.min.add(sh.max).scale(Fx::ratio(1, 2)));
            w.players.iter().any(|p| {
                p.health > 0 && p.aboard() && math::wide_flat_dist(p.pos, mid).raw() <= near.raw()
            })
        })
}

// ---------------------------------------------------------------------------
// The vents
// ---------------------------------------------------------------------------

/// Centimetres as fixed point.
const fn cm(v: i32) -> Fx {
    Fx::ratio(v, 100)
}

/// The top of a part, in its own frame.
fn part_top(part: usize) -> Fx {
    SPECIES.shape(part).max.y
}

/// Where the eight grates are: a part, and a point on its top in its own
/// frame, in centimetres. Two on each end of the plateau, one on each flank
/// tread -- on the climb from the rim to the crown, where the treads are.
pub const VENTS: [(usize, i32, i32); 8] = [
    (super::PLATEAU_FORE, 900, -300),
    (super::PLATEAU_FORE, 700, 300),
    (super::PLATEAU_AFT, -800, -300),
    (super::PLATEAU_AFT, -1000, 300),
    (super::FLANK_UPPER_L, 300, -100),
    (super::FLANK_UPPER_R, -700, 100),
    (super::FLANK_LOWER_L, -700, -300),
    (super::FLANK_LOWER_R, 300, 300),
];

/// A grate's cycle this phase: slow walking, quicker roused.
fn vent_cycle(m: &Monster) -> u32 {
    let c = if phase(m) >= 1 {
        Knob::VentCycleRoused.raw()
    } else {
        Knob::VentCycle.raw()
    };
    c.max(1) as u32
}

/// **The vents** (§2, P4): each grate on its own clock, staggered round the
/// shell -- hissing, then blowing a column that scalds; hurried, all of them
/// together. The grate is drawn as a grate (state 1 while it hisses); the
/// blast is the kind that hurts.
fn vents(w: &mut World, slot: usize) {
    let Some(m) = w.monsters[slot] else { return };
    let cycle = vent_cycle(&m);
    let blast = Knob::VentBlast.raw().max(0) as u32;
    let hiss = Knob::VentHiss.raw().max(0) as u32;
    let together = phase(&m) >= 2;
    for i in 0..VENTS.len() {
        let mut h = crate::hazard::get(&w.lore, i);
        if !h.present() || h.anchor == crate::hazard::NO_ANCHOR {
            continue;
        }
        let offset = if together {
            0
        } else {
            (cycle * i as u32) / VENTS.len() as u32
        };
        let at = (w.frame.wrapping_add(offset)) % cycle;
        let blowing = m.alive() && at + blast >= cycle;
        let hissing = m.alive() && !blowing && at + blast + hiss >= cycle;
        let kind = if blowing { BLAST + 1 } else { GRATE + 1 };
        if h.kind != kind {
            h.kind = kind;
            h.age = 0;
        }
        h.state = u8::from(hissing);
        crate::hazard::set(&mut w.lore, i, h);
    }
}

// ---------------------------------------------------------------------------
// The body's hits: the shed, the plough, the beam
// ---------------------------------------------------------------------------

/// A hash of a few numbers, for laying plates where a shed falls: the same
/// every time it is asked about the same shed.
fn mix(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9E37_79B9) ^ b.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x
}

/// **The shed's plates** (§2): how many, and each one's circle and the frame
/// of the active window it lands on. Laid round the shed's aim point (where
/// its commit put it, on the flank), from the aim point itself, so the circles
/// drawn from the first frame of the windup are the ones that land.
pub fn shed_plates(m: &Monster) -> ([(V3, u16); 12], usize) {
    let mut out = [(V3::ZERO, 0u16); 12];
    let at = m.aimed_at();
    let seed = m.brain.aim[0] as u16 as u32 | ((m.brain.aim[1] as u16 as u32) << 16);
    let few = Knob::ShedPlatesFew.raw().clamp(0, 12) as u32;
    let most = Knob::ShedPlatesMost.raw().clamp(few as i32, 12) as u32;
    let n = few + mix(seed, 1) % (most - few + 1);
    let active = m.sp().attack(super::SHED).active.max(1) as u32;
    let spread = Knob::ShedFar.fx().sub(Knob::ShedNear.fx()).max(Fx::ONE);
    let along_dir = V3::from_turns(m.yaw);
    let out_dir = V3::from_turns(m.yaw.add(math::QUARTER_TURN));
    for (i, slot) in out.iter_mut().enumerate().take(n as usize) {
        let r = mix(seed, i as u32 + 7);
        // Along the body, sixteen metres either way; across, the flank's band.
        let along = Fx::from_int((r % 3200) as i32 - 1600).div(Fx::from_int(100));
        let across = Fx::from_raw(((r >> 8) & 0xFFFF) as i32)
            .sub(math::half(Fx::ONE))
            .mul(spread);
        let p = at.add(along_dir.scale(along)).add(out_dir.scale(across));
        let lands = ((r >> 22) % active) as u16;
        *slot = (V3::new(p.x, Fx::ZERO, p.z), lands);
    }
    (out, n as usize)
}

/// The middle of the Plough's strip `j` of five, across the lane from its
/// centre line: the lane is `half` either side, cut into five equal strips.
fn strip_offset(half: Fx, j: usize) -> Fx {
    Fx::from_raw(half.raw() * (j as i32 * 2 - 4) / 5)
}

/// **The plough's lane** (§2): from under the head out along the facing, the
/// rubble's front this frame, and where each of five strips of it stops -- at
/// the first solid on its line, a boulder or a stone or a planted shield.
pub fn plough_lane(w: &World, m: &Monster) -> Option<(V3, V3, Fx, [Fx; 5])> {
    let (kind, left, live) = match m.doing {
        Doing::Startup { kind, left } => (kind, left, false),
        Doing::Active { kind, left } => (kind, left, true),
        _ => return None,
    };
    if kind != super::PLOUGH {
        return None;
    }
    let a = m.sp().attack(kind);
    let along = V3::from_turns(m.yaw);
    let across = V3::from_turns(m.yaw.add(math::QUARTER_TURN));
    let from = gait::flat_world(m, V3::new(Knob::PloughFrom.fx(), Fx::ZERO, Fx::ZERO));
    let length = Knob::PloughTo.fx().sub(Knob::PloughFrom.fx()).max(Fx::ZERO);
    let flown = if live {
        Knob::PloughSpeed
            .fx()
            .mul(Fx::from_int(a.active.saturating_sub(left) as i32 + 1))
            .mul(DT)
            .min(length)
    } else {
        Fx::ZERO
    };
    let half = Knob::PloughHalf.fx();
    let ground = w.terrain();
    let field = crate::stones::gather(&w.players);
    let fighters = w.players;
    let effects = w.effects;
    let critters = w.critters;
    let scene = crate::aim::Scene {
        stones: &field,
        players: &fighters,
        effects: &effects,
        quarry: &[None; crate::monster::MAX_MONSTERS],
        critters: &critters,
        bred: Default::default(),
        arena: &ground,
    };
    let mut stops = [length; 5];
    for (j, stop) in stops.iter_mut().enumerate() {
        let off = strip_offset(half, j);
        let start = from
            .add(across.scale(off))
            .add(V3::new(Fx::ZERO, Fx::ONE, Fx::ZERO));
        // The first solid along the strip, found by halving: a line clear to
        // a point is clear to every point before it.
        let mut lo = Fx::ZERO;
        let mut hi = length;
        if crate::aim::line_clear(start, start.add(along.scale(hi)), &scene) {
            continue;
        }
        for _ in 0..7 {
            let mid = math::half(lo.add(hi));
            if crate::aim::line_clear(start, start.add(along.scale(mid)), &scene) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        *stop = lo;
    }
    Some((from, along, flown, stops))
}

/// **What the body's moves hit this frame**: the shed's plates on whoever is
/// under one as it lands; the plough's rubble on whoever its front passes,
/// short of a solid; the beam on the wall.
fn body_hits(w: &mut World, slot: usize) {
    let Some(mut m) = w.monsters[slot] else {
        return;
    };
    let (kind, left) = match m.doing {
        Doing::Active { kind, left } => (kind, left),
        Doing::Startup { .. } => {
            w.lore.set_word(word::BODY_STRUCK, 0);
            return;
        }
        _ => return,
    };
    let a = m.sp().attack(kind);
    let mut struck = w.lore.word(word::BODY_STRUCK);
    let gone = a.active.saturating_sub(left);
    let body = crate::tuning::body_radius();
    match kind {
        super::SHED => {
            let (plates, n) = shed_plates(&m);
            let r = Knob::ShedPlate.fx().add(body);
            for (at, lands) in plates.iter().take(n) {
                if *lands != gone {
                    continue;
                }
                for i in 0..MAX_PLAYERS {
                    let p = w.players[i];
                    if struck & (1 << i) != 0 || !reachable(&p) || p.pos.y.raw() > a.hit_high.raw()
                    {
                        continue;
                    }
                    if math::wide_flat_dist(p.pos, *at).raw() <= r.raw() {
                        strike(w, i, *at, a.damage, kind);
                        struck |= 1 << i;
                        m.hit_used = true;
                    }
                }
            }
        }
        super::PLOUGH => {
            if let Some((from, along, flown, stops)) = plough_lane(w, &m) {
                let half = Knob::PloughHalf.fx();
                let across = V3::from_turns(m.yaw.add(math::QUARTER_TURN));
                let step = Knob::PloughSpeed.fx().mul(DT);
                for i in 0..MAX_PLAYERS {
                    let p = w.players[i];
                    if struck & (1 << i) != 0 || !reachable(&p) || p.pos.y.raw() > a.hit_high.raw()
                    {
                        continue;
                    }
                    let d = V3::new(p.pos.x.sub(from.x), Fx::ZERO, p.pos.z.sub(from.z));
                    let ahead = d.dot(along);
                    let side = d.dot(across);
                    if side.abs().raw() > half.add(body).raw() {
                        continue;
                    }
                    // Which of the lane's five strips they are in.
                    let strip = (side.add(half).raw() as i64 * 5
                        / half.add(half).raw().max(1) as i64)
                        .clamp(0, 4) as usize;
                    let reach = flown.min(stops[strip]);
                    if ahead.raw() <= reach.add(body).raw()
                        && ahead.raw() >= flown.sub(step).sub(body).raw()
                    {
                        strike(w, i, p.pos.sub(along), a.damage, kind);
                        struck |= 1 << i;
                        m.hit_used = true;
                    }
                }
            }
        }
        super::BEAM if gone == 0 => {
            // The beam lands on the wall: a breach. The first brings the gate
            // down into the valley's end; the second is the end.
            let whole =
                crate::objective::stat(m.sp(), WALL, crate::objective::ObjectiveField::Health);
            let share = Fx::from_int(whole)
                .mul(Knob::BreachShare.fx())
                .to_int()
                .max(1);
            crate::objective::strike(&mut w.lore, WALL, share);
            let s = w.lore.word(word::SIEGE);
            w.lore.set_word(word::SIEGE, s.wrapping_add(1));
            if w.lore.word(word::FLAGS) & flag::GATE_DOWN == 0 {
                let f = w.lore.word(word::FLAGS);
                w.lore.set_word(word::FLAGS, f | flag::GATE_DOWN);
                gate_rubble(w);
            }
            m.hit_used = true;
        }
        _ => {}
    }
    w.lore.set_word(word::BODY_STRUCK, struck);
    w.monsters[slot] = Some(m);
}

/// The gate's rubble: two heaps in the valley's last forty metres.
fn gate_rubble(w: &mut World) {
    let Some(site) = w.arena().sites.first() else {
        return;
    };
    let (wall, _) = site.at(Fx::ZERO);
    for (back, z) in [(12, -6), (26, 9)] {
        let at = V3::new(wall.x.sub(Fx::from_int(back)), Fx::ZERO, Fx::from_int(z));
        let mut h = crate::hazard::Hazard::disc(RUBBLE, at, Knob::RubbleRadius.fx());
        h.state = 1;
        crate::hazard::place(&mut w.lore, h);
    }
}

/// How many times the beam has fired.
pub fn beams_fired(w: &World) -> u32 {
    w.lore.word(word::SIEGE) & 0xFF
}

// ---------------------------------------------------------------------------
// The parasites
// ---------------------------------------------------------------------------

/// Parasites standing, roosting or not.
fn living_parasites(w: &World) -> usize {
    w.critters.iter().filter(|c| c.alive()).count()
}

/// **A parasite crawls out** of a crevice on the plateau and roosts there.
fn hatch(w: &mut World, slot: usize) {
    let Some(mut pack) = w.pack else { return };
    let Some(m) = w.monsters[slot] else { return };
    if !m.alive() || living_parasites(w) >= Knob::BroodCap.raw().max(0) as usize {
        return;
    }
    let n = pack.roll();
    let part = [super::PLATEAU_FORE, super::PLATEAU_AFT][(n % 2) as usize];
    let sh = SPECIES.shape(part);
    let span = |lo: Fx, hi: Fx, r: u32| {
        let keep = crate::tuning::body_radius();
        let w = hi.sub(lo).sub(keep.add(keep)).max(Fx::ZERO);
        lo.add(keep).add(
            // A fraction of the span from the roll's low sixteen bits.
            w.mul(Fx::from_raw((r & 0xFFFF) as i32)),
        )
    };
    let local = V3::new(
        span(sh.min.x, sh.max.x, n >> 4),
        sh.max.y,
        span(sh.min.z, sh.max.z, n >> 14),
    );
    let at = m.world_of(part, local);
    if let Some(i) = crate::pack::spawn(&mut pack, &mut w.critters, 0, at, (n >> 20) as u16) {
        let herd = w.monsters;
        crate::pack::perch_on(&mut w.critters[i], &herd, slot, part, local);
    }
    w.pack = Some(pack);
}

/// **When the pack comes down** (§3, §5): somebody under the belly for
/// `RoostFrames`, somebody trailing the tail by `Straggler` for
/// `StragglerFrames`, once roused anybody on the shell, or a parasite on the
/// shell hurt. Told to the pack on the body, which its mind can read.
fn roost(w: &mut World, slot: usize) {
    let Some(mut m) = w.monsters[slot] else {
        return;
    };
    let mut call = called(&m);
    let belly = SPECIES.shape(super::PLASTRON);
    let tail = Fx::from_int(-16);
    for who in 0..MAX_PLAYERS {
        let p = w.players[who];
        if p.health <= 0 {
            continue;
        }
        let local = gait::flat_body(&m, p.pos);
        let floor = !p.aboard() && p.pos.y.raw() < Knob::FloorBelow.fx().raw();
        let under = floor
            && local.x.raw() > belly.min.x.raw()
            && local.x.raw() < belly.max.x.raw()
            && local.z.raw() > belly.min.z.raw()
            && local.z.raw() < belly.max.z.raw();
        let behind = local.x.raw() < tail.sub(Knob::Straggler.fx()).raw();
        let half = |i: usize, w: &World| -> u16 { w.lore.field(i, 16, who) as u16 };
        let set = |i: usize, v: u16, w: &mut World| w.lore.set_field(i, 16, who, v as u32);
        let u = if under {
            half(word::ROOST, w).saturating_add(1)
        } else {
            0
        };
        let b = if behind {
            half(word::STRAGGLE, w).saturating_add(1)
        } else {
            0
        };
        set(word::ROOST, u, w);
        set(word::STRAGGLE, b, w);
        if u >= Knob::RoostFrames.raw().max(1) as u16
            || b >= Knob::StragglerFrames.raw().max(1) as u16
            || (p.aboard() && phase(&m) >= 1)
        {
            call = true;
        }
    }
    if w.critters.iter().any(|c| {
        c.alive()
            && c.mounted()
            && (c.health as i32)
                < crate::critter::stat(&SPECIES, c.kind, crate::critter::CritterField::Health)
    }) {
        call = true;
    }
    let rest = (m.own[body::PACK] as u32) >> body::REST_SHIFT;
    let rest = if matches!(m.doing, Doing::Stumble { .. }) {
        Knob::StumbleRest.raw().clamp(0, 0xFFFF) as u32
    } else {
        rest.saturating_sub(1)
    };
    m.own[body::PACK] = (u32::from(call) | (rest << body::REST_SHIFT)) as i32;
    w.monsters[slot] = Some(m);
}

/// **The brood** (§5): the shell refills one every `BroodFrames`, up to its
/// cap, from the plateau's crevices.
fn brood(w: &mut World, slot: usize) {
    let t = w.lore.word(word::BROOD).wrapping_add(1);
    if t >= Knob::BroodFrames.raw().max(1) as u32 {
        w.lore.set_word(word::BROOD, 0);
        hatch(w, slot);
    } else {
        w.lore.set_word(word::BROOD, t);
    }
}

// ---------------------------------------------------------------------------
// The footfall
// ---------------------------------------------------------------------------

/// The footfall's ring this frame: which tripod, how many frames since it
/// landed, and the fighters it has struck.
pub fn ring(w: &World) -> (usize, u16, u32) {
    let r = w.lore.word(word::RING);
    (
        ((r >> 16) & 1) as usize,
        (r & 0xFFFF) as u16,
        w.lore.word(word::RING_STRUCK),
    )
}

/// The fighters the legs' move under way has struck, a bit each.
pub fn leg_struck(w: &World) -> u32 {
    w.lore.word(word::LEG_STRUCK)
}

/// The ring's radius `age` frames after its feet landed: from the pad's edge
/// out to `RingTo` over `RingFrames`.
pub fn ring_radius(age: u16) -> Fx {
    let frames = Knob::RingFrames.raw().max(1);
    let k = Fx::from_int((age as i32).min(frames)).div(Fx::from_int(frames));
    math::lerp(Knob::RingFrom.fx(), Knob::RingTo.fx(), k)
}

/// Is the ring out this frame?
pub fn ring_live(w: &World) -> bool {
    let (_, age, _) = ring(w);
    age >= 1 && (age as i32) <= Knob::RingFrames.raw()
}

/// The legs of a tripod.
pub fn tripod_legs(t: usize) -> impl Iterator<Item = usize> {
    (0..LEG_COUNT).filter(move |l| tripod(*l) == t)
}

/// Is a fighter where a ring or a pad on the floor can reach: alive, on the
/// floor rather than the creature, not in a dodge's invulnerable frames, and
/// not helpless -- a body in a throw's stun is not caught by the beat
/// (`a_thrown_rider_is_not_caught_by_the_beat`).
fn reachable(p: &state::Player) -> bool {
    p.health > 0 && !p.aboard() && !p.untouchable() && !p.action.stunned()
}

/// **The footfall** (§2): on the beat, the pads land on whoever is under them;
/// for the dozen frames after, the ring sweeps out from each of the three
/// feet, knee-high, and catches anyone on the floor it passes.
fn footfall(w: &mut World, slot: usize) {
    let Some(m) = w.monsters[slot] else { return };
    let (t, age, mut struck) = ring(w);
    if age == 0 {
        // The pads, on the frame they land.
        let pad = Knob::PadRadius.fx().add(crate::tuning::body_radius());
        for i in 0..MAX_PLAYERS {
            let p = w.players[i];
            if !reachable(&p) || p.pos.y.raw() > Knob::RingHeight.fx().raw() {
                continue;
            }
            let near = tripod_legs(t)
                .find(|l| math::wide_flat_dist(gait::foot(&m, *l), p.pos).raw() <= pad.raw());
            if let Some(l) = near {
                strike(w, i, gait::foot(&m, l), Knob::PadDamage.raw(), FOOTFALL);
                struck |= 1 << i;
            }
        }
    } else if ring_live(w) {
        let r0 = ring_radius(age.saturating_sub(1));
        let r1 = ring_radius(age);
        let body = crate::tuning::body_radius();
        for i in 0..MAX_PLAYERS {
            let p = w.players[i];
            if struck & (1 << i) != 0 || !reachable(&p) {
                continue;
            }
            if p.pos.y.raw() > Knob::RingHeight.fx().raw() {
                continue;
            }
            let hit = tripod_legs(t).find(|l| {
                let d = math::wide_flat_dist(gait::foot(&m, *l), p.pos);
                d.raw() >= r0.sub(body).raw() && d.raw() <= r1.add(body).raw()
            });
            if let Some(l) = hit {
                let a = m.sp().attack(FOOTFALL);
                strike(w, i, gait::foot(&m, l), a.damage, FOOTFALL);
                struck |= 1 << i;
            }
        }
    }
    w.lore.set_word(word::RING_STRUCK, struck);
}

/// **One of its own hits lands on a fighter**: `damage`, away from `from`,
/// with the move's own stun and knockback. Unblockable unless the move's row
/// says otherwise; a guard facing `from` takes a blockable one.
pub fn strike(w: &mut World, who: usize, from: V3, damage: i32, kind: u8) {
    let a = SPECIES.attack(kind);
    let p = w.players[who];
    let away = V3::new(p.pos.x.sub(from.x), Fx::ZERO, p.pos.z.sub(from.z));
    let away = if math::wide_flat_len(away).raw() > 0 {
        math::wide_normalized(away)
    } else {
        V3::new(Fx::ONE, Fx::ZERO, Fx::ZERO)
    };
    let facing_it =
        p.facing.dot(away.scale(Fx::ONE.neg())).raw() >= crate::tuning::guard_arc_cos().raw();
    let guarding = !a.unblockable && p.action.guarding() && facing_it;
    state::apply_hit(
        &mut w.players[who],
        Hit {
            damage,
            hitstun: a.hitstun,
            blockstun: a.blockstun,
            knockback: a.knockback,
            launch: a.launch,
            grabs: 0,
            by: QUARRY,
            dir: away,
            blocked: guarding,
            parried: false,
            interrupts: true,
            floors: true,
        },
    );
}

// ---------------------------------------------------------------------------
// What it draws
// ---------------------------------------------------------------------------

/// **What it draws on the floor** (§6): every lifted foot's landing spot, its
/// ring faintly outside it, the live ring, and the legs' move.
pub fn signs(w: &World, out: &mut Signs) {
    let Some(slot) = slot_of(w) else { return };
    let Some(m) = w.monsters[slot] else { return };
    if !m.alive() {
        return;
    }
    let width = |r: Fx| r.add(r);
    // The live ring.
    if ring_live(w) {
        let (t, age, _) = ring(w);
        for l in tripod_legs(t) {
            out.push(Sign::ring(
                Says::Live,
                gait::foot(&m, l),
                width(ring_radius(age)),
            ));
        }
    }
    // The legs' move.
    super::mind::signs(w, &m, out);
    // The body's move.
    body_signs(w, &m, out);
    // Every foot in the air: where it lands, filling as it comes down, and
    // the ring it will throw.
    for l in 0..LEG_COUNT {
        if leg::moving(&m, l).is_some() {
            continue;
        }
        let Some(swing) = gait::swinging(&m, l) else {
            continue;
        };
        if m.speed.raw() <= 0 {
            continue;
        }
        let at = gait::landing_spot(&m, l);
        out.push(Sign::ring(Says::Coming, at, width(Knob::PadRadius.fx())).filled(swing));
        out.push(Sign::ring(Says::Faint, at, width(Knob::RingTo.fx())).filled(swing));
    }
    let _ = PAD0;
}

/// What the body's move draws: the shed's circles on the flank, filling, and
/// each one live as its plate lands; the plough's lane, and where each strip
/// of it stops; the beam's line to the wall, filling over its twenty seconds.
fn body_signs(w: &World, m: &Monster, out: &mut Signs) {
    let (kind, live, progress, gone) = match m.doing {
        Doing::Startup { kind, left } => {
            let a = m.sp().attack(kind);
            let t = Fx::from_int(a.startup.saturating_sub(left) as i32)
                .div(Fx::from_int(a.startup.max(1) as i32));
            (kind, false, t, 0)
        }
        Doing::Active { kind, left } => {
            let a = m.sp().attack(kind);
            (kind, true, Fx::ONE, a.active.saturating_sub(left))
        }
        _ => return,
    };
    match kind {
        super::SHED => {
            let (plates, n) = shed_plates(m);
            let width = Knob::ShedPlate.fx().add(Knob::ShedPlate.fx());
            for (at, lands) in plates.iter().take(n) {
                if live && *lands < gone {
                    continue;
                }
                let says = if live && *lands == gone {
                    Says::Live
                } else {
                    Says::Coming
                };
                out.push(Sign::disc(says, *at, width).filled(progress));
            }
        }
        super::PLOUGH => {
            let Some((from, along, flown, stops)) = plough_lane(w, m) else {
                return;
            };
            let half = Knob::PloughHalf.fx();
            let across = V3::from_turns(m.yaw.add(math::QUARTER_TURN));
            // A fifth of the lane's width, for each of its five strips.
            let strip = Fx::from_raw(half.raw() * 2 / 5);
            for (j, stop) in stops.iter().enumerate() {
                let off = strip_offset(half, j);
                let at = from.add(across.scale(off));
                if live {
                    out.push(Sign::strip(Says::Live, at, along, flown.min(*stop), strip));
                } else {
                    out.push(Sign::strip(Says::Coming, at, along, *stop, strip).filled(progress));
                }
                let full = Knob::PloughTo.fx().sub(Knob::PloughFrom.fx());
                if stop.raw() < full.raw() {
                    out.push(Sign::ring(Says::Stops, at.add(along.scale(*stop)), strip));
                }
            }
        }
        super::BEAM => {
            let head = gait::flat_world(m, V3::new(head_reach(), Fx::ZERO, Fx::ZERO));
            let gap = to_wall(w, m).max(Fx::ZERO);
            let along = V3::from_turns(m.yaw);
            let says = if live { Says::Live } else { Says::Coming };
            let width = SPECIES.shape(super::HEAD_PART).max.z;
            out.push(Sign::strip(says, head, along, gap, width.add(width)).filled(progress));
        }
        _ => {}
    }
}

/// Every fighter, as a bit set, who is alive.
pub fn living(w: &World) -> u32 {
    (0..MAX_PLAYERS)
        .filter(|i| w.players[*i].health > 0)
        .fold(0, |acc, i| acc | 1 << i)
}

/// A point in the lore's centimetres.
pub fn cm_point(w: u32) -> V3 {
    V3::new(
        lore::from_cm(lore::lo(w)),
        Fx::ZERO,
        lore::from_cm(lore::hi(w)),
    )
}
