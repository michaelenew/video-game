# Tests for maps, places and water

One line each; files are `crates/sim/tests/<name>.rs`. Run a few with
`./scripts/test-all.py -p sim --only <name>,<name>`. Combat and class tests are in
[sim-combat.md](../sim-combat.md). Back to [sim-world](../sim-world.md).

## The maps and the ground

| Test | Holds |
| --- | --- |
| `atlas` | many places on one map, tiles |
| `two_lands` | an upper land with a hole over a lower one |
| `valley` | places join into one walkable map; frame changes; waystones; cairns |
| `midpoints` | a box's middle survives a change of frame |
| `room_edges` | a room's raised floor is a wall from outside |
| `slopes` | slopes, small steps and lips do not wreck movement |
| [`slides`](../../../../crates/sim/tests/slides.rs) | Slide at the set pace. Test jumps both steering uphill as the bank curves and crossing it on a fixed heading. On the curve, distinguish a skim within 5 cm of the ground from continuous contact. |
| `creases` | nobody is held where steep ground meets rock |
| `mound` | mounds are real raised land |
| `shapes` | round and turned solids |
| `arena` | arena tables, proving ground unchanged |
| `spawns` | every start is clear |
| `rim` | the bank behind fight walls holds and changes nothing inside |
| `relief` | floor bumps |
| `drifts` | moving boxes carry and are frame-determined |
| `sight_box` | the coarse sight test misses no solid |
| `line_clear_repro` | sight gives the same answer whatever ran before |
| `cold_start` | no table is built during a frame |
| `snapshot_fields` | the snapshot field table matches behaviour |
| `world_bytes` | snapshot size by field |
| `regions` | region grid and checksums |
| `fight_space` | versus stages obey the fight-space rules |

## Valley places

| Test | Holds |
| --- | --- |
| `deep` | caves under the Shelves |
| `heights` | the High Plane and routes to it |
| `spire` | the Needle tower |
| `wood` | Great Wood and grown trees |
| `ranges` | creatures out on the land |
| `roam` | creatures follow and walk home |
| `stations` | raised creature rooms mid-route |
| `waterfall` | the waterfall climb |
| `every_edge` | every ledge of the waterfall can be grabbed |
| `tutorial` | the class halls |
| `halls_together` | halls are shared, a trip takes only who asked |
| `ledges` | creatures and ground steps |
| [`in_the_rock`](../../../../crates/sim/tests/in_the_rock.rs) | Check the turning jaw by the wall (3), splayed feet beside the den (7) and grazing head by the tree (29) against the [collision discs](../../../../crates/sim/src/breed/girth.rs). Recheck the ford and den contacts in `underfall_land`. |

## Camp, courses, versus

| Test | Holds |
| --- | --- |
| `harrow` | camp walked end to end, edges hold |
| `courses` | jump course rules |
| `course_cost` | frame cost of the fall's course |
| `targets` | break-the-targets courses |
| `versus` | duel stages and King of the Hill, every way walked |
| `front` | five-point map rules |

## Underfall: whole map and way down

| Test | Holds |
| --- | --- |
| `underfall` | second atlas composes and is walkable |
| `no_traps` | flood fill, nothing traps a mover |
| `growth` | plant table is clustered and natural |
| `underfall_table` | plant table pinned by hash |
| `roof` | roofed with exactly two holes |
| `rent` | the lid's hole follows one outline |
| `lip` | the Lip's edge follows one outline |
| `lip_pockets` | no pocket on the Lip holds a body |
| `underfall_rocks` | way down is rock outlines |
| `underfall_crag` | the two skyline walls |
| `shore` | shore cover is natural |
| `debris` | rubble heaps back up |
| `underfall_catch` | every fall off the way down is free |
| `underfall_scramble` | second way back to the wreck |
| `underfall_hang` | nobody left hanging there |
| `underfall_stops` | stops placed by rule |
| `underfall_trail` | cart's trail |
| `underfall_orders` | dying hunter's lines |
| `wreck` | wreck on the map and clear |
| `underfall_step_up` | first class at the top |
| `underfall_wake` | a downed fighter gets up |

## Underfall: climbs, water, trunk

| Test | Holds |
| --- | --- |
| `underfall_course` | the fall's course |
| `course_ledges` | every edge of the climb is held |
| [`underfall_seam`](../../../../crates/sim/tests/underfall_seam.rs) | Light catches a fall and slabs carry riders. During a catch, seven body points and eight camera views share one `CatchFrame` of terrain and slabs per frame. |
| `underfall_plunge` | plunge pool makes a fall free |
| `underfall_line_falls` | a fall on the main line costs time only |
| `underfall_steps` | no step that looks makeable and is not |
| `underfall_reach` | what Novice and movers reach |
| `underfall_summit` | top of the climb |
| `underfall_perch` | view on the builder's hill |
| `underfall_low_hill` | low hill variant |
| `underfall_hill_holds` | no hold on the hill traps |
| `underfall_sides` | bonus branch ends trap nobody |
| `underfall_west` | dry west way |
| `underfall_land` | Dry crossings, sightlines and the ford guard defending its den |
| `underfall_water` | land against water, including the eastern exit between roots and a swim onto the low toe |
| `underfall_channel` | one channel bank is walkable |
| `underfall_columns` | tree columns |
| `underfall_root` | giant trunk shape |
| `underfall_trunks` | trunk head matches its table |
| `underfall_way` | way up the trunk |
| `underfall_drops` | nothing held round the trunk |
| `fall_way` | hill and ways beside the fall |
| `soft_falls` | falls into water are softened |
| `hang_ends` | a hold with no more edge is climbed by leaning in |
| [`stone_corners`](../../../../crates/sim/tests/stone_corners.rs) | A shallow overlap with a raised stone lets a swimmer escape a corner. A single wall still lets the stone deflect the swimmer sideways. See [`stones::resolve_against`](../../../../crates/sim/src/stones.rs). |

## Bowl and Shelf

| Test | Holds |
| --- | --- |
| `bowl` | land facts |
| `bowl_join` | bowl joined to the map and way down |
| `bowl_edge` | nobody leaves over the ridges |
| `bowl_walk` | every mover walks it |
| [`shelf`](../../../../crates/sim/tests/shelf.rs) | Every mover can get back from the lid. On frozen terrain, `walk_to` and `rest` can end repeated steps when position, vertical speed and grounding are unchanged and the remaining steps cannot change the result. |
| [`shelf_run`](../../../../crates/sim/tests/shelf_run.rs) | The hunt and the quarrel on the Shelf. Walk to the sinkhole from 20 starts on each route. The middle and west walks cross the shoulder of a [river bank](../../../../crates/sim/src/underfall/bowl.rs) before splitting on the plain. |

## Water and air

| Test | Holds |
| --- | --- |
| `water` | wade and swim |
| `steep_water` | steep water is not swum |
| `water_bodies` | creatures in water |
| `water_edge` | water ends where ground rises |
| `water_exits` | Every mover climbs the far great root’s low tip. Check the timed climb and the final jump input on `course::SUNK` and the flared boulder. |
| `water_dive` | creatures and swimmers dive |
| `water_fight` | fighting while swimming |
| `water_off` | the knob turned off |
| `water_shots` | shots through water |
| `water_refuge` | ignored measurement, is the lake safe |
| `water_cost` | ignored measurement of frame cost |
| `maw_swims` | Brackenmaw follows into deep water |
| `glide` | pods |
| `falls` | the fall rule |
