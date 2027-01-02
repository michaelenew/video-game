# Game outcomes and open work

**This week · from 2027-01-02** — [one question for every stream](intent/focus-week.md): is the first hour challenging, clear and compelling? Knockdown, two hand-tuned fights, one advancement moment, and evidence. It also lists what waits.

**Combat lead, 2027-01-02 (coordinator's order):** 1. the fighter fall finished (repeat-launch rule, light pokes, hunt numbers, films, gate, offer); 2. then the Underfall's small bred kinds thrown and floored by the same rule, in existing `Live` fields (act 4), size deciding, the large quarry exempt, agreed with the Fights lead first (sim built 2027-01-02, awaiting review and the view's pose: [small animals are thrown](creatures/knockdown-by-kind.md#small-animals-are-thrown); a bred body that runs off an edge falls and a land one in deep water is swept out of the fight, built 2027-01-02 for the Underfall ledge fight, `tests/ledge_fall.rs`); 3. critters only if time allows. Branch `claude/combat-recovery`.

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

## Integrated work and open checks

| Stream | What is in the integration branch | What to check next |
| --- | --- | --- |
| [First hunt](creatures/first-hunt.md) | The road, lookout, feeding herd, flank responses, plate and notch | [Fresh visits](creatures/crossing-review.md) found the hunt, including a ranged win. Revisit repeated kicks, the closed gate and practice feedback. |
| [Engine](engine.md) | Whole animal bodies at close range, eight live slots and the first pack records | Measure the view cost. Pack records alone do not make a group fight together. |
| [Underfall](places.md) | Six groups, low pods and [crossing fights](places/underfall-exchange.md) | The west bank heaves twice and splits. Check what a player sees and hears on a normal climb that may miss the second event. |
| [Progression](first-hour.md) | X at the captain leads the Recruit to Harrowgate; the class is earned there. X at the teacher starts training. Shift+X on the first course returns to camp. | After victory, X by the loose plate and X at a camp hunter earn the class and the notch. All five job journeys matched after reload at each stage. Check the next destination after hand-in. |
| [Morph](../world/systems/morph-in-play.md) | The standalone rig fed six meals. Story now starts alone, with an optional unformed companion at the wreck. | Check unaided discovery, walking past, first feeding, camera return and solo reload. |
| [Rig](operations.md) | Narrated walks, course diagnosis, the rating sheet, and timestamped visual review with `scripts/contact-sheet.py` | Use `tell journey champion` for wake to notch and `tell first-hour` for a staged summit to first warning. Compare with blind play. |

## Player outcomes

[Opening review](intent/intro-review.md) requires pacing, danger, surprise, convincing
sound and visible physical consequences that persist. Camera corrections alone leave
these obligations open.

- Advancement, step A (order changes) sim half built 2027-01-02 on `claude/camp-advancement`: the Recruit hunts alone, the plate handed to a Harrowgate camp hunter is the class; game half built (camp hunters drawn, `X  Hand over`, summit X leaves); tell, play and rig still read the old summit choice. Step E built: the lit way (two looks for the owner to choose, one constant `camp::guidance::WAY_LOOK`: hunters' lit stakes with a crest banner (default) or amber lozenges with a crest diamond; `--way lozenges` tries it; `--way none` draws no way, for if blind players find the hunt unaided) from the bend (not through the camp: the east arrival, 2027-01-02, walks a through road first, [plan](../design/plans/camp-before-the-hunt.md) section 7) to the saddle crest, and with the plate held back from anywhere to the camp's hunters (`World::harrow_hunt_way`, `harrow_way_back`), no text, roadside hunter's line removed; the opening look faces it, human walk owed. After the notch (2027-01-02): the teacher teaches the new class at once (tested for every mover; a Recruit at the teacher now has `first_cuts` too, 2027-01-02), the summit's `[X] Go with the column` now stands alone in the captain's reach (`voice.rs`). **The camp fire's rest** built 2027-01-02 (the 'bonfire deal', `sim::fire`, `tests/camp_fire.rs`): still by the fire for 90 frames = full health and the first hunt's animal whole at once at any distance; refused in a fight (a hit in the last 180 frames, the animal on a chase, or within its leash); flare and glow drawn by `rest.rs`, sound cue owed. Detail: [first hour](first-hour.md), [classes](classes.md).
- **The camp answers the Recruit, without text** (builder, 2027-01-02, `claude/camp-advancement`): (a) BUILT: the captain is walkable-to and seen from the through road (fence run shortened, teacher and captain 3 m south of the board) and a Recruit within 8 m gets a turn and an arm out toward the saddle, each approach, 3.5 s (`game/src/camp/captain.rs`, [8 m](../world/first-hour/answers/captain_8m.jpg), [4 m](../world/first-hour/answers/captain_4m.jpg)); (a2) BUILT: each veteran, within 7 m of a Recruit, does the class's move once bigger than a Recruit's (`game/src/camp/show.rs`, [pictures](../world/first-hour/answers/README.md); drawn only). (b) SUPERSEDED 2027-01-02 by the Recruit's course `first_cuts` (the teacher's X starts it, [courses](first-hour/courses.md)); the practice post below is not needed unless the owner asks: a practice post the Recruit's spear answers like a hit; plan: post = flagged critter in a camp `pack` (needs `standing_course` told apart from a bare pack, a health that drops so `view::hits` flashes it, its mesh in `game/src/targets.rs`), two at the yard mouth, rock and chip as an animal's.
- Advancement moment, step D: simulation half built 2027-01-02 (`Player::becoming`, `World::becoming`/`became`); the renderer's shared flash (`ascend.rs`, column of light) and the sound cue (`sound::patch::Ascend`, from `became`) are built; the owner judges it from a film with sound (`scripts/advancement-film.sh`, [Champion](../world/first-hour/advancement/advancement_champion.mp4), [Reaver](../world/first-hour/advancement/advancement_reaver.mp4)); the flash is drawn beside and round the new body, never over it. Coordinator's critique met 2027-01-02: camp hunters are veterans at their own crafts and spread out, the new body is not their twin ([wide](../world/first-hour/advancement/camp_wide_from_the_road.jpg)); the films above were rerun 2027-01-02 after it (the Recruit holds the spear before the press; it is gone and the class body drawn after; the Reaver's dark coat is the weakest read beside its hunter). Detail: [classes](classes.md).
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
