# Work streams: who holds what, and its state

[Gameplay design threads](roadmap/gameplay-threads.md) assigns the first hour, all 38 research items and eight calibration proposals to gameplay leads, with player observations to check.

The local integration branch is `codex/first-hour`. It starts at the coordinator's
`eff566966` and brings together the following work after main's PR #255.
Use the branch records below for details. The next milestone is a playable trip from
the waterfall to the first hunt, with agents exercising it before the human playtest.

## Integrated work and open checks

| Stream | What is in the integration branch | What to check next |
| --- | --- | --- |
| [First hunt](creatures/first-hunt.md) | The generated quarry, its warning, charge, recovery and opening measurements | Test the Harrowgate fight and retry for each class. |
| [Engine](engine.md) | Whole animal bodies at close range, eight live slots and the first pack records | Measure the view cost. Pack records alone do not make a group fight together. |
| [Underfall](places.md) | Six groups of animals, lone animals and the low pod changes | Check the merged placement against the pack records. |
| [Progression](first-hour.md) | Summit choice leads to Harrowgate. X at the teacher starts training. Shift+X on the first course returns to camp. | Exercise the journey to training and hunting. Check persistence separately. |
| [Morph](../world/systems/morph-in-play.md) | Third visual pass and camera pull-in request | Verify the actual zoom and investigate the missing fifth meal. |
| [Rig](operations.md) | Narrated walks, course diagnosis, the rating sheet, and timestamped visual review with `scripts/contact-sheet.py` | Two identical `tell first-hour` runs saw the first charge at 14 m, approach frame 1872. Compare against human play. The run starts at the summit. |

## Parallel work

- [Opening scene](first-hour/intro-scene.md) on `codex/column-intro` takes the column and the attack to the upper map. Exercise the roof, cable cuts and pit handoff with `?scene=bowl`. Story now plays the recording on this branch. Verify on screen before merging. Space goes straight to the Recruit.

## After the gameplay handoff

The owner scheduled the morph finish, continuity, underground gameplay, full opening, character builder and first abilities. See [first-hour delivery](roadmap/first-hour-delivery.md) for leads, existing work and acceptance checks.

## Parked (lead idle; work on the line unless said)

| Stream | State | Record |
| --- | --- | --- |
| **Shelf** (the tier above) | Early; idle. | [`status/shelf.md`](../world/status/shelf.md) |
| **Look** (art, creature skin, attack looks) | Idle. Did the grown skin and the "fuller bodies" pass of 2026-12-24. | [look-and-sound](look-and-sound.md); [`status/look.md`](../world/status/look.md) |
| **Creatures** (the generator's design) | Idle; owns the generator's documents. | [creatures](creatures.md); [`status/creatures.md`](../world/status/creatures.md) |

Parked leads have not been told the rules of 2026-12-27 (smallest good change; plain sentences;
build the generator, not the instance; animals judged with full skin). Tell them when they wake;
point them at [intent](intent.md).

## On hold by the owner's word

- The Champion's early-press cost; the Elementalist's "!" numbers; the damage table.
- Any new place for damage numbers.
- A gathering system and monster training.

## Waiting on the owner

- Rate the ten stretches of narration, 1 (a slog) to 5 (a joy), with a few words why: [owner-rating-sheet-2026-12-28](../world/ops/owner-rating-sheet-2026-12-28.md) (`tell sheet --out FILE` regenerates it; integrated from `claude/world-rig`). Their numbers are to be set beside the readers'. Two of the ten are stand-ins for First-hunt openings (no hunt tape exists).
- Where the hint bar sits (lower middle with overlap, above the fighter, or off the middle).
- Whether to re-bake the generator's committed table and the nine saved skins, which no longer
  match what the current code writes (see [creatures](creatures.md)).
- Whether the damage numbers now look right; the look of the medal discs; the Dual mage's fifth
  course as it stands; older small items listed at the end of
  [`status/coordinator.md`](../world/status/coordinator.md).

## Remaining gaps

- Story progress is lost between sessions. What follows the hunt is undecided ([roadmap](roadmap.md)).
- The refilling pool of animals agreed 2026-12-24 was never started ([roadmap](roadmap.md)).
- The committed animal table and saved skins have drifted from the generator (above).

## Keeping this page true

Whoever merges an offer, pauses a stream, or receives a ruling edits this page in the same commit.
A lead that changes what its stream has built updates its subject page ([creatures](creatures.md),
[places](places.md), and so on) in the commit it offers.
