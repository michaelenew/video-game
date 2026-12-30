//! **The picture in words**: what fills the view, said the way the picture
//! would say it to somebody who has never been told what anything is called.
//!
//! The quick eye knows, for every pixel, how far it is and what kind of
//! surface it is (land, a structure of some material, water falling, a body).
//! This reads that into a few short lines: the largest shapes by how much of
//! the screen they cover, which way, how high against the horizon and against
//! the fighter, how far, how bright, whether they move, and how far the ground
//! goes. **Nothing is named**: no table of places or things is consulted, and
//! every piece of geometry is treated alike.

use sim::arena::{Material, Solid};

pub const SKY: u8 = 0;
pub const LAND: u8 = 1;
/// A solid is `SOLID + material`.
const SOLID: u8 = 2;
/// One a fighter raised: stone, like any other.
pub const STONE: u8 = SOLID + Material::Stone as u8;
/// Water standing on end: it comes down rather than lies.
pub const FALLING: u8 = 30;
pub const BODY: u8 = 40;
/// The body of whoever is looking: drawn, and never told as something seen.
pub const SELF: u8 = 41;
/// A tree with its crown, or several together; and low leafy growth.
pub const TREE: u8 = 42;
pub const BUSH: u8 = 43;

/// The tag a box of this material is drawn with.
pub(crate) fn of_material(m: Material) -> u8 {
    SOLID + (m as u8).min(15)
}

/// The tag a solid is drawn with.
pub fn of_solid(s: &Solid) -> u8 {
    let w = (s.max.x.to_f32_for_render() - s.min.x.to_f32_for_render())
        .max(s.max.z.to_f32_for_render() - s.min.z.to_f32_for_render());
    let h = s.max.y.to_f32_for_render() - s.min.y.to_f32_for_render();
    if s.material == Material::Water && h > 4.0 && h > 1.5 * w {
        FALLING
    } else {
        of_material(s.material)
    }
}

/// What the picture knows besides its colours.
#[derive(Clone, Debug, Default)]
pub struct Depth {
    pub tag: Vec<u8>,
    /// 1 / metres ahead; zero where nothing was drawn.
    pub inv: Vec<f32>,
    pub focal: f32,
    pub eye: [f32; 3],
    pub fwd: [f32; 3],
    /// How far out things were drawn.
    pub range: f32,
}

impl Depth {
    /// **The world point a pixel shows**, and what it is (`LAND`, a solid's
    /// tag, `FALLING`, `BODY`): `None` where nothing was drawn (the sky). The
    /// way a picture is read back into the world, for a bot that may only
    /// route over what the picture showed (`play::seen`). The world's frame
    /// (the fighter's), metres.
    pub fn point_at(&self, w: usize, h: usize, x: usize, y: usize) -> Option<([f32; 3], u8)> {
        let i = y * w + x;
        let inv = *self.inv.get(i)?;
        if inv <= 0.0 || self.focal <= 0.0 {
            return None;
        }
        let z = 1.0 / inv;
        let fwd = self.fwd;
        // The canvas's basis: right from the fwd and straight up, up from both.
        let mut right = [-fwd[2], 0.0, fwd[0]];
        let len = (right[0] * right[0] + right[2] * right[2]).sqrt();
        if len < 1e-3 {
            right = [0.0, 0.0, 1.0];
        } else {
            right = [right[0] / len, 0.0, right[2] / len];
        }
        // cross(right, fwd)
        let up = [
            right[1] * fwd[2] - right[2] * fwd[1],
            right[2] * fwd[0] - right[0] * fwd[2],
            right[0] * fwd[1] - right[1] * fwd[0],
        ];
        let cx = (x as f32 + 0.5 - w as f32 * 0.5) / self.focal;
        let cy = (h as f32 * 0.5 - (y as f32 + 0.5)) / self.focal;
        let mut p = [0.0; 3];
        for k in 0..3 {
            p[k] = self.eye[k] + z * (fwd[k] + cx * right[k] + cy * up[k]);
        }
        Some((p, *self.tag.get(i)?))
    }
}

const BLOCK: usize = 4;

struct Part {
    tag: u8,
    blocks: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    near: f32,
    far: f32,
    depth_sum: f32,
    rgb: [f32; 3],
}

/// The lines for a picture: five to eight, short.
pub fn describe(img: &crate::Image) -> Vec<String> {
    let d = &img.depth;
    let (w, h) = (img.w, img.h);
    if d.tag.len() != w * h || d.focal <= 0.0 {
        return Vec::new();
    }
    let (bw, bh) = (w / BLOCK, h / BLOCK);
    // Per block: its dominant tag and mean depth (0: sky).
    let mut cell: Vec<(u8, f32)> = Vec::with_capacity(bw * bh);
    for by in 0..bh {
        for bx in 0..bw {
            let mut counts = [0u16; 64];
            let (mut sum, mut n) = (0.0f32, 0u16);
            for y in by * BLOCK..(by + 1) * BLOCK {
                for x in bx * BLOCK..(bx + 1) * BLOCK {
                    let i = y * w + x;
                    counts[(d.tag[i] as usize).min(63)] += 1;
                    if d.inv[i] > 0.0 {
                        sum += 1.0 / d.inv[i];
                        n += 1;
                    }
                }
            }
            let tag = (0..64).max_by_key(|&t| counts[t]).unwrap_or(0) as u8;
            let depth = if n > 0 { sum / n as f32 } else { 0.0 };
            cell.push((if depth == 0.0 { SKY } else { tag }, depth));
        }
    }
    // Connected pieces: the same kind, near enough in depth (land is one).
    let mut label = vec![usize::MAX; bw * bh];
    let mut parts: Vec<Part> = Vec::new();
    for s in 0..bw * bh {
        let (tag, depth) = cell[s];
        if tag == SKY || label[s] != usize::MAX {
            continue;
        }
        let id = parts.len();
        let mut p = Part {
            tag,
            blocks: 0,
            x0: usize::MAX,
            x1: 0,
            y0: usize::MAX,
            y1: 0,
            near: f32::MAX,
            far: 0.0,
            depth_sum: 0.0,
            rgb: [0.0; 3],
        };
        let mut stack = vec![s];
        label[s] = id;
        let _ = depth;
        while let Some(c) = stack.pop() {
            let (bx, by) = (c % bw, c / bw);
            p.blocks += 1;
            p.x0 = p.x0.min(bx * BLOCK);
            p.x1 = p.x1.max((bx + 1) * BLOCK);
            p.y0 = p.y0.min(by * BLOCK);
            p.y1 = p.y1.max((by + 1) * BLOCK);
            let dc = cell[c].1;
            p.near = p.near.min(dc);
            p.far = p.far.max(dc);
            p.depth_sum += dc;
            let px = img.px[(by * BLOCK + 2) * w + bx * BLOCK + 2];
            for k in 0..3 {
                p.rgb[k] += px[k] as f32 / 255.0;
            }
            let mut push = |n: usize| {
                let (nt, nd) = cell[n];
                let same = nt == tag
                    && label[n] == usize::MAX
                    && (tag == LAND || (nd / dc.max(0.1)).max(dc / nd.max(0.1)) < 1.3);
                if same {
                    label[n] = id;
                    stack.push(n);
                }
            };
            if bx > 0 {
                push(c - 1);
            }
            if bx + 1 < bw {
                push(c + 1);
            }
            if by > 0 {
                push(c - bw);
            }
            if by + 1 < bh {
                push(c + bw);
            }
        }
        parts.push(p);
    }

    let total = (bw * bh) as f32;
    let focal = d.focal;
    let pitch = d.fwd[1].clamp(-1.0, 1.0).asin();
    let elev = |y: f32| pitch + ((h as f32 * 0.5 - y) / focal).atan();
    let around = |x0: usize, x1: usize| {
        let cx = (x0 + x1) as f32 * 0.5;
        ((cx - w as f32 * 0.5) / focal).atan().to_degrees()
    };
    let side = |deg: f32| match deg {
        a if a < -35.0 => "far to the left",
        a if a < -12.0 => "to the left",
        a if a > 35.0 => "far to the right",
        a if a > 12.0 => "to the right",
        _ => "ahead",
    };
    let sky_blocks = cell.iter().filter(|c| c.0 == SKY).count() as f32;
    let mut lines = Vec::new();

    // The structures and bodies: the largest by screen area, and the one that
    // climbs highest on the screen if it is not among them.
    let mut shapes: Vec<&Part> = parts
        .iter()
        .filter(|p| p.tag != LAND && p.tag != SELF && p.blocks >= 3)
        .collect();
    shapes.sort_by_key(|p| std::cmp::Reverse(p.blocks));
    let mut shown: Vec<&Part> = shapes.iter().take(4).copied().collect();
    if let Some(top) = shapes
        .iter()
        .copied()
        .filter(|p| !shown.iter().any(|q| std::ptr::eq(*q, *p)))
        .min_by_key(|p| p.y0)
        .filter(|p| p.y0 + p.y1 < h && elev(p.y0 as f32) > 0.1)
    {
        shown.push(top);
    }
    // A thing that moves is seen though it is small: falling water is never
    // crowded out by what is merely bigger or higher.
    if let Some(f) = shapes
        .iter()
        .copied()
        .find(|p| p.tag == FALLING && !shown.iter().any(|q| std::ptr::eq(*q, *p)))
    {
        shown.push(f);
    }
    // The tallest real height in view, for "taller than anything else".
    let tall = |p: &Part| {
        let mean = p.depth_sum / p.blocks as f32;
        (p.y1 - p.y0) as f32 * mean / focal
    };
    let heights: Vec<f32> = shown.iter().map(|p| tall(p)).collect();
    let tallest = heights.iter().cloned().fold(0.0f32, f32::max);
    for p in shown.iter() {
        let mean = p.depth_sum / p.blocks as f32;
        let (wid, hei) = (
            (p.x1 - p.x0) as f32 * mean / focal,
            (p.y1 - p.y0) as f32 * mean / focal,
        );
        let n_blocks = p.blocks as f32 / total * 100.0;
        let top_out = p.y0 == 0;
        let low_out = p.y1 >= h;
        let lum = (p.rgb[0] * 0.3 + p.rgb[1] * 0.59 + p.rgb[2] * 0.11) / p.blocks as f32;
        let m = [
            p.rgb[0] / p.blocks as f32,
            p.rgb[1] / p.blocks as f32,
            p.rgb[2] / p.blocks as f32,
        ];
        let tone = if lum > 0.72 {
            "pale"
        } else if lum < 0.25 {
            "dark"
        } else if m[2] > m[0] + 0.08 && m[2] >= m[1] {
            "bluish"
        } else if m[1] > m[0] + 0.05 && m[1] >= m[2] {
            "green"
        } else if m[0] > m[2] + 0.08 {
            "warm-toned"
        } else {
            "grey"
        };
        let form = if p.tag == BODY {
            "living-sized shape"
        } else if p.tag == TREE {
            if wid > 1.6 * hei {
                "stand of trees"
            } else {
                "tree"
            }
        } else if p.tag == BUSH {
            "patch of bushes"
        } else if p.tag == FALLING {
            "band streaming downward"
        } else if hei > 2.2 * wid {
            "tall narrow shape"
        } else if wid > 2.2 * hei {
            "long low mass"
        } else {
            "broad mass"
        };
        let climbs = if top_out {
            "rises out of sight above the view".to_string()
        } else {
            let e = elev(p.y0 as f32).to_degrees();
            if e > 8.0 {
                format!("its top is {e:.0} degrees above the horizon")
            } else if e > -2.0 {
                "its top is near the horizon".to_string()
            } else {
                "it lies below the horizon".to_string()
            }
        };
        let size = if top_out || low_out {
            format!("at least {hei:.0} m tall")
        } else {
            format!("about {hei:.0} m tall, {wid:.0} m across")
        };
        let dist = if (p.far - p.near) / mean.max(1.0) > 0.5 {
            format!("{:.0}-{:.0} m away", p.near, p.far)
        } else {
            format!("{mean:.0} m away")
        };
        let mut s = format!(
            "a {tone} {form}, {}, {dist}, {size}, {climbs}, {n_blocks:.0}% of the view",
            side(around(p.x0, p.x1)),
        );
        if hei >= tallest && hei > 30.0 && heights.iter().filter(|&&o| o > hei * 0.8).count() == 1 {
            s.push_str(", taller than anything else in view");
        } else if hei > 20.0 {
            s.push_str(&format!(", about {:.0} times your height", hei / 2.0));
        }
        if p.tag == FALLING {
            s.push_str(", moving");
        }
        lines.push(s);
    }

    // The ground.
    let land: Option<&Part> = parts
        .iter()
        .filter(|p| p.tag == LAND)
        .max_by_key(|p| p.blocks);
    if let Some(l) = land {
        let far = l.far.max(0.0);
        let reach = if far > 0.0 { far } else { d.range };
        let cover = l.blocks as f32 / total * 100.0;
        let open = if reach >= d.range * 0.9 {
            format!(
                "ground continues far beyond, to about {:.0} m and out of sight",
                reach
            )
        } else {
            format!("ground runs out to about {:.0} m", reach)
        };
        lines.push(format!("{open}; ground is {cover:.0}% of the view"));
    } else {
        lines.push("no ground in view".to_string());
    }
    lines.push(format!(
        "sky {:.0}% of the view; the horizon is {}",
        sky_blocks / total * 100.0,
        {
            let hz = h as f32 * 0.5 + pitch.tan() * focal;
            if hz < 0.0 {
                "above the top of the view".to_string()
            } else if hz > h as f32 {
                "below the bottom of the view".to_string()
            } else {
                format!("{:.0}% of the way down the view", hz / h as f32 * 100.0)
            }
        }
    ));
    lines.truncate(9);
    lines.extend(crate::spells::describe(&img.bright, w));
    lines.extend(crate::climb::describe(&img.lamps, w, h));
    lines
}
