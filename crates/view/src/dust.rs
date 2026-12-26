//! **Dust where the ground breaks** (`sim::heave`,
//! `docs/design/exploration/0046_ground_that_breaks.md`): which puffs there
//! are on a frame, where, how big and how thick.
//!
//! **No memory.** Every puff is a function of the heave's record and the frame
//! number: its place is a hash of a spot on the line, and its age is asked of
//! the simulation -- how long ago the plate under it began
//! (`Heave::under`), how long since the ground broke open
//! (`Heave::opening`), how long since a clod landed or a tree lay down. So a
//! rollback moves no puff, and ground at rest has none.
//!
//! Places are the map's, in metres; heights are over the still ground, as
//! `view::heave`'s are.

use sim::Fx;
use sim::heave::{self, Heave};

/// The most puffs there are at once.
pub const MAX_PUFFS: usize = 60;
/// How far apart along the line the bank's spots are, metres.
const SPACING: f32 = 2.4;
/// The oldest a plate is asked about, frames: the latest a puff of it can
/// still be in the air.
const OLDEST: u32 = 240;
/// The smallest clod that raises any dust when it lands, metres across.
const BIG: f32 = 0.7;

/// One puff on a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Puff {
    /// Its middle: map x, height over the still ground, map z.
    pub at: [f32; 3],
    /// How high the broken ground stands under it, over the still ground.
    pub floor: f32,
    pub radius: f32,
    /// How thick, nought to one.
    pub thick: f32,
    /// Nought the colour of the earth, one the pale of dust.
    pub pale: f32,
    pub seed: u32,
}

fn metres(v: Fx) -> f32 {
    v.raw() as f32 / 65536.0
}

fn fx(v: f32) -> Fx {
    Fx::from_raw((v as f64 * 65536.0) as i32)
}

fn hash(a: u32, b: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 13)).wrapping_mul(0x297A_2D39);
    h ^ (h >> 16)
}

/// The `k`th share, nought to one, of a seed.
fn share(seed: u32, k: u32) -> f32 {
    (hash(seed, k + 1) >> 8) as f32 / (1u32 << 24) as f32
}

/// The largest `k` up to `most` for which `then(k)`, given that `then(0)` and
/// not `then(most)`.
fn back(most: u32, then: impl Fn(u32) -> bool) -> u32 {
    let (mut yes, mut no) = (0, most);
    while no - yes > 1 {
        let mid = (yes + no) / 2;
        if then(mid) {
            yes = mid;
        } else {
            no = mid;
        }
    }
    yes
}

/// Frames since the plate under a map point began, if it has, and not longer
/// ago than any dust of it lasts.
fn begun(h: &Heave, now: u32, x: Fx, z: Fx) -> Option<u32> {
    let had = |k: u32| h.under(now.wrapping_sub(k), x, z).is_some();
    (had(0) && !had(OLDEST)).then(|| back(OLDEST, had))
}

/// Frames since the last hole broke open, if not longer ago than `most`.
fn opened(h: &Heave, now: u32, most: u32) -> Option<u32> {
    let is = |k: u32| h.opening(now.wrapping_sub(k));
    let over = sim::tuning::heave_hole_frames().max(1) as u32;
    let mut k = 0;
    while k <= most {
        if is(k) {
            let more = back(over + 1, |m| is(k + m));
            return (k + more <= most).then_some(k + more);
        }
        k += over;
    }
    None
}

/// How one puff goes over its life.
struct Kind {
    /// Frames it lasts.
    life: f32,
    /// Its radius as it is born and as it ends.
    size: (f32, f32),
    /// How far it goes up, and the flat way it drifts in all, metres.
    rise: f32,
    drift: [f32; 2],
    thick: f32,
    pale: f32,
}

struct Puffs<'a> {
    out: &'a mut [Puff; MAX_PUFFS],
    n: usize,
}

impl Puffs<'_> {
    /// A puff `age` frames old, born at `from` over ground `floor` high.
    fn put(&mut self, k: Kind, age: f32, from: [f32; 2], floor: f32, seed: u32) {
        if self.n == MAX_PUFFS || age < 0.0 || age >= k.life {
            return;
        }
        let t = age / k.life;
        // Fast as it leaves, and slowing.
        let gone = 1.0 - (1.0 - t) * (1.0 - t);
        let radius = k.size.0 + (k.size.1 - k.size.0) * gone;
        // Quickly there, a while at its thickest, and thinning away.
        let there = (age / 7.0).min(1.0);
        let left = ((1.0 - t) / 0.7).min(1.0);
        let thick = k.thick * there * left * left * (3.0 - 2.0 * left);
        if thick <= 0.004 {
            return;
        }
        self.out[self.n] = Puff {
            at: [
                from[0] + k.drift[0] * gone,
                floor + radius * 0.2 + k.rise * gone,
                from[1] + k.drift[1] * gone,
            ],
            floor,
            radius,
            thick,
            pale: k.pale,
            seed,
        };
        self.n += 1;
    }
}

/// **Every puff of dust on a frame**, `alpha` of the way to it from the one
/// before: how many, written at the front of `out`. The newest come first, so
/// what is left out past [`MAX_PUFFS`] is the oldest.
pub fn puffs(h: &Heave, now: u32, alpha: f32, out: &mut [Puff; MAX_PUFFS]) -> usize {
    if h.line == 0 {
        return 0;
    }
    let mut p = Puffs { out, n: 0 };
    let late = alpha - 1.0;
    burst(h, now, late, &mut p);
    trees(h, now, late, &mut p);
    clods(h, now, late, &mut p);
    bank(h, now, late, &mut p);
    p.n
}

/// Where the tail breaks out: a ring rolling out from the hole and a few
/// thrown high in the middle of it.
fn burst(h: &Heave, now: u32, late: f32, p: &mut Puffs) {
    const RING: u32 = 11;
    const MIDDLE: u32 = 5;
    let Some(age) = opened(h, now, 200) else {
        return;
    };
    let Some((x, z, reach)) = h.last_hole() else {
        return;
    };
    let (x, z, reach) = (metres(x), metres(z), metres(reach));
    for i in 0..RING + MIDDLE {
        let seed = hash(i, 901);
        let ring = i < RING;
        let turn = if ring {
            (i as f32 + share(seed, 0) * 0.6) / RING as f32
        } else {
            share(seed, 0)
        } * std::f32::consts::TAU;
        let way = [turn.cos(), turn.sin()];
        let out = reach * if ring { 0.6 } else { 0.25 * share(seed, 1) };
        let from = [x + way[0] * out, z + way[1] * out];
        let roll = if ring {
            2.0 + 3.0 * share(seed, 2)
        } else {
            0.8
        };
        let kind = Kind {
            life: 110.0 + 70.0 * share(seed, 3),
            size: if ring { (0.9, 2.1) } else { (1.1, 2.4) },
            rise: if ring {
                0.3 + 0.8 * share(seed, 4)
            } else {
                1.6 + 1.2 * share(seed, 4)
            },
            drift: [way[0] * roll, way[1] * roll],
            thick: 0.85,
            pale: if ring { 0.75 } else { 0.35 },
        };
        let floor = metres(h.lift(now, fx(from[0]), fx(from[1])));
        let delay = 10.0 * share(seed, 5);
        p.put(kind, age as f32 + late - delay, from, floor.max(0.0), seed);
    }
}

/// Where a trunk has come down, along its length.
fn trees(h: &Heave, now: u32, late: f32, p: &mut Puffs) {
    for k in 0..h.trees() {
        let Some(t) = h.tree(k, now) else {
            continue;
        };
        if t.standing() || !t.lying() {
            continue;
        }
        let age = (t.age - t.falls_in) as f32 + late;
        if age >= 110.0 {
            continue;
        }
        let across = [-metres(t.way.z), metres(t.way.x)];
        for i in 0..heave::scenery::LOG_PIECES {
            let piece = t.piece(i, h, now);
            let seed = hash(k as u32, 500 + i as u32);
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let from = [metres(piece.middle.x), metres(piece.middle.z)];
            let floor = metres(h.lift(now, piece.middle.x, piece.middle.z));
            let kind = Kind {
                life: 90.0 + 20.0 * share(seed, 0),
                size: (0.5, 1.3),
                rise: 0.4,
                drift: [across[0] * side * 1.4, across[1] * side * 1.4],
                thick: 0.6,
                pale: 0.8,
            };
            p.put(kind, age, from, floor, seed);
        }
    }
}

/// Where a great clod lands.
fn clods(h: &Heave, now: u32, late: f32, p: &mut Puffs) {
    for k in 0..h.clods() {
        let Some(c) = h.clod(k, now) else {
            continue;
        };
        let size = metres(c.size);
        let age = c.age.saturating_sub(c.flight) as f32 + late;
        if size < BIG || !c.landed() || age >= 80.0 {
            continue;
        }
        let kind = Kind {
            life: 80.0,
            size: (0.4 * size, 0.9 * size),
            rise: 0.3,
            drift: [metres(c.vel.x) * 0.12, metres(c.vel.z) * 0.12],
            thick: 0.55,
            pale: 0.7,
        };
        let from = [metres(c.at.x), metres(c.at.z)];
        let floor = metres(h.lift(now, c.at.x, c.at.z));
        p.put(kind, age, from, floor, c.seed);
    }
}

/// **The bank along the last stretch**: at each spot of the line, a puff low
/// on either flank as the plate there starts up, and a thicker one at the
/// crown as it opens.
fn bank(h: &Heave, now: u32, late: f32, p: &mut Puffs) {
    let head = metres(h.head());
    let end = metres(heave::length(h.line));
    let open = sim::tuning::heave_open_after() as f32;
    // The head's furthest plate to begin is a step behind it.
    let first = (head.min(end) / SPACING).floor() as i32;
    let last = ((head - 46.0) / SPACING).floor().max(0.0) as i32;
    for j in (last..=first).rev() {
        for w in 0..3u32 {
            let seed = hash(j as u32, w);
            let s = (j as f32 + share(seed, 0)) * SPACING;
            if s < 0.0 || s >= end {
                continue;
            }
            let (at, way) = heave::along(h.line, fx(s));
            let way = [metres(way.x), metres(way.z)];
            let crown = w == 2;
            let side = match w {
                0 => 1.0,
                1 => -1.0,
                _ => {
                    if seed & 1 == 0 {
                        1.0
                    } else {
                        -1.0
                    }
                }
            };
            let out = [-way[1] * side, way[0] * side];
            let off = if crown {
                1.4 * share(seed, 1)
            } else {
                3.0 + 6.0 * share(seed, 1)
            };
            let from = [metres(at.x) + out[0] * off, metres(at.z) + out[1] * off];
            let (x, z) = (fx(from[0]), fx(from[1]));
            let Some(age) = begun(h, now, x, z) else {
                continue;
            };
            let delay = if crown { open } else { 0.0 } + 30.0 * share(seed, 2);
            let age = age as f32 + late - delay;
            let roll = if crown {
                0.8
            } else {
                1.5 + 1.5 * share(seed, 3)
            };
            let kind = Kind {
                life: 100.0 + 40.0 * share(seed, 4),
                size: if crown { (1.0, 2.2) } else { (0.8, 2.3) },
                rise: if crown {
                    0.4 + 0.6 * share(seed, 5)
                } else {
                    0.1 + 0.4 * share(seed, 5)
                },
                drift: [out[0] * roll, out[1] * roll],
                thick: if crown { 0.75 } else { 0.66 },
                pale: if crown { 0.2 } else { 0.8 },
            };
            if age < 0.0 || age >= kind.life {
                continue;
            }
            let floor = metres(h.lift(now, x, z));
            p.put(kind, age, from, floor, seed);
        }
    }
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// **The share of a puff's thickness the camera lets through**: a puff never
/// stands over the fighter (`to`, their middle), and is thinner near them and
/// near the eye than far off. All three in one frame of coordinates.
pub fn leaves(at: [f32; 3], radius: f32, eye: [f32; 3], to: [f32; 3]) -> f32 {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let long = |a: [f32; 3]| dot(a, a).sqrt();
    let line = sub(to, eye);
    let rel = sub(at, eye);
    let k = (dot(rel, line) / dot(line, line).max(1e-4)).clamp(0.0, 1.0);
    let off = long(sub(rel, line.map(|v| v * k)));
    // Over the fighter as the eye sees it: none of it there.
    let clear = smooth((off - radius - 0.5) / 1.5);
    let from_eye = 0.1 + 0.9 * smooth((long(rel) - radius - 2.0) / 14.0);
    let from_them = 0.45 + 0.55 * smooth((long(sub(at, to)) - radius - 1.0) / 8.0);
    clear * from_eye * from_them
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::state::World;
    use sim::{Class, Input};

    fn idle(w: &mut World) {
        w.advance([Input::new(0); 2]);
    }

    fn ask(w: &World) -> Vec<Puff> {
        let mut out = [Puff::default(); MAX_PUFFS];
        let n = puffs(&w.heave, w.frame, 1.0, &mut out);
        out[..n].to_vec()
    }

    #[test]
    fn no_line_no_dust() {
        let mut w = World::heave_range([Class::Champion; 2]);
        w.heave = Heave::NONE;
        for _ in 0..600 {
            idle(&mut w);
        }
        assert!(ask(&w).is_empty());
    }

    #[test]
    fn a_rollback_moves_no_puff() {
        let mut w = World::quarry_on_the_line([Class::Champion; 2]);
        while w.heave.holes() == 0 {
            idle(&mut w);
        }
        for _ in 0..20 {
            idle(&mut w);
        }
        let saved = w.clone();
        for _ in 0..10 {
            idle(&mut w);
        }
        let first = ask(&w);
        assert!(first.len() > 10, "{}", first.len());
        // Back, and on again by the same inputs.
        let mut again = saved;
        for _ in 0..10 {
            idle(&mut again);
        }
        assert_eq!(first, ask(&again));
    }

    #[test]
    fn it_stays_low_and_bounded_and_settles_to_nothing() {
        let mut w = World::heave_range([Class::Champion; 2]);
        let (mut most, mut any, mut highest) = (0, 0, 0.0f32);
        let mut last = 0;
        while w.frame < 3600 {
            idle(&mut w);
            if w.frame % 6 != 0 {
                continue;
            }
            let puffs = ask(&w);
            most = most.max(puffs.len());
            any += puffs.len();
            if !puffs.is_empty() {
                last = w.frame;
            }
            for p in &puffs {
                highest = highest.max(p.at[1] - p.floor);
                assert!(p.thick > 0.0 && p.thick <= 1.0);
                assert!(p.radius < 2.5);
            }
        }
        println!("at most {most} puffs, {highest:.1} m over the ground, the last on {last}");
        assert!(any > 500 && most > 15 && most <= MAX_PUFFS);
        assert!(highest <= 4.0);
        assert!(last < 3000, "still dust on {last}");
    }

    #[test]
    fn nothing_stands_over_the_fighter() {
        let (eye, to) = ([0.0, 3.0, 0.0], [0.0, 1.0, 7.0]);
        assert_eq!(leaves([0.0, 2.0, 3.5], 1.0, eye, to), 0.0);
        assert_eq!(leaves(to, 1.5, eye, to), 0.0);
        let near = leaves([5.0, 1.0, 7.0], 1.0, eye, to);
        let far = leaves([10.0, 1.0, 40.0], 1.0, eye, to);
        assert!(near < far && far > 0.9, "{near} {far}");
    }

    /// What a frame of it costs: `-- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn cost() {
        let mut w = World::heave_range([Class::Champion; 2]);
        let mut out = [Puff::default(); MAX_PUFFS];
        for at in [200, 500, 900, 1400, 3500] {
            while w.frame < at {
                idle(&mut w);
            }
            let start = std::time::Instant::now();
            let mut n = 0;
            for _ in 0..500 {
                n = puffs(&w.heave, w.frame, 0.5, &mut out);
            }
            println!("frame {at}: {n} puffs, {:?}", start.elapsed() / 500);
        }
    }
}
