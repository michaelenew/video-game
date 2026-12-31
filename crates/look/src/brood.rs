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
//!   its magic parts, and worn beside them as a saddle, a mask or stockings
//!   with a clean margin ([`marks`]), until it is [`SHARE`] of the side view;
//! - **tone that follows the body**: a darker back, a pale belly, legs that
//!   darken to the foot, creased joints, worn knees and back;
//! - **a surface that says what it is**: blotched skin, streaked fur, plates
//!   with seams, a ringed shell, banded chitin, rows of feathers, a spotted
//!   wet hide;
//! - **its weapons in bone** -- horns, claws, blades, a club or sting, the
//!   teeth along a jaw -- which is the palest thing on it;
//! - **eyes** ([`eyes`]).
//!
//! **Colours are measured as they arrive on screen** ([`seen`]): a skin reads
//! at about its albedo in both places (read off pictures:
//! `docs/world/look16/colours`). Every body stands clear of the floor
//! it lives on
//! ([`FLOOR_CLEAR`]), and the Underfall's bodies clear of the lake's hue
//! ([`LAKE_HUE`]). **A body is quiet**: its chroma is under [`BODY_CHROMA`]
//! and its markings within [`MARK_CONTRAST`] of it, both well under a
//! school's. Colours are sRGB, each channel at or under one.

pub mod collar;

pub use crate::tint::Rgb;
use crate::tint::{self, Lch, mix};
use sim::beast::MAX_PARTS;
use sim::breed::homes::{self, Haunt};
use sim::breed::world::{self, ALL, KINDS, PartBox, genome_of};
use sim::breed::{Eyes, Genome, Hide, Jaw, Magic, Menace, TailTip, Tip};

/// The least Oklab distance, on screen, from a body colour to the floor the
/// kind lives on.
pub const FLOOR_CLEAR: f32 = 0.17;
/// The least from any body colour to any school's: a school's colour at that
/// strength is nowhere else on a body.
pub const SCHOOLS_CLEAR: f32 = 0.13;
/// The most Oklab chroma a body's colour has. Every school has well over it.
pub const BODY_CHROMA: f32 = 0.09;
/// The most a body's markings and seams differ from its flank, Oklab.
pub const MARK_CONTRAST: f32 = 0.11;
/// The lake as the game shows it (`floor_of` a shallows kind).
pub const LAKE: Rgb = [0.06, 0.34, 0.42];
/// The least an Underfall body's hue and chroma (Oklab `a`, `b`) stand from
/// the lake's: a paler blue is far from it in lightness and still lost on it.
pub const LAKE_HUE: f32 = 0.08;
/// The least from a body colour to fire's and light's, on screen: an
/// orange-brown or an ochre is the nearest thing a body has to them.
pub const WARM_CLEAR: f32 = 0.19;
/// The albedo lightness a body may have in each place (the Underfall, the
/// Wood): the cave wants it pale enough to see, and daylight washes a pale
/// albedo out to nothing.
const BODY_LIGHT: [(f32, f32); 2] = [(0.40, 0.90), (0.52, 0.90)];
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
    /// A horn or a tusk: pale bone, to a point.
    Bone,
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
            "horn" | "tusk" | "spine" | "beak" | "claw" => Part::Bone,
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

/// An albedo of `kind`'s skin as the place it lives in shows it: **about
/// itself, in both places**. Measured off pictures from the fighter's camera:
/// in the Underfall albedo 109 74 59 arrived as 116 81 67, and in the Wood's
/// daylight 0 57 71 arrived as 19 52 57. [`crate::palette::lit`], which is
/// right for a floor under the key light, says far paler, and bodies chosen
/// by it came out nearly black in the Wood.
pub fn seen(_kind: usize, albedo: Rgb) -> Rgb {
    albedo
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
    /// Joints and the inside of a mouth.
    pub crease: Rgb,
    /// The dark and the pale of the hide's own surface (seams, plate edges),
    /// held within [`MARK_CONTRAST`] of the flank.
    pub seam: Rgb,
    pub pale: Rgb,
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
        let mark = if l >= 0.66 { l - 0.10 } else { l + 0.10 };
        let flank = at(l, c);
        let bone = Lch::new(0.90, 0.035, 0.23).rgb();
        let held = |other: Rgb| {
            let mut c = other;
            while apart(flank, c) > MARK_CONTRAST {
                c = mix(flank, c, 0.85);
            }
            c
        };
        Coat {
            hide,
            flank,
            back: at(l - 0.09, c),
            belly: at((l + 0.13).max(0.74), c * 0.5),
            mark: held(at(mark, c * 0.9)),
            crease: at(l - 0.27, c * 0.8),
            seam: held(at(l - 0.14, c * 0.8)),
            pale: held(bone),
            bone,
        }
    }
}

/// The floor a kind lives on, **as the game shows it**, read off pictures
/// from the fighter's camera.
pub fn floor_of(kind: usize) -> Rgb {
    match homes::haunt_of(kind) {
        Haunt::Shallows => [0.06, 0.34, 0.42],
        Haunt::Wall | Haunt::Floor => [0.16, 0.22, 0.10],
        // The Wood's grass.
        _ => [0.46, 0.73, 0.34],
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

/// The distance between two colours' hue and chroma alone (Oklab `a`, `b`).
pub fn hue_apart(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (
        tint::to_oklab(tint::linear(a)),
        tint::to_oklab(tint::linear(b)),
    );
    (a[1] - b[1]).hypot(a[2] - b[2])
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
        0.32, 0.36, 0.40, 0.44, 0.48, 0.52, 0.56, 0.60, 0.64, 0.68, 0.72, 0.76, 0.80, 0.84, 0.88,
    ] {
        for c in [0.02, 0.035, 0.05, 0.065, 0.078, 0.088] {
            for h in 0..36 {
                let hue = h as f32 / 36.0;
                let want = Lch::new(l, c, hue).rgb();
                // Stone's grey is stone's alone, and no school's is a body's.
                if Magic::ALL
                    .iter()
                    .any(|&m| apart(want, school(m)) < SCHOOLS_CLEAR)
                    || Lch::of(want).c > BODY_CHROMA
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

/// How far apart two bodies are to be on screen, `(whole eye, red-green
/// colour-blind)`: two that share a haunt, and any two of one place.
const HAUNT_WANT: (f32, f32) = (0.048, 0.016);
const PLACE_WANT: (f32, f32) = (0.038, 0.012);

/// **Every kind's coat**, a kind's row at its number: what [`work_out_coats`]
/// gives, read off the committed table (`brood_coats.rs`), because working it
/// out takes seconds in a browser and a coat is asked for in play.
pub fn coats() -> &'static [Coat] {
    crate::brood_coats::COATS
}

/// **A coat for a body that is no row of the table** (the dev picks of
/// `breed::stand`): a body colour from the genome's own fingerprint,
/// mid-light and well coloured, dressed in its hide as the rows' are. The rows'
/// coats are shared out over the roster (`work_out_coats`); a lone body has no
/// neighbours to be told apart from, so its colour is simply its own.
pub fn coat_of_genome(g: &Genome) -> Coat {
    // The fingerprint's bits spread (a multiply and the high end), so near genomes differ.
    // Only what the body is, not how it is dressed: the menace and flesh genes
    // are looks, and a body that gets one keeps its colour.
    let mut key = *g;
    key.menace = sim::breed::Menace::NONE;
    let f = key.fingerprint().wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 24;
    let hue = (f % 36) as f32 / 36.0;
    let light = 0.42 + ((f >> 8) % 5) as f32 * 0.06;
    let chroma = 0.06 + ((f >> 16) % 4) as f32 * 0.01;
    Coat::dressed(g.minors.hide, Lch::new(light, chroma, hue))
}

/// **The coats worked out**, shared out over the roster: each kind takes the body
/// colour that is furthest from those of the kinds it lives near, for both a
/// whole and a red-green colour-blind eye, clear of its floor and of its own
/// school's colour. A function of the baked tables alone, so the same every
/// time; [`coats`] is its result, committed.
pub fn work_out_coats() -> Vec<Coat> {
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
                        && (k >= KINDS || hue_apart(c, LAKE) >= LAKE_HUE)
                        && [Magic::Fire, Magic::Light]
                            .iter()
                            .all(|&m| apart(c, seen(k, school(m))) >= WARM_CLEAR)
                        && accent.is_none_or(|a| apart(c, a) >= ACCENT_CLEAR)
                })
                .collect()
        })
        .collect();
    let dist = |a: [f32; 3], b: [f32; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f32>().sqrt();
    // How far apart two kinds would be in two colours, in what is wanted of
    // them: one is just far enough.
    let apartness = |k: usize, j: usize, i: usize, o: usize| {
        let place = usize::from(k >= KINDS);
        let ((lab, blind), (other, other_blind)) = (all[i].at[place], all[o].at[place]);
        let (whole, rg) = if near[k][j] >= 1.0 {
            HAUNT_WANT
        } else {
            PLACE_WANT
        };
        (dist(lab, other) / whole).min(dist(blind, other_blind) / rg)
    };
    let mut worn: Vec<Option<usize>> = vec![None; ALL];
    // The kinds that share their haunt with the most choose first.
    let mut order: Vec<usize> = (0..ALL).collect();
    order.sort_by_key(|&k| std::cmp::Reverse((0..ALL).filter(|&j| near[k][j] >= 1.0).count()));
    for _ in 0..3 {
        // A pass that changes nothing would be repeated by every one after it.
        let mut changed = false;
        for &k in &order {
            let lean = leaning(genome_of(k).minors.hide);
            // Every neighbour pushes, the nearest colour far the hardest: that
            // spreads the roster where a bare max-min sticks.
            let score = |i: usize| {
                let mut push = 0.0f32;
                for j in (0..ALL).filter(|&j| j != k && near[k][j] > 0.0) {
                    if let Some(o) = worn[j] {
                        push += apartness(k, j, i, o).max(0.08).powi(-8);
                    }
                }
                // The hide's own leaning only breaks ties.
                let hue = std::f32::consts::TAU * (all[i].body.h - lean);
                -push + 0.3 * hue.cos()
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
    // Then the closest pairs, one kind at a time: the worst-placed kind
    // that has a better colour takes it, until none has.
    // The least a kind is apart from its neighbours in a colour, given up on
    // as soon as it is no more than `beat`.
    let worst = |worn: &[Option<usize>], k: usize, i: usize, beat: f32| {
        let mut least = f32::MAX;
        for j in (0..ALL).filter(|&j| j != k && near[k][j] > 0.0) {
            least = least.min(apartness(k, j, i, worn[j].unwrap_or(0)));
            if least <= beat {
                break;
            }
        }
        least
    };
    for _ in 0..200 {
        let mut order: [(f32, usize); ALL] =
            std::array::from_fn(|k| (worst(&worn, k, worn[k].unwrap_or(0), 0.0), k));
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        let moved = order.iter().any(|&(now, k)| {
            let mut best = (None, now + 0.001);
            for &i in &may[k] {
                let w = worst(&worn, k, i, best.1);
                if w > best.1 {
                    best = (Some(i), w);
                }
            }
            worn[k] = best.0.or(worn[k]);
            best.0.is_some()
        });
        if !moved {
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

/// `crates/look/src/brood_coats.rs` as it should be: [`work_out_coats`]
/// written out, each number in the fewest digits that read back to its bits.
pub fn baked_coats() -> String {
    let mut out = String::from(
        "//! Every bred kind's coat. GENERATED -- do not edit by hand.\n\
         //!\n\
         //! `look::brood::work_out_coats`, written by\n\
         //! `cargo run -p look --example bake_coats`.\n\
         \n\
         use crate::brood::Coat;\n\
         use sim::breed::Hide;\n\
         \n\
         #[rustfmt::skip]\n\
         pub(crate) const COATS: &[Coat] = &[\n",
    );
    for c in work_out_coats() {
        out += &format!(
            "    Coat {{ hide: Hide::{:?}, flank: {:?}, back: {:?}, belly: {:?}, mark: {:?}, \
             crease: {:?}, seam: {:?}, pale: {:?}, bone: {:?} }},\n",
            c.hide, c.flank, c.back, c.belly, c.mark, c.crease, c.seam, c.pale, c.bone
        );
    }
    out += "];\n";
    out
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
    /// The school's colour worn here, if a marking covers this point, and
    /// whether this is the dark rim along its margin instead.
    pub worn: Option<(Magic, Worn)>,
}

/// One box of a body at rest.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub centre: [f32; 3],
    /// Unit axes: along, up, across. All nought for a box with none.
    pub axes: [[f32; 3]; 3],
    /// How long, high and wide, metres.
    pub size: [f32; 3],
    pub name: &'static str,
}

impl Shape {
    pub const NONE: Shape = Shape {
        centre: [0.0; 3],
        axes: [[0.0; 3]; 3],
        size: [0.0; 3],
        name: "",
    };

    /// A part's box as it is drawn: its unit box's `x` along its axis, `y`
    /// up and `z` across.
    pub fn of(b: &PartBox) -> Shape {
        let v = |p: sim::V3| [p.x, p.y, p.z].map(|x| x.to_f32_for_render());
        let unit = |a: [f32; 3]| {
            let n = dot(a, a).sqrt();
            if n > 1e-6 { a.map(|x| x / n) } else { [0.0; 3] }
        };
        let along = unit(v(b.axes[0]));
        let up = v(b.axes[2]);
        let lean = dot(up, along);
        let up = unit([0, 1, 2].map(|k| up[k] - along[k] * lean));
        if dot(along, along) == 0.0 || dot(up, up) == 0.0 {
            return Shape::NONE;
        }
        let across = [
            along[1] * up[2] - along[2] * up[1],
            along[2] * up[0] - along[0] * up[2],
            along[0] * up[1] - along[1] * up[0],
        ];
        let half = v(b.half);
        Shape {
            centre: v(b.centre),
            axes: [along, up, across],
            size: [half[0] * 2.0, half[2] * 2.0, half[1] * 2.0],
            name: b.name,
        }
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// **A kind's body at rest**, facing `+x`: its boxes and how many.
pub fn rest_of(kind: usize) -> ([Shape; MAX_PARTS], usize) {
    let live = world::Live {
        kind: kind as u8,
        health: 1,
        ..world::Live::EMPTY
    };
    let mut boxes = [PartBox {
        centre: sim::V3::ZERO,
        axes: [sim::V3::ZERO; 3],
        half: sim::V3::ZERO,
        name: "",
    }; MAX_PARTS];
    let n = world::boxes(&live, 0, sim::V3::ZERO, &mut boxes);
    (
        std::array::from_fn(|i| {
            if i < n {
                Shape::of(&boxes[i])
            } else {
                Shape::NONE
            }
        }),
        n,
    )
}

/// The school's share of an animal's side view that markings bring it to,
/// its magic parts included, and the most it may be.
pub const SHARE: f32 = 0.30;
pub const SHARE_MOST: f32 = 0.34;
/// How wide the dark rim along a marking's margin is, in the box's own units
/// (its half-size is one).
pub const RIM: f32 = 0.13;

/// **A marking on one box**: the school's colour wherever `sign` times the
/// box coordinate on `axis` (-1 to 1) is over `from`. Its margin is that
/// plane, so it is as straight as the body's own segment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub axis: usize,
    pub sign: f32,
    pub from: f32,
}

/// What a marking puts at a point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worn {
    Colour,
    Rim,
}

impl Mark {
    pub fn at(&self, d: [f32; 3]) -> Option<Worn> {
        let x = self.sign * d[self.axis];
        if x > self.from {
            Some(Worn::Colour)
        } else if x > self.from - RIM {
            Some(Worn::Rim)
        } else {
            None
        }
    }
}

/// What of a side view a box's point is: the school's colour on a magic part
/// or not. Stone's parts are stone's grey, and no school's colour.
fn school_part(name: &str) -> bool {
    matches!(Part::of(name), Part::Magic(m) if m != Magic::Stone)
}

/// **The side view of a body**, an orthographic picture from `+z` with `n`
/// pixels on its longer side: `each` is called with the box seen at each
/// covered pixel and where on the box, each coordinate -1 to 1.
fn side_view(boxes: &[Shape], n: usize, mut each: impl FnMut(usize, [f32; 3])) {
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for b in boxes.iter().filter(|b| b.size[0] > 0.0) {
        for k in 0..3 {
            let r: f32 = (0..3).map(|i| b.axes[i][k].abs() * b.size[i] * 0.5).sum();
            lo[k] = lo[k].min(b.centre[k] - r);
            hi[k] = hi[k].max(b.centre[k] + r);
        }
    }
    let cell = (hi[0] - lo[0]).max(hi[1] - lo[1]) / n as f32;
    if cell <= 0.0 {
        return;
    }
    let (wide, high) = (
        ((hi[0] - lo[0]) / cell).ceil() as usize,
        ((hi[1] - lo[1]) / cell).ceil() as usize,
    );
    // Where each box can be seen at all: its extent across and up.
    let extent: [[f32; 4]; MAX_PARTS] = std::array::from_fn(|i| {
        boxes.get(i).map_or([0.0; 4], |b| {
            let r = [0, 1].map(|k| {
                (0..3)
                    .map(|a| b.axes[a][k].abs() * b.size[a] * 0.5)
                    .sum::<f32>()
            });
            [
                b.centre[0] - r[0],
                b.centre[0] + r[0],
                b.centre[1] - r[1],
                b.centre[1] + r[1],
            ]
        })
    });
    for i in 0..wide {
        for j in 0..high {
            let eye = [
                lo[0] + (i as f32 + 0.5) * cell,
                lo[1] + (j as f32 + 0.5) * cell,
                hi[2] + 1.0,
            ];
            // The nearest box along `-z`, by slabs in its own frame.
            let mut seen: Option<(f32, usize, [f32; 3])> = None;
            for (at, b) in boxes.iter().enumerate() {
                let [left, right, low, top] = extent[at];
                if b.size[0] <= 0.0
                    || eye[0] < left
                    || eye[0] > right
                    || eye[1] < low
                    || eye[1] > top
                {
                    continue;
                }
                let from = [0, 1, 2].map(|k| eye[k] - b.centre[k]);
                let (mut t0, mut t1) = (0.0f32, f32::MAX);
                let mut o = [0.0; 3];
                let mut d = [0.0; 3];
                for a in 0..3 {
                    o[a] = dot(from, b.axes[a]);
                    d[a] = -b.axes[a][2];
                    let half = b.size[a] * 0.5;
                    if d[a].abs() < 1e-6 {
                        if o[a].abs() > half {
                            t1 = -1.0;
                        }
                        continue;
                    }
                    let (x, y) = ((-half - o[a]) / d[a], (half - o[a]) / d[a]);
                    t0 = t0.max(x.min(y));
                    t1 = t1.min(x.max(y));
                }
                if t0 <= t1 && seen.is_none_or(|(t, _, _)| t0 < t) {
                    let local = [0, 1, 2].map(|a| (o[a] + d[a] * t0) / (b.size[a] * 0.5));
                    seen = Some((t0, at, local));
                }
            }
            if let Some((_, at, local)) = seen {
                each(at, local);
            }
        }
    }
}

/// The share of a body's side view that shows a school's colour, with these
/// markings.
pub fn school_share(boxes: &[Shape], marks: &[Option<Mark>], n: usize) -> f32 {
    let (mut all, mut school) = (0u32, 0u32);
    side_view(boxes, n, |at, d| {
        all += 1;
        let worn = marks.get(at).copied().flatten().and_then(|m| m.at(d));
        school += u32::from(school_part(boxes[at].name) || worn == Some(Worn::Colour));
    });
    school as f32 / all.max(1) as f32
}

/// The bins a box's coordinate is counted in while a margin is placed.
const BINS: usize = 40;
/// The side view's pixels on its longer side while markings are placed.
const VIEW: usize = 56;

/// A run of boxes marked as one: which world direction its colour is worn
/// from, and how far into the box it may reach.
#[derive(Clone, Copy)]
struct Band {
    boxes: u64,
    toward: [f32; 3],
    deepest: f32,
}

/// The box's own axis, and which way along it, nearest a world direction.
fn facing(b: &Shape, toward: [f32; 3]) -> (usize, f32) {
    let mut best = (1, 1.0, 0.0);
    for (a, axis) in b.axes.iter().enumerate() {
        let d = dot(*axis, toward);
        if d.abs() > best.2 {
            best = (a, d.signum(), d.abs());
        }
    }
    (best.0, best.1)
}

/// **The markings an animal wears its school in**, a box of the body at rest
/// each: a saddle over the back nearest its magic parts, a mask over the head,
/// or stockings up from the feet -- the one nearest where its parts are first
/// -- each grown until the school's colour, parts included, is [`SHARE`] of
/// the side view. An animal whose parts are that much alone wears none.
pub fn marks(boxes: &[Shape]) -> [Option<Mark>; MAX_PARTS] {
    let mut out = [None; MAX_PARTS];
    let boxes = &boxes[..boxes.len().min(MAX_PARTS)];
    // Each box's visible pixels, binned along the direction each band reads.
    let kinds: [([f32; 3], f32); 3] = [
        ([0.0, 1.0, 0.0], -0.35),
        // A head's: its crown only, so that the face stays the animal's and
        // the head is not one ball of the school's colour.
        ([0.0, 1.0, 0.0], 0.35),
        ([0.0, -1.0, 0.0], -1.2),
    ];
    let way: [[(usize, f32); 2]; MAX_PARTS] = std::array::from_fn(|i| {
        boxes.get(i).map_or([(1, 1.0); 2], |b| {
            [facing(b, kinds[0].0), facing(b, kinds[2].0)]
        })
    });
    let mut bins = [[[0u32; BINS]; 2]; MAX_PARTS];
    let (mut all, mut parts) = (0u32, 0u32);
    side_view(boxes, VIEW, |at, d| {
        all += 1;
        parts += u32::from(school_part(boxes[at].name));
        for (dir, &(axis, sign)) in way[at].iter().enumerate() {
            let x = ((sign * d[axis] + 1.0) * 0.5 * BINS as f32) as usize;
            bins[at][dir][x.min(BINS - 1)] += 1;
        }
    });
    let mut left = (SHARE * all as f32) as i64 - i64::from(parts);
    // Where its magic is, the parts weighed by size.
    let (mut at, mut weight) = ([0.0f32; 3], 0.0);
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for b in boxes.iter().filter(|b| b.size[0] > 0.0) {
        for k in 0..2 {
            lo[k] = lo[k].min(b.centre[k]);
            hi[k] = hi[k].max(b.centre[k]);
        }
        if school_part(b.name) {
            let w = b.size[0] * b.size[1];
            at = [0, 1, 2].map(|k| at[k] + b.centre[k] * w);
            weight += w;
        }
    }
    let at = at.map(|x| x / f32::max(weight, 1e-6));
    let share = |k: usize| (at[k] - lo[k]) / (hi[k] - lo[k]).max(1e-3);

    let pick = |of: &dyn Fn(&str) -> bool| {
        boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.size[0] > 0.0 && of(b.name))
            .fold(0u64, |m, (i, _)| m | 1 << i)
    };
    let mut bands = [Band {
        boxes: 0,
        toward: [0.0; 3],
        deepest: 0.0,
    }; MAX_PARTS + 4];
    let mut n = 0;
    let mut push = |boxes: u64, kind: usize| {
        if boxes != 0 && n < bands.len() {
            bands[n] = Band {
                boxes,
                toward: kinds[kind].0,
                deepest: kinds[kind].1,
            };
            n += 1;
        }
    };
    let head = pick(&|s| Part::of(s) == Part::Head);
    let saddle = |push: &mut dyn FnMut(u64, usize)| {
        // The back's segments, the nearest to the magic first.
        let mut back = pick(&|s| matches!(Part::of(s), Part::Body | Part::Armour));
        while back != 0 {
            let near = (0..boxes.len())
                .filter(|&i| back >> i & 1 != 0)
                .min_by(|&a, &b| {
                    (boxes[a].centre[0] - at[0])
                        .abs()
                        .total_cmp(&(boxes[b].centre[0] - at[0]).abs())
                })
                .unwrap_or(0);
            push(1 << near, 0);
            back &= !(1 << near);
        }
        push(pick(&|s| Part::of(s) == Part::Tail), 0);
    };
    let stockings = |push: &mut dyn FnMut(u64, usize)| {
        push(pick(&|s| Part::of(s) == Part::Foot), 2);
        push(
            pick(&|s| Part::of(s) == Part::Leg && s.ends_with(".lower")),
            2,
        );
        push(
            pick(&|s| Part::of(s) == Part::Leg && !s.ends_with(".lower")),
            2,
        );
    };
    if share(1) < 0.4 {
        stockings(&mut push);
        saddle(&mut push);
        push(head, 1);
    } else if share(0) > 0.75 {
        push(head, 1);
        saddle(&mut push);
        stockings(&mut push);
    } else {
        saddle(&mut push);
        push(head, 1);
        stockings(&mut push);
    }

    for band in &bands[..n] {
        if left <= (all / 100) as i64 {
            break;
        }
        let dir = usize::from(band.toward[1] < 0.0);
        let mut row = [0u32; BINS];
        for i in (0..boxes.len()).filter(|&i| band.boxes >> i & 1 != 0) {
            for (sum, b) in row.iter_mut().zip(bins[i][dir]) {
                *sum += b;
            }
        }
        // From the far side of the box inward, until the share is made up or
        // the band is as deep as it goes.
        let mut from = 1.0f32;
        for x in (0..BINS).rev() {
            let edge = x as f32 / BINS as f32 * 2.0 - 1.0;
            if edge < band.deepest || left <= 0 {
                break;
            }
            left -= i64::from(row[x]);
            from = edge;
        }
        // All of a box is coloured, not all but its very edge.
        if from <= -0.999 {
            from = -1.2;
        }
        if from >= 1.0 {
            continue;
        }
        for i in (0..boxes.len()).filter(|&i| band.boxes >> i & 1 != 0) {
            let (axis, sign) = way[i][dir];
            out[i] = Some(Mark { axis, sign, from });
        }
    }
    out
}

/// How a head is marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Mask,
    Brow,
    Muzzle,
    Blaze,
}

impl Face {
    /// By the animal's genes, so that neighbours do not all wear one face.
    pub fn of(g: &Genome) -> Face {
        let s = &g.sliders;
        let mixed = (s.size.raw() as u32)
            .wrapping_mul(0x9e37_79b1)
            .wrapping_add((s.mass.raw() as u32).wrapping_mul(0x85eb_ca6b))
            .wrapping_add(s.speed.raw() as u32);
        [Face::Mask, Face::Brow, Face::Muzzle, Face::Blaze][(mixed >> 7) as usize % 4]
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
            c = mix(c, coat.seam, back * smooth(0.35, 0.0, w.abs()) * 0.6);
        }
        Hide::Plates => {
            // Plates across the body, each worn pale at its front edge and
            // dark in the seam behind it.
            let f = fract(q[0] * 6.0 + noise([q[1] * 9.0, q[2] * 9.0, 0.0]) * 0.35);
            c = mix(c, coat.seam, smooth(0.34, 0.16, f) * over);
            c = mix(c, coat.pale, smooth(0.6, 0.95, f) * over * 0.55);
        }
        Hide::Shell => {
            c = mix(c, coat.mark, smooth(0.52, 0.64, blot) * over * 0.75);
        }
        Hide::Chitin => {
            let f = fract(q[0] * 5.5);
            c = mix(c, coat.seam, smooth(0.38, 0.2, f) * over * 0.9);
            c = mix(c, coat.pale, smooth(0.5, 0.72, f) * back * 0.55);
        }
        Hide::Feathers => {
            // Rows of rounded tips, each row set half a feather along.
            let row = (q[1] + q[2].abs()) * 9.0;
            let f = fract(q[0] * 9.0 + (row.floor() * 0.5) + (fract(row) - 0.5).abs());
            c = mix(c, coat.mark, smooth(0.35, 0.1, f) * over * 0.7);
            c = mix(c, coat.pale, smooth(0.7, 0.95, f) * over * 0.5);
        }
        Hide::Slick => {
            let spot = noise([q[0] * 9.0, q[1] * 9.0 + 7.0, q[2] * 9.0]);
            c = mix(c, coat.mark, smooth(0.58, 0.66, spot) * over);
        }
    }

    match part {
        Part::Body | Part::Tail => {
            // The back worn pale along the spine.
            c = mix(c, coat.pale, back * smooth(0.6, 0.75, grain) * 0.3);
        }
        Part::Head => match Face::of(g) {
            // A dark mask along the side of the face, where the eyes are.
            Face::Mask => {
                let mask = smooth(0.55, 0.85, w.abs()) * smooth(0.45, 0.1, (v - 0.3).abs());
                c = mix(c, coat.crease, mask * 0.8);
                c = mix(c, coat.crease, smooth(0.72, 0.95, u) * 0.6);
            }
            // A dark brow over the crown, and a dark nose.
            Face::Brow => {
                c = mix(c, coat.crease, smooth(0.35, 0.8, v) * 0.7);
                c = mix(c, coat.crease, smooth(0.82, 0.98, u) * 0.7);
            }
            // A pale muzzle.
            Face::Muzzle => {
                c = mix(c, coat.pale, smooth(0.35, 0.8, u) * 0.85);
                c = mix(c, coat.crease, smooth(0.9, 1.0, u) * 0.6);
            }
            // A pale blaze down the middle of the face, dark beside it.
            Face::Blaze => {
                let blaze = smooth(0.42, 0.14, w.abs()) * smooth(-0.3, 0.3, v);
                let beside = smooth(0.42, 0.7, w.abs()) * smooth(-0.4, 0.2, v);
                c = mix(c, coat.crease, beside * 0.45);
                c = mix(c, coat.pale, blaze * 0.85);
            }
        },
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
            c = mix(coat.back, coat.seam, smooth(0.3, 0.08, ring) * 0.8);
            c = mix(
                c,
                coat.pale,
                smooth(0.55, 0.95, ring) * 0.45 * back.max(0.3),
            );
        }
        Part::Sac => {
            c = mix(coat.belly, coat.flank, 0.3);
            c = mix(c, coat.mark, smooth(0.58, 0.68, blot) * 0.6);
        }
        // Its own light: white, and no school's.
        Part::Lamp => c = [0.94, 0.97, 0.93],
        // Bone, pale and a little warm, darker at the root: the brightest
        // thing on the animal.
        Part::Bone => {
            let tip = smooth(-0.6, 0.8, u);
            c = mix([0.50, 0.44, 0.34], [0.93, 0.89, 0.76], tip);
        }
        Part::Magic(m) => {
            // Solid in the school's colour, so it carries across a fight;
            // only its root is the animal's, and its ribs are its own colour
            // a shade down.
            let own = school(m);
            // The first hunt's quarry (the shield) wears its light panel dark
            // at rest, so its horns and tusks are the brightest things on it:
            // the gland's warning glow is drawn by the game, not painted.
            let own = if g.menace != Menace::NONE {
                mix(coat.crease, own, 0.1)
            } else {
                own
            };
            let shade = darker(own, 0.14);
            if fan(p.size) {
                c = membrane(shade, own, own, coat.crease, grain, p);
            } else {
                let rib = smooth(0.2, 0.06, fract((w + 1.0) * 1.5 + u * 0.5));
                c = mix(own, shade, rib * 0.7);
                // Its lower half darkening into the animal: a solid ball of
                // one colour was louder than the face under it.
                c = mix(c, coat.crease, smooth(0.35, -0.8, v) * 0.75);
            }
        }
    }
    // The school's colour, worn beside its parts (`marks`).
    match p.worn {
        Some((m, Worn::Colour)) => {
            c = school(m);
            // The first hunt's quarry wears it dark at rest, as its light panel.
            if g.menace != Menace::NONE {
                c = mix(coat.crease, c, 0.1);
            }
        }
        Some((_, Worn::Rim)) => c = coat.crease,
        None => {}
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

/// **A horn, a tusk or a spine drawn to a point**: a point of the unit box
/// (its `x` along the part's axis, root at `-0.5`, tip at `0.5`) with its
/// cross-section shrunk toward the tip until it is nearly nothing. Never outside
/// the box, and the tip on the axis.
pub fn taper(p: [f32; 3]) -> [f32; 3] {
    let along = (p[0] + 0.5).clamp(0.0, 1.0);
    let s = (1.0 - along).max(0.02);
    [p[0], p[1] * s, p[2] * s]
}

/// Whether a part is drawn to a point (by its name).
pub fn pointed(name: &str) -> bool {
    matches!(name, "horn" | "tusk" | "spine" | "beak" | "claw")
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
    /// **A pointed part stays inside its box and comes to a point on its axis.**
    #[test]
    fn a_tapered_part_stays_in_its_box_and_ends_on_its_axis() {
        let mut tip_widest: f32 = 0.0;
        for i in 0..=20 {
            for j in 0..=20 {
                for k in 0..=20 {
                    let p = [i, j, k].map(|n| n as f32 / 20.0 - 0.5);
                    let q = taper(p);
                    assert_eq!(q[0], p[0]);
                    assert!(q[1].abs() <= p[1].abs() + 1e-6 && q[2].abs() <= p[2].abs() + 1e-6);
                    assert!(q.iter().all(|c| c.abs() <= 0.5 + 1e-6));
                    if p[0] > 0.49 {
                        tip_widest = tip_widest.max(q[1].abs()).max(q[2].abs());
                    }
                }
            }
        }
        assert!(tip_widest < 0.015, "the tip is {tip_widest} wide");
        assert!(pointed("horn") && pointed("tusk") && pointed("spine") && !pointed("horns"));
    }

    const PARTS: [Part; 13] = [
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
        Part::Bone,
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
                            worn: (t(0.9) > 0.0).then_some((Magic::Fire, Worn::Colour)),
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
    const PLACE_APART: f32 = 0.036;
    /// And to a red-green colour-blind eye.
    const BLIND_APART: (f32, f32) = (0.015, 0.011);

    #[test]
    fn the_committed_coats_are_what_would_be_worked_out() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/brood_coats.rs");
        let on_disk = std::fs::read_to_string(path).expect("brood_coats.rs is readable");
        assert!(
            on_disk == baked_coats(),
            "crates/look/src/brood_coats.rs is out of step -- run \
             `cargo run -p look --example bake_coats`"
        );
        // The file's digits read back as the very numbers: bit for bit.
        let bits = |c: &Coat| {
            [
                c.flank, c.back, c.belly, c.mark, c.crease, c.seam, c.pale, c.bone,
            ]
            .map(|c| c.map(f32::to_bits))
        };
        let worked = work_out_coats();
        assert_eq!(coats().len(), worked.len());
        for (k, (a, b)) in coats().iter().zip(&worked).enumerate() {
            assert_eq!((a.hide, bits(a)), (b.hide, bits(b)), "{k}");
        }
    }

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
                    let blind = apart(red_green_blind(body(a)), red_green_blind(body(b)));
                    let need = if near >= 1.0 {
                        BLIND_APART.0
                    } else {
                        BLIND_APART.1
                    };
                    assert!(blind >= need, "{a} {b} blind: {blind}");
                }
            }
        }
    }

    #[test]
    fn a_body_is_quiet_and_a_school_is_not() {
        let quiet = |c: Rgb| Lch::of(c).c;
        for (k, coat) in coats().iter().enumerate() {
            for c in [coat.flank, coat.back, coat.belly, coat.mark, coat.seam] {
                assert!(quiet(c) <= BODY_CHROMA + 0.008, "{k} {}", quiet(c));
            }
            for c in [coat.mark, coat.seam, coat.pale] {
                let d = apart(coat.flank, c);
                assert!(d <= MARK_CONTRAST + 0.01, "{k} {d}");
            }
            if k < KINDS {
                assert!(hue_apart(coat.flank, LAKE) >= LAKE_HUE - 0.005, "{k}");
            }
            for m in [Magic::Fire, Magic::Light] {
                let d = apart(seen(k, coat.flank), seen(k, school(m)));
                assert!(d >= WARM_CLEAR - 0.01, "{k} {m:?} {d}");
            }
        }
        // A school's colour is well above the bound on both counts.
        for m in Magic::ALL.into_iter().filter(|&m| m != Magic::Stone) {
            assert!(quiet(school(m)) > BODY_CHROMA + 0.02, "{m:?}");
        }
    }

    /// The school's colour is never the larger part of an animal seen from the
    /// side, and is enough of it to be named across a fight.
    #[test]
    fn a_school_is_a_quarter_to_a_third_of_the_side_view() {
        for k in 0..ALL {
            let Some(_) = accent_of(genome_of(k)) else {
                continue;
            };
            let (boxes, n) = rest_of(k);
            let boxes = &boxes[..n];
            let alone = school_share(boxes, &[], 160);
            let with = school_share(boxes, &marks(boxes), 160);
            if alone > SHARE_MOST {
                assert_eq!(with, alone, "{k}");
            } else {
                assert!((0.25..=SHARE_MOST).contains(&with), "{k}: {alone} {with}");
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
