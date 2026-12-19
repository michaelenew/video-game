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
use super::habitat::{self, Cell, Judged, PER_PLACE, PLACES, Score, Want};
use super::organ::School;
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

struct Archive {
    place: usize,
    /// One slot per cell **and body plan** ([`Plan`]): the best trunk, the best
    /// limbless body and the best quadruped of a cell are each kept, so the
    /// quadrupeds that score a little higher do not crowd the others out.
    cells: Vec<Option<Held>>,
    /// The same for each cell the place is asked to fill.
    wants: Vec<Option<Held>>,
    /// Genomes that hold a slot, for choosing parents from, by plan.
    parents: [Vec<Genome>; PLANS],
}

impl Archive {
    fn new(place: usize) -> Archive {
        Archive {
            place,
            cells: vec![None; habitat::CELLS * PLANS],
            wants: vec![None; habitat::wants(place).len() * PLANS],
            parents: Default::default(),
        }
    }

    /// Whether a genome that fits this place as `fit` and is as plausible as
    /// `plausible`, in this cell and plan, could take a slot if it read
    /// perfectly: the test that spares a search the milliseconds of
    /// measuring one that could not.
    fn could_take(&self, g: &Genome, cell: Cell, plan: Plan, fit: Fx, plausible: Fx) -> bool {
        let ceiling = habitat::ceiling(fit, plausible);
        // Round 3: a creature that cannot reach the floor of a dozen's rest
        // ([`KEEP_FLOOR`]) holds a slot for nothing, and one that cannot reach
        // an asked-for cell's ([`WANT_FLOOR`]) for even less.
        if ceiling >= KEEP_FLOOR
            && self.cells[cell.index() * PLANS + plan.index()]
                .as_ref()
                .is_none_or(|old| ceiling > old.score.total)
        {
            return true;
        }
        if ceiling < WANT_FLOOR {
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
        let slot = &mut self.cells[j.cell.index() * PLANS + plan.index()];
        if slot.as_ref().is_none_or(|old| h.beats(old)) {
            *slot = Some(h);
            took = true;
        }
        for (i, w) in habitat::wants(self.place).iter().enumerate() {
            if w.matches(g, j.cell) {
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

/// A child of a parent, by one of the four operators.
fn child(rng: &mut Rng, seeds: &[Genome], weights: &[u32], archives: &[Archive; 2]) -> Genome {
    let which = rng.below(2);
    let a = *pick(rng, seeds, weights, &archives[which]);
    let mut g = match rng.below(100) {
        0..35 => {
            let mut g = a;
            for _ in 0..1 + rng.below(3) {
                g = cross::mutate(&g, &RATES, rng).genome;
            }
            g
        }
        35..70 => {
            let which = rng.below(2);
            let b = *pick(rng, seeds, weights, &archives[which]);
            cross::breed(&a, &b, &RATES, rng).genome
        }
        70..85 => {
            let mut g = a;
            // A new size: the slider moves a third of a step a generation,
            // and a band of the grid is a jump.
            g.sliders.set(Slider::Size, rng.unit().mul(fx(7, 10)));
            cross::mutate(&g, &RATES, rng).genome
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
            cross::mutate(&g, &RATES, rng).genome
        }
    };
    super::plan::repair(&mut g);
    g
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
            .map(|_| child(&mut rng, &seeds, &weights, &archives))
            .collect();
        batch_of(&batch, &mut archives, &mut stats);
        left -= n;
    }

    let mut dozens: Vec<Vec<Entry>> = Vec::new();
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
    for (p, mut out) in dozens.into_iter().enumerate() {
        out.truncate(keep[p]);
        stats.kept[p] = out.len();
        stats.wanted[p] = out.iter().filter(|e| !e.want.is_empty()).count();
        entries.extend(out);
    }
    entries.extend(stand_ins());
    Output { entries, stats }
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
fn dozen(place: usize, a: &Archive) -> Vec<Entry> {
    let wants = habitat::wants(place);
    // What each candidate looks like, built once: a body each.
    let silhouettes = |held: &[Option<Held>]| -> Vec<Option<Silhouette>> {
        held.iter()
            .map(|h| h.as_ref().map(|h| Silhouette::of(&h.genome)))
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
        kept.push((Shape::of(&h.genome), Silhouette::of(&h.genome)));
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
    while out.len() < PER_PLACE {
        let mut best: Option<(Fx, &Held)> = None;
        for (j, h) in a.cells.iter().enumerate() {
            let (Some(h), Some(sil)) = (h, &cell_sil[j]) else {
                continue;
            };
            if cells_used.contains(&h.cell)
                || plan_full(&held, h.plan)
                || haunt_full(place, &held, h)
                || swarms_full(&held, h)
                || !habitat::room_to_fly(&h.genome, &PLACES[place])
            {
                continue;
            }
            if armoured(&h.genome)
                && held.iter().filter(|k| armoured(&k.genome)).count() >= ARMOUR_CAP
            {
                continue;
            }
            let same_mode = out.iter().filter(|e| e.cell.mode == h.cell.mode).count();
            let same_band = out.iter().filter(|e| e.cell.band == h.cell.band).count();
            let same_feeding = out
                .iter()
                .filter(|e| e.cell.feeding == h.cell.feeding)
                .count();
            if same_mode >= of_forty(3) + wanted_of_mode(place, h.cell.mode)
                || same_band >= of_forty(4)
                || same_feeding >= of_forty(4)
            {
                continue;
            }
            let Some(w) = marginal(h, &Shape::of(&h.genome), sil, &kept, KEEP_FLOOR) else {
                continue;
            };
            if better(w, h, &best) {
                best = Some((w, h));
            }
        }
        let Some((_, h)) = best else {
            break;
        };
        out.push(entry(place, h, ""));
        cells_used.push(h.cell);
        kept.push((Shape::of(&h.genome), Silhouette::of(&h.genome)));
        held.push(h);
    }
    out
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
        format!(
            "Schools::new(super::School::{:?}, super::School::{:?}, {}, {})",
            sc.primary,
            sc.accent,
            sc.look_of(sc.primary),
            sc.look_of(sc.accent)
        )
    };
    line(format!(
        "    organ: Organ {{ glow: {}, spit: {}, magic: Magic::{:?}, schools: {} }},",
        raw(g.organ.glow),
        g.organ.spit,
        g.organ.magic,
        schools
    ));
    line("}".to_string());
    o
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
\x20\x20\x20\x20Magic, Medium, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance, Swarm,\n\
\x20\x20\x20\x20Tail, TailTip, Tip,\n\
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
