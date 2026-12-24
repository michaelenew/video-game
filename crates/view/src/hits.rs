//! **What a hit looks like in numbers**, the pure half, for trying (the owner,
//! 2026-12-24: "fighting well and missing every shot feel mostly the same
//! until the thing dies"). Behind one switch, `--hits`, and off without it:
//!
//! - `stream`: every hit throws its number up from the body it struck, a
//!   bigger blow a bigger number, so nine fast hits are a column;
//! - `small`: one small number at the body, and beside its bar a running total
//!   that settles once nothing has landed for a second.
//!
//! Both have the crosshair answer: a tick for a hit, and a small opening for a
//! swing that met nothing.
//!
//! A hit is a creature's health going below the least it has lately been, the
//! rule `bars::Memory` has, so a rollback that lands a hit again shows it
//! once. Fed every simulated frame, so two hits in one picture are two
//! numbers. Nothing here is in the `World` and nothing allocates.

use crate::bars::{self, CRITTERS_AT, Creature, REWIND, SLOTS};
use sim::World;
use sim::state::Action;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Style {
    #[default]
    Off,
    Stream,
    Small,
}

impl Style {
    pub fn parse(s: &str) -> Style {
        match s {
            "stream" => Style::Stream,
            "small" => Style::Small,
            _ => Style::Off,
        }
    }
}

// --- Every number of the look, in one place: pixels on a screen 760 tall, --
// --- and simulated frames. --------------------------------------------------

/// Numbers in the air at once; the oldest goes first.
pub const NUMBERS: usize = 32;
/// How long one is up, and how far it rises a frame.
pub const UP: u32 = 55;
pub const RISE: f32 = 2.6;
/// The lightest blow's number and the heaviest's.
pub const SIZE: [f32; 2] = [21.0, 42.0];
/// From this share of the heaviest blow it is a heavy one, and coloured so.
pub const HEAVY: f32 = 0.6;
/// The small style's number.
pub const SMALL: f32 = 17.0;
/// Where a column's numbers stand to either side, one after another.
const ASIDE: [f32; 6] = [0.0, 24.0, -20.0, 12.0, -30.0, 32.0];
/// The running total settles after this long without a hit, then fades.
pub const SETTLE: u32 = 60;
pub const FADE: u32 = 30;
/// The crosshair's tick for a hit, and its opening for a miss.
pub const TICK: u32 = 9;
pub const MISS: u32 = 14;

#[derive(Clone, Copy, Debug)]
struct Number {
    at: [f32; 3],
    born: u32,
    amount: i32,
    share: f32,
    aside: f32,
}

/// One number to paint: over a point in the world, moved by `off` pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub at: [f32; 3],
    pub off: [f32; 2],
    pub amount: i32,
    pub size: f32,
    pub alpha: f32,
    pub heavy: bool,
}

/// What is remembered of one creature.
#[derive(Clone, Copy, Debug, Default)]
struct Track {
    key: u32,
    low: i32,
    low_frame: u32,
    seen: u32,
    /// Where on it a number starts, when last seen alive.
    at: [f32; 3],
    /// Hits in the column now going up, for standing them aside.
    column: u32,
    total: i32,
    last: Option<u32>,
}

#[derive(Clone, Debug)]
pub struct Hits {
    tracks: [Track; SLOTS],
    numbers: [Option<Number>; NUMBERS],
    next: usize,
    frame: u32,
    /// The heaviest blow yet, which the others are measured against.
    heaviest: i32,
    hit: Option<u32>,
    missed: Option<u32>,
    /// A swing is out, begun at this frame.
    swing: Option<u32>,
}

impl Default for Hits {
    fn default() -> Hits {
        Hits {
            tracks: [Track::default(); SLOTS],
            numbers: [None; NUMBERS],
            next: 0,
            frame: 0,
            heaviest: 1,
            hit: None,
            missed: None,
            swing: None,
        }
    }
}

/// The body in this slot has died and still lies there: the blow that killed
/// it took all it had left.
fn dead(w: &World, slot: usize) -> bool {
    if slot < CRITTERS_AT {
        w.monsters[slot].is_some_and(|m| !m.alive())
    } else if slot < bars::BRED_AT {
        let c = &w.critters[slot - CRITTERS_AT];
        w.pack.is_some() && c.present() && !c.alive()
    } else {
        let l = &w.bred.live[slot - bars::BRED_AT];
        w.bred.on && l.here() && !l.alive()
    }
}

/// Where on a body its numbers start: over its middle, two thirds up.
fn start(c: &Creature) -> [f32; 3] {
    [
        (c.lo[0] + c.hi[0]) * 0.5,
        c.lo[1] + (c.hi[1] - c.lo[1]) * 0.66,
        (c.lo[2] + c.hi[2]) * 0.5,
    ]
}

impl Hits {
    /// One simulated frame. `heaviest` is the hardest blow the fighter in
    /// `seat` has, so a light one looks light before a heavy one has landed.
    pub fn frame(&mut self, w: &World, seat: usize, heaviest: i32) {
        // Far back is a new fight, not a rollback.
        if w.frame + REWIND < self.frame {
            *self = Hits::default();
        }
        self.frame = self.frame.max(w.frame);
        self.heaviest = self.heaviest.max(heaviest);
        let now = self.frame;
        let creatures = bars::collect(w, w, 1.0);
        for (slot, c) in creatures.iter().enumerate() {
            let t = &mut self.tracks[slot];
            let lost = match c {
                Some(c) => {
                    if t.key != c.key || now.saturating_sub(t.seen) > REWIND {
                        *t = Track {
                            key: c.key,
                            low: c.health,
                            low_frame: now,
                            ..Track::default()
                        };
                    }
                    t.seen = now;
                    t.at = start(c);
                    let lost = t.low - c.health;
                    if lost >= 0 {
                        t.low = c.health;
                        t.low_frame = now;
                    } else if now - t.low_frame > REWIND {
                        // Up again for longer than any rollback: healed.
                        t.low = c.health;
                        t.low_frame = now;
                    }
                    lost
                }
                None if t.key != 0 && t.low > 0 && dead(w, slot) => std::mem::take(&mut t.low),
                None => 0,
            };
            if lost <= 0 {
                continue;
            }
            t.column = match t.last {
                Some(last) if now - last < UP => t.column + 1,
                _ => 0,
            };
            t.total = match t.last {
                Some(last) if now - last <= SETTLE => t.total + lost,
                _ => lost,
            };
            t.last = Some(now);
            self.heaviest = self.heaviest.max(lost);
            self.numbers[self.next] = Some(Number {
                at: t.at,
                born: now,
                amount: lost,
                share: lost as f32 / self.heaviest as f32,
                aside: ASIDE[t.column as usize % ASIDE.len()],
            });
            self.next = (self.next + 1) % NUMBERS;
            self.hit = Some(now);
        }
        self.swung(w, seat, now);
    }

    /// Whether the fighter's swing has just ended with nothing met. A move
    /// that threw something is not judged: it may still land.
    fn swung(&mut self, w: &World, seat: usize, now: u32) {
        let p = &w.players[seat];
        match p.action {
            Action::Active { .. } => {
                self.swing.get_or_insert(now);
                if p.hit_used {
                    self.hit = self.hit.max(self.swing);
                }
            }
            _ => {
                let Some(began) = self.swing.take() else {
                    return;
                };
                let thrown = w
                    .effects
                    .iter()
                    .flatten()
                    .any(|e| e.owner as usize == seat && u32::from(e.age) <= now - began + 1);
                let met = p.hit_used || self.hit.is_some_and(|h| h >= began);
                let done = matches!(p.action, Action::Recovery { .. } | Action::Free);
                if done && !met && !thrown {
                    self.missed = Some(now);
                }
            }
        }
    }

    /// The numbers in the air, `alpha` of a frame on.
    pub fn numbers(&self, style: Style, alpha: f32) -> impl Iterator<Item = Drawn> + '_ {
        self.numbers.iter().flatten().filter_map(move |n| {
            let age = self.frame.saturating_sub(n.born);
            if style == Style::Off || age >= UP {
                return None;
            }
            let age = age as f32 + alpha;
            let left = 1.0 - age / UP as f32;
            let (size, rise, aside) = match style {
                Style::Stream => (SIZE[0] + (SIZE[1] - SIZE[0]) * n.share, RISE, n.aside),
                _ => (SMALL, RISE * 0.5, n.aside * 0.5),
            };
            // It lands large and settles in five frames.
            let pop = 1.0 + 0.35 * (1.0 - age / 5.0).max(0.0);
            Some(Drawn {
                at: n.at,
                off: [aside, -rise * age],
                amount: n.amount,
                size: size * pop,
                alpha: (left * 3.0).min(1.0),
                heavy: style == Style::Stream && n.share >= HEAVY,
            })
        })
    }

    /// The running total by a creature's bar, and how strongly it is drawn.
    pub fn total(&self, style: Style, slot: usize) -> Option<(i32, f32)> {
        let t = &self.tracks[slot];
        let age = self.frame.saturating_sub(t.last?);
        (style == Style::Small && age < SETTLE + FADE).then(|| {
            let left = (SETTLE + FADE - age) as f32 / FADE as f32;
            (t.total, left.min(1.0))
        })
    }

    /// The crosshair's tick for a hit, one as it lands and falling to nought.
    pub fn tick(&self) -> f32 {
        fading(self.hit, self.frame, TICK)
    }

    /// Its opening for a swing that met nothing.
    pub fn miss(&self) -> f32 {
        fading(self.missed, self.frame, MISS)
    }
}

fn fading(at: Option<u32>, now: u32, over: u32) -> f32 {
    at.map_or(0.0, |at| {
        1.0 - now.saturating_sub(at).min(over) as f32 / over as f32
    })
}
