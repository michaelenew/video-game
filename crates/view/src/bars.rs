//! **Every creature's health bar**, the pure half: which creatures have one,
//! the point over each it hangs from, how much is left, the pale slice a hit
//! just took, and where on the screen the bars go. The renderer only projects
//! and paints (`game::bars`).
//!
//! One rule for every creature that can be hurt: a hand-made monster, each
//! body of a pack or a herd, each bred creature, and **one** bar over the
//! middle of a swarm. Far animals that are only pictures (a sleeping
//! creature seen across the valley, the Meadow's records) cannot be hit and
//! have none.
//!
//! Nothing here is in the `World` and nothing allocates: fixed arrays, a slot
//! a creature, so a creature's memory is at the same index frame after frame.

use sim::World;
use sim::beast::Rig;
use sim::breed::world as bred;
use sim::critter::{CritterField, MAX_CRITTERS, is};
use sim::monster::{MAX_MONSTERS, Monster};

/// Where each kind's slots start.
pub const CRITTERS_AT: usize = MAX_MONSTERS;
pub const BRED_AT: usize = CRITTERS_AT + MAX_CRITTERS;
/// A slot for every creature there can be.
pub const SLOTS: usize = BRED_AT + bred::LIVE;

// --- How far and how big: every number of the bars, in one place. ----------
// Sizes are pixels on a screen 760 tall; the renderer scales them with the
// window. Distances are metres from the camera.

/// Beyond this a creature that is not after you has no bar.
pub const RANGE: f32 = 40.0;
/// A monster's bar, then any other body's: width and height at full size.
pub const WIDE: [f32; 2] = [170.0, 11.0];
pub const BODY: [f32; 2] = [68.0, 8.0];
/// Unhurt and not fighting: thin, and dim.
pub const THIN: [f32; 2] = [40.0, 3.0];
pub const THIN_ALPHA: f32 = 0.65;

/// A bar's width and height by what it is over: a monster, any other body,
/// one unhurt and not fighting.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub wide: [f32; 2],
    pub body: [f32; 2],
    pub thin: [f32; 2],
}

pub const SIZES: Sizes = Sizes {
    wide: WIDE,
    body: BODY,
    thin: THIN,
};
/// **With the numbers** (`crate::hits`; the owner, 2026-12-24:
/// "just wide enough it's easily discernible but doesn't grab attention").
pub const SLIM: Sizes = Sizes {
    wide: [100.0, 4.5],
    body: [46.0, 4.0],
    thin: [30.0, 2.5],
};

/// The thin second line, for a creature that can be knocked down.
pub const POISE_HIGH: f32 = 3.0;
/// The bar's bottom edge, this far over the crown on the screen.
pub const LIFT: f32 = 8.0;
/// A thin bar the player's corner would move further than this from its
/// creature (pixels at 760 tall) is not drawn.
pub const STRAY: f32 = 40.0;
/// Held bars keep this far from the screen's edge.
pub const MARGIN: f32 = 10.0;
/// The top left that is the player's own, width and height: the health bar
/// and the round score run along the top, the class's lines under the corner.
pub const HUD_TOP: [f32; 2] = [680.0, 56.0];
pub const HUD: [f32; 2] = [330.0, 150.0];
/// The slice a hit took must not outlast the blow (the blind reads of the
/// knockdown film, 2027-01-02: a tan segment draining for seconds with
/// nothing on screen causing it read as damage with no cause). It holds for
/// about the impact freeze, then the whole bar's worth drains in 12 frames, so
/// the slice is gone within about 20 frames of the hit, however big it was.
pub const GHOST_HOLD: u16 = 8;
pub const GHOST_DRAIN: f32 = 1.0 / 12.0;
/// The whole bar flashes for this long.
pub const FLASH: u16 = 9;

/// **A bar that is mending** (the first hunt's animal, left): how long after
/// its last small rise the regained part keeps its colour, in frames, and the
/// biggest rise, as a share of its whole health, that counts as a mend and not
/// as a reset.
pub const MEND_HOLD: u16 = 150;
pub const MEND_MOST: f32 = 0.05;
/// The slow pulse of a mend, in frames.
pub const MEND_PULSE: u32 = 150;
/// How strongly the regained part is drawn when it is no longer rising.
pub const MEND_STILL: f32 = 0.7;
/// The smallest slice drawn, pixels: what 26 off 7000 looks like.
pub const GHOST_LEAST: f32 = 3.0;
/// Longer than any rollback: health that has been back up this long really is
/// back up, and a fall from it is a new hit.
pub const REWIND: u32 = 45;

/// One creature that has a bar this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Creature {
    /// Which creature the slot holds, so a slot reused starts afresh.
    pub key: u32,
    /// The point over its crown, in the world.
    pub crown: [f32; 3],
    /// The box round it, for whether any of it is on the screen.
    pub lo: [f32; 3],
    pub hi: [f32; 3],
    pub health: i32,
    pub full: i32,
    /// How near it is to being knocked down, for those that can be.
    pub poise: Option<f32>,
    /// A monster: the wide bar.
    pub big: bool,
    /// After you: it has a bar at any distance.
    pub hunting: bool,
    /// In a move: full size even unhurt.
    pub fighting: bool,
}

pub type Creatures = [Option<Creature>; SLOTS];

fn f(x: sim::Fx) -> f32 {
    crate::fx(x)
}

fn v(p: sim::V3) -> [f32; 3] {
    [f(p.x), f(p.y), f(p.z)]
}

/// A box grown to take in points.
#[derive(Clone, Copy)]
struct Round {
    lo: [f32; 3],
    hi: [f32; 3],
}

impl Round {
    const NONE: Round = Round {
        lo: [f32::MAX; 3],
        hi: [f32::MIN; 3],
    };

    fn take(&mut self, p: [f32; 3], r: f32) {
        for (i, c) in p.into_iter().enumerate() {
            self.lo[i] = self.lo[i].min(c - r);
            self.hi[i] = self.hi[i].max(c + r);
        }
    }

    fn crown(&self) -> Option<[f32; 3]> {
        (self.lo[1] <= self.hi[1]).then(|| {
            [
                (self.lo[0] + self.hi[0]) * 0.5,
                self.hi[1],
                (self.lo[2] + self.hi[2]) * 0.5,
            ]
        })
    }
}

/// The box round a monster's body, without what is under the floor or, for a
/// veiled one, not to be seen. Nothing when nothing of it shows.
fn round_monster(m: &Monster, rig: &Rig, shown: impl Fn(usize) -> bool) -> Round {
    let sp = m.sp();
    let mut round = Round::NONE;
    for part in 0..sp.parts.len() {
        if rig.buried & (1u64 << (part as u64 & 63)) != 0 || !shown(part) {
            continue;
        }
        let shape = sp.shape(part);
        for corner in 0..8 {
            let pick = |bit, lo, hi| if corner & bit == 0 { lo } else { hi };
            let local = sim::V3::new(
                pick(1, shape.min.x, shape.max.x),
                pick(2, shape.min.y, shape.max.y),
                pick(4, shape.min.z, shape.max.z),
            );
            round.take(v(rig.part_to_world(part, local)), 0.0);
        }
    }
    round
}

fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// How far the drawn body is behind the latest snapshot, for the bodies the
/// renderer blends between two (critters and the Brackenmaw): add it.
fn behind(prev: sim::V3, cur: sim::V3, alpha: f32) -> [f32; 3] {
    let (p, c) = (v(prev), v(cur));
    let far = (0..3).map(|i| (c[i] - p[i]).powi(2)).sum::<f32>() > 9.0;
    if far {
        return [0.0; 3];
    }
    let at = lerp(p, c, alpha);
    std::array::from_fn(|i| at[i] - c[i])
}

fn creature(round: Round, moved: [f32; 3]) -> Option<Creature> {
    let crown = round.crown()?;
    let add = |p: [f32; 3]| std::array::from_fn(|i| p[i] + moved[i]);
    Some(Creature {
        key: 0,
        crown: add(crown),
        lo: add(round.lo),
        hi: add(round.hi),
        health: 0,
        full: 1,
        poise: None,
        big: false,
        hunting: false,
        fighting: false,
    })
}

/// Every creature alive in the world, where it is drawn.
pub fn collect(prev: &World, cur: &World, alpha: f32) -> Creatures {
    let mut out: Creatures = [None; SLOTS];
    let hunt = cur.creatures_here() && !cur.resident();

    for (slot, m) in cur.monsters.iter().enumerate() {
        let Some(m) = m.as_ref().filter(|m| m.alive()) else {
            continue;
        };
        let rig = m.rig();
        let round = round_monster(m, &rig, |part| cur.shown(slot, part).raw() >= 1 << 15);
        let moved = match prev.monsters[slot] {
            Some(p)
                if p.species == m.species && m.species == sim::species::SpeciesId::BRACKENMAW =>
            {
                behind(p.pos, m.pos, alpha)
            }
            _ => [0.0; 3],
        };
        let Some(mut c) = creature(round, moved) else {
            continue;
        };
        c.key = 0x100_0000 | m.species.0 as u32;
        c.health = m.health;
        c.full = m.sp().health().max(1);
        c.poise =
            (m.sp().poise_max() > 0).then(|| m.poise.max(0) as f32 / m.sp().poise_max() as f32);
        c.big = true;
        c.hunting = hunt;
        c.fighting = true;
        out[slot] = Some(c);
    }
    // The Veilstalker's mimic is drawn as the creature, so it wears the
    // creature's bar: a decloak with none would give itself away.
    if let (Some((mimic, strength)), Some(real)) = (cur.apparition(), cur.monsters[0]) {
        if strength.raw() >= 1 << 15 && out[MAX_MONSTERS - 1].is_none() {
            let rig = mimic.rig();
            if let Some(mut c) = creature(round_monster(&mimic, &rig, |_| true), [0.0; 3]) {
                c.key = 0x200_0000 | real.species.0 as u32;
                c.health = real.health;
                c.full = real.sp().health().max(1);
                c.poise = (real.sp().poise_max() > 0)
                    .then(|| real.poise.max(0) as f32 / real.sp().poise_max() as f32);
                c.big = true;
                c.hunting = hunt;
                c.fighting = true;
                out[MAX_MONSTERS - 1] = Some(c);
            }
        }
    }

    if cur.pack.is_some() {
        let species = cur.critters.species;
        let sp = cur.critters.sp();
        for slot in 0..MAX_CRITTERS {
            let c = &cur.critters[slot];
            // A course's target says what is left on its own face.
            if !c.alive() || c.has(sim::critter::flag::TARGET) {
                continue;
            }
            let body = c.body(sp);
            let mut round = Round::NONE;
            let half = f(body.half_len).max(f(body.half_wid));
            let foot = v(body.foot);
            round.take([foot[0], foot[1] + half, foot[2]], half);
            round.lo[1] = foot[1];
            round.hi[1] = f(body.crown());
            let was = &prev.critters[slot];
            let moved = if was.present() && was.kind == c.kind {
                behind(was.pos, c.pos, alpha)
            } else {
                [0.0; 3]
            };
            let Some(mut bar) = creature(round, moved) else {
                continue;
            };
            bar.key = 0x300_0000 | (species.0 as u32) << 8 | c.kind as u32;
            bar.health = c.health as i32;
            bar.full = sim::critter::stat(sp, c.kind, CritterField::Health).max(1);
            bar.hunting = hunt;
            bar.fighting = matches!(c.state, is::STARTUP | is::ACTIVE | is::RECOVERY);
            out[CRITTERS_AT + slot] = Some(bar);
        }
    }

    if cur.bred.on {
        let origin = cur.map_origin();
        let now = cur.frame as i32;
        // The terrain is only wanted for where a swarm's members are.
        let mut ground = None;
        for (slot, l) in cur.bred.live.iter().enumerate() {
            if !l.alive() {
                continue;
            }
            let mut round = Round::NONE;
            if bred::swarm_of(l).is_some() {
                let mut members = [sim::V3::ZERO; bred::SWARM_TOTAL];
                let place = ground.get_or_insert_with(|| cur.terrain());
                let n = bred::swarm_members(l, now, place, &mut members);
                let half = bred::member_half(l.kind as usize);
                let (flat, up) = if bred::is_herd(l) {
                    let long = f(sim::tuning::herd_long_each());
                    (long * 0.5, long * 0.5)
                } else {
                    (f(half.x).max(f(half.y)), f(half.z))
                };
                for m in &members[..n] {
                    let p = v(*m);
                    round.take([p[0], p[1] + up, p[2]], flat);
                }
            } else {
                let mut balls = [(sim::V3::ZERO, sim::Fx::ZERO); bred::MAX_BALLS];
                let n = bred::balls(l, now, origin, &mut balls);
                for (at, r) in &balls[..n] {
                    round.take(v(*at), f(*r));
                }
            }
            let Some(mut bar) = creature(round, [0.0; 3]) else {
                continue;
            };
            let kind = l.kind as usize;
            bar.key = 0x400_0000 | kind as u32;
            bar.health = l.health as i32;
            bar.full = bred::health_of(kind).max(1);
            bar.fighting = l.act == 3;
            bar.hunting = l.act == 3 || l.brain.pursuit != sim::pursuit::Pursuit::NONE;
            out[BRED_AT + slot] = Some(bar);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// What a hit leaves behind
// ---------------------------------------------------------------------------

/// What the renderer remembers of one creature.
#[derive(Clone, Copy, Debug, Default)]
struct Track {
    key: u32,
    /// The most it has been seen with: a fight may set a pool of its own.
    full: i32,
    /// The least health seen lately: only a fall below it is a new hit, so a
    /// rollback that takes a hit back and lands it again shows it once.
    low: i32,
    low_frame: u32,
    /// The last simulation frame it was seen on.
    seen: u32,
    share: f32,
    ghost: f32,
    hold: u16,
    flash: u16,
    /// The health it had last frame, the health at which the mend began and
    /// the frames the mend has left to show.
    last: i32,
    mend_base: i32,
    mend: u16,
    /// A mend has begun and nothing has ended it (a hit, a reset, whole).
    mended: bool,
}

/// How one bar is filled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fill {
    pub share: f32,
    /// Where the pale slice ends; the share itself when there is none.
    pub ghost: f32,
    /// One as it is struck, falling to nought.
    pub flash: f32,
    pub hurt: bool,
    /// Where the regained part begins, as a share of the bar, and how strongly
    /// it is drawn (a slow pulse, 0 to 1); nought when it is not mending.
    pub mended_from: f32,
    pub mending: f32,
}

/// The renderer's memory of every bar. Fed going forward only: the clock is
/// the simulation frame, and frames run again advance nothing.
#[derive(Clone, Debug)]
pub struct Memory {
    tracks: [Track; SLOTS],
    frame: u32,
}

impl Default for Memory {
    fn default() -> Memory {
        Memory {
            tracks: [Track::default(); SLOTS],
            frame: 0,
        }
    }
}

impl Memory {
    pub fn update(&mut self, frame: u32, creatures: &Creatures) -> [Option<Fill>; SLOTS] {
        // Far back is a new fight (or a long step back), not a rollback.
        if frame + REWIND < self.frame {
            *self = Memory::default();
        }
        let passed = frame.saturating_sub(self.frame).min(600) as u16;
        self.frame = self.frame.max(frame);
        let now = self.frame;
        std::array::from_fn(|i| {
            let t = &mut self.tracks[i];
            for _ in 0..passed {
                t.mend = t.mend.saturating_sub(1);
                if t.hold > 0 {
                    t.hold -= 1;
                } else {
                    t.ghost = (t.ghost - GHOST_DRAIN).max(t.share);
                }
                t.flash = t.flash.saturating_sub(1);
            }
            let c = creatures[i]?;
            if t.key != c.key || now.saturating_sub(t.seen) > REWIND {
                *t = Track {
                    key: c.key,
                    full: c.full.max(c.health),
                    low: c.health,
                    low_frame: now,
                    last: c.health,
                    ..Track::default()
                };
                t.share = c.health.max(0) as f32 / t.full.max(1) as f32;
                t.ghost = t.share;
            }
            t.seen = now;
            t.full = t.full.max(c.full).max(c.health);
            let share = c.health.max(0) as f32 / t.full.max(1) as f32;
            if c.health < t.low {
                t.ghost = t.ghost.max(t.low.max(0) as f32 / t.full.max(1) as f32);
                t.low = c.health;
                t.low_frame = now;
                t.hold = GHOST_HOLD;
                t.flash = FLASH;
            } else if c.health == t.low {
                t.low_frame = now;
            } else if now - t.low_frame > REWIND {
                t.low = c.health;
                t.low_frame = now;
                t.ghost = share;
            }
            // A small rise is a mend: the regained part, from where the mend
            // began to where it stands, keeps its own colour **until the next
            // hit, or it is whole**, so a hunter who comes back reads at a
            // glance what it got back while he was gone. It pulses only while
            // health is actually rising; otherwise it is still. A rise that is a
            // whole reset is not a mend.
            let rise = c.health - t.last;
            if rise > 0 && (rise as f32) <= MEND_MOST * t.full.max(1) as f32 {
                if !t.mended {
                    t.mend_base = t.last;
                    t.mended = true;
                }
                t.mend = MEND_HOLD;
            } else if rise != 0 {
                t.mended = false;
                t.mend = 0;
            }
            if c.health >= t.full {
                t.mended = false;
            }
            t.last = c.health;
            let beat = (now % MEND_PULSE) as f32 / MEND_PULSE as f32;
            let mending = if !t.mended {
                0.0
            } else if t.mend > 0 {
                0.6 + 0.4 * (beat * std::f32::consts::TAU).sin()
            } else {
                MEND_STILL
            };
            t.share = share;
            t.ghost = t.ghost.max(share);
            Some(Fill {
                share,
                ghost: t.ghost,
                flash: t.flash as f32 / FLASH as f32,
                hurt: c.health < t.full,
                mended_from: t.mend_base.max(0) as f32 / t.full.max(1) as f32,
                mending,
            })
        })
    }
}

// ---------------------------------------------------------------------------
// Where they go on the screen
// ---------------------------------------------------------------------------

/// A creature as the camera sees it: pixels, `y` down.
#[derive(Clone, Copy, Debug)]
pub struct Projected {
    /// The crown, if it is in front of the camera.
    pub crown: Option<[f32; 2]>,
    /// The rectangle round what of its box is in front of the camera.
    pub lo: [f32; 2],
    pub hi: [f32; 2],
    /// Metres from the camera to the crown.
    pub away: f32,
}

/// A bar to paint: its top left corner and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bar {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub alpha: f32,
    pub fill: Fill,
    pub poise: Option<f32>,
    /// Held at the screen's edge, its creature's crown being off it.
    pub held: bool,
}

impl Bar {
    fn overlaps(&self, o: &Bar) -> bool {
        self.x < o.x + o.w + 2.0
            && o.x < self.x + self.w + 2.0
            && self.y < o.y + o.h + POISE_HIGH + 3.0
            && o.y < self.y + self.h + POISE_HIGH + 3.0
    }
}

/// How far off a hurt first-hunt animal's bar still shows, in metres from the
/// camera (which is about nine behind the fighter): the mend needs the animal
/// 30 m from any fighter, and its green is to be seen from a little further
/// than that.
pub const RANGE_MENDING: f32 = 50.0;

/// Is it far enough off to have no bar at all?
pub fn too_far(c: &Creature, away: f32) -> bool {
    let hurt_quarry =
        c.key == 0x400_0000 | sim::breed::homes::FIRST_HUNT as u32 && c.health < c.full;
    !c.hunting && away > if hurt_quarry { RANGE_MENDING } else { RANGE }
}

/// The highest a bar may sit at `x`: under the screen's edge, and under the
/// player's own HUD on the left.
fn ceiling(x: f32, k: f32) -> f32 {
    [HUD_TOP, HUD]
        .into_iter()
        .filter(|corner| x < corner[0] * k)
        .fold(MARGIN * k, |y, corner| y.max(corner[1] * k))
}

/// Put the bars on a screen `size` pixels wide and tall. Those struck or
/// hurt are placed first, then the nearest; a thin bar that would lie on one
/// already placed is left out, and a full one is stacked above it.
pub fn layout(
    size: [f32; 2],
    creatures: &Creatures,
    fills: &[Option<Fill>; SLOTS],
    seen: &[Option<Projected>; SLOTS],
) -> [Option<Bar>; SLOTS] {
    layout_of(SIZES, size, creatures, fills, seen)
}

/// The player's own fighter on the screen, pixels: what no bar lies on.
#[derive(Clone, Copy, Debug)]
pub struct Own {
    pub lo: [f32; 2],
    pub hi: [f32; 2],
}

/// How long, in simulation frames, a bar stays lifted off the fighter after
/// the two have come apart.
pub const HOLD: u32 = 24;
/// The air kept between a lifted bar and the fighter's head, and how much
/// further apart a lifted one has to come before it counts as apart. Pixels
/// at 760 tall.
const NEAR: f32 = 8.0;

/// **In a pack a bar stays with its animal**: with this many small bodies'
/// full bars up, none is lifted off the fighter -- lifted, they piled up in
/// the air away from their animals -- and one that comes over the fighter
/// goes as faint as this, from `NEAR_FADE` pixels off.
pub const PACK: usize = 2;
pub const FAINT: f32 = 0.3;
const NEAR_FADE: f32 = 16.0;

/// **What keeps a lifted bar from flickering**: the frame each slot is held
/// lifted until.
#[derive(Clone, Copy, Debug)]
pub struct Steady {
    until: [u32; SLOTS],
    /// And the same for there being a pack.
    pack: u32,
}

impl Default for Steady {
    fn default() -> Steady {
        Steady {
            until: [0; SLOTS],
            pack: 0,
        }
    }
}

/// How plainly a bar is seen beside the fighter: whole when it is clear of
/// them, [`FAINT`] on them, and by the gap between.
fn beside(bar: &Bar, own: Own, k: f32) -> f32 {
    let gap = (own.lo[0] - bar.x - bar.w)
        .max(bar.x - own.hi[0])
        .max(own.lo[1] - bar.y - bar.h)
        .max(bar.y - own.hi[1]);
    FAINT + (1.0 - FAINT) * (gap / (NEAR_FADE * k)).clamp(0.0, 1.0)
}

impl Steady {
    /// Whether there is a pack, `full` small bodies' full bars being up: held
    /// for [`HOLD`] frames, as a lift is.
    fn packed(&mut self, full: usize, frame: u32) -> bool {
        if full >= PACK {
            self.pack = frame + HOLD;
        }
        self.pack > frame && self.pack - frame <= HOLD
    }

    /// Where `bar` (with `room` over it) goes: itself, or over the head of
    /// `own` while it would lie on them and for [`HOLD`] frames after.
    fn lift(&mut self, slot: usize, bar: &Bar, room: f32, own: Own, frame: u32, k: f32) -> f32 {
        let until = self.until[slot];
        // A clock that has gone back holds nothing.
        let held = until > frame && until - frame <= HOLD;
        let grow = if held { 2.0 * NEAR * k } else { 0.0 };
        let on = bar.x < own.hi[0] + grow
            && bar.x + bar.w > own.lo[0] - grow
            && bar.y - room < own.hi[1] + grow
            && bar.y + bar.h > own.lo[1] - grow;
        if on {
            self.until[slot] = frame + HOLD;
        }
        if on || held {
            bar.y.min(own.lo[1] - NEAR * k - bar.h)
        } else {
            bar.y
        }
    }
}

/// The same, with bars of these sizes.
pub fn layout_of(
    sizes: Sizes,
    size: [f32; 2],
    creatures: &Creatures,
    fills: &[Option<Fill>; SLOTS],
    seen: &[Option<Projected>; SLOTS],
) -> [Option<Bar>; SLOTS] {
    layout_under(0.0, sizes, size, creatures, fills, seen)
}

/// The same, leaving `room` pixels (at 760 tall) clear over every bar for
/// what stands there: a running total (`crate::hits`). A bar against the top
/// of the screen, or under the player's own, comes down by as much.
pub fn layout_under(
    room: f32,
    sizes: Sizes,
    size: [f32; 2],
    creatures: &Creatures,
    fills: &[Option<Fill>; SLOTS],
    seen: &[Option<Projected>; SLOTS],
) -> [Option<Bar>; SLOTS] {
    let mut steady = Steady::default();
    layout_clear(
        room,
        sizes,
        size,
        creatures,
        fills,
        seen,
        None,
        &mut steady,
        0,
    )
}

/// The same, and **no bar lies on the player's own fighter** (or, in a
/// [`PACK`], lies there faintly): `own` is their
/// box on the screen (none when they are off it) and `frame` the simulation's.
#[allow(clippy::too_many_arguments)]
pub fn layout_clear(
    room: f32,
    sizes: Sizes,
    size: [f32; 2],
    creatures: &Creatures,
    fills: &[Option<Fill>; SLOTS],
    seen: &[Option<Projected>; SLOTS],
    own: Option<Own>,
    steady: &mut Steady,
    frame: u32,
) -> [Option<Bar>; SLOTS] {
    let k = (size[1] / 760.0).clamp(0.6, 2.5);
    let room = room * k;
    let mut order = [(0u8, 0.0f32, 0usize); SLOTS];
    let mut n = 0;
    for i in 0..SLOTS {
        let (Some(c), Some(fill), Some(p)) = (creatures[i], fills[i], seen[i]) else {
            continue;
        };
        // Wholly off the screen.
        if p.hi[0] < 0.0 || p.lo[0] > size[0] || p.hi[1] < 0.0 || p.lo[1] > size[1] {
            continue;
        }
        if too_far(&c, p.away) {
            continue;
        }
        let rank = if fill.flash > 0.0 {
            0
        } else if fill.hurt || c.big {
            1
        } else if c.fighting {
            2
        } else {
            3
        };
        order[n] = (rank, p.away, i);
        n += 1;
    }
    order[..n].sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let small =
        |&&(rank, _, i): &&(u8, f32, usize)| rank < 3 && creatures[i].is_some_and(|c| !c.big);
    let pack = steady.packed(order[..n].iter().filter(small).count(), frame);
    // One total may pass over a neighbour's bar: leaving its room between
    // them is what sent a pack's bars up the screen.
    let between = if pack { 0.0 } else { room };
    let mut out: [Option<Bar>; SLOTS] = [None; SLOTS];
    for &(rank, _, i) in &order[..n] {
        let (Some(c), Some(fill), Some(p)) = (creatures[i], fills[i], seen[i]) else {
            continue;
        };
        let full = rank < 3;
        let [w, h] = match (full, c.big) {
            (false, _) => sizes.thin,
            (true, true) => sizes.wide,
            (true, false) => sizes.body,
        };
        let (w, h) = (w * k, h * k);
        let (cx, cy) = match p.crown {
            Some([x, y]) => (x, y - LIFT * k),
            // The crown is behind the camera: it is overhead.
            None => ((p.lo[0].max(0.0) + p.hi[0].min(size[0])) * 0.5, 0.0),
        };
        let margin = MARGIN * k;
        let x = (cx - w * 0.5).clamp(margin, (size[0] - margin - w).max(margin));
        let mut y = cy - h;
        let held = p.crown.is_none() || y < margin || (cx - w * 0.5 - x).abs() > 0.5;
        y = y.clamp(margin, (size[1] - margin - h).max(margin));
        let mut bar = Bar {
            x,
            y,
            w,
            h,
            alpha: if full { 1.0 } else { THIN_ALPHA },
            fill,
            poise: c.poise.filter(|_| full),
            held,
        };
        // Off the player's own fighter first, then held on the screen.
        if let Some(own) = own.filter(|_| c.big || !pack) {
            bar.y = steady.lift(i, &bar, room, own, frame, k);
        }
        // The corner is the player's own, for what stands over the bar too.
        let wanted = bar.y;
        bar.y = bar.y.max(ceiling(bar.x, k) + room);
        // A thin bar (unhurt, not fighting) that the player's own corner would
        // push far down from its creature is left out: it would read as a bar
        // over nothing. The creature gets its bar when it is hurt or fights.
        if !full && bar.x < HUD[0] * k && bar.y - wanted > STRAY * k {
            continue;
        }
        // Stacked upward, and downward once there is no room above.
        let (mut clear, mut down) = (false, false);
        let step = bar.h + POISE_HIGH + 3.0 + between;
        for _ in 0..8 {
            let tall = |b: &Bar| Bar {
                y: b.y - between,
                h: b.h + between,
                ..*b
            };
            let Some(under) = out.iter().flatten().find(|o| tall(&bar).overlaps(&tall(o))) else {
                clear = true;
                break;
            };
            if !full {
                break;
            }
            let up = under.y - step;
            down |= up < ceiling(bar.x, k) + room;
            bar.y = if down {
                under.y + under.h + POISE_HIGH + 3.0 + between
            } else {
                up
            };
        }
        if let Some(own) = own.filter(|_| pack) {
            bar.alpha *= beside(&bar, own, k);
        }
        if clear || full {
            out[i] = Some(bar);
        }
    }
    out
}
