//! **The wounded hunter's thread, as shapes** (`sim::underfall::trail`): each
//! mark is [`BLOTS`] ragged flat blots laid round its place. A blood mark is a
//! dark wet patch the size the mark says, in a soaked margin, with drops
//! falling behind the way it went; a drag mark is a furrow that long along its
//! yaw, between two thrown banks, with clods. Where each blot is and what it
//! is made of is here; its height is the renderer's, off the land it draws,
//! and its colour `look::thread`'s.
//!
//! A pure function of the mark, so a rewind draws the same trail. No heap.

use sim::underfall::trail::{Kind, MARKS, Mark};

/// What a blot is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Ground it has soaked into, round a patch.
    Soak,
    Blood,
    /// The light on what is still wet.
    Glint,
    /// Mud turned up beside a furrow.
    Spoil,
    /// The furrow's wet bottom.
    Trough,
    /// Grass broken and laid over.
    Straw,
}

/// How old a mark looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    Fresh,
    Recent,
    Old,
    Faint,
}

/// Blots in a mark, and corners round each.
pub const BLOTS: usize = 16;
pub const RIM: usize = 11;
/// Blades of grass in a mark, where it lies in grass.
pub const BLADES: usize = 32;

/// One flat ragged blot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blot {
    /// Its middle, metres from the mark's place, map `x` and `z`.
    pub at: [f32; 2],
    /// Half its length (along `turn`) and half its width, metres.
    pub half: [f32; 2],
    /// Which way its length lies, radians from `+x` toward `+z`.
    pub turn: f32,
    /// How far over the ground its edge lies, and its middle over that.
    pub lift: f32,
    pub heap: f32,
    /// How far its edge's normals lean out (a heap) or in (a hollow).
    pub lean: f32,
    pub tone: Tone,
    seed: u32,
}

impl Blot {
    /// Corner `k` of its edge, metres from the mark's place.
    pub fn rim(&self, k: usize) -> [f32; 2] {
        let k = k % RIM;
        let a = k as f32 / RIM as f32 * std::f32::consts::TAU;
        // Lobed, and a little ragged: an outline of straight random corners
        // reads as a cut shape.
        let phase = odd(self.seed, 77) * std::f32::consts::TAU;
        let r = 1.0 + 0.18 * (3.0 * a + phase).sin() + 0.28 * (odd(self.seed, k as u32) - 0.5);
        let (u, v) = (a.cos() * self.half[0] * r, a.sin() * self.half[1] * r);
        let (s, c) = self.turn.sin_cos();
        [self.at[0] + u * c - v * s, self.at[1] + u * s + v * c]
    }
}

/// A number in 0..1 from two: the same on every machine and every frame.
fn odd(seed: u32, i: u32) -> f32 {
    let mut h = seed.wrapping_mul(0x9E37_79B9) ^ i.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    (h & 0xFFFF) as f32 / 65535.0
}

/// Where a mark is, in map metres.
pub fn place(m: &Mark) -> [f32; 2] {
    [m.x as f32 / 100.0, m.z as f32 / 100.0]
}

/// **How old the `i`th mark of `n`, oldest first, is drawn.** Only the order
/// is known. The two the ring drops next are faint, so none pops.
pub fn age(i: usize, n: usize) -> Age {
    let newer = n.saturating_sub(i + 1);
    if n == MARKS && i < 2 {
        Age::Faint
    } else if newer < 2 {
        Age::Fresh
    } else if newer < 12 {
        Age::Recent
    } else {
        Age::Old
    }
}

/// One blade of grass it went through: rooted at `foot`, its point `tip`
/// metres on and `height` up. Stained where it bled, pale and lying over
/// where the leg dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blade {
    pub foot: [f32; 2],
    pub tip: [f32; 2],
    pub height: f32,
    pub half: f32,
    pub tone: Tone,
}

/// The blades of a mark: what is seen of it where the grass hides the ground.
pub fn blades(m: &Mark) -> [Blade; BLADES] {
    let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let size = m.size as f32 / 100.0;
    let seed = seed_of(m).wrapping_add(17);
    let (s, c) = yaw.sin_cos();
    let at = |along: f32, across: f32| [along * c - across * s, along * s + across * c];
    std::array::from_fn(|i| {
        let i = i as u32;
        let (a, b, d) = (odd(seed, 100 + i), odd(seed, 200 + i), odd(seed, 300 + i));
        let (foot, lean, height, tone) = match m.kind {
            // Splashed upright round the patch.
            Kind::Blood => (
                at(size * 1.1 * (a - 0.55), size * 0.9 * (b - 0.5)),
                0.05 + 0.15 * d,
                0.36 + 0.24 * d,
                Tone::Blood,
            ),
            // Laid over the way it went, along the whole furrow.
            Kind::Drag => (
                at(
                    size * (i as f32 / BLADES as f32 - 0.7),
                    size * 0.5 * (b - 0.5),
                ),
                0.30 + 0.15 * a,
                0.30 + 0.18 * d,
                if i % 6 == 0 { Tone::Blood } else { Tone::Straw },
            ),
        };
        Blade {
            foot,
            tip: at(lean, 0.12 * (a - 0.5)),
            height,
            half: 0.032 + 0.026 * b,
            tone,
        }
    })
}

/// From the place, not the ring: the same mark keeps its shape as older
/// ones are dropped.
fn seed_of(m: &Mark) -> u32 {
    (m.x.div_euclid(20) as u32).wrapping_mul(7919)
        ^ (m.z.div_euclid(20) as u32).wrapping_mul(104_729)
}

/// The blots of a mark.
pub fn blots(m: &Mark) -> [Blot; BLOTS] {
    let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
    let size = m.size as f32 / 100.0;
    let seed = seed_of(m);
    let (s, c) = yaw.sin_cos();
    let at = |along: f32, across: f32| [along * c - across * s, along * s + across * c];
    let blot = |i: u32, along: f32, across: f32, half: [f32; 2], tone: Tone| Blot {
        at: at(along, across),
        half,
        turn: yaw,
        lift: 0.022,
        heap: 0.0,
        lean: 0.0,
        tone,
        seed: seed.wrapping_add(i * 31),
    };
    std::array::from_fn(|i| {
        let i = i as u32;
        let (a, b, d) = (odd(seed, 100 + i), odd(seed, 200 + i), odd(seed, 300 + i));
        match m.kind {
            Kind::Blood => {
                let r = size * 0.5;
                match i {
                    0 => blot(i, 0.0, 0.0, [r * 1.6, r * 1.35], Tone::Soak),
                    1 => Blot {
                        lift: 0.030,
                        heap: 0.006,
                        ..blot(i, 0.0, 0.0, [r, r * 0.86], Tone::Blood)
                    },
                    2 => Blot {
                        lift: 0.032,
                        ..blot(i, -r * 0.8, r * 0.45, [r * 0.55, r * 0.42], Tone::Blood)
                    },
                    3 => Blot {
                        lift: 0.040,
                        ..blot(i, r * 0.2, -r * 0.25, [r * 0.24, r * 0.1], Tone::Glint)
                    },
                    // Drops, mostly behind: it walked on.
                    _ => {
                        let t = (i - 4) as f32 / (BLOTS - 4) as f32;
                        let along = if i % 4 == 0 {
                            r * (1.4 + 1.4 * a)
                        } else {
                            -r * (1.2 + 3.4 * t + 0.5 * a)
                        };
                        let wide = 0.035 + 0.055 * d * (1.0 - 0.5 * t);
                        Blot {
                            lift: 0.028,
                            ..blot(
                                i,
                                along,
                                r * 2.4 * (b - 0.5),
                                [wide * 1.4, wide],
                                Tone::Blood,
                            )
                        }
                    }
                }
            }
            Kind::Drag => match i {
                // The two banks thrown up, one longer than the other.
                0 | 1 => {
                    let side = if i == 0 { 1.0 } else { -1.0 };
                    Blot {
                        lift: 0.026,
                        heap: 0.045,
                        lean: 0.5,
                        ..blot(
                            i,
                            -0.05 * size * i as f32,
                            side * size * 0.15,
                            [size * (0.46 - 0.05 * i as f32), size * 0.085],
                            Tone::Spoil,
                        )
                    }
                }
                // The furrow, the length the mark says.
                2 => Blot {
                    lift: 0.050,
                    lean: -0.5,
                    ..blot(i, 0.0, 0.0, [size * 0.5, size * 0.11], Tone::Trough)
                },
                3 => Blot {
                    lift: 0.045,
                    ..blot(
                        i,
                        -size * 0.6,
                        size * 0.04,
                        [size * 0.2, size * 0.06],
                        Tone::Trough,
                    )
                },
                // Blood smeared in it.
                4 => Blot {
                    lift: 0.058,
                    ..blot(
                        i,
                        size * (a - 0.5) * 0.4,
                        0.0,
                        [size * 0.16, size * 0.055],
                        Tone::Blood,
                    )
                },
                _ => {
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let wide = 0.03 + 0.05 * d;
                    Blot {
                        heap: 0.03,
                        lean: 0.6,
                        ..blot(
                            i,
                            size * 1.1 * (a - 0.6),
                            side * size * (0.24 + 0.2 * b),
                            [wide * 1.3, wide],
                            if i % 3 == 0 {
                                Tone::Trough
                            } else {
                                Tone::Spoil
                            },
                        )
                    }
                }
            },
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(kind: Kind, yaw: u16, size: i32) -> Mark {
        Mark {
            kind,
            x: 1234,
            z: -5678,
            yaw,
            size,
        }
    }

    /// How far the blots of one tone reach along and across the mark's yaw.
    fn reach(m: &Mark, tone: Tone) -> (f32, f32) {
        let yaw = m.yaw as f32 / 65536.0 * std::f32::consts::TAU;
        let (s, c) = yaw.sin_cos();
        let b = blots(m);
        let main = b.iter().find(|b| b.tone == tone).unwrap();
        let (mut along, mut across) = (0.0f32, 0.0f32);
        for k in 0..RIM {
            let [x, z] = main.rim(k);
            along = along.max((x * c + z * s).abs());
            across = across.max((-x * s + z * c).abs());
        }
        (along, across)
    }

    #[test]
    fn a_mark_is_drawn_where_and_as_big_as_it_says() {
        assert_eq!(place(&mark(Kind::Blood, 0, 60)), [12.34, -56.78]);
        // The wet patch is about the mark's size across.
        let (a, b) = reach(&mark(Kind::Blood, 0, 60), Tone::Blood);
        assert!((0.22..=0.42).contains(&a) && b <= 0.36, "{a} {b}");
        // The furrow is that long, and lies along its yaw: a quarter turn is +z.
        for yaw in [0, 16384] {
            let (a, b) = reach(&mark(Kind::Drag, yaw, 120), Tone::Trough);
            assert!((0.42..=0.82).contains(&a) && b < 0.2, "{a} {b}");
        }
        // Nothing is thrown further than the renderer samples the ground.
        for kind in [Kind::Blood, Kind::Drag] {
            for blot in blots(&mark(
                kind,
                9000,
                if kind == Kind::Blood { 60 } else { 120 },
            )) {
                for k in 0..RIM {
                    let [x, z] = blot.rim(k);
                    assert!(x.abs() < 1.9 && z.abs() < 1.9, "{x} {z}");
                }
            }
            for b in blades(&mark(kind, 9000, 120)) {
                let (x, z) = (b.foot[0] + b.tip[0], b.foot[1] + b.tip[1]);
                assert!(x.abs() < 1.9 && z.abs() < 1.9 && b.height <= 0.6);
            }
        }
    }

    #[test]
    fn the_oldest_dull_and_the_two_the_ring_drops_next_are_faint() {
        assert_eq!(age(0, 1), Age::Fresh);
        assert_eq!(age(0, 5), Age::Recent);
        assert_eq!(age(4, 5), Age::Fresh);
        assert_eq!(age(0, 20), Age::Old);
        assert_eq!(age(0, MARKS), Age::Faint);
        assert_eq!(age(1, MARKS), Age::Faint);
        assert_eq!(age(2, MARKS), Age::Old);
        assert_eq!(age(MARKS - 1, MARKS), Age::Fresh);
    }
}
