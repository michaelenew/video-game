# Game outcomes and open work

**This week · from 2027-01-02** — [one question for every stream](intent/focus-week.md): is the first hour challenging, clear and compelling? Knockdown, two hand-tuned fights, one advancement moment, and evidence. It also lists what waits.

**Combat lead, 2027-01-02 (coordinator's order):** 1. the fighter fall finished (repeat-launch rule, light pokes, hunt numbers, films, gate, offer); 2. then the Underfall's small bred kinds thrown and floored by the same rule, in existing `Live` fields (act 4), size deciding, the large quarry exempt, agreed with the Fights lead first (sim built 2027-01-02, awaiting review and the view's pose: [small animals are thrown](creatures/knockdown-by-kind.md#small-animals-are-thrown); a bred body that runs off an edge falls and a land one in deep water is swept out of the fight, built 2027-01-02 for the Underfall ledge fight, `tests/ledge_fall.rs`); 3. critters only if time allows. Branch `claude/combat-recovery`.

**The lookout's shelf, the edge fight · 2027-01-02** (owner: "a well timed dodge near the edge is a way to beat the fight ... high risk high reward"): **built and wired**: the shelf is land (`Pad::bank`), kind 29 sleeps on it, charges and goes over the lip, swept and beaten (`tests/underfall_ledge.rs`); **`underfall_seam` 34, `underfall_ledge` and `underfall_beast` green** (a low south kerb, [the ledge fight](places/underfall.md#the-lookouts-shelf-the-ledge-fight)); open: the lip rule (a connected lunge stops at the lip; test `#[ignore]`d until Combat lands it), pictures from the fighter's camera; a walking land animal is now stopped by a steep face (`Actor::keep_to_water`), for Combat to know. See [the ledge fight](places/underfall.md#the-lookouts-shelf-the-ledge-fight).

**The lake's beast · 2027-01-02** (owner: "swimming should be a nerve wracking moment ... something big and nasty in the water"; later "wanders around the deep waterways and is faster than you, tracking you any time you are in deep water"): BUILT in the simulation as the owner ruled, awaiting the lead's commit and a look in the game. Kind 15 (5.5 m, global genome `BEAST_GENOME`; bite knob 3.12x = 311) wanders a closed 936 m loop of the deep water (`breed::beast::LOOP`, 312 s a lap), is awake whenever a fighter is on the lake, is seen from the apron, swims at 4.2 m/s against a swimmer's 3.85, tracks any fighter swimming over 1.6 m of water from anywhere (round its loop where it cannot go straight), swims back to its loop, never goes for shallows or land, holds to 1.6 m of water. Table of seconds before the first bite in the [beast page](places/underfall-beast.md). Not yet seen in the running game, no sound, no art. `tests/underfall_beast.rs`.

**Evidence lead · 2027-01-02** — [first-hour evidence without human testers](first-hour/evidence.md): audited blind walks, the rig's measures, a count of on-screen text, the ten worst moments. Done on `claude/first-hour-evidence`: baseline, tastes, measures, text count, ten worst moments.

**Integration handover · 2026-12-31** — [First hour, combat, opening and release checks](integration-handover.md).
The integrated pass reached `main` at `5e53ec3fa` through [PR 268](https://github.com/michaelenew/video-game/pull/268). Knockdown and recovery ([brief](intent/recovery.md)) continue from there on `claude/combat-recovery`, merged whole from `codex/impact-recovery` ([branches](branches.md)). The [combat review](integration-handover.md#combat-review) records five verified job routes, the new practice response and the den warning. Check both cues with fresh players.

The full gate passed at `dc4b7c0fc`. Subsequent [development checks](../world/budgets/build.md) narrow local builds, checkpoint eligible passes and reuse repeated test setup. All 76 tests in the five focused programs passed. The full merge gate still covers release examples and every test.

[Fights worth coming back to](intent/fight-feel.md) sets the combat priority. See the [camp, hunt and crossing review](creatures/crossing-review.md) for how the approaches and fresh visits played out.

[Independent baseline rejections and required comparisons](intent/quality-evidence.md) govern the ongoing creative pass.
[First job and the freedom to hunt](intent/first-job.md) sets the first-hour priorities. Withhold player abilities until the owner reintroduces them.

**Quality review remains open after PR 263.** [Owner feedback and review duties](intent/intro-review.md#owner-review-after-pr-263--2026-12-30) cover Look, the reveal and blind testing.

**First priority for the opening** — [the playable tail lure](intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29). Make the later hunt convincing before recording the trap again.

[Gameplay design threads](roadmap/gameplay-threads.md) assigns the first hour, all 38 research items and eight calibration proposals to gameplay leads, with player observations to check.

**Previous combined playtest** on `main`. The first recorded fight and the solo ambush merged in #260 and #261.
For the latest pass, check out `main`, run `./scripts/cargo.sh run --release -p game --bin game` and choose **Story**. The coordinator verifies the
joined client and promotes tested changes. Keep the two streams active until their
own checks below pass. A request to see footage does not close either stream.

**Underfall pass breaker clock, 2027-01-02 (builder, uncommitted until the lead commits):** the real quarry as the pit's clock is built in `sim` ([place page](places/underfall.md), [quarry](first-hour/quarry.md)); the old fake-body crests are deleted. Open: drawing and sound of a pass in the game crate (not built or looked at), the existing heave `PIT_LINE` swells (first at about 2 min, breach at 6 min) run alongside it and have not been timed against it by a person, net `ggrs_synctest` not run. Root-hugging closed by `clock::ROOT` (a Recruit standing on its root is hit about 2 s after arriving); lake swimmer 0 blows is a separate, open vertical-reach hole.

## Integrated work and open checks

| Stream | What is in the integration branch | What to check next |
| --- | --- | --- |
| [First hunt](creatures/first-hunt.md) | The road, lookout, feeding herd, flank responses, plate and notch | [Fresh visits](creatures/crossing-review.md) found the hunt, including a ranged win. Revisit repeated kicks, the closed gate and practice feedback. |
| [Engine](engine.md) | Whole animal bodies at close range, eight live slots and the first pack records | Measure the view cost. Pack records alone do not make a group fight together. |
| [Underfall](places.md) | Six groups, low pods and [crossing fights](places/underfall-exchange.md) and [threat](places/underfall-threat.md) | The west bank heaves twice and splits. Check what a player sees and hears on a normal climb that may miss the second event. The crossing's hunters now chase a walker and mark heavy moves on the floor (built 2027-01-02, uncommitted): take pictures of the marks, and re-run `underfall_exchange 0 pass`. |
| [Progression](first-hour.md) | X at the captain leads the Recruit to Harrowgate; the class is earned there. X at the teacher starts training. Shift+X on the first course returns to camp. | After victory, X by the loose plate and X at a camp hunter earn the class and the notch. All five job journeys matched after reload at each stage. Check the next destination after hand-in. |
| [Morph](../world/systems/morph-in-play.md) | The standalone rig fed six meals. Story now starts alone, with an optional unformed companion at the wreck. | Check unaided discovery, walking past, first feeding, camera return and solo reload. |
| [Rig](operations.md) | Narrated walks, course diagnosis, the rating sheet, and timestamped visual review with `scripts/contact-sheet.py` | Use `tell journey champion` for wake to notch and `tell first-hour` for a staged summit to first warning. Compare with blind play. |

## Player outcomes

[Opening review](intent/intro-review.md) requires pacing, danger, surprise, convincing
sound and visible physical consequences that persist. Camera corrections alone leave
these obligations open.

- Advancement, step A (order changes) sim half built 2027-01-02 on `claude/camp-advancement`: the Recruit hunts alone, the plate handed to a Harrowgate camp hunter is the class; game half built (camp hunters drawn, `X  Hand over`, summit X leaves); tell, play and rig still read the old summit choice. Detail: [first hour](first-hour.md), [classes](classes.md).
- Advancement moment, step D: simulation half built 2027-01-02 (`Player::becoming`, `World::becoming`/`became`); the renderer's shared flash is built (`ascend.rs`); the sound cue (`crates/sound`, from `became`) is next. Detail: [classes](classes.md).
- [First-hour gameplay](first-hour.md) includes the wreck, [Recruit advancement](classes.md),
  companion, world continuity, underground activity, training, class core, hunt and saves.
  Check the guest path and a named hunter, preserve an optional companion and verify
  separate reloads at each proof stage. The practiced Champion journey to a notch took
  313.6 seconds. Assess discovery, pacing and enjoyment with fresh players. A short
  automated route does not establish an hour of compelling play.
- [Opening scene](first-hour/intro-scene.md) includes the recorded march, real upper-bowl fight,
  collapse and handoff. Story plays both recordings. Space skips to a lone Recruit.
  Check the full render, the unskipped transition and the first playable input.
  [The handoff test](../../crates/game/src/story/feed.rs) drives both takes on one
  client, checks the final camera samples, advances the Recruit on foot and
  compares the wake against a skip. Keep the live input check alongside it.
  `--scene` alone opens the old High Plane rehearsal.

## After the gameplay handoff

The owner scheduled the morph finish, continuity, underground gameplay, full opening, character builder and class progression. The owner subsequently deferred player abilities. See [first-hour delivery](roadmap/first-hour-delivery.md) for leads, existing work and acceptance checks.

## Additional work records

[Branches that hold work `main` does not](branches.md) lists what is live, dormant and merged.

Use the [standing roles](coordinating.md#standing-responsibilities) on every change.
These records describe work, regardless of who is currently assigned.

- [Shelf](../world/status/shelf.md) records early work on the tier above.
- The [art review](look-and-sound.md) remains open for tree scale, bowl composition, rupture and reveal. See the [art log](../world/status/look.md).
- [Creatures](creatures.md) covers generator design. See the [generator log](../world/status/creatures.md).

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

- Guest Story starts fresh. [Saved characters](first-hour.md#keeping-a-hunter) resume at the wreck or camp. Hunt milestones, the bag and later growth persist at camp. What follows the hunt is undecided ([roadmap](roadmap.md)).
- The refilling pool of animals agreed 2026-12-24 was never started ([roadmap](roadmap.md)).
- The committed animal table and saved skins have drifted from the generator (above).

## Keeping this page true

Whoever merges an offer, pauses a stream, or receives a ruling edits this page in the same commit.
A lead that changes what its stream has built updates its subject page ([creatures](creatures.md),
[places](places.md), and so on) in the commit it offers.
