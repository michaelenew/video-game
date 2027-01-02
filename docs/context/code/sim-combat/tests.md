# Tests for combat, classes and the engine

One line each; files are `crates/sim/tests/<name>.rs`. Summaries are from each file's header or
test names; none was run for this page. Run a few with `./scripts/test-all.py -p sim --only
<name>,<name>`. Tests of places, water and creatures are in
[sim-world/tests-places](../sim-world/tests-places.md) and
[sim-world/tests-creatures](../sim-world/tests-creatures.md). Back to [sim-combat](../sim-combat.md).

## The rules that hold the engine

| Test | Holds |
| --- | --- |
| `determinism` | Same inputs, same world |
| `no_floats` | No floating point in the simulation |
| `budget` | A frame and a rollback burst fit their time, no allocation, snapshot 26 KiB or less |
| `one_aim` | Only `aim.rs` decides aim, only `math.rs` intersects |
| `knobs` | Every magnitude is in the Oven, with listed exemptions |
| `oven` | The live store and its bake; `tuned.rs` matches what the Oven would write |
| `match_edits` | Knobs changed in a match are the same game on every machine |
| `feel` | Relationships that must survive tuning (punishable on block, risk scales with reward) |
| `sqrt` | The fast `Fx::sqrt` equals the long one |
| `curve` | The first shaped curve |
| `seats` | Every per-fighter packed mask works for every seat |
| `four` | One to four fighters in a fight |
| `recast` | Changing class works as a request on the wire |
| `grant` | A dev grant is heard only in a developer's world |
| `replay_dev` | A replay's start line carries the developer flag |
| `groups` | Two groups' worlds merge and split |
| `zz_sizes` | Prints the size of the snapshot's parts |

## Combat in general

| Test | Holds |
| --- | --- |
| `combat` | Core combat rules |
| `abilities` | The ability word and the abilities it presses |
| `impact` | Impact freeze holds both bodies |
| `aiming` | Where abilities go |
| `search` | Every number the movement search claims is a run that happens |
| `knockback` | Knockback between fighters ([stun.md](../../../design/stun.md)) |
| `recovery` | [Heavy hit recovery](../../intent/recovery.md) in a duel and a hunt. Prints contact, punish and recovery timings. |
| `lockout` | No same ability twice running |
| `effects` | What the classes leave behind |
| `wall_jump` | Wall slide and wall jump |
| `corner` | Clipping a ledge's corner is not a second jump |
| `off_the_ledge` | Fighting from a height, Updraft tilt, landing on a lip |
| `eye_bubble` | The camera goes back to third person looking up off the ground |
| `air_camera` | Aiming while airborne |
| `sight_over_the_lip` | The Underfall herd is seen from the Lip (`aim::in_view`) |

Run `./scripts/cargo.sh test -p sim --test recovery -- --nocapture` for the heavy-hit
timelines. The open-floor Champion tests give the same victim and attacker
different inputs after the same contact. The attacker can walk into range and
punish a downed fighter. The victim can roll through that same follow-up, and a
landed follow-up leaves the original recovery clock intact. The Sandmaw
rise-bite plays from a naturally heard jump landing through the AI's own tell.
Measure the rise-bite's air recovery from that first contact so a subsequent
attack cannot be mistaken for its landing. The Ridgeback starts at the wind-up
of an outward slam to check a creature's full prone recovery on clear ground.

The [unit fixtures](../../../../crates/sim/tests/support/impact.rs) exercise
exact thresholds, escape timing, interrupted flights and lost support with
private simulation state. The Oven controls **Hit recovery** including the
minimum lift of a tumble as a percentage of jump speed. The Prose
`fight_words` charge test checks both the words the player reads and the
Blood mage's interrupted action on the frame that spends health.

The maximum hammer case repeats on a fresh Champion and a Dual mage at one
third health. Both must land prone before the airborne timeout can free them.

The nine integration tests passed against the optimized simulation at
`fcc852e97`. Timings below are frames after contact.

| Attack | First recovery opportunity | Neutral |
| --- | --- | --- |
| Champion sword | Ordinary flinch | Control at +16 |
| Champion shockwave | Air recovery at +11, prone jump or roll at +36 | Prone at +30, control at +69 |
| Champion hammer | Attacker free at +41 and lands the sword follow-up at +51. A timed roll avoids it. | Prone at +27 |
| Sandmaw rise-bite | Air recovery at +35 bare or +21 in mail. A directional dodge can avoid contact. | Control at +65 bare |
| Ridgeback slam | Prone jump or roll at +40 | Prone at +29, control at +73 |
| 30 m/s hammer on a fresh Champion | Forced to land | Prone at +81, control at +134 |
| 30 m/s hammer on a wounded Dual mage | Forced to land | Prone at +127, control at +182 |

## Recovery against terrain

`recovery_terrain` holds them as tests (real Champion hammer tap, frames from
contact; `--nocapture` prints them). Reproduced on this tree: wall (proving
ground x 13.2, z 8) stops at x 13.5, prone +27, acts +65; low platform
descent (x 8.8, z 0) falls 1.5 m, prone +37, acts +75; Range tower rim
(22.8, 12, 0), hammer lift 9 and shove 3.2 set as Oven knobs, caught +45 and
the reaction clears; Underfall bank (x -19, z 405) control +16, afloat +15,
never prone. Traps: a held middle click is the charged shockwave, tap it; the
valley is peaceful, so the water test sets `heave.line = RANGE_LINE` to make
it a fight; `Player::swimming` is the Blood mage's ground, use `water::afloat`.
The same file holds the light-poke rule: no left-click poke floors a
defender at full or a quarter health, and its stun stays within the table
plus the swell. The Elementalist's Bolt hurts no fighter (`beam.rs`).

## By class

| Class | Test | Holds |
| --- | --- | --- |
| Champion | `champion_rework` | The Rush and the Beat |
| Reaver | `reaver` | The shadow |
| | `reaver_clicks` | The three-click kit |
| | `reaver_setups` | Full tally, Plunge stagger, Gallows carry |
| Elementalist | `beam` | Her auto as a line |
| | `cataclysm` | Cataclysm on `E` |
| | `elementalist_air` | Feet off the floor |
| | `elementalist_clicks` | Three-click kit |
| | `elementalist_v2` | The v2 kit |
| | `elementalist_playtest`, `elementalist_qol` | What play reported, held as properties |
| | `stones` | Her structures as solid things |
| Blood mage | `blood_mage` | Clicks, stains, thralls, grey |
| | `essence` | Essence pools and the drink |
| | `grey` | Grey health is reclaimable and a weapon |
| | `blink` | The spike on a pool |
| | `territory` | Her ground, swim, hearts, thralls |
| | `world_bleeds` | The Cast, leash and wrench |
| | `haemorrhage` | The bleed and its trail |
| Dual mage | `dual_mage` | Two bars and the hill between |
| | `dual_spells` | The spellbook |
| Bulwark | `bulwark` | The shield's stored weight |
| | `bulwark_clicks` | Three-click kit |
| | `thrown_shield` | Thrown shield against creatures |

`tests/data`, `tests/fixtures/envelope.txt`, `tests/pilot/`, `tests/meadow_script/` and
`tests/clock/` hold shared test inputs and helpers. `bred_abilities` (every ability reaches the bred
creatures) is listed with the creature tests.
