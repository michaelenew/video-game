//! The herd's frame over the whole world: who is seen, who is loud, the
//! heads' rhythm, and the moods with their clocks.
//!
//! It runs once a frame after the pack has stepped and before the fighters
//! do (`FightDecl::frame`), and reads the fighters' bodies as the pack does --
//! positions, speeds, whether they are in the air, whether a blow of theirs
//! has landed -- never a button. What it keeps, it keeps in the pack's memo
//! ([`super::mind::word`]) and one word per fighter ([`Pack::per`]):
//!
//! ```text
//! bits 0..16   the highest the fighter has been since it left the floor (cm)
//! bit  16      it was in the air last frame
//! bit  17      it was dodging last frame
//! bit  18      its blow had landed last frame
//! bit  19      it was being hauled (a blink, a grapple) last frame
//! bits 20..24  sixteen-frame stretches it has stayed near a young (`defence`)
//! bits 24..31  looks in a row it was seen only through the blind sector
//! bit  31      it was there when the hunter fell (`at_ease`)
//! ```
//!
//! **A loud move** is the page's one definition (lakestilts.md, C3): a landing
//! from a drop of more than two metres; a fighter faster than any walk or run
//! (a sprint, a dash, a rush, a blink); a dodge begun; a blow that lands. The
//! game has no shout or ping, so none counts. Walking, running and a short hop
//! are not loud.

use super::defence::{self, DWELL};
use super::mind::{
    self, Duty, Mood, bits, duty, has_bit, set_bit, set_half, set_head, set_mood, set_point,
    settle_head, tick_head, word,
};
use super::{ADULT, Knob, SPECIES, YOUNG, knob, knob_fx};
use crate::aim;
use crate::critter::{MAX_CRITTERS, flag, is};
use crate::fixed::Fx;
use crate::lore::{from_cm, to_cm};
use crate::math::V3;
use crate::pack::{Pack, yaw_of};
use crate::state::{Action, MAX_PLAYERS, World};

const AIR: u32 = 1 << 16;
const DODGING: u32 = 1 << 17;
const STRUCK_BLOW: u32 = 1 << 18;
const HAULING: u32 = 1 << 19;
const BLIND_AT: u32 = 24;
/// Seven bits of the blind count; the eighth is [`KNOWN`].
const BLIND_MASK: u32 = 0x7F;
/// **It was there when the hunter fell** ([`at_ease`]): the herd watched it
/// do so, and lets it come nearer before it shies ([`Knob::SawSight`]).
const KNOWN: u32 = 1 << 31;
/// Everything in a fighter's word that a frame without a sighting keeps.
const KEPT: u32 = 0xFF << BLIND_AT;

/// The species' frame. See the module docs.
pub fn frame(w: &mut World) {
    let Some(mut pack) = w.pack else { return };
    if pack.species != SPECIES.id {
        return;
    }
    if !has_bit(&pack, bits::LAID) {
        lay(w, &mut pack);
    }
    blows(w, &mut pack);
    at_ease(w, &mut pack);
    loud(w, &mut pack);
    seen(w, &mut pack);
    clocks(w, &mut pack);
    heads(w, &mut pack);
    defence::defend(w, &mut pack);
    w.pack = Some(pack);
}

/// **Move what the herd keeps of its own** by `d` (`FightDecl::shift`): the
/// four points in the memo, and the heights the fighters last fell from.
pub fn shift(w: &mut World, d: V3) {
    let Some(pack) = w.pack.as_mut().filter(|p| p.species == SPECIES.id) else {
        return;
    };
    for (x, z) in [
        (word::ORIGIN_X, word::ORIGIN_Z),
        (word::SHOUT_X, word::SHOUT_Z),
        (word::END_X, word::END_Z),
        (word::FALL_X, word::FALL_Z),
    ] {
        pack.memo[x] = pack.memo[x].wrapping_add(d.x.raw());
        pack.memo[z] = pack.memo[z].wrapping_add(d.z.raw());
    }
    let up = to_cm(d.y);
    for per in pack.per.iter_mut() {
        let apex = (*per as u16).wrapping_add(up as u16);
        *per = (*per & !0xFFFF) | apex as u32;
    }
}

// ---------------------------------------------------------------------------
// The first frame
// ---------------------------------------------------------------------------

/// The herd laid out: where it mustered is its near rim, the way it faces is
/// turned off the hunters, and every head has a first span.
fn lay(w: &mut World, pack: &mut Pack) {
    set_bit(pack, bits::LAID, true);
    set_point(pack, word::ORIGIN_X, word::ORIGIN_Z, pack.home);
    let first = w.critters.iter().find(|c| c.present()).map_or(0, |c| c.yaw);
    let turn = (knob_fx(Knob::FaceTurn).raw() & 0xFFFF) as u16;
    let face = first.wrapping_add(turn);
    pack.memo[word::YAW] = (face as u32 | (face as u32) << 16) as i32;
    let reach = knob(Knob::UpHi).max(1) as u32;
    for c in w.critters.iter_mut().filter(|c| c.present()) {
        settle_head(c, false);
        c.timer = 1 + (pack.roll() % reach) as u16;
    }
}

// ---------------------------------------------------------------------------
// What startles it
// ---------------------------------------------------------------------------

/// A blow on a wader, noted by the mind as it landed: the nearest fighter is
/// who did it. The sentinel is apart, so a blow on it is an alarm and not a
/// bolt; any other wader's is the bolt.
fn blows(w: &mut World, pack: &mut Pack) {
    // A death is the one thing a startle must not undo: the herd that is
    // frightened off its mourning still has a body to come back to.
    let fell = has_bit(pack, bits::NEWFALL);
    set_bit(pack, bits::NEWFALL, false);
    for (bit, bolt) in [(bits::SENTINEL, false), (bits::STRUCK, true)] {
        if !has_bit(pack, bit) {
            continue;
        }
        set_bit(pack, bit, false);
        let at = w.critters[(mind_struck(pack)).min(MAX_CRITTERS - 1)].pos;
        // A death the hunter made is a startle from the hunter, not from
        // whoever happens to be nearest.
        let from = crate::species::brackenmaw::killer_at(w)
            .or_else(|| nearest_fighter(w, at))
            .unwrap_or_else(|| mind::startler(pack));
        startle(&mut w.critters, pack, from, bolt);
    }
    if fell {
        set_bit(pack, bits::FALLEN, true);
    }
}

/// **The herd stands down** when the hunter is dead, or lies hurt at its den
/// ([`crate::species::brackenmaw::standing`]): at ease, and kept so
/// ([`bits::EASED`]) when the body has gone and nothing hunts. Abroad again,
/// it is the herd it was. Uneasy settles to calm at once. And on the frame
/// the hunter is first found fallen, the fighters the herd could see
/// ([`Knob::SawReach`], an adult's crown to the chest, nothing solid between)
/// are marked [`KNOWN`]: it was brought down in front of them, and they are
/// let nearer before they are shied from ([`Knob::SawSight`]). Nothing here is
/// a new word of state: a bit in the memo and a bit in each fighter's.
fn at_ease(w: &mut World, pack: &mut Pack) {
    use crate::species::brackenmaw::{Standing, standing};
    let now = standing(w);
    let was = has_bit(pack, bits::EASED);
    let eased = match now {
        Standing::Abroad => false,
        Standing::Resting | Standing::Fallen { .. } => true,
        Standing::Absent => was,
    };
    if eased != was {
        set_bit(pack, bits::EASED, eased);
        for per in pack.per.iter_mut() {
            *per &= !KNOWN;
        }
        if eased && mind::mood(pack) == Mood::Uneasy {
            set_mood(pack, Mood::Calm);
            set_half(pack, word::CLOCK, 0, 0);
        }
    }
    if now == (Standing::Fallen { just: true }) {
        for who in 0..MAX_PLAYERS {
            if w.players[who].health > 0 && saw_it(w, who) {
                pack.per[who] |= KNOWN;
            }
        }
    }
}

/// Could the herd see fighter `who`: an adult within [`Knob::SawReach`], its
/// crown clear of the fighter's chest. Head up or down: a fall lifts them all.
fn saw_it(w: &World, who: usize) -> bool {
    let p = w.players[who];
    let reach = knob_fx(Knob::SawReach);
    let chest = aim::origin(p.pos);
    scene_of(w, |scene| {
        w.critters.iter().any(|c| {
            c.alive()
                && c.kind == ADULT
                && p.pos.sub(c.pos).flat_len().raw() <= reach.raw()
                && aim::sight_clear(
                    V3::new(c.pos.x, c.body(&SPECIES).crown(), c.pos.z),
                    chest,
                    scene,
                )
        })
    })
}

fn mind_struck(pack: &Pack) -> usize {
    ((pack.memo[word::MOOD] as u32) >> 16) as u8 as usize
}

fn nearest_fighter(w: &World, to: V3) -> Option<V3> {
    let mut best: Option<(Fx, V3)> = None;
    for p in w.players.iter().filter(|p| p.health > 0) {
        let d = p.pos.sub(to).flat_len();
        if best.is_none_or(|(b, _)| d.raw() < b.raw()) {
            best = Some((d, p.pos));
        }
    }
    best.map(|(_, at)| at)
}

/// Is any adult standing within `reach` of `at`?
fn adult_within(w: &World, at: V3, reach: Fx) -> bool {
    w.critters
        .iter()
        .any(|c| c.alive() && c.kind == ADULT && c.pos.sub(at).flat_len().raw() <= reach.raw())
}

/// **A loud move within reach of an adult**, from the bodies alone: the
/// fighters' last frame is in their `per` word, this frame is the world's.
fn loud(w: &mut World, pack: &mut Pack) {
    for who in 0..MAX_PLAYERS {
        let p = w.players[who];
        let was = pack.per[who];
        if p.health <= 0 {
            pack.per[who] = 0;
            continue;
        }
        let y = to_cm(p.pos.y);
        let (mut apex, mut next, mut made) = (was as u16 as i16, 0u32, false);
        if p.grounded {
            if was & AIR != 0 {
                let fell = from_cm(apex.saturating_sub(y).max(0));
                made |= fell.raw() > knob(Knob::DropLoud);
            }
        } else {
            apex = if was & AIR != 0 { apex.max(y) } else { y };
            next |= AIR;
        }
        let flat = V3::new(p.vel.x, Fx::ZERO, p.vel.z).flat_len();
        made |= flat.raw() > knob(Knob::LoudSpeed);
        let dodging = matches!(p.action, Action::Dodge { .. });
        if dodging {
            next |= DODGING;
            made |= was & DODGING == 0;
        }
        // A blink or a grapple's haul is driven, not walked: it is a dash.
        if p.haul > 0 {
            next |= HAULING;
            made |= was & HAULING == 0;
        }
        if p.hit_used {
            next |= STRUCK_BLOW;
            made |= was & STRUCK_BLOW == 0;
        }
        pack.per[who] = (was & (KEPT | DWELL)) | next | apex as u16 as u32;
        if made && adult_within(w, p.pos, knob_fx(Knob::LoudRadius)) {
            startle(&mut w.critters, pack, p.pos, true);
        }
    }
}

/// The scene a sight is judged in: the ground and what is raised on it.
fn scene_of<R>(w: &World, ask: impl FnOnce(&aim::Scene) -> R) -> R {
    let field = crate::stones::gather(&w.players);
    let ground = w.terrain();
    let fighters = w.players;
    let effects = w.effects;
    let critters = w.critters;
    let scene = aim::Scene {
        stones: &field,
        players: &fighters,
        effects: &effects,
        quarry: &[None; crate::monster::MAX_MONSTERS],
        critters: &critters,
        bred: Default::default(),
        arena: &ground,
    };
    ask(&scene)
}

/// **Is a fighter seen by an adult with its head up?** Within the sight
/// radius, inside the adult's field and with nothing solid between its head
/// and the fighter's chest -- or, in the blind sector straight behind it, for
/// as long as it takes a long neck to turn. Looked for every few frames, and
/// only when somebody is near enough to be looked at.
fn seen(w: &mut World, pack: &mut Pack) {
    let every = knob(Knob::SightEvery).max(1) as u32;
    if w.frame % every != 0 {
        return;
    }
    let bolting = match mind::mood(pack) {
        Mood::Bolting => true,
        Mood::Alert => has_bit(pack, bits::BOLT),
        _ => false,
    };
    if bolting {
        return;
    }
    let field = knob_fx(Knob::FieldHalf);
    for who in 0..MAX_PLAYERS {
        let p = w.players[who];
        if p.health <= 0 {
            continue;
        }
        // **One it watched bring the hunter down** is let come nearer.
        let reach = if has_bit(pack, bits::EASED) && pack.per[who] & KNOWN != 0 {
            knob_fx(Knob::SeeRadius).mul(Fx::ratio(knob(Knob::SawSight), 100))
        } else {
            knob_fx(Knob::SeeRadius)
        };
        // Near enough to be looked at by an adult with its head up?
        let near = w.critters.iter().any(|c| {
            c.alive()
                && c.kind == ADULT
                && !mind::head_is_down(c)
                && p.pos.sub(c.pos).flat_len().raw() <= reach.raw()
        });
        if !near {
            pack.per[who] &= 0x00FF_FFFF | KNOWN;
            continue;
        }
        let chest = aim::origin(p.pos);
        let mut count = ((pack.per[who] >> BLIND_AT) & BLIND_MASK) as u8;
        let clear = scene_of(w, |scene| {
            // Which way each adult looks, and whether the fighter is inside
            // its field: `aim::off_look`, from the same eye as every other
            // look the simulation asks about.
            let mut heads: [Option<(Fx, bool)>; MAX_CRITTERS] = [None; MAX_CRITTERS];
            let (mut in_field, mut in_blind) = (false, false);
            for (i, c) in w.critters.iter().enumerate() {
                if !c.alive()
                    || c.kind != ADULT
                    || mind::head_is_down(c)
                    || p.pos.sub(c.pos).flat_len().raw() > reach.raw()
                {
                    continue;
                }
                let look = Fx::from_raw(c.yaw as i32);
                let ahead = aim::off_look(c.pos, Fx::ZERO, look, p.pos, scene).raw() <= field.raw();
                in_field |= ahead;
                in_blind |= !ahead;
                heads[i] = Some((c.body(&SPECIES).crown(), ahead));
            }
            // Only the blind sector has it: a long neck turns, slowly.
            let turned = !in_field && in_blind && {
                count = count.saturating_add(1).min(BLIND_MASK as u8);
                count as i32 * every as i32 >= knob(Knob::BlindFrames)
            };
            if in_field || !in_blind {
                count = 0;
            }
            if !in_field && !turned {
                return false;
            }
            w.critters.iter().enumerate().any(|(i, c)| {
                heads[i].is_some_and(|(crown, ahead)| {
                    (ahead || turned)
                        && aim::sight_clear(V3::new(c.pos.x, crown, c.pos.z), chest, scene)
                })
            })
        });
        pack.per[who] = (pack.per[who] & (0x00FF_FFFF | KNOWN)) | (count as u32) << BLIND_AT;
        if clear {
            startle(&mut w.critters, pack, p.pos, true);
            return;
        }
    }
}

/// **The first sign**: every head up, every body still and turned to
/// `from`, the startler. A bolt follows after the ripple; an alarm settles
/// to uneasy. Nothing while it is already bolting, or already on its way to.
fn startle(critters: &mut crate::critter::Critters, pack: &mut Pack, from: V3, bolt: bool) {
    match mind::mood(pack) {
        Mood::Bolting => return,
        Mood::Alert if has_bit(pack, bits::BOLT) || !bolt => return,
        _ => {}
    }
    // Frightened off its mourning: the body is left, and not come back to.
    if mind::mood(pack) == Mood::Mourning {
        set_bit(pack, bits::FALLEN, false);
    }
    set_point(pack, word::SHOUT_X, word::SHOUT_Z, from);
    set_mood(pack, Mood::Alert);
    set_bit(pack, bits::BOLT, bolt);
    let frames = if bolt {
        knob(Knob::RippleFrames)
    } else {
        knob(Knob::AlertFrames)
    };
    set_half(
        pack,
        word::CLOCK,
        0,
        frames.clamp(1, u16::MAX as i32) as u16,
    );
    for c in critters.iter_mut().filter(|c| c.alive()) {
        if mind::head_is_down(c) {
            set_head(c, false);
        }
    }
}

/// **The herd's alarm at something that is not a fighter**: every head up and
/// turned to `from`, an alert that settles to uneasy and does not bolt. What
/// the hunter's own approach does at 25 m (the page's C4: "every head comes up
/// together"), asked of the herd by the hunter's frame.
pub fn alarm(critters: &mut crate::critter::Critters, pack: &mut Pack, from: V3) {
    startle(critters, pack, from, false);
}

// ---------------------------------------------------------------------------
// The moods and their clocks
// ---------------------------------------------------------------------------

fn clocks(w: &mut World, pack: &mut Pack) {
    let left = mind::half(pack, word::CLOCK, 0).saturating_sub(1);
    set_half(pack, word::CLOCK, 0, left);
    match mind::mood(pack) {
        Mood::Alert if left == 0 => {
            if has_bit(pack, bits::BOLT) {
                begin_bolt(w, pack);
            } else {
                settle(pack);
            }
        }
        Mood::Bolting => {
            if left == 0 || arrived(w, pack) {
                end_bolt(pack);
            }
        }
        Mood::Uneasy if left == 0 => set_mood(pack, Mood::Calm),
        Mood::Calm if has_bit(pack, bits::FALLEN) => wait_to_mourn(w, pack),
        Mood::Calm | Mood::Uneasy if !has_bit(pack, bits::FALLEN) => come_back(w, pack),
        Mood::Mourning => mourn(w, pack, left),
        _ => {}
    }
}

// ---------------------------------------------------------------------------
// Mourning
// ---------------------------------------------------------------------------

/// **Calm again, with a body out there**: when nobody has been within
/// [`Knob::MournClear`] of it for [`Knob::MournQuiet`], the herd goes back and
/// stands round it. Where it was drinking is kept as the far water, for it to
/// leave to after.
fn wait_to_mourn(w: &World, pack: &mut Pack) {
    let at = mind::point(pack, word::FALL_X, word::FALL_Z);
    // The hunter at its kill is somebody near the body too: the herd does not
    // go back to it while it feeds.
    let watched = crate::species::brackenmaw::feeding_at(w).is_some()
        || w.players.iter().any(|p| {
            p.health > 0 && p.pos.sub(at).flat_len().raw() <= knob_fx(Knob::MournClear).raw()
        });
    let quiet = if watched {
        0
    } else {
        mind::half(pack, word::MOURN, 1).saturating_add(1)
    };
    set_half(pack, word::MOURN, 1, quiet);
    if (quiet as i32) < knob(Knob::MournQuiet) {
        return;
    }
    set_point(pack, word::END_X, word::END_Z, pack.home);
    pack.home = V3::new(at.x, pack.home.y, at.z);
    set_mood(pack, Mood::Mourning);
    set_half(pack, word::MOURN, 0, 0);
    set_half(pack, word::MOURN, 1, 0);
    let limit = knob(Knob::MournLimit).clamp(1, u16::MAX as i32) as u16;
    set_half(pack, word::CLOCK, 0, limit);
}

/// **Standing round the body**: the frames count while at least half of the
/// herd (the sentinel keeps its watch apart) is within [`Knob::MournNear`] of
/// it, and when [`Knob::MournStay`] of them have gone the herd leaves for the
/// far water. It gives up if it cannot get there at all.
fn mourn(w: &World, pack: &mut Pack, left: u16) {
    let at = mind::point(pack, word::FALL_X, word::FALL_Z);
    let near = knob_fx(Knob::MournNear);
    let (mut there, mut herd) = (0, 0);
    for c in w
        .critters
        .iter()
        .filter(|c| c.alive() && !c.has(flag::LEADER))
    {
        herd += 1;
        there += (c.pos.sub(at).flat_len().raw() <= near.raw()) as i32;
    }
    let mut stood = mind::half(pack, word::MOURN, 0);
    if herd > 0 && there * 2 >= herd {
        stood = stood.saturating_add(1);
    }
    set_half(pack, word::MOURN, 0, stood);
    if stood as i32 >= knob(Knob::MournStay) || left == 0 {
        // Away, to where it was drinking.
        let far = mind::point(pack, word::END_X, word::END_Z);
        pack.home = V3::new(far.x, pack.home.y, far.z);
        set_bit(pack, bits::FALLEN, false);
        set_mood(pack, Mood::Calm);
        set_half(pack, word::CLOCK, 1, 0);
    }
}

/// Uneasy: settled back, and not trusting it.
fn settle(pack: &mut Pack) {
    set_bit(pack, bits::BOLT, false);
    // At ease there is nothing to be uneasy about: the herd goes straight
    // back to its water.
    if has_bit(pack, bits::EASED) {
        set_mood(pack, Mood::Calm);
        set_half(pack, word::CLOCK, 0, 0);
        return;
    }
    set_mood(pack, Mood::Uneasy);
    let frames = knob(Knob::UneasyFrames).clamp(1, u16::MAX as i32) as u16;
    set_half(pack, word::CLOCK, 0, frames);
}

/// How far the herd's shape reaches from its middle: the most any body
/// stands from where the herd is going, which the end of a run keeps off a
/// wall and out of the place's edge.
fn reach_of_shape() -> Fx {
    knob_fx(Knob::SentinelBack).max(knob_fx(Knob::AdultRing).add(knob_fx(Knob::WanderRange)))
}

/// How far a straight run from `from` along `dir` can go: the ground's
/// room, less the herd's shape at the end, kept inside the place.
fn run_room(ground: &crate::arena::Terrain, from: V3, dir: V3) -> Fx {
    let lift = V3::new(from.x, from.y.add(knob_fx(Knob::RayLift)), from.z);
    let shape = reach_of_shape();
    let want = knob_fx(Knob::BoltRun);
    let room = aim::room_along(lift, dir, want, ground).sub(shape);
    let mut run = room.max(Fx::ZERO);
    let fits = |run: Fx| {
        let end = from.add(dir.scale(run.add(shape)));
        ground.inside(V3::new(end.x, from.y, end.z))
    };
    if !fits(run) {
        // The most that does: found by halving the gap between a run that
        // fits and one that does not.
        let (mut ok, mut over) = (Fx::ZERO, run);
        // Eight halvings: a count of steps, not a feel number.
        for _ in 0..8 {
            let mid = ok.add(over).div(Fx::from_raw(Fx::ONE.raw() << 1));
            if fits(mid) {
                ok = mid;
            } else {
                over = mid;
            }
        }
        run = ok;
    }
    run
}

/// **The bolt**: away from the startler, along whichever of the three ways
/// -- straight away, or either side of it -- has the most room, with the
/// herd's shape kept. A herd with nowhere to go stays where it is.
fn begin_bolt(w: &mut World, pack: &mut Pack) {
    let ground = w.terrain();
    let centre = pack.home;
    let flat = |v: V3| V3::new(v.x, Fx::ZERO, v.z);
    let away = flat(centre.sub(mind::startler(pack))).normalized();
    let away = if away.flat_len().raw() == 0 {
        flat(V3::from_turns(Fx::from_raw(
            pack.memo[word::YAW] as u16 as i32,
        )))
        .scale(Fx::ONE.neg())
    } else {
        away
    };
    let side = V3::new(away.z.neg(), Fx::ZERO, away.x);
    // Straight away if there is room to run, or else the way with the most.
    // Away from the hunter it goes along the shore, not out into the lake.
    let hunter = crate::species::brackenmaw::killer_at(w).is_some();
    let mut best = if hunter {
        (Fx::ZERO, away)
    } else {
        (run_room(&ground, centre, away), away)
    };
    let share = knob(Knob::BoltStraight) as i64;
    let enough = knob_fx(Knob::BoltRun).raw() as i64 * share / 100;
    if hunter || (best.0.raw() as i64) < enough {
        for d in [side, side.scale(Fx::ONE.neg())] {
            let run = run_room(&ground, centre, d);
            if run.raw() > best.0.raw() {
                best = (run, d);
            }
        }
    }
    let (run, dir) = best;
    let stuck = run.raw() < knob_fx(Knob::BoltArrive).raw() << 1;
    let end = if stuck {
        centre
    } else {
        centre.add(dir.scale(run))
    };
    set_point(pack, word::END_X, word::END_Z, end);
    let bearing = if stuck {
        pack.memo[word::YAW] as u16
    } else {
        yaw_of(dir)
    };
    let face = pack.memo[word::YAW] as u16;
    pack.memo[word::YAW] = (face as u32 | (bearing as u32) << 16) as i32;
    set_bit(pack, bits::BOLT, false);
    set_mood(pack, Mood::Bolting);
    let frames = knob(Knob::BoltFrames).clamp(1, u16::MAX as i32) as u16;
    set_half(pack, word::CLOCK, 0, frames);
}

/// Has every body that can run got where it was going?
fn arrived(w: &World, pack: &Pack) -> bool {
    let end = mind::point(pack, word::END_X, word::END_Z);
    let bolt = (pack.memo[word::YAW] as u32 >> 16) as u16;
    let near = knob_fx(Knob::BoltArrive);
    w.critters.iter().enumerate().all(|(i, c)| {
        !(c.alive() && c.state == is::PROWL)
            || mind::post_of(i, c, end, bolt).sub(c.pos).flat_len().raw() <= near.raw()
    })
}

/// The bolt is run: the far water is home now, and the herd faces the way
/// it ran. Uneasy there.
fn end_bolt(pack: &mut Pack) {
    pack.home = mind::point(pack, word::END_X, word::END_Z);
    let bolt = (pack.memo[word::YAW] as u32 >> 16) as u16;
    pack.memo[word::YAW] = (bolt as u32 | (bolt as u32) << 16) as i32;
    set_half(pack, word::CLOCK, 1, 0);
    settle(pack);
}

/// **The herd comes back to the near rim when the lake has been quiet**: with
/// no fighter within `ReturnRadius` of where it drinks, for `ReturnFrames`.
fn come_back(w: &World, pack: &mut Pack) {
    let origin = mind::point(pack, word::ORIGIN_X, word::ORIGIN_Z);
    if pack.home.sub(origin).flat_len().raw() <= knob_fx(Knob::BoltArrive).raw() {
        return;
    }
    let watched = w.players.iter().any(|p| {
        p.health > 0 && p.pos.sub(pack.home).flat_len().raw() <= knob_fx(Knob::ReturnRadius).raw()
    });
    let quiet = if watched {
        0
    } else {
        mind::half(pack, word::CLOCK, 1).saturating_add(1)
    };
    set_half(pack, word::CLOCK, 1, quiet);
    if quiet as i32 >= knob(Knob::ReturnFrames) {
        pack.home = origin;
        set_half(pack, word::CLOCK, 1, 0);
    }
}

// ---------------------------------------------------------------------------
// The heads
// ---------------------------------------------------------------------------

/// A span between `lo` and `hi` frames, drawn from the pack's own dice.
fn span(pack: &mut Pack, lo: i32, hi: i32) -> u16 {
    let lo = lo.max(1);
    let hi = hi.max(lo);
    (lo + (pack.roll() % (hi - lo + 1) as u32) as i32).min(u16::MAX as i32) as u16
}

/// **The heads go down in turns.** Each body's head has a span left, and when
/// it runs out the head goes down or comes up on a span drawn from the dice
/// -- the sentinel's on its own, irregular rhythm, which nothing a fighter does
/// can pin. At most a share of the adults have their heads down at once, so
/// never all together: uneasy, fewer still. Alert or bolting, every head is up.
fn heads(w: &mut World, pack: &mut Pack) {
    let m = mind::mood(pack);
    let afraid = matches!(m, Mood::Alert | Mood::Bolting);
    let eased = has_bit(pack, bits::EASED);
    let share = match m {
        Mood::Uneasy => knob(Knob::UneasyShare),
        _ if eased => knob(Knob::EaseShare),
        _ => knob(Knob::DownShare),
    };
    let herd = |c: &crate::critter::Critter| c.alive() && c.kind == ADULT && !c.has(flag::LEADER);
    let adults = w.critters.iter().filter(|c| herd(c)).count() as i32;
    let cap = (adults * share / 100).max(1);
    let mut down = w
        .critters
        .iter()
        .filter(|c| herd(c) && mind::head_is_down(c))
        .count() as i32;
    for i in 0..MAX_CRITTERS {
        let mut c = w.critters[i];
        if !c.alive() {
            continue;
        }
        tick_head(&mut c);
        let sentinel = c.has(flag::LEADER) && c.kind == ADULT;
        // On a job, the head is up and the span is not run.
        if duty(&c) != Duty::None {
            if mind::head_is_down(&c) {
                set_head(&mut c, false);
            }
            w.critters[i] = c;
            continue;
        }
        // Mourning, a body at the fallen one has its head low over it, and one
        // still coming has it up: the one pose the rest of the life has not.
        if m == Mood::Mourning && !sentinel && c.state == is::PROWL {
            let at = mind::point(pack, word::FALL_X, word::FALL_Z);
            let there = c.pos.sub(at).flat_len().raw() <= knob_fx(Knob::MournNear).raw();
            if there != mind::head_is_down(&c) {
                set_head(&mut c, there);
            }
            w.critters[i] = c;
            continue;
        }
        let (up_lo, up_hi, down_lo, down_hi) = if sentinel {
            // At ease it watches less: its head is up for a share of the time.
            let watch = if eased { knob(Knob::EaseWatch) } else { 100 };
            (
                knob(Knob::SentinelUpLo) * watch / 100,
                knob(Knob::SentinelUpHi) * watch / 100,
                knob(Knob::SentinelDownLo),
                knob(Knob::SentinelDownHi),
            )
        } else {
            (
                knob(Knob::UpLo),
                knob(Knob::UpHi),
                knob(Knob::DownLo),
                knob(Knob::DownHi),
            )
        };
        if afraid {
            if mind::head_is_down(&c) {
                set_head(&mut c, false);
            }
            // The timer is the flinch's too: only a body at its ease has its
            // span rewritten, or a struck wader would never leave its flinch.
            if c.state == is::PROWL {
                c.timer = span(pack, up_lo, up_hi);
            }
        } else if c.state == is::PROWL {
            if c.timer > 0 {
                c.timer -= 1;
            } else if mind::head_is_down(&c) {
                set_head(&mut c, false);
                if herd(&c) {
                    down -= 1;
                }
                c.timer = span(pack, up_lo, up_hi);
            } else if sentinel || c.kind == YOUNG || down < cap {
                set_head(&mut c, true);
                if herd(&c) {
                    down += 1;
                }
                c.timer = span(pack, down_lo, down_hi);
            } else {
                // Its turn has not come: another is drinking. Try again soon.
                c.timer = knob(Knob::RetryFrames).clamp(1, u16::MAX as i32) as u16;
            }
        }
        w.critters[i] = c;
    }
}
