# Code: `crates/hunt` (the bots that play)

Scripted players that stand in for a person, and the reports that judge a fight or a course. Not
part of the simulation, but the game links it (the sparring bot). BUILT. Paths are under
`crates/hunt/`. Tests: `./scripts/test-all.py -p hunt`. How good the fights are: [creatures](../creatures.md), [classes](../classes.md).

## Source (`src/`)

| File | Lines | What it holds | Main items |
| --- | --- | --- | --- |
| `lib.rs` | 510 | The hunter against a species, and its reaction delay. | `Hunter`, `Intent`, `REACTION` |
| `class.rs` | 1,650 | How each class fights a creature with its own kit (a plan knows the animal, not the class). | `Hands`, `Uses` |
| `report.rs` | 1,870 | The measurements of whether a fight is good. | `Report`, `Tally`, `Outcome` |
| `plans/mod.rs` | 120 | One plan per creature, registered on a `Card`. | `Card` |
| `plans/{ridgeback, gnats, gnawers, hornback, mireback, sandmaw, pair, broodmother, veilstalker, mantis, galewing, siegeshell, brackenmaw}.rs` | 150 to 1,650 each | What a decent player learns against that animal, seen a reaction late. `gnats` is the dev pack. | |
| [`bred.rs`](../../../crates/hunt/src/bred.rs) | 970 | Fights generated creatures. `a_beginner_can_lose` checks that the report stops at defeat despite immediate respawn. Use the first quarry at the valley mark for this check, not the Harrowgate approach. | `BredPlan`, `play_from`, `stood_up` |
| `quarry.rs` | 850 | Hunter for the quarry's tail, alone or as a crew. | `QuarryPlan`, `play_crew` |
| `duel.rs`, `duel/mechanics.rs` | 2,030, 820 | The sparring opponent for versus, and how each class uses its mechanic. | `Duelist`, `Level`, `spar` |
| `course.rs`, `course_plans.rs`, `course_plans/<class>.rs` | 610, 85, 140 to 250 | Good and beginner runners of the challenge courses; the good time is the medal time's source. | `Runner`, `run` |
| `hand.rs`, `hand/governor.rs` | 760, 300 | Could a human hand have sent these inputs: an audit, and a filter that enforces it. | `Governor` |
| `replay.rs`, `replay/contact.rs`, `link.rs` | 805, 70, 470 | Score a replay and compare it with connection quality. | `judge`, `contact::source`, `Lag` |
| `shore.rs` | 180 | The Brackenmaw hunted on the Underfall's shore as the game has it. | `Shore`, `hunt` |
| `water_keep.rs`, `water_range.rs` | 300, 630 | Water measurements run by `waterfight --keep` / `--range`. | `run` |

## Reading hit frames

BUILT 2026-12-30. The `score` command in `play` and
`cargo run -p hunt --bin replay -- FILE` count hit frames per move.
A single press can connect on several frames. On generated animals
[contact.rs](../../../crates/hunt/src/replay/contact.rs) matches kind
and pack member, then checks the body's swing and effect records and the
shadow's echo. A delayed blade can connect during another move. Spent
marks and solo damage without a clear source get separate counts. Other
targets retain the estimate from damage coinciding with an active move.

On a 1,892-frame Reaver walk from `b10784801`, two of three Shuriken
hits came with the hand free or starting Reave. Repeating the ordinary
commands produced an identical tape and credited all three hits.
The [regression tests](../../../crates/hunt/src/replay.rs) isolate delayed
damage, slot changes and simultaneous swings. See [fight checks](play.md#checking-a-fight).

## Bins (`cargo run [--release] -p hunt --bin <name> -- ...`)

| Bin | What it does |
| --- | --- |
| `fight` | A scripted hunt and report. `--species ridgeback --class bulwark --repeats 5 --trace --temper 3 --shore --novice` |
| `bredfight` | Hunter against bred creatures. `--kind 0,1,2` (with none: kinds 3, 4, 20), `--repeats`, `--class` |
| `quarryfight` | Hunter against the quarry's tail. `--class champion --fights 4` |
| `brood` | The Broodmother's three plans on the same seeds. `--class champion --repeats 12`, `--all` |
| `duel` | Sparring bot against itself. `--p1 champion --p2 bulwark --level hard --against easy --kits` |
| `targets` | Every course: good time, hunter time, beginner. `--trace 1` |
| `hand` | Audit a tape against a hand's limits. `<file> --seat 1`, `--limits` |
| `replay` | Judge a saved fight. `<file> --trace`. Needs the same build tuning. |
| `opening` | What bred creatures do to a Novice at the start. `map`, `density`. Asserts nothing. |
| `carry` | How far a creature's moves carry it, in its arena and in the open. |
| `waterfight` | Fights in the water against the same on land. `--seeds 5 --rows`, `--keep`, `--range reach` |

## Tests (`tests/`)

| File | What it enforces |
| --- | --- |
| `fight.rs` | A good fight's relationships: moves answerable on sight, whole move set used, openings punishable. |
| [`class.rs`](../../../crates/hunt/tests/class.rs) | The herd draws out the Reaver's shadow. The Pair tests copies, the Blood mage's pool attacks and dodges on her ground, and the Dual mage's finishers at baked damage. The Bulwark retrieves his shield and the Dual mage avoids ascension. |
| `duel.rs` | The sparring bot sees late, is repeatable by seed, mixes its moves, every class fights. |
| `courses.rs` | The good runner finishes every course the same every time; a beginner is slower. |
| `hints.rs` | Every on-screen course hint is something the good script presses. |
| `pin.rs` | The scripted Ridgeback hunt is bit identical. |
| `replay.rs` | A taped fight comes back out of the judge the same. |
| `hand.rs`, `governor.rs` | Hunters' inputs are ones a hand could send; the governor passes nothing else and does not allocate. |
| `brackenmaw.rs` | The Brackenmaw's fight holds the numbers its design page states; every mover. |
| `packs.rs` | The brood never bites from off the screen. |
| `windows.rs` | Each body's punish windows are counted as its own. |
| `veilstalker.rs` | The hunter and report call visible only what is drawn. |
| `wounded_closes.rs` | A wounded creature does not swing at a fighter out of reach. |
| `stone_opens.rs` | The Underfall's stone kinds open with their stone attack often enough. |
| `reaver_battery.rs` | The Reaver promise-card lines that need a body that fights back. The rest: `cargo run --release -p sim --example reavercheck`. |
| `effects_headroom.rs`, `out_of_the_water.rs` | Measurements (effect slots used; cost of climbing out), not rules. |
