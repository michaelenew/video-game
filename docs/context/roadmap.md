# Roadmap: what is planned and not built

What comes next, what is owed, what waits on the owner, and what must not be started. The near goal
is the owner's: "an hour of gameplay that I want to play and find compelling" (2026-12-23). The
planned first hour is only partly joined up, and nothing is planned yet for what follows the first
hunt. Built things are on the subject pages; this page is about what is not done. Last brought up to
date 2026-12-27.

Deeper pages: [the accepted world plan, what is left of it](roadmap/world-plan.md) ·
[proposals and requests not yet built, by subject](roadmap/proposals.md).

## 1. In hand now

See [streams.md](streams.md): the first hunt and the creature generator, the close camera, and the
fifth courses with their hints. Owner's direction: [intent.md](intent.md).

## 2. Next: agreed and in order (the way to a playable hour)

The order is the owner's of 2026-12-26 ([direction.md](../world/first-hour/direction.md), "What that
asks for" as changed by "challenge courses"). The step list is [plan.md](../world/first-hour/plan.md)
(a lead's plan, with older details). State per stage: [first-hour.md](first-hour.md).

| Step | State | What is left, and where |
| --- | --- | --- |
| 1. Climb out of the pit | BUILT | No person's timed climb of the newest layout is recorded (state not verified). |
| 2. Class choice at a camp at the top, all clicks at once | PAUSED, ON BRANCH `origin/claude/world-systems-choice` (2026-12-26, courses came first) | Re-land it; it lacks the long checks, a film and close looks: `docs/world/first-hour/choice-status.md` on that branch. |
| 3. Appear at the camp under the city wall, with no journey | OWED (the camp is BUILT) | Nothing joins the choice to the camp; arrival by road is not built ([harrow plan](../world/first-hour/harrow/README.md)). |
| 4. Courses: four basic and a fifth per class | BUILT, except four fifth courses ON BRANCH `claude/world-systems-fifths` | [first-hour/courses.md](first-hour/courses.md). More courses per class: ten PROPOSED to fill the gaps in [course-coverage](first-hour/course-coverage.md), none built, waiting on the owner. Nobody has played one by hand. |
| 5. One small first hunt | OWED; outline ON BRANCH `claude/world-first-hunt` | A generated quarry with a few smaller ones of its kind; owner picked body seed 33:5 (2026-12-27). See [first-hunt.md](creatures/first-hunt.md). |
| 6. After the hunt | NOT PLANNED | The hunt is the "license to go explore"; no page says what the player then does, or how the ten minutes of the plan become an hour. |

Also needed for a hand-over and not planned as steps: the story is not saved, so "Main menu" ends it
(`front.rs`); only course best times and trophies are kept (`records.rs` holds no class choice). The
next goal after "playable" is that the owner's brother wants to play it (2026-12-23).

## 3. Owed: agreed or asked for by the owner, no order

- **The creature moves under the earth as the player crosses the Underfall** (the owner, 2026-12-27; NOT BUILT in
  the Underfall; part of the first hour, which is the objective: "the monster under the underfall that is part of gameplay";
  in order after the first hunt and the courses: "another piece we need to bring in after the first hunt and courses
  are in a decent state"): "the traces as the player traverses the underfall. They're bopping around and suddenly it moving
  through carved new hills into the terrain". The parts exist behind developer switches for the paused intro
  (`--quarry`, `--heave`: [first-hour/intro-scene.md](first-hour/intro-scene.md)); nothing places them in the
  Underfall, and what is built cracks ground into plates along a fixed line, it does not raise a new hill.
- **The ground over the Underfall is a wood of giant trees** (the owner, 2026-12-27; backlog, not started): "we need
  to add the giant trees that are promised by the giant trunk sections, and the area should be wooded given all the
  roots that show below." [places/underfall.md](places/underfall.md).

- **A simpler camera** (the owner, 2026-12-27; "minor", "The camera works quite well for now, confirmed in
  playtest"; backlog, not started). The sphere's centre is always the character's centre of targeting. The zoom is
  set only by ground or a solid that would block the view of the player. Above the horizon the camera pulls into
  the player; below it, one smooth curve from through the player, to over their head, to pointing back at the
  player, in place of today's zones. The same degrees per mouse motion everywhere. The aim: "stuff goes where the
  crosshairs are" wherever the player is, sky and own feet included, with no region where behaviour changes
  sharply, and a calmer path in a jump. Code today: `crates/sim/src/camera.rs` ([engine/camera.md](engine/camera.md)).
- **Class-mechanic courses and coverage of the old tutorials** (2026-12-27; [intent](intent.md) §5): a course for
  each class's main mechanic and fine points; a table of every concept in the old tutorials against the course
  that teaches it ([first-hour/courses.md](first-hour/courses.md)).

| What | Asked | State and pointer |
| --- | --- | --- |
| A generator for places, from the Underfall's lessons | Owner 2026-12-27 | OWED. [places/underfall-lessons.md](places/underfall-lessons.md) |
| Creature generator: habitat for open country, then threat traits, after body detail by rule | Owner 2026-12-27 | In hand ([streams.md](streams.md)); the last two OWED. |
| Review of generated animals: cluster like ones, add missing body types (lizards, crocodilians, moles); fewer insect and spider forms in daylight | Owner 2026-12-27, "at some point" | OWED. [intent.md](intent.md) §5 |
| A standing pool of animals that refills, several of a kind, some not hostile | Owner 2026-12-24; agreed | OWED, never started: a permission check refused the lead's worker, which asked the owner. [pool-plan.md](../world/creatures/pool-plan.md) |
| Attacks and drawing for the magic schools other than stone | Owner 2026-12-19 (design accepted) | OWED. [magic design](../world/creatures/magic/design.md) |
| The five abilities: balance, cost, how they are earned and pressed | Owner 2026-12-22 and 26, "leaving the mechanics for later" | OWED; the moves exist on developer keys. [classes.md](classes.md) |
| Fifth and hard courses must show how to do their movement | Owner 2026-12-26 | Partly BUILT (hints); see [courses](first-hour/courses.md). |
| Rooms people can enter and leave freely | Owner 2026-12-23 | OWED. Design only: [0045](../design/exploration/0045_rooms_you_come_and_go_from.md), three questions for the owner at its end. |
| The Underfall loads in "a second or two" | Owner (quoted 2026-12-27) | OWED. Smaller mends and a one-page proposal: [load-at-build-time.md](../world/engine-wip/load-at-build-time.md) |
| Older requests: water creatures, a cave made by simulation, animals' marks, day and night, a morph that feels alive, the rig taking intent | Owner 2026-12-19 and 20 | Mostly OWED: [backlog table](roadmap/proposals.md#the-owners-backlog) |
| Housekeeping: screenshot tool install fix, worktree cleanup, a warm-up measure | Rig | OWED. [streams.md](streams.md) |

- **From the owner's play of the Underfall, 2026-12-28** ([intent](intent.md) section 5): species clusters in place of an
  animal every few metres; the start's shelves as a collapsed rubble pile; the bag introduced better; how to get the
  morph made clear; the seed pods made obvious to a new player; the slow frames coming up through the waterfall's hole.
  NOT STARTED.

- **From the owner's answer to the research, 2026-12-28** ([intent/feel-and-fun.md](intent/feel-and-fun.md)): OWED:
  a scoped plan for every row of "Broader than the rig stream" ("All your additions have a place"); the morph
  made hard to miss (BUILT 2026-12-28, ON BRANCH `claude/world-systems-morph`: at heel from the first second, a step
  and a ring and column of light each feeding, no egg, egg prose out; the camera zoom is the Engine seat's, NOT
  BUILT; [morph-in-play](../world/systems/morph-in-play.md)); species clusters and rubble at the wake ledges in the Underfall; the rig:
  spot checks (several readers, one narration, the same right answer), downtime and exploration told, numbers
  for fair and punishing, calibration against the owner's ratings and against published figures for other
  games; a second research pass (juice per action, failure and optional rewards, calibration figures, the
  schools reduced to fewer principles): WRITTEN 2026-12-28, [`juice-failure-calibration.md`](../design/juice-failure-calibration.md); its eight small next steps are PROPOSED, with the Rig lead.
- **Backlog from the same answer**: eggs placed in the Underfall and the long-term feeding of morphs; a rented
  machine with a real graphics card for profiling ("me profiling isn't going to scale"); the waterfall hole's
  slow frames ("a hard edge for the backlog"; the Engine lead's unbuilt mend: far surfaces cast no shadows
  while the fighter is above); trees poking through the Underfall's ceiling and other continuity holes.
- **After the first hour is polished** (the owner, 2026-12-28): the first cut of the abilities system, the intro
  cutscene with all it needs, and abilities working well between players, together.

## 4. Proposed, waiting on the owner's decision

Do not build these until the answer is in. [streams.md](streams.md) "Waiting on the owner" lists the
freshest ones (hint bar, re-baking the creature table, damage numbers, medals, the Dual mage's fifth
course); they are not repeated here.

| Question | Since | Where |
| --- | --- | --- |
| First hunt: the outline's five questions (quarry, watching hunter, harpoon, reward, the line) | 2026-12-27 | `docs/world/first-hour/first-hunt/outline.md` on `origin/claude/world-first-hunt` |
| What an animal drops and what it is made into (direction approved "let's do it", details not) | 2026-12-24 | [drops-proposal.md](../world/creatures/drops-proposal.md) |
| What happens when you lose a fight (three ways) | 2026-12-23 | [lost-fight](../world/lost-fight/README.md) |
| More "!" damage numbers (table rows 1-9 and 12; rows 10 and 11 refused) | 2026-12-26 | [special-hits.md](../world/numbers/special-hits.md) |
| Eight harmless cavern animals; fuller bodies for the thin rows (both partly acted on since) | 2026-12-24 | [harmless](../world/creatures/harmless-eight-proposal.md), [fuller](../world/creatures/fuller-bodies-proposal.md) |
| How hard the Brackenmaw is; the Blood mage's 160% against creatures | 2026-12-23 | [creatures log](../world/status/creatures.md) |
| The hurt hunter: may you give them a salve, and a line for one who climbs out; low hill or tall | 2026-12-24 | [underfall log](../world/status/underfall.md) |
| Quake and Tremor never hurt a creature; Cataclysm hurts only a creature | 2026-12-26 | [engine log](../world/status/engine.md) "The core cleanup" |
| How strong the quarry's roll is (the quarry itself is paused) | 2026-12-26 | [0046](../design/exploration/0046_ground_that_breaks.md) |
| The town's name ("Harrowgate" is a placeholder, as are other names) | 2026-12-26 | [intro script](../world/intro/script.md), end |
| What the place means (the story); the game still has no sense of "forward" | 2026-12-06 | [underfall-story.md](../world/underfall-story.md), [intent](../design/intent.md) §5 |

## 5. Floated by the owner, NOT decided: do not build

| Idea | Said | Pointer |
| --- | --- | --- |
| A gathering system (plants, stones) | 2026-12-24 | [intent.md](intent.md) §3; on hold |
| Hunter ranks and the hunter's guild; earning your way up with drops | 2026-12-23, 24 | [world-engagement.md](../design/plans/world-engagement.md), "the fantasy is the hunt" |
| Training monsters; deserting the hunt as a sandbox; advancing a class through creatures; several storylines colliding | 2026-12-23, "not for now" | same section |
| Breakable walls that need one large hit (bait a monster into them) | 2026-12-24, "future idea" | [intent.md](intent.md) §3 |
| A character screen; several characters | 2026-12-24 | [front-door](../world/front-door/README.md) §5; on hold |
| How advancement works with friends (can a late player carry you) | 2026-12-23, open | world-engagement.md, same section |
| Multiplayer as an item earned in the world (portals) | 2026-12-15, proposal | world-engagement.md §2g |
| A basic survival subsystem ("unclear yet"; the lead's call is provisionally none) | 2026-12-15 | [decision 0108](../world/decisions/0108_novice_and_looting_first_call.md) |
| Class advancement: subclasses (ice and lightning Elementalist), a sixth class, the Engineer | 2026-12-15 | [0039](../design/exploration/0039_class_advancement.md) |
| The progression model itself (sidegrades, gear with an early ceiling, or new parts of the character) | open | [intent](../design/intent.md) §4, [parked.md](../design/parked.md) |
| Shared world change ("many players' actions affect the next expansion"); a living, changing world | 2026-12-23 | [intent.md](intent.md) §3 |

- **Creature modes** (rage, in heat, territorial, guarding young): a binary change of state that changes the fight in
  kind and stays intelligible. The owner, 2026-12-28: "a binary change that qualitatively means 'more fighty' but changes the fight in a way that is more than just a dial ... on some creatures or all ... as long as we keep it intelligible."

## 6. Parked, paused or ruled out

| What | State, and why | Pointer |
| --- | --- | --- |
| The intro's cutscene, the quarry under the ground, the collapse into the pit | PAUSED by the owner 2026-12-26: not ready that week | [intro-scene.md](first-hour/intro-scene.md), [engine open work](engine/open-work.md) |
| The Shelf (second tier) and its premise "the Moorings" | PAUSED 2026-12-23 | [world-plan.md](roadmap/world-plan.md) |
| Equipment and progression design; a bow | PARKED 2026-09-09: classes first | [parked.md](../design/parked.md) |
| Hearth and the valley as the place to build on | SCRAP (2026-12-26): "Hearth sucks" | [places.md](places.md) |
| Thrown debris on hits | Ruled out 2026-12-25: the owner found it ugly | [hits](../world/hits/README.md) |
| Sizing any movement section to the Bulwark | Ruled out (2026-10-20); "not a real class" | `CLAUDE.md` |
- **Refactoring the hot spots** (one declaration per knob, a course declared in one place, moves per class): QUEUED until after the playtest's feedback, by the owner 2026-12-28; the list is [code-health.md](code-health.md). Includes: the Recruit shares the Champion's `Forms` for its grid state (the fix is a grid state both own, `Mechanic::Bare`) and the mantis habit code keys on the Champion's class number: [plan](../world/first-hour/class-advancement.md).

- **Owner 2026-12-28 (later): a mark where any move touches any surface**, as water splashes do now; and **measure sparse saving** (one saved state, longer replay) against today's save-every-frame before deciding anything. Both QUEUED; words in `intent/feel-and-fun.md` section 8.
