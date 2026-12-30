# Work streams: who holds what, and its state

**Quality review remains open after PR 263.** [Owner feedback and review duties](intent/intro-review.md#owner-review-after-pr-263--2026-12-30) cover Look, the reveal and blind testing.

**First priority for the opening** — [the playable tail lure](intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29). Make the later hunt convincing before recording the trap again.

[Gameplay design threads](roadmap/gameplay-threads.md) assigns the first hour, all 38 research items and eight calibration proposals to gameplay leads, with player observations to check.

**Combined playtest** on `main`. The first recorded fight and the solo ambush merged in #260 and #261.
Run `cargo run --release -p game` and choose **Story**. The coordinator verifies the
joined client and promotes tested changes. Keep the two streams active until their
own checks below pass. A request to see footage does not close either stream.

## Integrated work and open checks

| Stream | What is in the integration branch | What to check next |
| --- | --- | --- |
| [First hunt](creatures/first-hunt.md) | The generated quarry, its warning, charge, recovery and opening measurements | Check how first-time hunters read the warning and whether ranged players can exploit recovery. |
| [Engine](engine.md) | Whole animal bodies at close range, eight live slots and the first pack records | Measure the view cost. Pack records alone do not make a group fight together. |
| [Underfall](places.md) | Six groups of animals, lone animals and the low pod changes | The west bank heaves twice and splits. Check what a player sees and hears on a normal climb that may miss the second event. |
| [Progression](first-hour.md) | Summit choice leads to Harrowgate. X at the teacher starts training. Shift+X on the first course returns to camp. | After victory, X by the loose plate and X at the class hunter earn a notch. Test discovery and reload at each stage. |
| [Morph](../world/systems/morph-in-play.md) | The standalone rig fed six meals. Story now starts alone, with an optional unformed companion at the wreck. | Check unaided discovery, walking past, first feeding, camera return and solo reload. |
| [Rig](operations.md) | Narrated walks, course diagnosis, the rating sheet, and timestamped visual review with `scripts/contact-sheet.py` | Use `tell journey champion` for wake to notch and `tell first-hour` for a staged summit to first warning. Compare with blind play. |

## Parallel work

[Owner review of the complete take](intent/intro-review.md) sets the next priorities.
The sound lead owns game-wide effects quality, starting with the intro. The terrain
lead owns the live plough scar, break and aftermath. The opening lead owns pacing,
danger, reveal and how these results read together. Camera corrections alone leave
these obligations open.

- [First-hour gameplay](first-hour.md) owns the wreck, [Recruit advancement](classes.md),
  companion, world continuity, underground activity, training, abilities, hunt and saves.
  Check the guest path and a named hunter, preserve an optional companion and verify
  separate reloads at each proof stage. The practiced Champion journey to a notch took
  313.6 seconds. Assess discovery, pacing and enjoyment with fresh players. A short
  automated route does not establish an hour of compelling play.
- [Opening scene](first-hour/intro-scene.md) owns the recorded march, real upper-bowl fight,
  collapse and handoff. Story plays both recordings. Space skips to a lone Recruit.
  Check the full render, the unskipped transition and the first playable input.
  [The handoff test](../../crates/game/src/story/feed.rs) drives both takes on one
  client, checks the final camera samples, advances the Recruit on foot and
  compares the wake against a skip. Keep the live input check alongside it.
  `--scene` alone opens the old High Plane rehearsal.
- Each lead commits and pushes verified milestones. On interruption inspect the latest
  branches, running jobs, tapes and checkpoints before resuming. Avoid duplicate builds.
  Exercise real inputs, [prose](operations.md) and rendered footage. The [standing
  principles](principles.md) apply to all three reviews.

## After the gameplay handoff

The owner scheduled the morph finish, continuity, underground gameplay, full opening, character builder and first abilities. See [first-hour delivery](roadmap/first-hour-delivery.md) for leads, existing work and acceptance checks.

## Parked (lead idle; work on the line unless said)

| Stream | State | Record |
| --- | --- | --- |
| **Shelf** (the tier above) | Early; idle. | [`status/shelf.md`](../world/status/shelf.md) |
| **Look** (art, creature skin, attack looks) | Review owed for tree scale, bowl composition, rupture and reveal. | [look-and-sound](look-and-sound.md); [`status/look.md`](../world/status/look.md) |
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
