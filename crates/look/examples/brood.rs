//! **Every bred kind's colours on one sheet**, lit, on its own floor, grouped
//! by haunt.
//!
//! ```text
//! cargo run --release -p look --example brood
//! ```
//!
//! A row a kind: its number, its school, then a painted side view (back,
//! flank, belly, mark, head) with its school's colour, and the same again as a
//! red-green colour-blind eye has it. Prints the closest pairs.

use look::brood::{self, accent_of, apart, coats, floor_of, nearness, red_green_blind};
use look::sheet::{box_at, byte, text, write};
use sim::breed::homes::haunt_of;
use sim::breed::world::{ALL, KINDS, genome_of};

const W: usize = 640;
const ROW: usize = 26;
const HALF: usize = W / 2;

fn main() {
    let from = std::time::Instant::now();
    let coats = coats();
    println!("coats(): {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
    let mut order: Vec<usize> = (0..ALL).collect();
    order.sort_by_key(|&k| (k >= KINDS, haunt_of(k) as usize, k));
    let lines = ALL.div_ceil(2);
    let h = lines * ROW;
    let mut px = vec![[20u8, 20, 24]; W * h];
    for (n, &k) in order.iter().enumerate() {
        let (x0, y0) = (n / lines * HALF, n % lines * ROW);
        let coat = &coats[k];
        let school = accent_of(genome_of(k));
        let g = genome_of(k);
        let name = g.organ.schools.primary.name();
        for (dx, blind) in [(64, false), (192, true)] {
            let see = |c: [f32; 3]| {
                let c = brood::seen(k, c);
                byte(if blind { red_green_blind(c) } else { c })
            };
            let floor = floor_of(k);
            let floor = byte(if blind { red_green_blind(floor) } else { floor });
            let x = x0 + dx;
            box_at(&mut px, W, (x, y0), (126, ROW), floor);
            // A side view: tail, body (back, flank, belly), marks, head, legs.
            box_at(&mut px, W, (x + 8, y0 + 10), (18, 5), see(coat.flank));
            box_at(&mut px, W, (x + 24, y0 + 5), (56, 4), see(coat.back));
            box_at(&mut px, W, (x + 24, y0 + 9), (56, 8), see(coat.flank));
            box_at(&mut px, W, (x + 24, y0 + 17), (56, 3), see(coat.belly));
            for m in [32, 46, 64] {
                box_at(&mut px, W, (x + m, y0 + 8), (6, 8), see(coat.mark));
            }
            box_at(&mut px, W, (x + 80, y0 + 4), (16, 11), see(coat.flank));
            for leg in [28, 68] {
                box_at(&mut px, W, (x + leg, y0 + 20), (6, 5), see(coat.mark));
            }
            if let Some(m) = school {
                box_at(&mut px, W, (x + 82, y0 + 1), (12, 6), see(brood::school(m)));
                box_at(&mut px, W, (x + 68, y0 + 5), (12, 9), see(brood::school(m)));
                box_at(
                    &mut px,
                    W,
                    (x + 100, y0 + 6),
                    (18, 12),
                    see(brood::school(m)),
                );
            } else if name == "stone" {
                box_at(
                    &mut px,
                    W,
                    (x + 100, y0 + 6),
                    (18, 12),
                    see(look::magic::STONE),
                );
            }
        }
        let label = format!("{k} {name}");
        text(&mut px, W, x0 + 2, y0 + 4, &label.to_uppercase());
        let haunt = format!("{:?}", haunt_of(k));
        text(&mut px, W, x0 + 2, y0 + 15, &haunt.to_uppercase());
    }
    write("target/brood_sheet.ppm", W, h, &px);

    println!("a school's share of the side view: parts alone, then as worn");
    for k in 0..ALL {
        if let Some(m) = accent_of(genome_of(k)) {
            let (boxes, n) = brood::rest_of(k);
            let boxes = &boxes[..n];
            println!(
                "  {k} {m:?}: {:.2} {:.2}",
                brood::school_share(boxes, &[], 160),
                brood::school_share(boxes, &brood::marks(boxes), 160),
            );
        }
    }

    let seen = |k: usize| brood::seen(k, coats[k].flank);
    for (label, least) in [("same haunt", 1.0), ("same place", 0.01)] {
        let mut pairs = Vec::new();
        for a in 0..ALL {
            for b in 0..a {
                if nearness(a, b) >= least {
                    let d = apart(seen(a), seen(b));
                    let c = apart(red_green_blind(seen(a)), red_green_blind(seen(b)));
                    pairs.push((d, c, b, a));
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{label}: {} pairs; closest whole-eye:", pairs.len());
        for p in &pairs[..5] {
            println!("  {} {}: {:.3} (colour-blind {:.3})", p.2, p.3, p.0, p.1);
        }
        pairs.sort_by(|a, b| a.1.total_cmp(&b.1));
        let merged = pairs.iter().filter(|p| p.1 < 0.04).count();
        println!("  closest colour-blind; {merged} under 0.04:");
        for p in &pairs[..8] {
            println!("  {} {}: {:.3} (colour-blind {:.3})", p.2, p.3, p.0, p.1);
        }
    }
    let floor = (0..ALL)
        .map(|k| apart(seen(k), floor_of(k)))
        .fold(1.0f32, f32::min);
    let own = (0..ALL)
        .filter_map(|k| {
            Some(apart(
                seen(k),
                brood::seen(k, brood::school(accent_of(genome_of(k))?)),
            ))
        })
        .fold(1.0f32, f32::min);
    println!("least to floor {floor:.3}; least to own accent {own:.3}");
    let lch = |c| look::tint::Lch::of(c);
    let most = |f: &dyn Fn(usize) -> f32| (0..ALL).map(f).fold(0.0f32, f32::max);
    println!(
        "most body chroma {:.3}; most mark contrast {:.3}",
        most(&|k| lch(coats[k].flank).c),
        most(&|k| apart(coats[k].flank, coats[k].mark)),
    );
    for m in sim::breed::Magic::ALL {
        let near = (0..ALL)
            .map(|k| apart(seen(k), brood::seen(k, brood::school(m))))
            .fold(1.0f32, f32::min);
        println!(
            "  {m:?}: chroma {:.3}; nearest body {near:.3}",
            lch(brood::school(m)).c
        );
    }
    let lake = (0..KINDS)
        .map(|k| brood::hue_apart(seen(k), [0.06, 0.34, 0.42]))
        .fold(1.0f32, f32::min);
    println!("least hue to the lake {lake:.3}");
}
