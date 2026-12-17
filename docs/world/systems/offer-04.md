# Offer 04 -- the Novice with the morph, and the morph in World

Head: see the message (one head on `claude/world-systems`, merges the line clean).

## What is in it
- `--novice --morph`, and the rig's `start underfall novice morph` (worker P).
- Rig fixes (worker T): `take <name>` takes on arrival; `obs` shows "follows: sated (0 of 4)".
- The morph in `World` (worker S): `[MorphSeat; MAX_PLAYERS]`, `sim::morph_seat`, applied inside
  `advance`, hashed only when a seat holds a morph. One `Item` shared by the bag, Loose and the kit.
  The species eaten last wins a leaning tie (pinned by a test). No `last_hurt_by`.
- A kill stays a kill (worker U): the lent Edge was raising killed creatures to 1 hp inside `advance`
  (411 raises in one scripted fight), which fed a loop of meals. It now cuts only what a blow left standing.
  Test: `morph_seat::tests::a_lent_edge_never_keeps_alive_a_creature_a_blow_killed`.

## Proof (run by the lead, on the head)
- `cargo fmt --all`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`: all exit 0 (263 result lines).
- `./scripts/versus-check.sh`: PASS, 51 test names, pins unmoved.
- Walk 25's `score` script: "reproduced bit for bit". Before S it said it did not reproduce.
- Determinism and synctest: inside the workspace suite, green.

## Bytes and cost
- `size_of::<World>()`: 24,704 B (cap 26,624; 1,920 B left). Was 23,296 B.
- Late join: a newcomer is sent the raw World (`net::raw::world_bytes`), so +1,408 B, to 24,704 B.
- Step cost: the frame budget tests (`sim/tests/budget.rs`) pass; the seat loop is 8 fixed seats.

## Meals after the first (scripted, `play --example meals`)
| Run | Before U | After U | Before World |
| --- | --- | --- | --- |
| default | 6 | 0 | 0 |
| fast hunger (`MORPH_BLOOD=1`) | 171 | 4 | -- |
| Novice kit | 1 | 1 | 2 |

## What does not work
- The kit run gives 1 meal past the first, not 2. It was 1 before U's fix too.
- The Edge can no longer finish a creature left at 1 hp; the next blow does.
- Wreck parts reach the bag through Grant words, which a peer could forge. They cannot lie as Loose
  yet: the Novice's kit fills all 8 Loose slots.
- A restart or a valley trip drops the morph.
- A creature hurt anywhere counts a fighting second while the fighter owns an effect (casters need
  that); about 1 wrong second in 3 minutes. Left as is.
- No new pictures: this change is state, not drawing; the morph pictures from offer 03 stand.
- No blind walk at this head yet.

## Time
Workers S and U wrote the code (U about 93 min). The lead read the diagnosis, the fix, merged, and ran
the gates (suite, versus, score; about 1 h 15 min of machine time).

## I followed these principles for this:
- D1 stages: S (bytes) and U (the fix) landed separately, U held offer 04 until pacing matched.
- D2 a small whole: one head, the morph whole in World.
- D3 play check: `score` replay, the scripted meals runs; no blind walk yet (set aside, said above).
- D4 load it: the release `play` built and the score script ran in it.
- D5 / D6 the report: this file, with what does not work.
- D7 promise card: not touched by this offer.
