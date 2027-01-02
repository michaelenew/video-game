# Creatures: animals, monsters and everything that makes them

**First priority for the opening** — [the playable tail lure](intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29). Make the later hunt convincing before recording the trap again.

[Owner direction, 2026-12-29](principles.md) — The unformed morph waits in the wreck. Older descriptions of a starting follower describe superseded behaviour.

There is a working **creature generator**: genomes in, bodies, moves, brains, homes and boxes out, baked to a table of
66 rows that is stocked in the Underfall (33 kinds) and the Great Wood (31). On top of it are a flesh pass (24 rows),
grown skins (9 kinds), an ecology, and magic schools (stone is the only one with its own attacks and drawing).
Separately there are hand-built monsters (11 fights) plus the Underfall's Brackenmaw and Lakestilts.
**Before asking anyone to shape, draw or judge a creature, read this page: the tool probably exists.**

## The owner's direction (binding on any creature work)

- **Build the thing that builds the thing.** If a generated creature is not good enough, change the generator (a gene,
  rule or knob every output can use), never hand-shape one animal. 2026-12-17 ([lead-brief](../world/lead-brief.md),
  "creatures come from a generator"), repeated 2026-12-27 (coordinator, recorded in docs/context/intent.md).
- **Animals are judged only with the grown skin,** in daylight, with a fighter for scale. Never from box or silhouette
  sheets. 2026-12-27 (coordinator, recorded in docs/context/intent.md; written into the repo only on branch `claude/world-first-hunt`).
- **Animals follow the classes' rules of magic** ("nature, but the animals participate in the same rules"), 2026-12-12;
  magic is part of the body plan and clustered by place, 2026-12-19 ([lead-brief](../world/lead-brief.md)).
- **The existing valley and its eleven creatures are proof of mechanics, not this world's content**
  ([lead-brief](../world/lead-brief.md)).
- **A standing pool of animals** of a few kinds per place that refills, several of each, social kinds grouped, some not
  hostile; drops are for armour, weapons, guild standing and the morph. 2026-12-24 (coordinator, recorded in docs/context/intent.md). OWED.
- **The aim is that the generator reaches the quality of the hand-written creatures.** Every judgment of a generated
  animal by the owner, and every hand tuning, is recorded as a calibration entry in
  [calibration.md](../world/creatures/generator/calibration.md), "to be used later to calibrate" (2026-12-27).
- **Every creature is built to** [monster-design.md](../design/monster-design.md) (M1-M6); report them by ID.

## What exists (one line each; follow the link for code and commands)

| Thing | State | Where |
| --- | --- | --- |
| Generator: genome, builder, posture, shape, crossing, search, verdict | BUILT | [generator](creatures/generator.md) |
| The baked table `bred::TABLE`, 66 rows (33 Underfall, 31 Wood, 2 stand-ins) | BUILT, out of date with the search (below) | `crates/sim/src/breed/bred.rs` |
| Bred creatures in the world: pool, eight awake, homes, brains, swarms, chases, wounds | BUILT | [generator](creatures/generator.md#in-the-world) |
| Ecology: food web, head counts, dens and feeding grounds | BUILT, rates are guesses | [ecology.md](../world/creatures/generator/ecology.md) |
| Knots: the Underfall's 33 kinds: 6 knots of one role (a swarm and its cousins, not a family by body or colour), 70 m or more apart; the rest are lone | BUILT (on this line; the `wt/clusters` branch is gone) | `crates/sim/src/breed/homes.rs` `KNOTS`, `KNOT_HOMES`; [before and after](../world/creatures/generator/into-the-world.md#knots-2026-12-28) |
| OWED (next window, one piece of work, 2026-12-28): re-choose each knot's members by body plan and colour so a walker reads "a family" (about 2 h; today they share a role, not a look), together with the owner's open question on real packs (two or three lairs of one kind: needs a second record and a second set of dead bits; three plus cousins can exceed the eight awake) | OWED | [`docs/world/status/underfall.md`](../world/status/underfall.md) |
| Flesh pass: muscle, haunches, bellies, necks, muzzles on the hit boxes | BUILT for 24 listed rows, the flesh gene and the stand | [drawing](creatures/drawing.md#flesh) |
| Grown skins (one smooth body over the boxes) | BUILT for rows 3, 4, 7, 17, 24, 25, 26, 29, 31 and the horned first quarry (65). Others draw as boxes | [drawing](creatures/drawing.md#grown-skin) |
| Coats and colour from genes, worked out with current home placements | BUILT; committed coat table refreshed after home changes with `cargo run -p look --example bake_coats`. TRAP: its test compares floats exactly, and a bake made on another machine can differ in the last digit and fail here (main did, 2027-01-02; re-baked) | `crates/look/src/brood.rs`, `crates/look/src/brood_coats.rs`, [drawing](creatures/drawing.md) |
| Sheet and picture tools | BUILT | [drawing](creatures/drawing.md#sheet-and-picture-tools) |
| Stand any body in daylight with its grown skin (a baked row `U<n>`, a fresh seed `<seed>:<i>`, or `S<n>`): bakes it (0.2 to 0.9 s) then shoots | BUILT on the working line (code found there 2027-01-02; the branch `claude/world-first-hunt` holds later work, not compared) | `./scripts/stand-line-up.sh out.jpg U26 11:3 S05` (`LEN` m, 0 = own size; `GROWN=0` boxes; tiles tagged GROWN SKIN / PAINTED BOXES); `SHOT_STAND*`, Oven `BredStand*`, `crates/sim/src/breed/stand.rs`; how: `contact-sheet-how.md` there |
| Flesh for any genome: gene `Genome.menace.flesh` (off by default; the 24 rows identical), the frill collar rule (`flesh::collar_plate`, `BredCollar`, `BredCollarRise`, `BredCollarLean`, `BredHeadHeavy`) and fangs (`BredFang`) | BUILT on the working line (code found there 2027-01-02; the branch `claude/world-first-hunt` holds later work, not compared) | `breed/build/flesh.rs`, `tests/flesh.rs` there |
| Menace genes (`Genome.menace`: narrow trunk, hump, low heavy head, jaw, horns, tusks, spines, beak; off for every baked row) and the taper that draws them pointed | BUILT on the working line (code found there 2027-01-02; the branch `claude/world-first-hunt` holds later work, not compared) | `menace.md`, `look::brood::taper` there |
| Surface table: 24 open-country bodies `S00`..`S23` chosen by a threat score and a variety key (stance); `PLACES` not grown, no Underfall row moved | BUILT on the working line (code found there 2027-01-02; the branch `claude/world-first-hunt` holds later work, not compared) | `breed/surface.rs`, `bred_surface.rs`, `cargo run --release -p sim --bin surface`, `tests/surface.rs`, `surface.md` there |
| Calibration log: every owner judgment and hand tuning of a generated animal, with numbers and the generator-side reading | BUILT, on the line | [calibration.md](../world/creatures/generator/calibration.md) |
| Magic schools on bodies (8), place themes | BUILT as genes and parts; only stone attacks and is drawn | [design.md](../world/creatures/magic/design.md), [stone.md](../world/creatures/magic/stone.md) |
| Herds on the Shelf, a two-hunter "run", a scavenging swarm, a dodge-teaching animal (row 30) | BUILT 2026-12-24 | [creatures log](../world/status/creatures.md) |
| Den mouths as marks animals leave | BUILT (dens only) | [marks.md](../world/creatures/marks.md) |
| The quarry's tail (a huge line animal: plates, roll, ride) | Opening recording and `--quarry` lab. Live upper-bowl test in progress via `cargo run --release -p game -- --ambush 24` or `?ambush=24`. Keep the persistent place banner out of this fight. Campaign return encounter still open | [design](../world/creatures/quarry/design.md), `breed/quarry.rs` |
| Morph (a companion bred from what you feed it) | Story leaves an unformed creature at the wreck until the Recruit offers a hand. The first meal gives it form and each part changes it. | [morph-in-play](../world/systems/morph-in-play.md), `breed/morph.rs`, [exploration 0022](../design/exploration/0022_crossbreeding.md) |
| Hand-built monsters, Brackenmaw, Lakestilts, the sculpted models | BUILT | [hand-built](creatures/hand-built.md) |
| The body sister: a plan read back as one dominant real animal (of five: charger, stalker, grazer, sprawler, runner) and its departures, with a finding when it needs three; the build ratios from the skeleton; what the body promises and whether its moves keep it; `tell body <kind\|seed>` | ON BRANCH `claude/world-rig` (judges the plain plan, not yet the stood and fleshed body the game draws: the `BredStandLength`/`BredHeadCarry` knobs are on another branch; the patch that reads the stood body, tried on three commits of `claude/world-first-hunt`, is [tell-body-stand-patch](../world/ops/tell-body-stand-patch.md), for when it merges) | `crates/tell/src/body.rs`, [exploration 0047](../design/exploration/0047_the_game_told_in_prose.md) |

## Known faults and traps

- **The committed `bred.rs` and the nine skin files no longer match what the current generator and bake write**
  (reported; not re-run for this page). The test `the_committed_table_is_what_the_search_writes`
  (`crates/sim/tests/generate.rs`) is `#[ignore]`d and fails, so the gate does not see it. Nobody has re-baked; it is
  **the owner's call**. Do not re-run `generate` or `bake-bred.sh` in passing.
- **[The flesh pass](creatures/drawing.md#flesh)** uses stance, diet, jaw, neck, mass and speed. A rescaled row with no flesh gene needs the stand to receive the pass. Eyes, claws and teeth are a second rule in `game::bred::anatomy_of`.
- **Skins are per row too** (`BAKED` in `crates/game/src/bredskin.rs`); any other body draws as painted boxes, so a
  picture of a new genome on the working line does not show what an animal could look like.
- **Habitat shapes which genomes win, not how a body is built** ([generator](creatures/generator.md#habitat-and-place)).
- All 33 Underfall kinds are stocked; eight are awake at once. Kind 9's three-member pack is centred on its east-grazer knot home; `home()` also resolves the other knot homes.
- The bred pool is 1,008 B with eight awake. Each of the eight 116 B records gained a 4 B [Reaver tally](../../crates/sim/src/shadow.rs), with 48 B shared. [Den marks](../../crates/sim/tests/marks.rs) and the [Shelf crossing](../../crates/sim/tests/shelf_run.rs) still cost zero. The cap stays at 1 KiB.

## Open streams

- **First small hunt** (one animal, one attack, after the target courses): Harrowgate simulation activation and summit route are built;
  mark, road walkability and full camera/play checks remain. The background creature-building work remains on
  `claude/world-first-hunt` (2026-12-27). See [first hunt](creatures/first-hunt.md).
  A second attempt is parked on claude/world-creatures (2026-12-26). See [first hunt](creatures/first-hunt.md).
- **The quarry:** the tail drives the [opening rehearsal](first-hour/intro-scene.md) with
  [sound cues](look-and-sound.md) in `cue::quarry_tail`. Full body and tuning remain open. The owner decides roll strength.
  [design](../world/creatures/quarry/design.md), [creatures log](../world/status/creatures.md) head entry.
- **The pool that refills:** OWED, planned, waits for the owner's go-ahead ([pool-plan.md](../world/creatures/pool-plan.md)).
- **Drops from animals:** proposal, waits for the owner ([drops-proposal.md](../world/creatures/drops-proposal.md)).
- **Other magic schools** (fire, air, light, dark, blood, shadow, shape): genes only, attacks and drawing OWED.
- **More skins and fuller bodies:** rows without skins; row 30's skin; [fuller bodies](../world/creatures/fuller-bodies-proposal.md),
  [flesh numbers](../world/creatures/notes/flesh/numbers.md) (the outline floor that keeps some rows thin).
- **Day and night** for animals: looked into, not built ([day-and-night.md](../world/creatures/day-and-night.md)).
- **The owner's backlog** on creatures (pop and crowd, body variety, water creatures, marks, who built the spiral):
  [backlog.md](../world/backlog.md). Item state not verified one by one.

## Leads' logs and research

- [creatures.md](../world/status/creatures.md): the creature lead's log; newest entries are at the bottom (and line 3).
- [look.md](../world/status/look.md): skins and coats. "Thirteen pass; ten look as their boxes do" is its offer 17.
- [coordinator.md](../world/status/coordinator.md): long; grep it.
- `docs/world/creatures/`: one page per animal and per question; `notes/` holds measurements and spikes,
  `drafts/` blind-reader drafts, `generator/` and `magic/` the generator's documents.
- **Traps of the stand tool** (BUILT on the working line; the branch `claude/world-first-hunt` not compared): one game start per body (about 50 s); swarm kinds draw tiny;
  a stood body is a first-hunt kind, so only the bake gives it the grown skin; the nine committed `assets/bred/*.bred` came out
  different when re-baked (stale against the builder); `SHOT_PLACES` needs an explicit y in the Underfall; picks `S08`, `S09`,
  `U08`, `U09` read as octal in older versions of the script (fixed with `10#`), so older sheets show them as boxes.
- **Judge a generated animal only from its grown skin** (the owner, 2026-12-27); box sheets (`breedcheck truescale`,
  `scripts/bred-truescale.py`) are for debugging bodies, never for judging.
