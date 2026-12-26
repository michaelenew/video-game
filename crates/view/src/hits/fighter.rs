//! **A fighter as a body that is struck**: the same description a creature has
//! (`bars::Creature`), for the one loop in `super`, and who struck him.
//!
//! A creature's health only ever falls to somebody's blow. A fighter's also
//! falls to what he pays himself (the Blood mage's casts, the Dual mage's
//! bars) and to the ground, so **a fall in his health is a blow only when
//! somebody can be named for it**: another fighter's arm or thing thrown, a
//! creature's blow, or a burn or bleed somebody laid.

use super::By;
use crate::bars::{self, BRED_AT, CRITTERS_AT, Creature};
use sim::World;
use sim::critter::{MAX_CRITTERS, is};
use sim::effects::{LOTUS_BLADES, MAX_EFFECTS, Struck, VICTIMS};
use sim::monster::MAX_MONSTERS;
use sim::state::{Action, MAX_PLAYERS};

/// How far off a creature may stand and still be named for a blow, metres.
const FAR: f32 = 40.0;

/// What is remembered of one seat, a frame ago.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Seat {
    pub health: i32,
    paid: u16,
    taken: u8,
    stun: u16,
    bleeding: u16,
    sentence_pop: u8,
    /// The last move he was seen in: what a shot that lands later was.
    kind: u8,
}

/// What happened this frame, for naming who struck.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Since {
    /// Whose arm has just met something.
    pub arm: [bool; MAX_PLAYERS],
    /// The thing of somebody else's that has just caught each seat.
    pub thrown: [Option<By>; MAX_PLAYERS],
    /// The monsters whose blow has just met somebody.
    pub monsters: [bool; MAX_MONSTERS],
    /// The bred creature whose blow has just met each seat (its live slot).
    pub bred: [Option<usize>; MAX_PLAYERS],
}

impl Since {
    /// The seats the effect in slot `slot` has newly caught, but its owner's.
    pub fn caught(&mut self, w: &World, slot: usize, had: Struck) {
        let Some(e) = &w.effects[slot] else {
            return;
        };
        for (v, thrown) in self.thrown.iter_mut().enumerate() {
            let new = (0..LOTUS_BLADES)
                .any(|part| e.already_hit(part, v) && !had.has(part * VICTIMS + v));
            if new && usize::from(e.owner) != v {
                *thrown = thrown.or(Some(By {
                    seat: e.owner,
                    kind: e.slot,
                    effect: Some(slot as u16),
                }));
            }
        }
    }
}

const _: () = assert!(MAX_EFFECTS <= u16::MAX as usize);

/// Who a blow on a fighter was from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Named {
    pub by: Option<By>,
    /// The creature, in `bars`' slots.
    pub beast: Option<u8>,
    /// A tick of a burn or a bleed rather than a blow: drawn as a fire's
    /// later ticks on a creature are.
    pub tick: bool,
}

fn at(p: sim::V3) -> [f32; 3] {
    [
        p.x.to_f32_for_render(),
        p.y.to_f32_for_render(),
        p.z.to_f32_for_render(),
    ]
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[2] - b[2])
}

/// The column a fighter is struck as: his radius and height.
pub(super) fn column(w: &World, seat: usize) -> ([f32; 3], f32, f32) {
    let p = &w.players[seat];
    (
        at(p.pos),
        sim::tuning::body_radius().to_f32_for_render(),
        p.hurt_height().to_f32_for_render(),
    )
}

/// The fighter in `seat` as a creature is described, if somebody plays him.
pub(super) fn creature(w: &World, seat: usize) -> Option<Creature> {
    if !w.is_present(seat) {
        return None;
    }
    let p = &w.players[seat];
    let (feet, r, high) = column(w, seat);
    let top = feet[1] + high;
    Some(Creature {
        // A change of class is another body. A new round is told by his
        // health (`stood_up`): the count of rounds goes up with the blow that
        // ends one, which must still be seen.
        key: 0x500_0000 | p.class as u32,
        crown: [feet[0], top, feet[2]],
        lo: [feet[0] - r, feet[1], feet[2] - r],
        hi: [feet[0] + r, top, feet[2] + r],
        health: p.health,
        full: p.full_health(),
        poise: None,
        big: false,
        hunting: false,
        fighting: false,
    })
}

/// A rise that is a real one and no rollback's: up from nothing, or to the
/// whole of it -- a respawn, a new round, a dev reset.
pub(super) fn stood_up(w: &World, seat: usize, was: &Seat) -> bool {
    let p = &w.players[seat];
    p.health > was.health && (was.health <= 0 || p.health >= p.full_health() - p.grey)
}

fn nearest_foe(w: &World, v: usize, since: &Since) -> Option<usize> {
    let feet = at(w.players[v].pos);
    let far = |s: usize| {
        let p = &w.players[s];
        // One in a move before one standing about.
        let idle = if since.arm[s] || p.action.attack_kind().is_some() {
            0.0
        } else {
            1000.0
        };
        flat(at(p.pos), feet) + idle
    };
    (0..MAX_PLAYERS)
        .filter(|&s| w.is_present(s) && w.foes(s, v))
        .min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// The creature nearest him that has a blow out, in `bars`' slots. `any` also
/// takes one that is in no blow: what it threw has landed since.
fn nearest_beast(w: &World, v: usize, met: Option<&[bool; MAX_MONSTERS]>) -> Option<u8> {
    let feet = at(w.players[v].pos);
    let mut best: Option<(f32, usize)> = None;
    let mut take = |slot: usize, p: sim::V3, busy: bool| {
        let d = flat(at(p), feet);
        if d < FAR {
            let d = d + if busy { 0.0 } else { 1000.0 };
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, slot));
            }
        }
    };
    for (i, m) in w.monsters.iter().enumerate() {
        let Some(m) = m.as_ref().filter(|m| m.alive()) else {
            continue;
        };
        if met.is_none_or(|met| met[i]) {
            take(i, m.pos, m.hit_used);
        }
    }
    if met.is_none() {
        if w.pack.is_some() {
            for i in 0..MAX_CRITTERS {
                let c = &w.critters[i];
                if c.alive() {
                    let busy = matches!(c.state, is::STARTUP | is::ACTIVE | is::RECOVERY);
                    take(CRITTERS_AT + i, c.pos, busy);
                }
            }
        }
        if w.bred.on {
            for (i, l) in w.bred.live.iter().enumerate() {
                if l.alive() {
                    take(BRED_AT + i, l.pos(), l.act == 3);
                }
            }
        }
    }
    best.map(|b| b.1 as u8)
}

/// A burn or a bleed that somebody laid, ticking this frame.
fn tick(w: &World, v: usize, was: &Seat) -> Option<By> {
    let p = &w.players[v];
    let by = |seat: usize, kind: u8, effect: Option<u16>| {
        (seat < MAX_PLAYERS && seat != v).then_some(By {
            seat: seat as u8,
            kind,
            effect,
        })
    };
    if p.sentence_pop > was.sentence_pop
        && let Some(b) = by(usize::from(p.sentence_by), 0, None)
    {
        return Some(b);
    }
    let every = sim::tuning::bleed_tick().max(1);
    if was.bleeding > 0
        && p.bleeding < was.bleeding
        && p.bleeding % every == 0
        && let Some(b) = by(usize::from(p.bled_by), 0, None)
    {
        return Some(b);
    }
    if sim::dual::stacks(p.curse) > 0
        && sim::dual::ticks_on(w.frame)
        && let Some(b) = by(sim::dual::cursed_by(p.curse), 0, None)
    {
        return Some(b);
    }
    let feet = at(p.pos);
    let r = sim::tuning::body_radius().to_f32_for_render();
    w.effects.iter().enumerate().find_map(|(slot, e)| {
        let e = e.as_ref()?;
        let reach = e.field_radius().to_f32_for_render() + r + 0.5;
        (super::place::on_the_ground(e.kind) && e.ticks_now() && flat(at(e.pos), feet) < reach)
            .then(|| by(usize::from(e.owner), e.slot, Some(slot as u16)))
            .flatten()
    })
}

/// How much of `lost` somebody else did: without what he paid for his own
/// cast on this frame.
pub(super) fn not_paid(w: &World, v: usize, was: &Seat, lost: i32) -> i32 {
    lost - i32::from(w.players[v].paid.saturating_sub(was.paid))
}

/// Who took `lost` off the fighter in `v`, if anybody can be named.
pub(super) fn named(
    w: &World,
    v: usize,
    seats: &[Seat; MAX_PLAYERS],
    since: &Since,
    lost: i32,
) -> Option<Named> {
    let was = &seats[v];
    let p = &w.players[v];
    let blow = |by| {
        Some(Named {
            by: Some(by),
            beast: None,
            tick: false,
        })
    };
    let beast = |slot: u8| {
        Some(Named {
            by: None,
            beast: Some(slot),
            tick: false,
        })
    };
    if let Some(by) = since.thrown[v] {
        return blow(by);
    }
    let arm = |s: usize| Some((s, w.players[s].action.attack_kind()?));
    if let Some((s, kind)) = (0..MAX_PLAYERS)
        .filter(|&s| since.arm[s] && w.foes(s, v))
        .find_map(arm)
    {
        return blow(By {
            seat: s as u8,
            kind,
            effect: None,
        });
    }
    // Her mark going off on him.
    if sim::shadow::going_off(p.cashed, p.cashed_for).is_some() {
        return Some(Named {
            by: Some(By {
                seat: sim::shadow::cashed_by(p.cashed),
                kind: sim::moves::reaver::REAVE,
                effect: None,
            }),
            beast: None,
            tick: true,
        });
    }
    // A fighter's blow that is neither: a shot, a later beat of a move.
    if p.taken > was.taken
        && let Some(s) = nearest_foe(w, v, since)
    {
        return blow(By {
            seat: s as u8,
            kind: w.players[s].action.attack_kind().unwrap_or(seats[s].kind),
            effect: None,
        });
    }
    // The creatures. Their blows are told by whom they met, or by what they
    // do to him: a stun, which nothing a fighter pays does.
    if let Some(i) = since.bred[v] {
        return beast((BRED_AT + i) as u8);
    }
    let stunned = matches!(
        p.action,
        Action::HitStun { .. } | Action::Stagger { .. } | Action::Held { .. }
    ) && p.stun_total > 0
        && (p.stun_total != was.stun || p.frozen > 0);
    if stunned && let Some(slot) = nearest_beast(w, v, None) {
        return beast(slot);
    }
    // One that met somebody and stuns nobody: more than a burn of her own.
    if lost > 1
        && let Some(slot) = nearest_beast(w, v, Some(&since.monsters))
    {
        return beast(slot);
    }
    tick(w, v, was).map(|by| Named {
        by: Some(by),
        beast: None,
        tick: true,
    })
}

impl Seat {
    pub(super) fn keep(&mut self, w: &World, seat: usize) {
        let p = &w.players[seat];
        let kind = p.action.attack_kind().unwrap_or(self.kind);
        *self = Seat {
            health: p.health,
            paid: p.paid,
            taken: p.taken,
            stun: p.stun_total,
            bleeding: p.bleeding,
            sentence_pop: p.sentence_pop,
            kind,
        };
    }
}

/// The boxes of a creature in `bars`' slots are its own; this is its middle,
/// for which way its blow went.
pub(super) fn beast_at(w: &World, slot: usize) -> Option<[f32; 3]> {
    let c = bars::collect(w, w, 1.0).get(slot).copied().flatten()?;
    Some([0, 1, 2].map(|k| (c.lo[k] + c.hi[k]) * 0.5))
}
