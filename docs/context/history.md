# History: what was built when, and how the intent changed

The project began on 2026-09-09 as a peer-to-peer arena fighter with six classes, became a co-op creature
hunting game, then a hand-built valley, then (from 2026-12-06) a fleet-built new world that starts in a roofed
pit. **The current belief (2026-12-27):** the fantasy is the hunt; the near goal is one compelling first hour
(pit, class choice, timed courses at a camp, one small hunt); creatures and places come from generators; the
valley is scrap. Current direction is in [intent.md](intent.md) and open work in [streams.md](streams.md);
this page says how it got there and which older documents no longer hold.

**Reading the record.** The newest dated ruling wins. Dates are the repository's. A cloud checkout may be
shallow (this one starts at 2026-10-19); `git fetch --unshallow` brings back the history from 2026-09-09.

## The eras

| Dates (2026) | Era, in one line | Deeper |
| --- | --- | --- |
| 09-09 to 09-11 | Old design notes imported; the combat kernel written; a deterministic Rust sim, rollback, a playable 3D arena and the tuning Oven. | [kernel](history/kernel-and-classes.md) |
| 09-11 to 09-29 | Classes fleshed out; one aiming model; browser build; second kits (Blood, Dual, Reaver, Bulwark); the Ridgeback, the first monster you climb; a sparring bot. | [kernel](history/kernel-and-classes.md) |
| 09-30 to 10-02 | Ten hand-built monsters with species tables, arenas as data, trophies, tempered rematches. | [valley](history/bestiary-valley-and-versus.md) |
| 10-03 to 10-08 | Rooms in the browser, jump courses, derived skies, forms and sound, replays. | [valley](history/bestiary-valley-and-versus.md) |
| 10-08 to 10-16 | The valley: one map of places, where the game starts; Great Wood, Spire, Deep, High Plane; wall jumps and ledge grabs; regions netcode. | [valley](history/bestiary-valley-and-versus.md) |
| 10-09 to 10-21 | Every class rebuilt "on three clicks", then rebuilt again from play; eight-fighter support; crossbreeding and roaming creatures. | [kernel](history/kernel-and-classes.md) |
| 10-20 to 10-29 | Bulwark set aside; versus stages and King of the Hill; drop-in rooms; skinned characters; tutorial halls; the sleeping-dragon mountain; a first opening (the Warden's tower). | [valley](history/bestiary-valley-and-versus.md) |
| 11-02 to 11-08 | Fight spaces measured in moves; the Warden's keep opening built; Dual mage and Blood mage rebuilt from play. No commits from 11-09 to 12-05. | [kernel](history/kernel-and-classes.md) |
| 12-06 to 12-15 | The world plan: a new world, built and playtested by a fleet of agents; the Underfall; the first owner play; throwaway "lures"; the caravan opening. | [world](history/world-plan-and-underfall.md) |
| 12-16 to 12-22 | The roofed pit and its one objective (the waterfall); creature generator; magic in creature bodies; swimming; the Novice, looting, the morph. | [world](history/world-plan-and-underfall.md) |
| 12-23 to 12-25 | The fantasy is the hunt, you are a recruit; main menu; HUD, damage numbers, hit effects; fuller animal bodies; intro script. | [hunt](history/hunt-and-first-hour.md) |
| 12-26 to 12-27 | The intro fight's parts built, then paused; challenge courses replace a step-by-step tutorial; the camp; the context index. | [hunt](history/hunt-and-first-hour.md) |

## Reversals: what used to be true

"Pointer" is where the newer belief is recorded. MINE marks my reading rather than a recorded ruling.

### The game and its story

| Used to be | Now | When | Pointer |
| --- | --- | --- | --- |
| A closed arena fighter, "No open world at launch" ([combat-kernel](../design/combat-kernel.md)). | A world of places to hunt in; versus is one mode. | 09-30 on | [world.md](../design/world.md), [plan](../design/plans/world-engagement.md) |
| The draw is a fighting game, a soulslike and an MMO spectacle, with progression and story open. | Those three still stand; on top of them "your objective is to hunt monsters", Monster Hunter-like. | 12-23 | [design/intent](../design/intent.md), plan §"the fantasy is the hunt" |
| The valley is the game's progression and where it starts. | "I actually really dislike the current valley design as 'progression'" (10-29); the Underfall is the default load (12-23); "We will pick the valley apart for scrap" (12-26). | 10-29 to 12-26 | [opening.md](../design/opening.md), [direction](../world/first-hour/direction.md) |
| Hearth is the town at the centre. | "Nope. Hearth sucks." Courses stand at a camp under a city wall. | 12-26 | [direction](../world/first-hour/direction.md) |
| The opening is a prison cell, a climb and the Warden. | A new world from scratch, the Underfall; the Warden's arena still loads. MINE that it replaces the Warden. | 12-06 | [plan](../design/plans/world-engagement.md) |
| You are a prisoner escaping a wrecked caravan (12-15). | "you are part of a hunt": a low-level recruit with a chain of command; escape stays a motive. | 12-23 | plan §"the fantasy is the hunt" |
| The base level is an open basin under a floating shelf; you leave riding the Strider. | A roofed pit with two holes; the one objective and exit is climbing the waterfall. | 12-16, 12-19 | plan §2g and §"the Underfall is the intro" |
| Larger is better: a basin 1.5 km across. | "Start dense"; "I would rather the space be interesting than big". | 12-08, 12-16 | plan §2, §2g |
| The first ten minutes have "No text, no marker, no voice". | A dying hunter gives orders; "the mainline path needs to be blindingly obvious"; on-screen hints. | 12-23 | plan §"the front door"; MINE that it replaces §2d |
| A side of the story is chosen from storytellers' proposals. | Never answered; the hunt premise took its place. MINE. | 12-23 | [for-the-owner](../world/for-the-owner.md), [underfall-story](../world/underfall-story.md) |

### Teaching a new player

| Used to be | Now | When | Pointer |
| --- | --- | --- | --- |
| Clicks introduced one at a time, in the yard before the Warden (never locked). | Tutorial halls, one a class, a room a click (10-23); not the new player's path any more. | 10-23 | [tutorials](../design/tutorials.md) |
| "we need the 3 click system introduced one piece at a time". | All clicks at once, then short timed courses of targets with best times and medals. | 12-26 | [direction](../world/first-hour/direction.md) |
| Jump courses found by machine search for a route. | Jump courses hand-authored for play (10-04); challenge courses written script first, "no machine search". | 10-04, 12-27 | [courses](../design/courses.md), [dictionary](../world/first-hour/courses/dictionary.md) |
| The intro cutscene is the week's goal. | "we can pause on the intro scene work for now". PAUSED, not dropped. | 12-26 | [intro-scene](first-hour/intro-scene.md) |

### Combat, movement, classes

| Used to be | Now | When | Pointer |
| --- | --- | --- | --- |
| "Abilities have no cooldowns", everything skill-gated, nothing big from nothing. | Bigger abilities on top of the clicks, limited per ability. The early absolutes were guards against power beating skill. | 12-20 | [0041](../design/exploration/0041_the_ability_layer.md), [intent](intent.md) §2 |
| Shift is the ability modifier; space plus a direction dodges. | Space jumps; shift plus a direction dodges and nothing else. | 09-11, 09-16 | [controls](../design/controls.md) |
| Going up can be a slow climb (vines, scramble, mantle). | "We tried it, it sucked. Climbing means jumping and dashing." Vines and scramble removed; every edge is a hold. | 10-16, 12-15, 12-23 | plan §2g, [valley](../design/valley.md) |
| Six classes, the Bulwark among them (and before it the Gatekeeper). | Five. The Bulwark is out of movement (10-20), off the picker (10-21), "No bulwark ever. It isn't a real class." (12-25). | 10-20 to 12-25 | [kits](classes/kits.md), [gatekeeper](../design/gatekeeper-retirement.md) |
| Each class has a shift kit of six abilities, then a `Q`/`E` kit. | Three clicks (tap, hold, air, takeoff) plus keys. | 10-09 | [0007](../design/exploration/0007_core_kits.md) |
| Gear is parked; then weapons would change the clicks. | Equipment gates abilities, not clicks; drops are armour, weapons, enchantments. | 12-20, 12-24 | [parked](../design/parked.md), [0041](../design/exploration/0041_the_ability_layer.md) |
| Later moves can be bigger versions of earlier ones. | "No waste": advancement is a difference in kind. | 12-23 | [design/intent](../design/intent.md) §1 |
| Classes are swapped freely. | "you build your character then fight with that character"; fast switching is a developer feature. | 12-24 | coordinator log 12-24 17:00 |
| Online adds no input delay. | Input delay of 2 frames by default, settable in the Esc menu. | 10-06, 10-22 | git log, [engine](engine.md) |

### Creatures, places, looks, process

| Used to be | Now | When | Pointer |
| --- | --- | --- | --- |
| Each monster is specified and hand-built (ten in one push). | Those are proofs of mechanics; the world needs far more, from a generator: "build the thing that builds the thing". | 12-06, 12-17 | [creatures](creatures.md) |
| Animals are designed for plausibility. | "animals participate in the same rules all the classes do" (magic in the body plan, clustered by place). | 12-12, 12-19 | [lead-brief](../world/lead-brief.md) |
| Animals judged from box sheets. | "Animal proposals are judged with full skin." | 12-27 | [intent](intent.md) §1 |
| A killed kind stays dead; one home a kind. | A standing pool that refills. OWED. | 12-24 | [intent](intent.md) §4 |
| Places are hand-placed. | Rules with knobs, then tune; a place generator is owed. | 12-16, 12-27 | [places](places.md) |
| Signs of intent (the coordinator's "rule for every place"). | "This is a tool in the tool box", not a quota. | 12-19 | plan §"signs of intent" |
| The brushed painted look is the default. | Opt-in (`--look brushed`): too dear to play. | 10-15 | [painting](../design/painting.md) |
| Six leads at once. | One, then two, then paced by the usage limit; leads only steer. | 12-06 on | plan §7g |
| "The smallest change that does the ask" (12-26). | "the smallest possible change and the smallest good change are different, and we need good". | 12-27 | [intent](intent.md) §1 |

## Older documents that mislead: check this before quoting one

| Document | Status |
| --- | --- |
| [docs/archive/](../archive/README.md) | 2016-2019 source notes. Reference only; `design/` wins. |
| [design/opening.md](../design/opening.md) | The Warden opening. Superseded by the plan §2g and first-hour direction. Its §0-§3 still record why. |
| [plans/world-engagement.md](../design/plans/world-engagement.md) §2-§2d, §8 | The open basin, the Strider, the silent first ten minutes and the phase order predate the pit, the hunt and the courses. Read the dated sections (§2g on) first. |
| [design/world.md](../design/world.md), [valley.md](../design/valley.md), [atlas.md](../design/atlas.md) | Describe the valley truthfully as code; as direction, scrap. |
| [design/README.md](../design/README.md) | The design map; lags the newest kits and the world work. |
| [world/first-hour/plan.md](../world/first-hour/plan.md) | "You never fail a course" is superseded by courses that send you back. |
| [world/for-the-owner.md](../world/for-the-owner.md) | Questions of 12-06; the roofed pit and the hunt overtook them (MINE). Not the current list: see [streams](streams.md). |
| [design/defense.md](../design/defense.md), [bulwark.md](../design/bulwark.md) | Shield as a slot any class fills; it is the Bulwark's mechanic only, and no guard meter exists. |
| [design/exploration/](../design/exploration/SUMMARY.md) | Numbered notes; a later one on the same subject wins, and some numbers are used twice (0005, 0015, 0016, 0039). |
| [design/review.md](../design/review.md) | The bestiary review of 10-01, before most kit rewrites. |

## Where the dated record lives

- Feel and tuning, what was tried and reverted: [feel-log.md](../design/feel-log.md) (12,000 lines, oldest first; grep it).
- The world's rulings in the owner's words: [the plan](../design/plans/world-engagement.md) §2g on, and [lead-brief](../world/lead-brief.md).
- What merged and why, 12-06 on: [coordinator log](../world/status/coordinator.md) (`grep "^## "`).
- Asked for and not yet done: [backlog](../world/backlog.md). Engineering choices: [world/decisions](../world/decisions/).
