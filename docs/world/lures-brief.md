# Ideator brief: lures on the Underfall (standing; one copy for every ideator)

You invent, build cheap and get played. The lead picks from your table and
playtest evidence; the lead does not want hypotheses, only results.

## What the owner wants, in their words

- **Up there.** "The strongest aspect of this remains that feeling of wanting
  to know what's _up there_. The enormous columns were the very first thing I
  wanted to go see, and I was somewhat disappointed when there wasn't a way up
  or even a promise of one."
- **The waterfall.** "The waterfall was similar."
- **Out there.** "I also wanted to know what was _out there_ and disappointed
  when there was just an empty grassy expanse ... that's probably more about
  populating the world."
- **Barren.** "The world also feels quite barren, like there isn't really a
  reward for exploration."
- **The world resists, and pays at once** (docs/world/lead-brief.md, 12-12).
  A lure is a pull seen from a distance, something in the way, and something
  you get the moment you overcome it, ideally including a sight of the next
  pull.

## Round 2 (12-12): what round 1 taught, and what changes

Round 1's ten lures are all cut; read `docs/world/lures.md` (both evidence
sections) before inventing. In twelve blind runs:
- Anything 500 m or more out was never seen. Build **near the Lip**, within
  about 300 m of the way down.
- Things that were seen were never named by a tester. A text tester knows only
  what the play tool's obs says, so a pull must be **readable**: a thing whose
  shape, sound or motion the obs can describe as worth walking to. Read
  `crates/play/src/observe.rs` to see what it names, and say in your rows what
  the obs will say about each pull. Don't change the play tool; ask the lead if
  it cannot name your thing.
- Testers went to the hunter first. That is the rig's finding, not yet the
  world's, so do **not** design to "beat the hunter".
- **At least two of the round's ideas must be on what the owner actually
  walked toward: the columns and the great fall.** The owner's words: "no way
  up or even a promise of one". A way up, or a visible promise of one.
- There are no blind trials until the rig lead says the testers are
  calibrated. Build, gate, take the pictures, fill in your rows, and report.
  The lead hands you transcripts later.
- Name your module `lures2_<letter>.rs` and your test file
  `tests/lures2_<letter>.rs`.

## Your job

1. Invent at least three ideas of your own that are genuinely different from
   each other: not variations of one idea, and not ones already in
   `docs/world/lures.md`. Spread them across up there, the waterfall and out
   there.
2. Build them cheap. Stand-in shapes are fine, at a few hours each and no
   polish. For the reward, use what the game already has (a view of the next
   pull counts as half; look for lore, the valley's credit, anything else that
   exists). If nothing fits, say so and use a marked stand-in cue that the
   play tool can report as "reached".
3. Put them in the world together, never one alone, so a walk says how each
   changes the others.
4. Get them played blind. Ask the lead in your report for testers in the form
   `start underfall <class>`; you cannot start them yourself. Testers play the
   lead's merged build. When the lead hands you the transcripts and play logs,
   read them and write the evidence: where each tester went first, what they
   said they wanted, what they reached, where they gave up, and what they did
   after.
5. Add a row per idea to `docs/world/lures.md`: id (your prefix + number), the
   pull and where it is seen from, the challenge, the reward got at once,
   where (x,z), cost in boxes and bytes, evidence, and a verdict left blank.

## Hard rules (each has a test; keep them green)

- **Nothing traps.** Anything a mover can walk into, every mover in
  `sim::class::MOVERS` can walk and jump back out of
  (`crates/sim/tests/no_traps.rs` once it lands). The Bulwark is not a mover.
- The lens is clear (`tests/growth.rs` `the_lens_is_clear`). The catch
  property holds (`tests/underfall_catch.rs`). `underfall::WAY_HOME` and the
  den are clear. `tests/shore.rs` sightlines hold.
- Budgets: the sim step does not grow (alternating runs in one tree); no
  allocation in a frame; no floats in sim.
- Natural shape: no box edges, ruled lines, perfect discs or rows on anything
  meant to be natural (lead brief, 12-08).
- Off limits: World/snapshot, `aim.rs`, `arena::Terrain` internals, the Oven,
  versus, creature/species code (ask the creature lead's status,
  `docs/world/status/`, for what exists; do not build creatures), Look's
  drawing files (`game/src/growth.rs`, `forms/growth.rs`, `forms/mod.rs`).
- Do not fix steep-ground climbing feel or the camera on slopes (the engine
  lead has them); list where your lures suffer from them.
- Your work lives in your own module under `crates/sim/src/underfall/` and its
  own test file, so ideators do not collide; touch `layout.rs` with one call
  line at most.

## Report

Give the branch and commit; the table rows; one picture of each pull from
where it is first seen (SHOT_OPEN, or SHOT_IDLE with SHOT_IDLE_EXTRA=200); the
gates you ran (`cargo test --release -p sim`, `cargo test -p game`,
`cargo test -p play`, `scripts/versus-check.sh`); step cost; and what you
need from the lead (testers, classes).
