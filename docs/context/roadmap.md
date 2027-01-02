# Roadmap: what is planned and not built

[Owner direction, 2026-12-29](principles.md) — The unformed morph waits in the wreck. Older descriptions of a starting follower describe superseded behaviour.

[Gameplay design threads](roadmap/gameplay-threads.md) assigns the first hour, all 38 research items and eight calibration proposals to gameplay leads, with player observations to check.

What comes next, what is owed, what waits on the owner, and what must not be started. The near goal
is the owner's: "an hour of gameplay that I want to play and find compelling" (2026-12-23). The
planned first hour is only partly joined up, and nothing is planned yet for what follows the first
hunt. Built things are on the subject pages; this page is about what is not done. See [first-hour delivery](roadmap/first-hour-delivery.md) for the current commitments and checks.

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
| 2. Class choice at the summit | Integrated from `world-systems-camp` | Check the view of the captain and the hunters ([choice status](../world/first-hour/choice-status.md)). |
| 3. Arrive at the camp under the wall | Connected on the first-hour branch | Verify the camera and the route from arrival to the teacher in a human run ([Harrowgate](../world/first-hour/harrow/README.md)). |
| 4. Class courses | Basic and fifth courses integrated | Check teaching, hints and medal feedback in play ([courses](first-hour/courses.md)). |
| 5. One small first hunt | Seed 33:5 is placed on arrival in Harrowgate | Check the warning, openings and recovery after defeat for each class ([hunt](creatures/first-hunt.md)). |
| 6. After the hunt | NOT PLANNED | The hunt is the "license to go explore"; no page says what the player then does, or how the ten minutes of the plan become an hour. |

Guest Story ends at the main menu. [Named hunters](first-hour.md#keeping-a-hunter)
resume at the wreck before graduation or at camp with their class, companion, parts and hunt progress.
The next goal after "playable" is that the owner's brother wants to play it (2026-12-23).

## 3. Owed: agreed or asked for by the owner, no order

- **Land ships: the expedition's vessels, bigger and worked by hand** (the owner, 2027-01-02; "probably an eventual
  thing"; NOT BUILT, queued with the arrival's terrain as the next refinements to the arrival scene and the opening
  cinematic): "In the story you're coming in as part of the caravan with the hunters." "I think I want to lean into
  the 'land ships' element of these larger whaling style expeditions. The ships should be bigger with some obvious
  form of locomotion. Not wooden (or at least with material metal reinforcements) and much more substantial than the
  one used in the intro. I think that we'd want whatever the locomotion form to be manually controlled like the sails
  and rudder on a ship, so that there are analogs of 'raising sails' and 'docking' that require a flurry of activity.
  I wouldn't mind as well if the ships hiver by default but can become a land bound skid, but not sure. The thing we
  lose from a ship is that land is below you, so there's minimal threat or consequence to falling off unless you're
  high up (so hovering may solve this)". Undecided by the owner: hovering. Scope: the caravan, the opening cinematic,
  the arrival at Harrowgate.
- **The arrival's terrain and first view** (the owner, 2027-01-02: "call the intro piece good enough, with the terrain
  and whaling fantasy work queued"): the east arrival stands as built (`harrow::ARRIVAL`); a study of closer and
  higher first views is [camp-before-the-hunt.md](../design/plans/camp-before-the-hunt.md) §8, on
  `claude/camp-advancement` until merged. Not this week.
- **The creature moves under the earth as the player crosses the Underfall** (the owner, 2026-12-27; NOT BUILT in
  the Underfall; part of the first hour, which is the objective: "the monster under the underfall that is part of gameplay";
  in order after the first hunt and the courses: "another piece we need to bring in after the first hunt and courses
  are in a decent state"): "the traces as the player traverses the underfall. They're bopping around and suddenly it moving
  through carved new hills into the terrain". The parts exist behind developer switches for the opening scene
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
  made hard to miss (Story now starts alone, with an optional unformed creature at the wreck. Check the
  first interaction, first meal and camera return in the joined client. See [morph-in-play](../world/systems/morph-in-play.md)); species clusters and rubble at the wake ledges in the Underfall; the rig:
  spot checks (several readers, one narration, the same right answer), downtime and exploration told, numbers
  for fair and punishing, calibration against the owner's ratings and against published figures for other
  games; a second research pass (juice per action, failure and optional rewards, calibration figures, the
  schools reduced to fewer principles): WRITTEN 2026-12-28, [`juice-failure-calibration.md`](../design/juice-failure-calibration.md); its eight small next steps are PROPOSED, with the Rig lead.
- **Backlog from the same answer**: eggs placed in the Underfall and the long-term feeding of morphs; a rented
  machine with a real graphics card for profiling ("me profiling isn't going to scale"); the waterfall hole's
  slow frames ("a hard edge for the backlog"; the Engine lead's unbuilt mend: far surfaces cast no shadows
  while the fighter is above); trees poking through the Underfall's ceiling and other continuity holes.
- **Once the gameplay is ready for others to try** (the owner, 2026-12-28): the first cut of the abilities system, the intro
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
| How strong the quarry's roll is (the quarry is scheduled after the playtest milestone) | 2026-12-26 | [0046](../design/exploration/0046_ground_that_breaks.md) |
| The town's name ("Harrowgate" is a placeholder, as are other names) | 2026-12-26 | [intro script](../world/intro/script.md), end |
| What the place means (the story); the game still has no sense of "forward" | 2026-12-06 | [underfall-story.md](../world/underfall-story.md), [intent](../design/intent.md) §5 |

## 5. Floated by the owner, NOT decided: do not build

| Idea | Said | Pointer |
| --- | --- | --- |
| A gathering system (plants, stones) | 2026-12-24 | [intent.md](intent.md) §3; on hold |
| Hunter ranks and the hunter's guild; earning your way up with drops | 2026-12-23, 24 | [world-engagement.md](../design/plans/world-engagement.md), "the fantasy is the hunt" |
| Training monsters; deserting the hunt as a sandbox; advancing a class through creatures; several storylines colliding | 2026-12-23, "not for now" | same section |
| Breakable walls that need one large hit (bait a monster into them) | 2026-12-24, "future idea" | [intent.md](intent.md) §3 |
| How advancement works with friends (can a late player carry you) | 2026-12-23, open | world-engagement.md, same section |
| Multiplayer as an item earned in the world (portals) | 2026-12-15, proposal | world-engagement.md §2g |
| A basic survival subsystem ("unclear yet"; the lead's call is provisionally none) | 2026-12-15 | [decision 0108](../world/decisions/0108_novice_and_looting_first_call.md) |
| Class advancement: subclasses (ice and lightning Elementalist), a sixth class, the Engineer | 2026-12-15 | [0039](../design/exploration/0039_class_advancement.md) |
| Pacing and cost of ability unlocks, gear curves and build choices | details open within the 2026-12-30 direction | [intent](../design/intent.md) §4, [parked.md](../design/parked.md) |
| Shared world change ("many players' actions affect the next expansion"); a living, changing world | 2026-12-23 | [intent.md](intent.md) §3 |

- **Creature modes** (rage, in heat, territorial, guarding young): a binary change of state that changes the fight in
  kind and stays intelligible. The owner, 2026-12-28: "a binary change that qualitatively means 'more fighty' but changes the fight in a way that is more than just a dial ... on some creatures or all ... as long as we keep it intelligible."

## 6. Parked, paused or ruled out

| What | State, and why | Pointer |
| --- | --- | --- |
| The Shelf (second tier) and its premise "the Moorings" | PAUSED 2026-12-23 | [world-plan.md](roadmap/world-plan.md) |
| Equipment and progression design; a bow | PARKED 2026-09-09: classes first | [parked.md](../design/parked.md) |
| Hearth and the valley as the place to build on | SCRAP (2026-12-26): "Hearth sucks" | [places.md](places.md) |
| Thrown debris on hits | Ruled out 2026-12-25: the owner found it ugly | [hits](../world/hits/README.md) |
| Sizing any movement section to the Bulwark | Ruled out (2026-10-20); "not a real class" | `CLAUDE.md` |
- **Refactoring the hot spots** (one declaration per knob, a course declared in one place, moves per class): QUEUED until after the playtest's feedback, by the owner 2026-12-28; the list is [code-health.md](code-health.md). Includes: the Recruit shares the Champion's `Forms` for its grid state (the fix is a grid state both own, `Mechanic::Bare`) and the mantis habit code keys on the Champion's class number: [plan](../world/first-hour/class-advancement.md).

- **Owner 2026-12-28 (later): a mark where any move touches any surface**, as water splashes do now; and **measure sparse saving** (one saved state, longer replay) against today's save-every-frame before deciding anything. Both QUEUED; words in `intent/late-december.md`.
