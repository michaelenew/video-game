# The specifications in `docs/design/`

One line each. Dates are 2026 and are the document's own where it has one. States were judged from
front matter and context, not line by line ([how](../documents.md)). "Unplayed" means no person
has judged it.

## Direction and standards

| Document | What it is | Date | State |
| --- | --- | --- | --- |
| [README](../../design/README.md) | The map of the design: settled rules, roster, creatures, document table, open items. | 12-20 | PARTLY STALE: start of game, crate count, opening, newest work. |
| [intent](../../design/intent.md) | What the game is for; progression still open. | 10-17, later notes | CURRENT; [context intent](../intent.md) has newer rulings. |
| [delivery](../../design/delivery.md) | D1-D7: stages, play check, report. | 11-02 | CURRENT |
| [level-design](../../design/level-design.md) | L1-L13 for any place. | 11-02 | CURRENT |
| [monster-design](../../design/monster-design.md) | M1-M6 for any creature. | 11-02 | CURRENT |
| [fight-spaces](../../design/fight-spaces.md) | A fight space sized in the classes' reaches and jumps. | 11-02 | CURRENT (front matter says proposed; stages rebuilt to it) |
| [opening](../../design/opening.md) | Prison, climb, first fight. | 10-29, 11-02 | SUPERSEDED BY plan §2g and [direction](../../world/first-hour/direction.md) |
| [parked](../../design/parked.md) | Progression and equipment, deferred. | 09-09, note 10-17 | PARTLY STALE: see intent §4 and [0041](../../design/exploration/0041_the_ability_layer.md) |

## Combat and classes

| Document | What it is | Date | State |
| --- | --- | --- | --- |
| [combat-kernel](../../design/combat-kernel.md) | No cooldowns, time to kill, repeat lockout. | 09-09 | CURRENT for the core; cooldowns under review for the ability layer (12-20) |
| [controls](../../design/controls.md) | Input grammar, walls and ledges, per-class inputs. | 09-10 on | PARTLY STALE: older per-class sections are marked superseded in place; ledges and walls current |
| [ability-spec](../../design/ability-spec.md) | The format a kit is written in. | 09-09 | state not verified (status "proposed") |
| [aiming](../../design/aiming.md) | The one raycast and the kinds of ability. | 09-12 on | CURRENT (enforced by `tests/one_aim.rs`) |
| [defense](../../design/defense.md) | Dodge, block, parry. | 09-09, audit 09-15 | PARTLY STALE: flags itself that the guard meter and shield-as-equipment were not built |
| [stun](../../design/stun.md) | Knockback and hit reaction between fighters. | 10-21 | CURRENT, unplayed |
| [champion](../../design/champion.md) | Why the class is what it is; forms and chain. | 09-10 on | PARTLY STALE: rework of 10-12 is in [the kit](../../design/kits/champion.md) |
| [bulwark](../../design/bulwark.md), [bulwark-v2](../../design/bulwark-v2.md) | The shield class and its "battery" version. | 09-09, 09-23 | HISTORY for planning: the class is off the roster; code stays |
| [elementalist](../../design/elementalist.md) | How stones behave in versus. | 09-09 | state not verified |
| [elementalist-v2](../../design/elementalist-v2.md) | Charging, Updraft, lit stones. | 09-30 | PARTLY STALE: inputs moved to three clicks 10-09 (kit) |
| [blood-mage](../../design/blood-mage.md) | Her v1 kit. | 09-23 | SUPERSEDED BY [kits/blood-mage](../../design/kits/blood-mage.md) |
| [dual-mage](../../design/dual-mage.md) | Two bars; the specification, with dated notes on top. | 09-23 to 11-08 | PARTLY STALE: read the notes at the top first; the body below them predates 11-04 |
| [dual-mage-v2](../../design/dual-mage-v2.md) | The argument the two bars came from. | 09-23 | HISTORY (folded into dual-mage) |
| [shadow-reaver-v2](../../design/shadow-reaver-v2.md) | The shadow's marks and cash-in. | 09-23 | PARTLY STALE: later passes in [the kit](../../design/kits/shadow-reaver.md) |
| [gatekeeper-retirement](../../design/gatekeeper-retirement.md) | Why that class was cut. | 09-09 | HISTORY |
| [sparring](../../design/sparring.md) | The sparring bot. | 09-26, 10-20 | CURRENT, unplayed |
| [tutorials](../../design/tutorials.md) | A hall a class. | 10-23 | CURRENT as a feature; no longer the new player's path |
| [feel-log](../../design/feel-log.md) | What was tried and reverted. About 12,000 lines; grep. | living | CURRENT as a record; old entries are HISTORY |

## Creatures

| Document | What it is | Date | State |
| --- | --- | --- | --- |
| [bestiary](../../design/bestiary.md) | The contract and the hand-built cast. | 09-30 | PARTLY STALE: predates generated creatures; the contract holds |
| [species](../../design/species.md) | A creature as a table; recipe for adding one. | 10-01 | CURRENT for hand-built; bred ones are elsewhere |
| [monsters](../../design/monsters.md) | The Ridgeback: climb, ride, brain, measurement. | 09-11 to 10-01 | state not verified |
| [critters](../../design/critters.md) | Small bodies and packs. | 10-01 | CURRENT |
| [hazards](../../design/hazards.md) | Floor hazards, senses, falls, defended things. | 10-01 | CURRENT |
| [review](../../design/review.md) | How to start each fight; open questions by ID. | 10-01 | PARTLY STALE: numbers predate kit rewrites |

## World, look, sound, machinery

| Document | What it is | Date | State |
| --- | --- | --- | --- |
| [world](../../design/world.md) | Arena picker, trophies, tempers, the morph. | 09-30, notes to 12-22 | PARTLY STALE: the world is now the Underfall plan |
| [valley](../../design/valley.md) | The valley's specification. | 10-08 on | PARTLY STALE: "game starts here"; valley is scrap as a base |
| [atlas](../../design/atlas.md) | One map in tiles; drifts, land. | 10-09 | CURRENT machinery; place count disagrees with CLAUDE.md |
| [arenas](../../design/arenas.md) | An arena as a table; rims; recipe. | 10-01 | CURRENT |
| [courses](../../design/courses.md) | JUMP courses (not the challenge courses). | 10-03, 10-04 | CURRENT, unplayed |
| [versus](../../design/versus.md) | Duel stages and King of the Hill. | 10-21, 11-02, 11-03 | CURRENT, unplayed |
| [architecture](../../design/architecture.md) | Crates, simulation, budgets, renderer costs. | 09-10 on | PARTLY STALE possible in the crate list; frame budget current |
| [regions](../../design/regions.md) | Overlapping checksum regions. | 10-02, 10-14 | CURRENT |
| [replays](../../design/replays.md) | Saving and judging a fight a person played. | 10-08, 10-10 | CURRENT |
| [web](../../design/web.md) | The browser build. | 09-14 on | PARTLY STALE possible (rooms of two); not verified |
| [sound](../../design/sound.md) | Sound derived from numbers; §7 listening list. | 10-08 | CURRENT, unheard |
| [animation](../../design/animation.md) | Skeleton, clips, baking. | 09-11 on | state not verified; skinned characters came later (cast-look) |
| [cast-look](../../design/cast-look.md) | The owner's rules for characters; painting recipe. | 10-20 to 10-22 | CURRENT |
| [forms](../../design/forms.md) | What a box is drawn as. | 10-08, 10-09 | CURRENT |
| [painting](../../design/painting.md) | The painted looks and what failed. | 10-15, 10-16 | CURRENT; the look is opt-in |
