# The first small hunt, and the unmerged creature work

Back to [creatures](../creatures.md). Direction: [direction.md](../../world/first-hour/direction.md). Nothing here is
on the working line.

## Branch claude/world-first-hunt (last commit 2026-12-27)

List: `git log HEAD..origin/claude/world-first-hunt --oneline`. Read a file:
`git show origin/claude/world-first-hunt:<path>`.

- `docs/world/first-hour/first-hunt/outline.md`: the planned hunt (one squat plated animal past the camp's west saddle,
  one warned flash, about three minutes). A plan for the owner; ends with five open questions.
- `docs/world/first-hour/first-hunt/`: film and stills of rounds 1-5 of a reshaped quarry, the generator's true-scale
  sheet, 18 fresh seeds and 33 rows drawn in daylight, and seed 33:5 with its grown skin.
- `scripts/stand-line-up.sh` with `crates/sim/src/breed/stand.rs` and `BredStand*` knobs: stands any row or fresh seed in
  daylight with its grown skin. It bakes each body (0.2 to 0.9 s) into the gitignored `crates/game/assets/bred/stand/`
  and tags each tile GROWN SKIN or PAINTED BOXES. Traps: one game start per body (about 50 s); swarm kinds draw tiny;
  a stood body is a first-hunt kind, so only the bake gives it its grown skin; the nine committed `assets/bred/*.bred`
  came out different when re-baked, so they are stale against the builder; `SHOT_PLACES` needs an explicit y in the Underfall.
- `scripts/bred-truescale.py` and `breedcheck truescale`: silhouettes at one scale beside a person.
- `Menace` genes (`Genome::menace`: narrow trunk, hump, low heavy head, horns, tusks, spines, beak), note in
  `docs/world/creatures/generator/menace.md`. **Parked** ("WIP, held" commit); off for every baked row.
- The owner's standing rule on judging animals by grown skin, at the top of `contact-sheet-how.md`.
- It also edits `bred.rs`, `tuned.rs`, `world.rs`, `strike.rs` and others, so it is a merge to plan, not a file copy.

## Branch claude/world-creatures (parked 2026-12-26)

- The first attempt: one animal with the teacher's body (row 30), its flash only, 2.5x health, 420 frames spent after
  each, on the South Bank (there: `docs/world/creatures/first-hunt.md`, `first-hunt/wip.patch.txt`, `crates/sim/tests/first_hunt.rs`). Only scripts fought it; its figures
  predate class changes. Its site (Hearth and the valley) is ruled out; the camp is the place.

## State on this branch now

- Quarry scaffolding (SCRAP, to delete when a generated quarry is picked): the `FirstHunt*` Oven knobs, the plated and horned
  quarry boxes, the drawn slump (`view::wild::spent`, `crates/view/tests/first_hunt_spent.rs`), `FirstHuntReach` (flash reach, 5.0 m).
  Worth keeping: the taper for pointed parts (`look::brood::taper`) and the per-genome coat (`look::brood::coat_of_genome`).
- Flesh by rule: `Genome.menace.flesh` (off by default; the 24 FLESHED rows are identical); the stand path fleshes any body.
- Surface table: `breed/surface.rs`, `bred_surface.rs`, `cargo run --release -p sim --bin surface`; 24 open-country bodies
  S00 to S23 with a threat score; `PLACES` not grown; no Underfall row moved. Stand tool takes `S00`..`S23`.
- Judge animals only from their GROWN SKIN: rule at the top of `contact-sheet-how.md` on the branch.
- One-line entries with commands and traps: `docs/world/creatures/generator/index-entries.md` on the branch.
- Merging the line into this branch is a real merge with a rebuild (the line changes `wild.rs`, `bredskin.rs`, `bars.rs`, `tuned.rs`).
