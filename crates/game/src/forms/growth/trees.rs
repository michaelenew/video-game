//! **Trees**, by habit (`Plant::variant`: 0 broadleaf, 1 conifer, 2 old and
//! gnarled, 3 willow, 4 the bowl’s giant), each in two forms that are one tree: the near form
//! (a trunk that flares into roots and forks into limbs, a crown of twenty
//! clumps with gaps and a dark heart showing through them; a conifer's
//! drooping tiers) and the far form (the same crown at a fifth of the
//! clumps, no limbs: the same silhouette, a handful of lumps on a stick).
//! The one giant keeps its limbs and crown at either distance.
//!
//! **Budget, vertices a tree** (`tests::a_tree_stays_in_its_budget` holds
//! it): near 800, far 140 -- today's were 570 and 220. A near tree costs a
//! clump (`rings * sides + 2`, 26 for 3 x 8) per twenty of its leaves, and a
//! limb costs `points * sides`. The far trees, which are most of what is
//! drawn, are *cheaper* than they were.

use bevy::prelude::*;
use look::Palette;
use sim::underfall::growth::Plant;

use super::shapes::{Needles, limb, lump, skirt};
use super::{mix, plant_at, scale, seed_of};
use crate::forms::Kit;
use crate::shapes::hash01;

const TAU: f32 = std::f32::consts::TAU;

/// What every habit is built from.
struct Tree<'a> {
    base: Vec3,
    h: f32,
    r: f32,
    seed: u32,
    way: Vec3,
    pal: &'a Palette,
    leaf: [f32; 3],
    bark: [f32; 3],
    near: bool,
    /// One of the bowl's (`bowl_tree`).
    bowl: bool,
}

impl Tree<'_> {
    fn hash(&self, a: u32, b: u32) -> f32 {
        hash01(self.seed, a, b)
    }

    /// A leaf's colour on a clump: this tree's green, a little off by
    /// `tone`, in `depth`'s shade.
    fn crown(
        &self,
        tone: [f32; 3],
        depth_at: impl Fn(Vec3) -> f32,
    ) -> impl Fn(Vec3, f32, f32) -> [f32; 3] {
        move |pos, up, k| look::cover::crown_leaf(tone, up, depth_at(pos), k)
    }

    /// The trunk, in `pts` points from the ground to the fork at `bole`
    /// high, leaning `lean` over and kinked sideways by `kink`; a flare of
    /// root at its foot and, near, buttresses running into the ground.
    /// Returns the fork.
    fn trunk(&self, kit: &mut Kit, bole: f32, lean: f32, kink: f32, thick: f32) -> Vec3 {
        let (r, base, way) = (self.r * thick, self.base, self.way);
        let side = Vec3::new(-way.z, 0.0, way.x);
        let at = |f: f32| {
            base + Vec3::Y * bole * f
                + way * lean * f * f
                + side * kink * (f * 3.3 + self.hash(1, 1) * 6.0).sin() * f
        };
        let fs: [f32; 5] = [0.0, 0.05, 0.3, 0.65, 1.0];
        let radii = [r * 1.7, r * 1.5, r * 1.0, r * 0.82, r * 0.6];
        let mut pts = [Vec3::ZERO; 5];
        for (p, f) in pts.iter_mut().zip(fs) {
            *p = at(f);
        }
        // The first ring is in the ground, so the flare has no edge.
        pts[0] -= Vec3::Y * 0.25;
        let bark = self.bark;
        let pal = self.pal;
        let paint = move |pos: Vec3, up: f32, k: f32| {
            let foot = (1.0 - (pos.y - base.y) / (bole * 0.25 + 0.4)).clamp(0.0, 1.0);
            look::cover::bark_at(pal, bark, up * 0.6, foot, k)
        };
        limb(
            kit,
            &pts,
            &radii,
            if self.near { 7 } else { 4 },
            self.seed,
            false,
            &paint,
        );
        if self.near {
            // Buttress roots: out over the ground and into it.
            let n = 3 + (self.seed % 3);
            for i in 0..n {
                let a = i as f32 / n as f32 * TAU + self.hash(i, 20) * 1.4;
                let d = Vec3::new(a.cos(), 0.0, a.sin());
                let pts = [
                    base + d * r * 0.7 + Vec3::Y * (r * 0.9 + 0.2),
                    base + d * r * 1.8 + Vec3::Y * (r * 0.3 + 0.05),
                    base + d * r * 3.0 + d * r * self.hash(i, 21) - Vec3::Y * 0.12,
                ];
                limb(
                    kit,
                    &pts,
                    &[r * 0.5, r * 0.36, r * 0.16],
                    4,
                    self.seed ^ i,
                    false,
                    &paint,
                );
            }
        }
        at(1.0)
    }

    /// A limb from the fork out to `to`, bowed up by `bow`.
    fn bough(&self, kit: &mut Kit, from: Vec3, to: Vec3, thick: f32, bow: f32, i: u32) {
        let (bark, pal) = (self.bark, self.pal);
        let paint =
            move |_: Vec3, up: f32, k: f32| look::cover::bark_at(pal, bark, up * 0.5, 0.0, k);
        let r0 = self.r * thick;
        let d = to - from;
        let pts = [
            from,
            from + d * 0.35 + Vec3::Y * bow,
            from + d * 0.7 + Vec3::Y * bow * 0.6,
            to,
        ];
        limb(
            kit,
            &pts,
            &[r0 * 0.7, r0 * 0.5, r0 * 0.32, r0 * 0.1],
            5,
            self.seed ^ (i * 31),
            true,
            &paint,
        );
    }

    fn leaf_tone(&self, k: u32, drift: [f32; 3], by: f32) -> [f32; 3] {
        mix(self.leaf, mix(self.leaf, drift, 0.5), by * self.hash(k, 30))
    }
}

/// Where on a crown's skin the `j`th of `n` clumps is: a golden spiral over
/// the upper part of an ellipsoid, a little off.
fn on_shell(seed: u32, j: u32, n: u32, floor: f32) -> Vec3 {
    let y = floor + (0.95 - floor) * (j as f32 + 0.5) / n as f32;
    let a = j as f32 * 2.399_963 + hash01(seed, j, 40) * 0.8;
    let rho = (1.0 - y * y).max(0.0).sqrt();
    Vec3::new(a.cos() * rho, y, a.sin() * rho)
}

/// **A tree** at its entry's place, by its habit. `near` is the near form
/// (limbs, roots, many clumps); not near, the far form of the same tree.
pub fn tree(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette, near: bool) {
    grow(kit, o, p, pal, near, false);
}

/// **A tree of the bowl over the pit**: the same forms under its day, with
/// its own bark (`look::bowl`) and a pine whose tiers close up to the tip.
pub fn bowl_tree(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette, near: bool) {
    grow(kit, o, p, pal, near, true);
}

fn grow(kit: &mut Kit, o: Vec3, p: &Plant, pal: &Palette, near: bool, bowl: bool) {
    let seed = seed_of(p);
    let pine = p.variant == 1;
    let t = p.yaw as f32 / 65536.0 * TAU;
    let tr = Tree {
        base: plant_at(p, o),
        h: p.h as f32 / 100.0,
        r: p.r as f32 / 100.0,
        seed,
        way: Vec3::new(t.cos(), 0.0, t.sin()),
        pal,
        leaf: look::cover::tree_leaf(pal, pine, hash01(seed, 5, 1), hash01(seed, 6, 1)),
        bark: scale(
            match (bowl, pine) {
                (false, _) => pal.bark(),
                (true, false) => look::bowl::BARK,
                (true, true) => look::bowl::PINE_BARK,
            },
            0.8 + 0.4 * hash01(seed, 2, 1),
        ),
        // The great fork is skyline even from the far side of the bowl.
        // Losing its boughs there left a gap of tens of metres under the crown.
        near: near || (bowl && p.variant == 4),
        bowl,
    };
    let from = kit.len();
    match p.variant {
        1 => conifer(kit, &tr),
        2 => gnarled(kit, &tr),
        3 => willow(kit, &tr),
        4 if bowl => great_tree(kit, &tr),
        _ => broadleaf(kit, &tr),
    }
    // What the crown's underside and the trunk are lent: the shade's light,
    // else they draw black under a bright crown.
    super::lift(kit, from, pal);
}

fn broadleaf(kit: &mut Kit, t: &Tree) {
    let h = t.h;
    let bole = h * (0.34 + 0.08 * t.hash(2, 2));
    let fork = t.trunk(kit, bole, h * (0.02 + 0.05 * t.hash(1, 1)), h * 0.012, 1.0);
    canopy(kit, t, fork, bole, false);
}

// A normal tree flares to 170% of its radius. At the scale of the
// pit's shaft that would bury a walking player in metres of bark.
fn great_tree(kit: &mut Kit, t: &Tree) {
    use sim::underfall::bowl::{FORK, SHOULDER};
    let bole = (FORK - SHOULDER) as f32 / 100.;
    let fork = t.base + Vec3::Y * bole;
    let mut last = [0; 2];
    let centre = t.base.lerp(fork, 0.5);
    let cap = kit.vert(fork, Vec3::Y, t.bark, 1.);
    for i in 0..=128 {
        let a = TAU * (i % 128) as f32 / 128.;
        let out = Vec3::new(a.cos(), 0., a.sin());
        let k = t.hash(i % 128, 52);
        let bottom = kit.vert(
            t.base + out * t.r,
            out,
            look::cover::bark_at(t.pal, t.bark, 0.3, 1., k),
            1.,
        );
        let top = kit.vert(
            fork + out * t.r * 0.5,
            out,
            look::cover::bark_at(t.pal, t.bark, 0.3, 0., k),
            1.,
        );
        if i > 0 {
            kit.tri_about(last[0], bottom, top, centre);
            kit.tri_about(last[0], top, last[1], centre);
            kit.tri_about(last[1], top, cap, centre);
        }
        last = [bottom, top];
    }
    canopy(kit, t, fork, bole, true);
}

fn canopy(kit: &mut Kit, t: &Tree, fork: Vec3, bole: f32, giant: bool) {
    let h = t.h;
    // The crown: wider than a fighter would guess, a dome with a flat-ish
    // floor, a heart in it.
    let rad = h * (0.27 + 0.07 * t.hash(3, 3));
    let tall = (h - bole) * 0.5;
    let heart = fork + Vec3::Y * (tall * 0.85) + t.way * h * 0.03;
    let n = if t.near { 14 + t.seed % 5 } else { 5 };
    let (rings, sides) = if t.near { (3, 8) } else { (2, 6) };
    let fresh = [0.5, 0.75, 0.25];
    let depth_of = move |pos: Vec3| 1.0 - ((pos - heart).length() / (rad * 1.15)).clamp(0.0, 1.0);
    // The dark heart, seen through the gaps.
    let core = look::cover::crown_leaf(t.leaf, 0.35, 0.55, 0.5);
    lump(
        kit,
        heart,
        Vec3::new(rad * 0.55, tall * 0.5, rad * 0.55),
        t.seed ^ 77,
        (2, 6),
        heart,
        0.5,
        1.0,
        &|_, _, _| core,
    );
    let mut tips = [Vec3::ZERO; 24];
    for j in 0..n {
        let d = on_shell(t.seed, j, n, -0.3);
        let s = 0.62 + 0.38 * t.hash(j, 41);
        let c = heart + Vec3::new(d.x * rad * s, d.y * tall * s, d.z * rad * s);
        let rc = rad * (0.3 + 0.13 * t.hash(j, 42)) * if t.near { 1.0 } else { 1.45 };
        let tone = t.leaf_tone(j, fresh, 0.6);
        let tone = mix(tone, t.pal.moss(), 0.35 * t.hash(j, 43));
        let paint = t.crown(tone, depth_of);
        lump(
            kit,
            c,
            Vec3::new(rc, rc * 0.74, rc),
            t.seed ^ ((j + 1) * 97),
            (rings, sides),
            heart,
            0.55,
            1.0,
            &paint,
        );
        tips[j as usize] = c;
    }
    if t.near {
        // Ragged edge: small clumps standing off the skin.
        for j in 0..5u32 {
            let d = on_shell(t.seed ^ 5, j, 5, 0.0);
            let c = heart + Vec3::new(d.x * rad * 1.08, d.y * tall * 1.0, d.z * rad * 1.08);
            let rc = rad * (0.13 + 0.06 * t.hash(j, 44));
            let paint = t.crown(t.leaf_tone(j + 9, fresh, 0.7), depth_of);
            lump(
                kit,
                c,
                Vec3::new(rc, rc * 0.8, rc),
                t.seed ^ (j + 50),
                (2, 5),
                heart,
                0.5,
                1.0,
                &paint,
            );
        }
        // Boughs from the fork into the crown, to some of the clumps.
        let l = 4 + t.seed % 2;
        for i in 0..l {
            let tip = tips[(i * n / l) as usize];
            let end = tip.lerp(heart, 0.25);
            // The metre-scale flare on a sapling would protrude through
            // the giant's narrow fork. Seat each limb in the tapered bole
            // and fan the lower boughs out before the flat cap is in view.
            let (start, thick) = if giant {
                (fork - Vec3::Y * t.r * (0.38 + 0.12 * i as f32), 0.61)
            } else {
                (fork, 1.0 - 0.1 * i as f32)
            };
            t.bough(kit, start, end, thick, h * 0.03, i);
        }
    }
}

fn gnarled(kit: &mut Kit, t: &Tree) {
    let h = t.h;
    let bole = h * (0.36 + 0.08 * t.hash(2, 2));
    // Thick, leaning and kinked.
    let fork = t.trunk(kit, bole, h * (0.1 + 0.1 * t.hash(1, 1)), h * 0.05, 1.3);
    let side = Vec3::new(-t.way.z, 0.0, t.way.x);
    let dry = [0.55, 0.5, 0.2];
    let n = if t.near { 3 + t.seed % 2 } else { 2 };
    let (rings, sides) = if t.near { (3, 8) } else { (2, 6) };
    let heart = fork + t.way * h * 0.16 + Vec3::Y * h * 0.1;
    let depth_of = move |pos: Vec3| 1.0 - ((pos - heart).length() / (h * 0.4)).clamp(0.0, 1.0);
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU + t.hash(i, 50) * 1.2;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        // Long, almost level, bending over; the leaves a pad at each end.
        let reach = h * (0.3 + 0.12 * t.hash(i, 51));
        let end =
            fork + dir * reach + Vec3::Y * h * (0.05 + 0.1 * t.hash(i, 52)) + t.way * h * 0.05;
        if t.near {
            t.bough(kit, fork, end, 1.3, h * 0.05, i);
            let mid = fork.lerp(end, 0.62) + Vec3::Y * h * 0.05;
            let rc = h * 0.12;
            let paint = t.crown(t.leaf_tone(i + 20, dry, 0.8), depth_of);
            lump(
                kit,
                mid,
                Vec3::new(rc, rc * 0.4, rc),
                t.seed ^ ((i + 1) * 13),
                (2, 7),
                heart,
                0.5,
                1.0,
                &paint,
            );
        }
        let rc = h * (0.13 + 0.04 * t.hash(i, 53)) * if t.near { 1.0 } else { 1.3 };
        let paint = t.crown(t.leaf_tone(i, dry, 0.9), depth_of);
        lump(
            kit,
            end + Vec3::Y * rc * 0.2,
            Vec3::new(rc, rc * 0.45, rc),
            t.seed ^ ((i + 3) * 29),
            (rings, sides),
            heart,
            0.5,
            1.0,
            &paint,
        );
    }
    // A pad over the trunk.
    let rc = h * 0.17;
    let paint = t.crown(t.leaf_tone(30, dry, 0.5), depth_of);
    lump(
        kit,
        heart + Vec3::Y * h * 0.08,
        Vec3::new(rc, rc * 0.45, rc),
        t.seed ^ 61,
        (rings, sides),
        heart,
        0.5,
        1.0,
        &paint,
    );
    if t.near {
        // A dead limb, bare, reaching up and away.
        let tip = fork + side * h * 0.2 + Vec3::Y * h * 0.32 - t.way * h * 0.05;
        t.bough(kit, fork, tip, 0.8, h * 0.02, 9);
    }
}

fn willow(kit: &mut Kit, t: &Tree) {
    let h = t.h;
    let bole = h * (0.28 + 0.06 * t.hash(2, 2));
    let fork = t.trunk(kit, bole, h * 0.04, h * 0.015, 1.1);
    let pale = [0.62, 0.7, 0.35];
    let heart = fork + Vec3::Y * h * 0.2;
    let depth_of = move |pos: Vec3| 1.0 - ((pos - heart).length() / (h * 0.45)).clamp(0.0, 1.0);
    let arms = if t.near { 5 } else { 3 };
    let floor = t.base.y + 0.9;
    for i in 0..arms {
        let a = i as f32 / arms as f32 * TAU + t.hash(i, 60) * 0.8;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        // Up and out, then over and down: the arch the curtain hangs from.
        let tip = fork + dir * h * 0.36 + Vec3::Y * h * 0.2;
        if t.near {
            t.bough(kit, fork, tip, 0.9, h * 0.1, i);
        }
        let strands = if t.near { 5 } else { 1 };
        for s in 0..strands {
            let u = if t.near {
                0.45 + 0.55 * (s as f32 + t.hash(i * 8 + s, 61)) / strands as f32
            } else {
                0.85
            };
            let hang = fork.lerp(tip, u) + Vec3::Y * h * 0.1 * (1.0 - (2.0 * u - 1.0).abs());
            let len = ((hang.y - floor) * (0.7 + 0.28 * t.hash(i * 8 + s, 62))).max(h * 0.12);
            let w = h * if t.near { 0.03 } else { 0.1 };
            let c = hang + dir * w * 0.5 - Vec3::Y * len * 0.5;
            let tone = mix(t.leaf, pale, 0.45 + 0.35 * t.hash(i * 8 + s, 63));
            let paint = t.crown(tone, depth_of);
            let (rings, sides) = if t.near { (3, 5) } else { (2, 5) };
            lump(
                kit,
                c,
                Vec3::new(w, len * 0.5, w * 1.4),
                t.seed ^ ((i * 8 + s + 1) * 71),
                (rings, sides),
                heart,
                0.35,
                1.0,
                &paint,
            );
        }
    }
    // The dome the curtains hang from.
    let n = if t.near { 4 } else { 2 };
    for j in 0..n {
        let d = on_shell(t.seed, j, n, 0.1);
        let c = heart + Vec3::new(d.x * h * 0.16, d.y * h * 0.1 + h * 0.08, d.z * h * 0.16);
        let rc = h * (0.16 + 0.04 * t.hash(j, 64));
        let paint = t.crown(mix(t.leaf, pale, 0.3), depth_of);
        lump(
            kit,
            c,
            Vec3::new(rc, rc * 0.6, rc),
            t.seed ^ ((j + 5) * 53),
            (2, 7),
            heart,
            0.5,
            1.0,
            &paint,
        );
    }
}

fn conifer(kit: &mut Kit, t: &Tree) {
    let h = t.h;
    let lean = t.way * h * 0.03;
    // The trunk runs to the tip; the tiers hide most of it.
    let up = if t.bowl { 0.78 } else { 0.9 };
    let fork = t.trunk(kit, h * up, h * 0.03, h * 0.008, 1.0);
    let _ = fork;
    let tiers = if t.near {
        8 + (h as usize / 8).min(3)
    } else {
        4
    };
    let sides = if t.near { 10 } else { 7 };
    let leaf = t.leaf;
    let top = move |edge: f32, k: f32| look::cover::needle_tier(leaf, edge, false, k);
    let under = move |k: f32| look::cover::needle_tier(leaf, 0.0, true, k);
    let needles = Needles {
        top: &top,
        under: &under,
    };
    // Far off the tiers are fewer, so each is broader and hangs lower: the
    // same dark mass, not a spire with a few collars.
    let widest = h * (0.17 + 0.03 * t.hash(4, 4)) * if t.near { 1.0 } else { 1.3 };
    // The bowl's pine: tiers laid evenly to the tip, each reaching down
    // over the one below, so no trunk shows between them.
    if t.bowl {
        let tiers = if t.near { 12 } else { 5 };
        let (foot, top) = (0.16, 0.90);
        let step = h * (top - foot) / (tiers - 1) as f32;
        for k in 0..tiers {
            let f = k as f32 / (tiers - 1) as f32;
            let y = h * (foot + (top - foot) * f);
            let radius = (widest * (1.0 - 0.86 * f)).max(0.3) * (0.9 + 0.2 * t.hash(k as u32, 70));
            let droop = (step * 1.35)
                .max(radius * 0.5)
                .min(((y - 0.1) / 1.05).max(0.15));
            let c = t.base + Vec3::Y * y + lean * f;
            skirt(
                kit,
                c,
                radius,
                droop,
                sides,
                t.seed ^ (k as u32 * 131),
                &needles,
            );
        }
        let c = t.base + Vec3::Y * h + lean;
        skirt(
            kit,
            c,
            0.22 + h * 0.012,
            step * 1.4,
            6,
            t.seed ^ 17,
            &needles,
        );
        return;
    }
    for k in 0..tiers {
        let f = k as f32 / tiers as f32;
        // The lowest tier a little off the ground, the tiers drawing in.
        let y = h * (0.14 + 0.8 * f.powf(0.92));
        let radius = widest * (1.0 - 0.92 * f).powf(0.9) * (0.88 + 0.24 * t.hash(k as u32, 70));
        let droop = radius * (0.6 + 0.25 * (1.0 - f)) * if t.near { 1.0 } else { 1.25 };
        // A rim never hangs below the ground it stands on.
        let droop = droop.min(((y - 0.1) / 1.05).max(0.15));
        let c = t.base + Vec3::Y * y + lean * f;
        // Tiers are not level: each leans a little off the trunk.
        skirt(
            kit,
            c,
            radius,
            droop,
            sides,
            t.seed ^ (k as u32 * 131),
            &needles,
        );
    }
    // The leader: a last small skirt, nearly a spike.
    let c = t.base + Vec3::Y * h * 0.96 + lean;
    skirt(kit, c, h * 0.035, h * 0.03, 5, t.seed ^ 17, &needles);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn giant_keeps_the_fork_in_the_distance() {
        use sim::underfall::{bowl, growth::Kind};
        let p = Plant {
            kind: Kind::Tree,
            x: 0,
            z: 0,
            y: bowl::SHOULDER,
            r: bowl::GIRTH,
            h: 25500,
            yaw: 0,
            variant: 4,
            sink: 0,
            hard: false,
        };
        let pal = look::palette::of(sim::arena::ArenaId::UNDERFALL);
        let make = |near| {
            let mut kit = Kit::new();
            bowl_tree(&mut kit, Vec3::ZERO, &p, &pal, near);
            kit.p
        };
        let vertices = make(false);
        assert_eq!(vertices, make(true));
        let y = bowl::FORK as f32 / 100.;
        // The low camera sees the stretch immediately above the fork.
        // No isolated cap followed by empty sky before the leafy crown.
        for band in 0..3 {
            let bottom = y + 10. * band as f32;
            assert!(
                vertices
                    .iter()
                    .any(|p| p[1] > bottom && p[1] <= bottom + 10.)
            );
        }
    }
}
