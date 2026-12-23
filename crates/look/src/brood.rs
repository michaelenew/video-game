//! **A bred creature's skin, from its genes** (`docs/world/look15/bodies`).
//!
//! The dozen are drawn as the boxes a blow is tested against
//! (`game::wild`), and were one flat hue a kind. Here the colour of every
//! point of those boxes is worked out from what the genome says the animal
//! is and which part of it the point is on, so the shapes stay exactly what
//! is solid and the animal gets:
//!
//! - **a coat from its hide** -- the hue its hide runs to, turned a little
//!   by its own sliders so two kinds of one hide differ;
//! - **tone that follows the body**: a darker back, a pale belly, legs that
//!   darken to the foot, creased joints, worn knees and back;
//! - **a surface that says what it is**: blotched skin, streaked fur, plates
//!   with seams, a ringed shell, banded chitin, rows of feathers, a spotted
//!   wet hide;
//! - **its weapons in bone** -- horns, claws, blades, a club or sting, the
//!   teeth along a jaw -- which is the palest thing on it;
//! - **eyes** ([`eyes`]).
//!
//! **Everything is warm or pale.** The Underfall's ground is a dark
//! blue-green, so no coat is, and no flank is darker than
//! [`FLANK_DARKEST`]. Colours are sRGB, each channel at or under one.

pub use crate::tint::Rgb;
use crate::tint::{Lch, mix};
use sim::breed::{Eyes, Genome, Hide, Jaw, Magic, Medium, TailTip, Tip};

/// The least Oklab lightness a flank may have: under it an animal is lost on
/// the cave's floor.
pub const FLANK_DARKEST: f32 = 0.62;

/// What part of the animal a box is, read off its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Torso, neck and tail.
    Body,
    Head,
    Jaw,
    Tail,
    /// The last of the tail.
    Tip,
    /// A limb's two segments.
    Leg,
    Foot,
    Wing,
    /// Horns, a crest or a frill.
    Crown,
    /// A shell or a ridge along the back.
    Armour,
    /// Sacs and a gland: soft, swollen.
    Sac,
    /// A light it carries.
    Lamp,
    /// The structure a school of magic shows on it.
    Magic(Magic),
}

impl Part {
    pub fn of(name: &str) -> Part {
        if let Some(rest) = name.strip_prefix("look.") {
            return Part::Magic(match rest.split('.').next() {
                Some("stone") => Magic::Stone,
                Some("air") => Magic::Air,
                Some("fire") => Magic::Fire,
                Some("blood") => Magic::Blood,
                Some("shadow") => Magic::Shadow,
                Some("light") => Magic::Light,
                Some("dark") => Magic::Dark,
                _ => Magic::None,
            });
        }
        let limb = ["fore.", "midfore.", "midhind.", "hind."]
            .iter()
            .any(|s| name.starts_with(s));
        match name {
            "head" => Part::Head,
            "jaw" => Part::Jaw,
            "tail tip" => Part::Tip,
            "horns" | "crest" | "frill" => Part::Crown,
            "shell" | "ridge" => Part::Armour,
            "sacs" => Part::Sac,
            "sail" => Part::Wing,
            "lamp" => Part::Lamp,
            _ if name.starts_with("wing") => Part::Wing,
            _ if name.starts_with("tail") => Part::Tail,
            _ if limb && name.ends_with(".foot") => Part::Foot,
            _ if limb => Part::Leg,
            _ if name.ends_with("gland") || name.ends_with("sac") => Part::Sac,
            _ if name.contains("wing") || name.contains("fin") => Part::Wing,
            _ => Part::Body,
        }
    }
}

/// One kind's colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coat {
    pub hide: Hide,
    pub flank: Rgb,
    pub back: Rgb,
    pub belly: Rgb,
    /// The pattern on the flank and back.
    pub mark: Rgb,
    /// Seams, joints and the inside of a mouth.
    pub crease: Rgb,
    /// Horn, claw and tooth.
    pub bone: Rgb,
}

/// A number in 0 to 1 that is the kind's own, from its sliders and limbs.
fn own(g: &Genome, salt: u32) -> f32 {
    let s = &g.sliders;
    let mut h = 0x811c_9dc5u32 ^ salt.wrapping_mul(0x9E37_79B9);
    let mut eat = |v: u32| h = (h ^ v).wrapping_mul(0x0100_0193).rotate_left(5);
    for x in [s.size, s.mass, s.pitch, s.speed, s.reaction, s.aggression] {
        eat(x.raw() as u32);
    }
    for limb in g.limbs.iter().flatten() {
        eat(limb.length.raw() as u32);
        eat(limb.tip as u32);
    }
    eat(g.minors.jaw as u32);
    eat(g.minors.crown as u32);
    (h >> 8) as f32 / (1u32 << 24) as f32
}

impl Coat {
    pub fn of(g: &Genome) -> Coat {
        // Hue (turns of Oklab), chroma and lightness each hide runs to.
        let (hue, chroma, light) = match g.minors.hide {
            Hide::Skin => (0.99, 0.07, 0.73),
            Hide::Fur => (0.165, 0.095, 0.66),
            Hide::Plates => (0.235, 0.08, 0.75),
            Hide::Shell => (0.115, 0.12, 0.65),
            Hide::Chitin => (0.05, 0.135, 0.64),
            Hide::Feathers => (0.90, 0.055, 0.74),
            // A wet hide in the water is the pale pink of a cave newt; on
            // land, a yellow-olive.
            Hide::Slick if g.form.medium != Medium::Land => (0.96, 0.08, 0.76),
            Hide::Slick => (0.31, 0.11, 0.70),
        };
        let flank = Lch {
            l: (light + (own(g, 1) - 0.5) * 0.18).max(FLANK_DARKEST),
            c: chroma * (0.55 + 0.95 * own(g, 2)),
            h: (hue + (own(g, 3) - 0.5) * 0.22 + 1.0).fract(),
        };
        let back = flank.lighter(-0.15).vivid(1.15);
        let mark = flank.lighter(-0.27).vivid(1.1).turned(-0.02);
        let belly = Lch {
            l: (flank.l + 0.16).min(0.9),
            c: flank.c * 0.45,
            h: 0.22,
        };
        Coat {
            hide: g.minors.hide,
            flank: flank.rgb(),
            back: back.rgb(),
            belly: belly.rgb(),
            mark: mark.rgb(),
            crease: flank.lighter(-0.36).rgb(),
            bone: Lch::new(0.92, 0.04, 0.23).rgb(),
        }
    }
}

/// One point of a part.
#[derive(Clone, Copy, Debug)]
pub struct Point {
    /// Where it is on the body at rest, metres: along, up, across.
    pub at: [f32; 3],
    /// Its surface's upward share, -1 (faces the floor) to 1 (the sky).
    pub up: f32,
    /// Where on its own box, each -1 to 1: along, up, across.
    pub local: [f32; 3],
    /// The body's length and its height, metres.
    pub length: f32,
    pub height: f32,
}

/// The colour of a school's magic where it shows on an animal.
fn school(m: Magic) -> Rgb {
    match m {
        Magic::None | Magic::Stone => crate::magic::STONE,
        Magic::Air => [0.82, 0.93, 0.90],
        Magic::Fire => [1.0, 0.55, 0.16],
        Magic::Blood => [0.74, 0.10, 0.16],
        Magic::Shadow => [0.46, 0.30, 0.66],
        Magic::Light => [1.0, 0.92, 0.60],
        Magic::Dark => [0.30, 0.12, 0.40],
    }
}

/// The colour at a point of a part, sRGB.
pub fn paint(coat: &Coat, g: &Genome, part: Part, p: Point) -> Rgb {
    let [u, v, w] = p.local;
    // Features are sized by the body, so a small cross is patterned small.
    let q = [0, 1, 2].map(|k| p.at[k] / p.length.max(0.3));
    let grain = noise([q[0] * 23.0, q[1] * 23.0, q[2] * 23.0]);
    let blot = noise([q[0] * 7.0 + 3.1, q[1] * 7.0, q[2].abs() * 7.0]);

    // Countershading, the whole body one: by which way a face looks and how
    // high it is.
    let back = smooth(0.45, 0.95, p.up);
    let belly = smooth(-0.2, -0.85, p.up).max(smooth(0.42, 0.2, p.at[1] / p.height.max(0.1)) * 0.6);
    let mut c = mix(coat.flank, coat.back, back);
    c = mix(c, coat.belly, belly);

    // The hide's own surface, strongest on the back and flanks.
    let over = 1.0 - belly;
    match coat.hide {
        Hide::Skin => {
            c = mix(c, coat.mark, smooth(0.54, 0.62, blot) * over * 0.9);
        }
        Hide::Fur => {
            let streak = noise([q[0] * 9.0, q[1] * 34.0, q[2] * 34.0]);
            c = mix(c, coat.mark, smooth(0.5, 0.64, streak) * over * 0.85);
            c = mix(c, coat.crease, back * smooth(0.35, 0.0, w.abs()) * 0.6);
        }
        Hide::Plates => {
            // Plates across the body, each worn pale at its front edge and
            // dark in the seam behind it.
            let f = fract(q[0] * 6.0 + noise([q[1] * 9.0, q[2] * 9.0, 0.0]) * 0.35);
            c = mix(c, coat.crease, smooth(0.34, 0.16, f) * over);
            c = mix(c, coat.bone, smooth(0.6, 0.95, f) * over * 0.55);
        }
        Hide::Shell => {
            c = mix(c, coat.mark, smooth(0.52, 0.64, blot) * over * 0.75);
        }
        Hide::Chitin => {
            let f = fract(q[0] * 5.5);
            c = mix(c, coat.crease, smooth(0.38, 0.2, f) * over * 0.9);
            c = mix(c, coat.belly, smooth(0.5, 0.72, f) * back * 0.55);
        }
        Hide::Feathers => {
            // Rows of rounded tips, each row set half a feather along.
            let row = (q[1] + q[2].abs()) * 9.0;
            let f = fract(q[0] * 9.0 + (row.floor() * 0.5) + (fract(row) - 0.5).abs());
            c = mix(c, coat.mark, smooth(0.35, 0.1, f) * over * 0.7);
            c = mix(c, coat.belly, smooth(0.7, 0.95, f) * over * 0.5);
        }
        Hide::Slick => {
            let spot = noise([q[0] * 9.0, q[1] * 9.0 + 7.0, q[2] * 9.0]);
            c = mix(c, coat.mark, smooth(0.58, 0.66, spot) * over);
        }
    }

    match part {
        Part::Body | Part::Tail => {
            // The back worn pale along the spine.
            c = mix(c, coat.belly, back * smooth(0.6, 0.75, grain) * 0.3);
        }
        Part::Head => {
            // A dark mask along the side of the face, where the eyes are.
            let mask = smooth(0.55, 0.85, w.abs()) * smooth(0.45, 0.1, (v - 0.3).abs());
            c = mix(c, coat.mark, mask * 0.8);
            // The muzzle.
            c = mix(c, coat.crease, smooth(0.72, 0.95, u) * 0.6);
        }
        Part::Jaw => {
            c = mix(coat.flank, coat.belly, 0.5);
            // The mouth, dark along its top; its teeth, or a beak's horn.
            c = mix(c, coat.crease, smooth(0.25, 0.7, v));
            match g.minors.jaw {
                Jaw::Teeth | Jaw::Fangs | Jaw::Maw => {
                    let tooth = smooth(0.4, 0.5, (fract((u + 1.0) * 2.5) - 0.5).abs());
                    let row = smooth(0.0, 0.35, v) * smooth(0.4, 0.75, w.abs().max(u));
                    c = mix(c, coat.bone, row * (1.0 - tooth));
                }
                Jaw::Beak => c = mix([0.95, 0.72, 0.30], coat.crease, smooth(0.5, 1.0, u) * 0.6),
                Jaw::Mandibles => c = mix(coat.crease, coat.bone, smooth(0.1, 0.8, u)),
                Jaw::Grinder => {}
            }
        }
        Part::Tip => match g.minors.tail_tip {
            TailTip::Plain => c = mix(c, coat.mark, smooth(0.0, 0.8, u) * 0.6),
            TailTip::Club => c = mix(coat.crease, coat.bone, smooth(0.25, 0.55, grain)),
            TailTip::Blade => c = mix(coat.mark, coat.bone, smooth(0.3, -0.4, v)),
            TailTip::Sting => c = mix(coat.bone, coat.crease, smooth(0.35, 0.8, u)),
        },
        Part::Leg | Part::Foot => {
            // Darker toward the floor, creased at the joints, the joint's
            // face worn.
            let low = smooth(0.4, 0.05, p.at[1] / p.height.max(0.1));
            c = mix(c, coat.mark, low * 0.65);
            c = mix(c, coat.crease, smooth(0.72, 0.95, u.abs()) * 0.55);
            c = mix(
                c,
                coat.belly,
                smooth(0.5, 0.9, u) * smooth(0.6, 0.9, grain) * 0.6,
            );
            if part == Part::Foot {
                let armed = g
                    .limbs
                    .iter()
                    .flatten()
                    .any(|l| matches!(l.tip, Tip::Claw | Tip::Talon | Tip::Hook | Tip::Blade));
                if armed {
                    // Claws in a row along the front of the foot.
                    let claw = smooth(0.2, 0.34, (fract((w + 1.0) * 1.5) - 0.5).abs());
                    c = mix(c, coat.bone, smooth(0.3, 0.65, u) * (1.0 - claw));
                } else if g.limbs.iter().flatten().any(|l| l.tip == Tip::Hoof) {
                    c = mix(c, coat.crease, smooth(-0.1, -0.5, v));
                }
            }
        }
        Part::Wing => {
            // Ribs out along it, its edge darker.
            let rib = smooth(0.3, 0.1, fract((u + 1.0) * 2.0 + w * 0.6));
            c = mix(coat.flank, coat.mark, rib * 0.7);
            c = mix(c, coat.belly, smooth(0.1, -0.8, p.up) * 0.6);
            c = mix(c, coat.crease, smooth(0.7, 0.95, v.abs()) * 0.5);
        }
        Part::Crown => {
            // The coat's darker tone, ribbed, its rim in bone.
            let rib = smooth(0.3, 0.1, fract((w + 1.0) * 2.0));
            c = mix(coat.mark, coat.crease, rib * 0.6);
            let rim = v.max(w.abs());
            c = mix(c, coat.bone, smooth(0.7, 0.92, rim));
        }
        Part::Armour => {
            // Growth rings out from its middle, its crown worn pale.
            let ring = fract((u * u + w * w).sqrt() * 3.0);
            c = mix(coat.back, coat.crease, smooth(0.3, 0.08, ring) * 0.8);
            c = mix(
                c,
                coat.bone,
                smooth(0.55, 0.95, ring) * 0.45 * back.max(0.3),
            );
        }
        Part::Sac => {
            c = mix(coat.belly, [0.93, 0.62, 0.60], 0.6);
            c = mix(c, coat.mark, smooth(0.58, 0.68, blot) * 0.6);
        }
        Part::Lamp => c = [1.0, 0.96, 0.72],
        Part::Magic(m) => {
            // The school's colour, ribbed in the coat's so it grows out of
            // the animal rather than sitting on it.
            let rib = smooth(0.35, 0.12, fract((w + 1.0) * 2.0 + u * 0.5));
            c = mix(school(m), coat.mark, rib * 0.5);
            c = mix(c, coat.flank, smooth(-0.3, -0.9, v) * 0.6);
        }
    }
    // A fine unevenness over everything, so no face is one flat tone.
    let k = 0.9 + 0.2 * grain;
    c.map(|x| (x * k).clamp(0.0, 1.0))
}

/// The colour of an eye: one of three, so the renderer can hold a material
/// for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Iris {
    /// A hunter's amber.
    Hunter,
    /// A grazer's pale gold.
    Grazer,
    /// A blind animal's cloud.
    Clouded,
}

impl Iris {
    /// In the order of the enum: `ALL[i as usize] == i`.
    pub const ALL: [Iris; 3] = [Iris::Hunter, Iris::Grazer, Iris::Clouded];

    pub const fn colour(self) -> Rgb {
        match self {
            Iris::Hunter => [1.0, 0.56, 0.14],
            Iris::Grazer => [1.0, 0.86, 0.36],
            Iris::Clouded => [0.80, 0.83, 0.86],
        }
    }
}

/// The pupil of every sighted eye.
pub const PUPIL: Rgb = [0.05, 0.03, 0.03];

/// What a dead animal's skin is multiplied by.
pub const DEAD: Rgb = [0.30, 0.28, 0.28];

/// How a dead skin takes the light: `(roughness, reflectance)`.
pub const DEAD_SHEEN: (f32, f32) = (1.0, 0.5);

/// How a hide takes the light: `(roughness, reflectance)`.
pub const fn sheen(hide: Hide) -> (f32, f32) {
    match hide {
        Hide::Slick => (0.22, 0.5),
        Hide::Chitin => (0.34, 0.45),
        Hide::Shell => (0.5, 0.35),
        Hide::Plates => (0.66, 0.25),
        Hide::Skin => (0.78, 0.2),
        Hide::Feathers => (0.9, 0.12),
        Hide::Fur => (0.97, 0.06),
    }
}

/// What an animal's eyes look like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub iris: Iris,
    /// A clouded eye has no pupil.
    pub pupil: bool,
    /// Its radius as a share of the head's lesser half-width.
    pub size: f32,
}

/// The eyes an animal's senses give it.
pub fn eyes(g: &Genome) -> Eye {
    let iris = if g.sliders.aggression.to_f32_for_render() > 0.5 {
        Iris::Hunter
    } else {
        Iris::Grazer
    };
    match g.mind.senses.eyes {
        Eyes::None => Eye {
            iris: Iris::Clouded,
            pupil: false,
            size: 0.22,
        },
        Eyes::Poor => Eye {
            iris,
            pupil: true,
            size: 0.24,
        },
        Eyes::Sharp | Eyes::Perfect => Eye {
            iris,
            pupil: true,
            size: 0.30,
        },
    }
}

fn fract(x: f32) -> f32 {
    x - x.floor()
}

/// Smoothstep from `a` to `b` (either way round).
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Value noise, 0 to 1.
fn noise(p: [f32; 3]) -> f32 {
    let i = p.map(f32::floor);
    let f = [0, 1, 2].map(|k| {
        let f = p[k] - i[k];
        f * f * (3.0 - 2.0 * f)
    });
    let h = |x: f32, y: f32, z: f32| {
        let cell = |k: usize, d: f32, by: u64| (i[k] + d) as i32 as u32 as u64 * by;
        let n = cell(0, x, 73_856_093) ^ cell(1, y, 19_349_663) ^ cell(2, z, 83_492_791);
        ((n as u32).wrapping_mul(0x45d9_f3b5) >> 8) as f32 / (1u32 << 24) as f32
    };
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let x = |y: f32, z: f32| lerp(h(0.0, y, z), h(1.0, y, z), f[0]);
    lerp(
        lerp(x(0.0, 0.0), x(1.0, 0.0), f[1]),
        lerp(x(0.0, 1.0), x(1.0, 1.0), f[1]),
        f[2],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::breed::world::{ALL, genome_of};

    const PARTS: [Part; 12] = [
        Part::Body,
        Part::Head,
        Part::Jaw,
        Part::Tail,
        Part::Tip,
        Part::Leg,
        Part::Foot,
        Part::Wing,
        Part::Crown,
        Part::Armour,
        Part::Sac,
        Part::Lamp,
    ];

    #[test]
    fn every_kind_is_lighter_than_the_floor_and_inside_the_gamut() {
        for k in 0..ALL {
            let g = genome_of(k);
            let coat = Coat::of(g);
            assert!(
                Lch::of(coat.flank).l > FLANK_DARKEST - 0.02,
                "{k}: {coat:?}"
            );
            assert!(Lch::of(coat.belly).l > Lch::of(coat.back).l + 0.15, "{k}");
            assert!(Lch::of(coat.bone).l > Lch::of(coat.flank).l, "{k}");
            for part in PARTS {
                for i in 0..200 {
                    let t = |m: f32| fract(i as f32 * m) * 2.0 - 1.0;
                    let c = paint(
                        &coat,
                        g,
                        part,
                        Point {
                            at: [t(0.137) * 3.0, t(0.311) + 1.0, t(0.573)],
                            up: t(0.79),
                            local: [t(0.21), t(0.43), t(0.65)],
                            length: 3.0,
                            height: 2.0,
                        },
                    );
                    assert!(
                        c.iter().all(|x| (0.0..=1.0).contains(x)),
                        "{k} {part:?} {c:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_eyes_and_the_sheen_are_named_once_and_in_range() {
        for (i, iris) in Iris::ALL.into_iter().enumerate() {
            assert_eq!(iris as usize, i);
        }
        let colours = Iris::ALL.map(Iris::colour).into_iter().chain([PUPIL, DEAD]);
        assert!(colours.flatten().all(|x| (0.0..=1.0).contains(&x)));
        for hide in Hide::ALL {
            let (rough, mirror) = sheen(hide);
            assert!((0.0..=1.0).contains(&rough) && (0.0..=1.0).contains(&mirror));
        }
    }

    #[test]
    fn a_part_is_named_for_what_it_is() {
        for (name, part) in [
            ("barrel", Part::Body),
            ("tail, middle", Part::Tail),
            ("tail tip", Part::Tip),
            ("fore.l.lower", Part::Leg),
            ("hind.r.foot", Part::Foot),
            ("look.blood.throat_pouch", Part::Magic(Magic::Blood)),
        ] {
            assert_eq!(Part::of(name), part, "{name}");
        }
    }
}
