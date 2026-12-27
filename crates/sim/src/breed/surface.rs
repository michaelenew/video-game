//! **The surface table** (`docs/world/creatures/generator/surface.md`): animals
//! for open country in daylight, searched for threat.
//!
//! The Underfall's search breeds for a dark wet pit, and what it keeps there is
//! many thin legs, clinging and segmented bodies. This is a separate search with
//! a place of its own ([`SURFACE`]), a score that adds a **threat** read off the
//! genome ([`threat`]), the menace genes free to vary and the flesh gene on.
//! It touches nothing the Underfall's table is made of: not `PLACES`, not
//! `search`'s archives, not a baked row.

use super::cross::{self, Rates};
use super::habitat::{self, Band, Cell, FoodWhere, Habitat, OPEN, PlaceMagic};
use super::search::{self, RATES_MENACE};
use super::{Crown, Genome, HeadKind, Jaw, Menace, Rng, Stance, Tip};
use crate::fixed::Fx;

const fn fx(n: i32, d: i32) -> Fx {
    Fx::from_raw((n as i64 * 65536 / d as i64) as i32)
}

/// **Open country in daylight**: full light, no water, little cover, flat
/// ground with nothing to cling to, food on the floor and in the herd, sky
/// over it, hard footing.
pub const SURFACE: Habitat = Habitat {
    name: "Surface",
    light: fx(100, 100),
    water: Fx::ZERO,
    cover: fx(20, 100),
    height: fx(15, 100),
    food: fx(40, 100),
    food_where: FoodWhere::FLOOR,
    roof: OPEN,
    footing: fx(55, 100),
    magic: PlaceMagic::NONE,
};

// The weights of the threat, in twelfths, and the floor. Tuning constants of a
// search (like `habitat.rs`'s), not of play.
const W_LEGS: i32 = 3;
const W_HEAD: i32 = 3;
const W_WEAPONS: i32 = 2;
const W_BUILD: i32 = 2;
const W_SIZE: i32 = 2;
/// Below this a body is never kept.
pub const THREAT_FLOOR: Fx = fx(1, 4);
/// How much of the score the threat is: a half.
const THREAT_SHARE: Fx = fx(1, 2);
/// The most `narrow` and `hump` a kept body has: past one a trunk is a plank.
const MOST_NARROW: u8 = 1;
/// Bodies kept, and how many of one build (stance, pairs, head kind) may be.
pub const KEEP: usize = 24;
const PER_BUILD: usize = 4;

fn one() -> Fx {
    Fx::ONE
}

/// Walking pairs and their mean girth.
fn legs(g: &Genome) -> (i32, Fx) {
    let (mut n, mut girth) = (0, Fx::ZERO);
    for p in g.limbs.iter().flatten() {
        if matches!(p.role, super::Role::Walk | super::Role::Both) {
            n += 1;
            girth = girth.add(p.girth);
        }
    }
    if n > 0 {
        girth = girth.div(Fx::from_int(n));
    }
    (n, girth)
}

/// **How threatening a body is built**, nought to one, from the genome alone.
pub fn threat(g: &Genome) -> Fx {
    let m = &g.menace;
    let step = |v: u8, of: i32| Fx::ratio(v.min(of as u8) as i32, of);
    // Legs: stout ones under a body, three pairs at most.
    let (pairs, girth) = legs(g);
    let legs_t = if g.stance == Stance::Limbless || g.form.trunk > 0 || pairs == 0 {
        Fx::ZERO
    } else {
        let stout = girth.mul(fx(5, 2)).min(one());
        let extra = (pairs - 3).max(0);
        stout.sub(Fx::ratio(extra, 3)).max(Fx::ZERO)
    };
    // Head: a head that is one.
    let mut head = if g.head == HeadKind::Merged {
        Fx::ZERO
    } else {
        fx(1, 5)
    };
    head = head.add(match g.minors.jaw {
        Jaw::Teeth | Jaw::Fangs | Jaw::Maw => fx(1, 5),
        Jaw::Beak => fx(1, 10),
        _ => Fx::ZERO,
    });
    head = head
        .add(step(m.long_head, 3).mul(fx(1, 5)))
        .add(step(m.carry, 3).mul(fx(1, 5)))
        .add(step(m.jaw, 3).mul(fx(1, 5)));
    // A frill is not marked down: a collar stands behind the skull
    // (`flesh::collared`) and the face shows in front of it (the owner,
    // 2026-12-27: "more triceratops").
    // A neck as long as a giraffe's reads as a grazer; a sail on the back is a
    // slab from the side (the owner's sheet, 2026-12-27).
    if g.form.neck > 0 {
        head = head.sub(fx(1, 4));
    }
    let head = head.clamp(Fx::ZERO, one());
    // Weapons: horns, tusks, a beak, spines, claws.
    let tip = g
        .limbs
        .iter()
        .flatten()
        .any(|p| matches!(p.tip, Tip::Claw | Tip::Talon));
    // One kind of weapon is a weapon; each further kind costs a little, so
    // the table is not all horns, tusks and spines.
    let kinds = [
        step(m.horns, 1),
        step(m.tusks, 2),
        step(m.beak, 2),
        step(m.spines, 4),
        if tip { one() } else { Fx::ZERO },
    ];
    let best = kinds.iter().fold(Fx::ZERO, |a, b| a.max(*b));
    let carried = kinds.iter().filter(|k| **k > Fx::ZERO).count() as i32;
    let weapons = best
        .sub(Fx::ratio((carried - 1).max(0), 6))
        .clamp(Fx::ZERO, one());
    // Build: deep and narrow, a hump, heavy.
    let build = step(m.narrow, 3)
        .mul(fx(2, 5))
        .add(step(m.hump, 3).mul(fx(1, 4)))
        .add(g.sliders.mass.mul(fx(7, 20)))
        .min(one())
        .sub(if g.minors.back == super::Back::Sail {
            fx(1, 5)
        } else {
            Fx::ZERO
        })
        .max(Fx::ZERO);
    // Size: a hunter fills the screen.
    let size = match Band::of(g) {
        Band::Tiny => Fx::ZERO,
        Band::Small => fx(1, 5),
        Band::Medium => fx(3, 5),
        Band::Large => one(),
        Band::Huge => fx(9, 10),
    };
    let sum = legs_t
        .mul(Fx::from_int(W_LEGS))
        .add(head.mul(Fx::from_int(W_HEAD)))
        .add(weapons.mul(Fx::from_int(W_WEAPONS)))
        .add(build.mul(Fx::from_int(W_BUILD)))
        .add(size.mul(Fx::from_int(W_SIZE)));
    sum.div(Fx::from_int(W_LEGS + W_HEAD + W_WEAPONS + W_BUILD + W_SIZE))
}

/// The score of a body here: its place's score and its threat, half each.
pub fn total(g: &Genome, judged: &habitat::Judged) -> Fx {
    let here = judged.in_place(g, &SURFACE).total;
    here.mul(one().sub(THREAT_SHARE))
        .add(threat(g).mul(THREAT_SHARE))
}

/// What the search needs before it spends a build on a body.
fn ceiling(g: &Genome, fit: Fx, plausible: Fx) -> Fx {
    habitat::ceiling(fit, plausible)
        .mul(one().sub(THREAT_SHARE))
        .add(threat(g).mul(THREAT_SHARE))
}

/// How a search runs: the seed and the number of candidates.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub seed: u64,
    pub rounds: usize,
}

/// The committed run: `cargo run --release -p sim --bin surface`.
pub const CONFIG: Config = Config {
    seed: 0x5a1f_2026_1227,
    rounds: 12_000,
};

/// One body of the table.
#[derive(Clone, Debug)]
pub struct Found {
    pub genome: Genome,
    pub cell: Cell,
    pub threat: Fx,
    pub total: Fx,
    pub description: String,
}

/// What a body is for variety: stance, walking pairs, head kind, tail, and which
/// weapons it carries.
/// A cell and a stance (level, upright or low-slung) hold a slot each, so a
/// low sprawler is not lost to a tall four-legged body of the same cell.
fn slot(cell: Cell, g: &Genome) -> usize {
    cell.index() * 3
        + match g.stance {
            Stance::Upright => 1,
            Stance::Lowslung => 2,
            _ => 0,
        }
}

fn build_of(g: &Genome) -> (Stance, i32, HeadKind, super::Tail, [bool; 4]) {
    let m = &g.menace;
    (
        g.stance,
        legs(g).0,
        g.head,
        g.segments.tail,
        [m.horns > 0, m.tusks > 0, m.spines > 0, m.beak > 0],
    )
}

/// Whether a body may be kept at all: a body, a head, walking, not a slab.
fn keepable(g: &Genome) -> bool {
    habitat::presentable(g)
        && g.stance != Stance::Limbless
        && g.form.trunk == 0
        && g.head != HeadKind::Merged
        && legs(g).0 >= 2
        && g.menace.flesh
        // No biped on a box torso, no club-ended pipe of a tail.
        && g.stance != Stance::Upright
        && g.minors.tail_tip != super::TailTip::Club
        // No plank of a trunk, no block on the back: the skin grows neither.
        && g.menace.narrow <= MOST_NARROW
        && g.menace.hump <= MOST_NARROW
        && g.menace.spine_height <= 2
        && !matches!(g.minors.back, super::Back::Sail | super::Back::Burden)
        && !matches!(g.minors.crown, Crown::Crest | Crown::Feelers)
        && !g.form.ball
        && g.form.medium != super::Medium::Water
        && g.organ.primary() == super::School::None
}

/// The search: breed from the cast and the examples, flesh on and the menace
/// genes free, keep the best of each cell, then choose [`KEEP`] of them with
/// no build more than [`PER_BUILD`] times.
pub fn search(cfg: &Config) -> Vec<Found> {
    let rates: Rates = RATES_MENACE;
    let mut seeds = search::seeds();
    for s in seeds.iter_mut() {
        s.menace.flesh = true;
    }
    let weights = search::seed_weights(&seeds);
    let mut rng = Rng::new(cfg.seed);
    let mut best: Vec<Option<Found>> = vec![None; habitat::CELLS * 3];
    let mut parents: Vec<Genome> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut offer = |g: &Genome, best: &mut Vec<Option<Found>>, parents: &mut Vec<Genome>| {
        if !seen.insert(g.fingerprint()) || !keepable(g) {
            return;
        }
        let (cell, plausible) = habitat::glance(g);
        let held = best[slot(cell, g)].as_ref().map(|f| f.total);
        if ceiling(g, habitat::fit(g, &SURFACE), plausible) <= held.unwrap_or(Fx::ZERO) {
            return;
        }
        let t = threat(g);
        if t < THREAT_FLOOR {
            return;
        }
        let Some(j) = habitat::judge(g) else { return };
        let tot = total(g, &j);
        if held.is_none_or(|h| tot > h) {
            best[slot(cell, g)] = Some(Found {
                genome: *g,
                cell,
                threat: t,
                total: tot,
                description: search::describe(g),
            });
            parents.push(*g);
        }
    };
    for s in &seeds {
        offer(s, &mut best, &mut parents);
    }
    for _ in 0..cfg.rounds {
        let a = if !parents.is_empty() && rng.below(3) > 0 {
            parents[rng.below(parents.len()) as usize]
        } else {
            seeds[rng.below(seeds.len()) as usize]
        };
        let _ = &weights;
        let g = if rng.below(100) < 60 {
            let mut g = a;
            for _ in 0..1 + rng.below(3) {
                g = cross::mutate(&g, &rates, &mut rng).genome;
            }
            g
        } else {
            let b = if !parents.is_empty() {
                parents[rng.below(parents.len()) as usize]
            } else {
                seeds[rng.below(seeds.len()) as usize]
            };
            cross::breed(&a, &b, &rates, &mut rng).genome
        };
        let mut g = g;
        g.menace.flesh = true;
        offer(&g, &mut best, &mut parents);
    }
    // Choose: the best by total, at most PER_BUILD of one build.
    let mut all: Vec<Found> = best.into_iter().flatten().collect();
    all.sort_by(|a, b| (b.total, a.genome.fingerprint()).cmp(&(a.total, b.genome.fingerprint())));
    let mut out: Vec<Found> = Vec::new();
    // Two passes: level bodies at most half the table, then the rest fill it.
    for level_cap in [KEEP / 2, KEEP] {
        for f in &all {
            if out.len() >= KEEP {
                break;
            }
            let level = out
                .iter()
                .filter(|o| o.genome.stance == Stance::Level)
                .count();
            if out
                .iter()
                .any(|o| o.genome.fingerprint() == f.genome.fingerprint())
                || (f.genome.stance == Stance::Level && level >= level_cap)
            {
                continue;
            }
            let same = out
                .iter()
                .filter(|o| build_of(&o.genome) == build_of(&f.genome))
                .count();
            if same < PER_BUILD {
                out.push(f.clone());
            }
        }
    }
    out
}

/// The text of `src/breed/bred_surface.rs`.
pub fn emit(found: &[Found]) -> String {
    let mut t = String::new();
    t.push_str(
        "//! The surface table: open-country animals, searched for threat. GENERATED -- do not edit by hand.\n\
//!\n\
//! Written by `cargo run --release -p sim --bin surface` (`breed::surface`, seed and\n\
//! rounds in `surface::CONFIG`). Every body has `menace.flesh` on. Not the Underfall's\n\
//! table: see `docs/world/creatures/generator/surface.md`.\n\n\
use super::{\n\
\x20\x20\x20\x20Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,\n\
\x20\x20\x20\x20Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,\n\
\x20\x20\x20\x20Swarm, Tail, TailTip, Tip,\n\
};\n\
use crate::fixed::Fx;\n\n\
#[rustfmt::skip]\n\
pub const SURFACE_TABLE: &[Genome] = &[\n",
    );
    for f in found {
        t.push_str(&format!(
            "    // {} | {} | threat {} total {}\n",
            f.cell.name(),
            f.description,
            search::decimal(f.threat, 3),
            search::decimal(f.total, 3)
        ));
        let mut s = search::source(&f.genome, "    ");
        if s.ends_with('\n') {
            s.pop();
        }
        t.push_str(&s);
        t.push_str(",\n");
    }
    t.push_str("];\n");
    t
}

/// The menace genes a surface body wears, for a report.
pub fn menace_of(g: &Genome) -> Menace {
    g.menace
}
