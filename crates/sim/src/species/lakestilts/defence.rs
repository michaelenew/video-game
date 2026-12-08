//! The herd's defences, first pass (`docs/world/creatures/lakestilts.md`, C6):
//! it answers the player.
//!
//! Three answers, each announced before it lands, each with a way out that
//! costs a step, each given up when the fighter goes:
//!
//! - **The kick.** An adult a fighter has cornered -- within [`Knob::KickNear`]
//!   with no room behind it for [`Knob::CornerRoom`], a wall, the place's edge
//!   or another of the herd -- lifts a leg (42 frames) and kicks a ring round
//!   itself that knocks off the feet. Get out of the ring, or jump it. (The
//!   page's stamp.)
//! - **The mob.** A fighter within [`Knob::YoungThreat`] of a young, or a blow
//!   on a young, and the adults within [`Knob::MobReach`] of it come at the
//!   fighter, at most two at once, and jab (36 frames, the beak reaching
//!   3.5 m). A fighter who walks past [`Knob::MobLeash`] of every young is let
//!   go, and they go back to their posts.
//! - **The charge.** A fighter who stays within [`Knob::ChargeNear`] of a young
//!   for [`Knob::ChargeAfter`] draws the sentinel: it runs at them, winds up
//!   (48 frames, the line it faces locked for the last 24) and charges that
//!   line. A step aside is the answer.
//!
//! At most [`Knob::DefenceMost`] of these are out at once (the page's two
//! tokens), and the herd waits [`Knob::DefenceGap`] between one starting and
//! the next. The moves are thrown from here, by the rules, not chosen by a
//! body: no kind lists them, so the pack's own decision (`pack::think`) never
//! sees them, and what they do to a fighter is the shared exchange
//! (`World::trade_with_the_pack`) off the move's row.
//!
//! A body on a job has its **duty** on its role ([`mind::Duty`]): it closes on
//! its fighter whatever the herd is doing, and a move it has thrown is its
//! job done (`act` goes back to the bolt, which nobody throws, when a job is
//! given and when it ends).
//!
//! Kept: the answer's clock and the gap in the pack's memo
//! ([`mind::word::DEFENCE`]); how long each fighter has stayed near a young in
//! four bits of its `Pack::per` word ([`DWELL`]).

use super::mind::{self, Duty, bits, duty, half, has_bit, set_bit, set_duty, set_half, word};
use super::{ADULT, BOLT, CHARGE, JAB, KICK, Knob, SPECIES, YOUNG, knob, knob_fx};
use crate::aim;
use crate::critter::{Critter, MAX_CRITTERS, flag, is};
use crate::fixed::Fx;
use crate::math::V3;
use crate::pack::Pack;
use crate::state::{MAX_PLAYERS, World};

/// Bits 20..24 of a fighter's `Pack::per` word: how many sixteen-frame
/// stretches it has stayed near a young, up to fifteen.
pub(super) const DWELL: u32 = 0xF << 20;
const DWELL_AT: u32 = 20;
/// A stretch of the dwell, in frames: what four bits count in.
const DWELL_FRAMES: u32 = 16;

fn flat(a: V3, b: V3) -> Fx {
    a.sub(b).flat_len()
}

/// One frame of the defences. See the module docs.
pub(super) fn defend(w: &mut World, pack: &mut Pack) {
    let sp = &SPECIES;
    let players = w.players;
    let alive = |who: usize| players[who].health > 0;

    // ---- who is near a young ----
    let threat = knob_fx(Knob::YoungThreat);
    let near_young = knob_fx(Knob::ChargeNear);
    let mut focus: Option<(Fx, usize, usize)> = None; // (gap, young, fighter)
    for who in (0..MAX_PLAYERS).filter(|k| alive(*k)) {
        let at = players[who].pos;
        let mut near = false;
        for (i, c) in w.critters.iter().enumerate() {
            if !(c.alive() && c.kind == YOUNG) {
                continue;
            }
            let d = flat(at, c.pos);
            near |= d.raw() <= near_young.raw();
            if focus.is_none_or(|(b, _, _)| d.raw() < b.raw()) {
                focus = Some((d, i, who));
            }
        }
        // How long a fighter has stayed near one, in sixteen-frame stretches.
        let mut dwell = (pack.per[who] & DWELL) >> DWELL_AT;
        if !near {
            dwell = 0;
        } else if w.frame % DWELL_FRAMES == 0 {
            dwell = (dwell + 1).min(15);
        }
        pack.per[who] = (pack.per[who] & !DWELL) | dwell << DWELL_AT;
    }
    for who in (0..MAX_PLAYERS).filter(|k| !alive(*k)) {
        pack.per[who] &= !DWELL;
    }

    // ---- the answer's clocks ----
    let mut mob = half(pack, word::DEFENCE, 0).saturating_sub(1);
    let mut gap = half(pack, word::DEFENCE, 1).saturating_sub(1);
    let frames = knob(Knob::MobFrames).clamp(0, u16::MAX as i32) as u16;
    if has_bit(pack, bits::YOUNGHIT) {
        set_bit(pack, bits::YOUNGHIT, false);
        mob = frames;
    }
    if focus.is_some_and(|(d, _, _)| d.raw() <= threat.raw()) {
        mob = frames;
    }
    // Where the answer is aimed: the young nearest a fighter, if that fighter
    // is still within the leash.
    let leash = knob_fx(Knob::MobLeash);
    let aimed = focus.filter(|(d, _, _)| d.raw() <= leash.raw());

    let most = knob(Knob::DefenceMost).max(0) as usize;
    let mut busy = w
        .critters
        .iter()
        .filter(|c| {
            c.alive()
                && matches!(c.state, is::STARTUP | is::ACTIVE | is::RECOVERY)
                && sp.attack(c.act).damage > 0
        })
        .count();
    let mut mobbers = w
        .critters
        .iter()
        .filter(|c| c.alive() && duty(c) == Duty::Mob)
        .count();
    let bolting = mind::mood(pack) == mind::Mood::Bolting;
    let ground = w.terrain();

    for i in 0..MAX_CRITTERS {
        let mut c = w.critters[i];
        if !c.alive() || c.kind != ADULT {
            continue;
        }
        let sentinel = c.has(flag::LEADER);
        let mine = duty(&c);
        let target = (c.target as usize).min(MAX_PLAYERS - 1);
        if mine != Duty::None {
            if c.state == is::PROWL {
                let done = c.act != BOLT;
                let lost = !alive(target)
                    || match mine {
                        Duty::Mob => {
                            mob == 0
                                || !w.critters.iter().any(|y| {
                                    y.alive()
                                        && y.kind == YOUNG
                                        && flat(players[target].pos, y.pos).raw() <= leash.raw()
                                })
                        }
                        _ => {
                            flat(players[target].pos, c.pos).raw()
                                > knob_fx(Knob::ChargeLeash).raw()
                        }
                    };
                if done || lost {
                    if mine == Duty::Mob {
                        mobbers = mobbers.saturating_sub(1);
                    }
                    set_duty(&mut c, Duty::None);
                    c.act = BOLT;
                    w.critters[i] = c;
                    continue;
                }
                // Close enough: wind up.
                let close = flat(players[target].pos, c.pos);
                let (act, from) = match mine {
                    Duty::Mob => (JAB, knob_fx(Knob::JabFrom)),
                    _ => (CHARGE, knob_fx(Knob::ChargeFrom)),
                };
                if close.raw() <= from.raw() && busy < most && gap == 0 {
                    begin(sp, &mut c, act);
                    if act == CHARGE {
                        // It has had its answer: they must stay again.
                        pack.per[target] &= !DWELL;
                    }
                    busy += 1;
                    gap = knob(Knob::DefenceGap).clamp(0, u16::MAX as i32) as u16;
                }
            }
            w.critters[i] = c;
            continue;
        }
        if c.state != is::PROWL {
            continue;
        }
        // The sentinel at a fighter who stays near the young.
        if sentinel {
            let wait = (knob(Knob::ChargeAfter).max(0) as u32).div_ceil(DWELL_FRAMES);
            let who = (0..MAX_PLAYERS).find(|who| {
                alive(*who)
                    && (pack.per[*who] & DWELL) >> DWELL_AT >= wait.clamp(1, 15)
                    && flat(players[*who].pos, c.pos).raw() <= knob_fx(Knob::ChargeLeash).raw()
            });
            if let (Some(who), true) = (who, busy < most && gap == 0) {
                set_duty(&mut c, Duty::Charge);
                c.act = BOLT;
                c.target = who as u8;
                w.critters[i] = c;
            }
            continue;
        }
        // A cornered adult kicks.
        let near = knob_fx(Knob::KickNear);
        if busy < most && !bolting {
            let cornered = (0..MAX_PLAYERS).any(|who| {
                alive(who)
                    && flat(players[who].pos, c.pos).raw() <= near.raw()
                    && boxed_in(w, &ground, i, &c, players[who].pos)
            });
            if cornered {
                begin(sp, &mut c, KICK);
                busy += 1;
                w.critters[i] = c;
                continue;
            }
        }
        // The mob: the adults nearest the threatened young answer.
        if let (Some((_, young, who)), true) = (aimed, mob > 0 && mobbers < most) {
            let at = w.critters[young].pos;
            if flat(c.pos, at).raw() <= knob_fx(Knob::MobReach).raw() {
                set_duty(&mut c, Duty::Mob);
                c.act = BOLT;
                c.target = who as u8;
                mobbers += 1;
                w.critters[i] = c;
            }
        }
    }
    set_half(pack, word::DEFENCE, 0, mob);
    set_half(pack, word::DEFENCE, 1, gap);
}

/// A move begun: its tell is its startup.
fn begin(sp: &crate::species::Species, c: &mut Critter, act: u8) {
    c.state = is::STARTUP;
    c.act = act;
    c.timer = sp.attack(act).startup.max(1);
    c.set(flag::HIT_USED, false);
}

/// **Is adult `i` cornered by a fighter at `from`?** The way directly away
/// from them is shut within [`Knob::CornerRoom`]: by something solid, by the
/// edge of the place, or by another of the herd pressed against it on that side.
fn boxed_in(w: &World, ground: &crate::arena::Terrain, i: usize, c: &Critter, from: V3) -> bool {
    let room = knob_fx(Knob::CornerRoom);
    let off = c.pos.sub(from);
    let away = V3::new(off.x, Fx::ZERO, off.z);
    let away = if away.flat_len().raw() == 0 {
        c.facing()
    } else {
        away.normalized()
    };
    let lift = V3::new(c.pos.x, c.pos.y.add(Fx::ONE), c.pos.z);
    if aim::room_along(lift, away, room, ground).raw() < room.raw() {
        return true;
    }
    let end = c.pos.add(away.scale(room));
    if !ground.inside(V3::new(end.x, c.pos.y.max(Fx::ZERO), end.z)) {
        return true;
    }
    // Another body, pressed against it on that side: the herd's own spacing
    // is two metres, so only one closer than that is in the way.
    let half = Fx::ratio(1, 2);
    let pressed = knob_fx(Knob::CornerPress);
    w.critters.iter().enumerate().any(|(j, o)| {
        let to = o.pos.sub(c.pos);
        j != i
            && o.alive()
            && to.flat_len().raw() < pressed.raw()
            && to.flat_len().raw() > 0
            && V3::new(to.x, Fx::ZERO, to.z).normalized().dot(away).raw() > half.raw()
    })
}
