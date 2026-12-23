//! **A bred creature's skin, from its genes** (`docs/world/look15/bodies`).
//!
//! The dozen are drawn as the boxes a blow is tested against
//! (`game::wild`), and were one flat hue a kind. Here the colour of every
//! point of those boxes is worked out from what the genome says the animal
//! is and which part of it the point is on, so the shapes stay exactly what
//! is solid and the animal gets:
//!
//! - **a body colour of its own** -- moderate, from the whole wheel of animal
//!   colours, shared out over the roster so that kinds which live near each
//!   other are far apart on screen ([`coats`]);
//! - **its school's colour** ([`school`]), the one vivid thing on it: solid on
//!   its magic parts and in broad patches on the body beside them;
//! - **tone that follows the body**: a darker back, a pale belly, legs that
//!   darken to the foot, creased joints, worn knees and back;
//! - **a surface that says what it is**: blotched skin, streaked fur, plates
//!   with seams, a ringed shell, banded chitin, rows of feathers, a spotted
//!   wet hide;
//! - **its weapons in bone** -- horns, claws, blades, a club or sting, the
//!   teeth along a jaw -- which is the palest thing on it;
//! - **eyes** ([`eyes`]).
//!
//! **Colours are measured as they arrive on screen** ([`seen`]): through
//! [`crate::palette::lit`] in the Wood's daylight, and as they are in the
//! Underfall, whose dim light shows a skin at about its albedo (read off a
//! picture: `docs/world/look15/palette`). Every body stands clear of the floor
//! it lives on
//! ([`FLOOR_CLEAR`]). Colours are sRGB, each channel at or under one.

pub use crate::tint::Rgb;
use crate::tint::{self, Lch, mix};
use sim::arena::{ArenaId, Material};
use sim::breed::homes::{self, Haunt};
use sim::breed::world::{ALL, KINDS, genome_of};
use sim::breed::{Eyes, Genome, Hide, Jaw, Magic, TailTip, Tip};

/// The least Oklab distance, on screen, from a body colour to the floor the
/// kind lives on.
pub const FLOOR_CLEAR: f32 = 0.17;
/// The least from any body colour to any school's: a school's colour at that
/// strength is nowhere else on a body.
pub const SCHOOLS_CLEAR: f32 = 0.13;
/// The albedo lightness a body may have in each place (the Underfall, the
/// Wood): the cave wants it pale enough to see, and daylight washes a pale
/// albedo out to nothing.
const BODY_LIGHT: [(f32, f32); 2] = [(0.52, 0.85), (0.40, 0.72)];
/// The least from a body colour to its own school's.
pub const ACCENT_CLEAR: f32 = 0.18;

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

/// An albedo of `kind`'s skin as the place it lives in shows it. The
/// Underfall's cave is dim: a skin's lit side reads at about its own albedo
/// (measured: albedo 109 74 59 arrived as 116 81 67, where
/// [`crate::palette::lit`] says 174 136 116). The Wood is daylight.
pub fn seen(kind: usize, albedo: Rgb) -> Rgb {
    if kind < KINDS {
        albedo
    } else {
        crate::palette::lit(albedo)
    }
}

/// **A school's colour**: the one vivid thing on an animal, one a school, the
/// same on every animal that has it. Chosen for the Underfall, where all the
/// kinds with a school of fire, light or dark live. Stone's is the stones' own
/// grey (`crate::magic`), which no body comes near.
pub const fn school(m: Magic) -> Rgb {
    match m {
        // Only the shape school's parts reach the paint with no magic.
        Magic::None => [0.96, 0.34, 0.66],
        Magic::Stone => crate::magic::STONE,
        Magic::Air => [0.36, 0.98, 0.92],
        Magic::Fire => [1.0, 0.40, 0.02],
        Magic::Blood => [0.74, 0.03, 0.14],
        Magic::Shadow => [0.10, 0.22, 0.82],
        Magic::Light => [1.0, 0.84, 0.04],
        Magic::Dark => [0.72, 0.20, 0.94],
    }
}

/// The school whose colour an animal of this genome shows, if it shows one.
/// Stone wears its own material and takes no paint.
pub fn accent_of(g: &Genome) -> Option<Magic> {
    use sim::breed::School;
    [g.organ.schools.primary, g.organ.schools.accent]
        .into_iter()
        .find(|s| !matches!(s, School::None | School::Stone))
        .map(School::magic)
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

impl Coat {
    /// The coat of a body colour.
    fn dressed(hide: Hide, body: Lch) -> Coat {
        let at = |l: f32, c: f32| {
            Lch {
                l: l.clamp(0.25, 0.92),
                c,
                h: body.h,
            }
            .rgb()
        };
        let Lch { l, c, .. } = body;
        // A pale animal is marked dark, a dark one pale.
        let mark = if l >= 0.71 { l - 0.23 } else { l + 0.19 };
        Coat {
            hide,
            flank: at(l, c),
            back: at(l - 0.09, c * 1.1),
            belly: at((l + 0.13).max(0.74), c * 0.5),
            mark: at(mark, c * 0.9),
            crease: at(l - 0.27, c * 0.8),
            bone: Lch::new(0.90, 0.035, 0.23).rgb(),
        }
    }
}

/// The floor a kind lives on, **as the game shows it**. The Underfall's two
/// are read off a picture from the fighter's camera: the cave is dim, and
/// [`crate::palette::lit`] on its own would have them far too pale.
pub fn floor_of(kind: usize) -> Rgb {
    match homes::haunt_of(kind) {
        Haunt::Shallows => [0.06, 0.34, 0.42],
        Haunt::Wall | Haunt::Floor => [0.16, 0.22, 0.10],
        _ => crate::palette::lit(crate::palette::of(ArenaId::WOOD).of(Material::Grass)),
    }
}

/// How near two kinds are to each other as a player meets them: one where
/// they share a haunt, less where they only share a place, nought between
/// places (only one place's creatures are ever awake).
pub fn nearness(a: usize, b: usize) -> f32 {
    if (a < KINDS) != (b < KINDS) {
        return 0.0;
    }
    let ((ax, az), (bx, bz)) = (homes::home(a), homes::home(b));
    let apart = (((ax - bx).pow(2) + (az - bz).pow(2)) as f32).sqrt();
    if homes::haunt_of(a) == homes::haunt_of(b) {
        1.0
    } else if apart < 60.0 {
        0.85
    } else {
        0.6
    }
}

/// A colour as a red-green colour-blind eye has it (deuteranopia, Machado
/// 2009 at full strength).
pub fn red_green_blind(c: Rgb) -> Rgb {
    let l = tint::linear(c);
    let row = |r: [f32; 3]| (r[0] * l[0] + r[1] * l[1] + r[2] * l[2]).clamp(0.0, 1.0);
    tint::srgb([
        row([0.367_322, 0.860_646, -0.227_968]),
        row([0.280_085, 0.672_501, 0.047_413]),
        row([-0.011_820, 0.042_940, 0.968_881]),
    ])
}

/// Oklab distance between two colours as given.
pub fn apart(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (
        tint::to_oklab(tint::linear(a)),
        tint::to_oklab(tint::linear(b)),
    );
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt()
}

/// A body colour that may be given out, and where it lands for both eyes in
/// each place (the Underfall, the Wood).
struct Candidate {
    body: Lch,
    at: [([f32; 3], [f32; 3]); 2],
}

fn candidates() -> Vec<Candidate> {
    let lab = |c: Rgb| tint::to_oklab(tint::linear(c));
    let mut out = Vec::new();
    for l in [
        0.40, 0.44, 0.48, 0.52, 0.56, 0.60, 0.64, 0.68, 0.72, 0.76, 0.80, 0.84,
    ] {
        for c in [0.035, 0.055, 0.075, 0.11] {
            for h in 0..36 {
                let hue = h as f32 / 36.0;
                // Earth and leaf hues may run fuller than the cool ones and
                // the pinks, which are loud on an animal and a school's.
                if c > 0.08 && !(0.05..0.40).contains(&hue) {
                    continue;
                }
                let want = Lch::new(l, c, hue).rgb();
                // Stone's grey is stone's alone, and no school's is a body's.
                if Magic::ALL
                    .iter()
                    .any(|&m| apart(want, school(m)) < SCHOOLS_CLEAR)
                {
                    continue;
                }
                out.push(Candidate {
                    body: Lch::of(want),
                    at: [0, KINDS].map(|k| {
                        let c = seen(k, want);
                        (lab(c), lab(red_green_blind(c)))
                    }),
                });
            }
        }
    }
    out
}

/// The hue (turns of Oklab) a hide leans to when nothing else decides.
fn leaning(h: Hide) -> f32 {
    match h {
        Hide::Skin => 0.03,
        Hide::Fur => 0.17,
        Hide::Plates => 0.65,
        Hide::Shell => 0.30,
        Hide::Chitin => 0.92,
        Hide::Feathers => 0.78,
        Hide::Slick => 0.42,
    }
}

/// **Every kind's coat**, shared out over the roster: each kind takes the body
/// colour that is furthest from those of the kinds it lives near, for both a
/// whole and a red-green colour-blind eye, clear of its floor and of its own
/// school's colour. A function of the baked tables alone, so the same every
/// time; worked out once, where the renderer is set up.
pub fn coats() -> Vec<Coat> {
    let all = candidates();
    let near: Vec<Vec<f32>> = (0..ALL)
        .map(|a| (0..ALL).map(|b| nearness(a, b)).collect())
        .collect();
    // Which candidates each kind may wear.
    let may: Vec<Vec<usize>> = (0..ALL)
        .map(|k| {
            let floor = floor_of(k);
            let accent = accent_of(genome_of(k)).map(|m| seen(k, school(m)));
            let (lo, hi) = BODY_LIGHT[usize::from(k >= KINDS)];
            (0..all.len())
                .filter(|&i| {
                    let c = seen(k, all[i].body.rgb());
                    (lo - 0.01..hi + 0.01).contains(&all[i].body.l)
                        && apart(c, floor) >= FLOOR_CLEAR
                        && accent.is_none_or(|a| apart(c, a) >= ACCENT_CLEAR)
                })
                .collect()
        })
        .collect();
    let dist = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
    let mut worn: Vec<Option<usize>> = vec![None; ALL];
    // The kinds that share their haunt with the most choose first.
    let mut order: Vec<usize> = (0..ALL).collect();
    order.sort_by_key(|&k| std::cmp::Reverse((0..ALL).filter(|&j| near[k][j] >= 1.0).count()));
    for _ in 0..12 {
        // A pass that changes nothing would be repeated by every one after it.
        let mut changed = false;
        for &k in &order {
            let lean = leaning(genome_of(k).minors.hide);
            // Every neighbour pushes, the nearest colour far the hardest: that
            // spreads the roster where a bare max-min sticks.
            let score = |i: usize| {
                let c = &all[i];
                let mut push = 0.0f32;
                for j in 0..ALL {
                    let Some(o) = worn[j].filter(|_| j != k && near[k][j] > 0.0) else {
                        continue;
                    };
                    let o = &all[o];
                    let place = usize::from(k >= KINDS);
                    let ((lab, blind), (other, other_blind)) = (c.at[place], o.at[place]);
                    let d = dist(lab, other).min(0.02 + 1.6 * dist(blind, other_blind));
                    push += (0.05 * near[k][j] / d.max(0.004)).powi(8);
                }
                -push + 0.01 * (std::f32::consts::TAU * (c.body.h - lean)).cos()
            };
            let best = may[k]
                .iter()
                .map(|&i| (i, score(i)))
                .fold((may[k][0], f32::MIN), |a, b| if b.1 > a.1 { b } else { a });
            changed |= worn[k] != Some(best.0);
            worn[k] = Some(best.0);
        }
        if !changed {
            break;
        }
    }
    (0..ALL)
        .map(|k| {
            let body = all[worn[k].unwrap_or(0)].body;
            Coat::dressed(genome_of(k).minors.hide, body)
        })
        .collect()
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
    /// How big its own box is: along, up, across, metres.
    pub size: [f32; 3],
    /// The nearest magic part that wears a school's colour, and how near:
    /// one on it, nought at [`REACH`] of the body's length or past.
    pub beside: Option<(Magic, f32)>,
}

/// How far round a magic part its colour spreads onto the body, as a share of
/// the body's length.
pub const REACH: f32 = 0.22;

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
            c = mix(c, coat.crease, mask * 0.8);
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
                Jaw::Beak => c = mix(coat.bone, coat.crease, smooth(0.5, 1.0, u) * 0.6),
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
            // Living tissue: dark at the root, thin and pale toward the edge,
            // ribbed from the root, its margin uneven.
            c = membrane(coat.crease, coat.mark, coat.belly, coat.flank, grain, p);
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
            c = mix(coat.belly, coat.flank, 0.3);
            c = mix(c, coat.mark, smooth(0.58, 0.68, blot) * 0.6);
        }
        // Its own light: white, and no school's.
        Part::Lamp => c = [0.94, 0.97, 0.93],
        Part::Magic(m) => {
            // Solid in the school's colour, so it carries across a fight;
            // only its root is the animal's, and its ribs are its own colour
            // a shade down.
            let own = school(m);
            let shade = darker(own, 0.14);
            if fan(p.size) {
                c = membrane(shade, own, own, coat.crease, grain, p);
            } else {
                let rib = smooth(0.2, 0.06, fract((w + 1.0) * 1.5 + u * 0.5));
                c = mix(own, shade, rib * 0.7);
                c = mix(c, coat.flank, smooth(-0.75, -1.0, v) * 0.5);
            }
        }
    }
    // The school's colour spreads onto the body round its parts, in broad
    // patches with a ragged edge.
    if !matches!(part, Part::Magic(_))
        && let Some((m, near)) = p.beside
    {
        let ragged = near + (blot - 0.5) * 0.45;
        c = mix(c, school(m), smooth(0.2, 0.34, ragged));
    }
    // A fine unevenness over everything, so no face is one flat tone.
    let k = 0.9 + 0.2 * grain;
    c.map(|x| (x * k).clamp(0.0, 1.0))
}

/// Whether a box is thin enough one way to be drawn as a fan of tissue: its
/// height and width, against its thickness.
pub fn fan(size: [f32; 3]) -> bool {
    let thin = size[0].min(size[2]);
    thin < 0.5 * size[1].min(size[0].max(size[2]))
}

/// A crest or a frill: from `root` at its foot to `body` to `edge` at its
/// margin, with ribs fanning from the foot and an uneven rim of `rim`.
fn membrane(root: Rgb, body: Rgb, edge: Rgb, rim: Rgb, grain: f32, p: Point) -> Rgb {
    let [u, v, w] = p.local;
    // Across the face that shows.
    let lat = if p.size[0] < p.size[2] { w } else { u };
    let rise = (v + 1.0) * 0.5;
    let mut c = mix(root, body, smooth(0.15, 0.5, rise));
    c = mix(c, edge, smooth(0.55, 0.95, rise));
    let angle = lat.atan2(v + 1.3);
    let rib = smooth(0.16, 0.04, (fract(angle * 5.0 + 0.5) - 0.5).abs());
    c = mix(c, root, rib * (1.0 - 0.6 * rise));
    // The margin: soft and uneven, never a straight band.
    let out = lat.abs().max(v) + (grain - 0.5) * 0.3;
    mix(c, rim, smooth(0.86, 1.04, out) * 0.6)
}

fn darker(c: Rgb, by: f32) -> Rgb {
    let l = Lch::of(c);
    l.lighter(-by).rgb()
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
    fn every_colour_is_inside_the_gamut() {
        let coats = coats();
        for (k, coat) in coats.iter().enumerate() {
            let g = genome_of(k);
            assert!(Lch::of(coat.belly).l > Lch::of(coat.back).l + 0.1, "{k}");
            for part in PARTS {
                for i in 0..200 {
                    let t = |m: f32| fract(i as f32 * m) * 2.0 - 1.0;
                    let c = paint(
                        coat,
                        g,
                        part,
                        Point {
                            at: [t(0.137) * 3.0, t(0.311) + 1.0, t(0.573)],
                            up: t(0.79),
                            local: [t(0.21), t(0.43), t(0.65)],
                            length: 3.0,
                            height: 2.0,
                            size: [0.1, 1.0, 1.0],
                            beside: Some((Magic::Fire, t(0.9).abs())),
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

    /// The least distance, on screen, between two bodies of one haunt, and
    /// between any two of one place; to a whole eye.
    const HAUNT_APART: f32 = 0.045;
    const PLACE_APART: f32 = 0.028;

    #[test]
    fn neighbours_are_far_apart_and_every_body_stands_clear() {
        let coats = coats();
        let body = |k: usize| seen(k, coats[k].flank);
        for (a, coat) in coats.iter().enumerate() {
            for m in Magic::ALL {
                let d = apart(coat.flank, school(m));
                assert!(d >= SCHOOLS_CLEAR - 0.01, "{a} {m:?} {d}");
            }
            assert!(apart(body(a), floor_of(a)) >= FLOOR_CLEAR - 0.01, "{a}");
            if let Some(m) = accent_of(genome_of(a)) {
                assert!(
                    apart(body(a), seen(a, school(m))) >= ACCENT_CLEAR - 0.01,
                    "{a}"
                );
            }
            for b in 0..a {
                let near = nearness(a, b);
                if near > 0.0 {
                    let need = if near >= 1.0 {
                        HAUNT_APART
                    } else {
                        PLACE_APART
                    };
                    let d = apart(body(a), body(b));
                    assert!(d >= need, "{a} {b}: {d}");
                }
            }
        }
    }

    #[test]
    fn every_two_schools_differ() {
        for (i, a) in Magic::ALL.into_iter().enumerate() {
            for b in Magic::ALL.into_iter().take(i) {
                let d = apart(school(a), school(b));
                assert!(d > 0.12, "{a:?} {b:?} {d}");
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
