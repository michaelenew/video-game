//! **The Span, drawn as ruined masonry** (`sim::harrow::span`,
//! `docs/design/plans/camp-shelf.md`): the stair's fallen blocks, the two
//! decks, the lips' slabs and the piers under them, and the pad -- old dressed
//! stone in small courses with a block fallen out here and there, moss in the
//! joints of the low courses and along the tops, built **inside the boxes a
//! body meets**: a missing block is a recess behind the face, never a bump
//! in front of it, so what is stood on is what is seen (L9).
//!
//! It is the camp wall's cousin and not its twin: the wall is new cut stone
//! ([`look::camp::WALL`]); the Span is the older, warmer stone
//! ([`look::camp::OLD`]) and greener where the weather stays.
//!
//! Not drawn here, and not in the boxes: no light, no lantern, no banner of
//! the lit way's colours. Movement is the lure.

use bevy::prelude::*;
use sim::arena::{ArenaId, Solid};
use sim::harrow::{Kind, span};

use crate::forms::Kit;
use crate::shapes::hash01;
use look::camp as col;

/// Moss on old stone: in linear-ish albedo terms, a dull yellow-green.
const MOSS: [f32; 3] = [0.40, 0.46, 0.25];
/// A joint's width, metres.
const CUT: f32 = 0.05;
/// How far behind the face a fallen block's hollow goes.
const HOLLOW: f32 = 0.12;
/// Where the drawing of a face begins, metres over the floor (nothing below
/// it is seen, the boxes standing in the ground).
const LOW: f32 = -0.8;

fn at(v: sim::V3) -> Vec3 {
    Vec3::new(
        v.x.to_f32_for_render(),
        v.y.to_f32_for_render(),
        v.z.to_f32_for_render(),
    )
}

fn row_of(arena: ArenaId, s: &Solid) -> Option<Kind> {
    if arena != ArenaId::YARD {
        return None;
    }
    span::ROWS
        .iter()
        .find(|r| r.solid().min == s.min && r.solid().max == s.max)
        .map(|r| r.kind)
}

/// One face of a box: where its bottom-left is (`o`, `u` running along it, `n`
/// out of it), how wide, and how high from `o`.
#[derive(Clone, Copy)]
struct Face {
    o: Vec3,
    u: Vec3,
    n: Vec3,
    wide: f32,
}

struct Stone<'a> {
    k: &'a mut Kit,
    p: &'a look::Palette,
    /// The courses' bed heights, world metres, from [`LOW`] up.
    beds: Vec<f32>,
    /// What a block's tone is varied by, per box.
    seed: u32,
}

impl Stone<'_> {
    fn colour(&self, rgb: [f32; 3], k: f32) -> [f32; 3] {
        self.p.surface(rgb).map(|v| (v * k).min(1.0))
    }

    fn quad(
        &mut self,
        f: Face,
        (a, b): (f32, f32),
        (y0, y1): (f32, f32),
        base: f32,
        rgb: [f32; 3],
    ) {
        let at = |a: f32, y: f32| f.o + f.u * a + Vec3::Y * (y - base);
        self.k
            .poly(&[at(a, y0), at(b, y0), at(b, y1), at(a, y1)], f.n, rgb);
    }

    /// A face in courses of small blocks, `y0` to `y1` in world metres (the
    /// face's bottom is `base`), each block its own width and tone.
    fn courses(&mut self, f: Face, (y0, y1): (f32, f32), base: f32, salt: u32) {
        let beds = std::mem::take(&mut self.beds);
        for (c, pair) in beds.windows(2).enumerate() {
            let (lo, hi) = (pair[0].max(y0), pair[1].min(y1));
            if hi - lo < 0.02 {
                continue;
            }
            let c = c as u32;
            let tall = pair[1] - pair[0];
            let joint = self.colour(col::WEATHERED, 0.9);
            let bed = (lo + CUT).min(hi);
            self.quad(f, (0.0, f.wide), (lo, bed), base, joint);
            // Low courses, and the ones the weather sits on, go green.
            let damp = ((1.6 - (lo - 0.0)).clamp(0.0, 1.6) / 1.6) * 0.7;
            let mut a = -tall * 1.6 * hash01(self.seed + salt, c, 301);
            let mut i = 0u32;
            while a < f.wide {
                let wide = tall * (1.4 + 2.2 * hash01(self.seed + salt + i, c, 303));
                let (from, to) = (a.max(0.0), (a + wide).min(f.wide));
                a += wide;
                i += 1;
                if to - from < 0.03 || hi - bed < 0.02 {
                    continue;
                }
                let seed = self.seed;
                let r = |n: u32| hash01(seed + salt + i, c, n);
                let cut = (from + CUT).min(to);
                self.quad(f, (from, cut), (bed, hi), base, joint);
                let mut tone = col::OLD[(r(305) * 3.0) as usize % 3];
                // A stained block, darker; a mossy one, green.
                if r(307) < 0.12 {
                    tone = col::WEATHERED;
                }
                if r(309) < damp {
                    let m = 0.3 + 0.5 * r(311);
                    tone = [
                        tone[0] + (MOSS[0] - tone[0]) * m,
                        tone[1] + (MOSS[1] - tone[1]) * m,
                        tone[2] + (MOSS[2] - tone[2]) * m,
                    ];
                }
                let rgb = self.colour(tone, 0.92 + 0.16 * r(313));
                // A block fallen out: a hollow behind the face, and the dark
                // of it. Not in the first or last course of a face (the box
                // must stay whole at its edges), nor in a thin one.
                let edge = from < 0.05 || to > f.wide - 0.05;
                if r(315) < 0.07 && !edge && hi - bed > 0.25 && to - cut > 0.4 && lo > LOW + 0.3 {
                    self.hollow(f, (cut, to), (bed, hi), base);
                } else {
                    self.quad(f, (cut, to), (bed, hi), base, rgb);
                }
            }
        }
        self.beds = beds;
    }

    /// A block's place, hollow: its back, and the four sides of the recess.
    fn hollow(&mut self, f: Face, (a, b): (f32, f32), (y0, y1): (f32, f32), base: f32) {
        let dark = self.colour(col::WEATHERED, 0.45);
        let side = self.colour(col::WEATHERED, 0.7);
        let at = |a: f32, y: f32, d: f32| f.o + f.u * a + Vec3::Y * (y - base) - f.n * d;
        // The back.
        self.k.poly(
            &[
                at(a, y0, HOLLOW),
                at(b, y0, HOLLOW),
                at(b, y1, HOLLOW),
                at(a, y1, HOLLOW),
            ],
            f.n,
            dark,
        );
        // Its floor, ceiling and two sides, facing in.
        let sides = [
            ([(a, y0), (b, y0)], Vec3::Y),
            ([(a, y1), (b, y1)], -Vec3::Y),
            ([(a, y0), (a, y1)], f.u),
            ([(b, y0), (b, y1)], -f.u),
        ];
        for (ends, facing) in sides {
            self.k.poly(
                &[
                    at(ends[0].0, ends[0].1, 0.0),
                    at(ends[1].0, ends[1].1, 0.0),
                    at(ends[1].0, ends[1].1, HOLLOW),
                    at(ends[0].0, ends[0].1, HOLLOW),
                ],
                facing,
                side,
            );
        }
    }

    /// The top: flagstones, a few of them under moss, the rim greener.
    fn top(&mut self, half: Vec3, lift: f32) {
        let y = half.y;
        let (x0, x1, z0, z1) = (-half.x, half.x, -half.z, half.z);
        let mut row = 0u32;
        let mut z = z0;
        while z < z1 - 0.01 {
            let deep = (0.9 + 0.7 * hash01(self.seed, row, 401)).min(z1 - z);
            let mut x = x0 - 0.5 * hash01(self.seed, row, 403);
            let mut i = 0u32;
            while x < x1 - 0.01 {
                let wide = 0.9 + 1.5 * hash01(self.seed + i, row, 405);
                let (a, b) = (x.max(x0), (x + wide).min(x1));
                x += wide;
                i += 1;
                if b - a < 0.03 {
                    continue;
                }
                let seed = self.seed;
                let r = |n: u32| hash01(seed + i, row, n);
                let rim =
                    (a - x0 < 0.4) || (x1 - b < 0.4) || (z - z0 < 0.4) || (z1 - (z + deep) < 0.4);
                let mut tone = [
                    col::WALL_TOP[0] * 0.92,
                    col::WALL_TOP[1] * 0.92,
                    col::WALL_TOP[2] * 0.9,
                ];
                if r(407) < 0.10 {
                    tone = col::OLD[0];
                }
                if r(409) < (if rim { 0.5 } else { 0.22 }) {
                    let m = 0.35 + 0.45 * r(411);
                    for c in 0..3 {
                        tone[c] += (MOSS[c] - tone[c]) * m;
                    }
                }
                let rgb = self.colour(tone, 0.95 + 0.1 * r(413));
                let joint = self.colour(col::WEATHERED, 1.0);
                let (za, zb) = (z, z + deep);
                // The joint under it, then the stone 5 cm in from the edges.
                self.k.poly(
                    &[
                        Vec3::new(a, y, za) + Vec3::Y * lift,
                        Vec3::new(b, y, za) + Vec3::Y * lift,
                        Vec3::new(b, y, zb) + Vec3::Y * lift,
                        Vec3::new(a, y, zb) + Vec3::Y * lift,
                    ],
                    Vec3::Y,
                    joint,
                );
                let c = CUT;
                let (ia, ib, iza, izb) = (
                    (a + c).min(b),
                    (b - c).max(a),
                    (za + c).min(zb),
                    (zb - c).max(za),
                );
                let up = Vec3::Y * (lift + 0.004);
                self.k.poly(
                    &[
                        Vec3::new(ia, y, iza) + up,
                        Vec3::new(ib, y, iza) + up,
                        Vec3::new(ib, y, izb) + up,
                        Vec3::new(ia, y, izb) + up,
                    ],
                    Vec3::Y,
                    rgb,
                );
            }
            z += deep;
            row += 1;
        }
    }
}

/// The courses' bed heights over the floor, world metres, low to high: about
/// half a metre each and never two alike, the same for every box so that
/// courses run on from one to the next.
fn beds(top: f32) -> Vec<f32> {
    let mut y = LOW;
    let mut out = vec![y];
    let mut i = 0;
    while y < top {
        y += 0.42 + 0.3 * hash01(i, 11, 307);
        out.push(y);
        i += 1;
    }
    out
}

/// The Span's box as masonry, about its middle; `None` for any other box.
pub fn mesh(arena: ArenaId, s: &Solid, p: &look::Palette) -> Option<Mesh> {
    let kind = row_of(arena, s)?;
    let (lo, hi) = (at(s.min), at(s.max));
    let half = (hi - lo) * 0.5;
    let mid = (lo + hi) * 0.5;
    let seed = (mid.x * 13.0 + mid.z * 29.0 + mid.y * 7.0) as i32 as u32;
    let mut k = Kit::new();
    let mut stone = Stone {
        k: &mut k,
        p,
        beds: beds(hi.y),
        seed,
    };
    // The bottom of what is drawn, local to the box's middle: never below the
    // floor's own reach.
    let bottom = lo.y.max(LOW);
    let base = bottom - mid.y;
    let faces = [
        (
            Vec3::new(half.x, base, half.z),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::Z,
            half.x * 2.0,
        ),
        (
            Vec3::new(-half.x, base, -half.z),
            Vec3::X,
            -Vec3::Z,
            half.x * 2.0,
        ),
        (
            Vec3::new(half.x, base, -half.z),
            Vec3::Z,
            Vec3::X,
            half.z * 2.0,
        ),
        (
            Vec3::new(-half.x, base, half.z),
            -Vec3::Z,
            -Vec3::X,
            half.z * 2.0,
        ),
    ];
    for (i, (o, u, n, wide)) in faces.into_iter().enumerate() {
        let f = Face { o, u, n, wide };
        // The beds are world heights: this face's bottom is at `bottom`.
        stone.courses(f, (bottom, hi.y), bottom, 17 * (i as u32 + 1));
    }
    stone.top(Vec3::new(half.x, hi.y - mid.y, half.z), 0.0);
    // A lip's slab is seen from under between its piers.
    if kind == Kind::SpanSlab {
        let dark = stone.colour(col::WEATHERED, 0.5);
        let y = lo.y - mid.y;
        stone.k.poly(
            &[
                Vec3::new(-half.x, y, -half.z),
                Vec3::new(half.x, y, -half.z),
                Vec3::new(half.x, y, half.z),
                Vec3::new(-half.x, y, half.z),
            ],
            -Vec3::Y,
            dark,
        );
    }
    Some(k.build())
}
