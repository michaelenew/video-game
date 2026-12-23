//! **What grows on the Underfall's ground**, from the table the game draws it
//! from (`sim::underfall::growth`): trees with crowns, bushes, reeds, sedge,
//! fallen wood and loose stones, each as a lump or two of the game's own
//! colour. Until 2026-12-23 a wood here was its trunks alone, a field of red
//! posts to one tester after another, and a thicket was bare turf.
//!
//! Boulders and the logs a body meets are solids and drawn with those.

use look::{Palette, cover, palette, tint};
use sim::arena::Terrain;
use sim::underfall::growth::{Kind, Plant, table};

use crate::raster::Canvas;
use crate::scene::{f, obox, prism};

/// How far off each is drawn, metres: about where it is under two pixels.
fn reach(kind: Kind) -> f32 {
    match kind {
        Kind::Tree => 700.0,
        Kind::Bush | Kind::Log => 110.0,
        Kind::Reed => 60.0,
        Kind::Boulder | Kind::Scree | Kind::Deadwood | Kind::Sedge => 32.0,
    }
}

pub(crate) fn draw(cv: &mut Canvas, ground: &Terrain, pal: &Palette, range: f32, feet: [f32; 3]) {
    let o = ground.origin();
    let (ox, oy, oz) = (f(o.x), f(o.y), f(o.z));
    // Across the look, a plant is in the picture within this much of how far
    // ahead it is; looking steeply down, everything near is asked.
    let flat = (cv.fwd[0] * cv.fwd[0] + cv.fwd[2] * cv.fwd[2]).sqrt();
    let fwd = [cv.fwd[0] / flat.max(0.01), cv.fwd[2] / flat.max(0.01)];
    let wide = cv.w as f32 * 0.5 / cv.focal / flat.max(0.2) + cv.fwd[1].abs();
    grass(cv, ground, pal);
    for p in table() {
        if p.kind == Kind::Boulder || (p.kind == Kind::Log && p.hard) {
            continue;
        }
        let at = [
            p.x as f32 / 100.0 - ox,
            p.y as f32 / 100.0 - oy,
            p.z as f32 / 100.0 - oz,
        ];
        let (dx, dz) = (at[0] - cv.eye[0], at[2] - cv.eye[2]);
        let d2 = dx * dx + dz * dz;
        let far = reach(p.kind).min(range);
        let (ahead, side) = (dx * fwd[0] + dz * fwd[1], (dz * fwd[0] - dx * fwd[1]).abs());
        // **Nothing leafy between the eye and her**: the game cuts a window
        // through it along that line (`game::window`), so what would be in it
        // is left out here. Drawn whole, a step under a tree filled the
        // picture with leaves (a blind walk, the same day).
        let (lx, lz) = (feet[0] - cv.eye[0], feet[2] - cv.eye[2]);
        let on = ((dx * lx + dz * lz) / (lx * lx + lz * lz).max(0.01)).clamp(0.0, 1.0);
        let gap = (dx - lx * on).hypot(dz - lz * on);
        let wide_of = p.r as f32 / 100.0 + WINDOW;
        if matches!(p.kind, Kind::Tree | Kind::Bush) && gap < wide_of {
            if p.kind == Kind::Tree && gap > 1.2 {
                trunk(cv, p, at, pal);
            }
            continue;
        }
        // Out of the picture by more than a crown.
        if d2 > far * far || ahead < -8.0 || side > ahead.max(0.0) * wide + 12.0 {
            continue;
        }
        if p.kind == Kind::Tree && d2 > FAR_TREE * FAR_TREE {
            far_tree(cv, p, at, pal);
        } else {
            plant(cv, p, at, pal);
        }
    }
}

/// Grass is drawn to here, metres: past it the ground's own colour carries it,
/// in the game too, from a little further off.
const GRASS: f32 = 15.0;

/// The ground the game's cover is placed on (`game::cover::Land`).
struct Land<'a>(&'a sim::valley::land::Land);

impl cover::Ground for Land<'_> {
    fn height(&self, x: f32, z: f32) -> f32 {
        let cm = |v: f32| (v * 100.0).round() as i32;
        sim::underfall::growth::height(cm(x), cm(z)) as f32 / 100.0
    }
    fn depth(&self, x: f32, z: f32) -> f32 {
        let s = self.0.sample(crate::scene::fx(x), crate::scene::fx(z));
        s.channel.map_or(0.0, |w| f(w.sub(s.height)).max(0.0))
    }
}

type Tiles = std::collections::HashMap<(i32, i32), std::rc::Rc<Vec<cover::Tuft>>>;

thread_local! {
    /// The field the tufts are placed by, and the tiles placed so far: a tile
    /// is the same every time, and a walk goes over a few hundred.
    static PLACED: std::cell::RefCell<Option<(cover::Field, Tiles)>> =
        const { std::cell::RefCell::new(None) };
}

fn tile(land: &sim::valley::land::Land, at: (i32, i32)) -> std::rc::Rc<Vec<cover::Tuft>> {
    PLACED.with_borrow_mut(|kept| {
        let (field, tiles) = kept.get_or_insert_with(|| (cover::Field::new(), Tiles::default()));
        tiles
            .entry(at)
            .or_insert_with(|| {
                let band = cover::Band::Near;
                std::rc::Rc::new(cover::place(field, &Land(land), at, band))
            })
            .clone()
    })
}

/// **The grass near the camera**, tuft for tuft where the game has it: a few
/// blades each, and a dot of colour on a flower.
fn grass(cv: &mut Canvas, ground: &Terrain, pal: &Palette) {
    let Some(land) = ground.atlas().and_then(|a| a.land.as_ref()) else {
        return;
    };
    let o = ground.origin();
    let (ex, ez) = (cv.eye[0] + f(o.x), cv.eye[2] + f(o.z));
    let of = |v: f32| (v / cover::TILE).floor() as i32;
    cv.cur = crate::words::LAND;
    for j in of(ez - GRASS)..=of(ez + GRASS) {
        for i in of(ex - GRASS)..=of(ex + GRASS) {
            for t in tile(land, (i, j)).iter() {
                let (dx, dz) = (t.x - ex, t.z - ez);
                let tall = cover::height(t);
                let ahead = dx * cv.fwd[0] + dz * cv.fwd[2];
                if tall < 0.1 || dx * dx + dz * dz > GRASS * GRASS || ahead < -1.0 {
                    continue;
                }
                let foot = [
                    t.x - f(o.x),
                    cover::Ground::height(&Land(land), t.x, t.z) - f(o.y),
                    t.z - f(o.z),
                ];
                let (root, tip) = cover::blade(pal, t.kind, t.damp, t.tone);
                let rgb = palette::lit(tint::mix(root, tip, 0.5));
                for k in 0..3 {
                    let a = t.yaw + k as f32 * 2.1;
                    let (c, s) = (a.cos(), a.sin());
                    let out = tall * (0.25 + t.lean.sin().abs());
                    let l = [foot[0] - s * 0.03, foot[1], foot[2] + c * 0.03];
                    let r = [foot[0] + s * 0.03, foot[1], foot[2] - c * 0.03];
                    let top = [foot[0] + c * out, foot[1] + tall, foot[2] + s * out];
                    cv.tri_open(l, r, top, [0.0, 1.0, 0.0], rgb);
                }
                if t.kind == cover::Kind::Flower {
                    let head = [foot[0], foot[1] + tall, foot[2]];
                    let rgb = palette::lit(cover::bloom(pal, t.seed, t.tone));
                    prism(cv, head, 0.07, 0.05, 0.05, 0.0, 4, rgb);
                }
            }
        }
    }
}

/// Half as wide as the window the game cuts, metres.
const WINDOW: f32 = 1.5;

/// A tree's trunk alone, thin: its crown is cut away.
fn trunk(cv: &mut Canvas, p: &Plant, at: [f32; 3], pal: &Palette) {
    let h = p.h as f32 / 100.0;
    let girth = (h * 0.03).clamp(0.12, 0.7);
    cv.cur = crate::words::TREE;
    let bark = palette::lit(pal.bark());
    prism(cv, at, h * 0.6, girth, girth * 0.7, 0.0, 6, bark);
}

/// Past this a tree is a stick and one lump of four sides.
const FAR_TREE: f32 = 130.0;

fn far_tree(cv: &mut Canvas, p: &Plant, at: [f32; 3], pal: &Palette) {
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    cv.cur = crate::words::TREE;
    let pine = p.variant == 1;
    let leaf = cover::tree_leaf(pal, pine, own(p, 1) * 0.5, own(p, 2) * 0.5);
    let bark = palette::lit(pal.bark());
    prism(cv, at, h * 0.45, 0.35, 0.3, 0.0, 3, bark);
    let (from, low, top) = if pine {
        (0.2, 1.0, 0.05)
    } else {
        (0.4, 0.95, 0.55)
    };
    let wide = r.max(h * 0.18);
    let foot = [at[0], at[1] + h * from, at[2]];
    let tall = h * (1.0 - from);
    prism(
        cv,
        foot,
        tall,
        wide * low,
        wide * top,
        0.0,
        4,
        palette::lit(leaf),
    );
}

/// A number from nought to one that is the plant's own.
fn own(p: &Plant, salt: u32) -> f32 {
    cover::hash(p.x, p.z, salt)
}

fn plant(cv: &mut Canvas, p: &Plant, at: [f32; 3], pal: &Palette) {
    let (r, h) = (p.r as f32 / 100.0, p.h as f32 / 100.0);
    let lit = palette::lit;
    let up = |y: f32| [at[0], at[1] + y, at[2]];
    match p.kind {
        Kind::Tree => {
            cv.cur = crate::words::TREE;
            let pine = p.variant == 1;
            let leaf = lit(cover::tree_leaf(
                pal,
                pine,
                own(p, 1) * 0.5,
                own(p, 2) * 0.5,
            ));
            trunk(cv, p, at, pal);
            let wide = r.max(h * 0.18);
            if pine {
                // Tiers, each a cone over the last.
                for (from, to, w) in [(0.18, 0.55, 1.0), (0.42, 0.78, 0.75), (0.66, 1.0, 0.5)] {
                    let tall = h * (to - from);
                    prism(cv, up(h * from), tall, wide * w, 0.05, 0.0, 6, leaf);
                }
            } else {
                // A lump: out to its widest, and in to a round top.
                let low = tint::mix(leaf, [0.0; 3], 0.18);
                prism(cv, up(h * 0.38), h * 0.27, wide * 0.55, wide, 0.0, 7, low);
                prism(cv, up(h * 0.65), h * 0.35, wide, wide * 0.4, 0.0, 7, leaf);
            }
        }
        Kind::Bush => {
            cv.cur = crate::words::BUSH;
            let leaf = lit(cover::bush_leaf(pal, own(p, 1), own(p, 2) * 0.5));
            prism(cv, at, h * 0.5, r * 0.7, r, 0.0, 6, leaf);
            prism(cv, up(h * 0.5), h * 0.5, r, r * 0.35, 0.0, 6, leaf);
        }
        Kind::Reed | Kind::Sedge => {
            cv.cur = crate::words::LAND;
            let reed = p.kind == Kind::Reed;
            for k in 0..4u32 {
                let turn = own(p, 10 + k) * std::f32::consts::TAU;
                let out = r * 0.7 * own(p, 20 + k).sqrt();
                let foot = [at[0] + turn.cos() * out, at[1], at[2] + turn.sin() * out];
                let rgb = if reed {
                    cover::reed_stalk(pal, own(p, 30 + k))
                } else {
                    cover::sedge_blade(pal, own(p, 30 + k))
                };
                let tall = h * (0.6 + 0.4 * own(p, 40 + k));
                prism(cv, foot, tall, 0.06, 0.02, 0.0, 3, lit(rgb));
            }
        }
        Kind::Deadwood | Kind::Log => {
            cv.cur = crate::words::LAND;
            let turn = f32::from(p.yaw) / 65536.0 * std::f32::consts::TAU;
            let girth = if p.kind == Kind::Log { h * 0.5 } else { 0.08 };
            let (c, s) = (turn.cos(), turn.sin());
            obox(
                cv,
                up(girth),
                [c * r, 0.0, s * r],
                [0.0, girth, 0.0],
                [-s * girth, 0.0, c * girth],
                lit(pal.bark()),
            );
        }
        Kind::Scree => {
            cv.cur = crate::words::LAND;
            let rgb = lit(cover::pebble_stone(pal, own(p, 1)));
            prism(cv, at, h.max(0.1), r * 0.5, r * 0.3, 0.0, 5, rgb);
        }
        Kind::Boulder => {}
    }
}
