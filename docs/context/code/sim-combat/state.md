# The World and its step (`state.rs`)

The snapshot, the order one frame runs in, and where each kind of rule sits in a 22,870-line file.
Back to [sim-combat](../sim-combat.md). Lines are approximate (2026-12-27); search for the name.
File: [`crates/sim/src/state.rs`](../../../../crates/sim/src/state.rs).

## Types

| Item | Line | What it is |
| --- | --- | --- |
| `MAX_PLAYERS` = 8 | 52 | Seats in one world |
| `Action` | 139 | What a fighter is doing (frame-data state machine); `actionable`, `guarding`, `stunned`, `invulnerable` |
| `Wall`, `Lean`, `Ledge`, `Grip` | 327-460 | Wall slide, wall jump and ledge hang |
| `Player` | 480 | One fighter; `health`, `grey`, `spend_health`, `wound`, `heal`, `can_throw`, `locked_out` (repeat lockout), `falling_from` |
| `World` | 1841 | The whole snapshot |
| `Hitbox`, `hitbox` | 5982, 6029 | The one description of an attack's volume (overlay, sandbox, creatures read it) |

## Building and querying a World

| Items | What |
| --- | --- |
| `new`, `with_classes`, `hunt`, `hunt_of`, `hunt_in`, `versus_in`, `restarted` (2037-2400) | The ways a fight starts |
| `arrive`, `open_seat`, `seat_join`, `present` (2227-2600) | Joining and leaving |
| `arena`, `terrain` (2675-2700) | Where it is; all ground questions go through `Terrain` |
| `hunting`, `peaceful`, `pvp`, `developer`, `picks_classes` (3220-3300) | What kind of session |
| `allies`, `foes`, `teams`, `monster` (3380-3440) | Who is on whose side |
| `checksum`, `state_checksum`, `region_checksum` (5568-5640) | Desync checks; `state_checksum` leaves the Oven out |

## One frame: `advance` (3696) then `step` (3801)

`advance` adopts this world's Oven edits, feeds the crowd field, then calls `step`. Inside `step`,
in order (approximate lines):

1. Menu and dev words off the wire, bag items, travel, waking (3801-4080).
2. `stones::step` (4099); creatures' brains and bodies `step_with` (4133); packs `pack::step` (4167); bred pool woken and rested (~4180).
3. Species' own rules, drifts carry riders (~4190-4265).
4. `step_player` for each fighter (4319), then leashes, zips, falls and noise (`land`, 4336).
5. Class one-offs on the frame they happen (lotus, charge-jump, storm; 4360-4900).
6. Fighter against fighter: `resolve_hit` (4919) and the Clash.
7. `trade_with_the_creature`, `_pack`, `_bred` (5230), shadows, `step_effects` (5238), bolt, debris, gust (5244-5300).
8. Bodies pushed apart, lore, irons, versus rules, courses, last one standing (5330-5470).

## Where each rule is

| Subject | Names (line) |
| --- | --- |
| Movement and control | `step_player` 8745, `air_accelerate` 13856, `steer_while_stunned` 13845, `move_dir` 8587 |
| Ledges, walls, water exits | `cling_to_the_wall` 10048, `catch_a_ledge` 10201, `hang_on` 10272, `jump_off_the_wall` 10621, `climb_from_the_water` 10451, `swim_the_water` 14245 |
| Button to move | `clicked_move` 10696, `blood_move`, `elementalist_move`, `bulwark_move`, `reaver_move`, `dual_move`, `champion_move` (10766-11600) |
| Starting a move | `begin_move` 12916, `throw_move` 13047, `step_channel` 13090, `pay` 13339, `tier_power` |
| Champion momentum and chains | `champion_chain` 11583, `advance_chain` 12049, `momentum_mul` 8357, `true_link_mul` 8403 |
| Hits | `resolve_hit` 6505, `apply_hit` 6882, `knockback_swell`, `impact_freeze` 6834, `clash` 7844 |
| Class abilities on the World | `throw_the_lever` 7207, `raise_the_vise` 7389, `thrust_the_twin_lance` 7364, `swipe_with_the_bear` 7717 |
| Elementalist | `fire_the_beam` 18465, `fire_the_cataclysm` 18548, `race_the_crack` 18678, `erupt_the_quake` 18877, `raise_the_draft` 19067 |
| Reaver shadow and marks | `step_shadows` 15716, `echo_strikes` 15757, `cash_the_tally` 16027, `reap` 16084 |
| Lingering effects | `step_effects` 16146, `apply_effect` 16576, `effects_reach` |
| Blood mage | `spill`, `pool_blood` 17262, `drink_over` 17393, `mark_the_blood` 19281, `step_hearts`, `step_thralls` 19745, `step_bleeds` 16435 |
| Dual mage | `storm_strikes` 20330, `chain_lightning` 20446, `apotheosis` 20583 |
| Creature and pack exchange | `trade_with_the_creature` 21257, `shields_strike_the_quarry` 21313, `trade_with_the_pack` 21508, `trade_with` 21773 |
| Riding and being swallowed | `step_rider` 17779, `meet_the_creature` 18090, `put_inside` 18326 |
| Senses, falls, objectives | `senses` 22077, `heard_by`, `land` 22250, `strike_the_objectives` 22357 |
| Snapshot hashing | `hash_*` functions, 14446-15200 |

## `state/` children

| File | What |
| --- | --- |
| `fields.rs` | Every `World` field: compared, moved by `shift`, both or neither. Add new fields here (`tests/snapshot_fields.rs`) |
| `strikes.rs` | What a shape touches and one heavy blow on all of it; `World::pay_for_a_blow` (~110) |
| `lasting/{blood,champion,dual,elementalist,reaver}.rs` | One method per effect kind, per frame |
| `bred.rs` | Bred creatures in the exchange (see [sim-world](../sim-world.md)) |
| `bleeds.rs` | Blood mage "the world bleeds" |
| `thorns.rs`, `water_shots.rs` | Thorns on the world; what water leaves of a hurt |

Unit tests of knockback and the Champion's Rush are at the foot of `state.rs` (from about 22470).
