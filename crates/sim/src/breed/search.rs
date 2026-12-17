//! **The search**: the best creature of each kind, for each place, found by
//! breeding (generator first proof, `docs/world/creatures/generator/first-proof.md`).
//!
//! It is the quality-diversity search of the cheapest kind, an archive with
//! one slot per cell of the grid ([`super::habitat::Cell`]), and a stream of
//! candidates bred from what the archive holds:
//!
//! 1. Start from the cast and the forms', minds' and organs' examples
//!    ([`archetypes::EXAMPLES`]), each judged and offered to every archive.
//! 2. Take a parent from the seeds or from an archive, and make a child by
//!    one of four operators: **mutation** (with the form, mind and organ
//!    rates turned on, [`RATES`]), **crossing** with a partner
//!    ([`cross::breed`]), **a new size** (size is a slider that moves
//!    slowly, and a size band is a jump), or **a transplant** of a whole
//!    form, mind or organ from an example.
//! 3. [`plan::repair`] the child (again: the crossings already did), reject it if
//!    it overflows the builder's caps ([`super::build::budget`]), judge it
//!    ([`habitat::judge`]) and offer it to each place's archive, where it
//!    takes its cell if it scores better there than what is in it.
//! 4. After a fixed number of rounds, take each place's dozen: first the
//!    cells the place is asked to fill ([`habitat::wants`]), then the best of
//!    the rest, no more than three of one way of fighting beyond those asked for,
//!    four of one size, four of one way of feeding.
//!
//! **It is deterministic**: one seed, [`Rng`], integer arithmetic, no hash
//! iteration; the same command gives the same table on every machine.
//!
//! Offline only: it allocates (the archive, the description's strings). It
//! is never run in a frame; the game reads the baked table ([`super::bred`]).

use super::archetypes::{BRACKENMAW, CAST, EXAMPLES, LAKESTILT};
use super::cross::{self, Rates};
use super::habitat::{self, Cell, DOZEN, Judged, PLACES, Score, Want};
use super::organ::Magic;
use super::{Eyes, Fear, Genome, Medium, Rng, Slider, Tip, fx};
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
    cells: Vec<Option<Held>>,
    wants: Vec<Option<Held>>,
    /// Genomes that hold a slot, for choosing parents from.
    parents: Vec<Genome>,
}

impl Archive {
    fn new(place: usize) -> Archive {
        Archive {
            place,
            cells: vec![None; habitat::CELLS],
            wants: vec![None; habitat::wants(place).len()],
            parents: Vec::new(),
        }
    }

    /// Whether a genome that fits this place as `fit` and is as plausible as
    /// `plausible`, in this cell, could take a slot if it read perfectly:
    /// the test that spares a search the milliseconds of measuring one that
    /// could not.
    fn could_take(&self, g: &Genome, cell: Cell, fit: Fx, plausible: Fx) -> bool {
        let ceiling = habitat::ceiling(fit, plausible);
        if self.cells[cell.index()]
            .as_ref()
            .is_none_or(|old| ceiling > old.score.total)
        {
            return true;
        }
        habitat::wants(self.place).iter().enumerate().any(|(i, w)| {
            w.matches(g, cell)
                && self.wants[i]
                    .as_ref()
                    .is_none_or(|old| ceiling > old.score.total)
        })
    }

    /// Offer a genome: it takes its cell, and each wanted slot it fits, when
    /// it is better than what is there. Whether it took any.
    fn offer(&mut self, g: &Genome, j: &Judged) -> bool {
        let h = Held {
            genome: *g,
            score: j.in_place(g, &PLACES[self.place]),
            cell: j.cell,
        };
        let mut took = false;
        let slot = &mut self.cells[j.cell.index()];
        if slot.as_ref().is_none_or(|old| h.beats(old)) {
            *slot = Some(h);
            took = true;
        }
        for (i, w) in habitat::wants(self.place).iter().enumerate() {
            if w.matches(g, j.cell) {
                let slot = &mut self.wants[i];
                if slot.as_ref().is_none_or(|old| h.beats(old)) {
                    *slot = Some(h);
                    took = true;
                }
            }
        }
        if took {
            self.parents.push(*g);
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

fn pick<'a>(rng: &mut Rng, seeds: &'a [Genome], archive: &'a Archive) -> &'a Genome {
    if archive.parents.is_empty() || rng.below(10) < 3 {
        &seeds[rng.below(seeds.len())]
    } else {
        &archive.parents[rng.below(archive.parents.len())]
    }
}

/// A child of a parent, by one of the four operators.
fn child(rng: &mut Rng, seeds: &[Genome], archives: &[Archive; 2]) -> Genome {
    let which = rng.below(2);
    let a = *pick(rng, seeds, &archives[which]);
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
            let b = *pick(rng, seeds, &archives[which]);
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

/// Run the search.
pub fn run(cfg: &Config) -> Output {
    let mut rng = Rng::new(cfg.seed);
    let seeds = seeds();
    let mut archives = [Archive::new(0), Archive::new(1)];
    let mut seen: HashSet<u64> = HashSet::new();
    let mut stats = Stats::default();

    let mut consider = |g: &Genome, archives: &mut [Archive; 2], stats: &mut Stats| {
        stats.candidates += 1;
        if !seen.insert(g.fingerprint()) {
            stats.duplicates += 1;
            return;
        }
        let (cell, plausible) = habitat::glance(g);
        let wanted = archives
            .iter()
            .any(|a| a.could_take(g, cell, habitat::fit(g, &PLACES[a.place]), plausible));
        if !wanted {
            stats.spared += 1;
            return;
        }
        match habitat::measure(g) {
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
    };
    for g in &seeds {
        consider(g, &mut archives, &mut stats);
    }
    for _ in 0..cfg.rounds {
        let g = child(&mut rng, &seeds, &archives);
        consider(&g, &mut archives, &mut stats);
    }

    let mut entries = Vec::new();
    for (p, a) in archives.iter().enumerate() {
        stats.filled[p] = a.cells.iter().flatten().count();
        stats.wanted[p] = a.wants.iter().flatten().count();
        entries.extend(dozen(p, a));
    }
    entries.extend(stand_ins());
    Output { entries, stats }
}

/// A place's dozen: the wanted cells it filled, then the best of the rest.
fn dozen(place: usize, a: &Archive) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::new();
    let mut cells_used: Vec<Cell> = Vec::new();
    for (i, w) in habitat::wants(place).iter().enumerate() {
        if let Some(h) = &a.wants[i] {
            out.push(entry(place, h, w.idea));
            cells_used.push(h.cell);
        }
    }
    let mut rest: Vec<&Held> = a
        .cells
        .iter()
        .flatten()
        .filter(|h| !cells_used.contains(&h.cell))
        .collect();
    rest.sort_by(|x, y| {
        (y.score.total, x.genome.fingerprint()).cmp(&(x.score.total, y.genome.fingerprint()))
    });
    for h in rest {
        if out.len() >= DOZEN {
            break;
        }
        let same_mode = out.iter().filter(|e| e.cell.mode == h.cell.mode).count();
        let same_band = out.iter().filter(|e| e.cell.band == h.cell.band).count();
        let same_feeding = out
            .iter()
            .filter(|e| e.cell.feeding == h.cell.feeding)
            .count();
        if same_mode >= 3 + wanted_of_mode(place, h.cell.mode)
            || same_band >= 4
            || same_feeding >= 4
        {
            continue;
        }
        out.push(entry(place, h, ""));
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
    if g.form.trunk > 0 {
        w.push(format!("{} legged segments", g.form.trunk));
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
    if g.organ.magic != Magic::None {
        w.push(format!("{} magic", magic_word(g.organ.magic)));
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

fn magic_word(m: Magic) -> &'static str {
    match m {
        Magic::None => "no",
        Magic::Stone => "stone",
        Magic::Air => "air",
        Magic::Fire => "fire",
        Magic::Blood => "blood",
        Magic::Shadow => "shadow",
        Magic::Light => "light",
        Magic::Dark => "dark",
    }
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
        "    form: Form {{ trunk: {}, burrow: Burrow::{:?}, medium: Medium::{:?}, ball: {} }},",
        g.form.trunk, g.form.burrow, g.form.medium, g.form.ball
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
    line(format!(
        "    organ: Organ {{ glow: {}, spit: {}, magic: Magic::{:?} }},",
        raw(g.organ.glow),
        g.organ.spit,
        g.organ.magic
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
\x20\x20\x20\x20Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, LimbPair, Magic,\n\
\x20\x20\x20\x20Medium, Mind, Minors, Organ, Role, Segments, Senses, Sliders, Stance, Swarm, Tail, TailTip,\n\
\x20\x20\x20\x20Tip,\n\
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
