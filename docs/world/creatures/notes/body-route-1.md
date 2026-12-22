# Body route 1: extend breed for the tall wader (Lakestilts)

Question: is extending the breeding builder the cheap way to many new bodies
that match their pages? Measured on one species, `trio-2-lakestilts.md`.
Pictures: `body-route-1/lakestilt_adult.png`, `lakestilt_young.png` (side
view at walk phases 0 and 4/8, then a standing neck dip; top view last).

## What was added to breed (the whole change)

`breed::Shape`, a new `Genome.shape` field, inert at `Shape::PLAIN`:
- `neck` (share of body length; 0 = old two-piece neck), `bend` (S lean),
  `lift` (whole neck stands higher): a **three-bone chain** `neck/neck2/neck3`
  in `build::body_driven`. The existing `Drive.neck_pitch` is spread over the
  pieces (more at the top), so a dip is a drive value, not new code.
- `leg` (grounded legs as a multiple of the limb gene, so legs can outrun
  the body), `thin` (no body-width term in the leg's girth).
- `age` (0 grown, 1 newborn): legs x(1-age/5), neck x(1-age/10), head
  x(1+age/2). Constants `AGE_*` beside `proportions`.
- Not crossed or mutated (a lineage keeps its first parent's); fingerprint
  only hashes it when not PLAIN, so every existing body is bit-identical.

Lines: `git diff --stat` = 298 insertions, 41 deletions over 6 files. In
`crates/sim/src/breed/`: mod.rs +45, build.rs about +100 net (139 touched,
mostly re-indent of the neck block), archetypes.rs +13 (one line per
genome literal, `shape: Shape::PLAIN`). The rest is test: 2 literal lines
and the wader genome + report + dump (about 140 lines) in `tests/strides.rs`.
`draw_parts.py` now takes `NAME.parts[:frames]` arguments.

## The wader

Genome: Level, Raised head, no tail, Wing pair at Fore, one `Column` pair at
Hind (two legs), Beak, Feathers; size 0.51; shape neck 9/20, bend 1/10,
lift 1/16, leg 41/20, thin. Young: same, size 0.39, age 1.

| | page | built |
| --- | --- | --- |
| adult top | 5.2 m | 5.23 m |
| adult hips | 3.0-3.9 m | 3.45 m |
| young top | 2.4 m | 1.90 m |
| young hips | 1.3-1.8 m | 1.29 m |
| walk | wades | Walk 3.6 m/s, stride 4.9 m, 82 frames |

Passes all four strides checks (walk, carriage, attacks, reading). Plausibility
0.60, tier 3. The young is not the adult scaled: its legs/neck are shorter and
head bigger against its body (about 5% head, 20% legs, 10% neck at age 1).

## Does the picture read as the page's animal? Honestly: partly

Reads: a very tall two-legged thing on thin straight legs, S-curved neck, a
head with a beak block, and the dip frame folds the neck down to the water.
At a glance a heron-ish stilt walker, much closer than the previous spike's
boxy quadruped.
Does not read:
- The body is a rectangular box with the wing as a slab on its flank, not an
  egg with a hollow under the wing. No egg shape exists in breed.
- The walk is a wide scissor: a 4.9 m stride on 3.5 m legs, 82-frame cycle.
  That is the stock biped gait stretched; a wader lifts its feet high and
  steps slowly. No wade gait, no water.
- The beak is the stock jaw box (not a 0.7 m spike); no eyes, no flute.
- Young top is 1.9 vs 2.4 (I did not tune it further).
- Height is a cliff, not a slope: leg 2.0 gave hips 1.93 m, leg 2.05 gave
  3.45 (the posture solver changes regime). Found by sweeping three values.
Not attempted: herd, moods, the six moves (the derived kit is what breed
makes of a beak and legs, unchecked against C6), sentinel nod, small-body
instances, the drawn model.

## Costs

- Per frame: nothing new runs per frame in the game. `body_driven` gains one
  branch; with `neck > 0` it builds 3 neck bones/parts (3 sin/cos pairs) instead
  of 2. No allocation, no floats (`no_floats`, `knobs` pass; breed's data is
  exempt from the Oven as before).
- Snapshot bytes: 0. `Genome` is not in `World`/`keep` (grep); `budget` passes
  (one timing test failed once under load and passed on rerun).
- Genome size: +about 20 bytes, only in tooling.
- Build time: not measurable. Baseline `cargo test -p sim --test strides
  --no-run` 38 s; sim lib rebuild after the change 5 s, same as before.
- Existing claim: `FAMILY_FROM=2000 FAMILIES=500 cargo test -p sim --test
  strides bred_bodies` (3,000 bodies, as the last spike ran it): pass, 57 s.
  Also pass: strides (6), breed (22), posture, oven, determinism, knobs,
  no_floats, one_aim. clippy -p sim --all-targets: only warnings that were
  already there (climb.rs, locomotion.rs, warden, strides.rs:243).

## Wall-clock (UTC, 2026-12-06)

- 14:58:12 start; orientation, finding the docs (they were on branch
  `claude/world-creatures`, not on main; fast-forwarded): about 1.5 min.
- 14:59:13-14:59:51 baseline test build, 38 s.
- 14:59-15:03 Shape, chain, test + dump, first picture (the first picture
  was bad: short legs, neck flat): about 4 min.
- 15:03-15:04 two tuning rounds to the numbers above, draw: about 1.5 min.
- 15:04:01-15:04:17 strides/breed/posture/knobs/no_floats/one_aim, 16 s.
- 15:04:21-15:05:18 3,000-body check, 57 s.
- 15:05-15:06 clippy and other tests, 45 s. Report and commit after.
Total about 9 minutes machine-and-me for the wader body; this was fast
because the neck drive, posture and checks already existed.

## Estimate for the next ground species with these stations

Reusing neck chain, stilt legs, age: a body that reads as its page to the
level above (silhouette, proportions, a young): **1.5-3 worker-hours**
(genome, 3-5 tuning rounds, picture, checks, watch for regime cliffs).
A new station (a trunk, a second chain, a tail chain, a shell): copy the
neck chain, about 2 h of code plus tests, then the same 1.5-3 h. Not
included and still hand work, as decision 0104 says: the drawn model
(`art/` build script plus `game::touch` edits), a species' own moves and
gait (wade, stamp, flatten), moods, spawns and the D1-D7 report; budget
those as before (15-30 h for a species that needs its own gait).

## Verdict

1. Yes for silhouette and proportions: about 140 lines of breed, a neck
   chain, stilt legs and an age, and a 5.2 m wader with a young stood up
   inside 10 minutes.
2. The neck, dip and young were not in breed; now they are, with every
   existing body bit-identical.
3. It still does not make the page's animal: no egg body, no wade gait, no
   beak spike, no moves from the page; the picture is "stilt bird", not
   "Lakestilt".
4. Cost to the game: zero snapshot, nothing per frame, no build change.
5. Next species on these stations: 1.5-3 h to a body, more if it needs a
   new station or a gait.
6. Worth it as a body-and-proportions starter; the drawn model and
   behaviours remain the bulk of a species.
