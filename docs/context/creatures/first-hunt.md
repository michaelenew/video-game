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

- **The quarry's body IS 33:5 in the game** (2026-12-28, uncommitted until the coordinator commits): `homes::FIRST_HUNT`
  (kind 65) takes `breed/first_hunt.rs` `GENOME` (the generator's seed 33:5 at 5 m, flesh gene on; its eyes are made not
  dark, because an eye made for the dark is blind in daylight and the animal never saw the fighter), drawn with its own
  baked grown skin `crates/game/assets/bred/65.bred` (`./scripts/bake-bred.sh 65`; the nine other committed bakes are stale
  and left alone). Its kit is its genes' seven moves plus ONE big committed charge (stage 2, 2026-12-28): behaviour only, kind 65 by genome
  equality (`homes::is_first_quarry`), never a pick, it opens with it in lane within 16 m; warning 90 f, run 14 m/s over 12 m, 350 dmg,
  then the ordinary `FirstHuntRest`; every number an Oven knob `FirstCharge*`. Stage 2b: the warning marks the lane on the floor (`stone::charge_cue`, drawn by the stone creature's floor markers); the animal gives up a chase 30 m from its mark (`FirstHuntLeash`) and is not healed while a fighter is within 16 m of it (a fight drawn 40 m off used to heal it to full: that was why beginners timed out). Stage 2c: a spent animal ROUSES when it has lost `FirstRouseShare` (0.4) of its health in one rest: its own Shake first (the visible reason), then RearSlam if close, Charge if in lane, SpikeSpray beyond (`Brain::rouse`, baseline in `Lean::base`, no new bytes); the charge opens again after every rest (not just once); the warning lowers the head (kind 65 only), the lane mark is violet; `bredfight --class` refuses an unknown class. Merged the Engine's skin-near-the-camera fix (b443c32e): `arm_through` is gone, the grown body stays drawn close up; the black bars are mended too (110b49af, merged): the strike film from the play camera shows the grown skin with the arm inside the body, no bars, no boxes. Stage 2d(A): kind 65 notices a fighter standing still within `FirstNoticeLengths` (2) of its own lengths (`senses::sample`), line of sight needed. Stage 2d(B): roused, it is NOT flinchable from its Shake's first frame until its answer is over (`Lean::steady`, read by `World::flinch`; bits 6-7 of `Lean::base`). Stage 3 (failure loop): the valley already stands a fallen fighter up whole at the gate they came in by (45,0), 51 m from the mark, and the animal is mended once nobody is within 35 m; new: one sentence saying why they went down (`world::downed_by`, shown under the place line for 12 s by `Sim::hunt_note`). No camp exists yet (paused), the gate is the camp. OWED (not built): a visual for the cause of a fall, e.g. the lane that ran you down stays drawn where you fell. Open: the Elementalist still kills it in 11-15 s even so (her damage outruns the shake and the answer's windup, and she dodges the answer): needs an owner call, not a number. Film and sheets: `docs/world/first-hour/first-hunt/charge/`. Coat: `wild::coat_genome` (the generator's draw), so a mind gene does not move the colour. The old scaffolding
  (the `FirstHunt` Size/Legs/Girth/Pitch/Mass/Glow/ForeLegs/ForeGirth/Reach knobs, `quarry_genome`, `BredFrontHeavy`) is deleted;
  `FirstHuntHealth`, `Rest`, `Left` stay. The drawn slump (`view::wild::spent`) follows any move now, and drags the frill.
  Worth keeping: the taper for pointed parts (`look::brood::taper`) and the per-genome coat (`look::brood::coat_of_genome`).
- Flesh by rule: `Genome.menace.flesh` (off by default; the 24 FLESHED rows are identical); the stand path fleshes any body.
- Surface table: `breed/surface.rs`, `bred_surface.rs`, `cargo run --release -p sim --bin surface`; 24 open-country bodies
  S00 to S23 with a threat score; `PLACES` not grown; no Underfall row moved. Stand tool takes `S00`..`S23`.
- Judge animals only from their GROWN SKIN: rule at the top of `contact-sheet-how.md` on the branch.
