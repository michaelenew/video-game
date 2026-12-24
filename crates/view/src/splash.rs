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
    /// A crawl's hand going in: a small one, made from the stride
    /// ([`hand_entry`]) and saying nothing.
    Hand,
}

impl Kind {
    /// How long its mark lasts, simulation frames.
    pub fn life(self) -> u32 {
        match self {
            Kind::Shot => 50,
            Kind::Spent => 46,
            Kind::Dive => 54,
            Kind::Hand => 18,
        }
    }
}

/// Two of a kind this close in place and time are one: a fan's blades going in
/// side by side, or a crossing a rollback moved by a frame or two.
const SAME_PLACE: f32 = 0.7;
const SAME_TIME: u32 = 10;
/// Run out under water, a mark is wide and soft: a fan's five would lie on one
/// another as one crowded sheet.
const SAME_BOIL: f32 = 2.4;

/// A shot that goes in and runs out this close to where it went in, and this
/// soon after, is one thing to the eye: metres along the water, and frames.
const ECHO_REACH: f32 = 4.0;
const ECHO_TIME: u32 = 30;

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
        let near = match mark.kind {
            Kind::Spent => SAME_BOIL,
            _ => SAME_PLACE,
        };
        let same = |m: &Mark| {
            let d = [0, 1, 2].map(|k| m.at[k] - mark.at[k]);
            m.kind == mark.kind
                && m.born.abs_diff(mark.born) <= SAME_TIME
                && d.iter().map(|v| v * v).sum::<f32>() < near * near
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

    /// Whether slot `i` is a run-out right after, and close to, a shot going
    /// in: to be drawn as next to nothing over that splash. The entry is read
    /// even after its own mark has finished showing.
    pub fn echo(&self, i: usize) -> bool {
        let Some(spent) = self.all[i].filter(|m| m.kind == Kind::Spent) else {
            return false;
        };
        self.all.iter().flatten().any(|shot| {
            let (x, z) = (shot.at[0] - spent.at[0], shot.at[2] - spent.at[2]);
            shot.kind == Kind::Shot
                && spent.born >= shot.born
                && spent.born - shot.born <= ECHO_TIME
                && x * x + z * z <= ECHO_REACH * ECHO_REACH
        })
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
    /// The crown of spray, with the jet standing in the middle of it: the
    /// height is the jet's, which is what is seen from across the lake.
    pub crown_radius: f32,
    pub crown_height: f32,
    /// Drops flung out and falling back.
    pub drops_radius: f32,
    pub drops_height: f32,
    /// The pale boil over a shot run out under water.
    pub boil_radius: f32,
    /// The ring of broken foam, and how much of it is left.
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
                crown_radius: 0.34 + 0.72 * out(spray),
                // Already standing on its first frame.
                crown_height: 1.55 * leap(0.12 + 0.88 * (age / 32.0), 0.3),
                drops_radius: 0.2 + 1.25 * spray,
                drops_height: 1.35 * leap(0.08 + 0.92 * (age / 36.0), 0.45),
                ring_radius: 0.5 + 1.7 * out(t),
                ring_cover: fade(0.45),
                spray_cover: 1.0 - ((age - 22.0) / 14.0).clamp(0.0, 1.0),
                ..Shape::default()
            }
        }
        // Nothing thrown up: bubbles rise, and where they reach the surface it
        // boils pale and a ring runs out from it.
        Kind::Spent => {
            let late = ((age - 6.0) / (kind.life() as f32 - 6.0)).clamp(0.0, 1.0);
            let risen = age >= 6.0;
            Shape {
                boil_radius: if risen { 0.3 + 0.3 * out(late) } else { 0.0 },
                ring_radius: if risen { 0.55 + 1.15 * out(late) } else { 0.0 },
                ring_cover: fade(0.6),
                spray_cover: fade(0.6),
                ..Shape::default()
            }
        }
        // A few drops and a small ring, gone before the next hand.
        Kind::Hand => Shape {
            crown_radius: 0.05 + 0.07 * out(t),
            crown_height: 0.14 * leap(0.15 + 0.85 * t, 0.3),
            drops_radius: 0.06 + 0.14 * t,
            drops_height: 0.16 * leap(0.1 + 0.9 * t, 0.4),
            ring_radius: 0.1 + 0.25 * out(t),
            ring_cover: fade(0.3),
            spray_cover: fade(0.5),
            ..Shape::default()
        },
        // Low and open (the mesh): a few drops where it began and two lines
        // of foam, so the swimmer is seen.
        Kind::Dive => {
            let spray = (age / 30.0).min(1.0);
            Shape {
                crown_radius: 0.45 + 0.45 * out(spray),
                crown_height: 0.5 * leap(0.12 + 0.88 * (age / 30.0), 0.3),
                // No ring of its own: `ring_cover` is the wake's.
                ring_cover: fade(0.3),
                spray_cover: 1.0 - ((age - 18.0) / 14.0).clamp(0.0, 1.0),
                ..Shape::default()
            }
        }
    }
}

/// **How much larger a mark is drawn for being far from the eye**, `metres`
/// away: nothing near, so a splash at hand is its own size, and held to a
/// limit, so it never claims much more water than it happened on. Only the
/// size grows; the centre stays where it happened. A dive is the player's own
/// body and does not grow.
pub fn grown(kind: Kind, metres: f32) -> f32 {
    let (from, most) = match kind {
        Kind::Shot => (12.0, 1.5),
        // Fainter to begin with, and lying flat: seen at a slant.
        Kind::Spent => (9.0, 2.0),
        Kind::Dive | Kind::Hand => return 1.0,
    };
    (metres / from).clamp(1.0, most)
}

/// How far along its travel a dive's wake reaches at `age`, metres: it
/// follows the swimmer, who sets off fast and slows as the water drags.
pub fn wake_length(mark: &Mark, age: f32) -> f32 {
    if mark.kind != Kind::Dive {
        return 0.0;
    }
    let speed = (mark.travel[0].powi(2) + mark.travel[1].powi(2)).sqrt();
    (speed * 0.23 * (1.0 - 0.93f32.powf(age.max(0.0)))).min(4.0)
}

/// Where a crawl's hand goes in, from the swimmer's feet in the reference
/// body's metres: out to its side, and ahead.
pub const HAND_IN: [f32; 2] = [0.3, 0.95];

/// Slower than this, metres a second, and nobody is crawling.
const CRAWLING: f32 = 1.5;

/// **The splash of a hand going in**, if seat `seat`'s did between `before`
/// and `after`: the stride passed the start of the right arm's stroke or,
/// half a cycle on, the left's (`crate::swim`).
pub fn hand_entry(before: &sim::World, after: &sim::World, seat: usize) -> Option<Mark> {
    let (a, b) = (&before.players[seat], &after.players[seat]);
    // Which arm: the stride is a 16-bit cycle.
    let (was, is) = (a.stride >> 15, b.stride >> 15);
    if was == is || !matches!(b.action, sim::state::Action::Free) || !after.is_present(seat) {
        return None;
    }
    let (vx, vz) = (b.vel.x.to_f32_for_render(), b.vel.z.to_f32_for_render());
    let speed = (vx * vx + vz * vz).sqrt();
    let (fx, fz) = (
        b.facing.x.to_f32_for_render(),
        b.facing.z.to_f32_for_render(),
    );
    // Backward it sculls (`interp::swims_backward`).
    if speed < CRAWLING || vx * fx + vz * fz < -0.5 * speed {
        return None;
    }
    let ground = after.terrain();
    if !sim::water::afloat(b, &ground) {
        return None;
    }
    let scale = crate::skeleton::build_for(b.class).scale;
    let (side, ahead) = (HAND_IN[0] * scale, HAND_IN[1] * scale);
    // The pose's right arm at the wrap, its left half way.
    let side = if is == 0 { side } else { -side };
    let (dx, dz) = (vx / speed, vz / speed);
    let origin = after.map_origin();
    let at = |v: sim::Fx| v.to_f32_for_render();
    let surface = at(b.pos.y) + at(sim::tuning::water_float()) + at(origin.y);
    Some(Mark {
        kind: Kind::Hand,
        born: after.frame,
        at: [
            at(b.pos.x) + at(origin.x) + side * dz + ahead * dx,
            surface,
            at(b.pos.z) + at(origin.z) - side * dx + ahead * dz,
        ],
        surface,
        travel: [0.0, 0.0],
    })
}

/// Frames between the rings of a treading swimmer's hands: a quarter of its
/// scull.
const SCULL_RING: u32 = 24;
/// The depths, metres, at which a wading leg breaks the surface and leaves a
/// ring where it goes in.
const SHINS: (f32, f32) = (0.15, 0.85);
/// Slower than this, metres a second, a wader leaves no rings.
const STRIDING: f32 = 1.0;

/// **The small rings of a body in the water that is not crawling**: at the
/// hands of one treading, turn about, and at the shins of one striding
/// through the shallows, once a footfall.
pub fn stirred(before: &sim::World, after: &sim::World, seat: usize) -> Option<Mark> {
    let (a, b) = (&before.players[seat], &after.players[seat]);
    if !after.valley.on
        || !matches!(b.action, sim::state::Action::Free)
        || !after.is_present(seat)
        || b.health <= 0
    {
        return None;
    }
    let at = |v: sim::Fx| v.to_f32_for_render();
    let (vx, vz) = (at(b.vel.x), at(b.vel.z));
    let speed = (vx * vx + vz * vz).sqrt();
    let scale = crate::skeleton::build_for(b.class).scale;
    let ground = after.terrain();
    let swimming = sim::water::afloat(b, &ground);
    let (left, side, ahead) = if swimming {
        if speed >= CRAWLING || after.frame % SCULL_RING != 0 {
            return None;
        }
        (after.frame / SCULL_RING % 2 == 0, 0.72, 0.15)
    } else {
        // A footfall is half a cycle of the stride.
        if !b.grounded || speed < STRIDING || a.stride >> 15 == b.stride >> 15 {
            return None;
        }
        (b.stride >> 15 == 0, 0.16, 0.3)
    };
    let water = sim::water::wet(&ground, b.pos)?;
    if !swimming && !(SHINS.0..=SHINS.1).contains(&at(water.depth)) {
        return None;
    }
    let side = if left { -side } else { side } * scale;
    let ahead = ahead * scale;
    let (fx, fz) = (at(b.facing.x), at(b.facing.z));
    let origin = after.map_origin();
    let surface = at(water.surface) + at(origin.y);
    Some(Mark {
        kind: Kind::Hand,
        born: after.frame,
        at: [
            at(b.pos.x) + at(origin.x) + side * fz + ahead * fx,
            surface,
            at(b.pos.z) + at(origin.z) - side * fx + ahead * fz,
        ],
        surface,
        travel: [0.0, 0.0],
    })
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
        // A boil is wider: two blades of a fan run out side by side are one.
        let under = |x| Mark {
            kind: Kind::Spent,
            ..mark(200, x)
        };
        assert!(m.add(under(30.0)));
        assert!(!m.add(under(31.8)));
        assert!(m.add(under(33.0)));
    }

    #[test]
    fn a_run_out_beside_its_own_splash_is_an_echo() {
        let mut m = Marks::default();
        let under = |born, x| Mark {
            kind: Kind::Spent,
            ..mark(born, x)
        };
        m.add(mark(100, 0.0));
        m.add(under(110, 3.0));
        m.add(under(110, 9.0));
        m.add(under(160, 0.0));
        let echoes: Vec<bool> = (0..4).map(|i| m.echo(i)).collect();
        assert_eq!(echoes, [false, true, false, false]);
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
        assert!(s.crown_height > 0.8, "{s:?}");
        let end = shape(Kind::Shot, Kind::Shot.life() as f32);
        assert!(end.crown_height == 0.0 && end.ring_cover == 0.0, "{end:?}");
        assert!(Kind::Shot.life() <= 60);
        // Under the water, nothing is thrown up.
        let under = shape(Kind::Spent, 16.0);
        assert!(under.crown_height == 0.0 && under.boil_radius > 0.0);
    }

    #[test]
    fn distance_grows_a_mark_only_within_its_limit() {
        for kind in [Kind::Shot, Kind::Spent, Kind::Dive] {
            assert_eq!(grown(kind, 4.0), 1.0);
            assert!((1.0..=2.0).contains(&grown(kind, 500.0)));
        }
        assert!(grown(Kind::Spent, 22.0) > 1.5);
    }

    #[test]
    fn a_wake_follows_the_swimmer() {
        let mut m = mark(0, 0.0);
        m.kind = Kind::Dive;
        m.travel = [10.7, 0.0];
        assert_eq!(wake_length(&m, 0.0), 0.0);
        let (early, late) = (wake_length(&m, 10.0), wake_length(&m, 40.0));
        assert!(early > 1.0 && late > early && late < 2.6, "{early} {late}");
    }
}
