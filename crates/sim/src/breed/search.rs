//! **The search**: the best creature of each kind, for each place, found by
//! breeding (generator first proof, `docs/world/creatures/generator/first-proof.md`).
//!
//! It is the quality-diversity search of the cheapest kind, an archive with
//! one slot per cell of the grid ([`super::habitat::Cell`]) **and body plan**
//! ([`super::shape::Plan`], round 2), and a stream of candidates bred from
//! what the archive holds:
//!
//! 1. Start from the cast and the forms', minds' and organs' examples
//!    ([`archetypes::EXAMPLES`]), each judged and offered to every archive.
//!    Every example is in play at full weight; the armoured cast, which
//!    seeded the first proof's dozens with armour everywhere, is capped
//!    ([`seed_weights`]).
//! 2. Take a parent from the seeds (by weight) or from an archive (the plan
//!    first, then a parent of it, so a trunk or a limbless body is a parent as
//!    often as a quadruped), and make a child by one of four operators:
//!    **mutation** (with the form, mind and organ rates turned on,
//!    [`RATES`]), **crossing** with a partner ([`cross::breed`]), **a new
//!    size** (size is a slider that moves slowly, and a size band is a jump),
//!    or **a transplant** of a whole form, mind or organ from an example.
//! 3. [`plan::repair`] the child (again: the crossings already did), reject it if
//!    it overflows the builder's caps ([`super::build::budget`]), judge it
//!    ([`habitat::judge`]) and offer it to each place's archive, where it
//!    takes its cell-and-plan slot if it scores better there than what is in it.
//! 4. After a fixed number of rounds, choose each place's dozen **greedily for
//!    variety** ([`dozen`]): the cells the place is asked to fill first, then the
//!    best of the rest, each a candidate whose body is at least
//!    [`MIN_APART`] from every body already kept ([`super::shape::distance`]:
//!    legs, segments, limbless, tail, neck, proportions, the kinds of foot,
//!    wings, form; size is not in it), raised a little the further it is from
//!    them; no more than three of one way of fighting beyond those asked for,
//!    four of one size, four of one way of feeding, [`PLAN_CAP`] of one plan, [`ARMOUR_CAP`]
//!    armoured.
//!
//! **It is deterministic**: one seed, [`Rng`], integer arithmetic, no hash
//! iteration; the same command gives the same table on every machine.
//!
//! Offline only: it allocates (the archive, the description's strings). It
//! is never run in a frame; the game reads the baked table ([`super::bred`]).

use super::archetypes::{BRACKENMAW, CAST, EXAMPLES, LAKESTILT};
use super::cross::{self, Rates};
use super::habitat::{self, Cell, Judged, Kin, PER_PLACE, PLACES, Score, Want};
use super::organ::{
    self, MAX_LOOKS, Magic, Parts, Regions, SECOND_NONE, School, Schools, candidates, pick_spread,
};
use super::shape::{self, MIN_APART, MIN_SILHOUETTE, PLANS, Plan, Shape, Silhouette};
use super::{Eyes, Fear, Genome, Hide, Medium, Rng, Slider, Tip, fx};
use crate::fixed::Fx;
use std::collections::HashSet;

/// The rates a candidate is bred at: the usual ones, with the three new
/// genes' mutation turned on, and minors and majors made likelier, since a
/// search wants a creature with a different jaw or a different plan more
/// often than a lineage of eggs does.
pub const RATES: Rates = Rates {
    mutation_minor: fx(1, 40),
    mutation_major: fx(1, 80),
    mutation_form: fx(1, 8),
    mutation_mind: fx(1, 14),
    mutation_organ: fx(1, 10),
    ..Rates::DEFAULT
};

/// [`RATES`] with the menace genes free to vary (`cross::mutate_menace`): what
/// a search for bodies that read as a threat is bred at. The committed table
/// is bred at [`RATES`], at which they never change.
pub const RATES_MENACE: Rates = Rates {
    mutation_menace: fx(1, 6),
    ..RATES
};

/// How a search runs.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub seed: u64,
    /// How many candidates it makes after the seeds.
    pub rounds: usize,
}

/// The committed run: what `cargo run --release -p sim --bin generate`
/// does, and what `tests/generate.rs` demands the baked file is the output
/// of.
pub const CONFIG: Config = Config {
    seed: 0x6e6e_2026_1217,
    rounds: 40_000,
};

/// A genome in an archive, with its score where the archive is.
#[derive(Clone, Copy, Debug)]
struct Held {
    genome: Genome,
    score: Score,
    cell: Cell,
    plan: Plan,
}

impl Held {
    /// Better than: a higher total, and on a tie the smaller fingerprint, so
    /// the winner never depends on the order candidates came in.
    fn beats(&self, other: &Held) -> bool {
        (self.score.total, other.genome.fingerprint())
            > (other.score.total, self.genome.fingerprint())
    }
}

/// A count for each look of each school.
type Wear = [[u32; MAX_LOOKS]; School::COUNT];

/// Count a body's looks into (`up`) or out of a tally.
fn tally(worn: &mut Wear, g: &Genome, up: bool) {
    let parts = Parts::of(g);
    for (s, l, _) in organ::worn_by(&g.organ.schools, &parts)
        .into_iter()
        .flatten()
    {
        let n = &mut worn[s.index()][l as usize];
        *n = if up { *n + 1 } else { n.saturating_sub(1) };
    }
}

struct Archive {
    place: usize,
    /// One slot per cell **and body plan** ([`Plan`]): the best trunk, the best
    /// limbless body and the best quadruped of a cell are each kept, so the
    /// quadrupeds that score a little higher do not crowd the others out.
    cells: Vec<Option<Held>>,
    /// The same for each cell the place is asked to fill.
    wants: Vec<Option<Held>>,
    /// **The magical kinds**, one slot per cell, body plan and primary
    /// school: the best stone body and the best air body of a cell are each
    /// kept, so a place's theme is not decided by which school happens to
    /// score a point more in one cell. (The cells above hold only what has no
    /// school.)
    magic: Vec<Option<Held>>,
    /// **How many of the magical slots wear each look**, a body counted for
    /// every look it wears: what the search reads to pull a body toward the
    /// look that is worn least (design section 12).
    worn: Wear,
    /// Genomes that hold a slot, for choosing parents from, by plan.
    parents: [Vec<Genome>; PLANS],
}

impl Archive {
    fn new(place: usize) -> Archive {
        Archive {
            place,
            cells: vec![None; habitat::CELLS * PLANS],
            wants: vec![None; habitat::wants(place).len() * PLANS],
            magic: vec![None; habitat::CELLS * PLANS * School::COUNT * MAX_LOOKS],
            worn: [[0; MAX_LOOKS]; School::COUNT],
            parents: Default::default(),
        }
    }

    /// Whether a genome that fits this place as `fit` and is as plausible as
    /// `plausible`, in this cell and plan, could take a slot if it read
    /// perfectly: the test that spares a search the milliseconds of
    /// measuring one that could not.
    fn could_take(&self, g: &Genome, cell: Cell, plan: Plan, fit: Fx, plausible: Fx) -> bool {
        let ceiling = habitat::ceiling(fit, plausible);
        let magical = g.organ.primary() != School::None;
        if magical && (g.organ.schools == Schools::NONE || PLACES[self.place].magic.forbids(g)) {
            return false;
        }
        // Round 3: a creature that cannot reach the floor of a dozen's rest
        // ([`KEEP_FLOOR`]) holds a slot for nothing, and one that cannot reach
        // an asked-for cell's ([`WANT_FLOOR`]) for even less.
        let own = if magical {
            &self.magic[magic_slot(cell, plan, g)]
        } else {
            &self.cells[cell.index() * PLANS + plan.index()]
        };
        if ceiling >= KEEP_FLOOR && own.as_ref().is_none_or(|old| ceiling > old.score.total) {
            return true;
        }
        if ceiling < WANT_FLOOR {
            return false;
        }
        // A wanted cell is filled by a kind that has no school: the magical
        // are chosen after, from their own archive, in place of the least.
        if magical {
            return false;
        }
        habitat::wants(self.place).iter().enumerate().any(|(i, w)| {
            w.matches(g, cell)
                && self.wants[i * PLANS + plan.index()]
                    .as_ref()
                    .is_none_or(|old| ceiling > old.score.total)
        })
    }

    /// Offer a genome: it takes its cell, and each wanted slot it fits, when
    /// it is better than what is there. Whether it took any.
    fn offer(&mut self, g: &Genome, j: &Judged) -> bool {
        let plan = Plan::of(g);
        let h = Held {
            genome: *g,
            score: j.in_place(g, &PLACES[self.place]),
            cell: j.cell,
            plan,
        };
        let mut took = false;
        let magical = g.organ.primary() != School::None;
        if magical && (g.organ.schools == Schools::NONE || PLACES[self.place].magic.forbids(g)) {
            return false;
        }
        let slot = if magical {
            &mut self.magic[magic_slot(j.cell, plan, g)]
        } else {
            &mut self.cells[j.cell.index() * PLANS + plan.index()]
        };
        if slot.as_ref().is_none_or(|old| h.beats(old)) {
            if magical {
                if let Some(old) = slot.as_ref() {
                    tally(&mut self.worn, &old.genome, false);
                }
                tally(&mut self.worn, g, true);
            }
            *slot = Some(h);
            took = true;
        }
        for (i, w) in habitat::wants(self.place).iter().enumerate() {
            if !magical && w.matches(g, j.cell) {
                let slot = &mut self.wants[i * PLANS + plan.index()];
                if slot.as_ref().is_none_or(|old| h.beats(old)) {
                    *slot = Some(h);
                    took = true;
                }
            }
        }
        if took {
            self.parents[plan.index()].push(*g);
            // The list of parents is not pruned as slots are replaced: an
            // old parent is still a body that was good once, and the archive
            // stays the thing a table is read from.
        }
        took
    }
}

/// The slot of the magical archive a genome takes: its cell, its plan, its
/// primary school and the look it chose, so that the best body of each look
/// is kept and a place's looks are not decided by which scores a point more
/// (design section 12).
fn magic_slot(cell: Cell, plan: Plan, g: &Genome) -> usize {
    let s = &g.organ.schools;
    let look = (s.look_of(s.primary) as usize).min(MAX_LOOKS - 1);
    ((cell.index() * PLANS + plan.index()) * School::COUNT + g.organ.primary().index()) * MAX_LOOKS
        + look
}

/// One creature in the output: where it lives, what it is, how it scored.
#[derive(Clone, Debug)]
pub struct Entry {
    pub place: usize,
    /// A name, for the hand-written stand-ins; empty for a bred creature.
    pub name: &'static str,
    pub cell: Cell,
    /// The idea of the cell it was asked to fill, or empty.
    pub want: &'static str,
    pub genome: Genome,
    pub score: Score,
    pub description: String,
}

/// What a run did, for the report.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    pub candidates: usize,
    pub overflowed: usize,
    pub duplicates: usize,
    /// Candidates that could not have taken a slot even reading perfectly,
    /// so were never measured.
    pub spared: usize,
    /// Cells filled in each place's archive.
    pub filled: [usize; 2],
    /// Wanted cells filled in each place.
    pub wanted: [usize; 2],
    /// How many each place's selection chose, before [`habitat::MAX_KINDS`]
    /// cut it to a share.
    pub found: [usize; 2],
    /// How many each place keeps in the end.
    pub kept: [usize; 2],
    /// **The Underfall's re-stocking** ([`underfall_that_lives`]): how many
    /// rounds it took, and how many kinds the web had let die that were
    /// replaced from the archive.
    pub restocked: (usize, usize),
}

/// What a run makes.
pub struct Output {
    pub entries: Vec<Entry>,
    pub stats: Stats,
}

/// Every genome the search starts from: the cast, then the examples.
pub fn seeds() -> Vec<Genome> {
    let mut v: Vec<Genome> = CAST.iter().map(|(_, _, g, _)| **g).collect();
    v.extend(EXAMPLES.iter().map(|(_, g)| **g));
    v
}

/// How often each seed is drawn as a parent, in sixteenths of an example's.
/// Every example form is in play at the full weight; the cast is too, except
/// the armoured cast (the Ridgeback's plates, the Siegeshell), which seeded
/// the first proof's dozens with armour everywhere: a sixteenth as often.
pub fn seed_weights(seeds: &[Genome]) -> Vec<u32> {
    seeds
        .iter()
        .enumerate()
        .map(|(i, g)| {
            let cast = i < CAST.len();
            let armoured = matches!(g.minors.hide, Hide::Shell | Hide::Plates);
            if cast && armoured { 1 } else { 16 }
        })
        .collect()
}

/// A seed, by weight.
fn pick_seed<'a>(rng: &mut Rng, seeds: &'a [Genome], weights: &[u32]) -> &'a Genome {
    let total: u32 = weights.iter().sum();
    let mut at = rng.below(total as usize) as u32;
    for (g, w) in seeds.iter().zip(weights) {
        if at < *w {
            return g;
        }
        at -= *w;
    }
    &seeds[0]
}

/// A parent: a seed three times in ten, otherwise from an archive, where
/// the plan is chosen first and then a parent of that plan, so a trunk, a
/// limbless body and a ball are parents as often as the quadrupeds, which
/// there are far more of.
fn pick<'a>(
    rng: &mut Rng,
    seeds: &'a [Genome],
    weights: &[u32],
    archive: &'a Archive,
) -> &'a Genome {
    let live: Vec<usize> = (0..PLANS)
        .filter(|p| !archive.parents[*p].is_empty())
        .collect();
    if live.is_empty() || rng.below(10) < 3 {
        return pick_seed(rng, seeds, weights);
    }
    let list = &archive.parents[live[rng.below(live.len())]];
    &list[rng.below(list.len())]
}

/// A child of a parent, by one of the four operators; **with a school**
/// (the second phase of the search) it is then given one by the place its
/// parent was kept for, and without one it is not, and the stream of dice is
/// what it was before schools were: the first phase finds the kinds that have
/// none exactly as it did, and the second finds the magical ones beside them.
fn child(
    rng: &mut Rng,
    seeds: &[Genome],
    weights: &[u32],
    archives: &[Archive; 2],
    schooled: bool,
    rates: &Rates,
) -> Genome {
    let which = rng.below(2);
    let a = *pick(rng, seeds, weights, &archives[which]);
    let mut g = match rng.below(100) {
        0..35 => {
            let mut g = a;
            for _ in 0..1 + rng.below(3) {
                g = cross::mutate(&g, rates, rng).genome;
            }
            g
        }
        35..70 => {
            let which = rng.below(2);
            let b = *pick(rng, seeds, weights, &archives[which]);
            cross::breed(&a, &b, rates, rng).genome
        }
        70..85 => {
            let mut g = a;
            // A new size: the slider moves a third of a step a generation,
            // and a band of the grid is a jump.
            g.sliders.set(Slider::Size, rng.unit().mul(fx(7, 10)));
            cross::mutate(&g, rates, rng).genome
        }
        _ => {
            let (_, donor) = EXAMPLES[rng.below(EXAMPLES.len())];
            let mut g = a;
            if rng.chance(fx(1, 2)) {
                g.form = donor.form;
            }
            if rng.chance(fx(1, 2)) {
                g.mind = donor.mind;
            }
            if rng.chance(fx(1, 2)) {
                g.organ = donor.organ;
            }
            cross::mutate(&g, rates, rng).genome
        }
    };
    super::plan::repair(&mut g);
    if schooled {
        // A body from the first phase has a school drawn for it; one that
        // already has a kind of magic (a seed's) keeps it, with a look.
        let wear = &archives[which].worn;
        dress(&mut g, wear, rng);
        if g.organ.schools == Schools::NONE || rng.below(100) < RESCHOOL_PERCENT {
            bestow(&mut g, which, wear, rng);
        }
        super::plan::repair(&mut g);
        settle_second(&mut g, wear, rng);
    }
    g
}

/// In every hundred children of the second phase that already have a school,
/// how many are given another.
pub const RESCHOOL_PERCENT: usize = 30;

/// **The second phase's length**, as a divisor of the first's rounds: as long
/// as the first. The first finds the kinds that have no school, the second
/// the magical ones (at half the length a place's neighbour school came up a
/// kind short).
pub const MAGIC_ROUNDS_DIVISOR: usize = 1;

/// In every hundred light or dark bodies, how many are given the other as an
/// accent (design section 4: the pair is allowed and encouraged).
pub const PAIRED_PERCENT: usize = 50;

/// A school drawn for a place: its dominant school more often than not, then
/// its neighbours, its rare ones, and now and then any (which it will take as
/// a stray, or refuse).
fn draw_school(place: usize, rng: &mut Rng, not: School) -> School {
    let pm = &PLACES[place].magic;
    let pick_of = |set: super::habitat::SchoolSet, rng: &mut Rng| -> Option<School> {
        let n = set.schools().count();
        (n > 0).then(|| set.schools().nth(rng.below(n)).unwrap_or(School::None))
    };
    for _ in 0..4 {
        let roll = rng.below(100);
        let s = match roll {
            0..55 => Some(pm.dominant),
            55..80 => pick_of(pm.neighbour, rng),
            80..94 => pick_of(pm.rare, rng),
            _ => Some(School::ALL[1 + rng.below(School::COUNT - 1)]),
        };
        if let Some(s) = s
            && s != School::None
            && s != not
        {
            return s;
        }
    }
    pm.dominant
}

/// **Give a body a school**: one drawn for the place ([`draw_school`]); the
/// body is then grown toward the look of that school which is worn least
/// ([`pull`], at the Oven's `breed_look_pull`), or, failing that, its look is
/// the least-worn the body has room for ([`pick_spread`]); a body with no room
/// for the school is left as it was. A quarter of them also get an accent, in
/// a region the primary's look is not in.
fn bestow(g: &mut Genome, place: usize, wear: &Wear, rng: &mut Rng) {
    let mut primary = School::None;
    let mut look = 0;
    for _ in 0..3 {
        let s = draw_school(place, rng, School::None);
        let l = if rng.chance(crate::tuning::breed_look_pull()) {
            pull(g, s, wear, rng)
        } else {
            None
        };
        let parts = Parts::of(g);
        if let Some(l) = l.or_else(|| {
            pick_spread(
                s,
                &parts,
                Regions::NONE,
                &|l| wear[s.index()][l as usize],
                rng,
            )
        }) {
            primary = s;
            look = l;
            break;
        }
    }
    if primary == School::None {
        return;
    }
    let parts = Parts::of(g);
    let taken = Regions::NONE.with(primary.looks()[look as usize].region);
    let spread = |s: School, avoid: Regions, rng: &mut Rng| {
        pick_spread(s, &parts, avoid, &|l| wear[s.index()][l as usize], rng)
    };
    let (mut accent, mut accent_look) = (School::None, 0);
    if let Some(pair) = match primary {
        School::Light => Some(School::Dark),
        School::Dark => Some(School::Light),
        _ => None,
    } && rng.below(100) < PAIRED_PERCENT
        && let Some(l) = spread(pair, taken, rng)
    {
        // Light and dark come paired, in the world and in the Dual mage's
        // bars: the animal that has one is often given the other.
        (accent, accent_look) = (pair, l);
    } else if rng.below(100) < 25 {
        let a = draw_school(place, rng, primary);
        if let Some(l) = spread(a, taken, rng) {
            accent = a;
            accent_look = l;
        }
    }
    g.organ.schools = Schools::new(primary, accent, look, accent_look);
    g.organ.magic = primary.magic();
}

/// **A school pulls the body toward the parts its rarer looks need**
/// (design section 1.4, "body first"): the looks of a school are tried
/// least-worn first (`wear`, the archive's count); the first the body has
/// room for is the one, and if it has none the first that the body can be
/// grown into -- a tail with a club on it, a digging pair, plates, a frill,
/// wings ([`organ::grow`]) and settled by the generator's own repair, which
/// refuses anything the body's rules do -- is grown, and its index returned.
/// `None` if the school has no look this body can be pulled to; the body is
/// then as it was.
fn pull(g: &mut Genome, school: School, wear: &Wear, rng: &mut Rng) -> Option<u8> {
    let n = school.looks().len();
    let mut ranked: Vec<(u32, usize, u8)> = (0..n as u8)
        .map(|l| (wear[school.index()][l as usize], rng.below(1000), l))
        .collect();
    ranked.sort();
    for (_, _, l) in ranked {
        let has = |g: &Genome| candidates(school, &Parts::of(g), Regions::NONE) & (1 << l) != 0;
        if has(g) {
            return Some(l);
        }
        let mut h = *g;
        if organ::growth(school, l)
            .iter()
            .all(|w| organ::grow(&mut h, *w))
        {
            super::plan::repair(&mut h);
            if has(&h) {
                *g = h;
                return Some(l);
            }
        }
    }
    None
}

/// **The primary's second look** is the least-worn look the body has room
/// for outside the regions its first and its accent take (the rule that
/// used to find it, `choose_look`, found the ridge nearly every time), or
/// none if there is no room. A body with no school is left alone.
fn settle_second(g: &mut Genome, wear: &Wear, rng: &mut Rng) {
    let s = g.organ.schools;
    if s == Schools::NONE || s.primary == School::None {
        return;
    }
    let parts = Parts::of(g);
    let mut used = Regions::NONE;
    if organ::look_fits(s.primary, s.look_of(s.primary), &parts) {
        used = used.with(s.primary.looks()[s.look_of(s.primary) as usize].region);
    }
    if s.accent != School::None {
        let a = s.accent.looks()[s.look_of(s.accent) as usize].region;
        if organ::look_fits(s.accent, s.look_of(s.accent), &parts) && !used.has(a) {
            used = used.with(a);
        }
    }
    let second = pick_spread(
        s.primary,
        &parts,
        used,
        &|l| wear[s.primary.index()][l as usize],
        rng,
    );
    g.organ.schools = s.with_second(second.unwrap_or(SECOND_NONE));
}

/// A kind of magic with no school (a seed's, or a mutation's) is given the
/// school of it, and a look; one the body has no room to show loses it.
fn dress(g: &mut Genome, wear: &Wear, rng: &mut Rng) {
    if g.organ.schools != Schools::NONE || g.organ.magic == Magic::None {
        return;
    }
    let primary = School::of(g.organ.magic);
    let parts = Parts::of(g);
    let least = |l: u8| wear[primary.index()][l as usize];
    match pick_spread(primary, &parts, Regions::NONE, &least, rng) {
        Some(l) => g.organ.schools = Schools::new(primary, School::None, l, 0),
        None => g.organ.magic = Magic::None,
    }
}

/// How many children are bred before any is measured (round 3). The
/// measuring is nearly all of a search's time (about 5 ms a candidate) and
/// each one is independent of the rest, so a batch is measured on as many
/// threads as the machine has and then offered to the archives **in order**:
/// the table is the same on one thread and on eight. A batch's children are
/// bred from the archive as it stood when the batch began, which is a
/// generation's staleness and no more.
pub const BATCH: usize = 48;

/// Measure each genome's reads, in order, on up to `threads` threads.
fn measure_all(todo: &[Genome], threads: usize) -> Vec<Option<Fx>> {
    if threads <= 1 || todo.len() < 2 * threads {
        return todo.iter().map(habitat::measure).collect();
    }
    let per = todo.len().div_ceil(threads);
    std::thread::scope(|s| {
        let handles: Vec<_> = todo
            .chunks(per)
            .map(|chunk| s.spawn(move || chunk.iter().map(habitat::measure).collect::<Vec<_>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a measuring thread"))
            .collect()
    })
}

/// Run the search on one thread. The table does not depend on the thread
/// count (batches are offered in order), so this is what the tests call.
pub fn run(cfg: &Config) -> Output {
    run_on(cfg, 1)
}

/// Run the search, measuring each batch on up to `threads` threads. The
/// caller chooses the count -- the `generate` bin asks the machine -- so the
/// library never asks anything of the platform.
pub fn run_on(cfg: &Config, threads: usize) -> Output {
    choose(&search(cfg, threads))
}

/// [`run_on`] with the menace genes free to vary: a new search, whose table is
/// not the committed one.
pub fn run_menace_on(cfg: &Config, threads: usize) -> Output {
    choose(&search_with(cfg, threads, &RATES_MENACE))
}

/// What the search has found, before a table is chosen from it: the two
/// places' archives and the count of what was tried.
pub struct Searched {
    archives: [Archive; 2],
    stats: Stats,
}

/// The first half of [`run_on`]: breed, measure and offer, to the archives.
pub fn search(cfg: &Config, threads: usize) -> Searched {
    search_with(cfg, threads, &RATES)
}

/// [`search`] at rates of the caller's: [`RATES_MENACE`] lets the menace genes
/// vary (`docs/world/creatures/generator/menace.md`).
pub fn search_with(cfg: &Config, threads: usize, rates: &Rates) -> Searched {
    let mut rng = Rng::new(cfg.seed);
    let seeds = seeds();
    let weights = seed_weights(&seeds);
    let mut archives = [Archive::new(0), Archive::new(1)];
    let mut seen: HashSet<u64> = HashSet::new();
    let mut stats = Stats::default();

    // One batch: filter what is cheap to filter, measure what is left (in
    // parallel), offer the results in the order they were bred.
    let mut batch_of = |batch: &[Genome], archives: &mut [Archive; 2], stats: &mut Stats| {
        let mut todo: Vec<Genome> = Vec::new();
        let mut cells: Vec<(Cell, Fx)> = Vec::new();
        for g in batch {
            stats.candidates += 1;
            if !seen.insert(g.fingerprint()) {
                stats.duplicates += 1;
                continue;
            }
            // Round 3: no creature with a contradicting pair of genes or the
            // shape of a slab is kept; they cost plausibility too.
            if !habitat::presentable(g) {
                stats.spared += 1;
                continue;
            }
            let (cell, plausible) = habitat::glance(g);
            let plan = Plan::of(g);
            let wanted = archives
                .iter()
                .any(|a| a.could_take(g, cell, plan, habitat::fit(g, &PLACES[a.place]), plausible));
            if !wanted {
                stats.spared += 1;
                continue;
            }
            todo.push(*g);
            cells.push((cell, plausible));
        }
        let reads = measure_all(&todo, threads);
        for ((g, (cell, plausible)), reads) in todo.iter().zip(cells).zip(reads) {
            match reads {
                None => stats.overflowed += 1,
                Some(reads) => {
                    let j = Judged {
                        cell,
                        plausible,
                        reads,
                    };
                    for a in archives.iter_mut() {
                        a.offer(g, &j);
                    }
                }
            }
        }
    };
    batch_of(&seeds, &mut archives, &mut stats);
    let mut left = cfg.rounds;
    while left > 0 {
        let n = left.min(BATCH);
        let batch: Vec<Genome> = (0..n)
            .map(|_| child(&mut rng, &seeds, &weights, &archives, false, rates))
            .collect();
        batch_of(&batch, &mut archives, &mut stats);
        left -= n;
    }
    // The second phase: the magical kinds, on a stream of dice of their own.
    let mut mrng = Rng::new(cfg.seed ^ 0x0c00_5c01);
    let mut left = cfg.rounds / MAGIC_ROUNDS_DIVISOR;
    while left > 0 {
        let n = left.min(BATCH);
        // Only what has a school is offered: a second phase that offered
        // the rest would be more rounds for the first, and move its table.
        let batch: Vec<Genome> = (0..n)
            .map(|_| child(&mut mrng, &seeds, &weights, &archives, true, rates))
            .filter(|g| g.organ.schools != Schools::NONE)
            .collect();
        batch_of(&batch, &mut archives, &mut stats);
        left -= n;
    }

    Searched { archives, stats }
}

/// The second half of [`run_on`]: a table chosen from what was found.
pub fn choose(found: &Searched) -> Output {
    let archives = &found.archives;
    let mut stats = found.stats;
    let mut dozens: Vec<Vec<(Entry, &Held)>> = Vec::new();
    for (p, a) in archives.iter().enumerate() {
        let mut cells: Vec<usize> = a.cells.iter().flatten().map(|h| h.cell.index()).collect();
        cells.sort();
        cells.dedup();
        stats.filled[p] = cells.len();
        let out = dozen(p, a);
        stats.found[p] = out.len();
        dozens.push(out);
    }
    // [`habitat::MAX_KINDS`] between the two: half each, and a place that
    // found fewer than half leaves the rest to the other.
    let half = habitat::MAX_KINDS / PLACES.len();
    let (a, b) = (dozens[0].len(), dozens[1].len());
    let keep = if a + b <= habitat::MAX_KINDS {
        [a, b]
    } else if a <= half {
        [a, habitat::MAX_KINDS - a]
    } else if b <= half {
        [habitat::MAX_KINDS - b, b]
    } else {
        [half, half]
    };
    let mut entries = Vec::new();
    for (p, plain) in dozens.into_iter().enumerate() {
        let out = if p == 0 {
            drop(plain);
            let (out, rounds, banned) = underfall_that_lives(archives, keep[0]);
            stats.restocked = (rounds, banned);
            out
        } else {
            with_magic(p, &archives[p], plain, keep[p])
        };
        stats.kept[p] = out.len();
        stats.wanted[p] = out.iter().filter(|e| !e.want.is_empty()).count();
        entries.extend(out);
    }
    entries.extend(stand_ins());
    give_the_builder_its_den(&mut entries);
    Output { entries, stats }
}

/// The most rounds the Underfall's table is re-stocked.
pub const RESTOCK_ROUNDS: usize = 12;

/// **The Underfall's kinds are ones its web carries** (`docs/world/creatures/opening.md`,
/// "Re-stocked"). The table is chosen as it always was; then the ecology
/// ([`super::ecology`], with no replacements) is run on it, and each kind the
/// web lets die out is **replaced by a kind from the archive that the web, as
/// the survivors make it, would carry** ([`Web::admits`]: the mutants' own
/// trial, so the newcomer holds above twice its minimum and ends no kind that
/// would have lived without it). The replacement is the same sort of thing:
/// a wanted cell's dead kind from that cell's candidates, a magical one from
/// the same school's (the Kin if none of its school is carried), the rest from
/// the plain cells -- under every cap and the near-copy distance the dozen was
/// chosen under, in the dead kind's own row. Run again until nobody dies. A
/// kind the web will not carry in its place and no replacement can be found
/// for leaves the table a row short, and a table that is still losing kinds
/// at the last round gives them up.
///
/// The ecology is asked of the table as it will be baked (the builder given
/// its den first), so what lives here is what `tests/ecology.rs` sees live.
/// Returns the entries, the rounds it took, and how many kinds were put back.
fn underfall_that_lives(archives: &[Archive; 2], keep: usize) -> (Vec<Entry>, usize, usize) {
    let a = &archives[0];
    let mut breeding = Breeding {
        archives,
        seeds: seeds(),
        weights: Vec::new(),
        rng: Rng::new(RESTOCK_SEED),
    };
    breeding.weights = seed_weights(&breeding.seeds);
    let plain = dozen(0, a);
    let mut out = with_magic(0, a, plain, keep);
    let mut replaced = 0;
    // A kind the web let die is not the one that stands in for it.
    let mut refused: Vec<u64> = Vec::new();
    let held_of: std::collections::HashMap<u64, Held> = a
        .cells
        .iter()
        .chain(&a.wants)
        .chain(&a.magic)
        .flatten()
        .map(|h| (h.genome.fingerprint(), *h))
        .collect();
    // The places in the table nobody stands in yet, where they were.
    let mut owed: Vec<(usize, Entry)> = Vec::new();
    let mut round = 0;
    while round <= RESTOCK_ROUNDS {
        let dead = dies_out(&out);
        let mut changed = !dead.is_empty();
        refused.extend(dead.iter().map(|&i| out[i].genome.fingerprint()));
        for &i in dead.iter().rev() {
            let was = out.remove(i);
            owed.push((i, was));
        }
        if round == RESTOCK_ROUNDS {
            break;
        }
        // A wanted cell some other kind stands in, and that nobody has got
        // round: the kinds in its cell that were not chosen for it step out
        // for it to be tried, and are put back after it if it fails.
        if round >= 3 {
            let cells: Vec<Cell> = owed
                .iter()
                .filter(|(_, e)| !e.want.is_empty())
                .map(|(_, e)| e.cell)
                .collect();
            let mut i = 0;
            while i < out.len() {
                if cells.contains(&out[i].cell)
                    && out[i].want.is_empty()
                    && PLACES[0].magic.class_of(&out[i].genome).is_none()
                {
                    owed.push((i, out.remove(i)));
                    changed = true;
                } else {
                    i += 1;
                }
            }
        }
        // The wanted cells first, then the places in the order they were.
        owed.sort_by_key(|(i, e)| (e.want.is_empty(), *i));
        let mut still = Vec::new();
        for (i, was) in owed {
            // A kind of its own sort first; a different sort only once the
            // web has had a few rounds to find the same.
            match replacement(a, &mut breeding, &held_of, &refused, &out, &was, round >= 3) {
                Some(e) => {
                    out.insert(i.min(out.len()), e);
                    replaced += 1;
                    changed = true;
                }
                None => still.push((i, was)),
            }
        }
        owed = still;
        if !changed {
            break;
        }
        round += 1;
    }
    // A wanted cell some kind stands in that was not chosen for it is filled.
    for w in habitat::wants(0) {
        if out.iter().any(|e| e.want == w.idea) {
            continue;
        }
        if let Some(e) = out
            .iter_mut()
            .find(|e| e.want.is_empty() && w.matches(&e.genome, e.cell))
        {
            e.want = w.idea;
        }
    }
    (out, round, replaced)
}

/// The dice of the Underfall's re-stocking.
pub const RESTOCK_SEED: u64 = 0x0000_5eed_0000_5a11;

/// How many children one replacement tries at most, and how many it keeps to
/// choose from.
pub const RESTOCK_TRIES: usize = 4000;
pub const RESTOCK_POOL: usize = 12;

/// The search's own breeding, picked up again for the re-stocking: the same
/// children (`child`), from the same archives.
struct Breeding<'a> {
    archives: &'a [Archive; 2],
    seeds: Vec<Genome>,
    weights: Vec<u32>,
    rng: Rng,
}

impl Breeding<'_> {
    /// Children of the archives' parents that pass what the archive's own
    /// door asks (presentable, coherent, room to fly, not a near-copy of what
    /// is kept, the ceiling of their fit) and `accept`, and then measure
    /// as well as [`KEEP_FLOOR`]: up to [`RESTOCK_POOL`] of them, in the slots
    /// of a pool to choose from.
    fn offspring(
        &mut self,
        schooled: bool,
        accept: &dyn Fn(&Genome, Cell) -> bool,
        kept: &[(Shape, Silhouette)],
        not: &dyn Fn(&Genome) -> bool,
    ) -> Vec<Option<Held>> {
        let mut pool: Vec<Option<Held>> = Vec::new();
        for _ in 0..RESTOCK_TRIES {
            if pool.len() >= RESTOCK_POOL {
                break;
            }
            let g = child(
                &mut self.rng,
                &self.seeds,
                &self.weights,
                self.archives,
                schooled,
                &RATES,
            );
            if schooled && g.organ.schools == Schools::NONE || not(&g) {
                continue;
            }
            if !habitat::presentable(&g) || !habitat::room_to_fly(&g, &PLACES[0]) {
                continue;
            }
            let (cell, plausible) = habitat::glance(&g);
            if plausible < PLAUSIBLE_FLOOR
                || PLACES[0].magic.forbids(&g)
                || !accept(&g, cell)
                || habitat::ceiling(habitat::fit(&g, &PLACES[0]), plausible) < KEEP_FLOOR
            {
                continue;
            }
            let (sh, sil) = (Shape::of(&g), Silhouette::of_plan(&g));
            if kept.iter().any(|(k, ks)| {
                shape::distance(&sh, k) < MIN_APART
                    || shape::silhouette_distance(&sil, ks) < MIN_SILHOUETTE
            }) {
                continue;
            }
            let Some(reads) = habitat::measure(&g) else {
                continue;
            };
            let score = Score::of(habitat::fit(&g, &PLACES[0]), plausible, reads);
            if score.total >= KEEP_FLOOR {
                pool.push(Some(Held {
                    genome: g,
                    score,
                    cell,
                    plan: Plan::of(&g),
                }));
            }
        }
        pool
    }
}

/// Which of the Underfall's kinds (as the table will have them, the builder
/// given its den) the ecology lets die out.
fn dies_out(out: &[Entry]) -> Vec<usize> {
    let mut baked = out.to_vec();
    give_the_builder_its_den(&mut baked);
    let rows: Vec<(usize, Genome)> = baked
        .iter()
        .enumerate()
        .map(|(i, e)| (i, e.genome))
        .collect();
    let plan = super::ecology::Plan {
        cap: 0,
        ..super::ecology::PLAN
    };
    let report = super::ecology::Model::new(0, &rows).run(&plan);
    (0..out.len()).filter(|&i| !report.lives(i)).collect()
}

/// A kind to stand where `was` fell, from the archive, that the web of `out`
/// would carry. See [`underfall_that_lives`].
fn replacement(
    a: &Archive,
    breeding: &mut Breeding,
    held_of: &std::collections::HashMap<u64, Held>,
    refused: &[u64],
    out: &[Entry],
    was: &Entry,
    relaxed: bool,
) -> Option<Entry> {
    use std::cell::RefCell;
    let genomes: Vec<Genome> = out.iter().map(|e| e.genome).collect();
    let web = RefCell::new(super::ecology::Web::settled(0, &genomes));
    // A wanted cell, in the end, is worth a kind that harms the web a little
    // to a place without it: the next round finds what it ended.
    let harm = relaxed && !was.want.is_empty();
    let late = |h: &Held| {
        !refused.contains(&h.genome.fingerprint()) && web.borrow_mut().admits(&h.genome, harm)
    };
    let held: Vec<&Held> = out
        .iter()
        .filter_map(|e| held_of.get(&e.genome.fingerprint()))
        .collect();
    let cells_used: Vec<Cell> = held.iter().map(|h| h.cell).collect();
    let kept: Vec<(Shape, Silhouette)> = held
        .iter()
        .map(|h| (Shape::of(&h.genome), Silhouette::of_plan(&h.genome)))
        .collect();
    let sils = |slots: &[Option<Held>]| -> Vec<Option<Silhouette>> {
        slots
            .iter()
            .map(|h| h.as_ref().map(|h| Silhouette::of_plan(&h.genome)))
            .collect()
    };
    let st = Picks {
        out,
        cells_used: &cells_used,
        held: &held,
        kept: &kept,
    };
    let pm = PLACES[0].magic;
    let plain_pick =
        |ok: &dyn Fn(&Held) -> bool| best_of(0, &a.cells, &sils(&a.cells), &st, ok, &late);
    let found = if !was.want.is_empty() {
        // The wanted cell's own best bodies, then any plain body that is one
        // of what the want asks for.
        let i = habitat::wants(0).iter().position(|w| w.idea == was.want)?;
        let w = &habitat::wants(0)[i];
        let slots = &a.wants[i * PLANS..(i + 1) * PLANS];
        // A wanted cell may be a cell another kind stands in already.
        let st = Picks {
            cells_used: &[],
            ..st
        };
        best_of(0, slots, &sils(slots), &st, &|_| true, &late)
            .or_else(|| plain_pick(&|h: &Held| w.matches(&h.genome, h.cell)))
    } else if let Some(kin) = pm.class_of(&was.genome) {
        let school = was.genome.organ.primary();
        let worn: Vec<[Option<organ::Worn>; organ::MAX_INDICATORS]> = out
            .iter()
            .map(|e| organ::worn_by(&e.genome.organ.schools, &Parts::of(&e.genome)))
            .collect();
        let magic_sils = sils(&a.magic);
        let pick = |same_school: bool| {
            let ok = |h: &Held| {
                pm.class_of(&h.genome) == Some(kin)
                    && (!same_school || h.genome.organ.primary() == school)
                    && !crowds(&worn, &h.genome)
            };
            best_of(0, &a.magic, &magic_sils, &st, &ok, &late)
        };
        pick(true)
            .or_else(|| pick(false))
            .or_else(|| relaxed.then(|| plain_pick(&|_| true)).flatten())
    } else {
        plain_pick(&|_| true)
    };
    let bred: Vec<Option<Held>>;
    let found = match found {
        Some(h) => Some(h),
        None => {
            // The archive has nothing the web would carry: the search goes
            // on, for children of the same sort.
            let want = (!was.want.is_empty())
                .then(|| habitat::wants(0).iter().find(|w| w.idea == was.want))
                .flatten();
            let kin = pm.class_of(&was.genome);
            let school = was.genome.organ.primary();
            let seen: Vec<u64> = held.iter().map(|h| h.genome.fingerprint()).collect();
            let accept = |g: &Genome, cell: Cell| match (want, kin) {
                (Some(w), _) => g.organ.primary() == School::None && w.matches(g, cell),
                (None, Some(k)) => {
                    pm.class_of(g) == Some(k) && (relaxed || g.organ.primary() == school)
                }
                (None, None) => g.organ.primary() == School::None,
            };
            bred = breeding.offspring(kin.is_some(), &accept, &kept, &|g: &Genome| {
                refused.contains(&g.fingerprint()) || seen.contains(&g.fingerprint())
            });
            let sl = sils(&bred);
            best_of(0, &bred, &sl, &st, &|_| true, &late)
        }
    };
    found.map(|h| {
        let mut e = entry(0, h, "");
        e.want = was.want;
        e
    })
}

/// **The builder holds a den** (`docs/world/creatures/magic/stone.md`, "The
/// builder"): the Underfall has one sign of intent, an ordered spiral of stones
/// by a den, and the creature that made it keeps it. Of the Underfall's kept
/// kinds, the one that [`habitat::builds`] (the best of them, by total, if there
/// are several) is given the den gene at the leash that reaches its work
/// ([`habitat::builder_leash`]) and is scored again; nothing else about it, and
/// no other kind, changes. Where `ecology_place` dens it is the same trait's rule.
fn give_the_builder_its_den(entries: &mut [Entry]) {
    let Some(i) = (0..entries.len())
        .filter(|&i| {
            entries[i].place == 0
                && entries[i].name.is_empty()
                && habitat::builds(&entries[i].genome)
        })
        .max_by_key(|&i| {
            (
                entries[i].score.total,
                std::cmp::Reverse(entries[i].genome.fingerprint()),
            )
        })
    else {
        return;
    };
    let mut g = entries[i].genome;
    g.mind.den = habitat::builder_leash(&g);
    if let Some(score) = habitat::score(&g, &PLACES[0]) {
        entries[i].genome = g;
        entries[i].score = score;
        entries[i].description = describe(&g);
    }
}

/// How much a candidate's total is raised by being unlike what the dozen
/// already holds, at most: a body [`VARIETY_CAP`] units from every kept one
/// gets all of it.
pub const VARIETY_WEIGHT: Fx = fx(3, 25);

/// The distance past which a body is as different as it needs to be.
pub const VARIETY_CAP: Fx = fx(3, 1);

/// The least a creature must score to be kept in a dozen however unlike the
/// others it is: variety is the tiebreak between creatures that stand up, and
/// not a reason to keep one that does not.
pub const KEEP_FLOOR: Fx = fx(3, 4);

/// The same for a cell the place was asked to fill: a place has to have its
/// niche filled, by the best that can be bred, but not by a heap of parts.
pub const WANT_FLOOR: Fx = fx(3, 5);

/// The least a creature's plausibility may be, however well it scores
/// overall (round 4: with forty to a place the last few picks were bodies
/// whose genes contradict each other, carried by a high fit and a high
/// read; the dozen's least was 0.53).
pub const PLAUSIBLE_FLOOR: Fx = fx(1, 2);

/// The most armoured bodies (plates or a shell) in a dozen: the first proof's
/// dozens were armoured nearly throughout, and in round 2's first bake two
/// thirds of them still were, from what mutation keeps of a seed's hide.
pub const ARMOUR_CAP: usize = of_forty(5);

fn armoured(g: &Genome) -> bool {
    matches!(g.minors.hide, Hide::Shell | Hide::Plates)
}

/// A cap that was written for a dozen, kept at the same share of
/// [`PER_PLACE`] (round 4: a place keeps forty, and "at most three of one
/// way of fighting" is a quarter of twelve, not of forty).
pub const fn of_forty(of_a_dozen: usize) -> usize {
    (of_a_dozen * PER_PLACE + 6) / 12
}

/// The most of one body plan in a place's table.
pub const PLAN_CAP: usize = of_forty(3);

/// The most of a plan in a place's dozen (round 3): [`PLAN_CAP`], but two
/// balls (the "armour" cells are where they win and a dozen of armadillos is
/// the staleness asked against) and one flier in a roofed place
/// ([`habitat::ROOFED_BELOW`]), where wings have no sky to range over.
pub fn plan_cap(place: usize, plan: Plan) -> usize {
    match plan {
        Plan::Flier if PLACES[place].roof < habitat::ROOFED_BELOW => 1,
        Plan::Ball => of_forty(2),
        _ => PLAN_CAP,
    }
}

/// Whether a place's haunt this candidate would live in is full: each haunt
/// has the homes it has ([`super::homes::capacity_of`]) and a table that sent
/// more kinds than that would sleep two on one point (round 6: with forty
/// chosen, five kinds flew to a grove of four homes).
fn haunt_full(place: usize, held: &[&Held], h: &Held) -> bool {
    let mine = super::homes::haunt_in(place, &h.genome);
    held.iter()
        .filter(|k| super::homes::haunt_in(place, &k.genome) == mine)
        .count()
        >= super::homes::capacity_of(mine)
}

/// Whether a place already keeps as many swarms as the pool has records
/// ([`super::world::LIVE`]): **a place's swarms are all awake at once in the
/// worst case, and the view draws each one** (`view/tests/swarm.rs` draws
/// them all within its budget), so a table never keeps more.
/// The fewest members a swarm has in a table.
pub const MIN_SWARM: usize = 50;

fn swarms_full(held: &[&Held], h: &Held) -> bool {
    // And fewer than [`MIN_SWARM`] members is a pack, which is not drawn or
    // hit as one body (`tests/bred_world.rs`: a swarm has more members than
    // the volumes a blow is tested against).
    let count = h.genome.mind.swarm.count as usize;
    (count > 0 && count < MIN_SWARM)
        || count > 0
            && held
                .iter()
                .filter(|k| k.genome.mind.swarm.count > 0)
                .count()
                >= super::world::LIVE
}

/// A candidate's worth to the dozen being chosen: its total, raised by how
/// far its body is from the nearest already kept; or nothing if it is within
/// [`MIN_APART`] of one (a near-copy, at another size or not).
fn marginal(
    h: &Held,
    shape: &Shape,
    sil: &Silhouette,
    kept: &[(Shape, Silhouette)],
    floor: Fx,
) -> Option<Fx> {
    if h.score.total < floor || h.score.plausible < PLAUSIBLE_FLOOR {
        return None;
    }
    let mut near = VARIETY_CAP;
    for (k, ks) in kept {
        let d = shape::distance(shape, k);
        if d < MIN_APART || shape::silhouette_distance(sil, ks) < MIN_SILHOUETTE {
            return None;
        }
        near = near.min(d);
    }
    Some(h.score.total.add(VARIETY_WEIGHT.mul(near).div(VARIETY_CAP)))
}

/// The better of two candidates: the higher worth, then the smaller
/// fingerprint, so the choice never depends on iteration order.
fn better(worth: Fx, h: &Held, best: &Option<(Fx, &Held)>) -> bool {
    best.is_none_or(|(w, b)| (worth, b.genome.fingerprint()) > (w, h.genome.fingerprint()))
}

/// A place's dozen, chosen greedily for variety. First the cells it was asked
/// to fill, the most constrained first (the one with the fewest bodies that
/// are not near-copies of what is kept already), each the best of its own
/// candidates by [`marginal`]; then the best of the rest, no more than three
/// of one way of fighting beyond those asked for, four of one size, four of
/// one way of feeding, and [`PLAN_CAP`] of one body plan.
fn dozen(place: usize, a: &Archive) -> Vec<(Entry, &Held)> {
    let wants = habitat::wants(place);
    // What each candidate looks like, built once: a body each.
    let silhouettes = |held: &[Option<Held>]| -> Vec<Option<Silhouette>> {
        held.iter()
            .map(|h| h.as_ref().map(|h| Silhouette::of_plan(&h.genome)))
            .collect()
    };
    let want_sil = silhouettes(&a.wants);
    let cell_sil = silhouettes(&a.cells);
    let mut kept: Vec<(Shape, Silhouette)> = Vec::new();
    let mut chosen: Vec<Option<&Held>> = vec![None; wants.len()];
    let plan_full =
        |held: &[&Held], p: Plan| held.iter().filter(|h| h.plan == p).count() >= plan_cap(place, p);
    let mut held: Vec<&Held> = Vec::new();
    loop {
        // The open want with the fewest valid candidates.
        let mut pick: Option<(usize, usize, Fx, &Held)> = None;
        for (i, _) in wants
            .iter()
            .enumerate()
            .filter(|(i, _)| chosen[*i].is_none())
        {
            let mut best: Option<(Fx, &Held)> = None;
            let mut valid = 0;
            for (j, h) in a.wants[i * PLANS..(i + 1) * PLANS].iter().enumerate() {
                let (Some(h), Some(sil)) = (h, &want_sil[i * PLANS + j]) else {
                    continue;
                };
                if plan_full(&held, h.plan)
                    || haunt_full(place, &held, h)
                    || swarms_full(&held, h)
                    || !habitat::room_to_fly(&h.genome, &PLACES[place])
                {
                    continue;
                }
                let Some(w) = marginal(h, &Shape::of(&h.genome), sil, &kept, WANT_FLOOR) else {
                    continue;
                };
                valid += 1;
                if better(w, h, &best) {
                    best = Some((w, h));
                }
            }
            if let Some((w, h)) = best
                && pick.is_none_or(|(_, n, _, _)| valid < n)
            {
                pick = Some((i, valid, w, h));
            }
        }
        let Some((i, _, _, h)) = pick else { break };
        chosen[i] = Some(h);
        kept.push((Shape::of(&h.genome), Silhouette::of_plan(&h.genome)));
        held.push(h);
    }
    let mut out: Vec<Entry> = Vec::new();
    let mut cells_used: Vec<Cell> = Vec::new();
    for (i, w) in wants.iter().enumerate() {
        if let Some(h) = chosen[i] {
            out.push(entry(place, h, w.idea));
            cells_used.push(h.cell);
        }
    }
    // The rest: what has no school, the best of each cell that is left.
    while out.len() < PER_PLACE {
        let st = Picks {
            out: &out,
            cells_used: &cells_used,
            held: &held,
            kept: &kept,
        };
        let Some(h) = best_of(place, &a.cells, &cell_sil, &st, &|_| true, &|_| true) else {
            break;
        };
        out.push(entry(place, h, ""));
        cells_used.push(h.cell);
        kept.push((Shape::of(&h.genome), Silhouette::of_plan(&h.genome)));
        held.push(h);
    }
    out.into_iter().zip(held).collect()
}

/// The fewest swarms a place keeps of what it had before its magic is put in
/// (a swarm is the cheapest way to fill a place, and `tests/bred_world.rs`
/// walks an awake swarm of each): none of them is given up for a magical kind
/// while a place has no more than this many.
pub const MIN_SWARMS: usize = 3;

/// **Put a place's magic in** (design section 3a): of the `keep` kinds the
/// place will have, about two fifths are magical, and of them about two
/// thirds are its own school, a quarter its neighbour's and the rest rare
/// ([`magic_quota`]). They take the places of the kinds that scored least --
/// never one a wanted cell asked for, and never a swarm below
/// [`MIN_SWARMS`] -- and are chosen from the magical archive, each class from
/// its own schools' bodies, under the same caps and the same near-copy
/// distance as any other kind, so the place's theme is what the search keeps
/// and the kinds that stand are the best of what is left.
fn with_magic<'a>(
    place: usize,
    a: &'a Archive,
    mut plain: Vec<(Entry, &'a Held)>,
    keep: usize,
) -> Vec<Entry> {
    plain.truncate(keep);
    let quota = magic_quota(keep);
    let all = quota.0 + quota.1 + quota.2;
    let pm = PLACES[place].magic;
    // The kinds that give up their place, the least first.
    let mut order: Vec<usize> = (0..plain.len())
        .filter(|&i| plain[i].0.want.is_empty())
        .collect();
    order.sort_by_key(|&i| (plain[i].1.score.total, plain[i].1.genome.fingerprint()));
    let swarm = |i: usize| plain[i].1.genome.mind.swarm.count > 0;
    let mut swarms = (0..plain.len()).filter(|&i| swarm(i)).count();
    let mut gone: Vec<usize> = Vec::new();
    for &i in &order {
        if gone.len() == all {
            break;
        }
        if swarm(i) {
            if swarms <= MIN_SWARMS {
                continue;
            }
            swarms -= 1;
        }
        gone.push(i);
    }
    let mut out: Vec<Entry> = Vec::new();
    let mut cells_used: Vec<Cell> = Vec::new();
    let mut kept: Vec<(Shape, Silhouette)> = Vec::new();
    let mut held: Vec<&Held> = Vec::new();
    for (i, (e, h)) in plain.iter().enumerate() {
        if !gone.contains(&i) {
            out.push(e.clone());
            cells_used.push(h.cell);
            kept.push((Shape::of(&h.genome), Silhouette::of_plan(&h.genome)));
            held.push(h);
        }
    }
    let magic_sil: Vec<Option<Silhouette>> = a
        .magic
        .iter()
        .map(|h| h.as_ref().map(|h| Silhouette::of_plan(&h.genome)))
        .collect();
    let each = |n: usize, set: super::habitat::SchoolSet| n.div_ceil(set.schools().count().max(1));
    let mut chosen_magic = Magical {
        place,
        slots: &a.magic,
        sils: &magic_sil,
        pm,
    };
    let mut taken = 0;
    for (kin, n, per) in [
        (Kin::Dominant, quota.0, usize::MAX),
        (Kin::Neighbour, quota.1, each(quota.1, pm.neighbour)),
        (Kin::Rare, quota.2, each(quota.2, pm.rare)),
    ] {
        taken += chosen_magic.fill(
            kin,
            n,
            per,
            (&mut out, &mut cells_used, &mut kept, &mut held),
        );
    }
    // A school the place names nowhere stands in for a rare one it could not
    // find, and its own makes up what is still wanted.
    if taken < all {
        taken += chosen_magic.fill(
            Kin::Stray,
            all - taken,
            1,
            (&mut out, &mut cells_used, &mut kept, &mut held),
        );
    }
    if taken < all {
        taken += chosen_magic.fill(
            Kin::Dominant,
            all - taken,
            usize::MAX,
            (&mut out, &mut cells_used, &mut kept, &mut held),
        );
    }
    // What magic could not fill, the kinds that gave up their place take back,
    // the best first.
    let mut back: Vec<usize> = gone.clone();
    back.reverse();
    for i in back.into_iter().take(gone.len().saturating_sub(taken)) {
        out.insert(i.min(out.len()), plain[i].0.clone());
    }
    out
}

/// How many kinds a place is planned to keep, for the shares of its magic:
/// half of [`habitat::MAX_KINDS`], which is what each of the two places keeps
/// when both find more than that.
pub const KINDS_PER_PLACE: usize = habitat::MAX_KINDS / 2;

/// **How many of a place's kinds are magical, and of those how many are the
/// dominant school, the neighbour school and rare**, from the three Oven
/// knobs (`breed_magic_share`, `breed_magic_dominant`,
/// `breed_magic_neighbour`) and the planned number of kinds. The rare are
/// what is left, and there is always one if there is any magic to share.
pub fn magic_quota(kinds: usize) -> (usize, usize, usize) {
    let round = |x: Fx| (x.add(fx(1, 2))).to_int().max(0) as usize;
    let m = round(Fx::from_int(kinds as i32).mul(crate::tuning::breed_magic_share()));
    let d = round(Fx::from_int(m as i32).mul(crate::tuning::breed_magic_dominant()));
    let k = round(Fx::from_int(m as i32).mul(crate::tuning::breed_magic_neighbour()));
    let d = d.min(m);
    let k = k.min(m - d);
    (d, k, m - d - k)
}

/// What the magical picks of a dozen are chosen from.
struct Magical<'a> {
    place: usize,
    slots: &'a [Option<Held>],
    sils: &'a [Option<Silhouette>],
    pm: habitat::PlaceMagic,
}

/// What a dozen has chosen so far.
type Chosen<'x, 'a> = (
    &'x mut Vec<Entry>,
    &'x mut Vec<Cell>,
    &'x mut Vec<(Shape, Silhouette)>,
    &'x mut Vec<&'a Held>,
);

impl<'a> Magical<'a> {
    /// Choose up to `n` magical kinds of one standing in the place, no school
    /// more than `per` of them, from the best bodies left. How many it chose.
    fn fill(&mut self, kin: Kin, n: usize, per: usize, chosen: Chosen<'_, 'a>) -> usize {
        let (out, cells_used, kept, held) = chosen;
        let mut taken = 0;
        while taken < n && out.len() < PER_PLACE {
            let worn: Vec<[Option<organ::Worn>; organ::MAX_INDICATORS]> = out
                .iter()
                .map(|e| organ::worn_by(&e.genome.organ.schools, &Parts::of(&e.genome)))
                .collect();
            let ok = |h: &Held| {
                self.pm.class_of(&h.genome) == Some(kin)
                    && out
                        .iter()
                        .filter(|e| e.genome.organ.primary() == h.genome.organ.primary())
                        .count()
                        < per
                    && !crowds(&worn, &h.genome)
            };
            let st = Picks {
                out,
                cells_used,
                held,
                kept,
            };
            let Some(h) = best_of(self.place, self.slots, self.sils, &st, &ok, &|_| true) else {
                break;
            };
            out.push(entry(self.place, h, ""));
            cells_used.push(h.cell);
            kept.push((Shape::of(&h.genome), Silhouette::of_plan(&h.genome)));
            held.push(h);
            taken += 1;
        }
        taken
    }
}

/// **The spread rule** (design section 12): whether a body would crowd a look
/// of a place, given what `worn` says the kinds already chosen wear. Of the
/// kinds that wear a school (counting this one) no look may be the chosen
/// look of more than the `breed_look_share`, nor be worn at all by more than
/// the `breed_look_wear`, of them, each rounded up ([`organ::look_cap`]).
/// The same rule is what `tests/generate.rs` holds the baked table to.
fn crowds(worn: &[[Option<organ::Worn>; organ::MAX_INDICATORS]], cand: &Genome) -> bool {
    let (share, wear) = (
        crate::tuning::breed_look_share(),
        crate::tuning::breed_look_wear(),
    );
    let mine = organ::worn_by(&cand.organ.schools, &Parts::of(cand));
    mine.iter().flatten().any(|(s, l, chosen)| {
        let of = |f: &dyn Fn(&organ::Worn) -> bool| {
            worn.iter().filter(|w| w.iter().flatten().any(f)).count()
        };
        let n = of(&|x| x.0 == *s) + 1;
        let chose = of(&|x| x.0 == *s && x.1 == *l && x.2) + *chosen as usize;
        let wearing = of(&|x| x.0 == *s && x.1 == *l) + 1;
        chose > organ::look_cap(n, share) || wearing > organ::look_cap(n, wear)
    })
}

/// What a dozen has chosen so far: for the filters the next pick is held to.
struct Picks<'a, 'b> {
    out: &'b [Entry],
    cells_used: &'b [Cell],
    held: &'b [&'a Held],
    kept: &'b [(Shape, Silhouette)],
}

/// **The best of what is left**, from one archive's slots: a cell not yet used,
/// under the caps of plan, haunt, swarm, armour, way of fighting, size and
/// way of feeding, and not a near-copy of what is kept, the most worth by
/// [`marginal`], that `ok` allows and that `late` -- the dear question, asked
/// only of a candidate that would be the pick -- does.
fn best_of<'a>(
    place: usize,
    slots: &'a [Option<Held>],
    sils: &[Option<Silhouette>],
    st: &Picks<'a, '_>,
    ok: &dyn Fn(&Held) -> bool,
    late: &dyn Fn(&Held) -> bool,
) -> Option<&'a Held> {
    let plan_full = |p: Plan| st.held.iter().filter(|h| h.plan == p).count() >= plan_cap(place, p);
    let mut best: Option<(Fx, &Held)> = None;
    for (j, h) in slots.iter().enumerate() {
        let (Some(h), Some(sil)) = (h, &sils[j]) else {
            continue;
        };
        if st.cells_used.contains(&h.cell)
            || plan_full(h.plan)
            || haunt_full(place, st.held, h)
            || swarms_full(st.held, h)
            || !habitat::room_to_fly(&h.genome, &PLACES[place])
            || !ok(h)
        {
            continue;
        }
        if armoured(&h.genome)
            && st.held.iter().filter(|k| armoured(&k.genome)).count() >= ARMOUR_CAP
        {
            continue;
        }
        let same_mode = st.out.iter().filter(|e| e.cell.mode == h.cell.mode).count();
        let same_band = st.out.iter().filter(|e| e.cell.band == h.cell.band).count();
        let same_feeding = st
            .out
            .iter()
            .filter(|e| e.cell.feeding == h.cell.feeding)
            .count();
        if same_mode >= of_forty(3) + wanted_of_mode(place, h.cell.mode)
            || same_band >= of_forty(4)
            || same_feeding >= of_forty(4)
        {
            continue;
        }
        let Some(w) = marginal(h, &Shape::of(&h.genome), sil, st.kept, KEEP_FLOOR) else {
            continue;
        };
        // The dear question last, and only of one that would be the pick.
        if better(w, h, &best) && late(h) {
            best = Some((w, h));
        }
    }
    best.map(|(_, h)| h)
}

/// How many of a place's wants fight in this mode: those are not counted
/// against the cap of three.
fn wanted_of_mode(place: usize, mode: habitat::Mode) -> usize {
    habitat::wants(place)
        .iter()
        .filter(|w: &&Want| w.mode == mode)
        .count()
}

fn entry(place: usize, h: &Held, want: &'static str) -> Entry {
    Entry {
        place,
        name: "",
        cell: h.cell,
        want,
        genome: h.genome,
        score: h.score,
        description: describe(&h.genome),
    }
}

/// The two hand-written creatures, as the vocabulary has them, scored in
/// the Underfall where they live.
pub fn stand_ins() -> Vec<Entry> {
    [
        ("Lakestilts (stand-in)", &LAKESTILT),
        ("Brackenmaw (stand-in)", &BRACKENMAW),
    ]
    .iter()
    .map(|(name, g)| {
        let j = habitat::judge(g).expect("a stand-in fits the builder's caps");
        Entry {
            place: 0,
            name,
            cell: j.cell,
            want: "",
            genome: **g,
            score: j.in_place(g, &PLACES[0]),
            description: describe(g),
        }
    })
    .collect()
}

// ---------------------------------------------------------------------------
// A line of words for a genome
// ---------------------------------------------------------------------------

/// A one-line plain description generated from the genes: size, what it
/// senses by, its body, its organs, what it does. For example `small, blind,
/// feels the floor, clings to the roof, drops on prey`.
pub fn describe(g: &Genome) -> String {
    let mut w: Vec<String> = Vec::new();
    let s = &g.mind.senses;
    let band = habitat::Band::of(g).name();
    if g.mind.swarm.count > 0 {
        w.push(format!("{band}, a swarm of {}", g.mind.swarm.count));
    } else {
        w.push(band.to_string());
    }
    // How it senses.
    let mut sense: Vec<&str> = Vec::new();
    match (s.eyes, s.dark) {
        (Eyes::None, _) => sense.push("blind"),
        (Eyes::Poor, true) => sense.push("dim-eyed, sees in the dark"),
        (Eyes::Poor, false) => sense.push("short-sighted"),
        (Eyes::Sharp, true) => sense.push("sees in the dark"),
        (Eyes::Sharp, false) => sense.push("sharp-eyed"),
        (Eyes::Perfect, _) => {}
    }
    if s.motion {
        sense.push("sees only what moves");
    }
    if s.vibration {
        sense.push("feels the floor");
    }
    if s.hearing {
        sense.push("hears you move");
    }
    if s.smell {
        sense.push("follows scent");
    }
    w.extend(sense.iter().map(|x| x.to_string()));
    // Its body.
    let caps = super::plan::assess(g).caps;
    let sh = Shape::of(g);
    if g.form.trunk > 0 {
        w.push(format!("{} legged segments", g.form.trunk));
    } else if !sh.limbless && !g.form.ball {
        let legs = match g.grounded_pairs() {
            0 | 1 => "two-legged",
            2 => "four-legged",
            3 => "six-legged",
            _ => "eight-legged",
        };
        w.push(legs.to_string());
    }
    if !sh.limbless {
        if sh.tall <= fx(9, 20) && sh.wide >= sh.tall {
            w.push("low and flat".to_string());
        } else if sh.wide >= fx(2, 5) {
            w.push("broad".to_string());
        } else if sh.leg >= fx(3, 5) {
            w.push("long-legged".to_string());
        }
    }
    if g.form.neck > 0 {
        w.push("head high on a long neck".to_string());
    } else if sh.neck >= fx(1, 5) {
        w.push("long-necked".to_string());
    }
    match g.form.lean {
        super::Lean::Up => w.push("leans back, front high".to_string()),
        super::Lean::Down => w.push("hunched, rear high".to_string()),
        super::Lean::Off => {}
    }
    if g.minors.back == super::Back::Sail {
        w.push("a sail on its back".to_string());
    }
    if g.minors.crown == super::Crown::Frill {
        w.push("a frill behind the head".to_string());
    }
    if sh.tail >= fx(1, 5) {
        w.push(
            match sh.tail_tip {
                1 => "club tail",
                2 => "blade tail",
                3 => "stinging tail",
                _ => "long tail",
            }
            .to_string(),
        );
    }
    for (tip, word) in [
        (Tip::Fin, "finned"),
        (Tip::Sucker, "sucker feet"),
        (Tip::Hook, "hooked feet"),
        (Tip::Talon, "talons"),
        (Tip::Hoof, "hooves"),
    ] {
        if g.limbs.iter().flatten().any(|p| p.tip == tip) {
            w.push(word.to_string());
        }
    }
    if g.stance == super::Stance::Limbless {
        w.push(if g.form.burrow == super::Burrow::Always {
            "tunnels".to_string()
        } else {
            "limbless".to_string()
        });
    }
    match g.form.medium {
        Medium::Water => w.push("lives in the water".to_string()),
        Medium::Both => w.push("swims and wades".to_string()),
        Medium::Land => {}
    }
    if caps.clings {
        let hooks = g.limbs.iter().flatten().any(|p| p.tip == Tip::Hook);
        w.push(if hooks {
            "hangs by hooks from walls and roof".to_string()
        } else {
            "clings to walls and roof".to_string()
        });
    }
    if caps.burrows && g.stance != super::Stance::Limbless {
        w.push("burrows".to_string());
    }
    if g.form.ball {
        w.push("rolls into a ball".to_string());
    }
    if caps.flies {
        w.push("flies".to_string());
    }
    if matches!(g.minors.hide, super::Hide::Shell | super::Hide::Plates) {
        w.push("armoured".to_string());
    }
    // Its organs.
    if g.mind.lure {
        w.push("dangles a light".to_string());
    } else if g.organ.glows() {
        w.push("glows".to_string());
    }
    if g.organ.spit {
        w.push("spits".to_string());
    }
    if g.organ.primary() != School::None {
        w.push(format!("{} magic", g.organ.primary().name()));
        if g.organ.accent() != School::None {
            w.push(format!("with a touch of {}", g.organ.accent().name()));
        }
    }
    // What it does.
    if g.mind.ambush && !g.mind.lure {
        w.push(if caps.clings {
            "drops on prey".to_string()
        } else {
            "lies in wait".to_string()
        });
    }
    if g.mind.den > Fx::ZERO {
        w.push("guards a den".to_string());
    }
    if g.mind.scavenger {
        w.push("eats the fallen".to_string());
    }
    if g.mind.shy {
        w.push("shuns light".to_string());
    }
    if g.mind.curious {
        w.push("drawn to light".to_string());
    }
    match g.mind.fear {
        Fear::Fight => {}
        Fear::Flee => w.push("runs from the large".to_string()),
        Fear::Flock => w.push("bolts with its herd".to_string()),
    }
    w.join(", ")
}

// ---------------------------------------------------------------------------
// The baked table
// ---------------------------------------------------------------------------

/// A baked creature: one row of [`super::bred::TABLE`].
#[derive(Clone, Copy, Debug)]
pub struct Bred {
    /// The index in [`PLACES`].
    pub place: u8,
    /// A name for a stand-in; empty for a bred creature.
    pub name: &'static str,
    pub cell: Cell,
    /// The idea of the wanted cell it fills; empty if it is one of the best
    /// of the rest.
    pub want: &'static str,
    pub genome: Genome,
    /// The score, as raw 16.16 bits.
    pub fit: i32,
    pub plausible: i32,
    pub reads: i32,
    pub total: i32,
    pub description: &'static str,
}

impl Bred {
    pub fn score(&self) -> Score {
        Score {
            fit: Fx::from_raw(self.fit),
            plausible: Fx::from_raw(self.plausible),
            reads: Fx::from_raw(self.reads),
            total: Fx::from_raw(self.total),
        }
    }
}

/// A fixed-point value as a decimal, by integer arithmetic.
pub fn decimal(x: Fx, places: u32) -> String {
    let scale = 10i64.pow(places);
    let raw = x.raw() as i64;
    let scaled = (raw.abs() * scale + (1 << 15)) >> 16;
    let sign = if raw < 0 && scaled != 0 { "-" } else { "" };
    if places == 0 {
        return format!("{sign}{scaled}");
    }
    format!(
        "{sign}{}.{:0width$}",
        scaled / scale,
        scaled % scale,
        width = places as usize
    )
}

fn raw(x: Fx) -> String {
    format!("Fx::from_raw({})", x.raw())
}

fn limb(p: &Option<super::LimbPair>) -> String {
    match p {
        None => "None".to_string(),
        Some(p) => format!(
            "Some(LimbPair {{ role: Role::{:?}, build: Build::{:?}, tip: Tip::{:?}, length: {}, girth: {} }})",
            p.role,
            p.build,
            p.tip,
            raw(p.length),
            raw(p.girth)
        ),
    }
}

/// A genome as the Rust that builds it.
pub fn source(g: &Genome, pad: &str) -> String {
    let m = &g.mind;
    let s = &g.sliders;
    let mut o = String::new();
    let mut line = |t: String| {
        o.push_str(pad);
        o.push_str(&t);
        o.push('\n');
    };
    line("Genome {".to_string());
    line(format!(
        "    stance: Stance::{:?}, head: HeadKind::{:?},",
        g.stance, g.head
    ));
    line(format!(
        "    segments: Segments {{ thorax: {}, abdomen: {}, tail: Tail::{:?} }},",
        g.segments.thorax, g.segments.abdomen, g.segments.tail
    ));
    line("    limbs: [".to_string());
    for p in g.limbs.iter() {
        line(format!("        {},", limb(p)));
    }
    line("    ],".to_string());
    line(format!(
        "    minors: Minors {{ jaw: Jaw::{:?}, crown: Crown::{:?}, tail_tip: TailTip::{:?}, hide: Hide::{:?}, back: Back::{:?} }},",
        g.minors.jaw, g.minors.crown, g.minors.tail_tip, g.minors.hide, g.minors.back
    ));
    line(format!(
        "    sliders: Sliders {{ size: {}, mass: {}, pitch: {}, speed: {}, reaction: {}, aggression: {}, tempo: {}, guard: {} }},",
        raw(s.size),
        raw(s.mass),
        raw(s.pitch),
        raw(s.speed),
        raw(s.reaction),
        raw(s.aggression),
        raw(s.tempo),
        raw(s.guard)
    ));
    line(format!(
        "    form: Form {{ trunk: {}, burrow: Burrow::{:?}, medium: Medium::{:?}, ball: {}, neck: {}, lean: Lean::{:?} }},",
        g.form.trunk, g.form.burrow, g.form.medium, g.form.ball, g.form.neck, g.form.lean
    ));
    line(format!(
        "    mind: Mind {{ senses: Senses {{ eyes: Eyes::{:?}, dark: {}, motion: {}, hearing: {}, vibration: {}, smell: {} }}, ambush: {}, fear: Fear::{:?}, den: {}, scavenger: {}, shy: {}, swarm: Swarm {{ count: {}, spread: {} }}, curious: {}, lure: {} }},",
        m.senses.eyes,
        m.senses.dark,
        m.senses.motion,
        m.senses.hearing,
        m.senses.vibration,
        m.senses.smell,
        m.ambush,
        m.fear,
        raw(m.den),
        m.scavenger,
        m.shy,
        m.swarm.count,
        raw(m.swarm.spread),
        m.curious,
        m.lure
    ));
    let sc = &g.organ.schools;
    let schools = if *sc == super::Schools::NONE {
        "Schools::NONE".to_string()
    } else {
        let second = if sc.second == organ::SECOND_DERIVED {
            String::new()
        } else {
            format!(".with_second({})", sc.second)
        };
        format!(
            "Schools::new(super::School::{:?}, super::School::{:?}, {}, {}){}",
            sc.primary,
            sc.accent,
            sc.look_of(sc.primary),
            sc.look_of(sc.accent),
            second
        )
    };
    line(format!(
        "    organ: Organ {{ glow: {}, spit: {}, magic: Magic::{:?}, schools: {} }},",
        raw(g.organ.glow),
        g.organ.spit,
        g.organ.magic,
        schools
    ));
    line(menace_line(&g.menace));
    line("}".to_string());
    o
}

/// The menace gene as the Rust that builds it: `Menace::NONE` for every row of
/// the table, so the baked file says only what it said.
fn menace_line(m: &super::Menace) -> String {
    if *m == super::Menace::NONE {
        return "    menace: Menace::NONE,".to_string();
    }
    format!(
        "    menace: Menace {{ narrow: {}, hump: {}, carry: {}, long_head: {}, jaw: {}, horns: {}, horn_len: {}, horn_rise: {}, horn_out: {}, tusks: {}, tusk_curve: {}, spines: {}, spine_height: {}, beak: {}, flesh: {} }},",
        m.narrow,
        m.hump,
        m.carry,
        m.long_head,
        m.jaw,
        m.horns,
        m.horn_len,
        m.horn_rise,
        m.horn_out,
        m.tusks,
        m.tusk_curve,
        m.spines,
        m.spine_height,
        m.beak,
        m.flesh
    )
}

/// The text of `src/breed/bred.rs`, which is all the table says. The
/// `generate` bin writes it and `tests/generate.rs` compares the committed
/// file with it.
pub fn emit(out: &Output) -> String {
    let mut t = String::new();
    t.push_str(
        "//! Baked creatures: the generator's best of each kind, for each place. GENERATED -- do not edit by hand.\n\
//!\n\
//! Written by `cargo run --release -p sim --bin generate`, which runs the search\n\
//! (`breed::search`, seed and rounds in `search::CONFIG`) and scores each creature\n\
//! with `breed::habitat`. `tests/generate.rs` fails if this is not what it writes.\n\
//! Each row's score is raw 16.16 bits, with the decimal in the comment.\n\
//!\n\
//! The place is an index into `habitat::PLACES` (0 the Underfall, 1 the Great Wood).\n\n\
use super::habitat::{Band, Cell, Feeding, Mode};\n\
use super::search::Bred;\n\
use super::{\n\
\x20\x20\x20\x20Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,\n\
\x20\x20\x20\x20Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,\n\
\x20\x20\x20\x20Swarm, Tail, TailTip, Tip,\n\
};\n\
use crate::fixed::Fx;\n\n\
#[rustfmt::skip]\n\
pub const TABLE: &[Bred] = &[\n",
    );
    for e in &out.entries {
        t.push_str(&format!(
            "    // {} | {} | {} | fit {} plausible {} reads {} total {}\n",
            PLACES[e.place].name,
            if e.name.is_empty() {
                e.cell.name()
            } else {
                format!("{} ({})", e.name, e.cell.name())
            },
            e.description,
            decimal(e.score.fit, 3),
            decimal(e.score.plausible, 3),
            decimal(e.score.reads, 3),
            decimal(e.score.total, 3)
        ));
        t.push_str("    Bred {\n");
        t.push_str(&format!("        place: {},\n", e.place));
        t.push_str(&format!("        name: {:?},\n", e.name));
        t.push_str(&format!(
            "        cell: Cell {{ band: Band::{:?}, feeding: Feeding::{:?}, mode: Mode::{:?} }},\n",
            e.cell.band, e.cell.feeding, e.cell.mode
        ));
        t.push_str(&format!("        want: {:?},\n", e.want));
        t.push_str("        genome:\n");
        t.push_str(source(&e.genome, "            ").trim_end_matches('\n'));
        t.push_str(",\n");
        t.push_str(&format!(
            "        fit: {}, plausible: {}, reads: {}, total: {},\n",
            e.score.fit.raw(),
            e.score.plausible.raw(),
            e.score.reads.raw(),
            e.score.total.raw()
        ));
        t.push_str(&format!("        description: {:?},\n", e.description));
        t.push_str("    },\n");
    }
    t.push_str("];\n");
    t
}
