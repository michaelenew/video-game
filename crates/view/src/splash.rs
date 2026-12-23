//! **Where a shot went into the water, remembered for a second**: the marks
//! the game draws splashes from (`game::splash`) and the shape each takes as
//! it ages. Pure, so it is tested without a window.
//!
//! A mark is made from a sound cue the first time its frame is simulated
//! (`game::sound`), and aged by the simulation's frame after that. It is kept
//! in **map** coordinates (the world's plus `World::map_origin`), so a
//! crossing into the next place does not move it.

/// The most marks alive at once. A seventeenth takes the oldest's slot.
pub const MARKS: usize = 16;

/// What went in, and how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A shot crossing the surface: the loud one.
    Shot,
    /// A shot run out under the water: bubbles, and a soft ring over them.
    Spent,
    /// A swimmer throwing itself along: a splash and a wake.
    Dive,
}

impl Kind {
    /// How long its mark lasts, simulation frames.
    pub fn life(self) -> u32 {
        match self {
            Kind::Shot => 50,
            Kind::Spent => 46,
            Kind::Dive => 54,
        }
    }
}

/// Two of a kind this close in place and time are one: a fan's blades going in
/// side by side, or a crossing a rollback moved by a frame or two.
const SAME_PLACE: f32 = 0.7;
const SAME_TIME: u32 = 10;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub kind: Kind,
    /// The frame it happened on.
    pub born: u32,
    /// Where, in map metres: the crossing, or the point under the water.
    pub at: [f32; 3],
    /// The water's surface over it, in map metres.
    pub surface: f32,
    /// Metres a second along the water, x and z: a dive's wake. Zero else.
    pub travel: [f32; 2],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Marks {
    all: [Option<Mark>; MARKS],
}

impl Marks {
    /// Take `mark`, unless it is one already held. Says whether it was taken.
    pub fn add(&mut self, mark: Mark) -> bool {
        let same = |m: &Mark| {
            let d = [0, 1, 2].map(|k| m.at[k] - mark.at[k]);
            m.kind == mark.kind
                && m.born.abs_diff(mark.born) <= SAME_TIME
                && d.iter().map(|v| v * v).sum::<f32>() < SAME_PLACE * SAME_PLACE
        };
        if self.all.iter().flatten().any(same) {
            return false;
        }
        // An empty slot, else the oldest.
        let slot = (0..MARKS)
            .min_by_key(|&i| self.all[i].map_or(0, |m| m.born + 1))
            .unwrap_or(0);
        self.all[slot] = Some(mark);
        true
    }

    /// The world was put back to `frame`: what came after has not happened.
    pub fn rewound_to(&mut self, frame: u32) {
        for m in &mut self.all {
            if m.is_some_and(|m| m.born > frame) {
                *m = None;
            }
        }
    }

    pub fn clear(&mut self) {
        self.all = [None; MARKS];
    }

    /// What is in slot `i` and how old, in frames and a fraction, if it is
    /// showing at `now`.
    pub fn showing(&self, i: usize, now: f32) -> Option<(Mark, f32)> {
        let m = self.all[i]?;
        let age = now - m.born as f32;
        (age >= 0.0 && age < m.kind.life() as f32).then_some((m, age))
    }
}

/// **The shape of a mark at `age` frames**: sizes in metres, shares 0..1.
/// A radius or height of nought is a part not drawn.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Shape {
    /// The column thrown straight up: what is seen from across the lake.
    pub column: f32,
    pub column_width: f32,
    /// The crown of spray round it.
    pub crown_radius: f32,
    pub crown_height: f32,
    /// Drops flung out and falling back.
    pub drops_radius: f32,
    pub drops_height: f32,
    /// The flat ragged ring, and how much of it is left.
    pub ring_radius: f32,
    pub ring_cover: f32,
    /// How much of the spray is left.
    pub spray_cover: f32,
}

/// Up fast and down slower: nought at both ends, one at `peak` of the way.
fn leap(t: f32, peak: f32) -> f32 {
    if t <= 0.0 || t >= 1.0 {
        return 0.0;
    }
    let u = if t < peak {
        1.0 - t / peak
    } else {
        (t - peak) / (1.0 - peak)
    };
    1.0 - u * u
}

/// Out fast, then slowing.
fn out(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(2)
}

pub fn shape(kind: Kind, age: f32) -> Shape {
    let t = (age / kind.life() as f32).clamp(0.0, 1.0);
    // Full until well on, then gone.
    let fade = |from: f32| 1.0 - ((t - from) / (1.0 - from)).clamp(0.0, 1.0);
    match kind {
        Kind::Shot => {
            let spray = (age / 34.0).min(1.0);
            Shape {
                // Already standing on its first frame.
                column: 1.6 * leap(0.12 + 0.88 * (age / 28.0), 0.3),
                column_width: 0.34 * (1.0 - 0.5 * spray),
                crown_radius: 0.30 + 0.75 * out(spray),
                crown_height: 0.85 * leap(0.1 + 0.9 * (age / 34.0), 0.32),
                drops_radius: 0.2 + 1.25 * spray,
                drops_height: 1.35 * leap(0.08 + 0.92 * (age / 36.0), 0.45),
                ring_radius: 0.45 + 1.75 * out(t),
                ring_cover: fade(0.35),
                spray_cover: 1.0 - ((age - 20.0) / 16.0).clamp(0.0, 1.0),
            }
        }
        // Nothing thrown up: what shows is the ring, late by the time the
        // bubbles take to reach it.
        Kind::Spent => {
            let late = ((age - 8.0) / (kind.life() as f32 - 8.0)).clamp(0.0, 1.0);
            Shape {
                ring_radius: if age < 8.0 {
                    0.0
                } else {
                    0.45 + 1.2 * out(late)
                },
                ring_cover: 0.9 * fade(0.5),
                spray_cover: 0.85 * fade(0.5),
                ..Shape::default()
            }
        }
        Kind::Dive => {
            let spray = (age / 30.0).min(1.0);
            Shape {
                crown_radius: 0.55 + 0.6 * out(spray),
                crown_height: 0.6 * leap(0.12 + 0.88 * (age / 30.0), 0.3),
                drops_radius: 0.4 + 0.9 * spray,
                drops_height: 0.9 * leap(0.08 + 0.92 * (age / 32.0), 0.45),
                ring_radius: 0.6 + 1.3 * out(t),
                ring_cover: fade(0.35),
                spray_cover: 1.0 - ((age - 18.0) / 14.0).clamp(0.0, 1.0),
                ..Shape::default()
            }
        }
    }
}

/// How far along its travel a dive's wake reaches at `age`, metres: the
/// swimmer covers most of it in the dodge's own frames.
pub fn wake_length(mark: &Mark, age: f32) -> f32 {
    if mark.kind != Kind::Dive {
        return 0.0;
    }
    let speed = (mark.travel[0].powi(2) + mark.travel[1].powi(2)).sqrt();
    (speed * (age / 60.0).min(0.3)).min(4.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(born: u32, x: f32) -> Mark {
        Mark {
            kind: Kind::Shot,
            born,
            at: [x, 0.0, 0.0],
            surface: 0.0,
            travel: [0.0; 2],
        }
    }

    fn count(m: &Marks, now: f32) -> usize {
        (0..MARKS).filter(|&i| m.showing(i, now).is_some()).count()
    }

    #[test]
    fn one_crossing_is_one_mark() {
        let mut m = Marks::default();
        assert!(m.add(mark(100, 3.0)));
        // The same, and the same a frame later as a rollback might place it.
        assert!(!m.add(mark(100, 3.0)));
        assert!(!m.add(mark(102, 3.3)));
        // Somewhere else, and later at the same place: others.
        assert!(m.add(mark(100, 9.0)));
        assert!(m.add(mark(130, 3.0)));
        assert_eq!(count(&m, 130.0), 3);
    }

    #[test]
    fn it_ages_out_and_a_rewind_takes_it_back() {
        let mut m = Marks::default();
        m.add(mark(100, 0.0));
        assert_eq!(count(&m, 99.0), 0);
        assert_eq!(count(&m, 100.0), 1);
        assert_eq!(count(&m, 100.0 + Kind::Shot.life() as f32), 0);
        m.rewound_to(99);
        assert_eq!(count(&m, 101.0), 0);
    }

    #[test]
    fn a_full_pool_drops_the_oldest() {
        let mut m = Marks::default();
        for i in 0..MARKS as u32 + 1 {
            assert!(m.add(mark(100 + i, i as f32 * 5.0)));
        }
        let now = 100.0 + MARKS as f32;
        assert_eq!(count(&m, now), MARKS);
        assert!((0..MARKS).all(|i| m.showing(i, now).is_some_and(|(k, _)| k.born > 100)));
    }

    #[test]
    fn a_shot_stands_up_at_once_and_is_gone_in_a_second() {
        let s = shape(Kind::Shot, 3.0);
        assert!(s.column > 0.8 && s.crown_height > 0.4, "{s:?}");
        let end = shape(Kind::Shot, Kind::Shot.life() as f32);
        assert!(end.column == 0.0 && end.ring_cover == 0.0, "{end:?}");
        assert!(Kind::Shot.life() <= 60);
        // Under the water, nothing is thrown up, and it is softer.
        let under = shape(Kind::Spent, 16.0);
        assert!(under.column == 0.0 && under.crown_height == 0.0);
        assert!(under.ring_cover < s.ring_cover);
    }
}
