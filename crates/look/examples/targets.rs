//! **Every target's face on one sheet**: left, middle, right across; plain,
//! leaving the floor, held, both down. Each drawn large, then as a red-green
//! colour-blind eye has it, then as small as from about 20 m.
//!
//! ```text
//! cargo run --release -p look --example targets
//! ```

use look::brood::red_green_blind;
use look::sheet::{byte, text, write};
use look::targets::{CLICKS, Shape, face};

const BIG: usize = 120;
const SMALL: usize = 24;
const CELL: usize = BIG * 2 + SMALL + 40;
const ROW: usize = BIG + 24;

fn inside(at: &[[f32; 2]], p: [f32; 2]) -> bool {
    let mut hit = false;
    for i in 0..at.len() {
        let (a, b) = (at[i], at[(i + 1) % at.len()]);
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            hit = !hit;
        }
    }
    hit
}

fn draw(
    px: &mut [[u8; 3]],
    w: usize,
    at: (usize, usize),
    size: usize,
    shapes: &[Shape],
    blind: bool,
) {
    for y in 0..size {
        for x in 0..size {
            let p = [
                (x as f32 + 0.5) / size as f32 - 0.5,
                0.5 - (y as f32 + 0.5) / size as f32,
            ];
            if let Some(s) = shapes.iter().rev().find(|s| inside(&s.at, p)) {
                let c = if blind {
                    red_green_blind(s.colour)
                } else {
                    s.colour
                };
                px[(at.1 + y) * w + at.0 + x] = byte(c);
            }
        }
    }
}

fn main() {
    let rows = [
        ("tap", false, false),
        ("leaving the floor", true, false),
        ("held", false, true),
        ("held, leaving", true, true),
    ];
    let (w, h) = (CELL * CLICKS, ROW * rows.len());
    let mut px = vec![[120u8, 134, 104]; w * h];
    for (r, (name, takeoff, held)) in rows.into_iter().enumerate() {
        for click in 0..CLICKS {
            let (x, y) = (click * CELL + 4, r * ROW + 18);
            let shapes = face(click, takeoff, held);
            draw(&mut px, w, (x, y), BIG, &shapes, false);
            draw(&mut px, w, (x + BIG + 8, y), BIG, &shapes, true);
            draw(&mut px, w, (x + BIG * 2 + 16, y), SMALL, &shapes, false);
            let label = format!("{} {name}", ["left", "middle", "right"][click]);
            text(&mut px, w, x, r * ROW + 6, &label.to_uppercase());
        }
    }
    let out = "docs/world/look22/targets/sheet.png";
    write(out, w, h, &px);
    println!("{out}");
}
