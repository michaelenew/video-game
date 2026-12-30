//! **The ecology run, whole**: both places' models and placements, and the
//! text of the baked file ([`super::ecology_baked`]) that the `ecology` bin
//! writes and `tests/ecology.rs` demands the committed file is.
//!
//! Offline: it allocates, builds a world to read the ground, and takes a few
//! seconds.

use super::Genome;
use super::bred::TABLE;
use super::ecology::{Model, PLAN, Plan, Report};
use super::ecology_place::{Ground, Placement, place};
use super::search::source;
use super::world::{ALL, KINDS};

/// Everything one run makes.
pub struct Baked {
    pub reports: [Report; 2],
    pub placements: [Vec<Placement>; 2],
    pub grounds: [Ground; 2],
}

/// The rows of a place, in table order.
pub fn rows_of(place: usize) -> std::ops::Range<usize> {
    if place == 0 { 0..KINDS } else { KINDS..ALL }
}

/// Run the ecology of both places.
pub fn run_all(plan: &Plan) -> Baked {
    let run = |p: usize| {
        let rows: Vec<(usize, Genome)> = rows_of(p).map(|r| (r, TABLE[r].genome)).collect();
        Model::new(p, &rows).run(plan)
    };
    let (a, b) = (run(0), run(1));
    let grounds = [Ground::underfall(), Ground::wood()];
    let placements = [place(&a, &grounds[0]), place(&b, &grounds[1])];
    Baked {
        reports: [a, b],
        placements,
        grounds,
    }
}

/// The committed run.
pub fn committed() -> Baked {
    run_all(&PLAN)
}

/// The text of `src/breed/ecology_baked.rs`.
pub fn emit(b: &Baked) -> String {
    let mut t = String::new();
    t.push_str(
        "//! The ecology run's baked result: where each kind dens and feeds, and how many there are. GENERATED -- do not edit by hand.\n\
//!\n\
//! Written by `cargo run --release -p sim --bin ecology`, which runs `breed::ecology` (the\n\
//! web, the head counts, the die-offs and the mutants that replace them; seed, seasons and\n\
//! cap in `ecology::PLAN`) and places each kind with `breed::ecology_place`. `homes::home`\n\
//! reads [`PLACED`]; `tests/ecology.rs` fails if this is not what the bin writes.\n\
//! The report is `docs/world/creatures/generator/ecology.md`.\n\
//!\n\
//! Positions are metres of the place's own map (the Underfall's, the valley's for the Wood).\n\n\
use super::{\n\
\x20\x20\x20\x20Back, Build, Burrow, Crown, Eyes, Fear, Form, Genome, HeadKind, Hide, Jaw, Lean, LimbPair,\n\
\x20\x20\x20\x20Magic, Medium, Menace, Mind, Minors, Organ, Role, Schools, Segments, Senses, Sliders, Stance,\n\
\x20\x20\x20\x20Swarm, Tail, TailTip, Tip,\n\
};\n\
use crate::fixed::Fx;\n\n\
/// One baked kind: a row of `bred::TABLE`.\n\
#[derive(Clone, Copy, Debug)]\n\
pub struct Placed {\n\
\x20\x20\x20\x20/// Whether the kind is in the web at the end of the run. A kind that died out keeps its row and\n\
\x20\x20\x20\x20/// its place as a relict.\n\
\x20\x20\x20\x20pub lives: bool,\n\
\x20\x20\x20\x20/// How many there are once the web has settled: heads, a swarm kind counting its members.\n\
\x20\x20\x20\x20pub count: u32,\n\
\x20\x20\x20\x20/// Where it dens: the home the pool wakes it at.\n\
\x20\x20\x20\x20pub home: (i32, i32),\n\
\x20\x20\x20\x20/// Where it feeds, and how far its ground reaches.\n\
\x20\x20\x20\x20pub feed: (i32, i32),\n\
\x20\x20\x20\x20pub radius: i32,\n\
\x20\x20\x20\x20/// The season it died out, nought if it did not.\n\
\x20\x20\x20\x20pub died: u16,\n\
\x20\x20\x20\x20pub cause: &'static str,\n\
}\n\n\
/// A mutant that took a dead kind's place in the web. **Not in the game's table**: the pool\n\
/// wakes rows of `bred::TABLE` and this is not one; it is here so the web it refilled can be\n\
/// read, placed and, later, bred into a row.\n\
#[derive(Clone, Copy, Debug)]\n\
pub struct Mutant {\n\
\x20\x20\x20\x20pub place: u8,\n\
\x20\x20\x20\x20/// The row it replaced.\n\
\x20\x20\x20\x20pub replaces: u8,\n\
\x20\x20\x20\x20/// The season it came in.\n\
\x20\x20\x20\x20pub season: u16,\n\
\x20\x20\x20\x20/// Its parent: a row of the table, or the index of an earlier mutant of this place.\n\
\x20\x20\x20\x20pub parent_row: Option<u8>,\n\
\x20\x20\x20\x20pub parent_mutant: Option<u8>,\n\
\x20\x20\x20\x20pub how: &'static str,\n\
\x20\x20\x20\x20pub score: i32,\n\
\x20\x20\x20\x20pub lives: bool,\n\
\x20\x20\x20\x20pub count: u32,\n\
\x20\x20\x20\x20pub home: (i32, i32),\n\
\x20\x20\x20\x20pub feed: (i32, i32),\n\
\x20\x20\x20\x20pub radius: i32,\n\
\x20\x20\x20\x20pub genome: Genome,\n\
}\n\n",
    );
    t.push_str("#[rustfmt::skip]\npub const PLACED: &[Placed] = &[\n");
    for p in 0..2 {
        let rep = &b.reports[p];
        let m = &rep.model;
        for row in rows_of(p) {
            let i = row - rows_of(p).start;
            let pl = &b.placements[p][i];
            let (died, cause) = match &m.members[i].died {
                Some((s, c)) if !rep.lives(i) => (*s, m.cause_words(c)),
                // A kind that died out and came back is not a thing here.
                _ => (0, String::new()),
            };
            t.push_str(&format!(
                "    // {} | {} | settled {} | feeds: {} | dens: {}\n",
                m.name(i),
                if rep.lives(i) { "kept" } else { "died out" },
                rep.settled(i),
                pl.feeds_on,
                pl.dens_at
            ));
            t.push_str(&format!(
                "    Placed {{ lives: {}, count: {}, home: ({}, {}), feed: ({}, {}), radius: {}, died: {}, cause: {:?} }},\n",
                rep.lives(i),
                rep.settled(i),
                pl.den.0,
                pl.den.1,
                pl.feed.0,
                pl.feed.1,
                pl.radius,
                died,
                cause
            ));
        }
    }
    t.push_str("];\n\n#[rustfmt::skip]\npub const MUTANTS: &[Mutant] = &[\n");
    for p in 0..2 {
        let rep = &b.reports[p];
        let m = &rep.model;
        let first = rows_of(p).len();
        for (n, r) in rep.replacements.iter().enumerate() {
            let pl = &b.placements[p][r.member];
            let parent_row = m.members[r.parent].row.map(|x| x as u8);
            let parent_mutant = if m.members[r.parent].row.is_none() {
                Some((r.parent - first) as u8)
            } else {
                None
            };
            let _ = n;
            t.push_str(&format!(
                "    // {} replaces {} (season {}), {}\n",
                m.name(r.member),
                m.name(r.replaces),
                r.season,
                r.how
            ));
            t.push_str("    Mutant {\n");
            t.push_str(&format!(
                "        place: {p}, replaces: {}, season: {}, parent_row: {:?}, parent_mutant: {:?}, how: {:?}, score: {},\n",
                m.members[r.replaces].row.expect("a table row") ,
                r.season,
                parent_row,
                parent_mutant,
                r.how,
                r.score.raw()
            ));
            t.push_str(&format!(
                "        lives: {}, count: {}, home: ({}, {}), feed: ({}, {}), radius: {},\n",
                rep.lives(r.member),
                rep.settled(r.member),
                pl.den.0,
                pl.den.1,
                pl.feed.0,
                pl.feed.1,
                pl.radius
            ));
            t.push_str("        genome:\n");
            t.push_str(&source(&m.members[r.member].genome, "            "));
            t.push_str("        ,\n    },\n");
        }
    }
    t.push_str("];\n");
    t
}
