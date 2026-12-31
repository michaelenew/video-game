# Tests for creatures, drops and broken ground

One line each; files are `crates/sim/tests/<name>.rs`. Summaries are from each file's header. None was run for this
page. Run a few with `./scripts/test-all.py -p sim --only <name>,<name>`. Combat and class tests are in
[sim-combat.md](../sim-combat.md). Back to [sim-world](../sim-world.md).

## Generator

| Test | Holds |
| --- | --- |
| `breed` | builder rebuilds the cast, lineages drift |
| `generate` | score, grid, search and baked table (the table check is ignored and fails) |
| `flesh` | who wears flesh and what holds |
| `posture` | plans stand balanced |
| `limbs` | legs and abdomen clear |
| `knees` | foreleg knees bend one way |
| `paws` | two joints a leg, flat paw |
| `strides` | slowest gait walks like an animal |
| `motion` | gaits and move contract |
| `vocab` | long neck, lean, sail, frill |
| `figures` | two look-alike measures |
| `burrow` | burrowing as a passed trait |
| `schools` | magic schools and looks |
| `stone` | stone attacks are told and dodgeable |
| `duel` | a bred creature against a fighter |
| `ecology` | web and baked placement |
| `marks` | Den mouths on dry ground clear of the paths, within the ford guard’s reach |
| `herd` | Shelf herds |
| `swarm_flow` | swarm members move with their middle |

## Bred creatures in the world

| Test | Holds |
| --- | --- |
| `bred_world` | pool size, wake and rest, rollback |
| `bred_wood` | Great Wood rows |
| `bred_abilities` | every ability reaches them |
| `bred_cost` | frame cost measurement |
| `afford` | ignored-clock measurement of many small creatures |
| `struck` | a struck creature reacts |
| `chase_ends` | Only contact in `trade_with_the_bred` refreshes pursuit. An active strike can miss. Test reacquisition in front of the sight-only hunter, since a change of den can turn it away. |
| `after` | after a hunt |
| `carcasses` | no carcass removed in sight |
| `no_pops` | nothing appears or vanishes on screen |
| `teacher` | the dodge-teaching animal |
| `builder` | which kind built the spiral |
| [`short_bodies`](../../../../crates/sim/tests/short_bodies.rs) | Level swings dip to short bodies. A plain Reave lands one full cut at the current creature share. Check mark placement and expenditure separately in [`first_job`](../../../../crates/sim/tests/first_job.rs). |
| `quarry` | Tail fights and solo replay checksums. In seed 3 the hunter clears a round sweep by 22 cm, lands a swing and is hit a frame later. |
| `quarry_cost` | its frame cost |
| `quarry_line` | the tail on its line |

## Hand-built creatures and machinery

| Test | Holds |
| --- | --- |
| `species` | species as data |
| `monster` | creature and standing on one |
| `hunted` | the Ridgeback chases |
| `ridgeback_pin` | Ridgeback pinned bit for bit |
| `family` | body families |
| `gnawers` | pack takes turns |
| `critters` | small bodies and aiming at them |
| `hornback` | herd and rocks |
| `mireback` | tar, fire, buck |
| `sandmaw` | under-sand rules |
| `pair` | the two cats |
| `broodmother` | sacs, brood, web |
| `veilstalker` | pinned rules |
| `mantis` | pinned rules |
| `galewing` | pinned rules |
| `siegeshell` | pinned rules |
| `opening` | the Warden opening |
| `brackenmaw` | registered, den, tells |
| `take` | Brackenmaw takes a Lakestilt |
| `thread` | its way home and trail |
| `lakestilts` | herd life |
| `underfall_herd` | herd on the lake |
| `meadow` | far animals outside the snapshot |
| `tempers` | rematches are cleverer |
| `hazards` | floor hazards |
| `senses` | perception |
| `objectives` | defended things |
| `lore` | the hunt's snapshot room |

## Morph, drops, salvage

| Test | Holds |
| --- | --- |
| `morph` | egg and trophies change it |
| `morph_meal` | every part fed is visible |
| `morph_seat` | morph in the snapshot |
| `appetite` | when it eats, what a meal lends |
| `keep` | eggs and trophies in the valley |
| `kills` | a kill leaves a part |
| `salvage` | Novice kit rules |
| `novice_death` | what a Novice keeps |

## Ground that breaks and the cart

| Test | Holds |
| --- | --- |
| `heave` | plates stay broken, two machines agree |
| `heave_carry` | harsher settings carry bodies safely |
| `heave_clods` | thrown earth |
| `heave_trees` | trees topple |
| `heave_tail` | the quarry's tail drives the breaking |
| `cart` | stood on, hauled, turned |
| `irons` | fired, held, cut |
