# Coil 14: the climb up the great fall is fallen rock (Underfall, 2026-12-22)

The line from the lookout (24 m) to the lid (190 m) is 75 stones laid out one by one (`sim::underfall::course::FALLEN`):
boulders, thin plates, long broken slabs and pairs of rocks locked together, many with lumps hung under them. It leaves
the lookout westward, wanders over the deep water (x -42 to +7) and comes back to the lid from the east. No lap
repeats (`underfall_line_falls`, `the_line_is_not_regular`).

The table was found by a search outside the game, under the same rules the tests ask, and is level data. To move a stone:
edit the row, run `underfall_line_falls` and `underfall_course`, and if a branch no longer fits run
`cargo test --release -p sim --lib branch_places -- --ignored --nocapture` for new `BRANCH_AT` values.

The foot's shore plates are smaller (`SHORE_R` 200+60 cm, were 330+90), so they hug the foot and leave water under the line.
One keeps its old height (`CAP`), which `water_exits` wades up to.

## Slips off every stone, 8 directions (the old line measured again with the same, mended, harness)

| | Old coil, at rest | Now, at rest | Old, 2.5 m/s stumble | Now, stumble |
| --- | --- | --- | --- | --- |
| falls | 592 | 600 | 592 | 600 |
| 150 hp or more (dead included) | 56 | 1 | 111 | 73 |
| fatal | 37 | 0 | 58 | 53 |
| worst | fatal | 284 hp (lead-in) | fatal | fatal |

Past the three lead-in stones: at rest nothing costs 150 hp (worst 137); **a stumble still can (70 of 576, 53 fatal)**.
Lead-in: worst 441 hp (was 529). The harness now keeps the idle second fighter alive: its death reset the round and
stood a long faller back up in mid-air.

## Skill (`skill_falls <skill> 5 25 lid`)
| | Round 13 coil | Now |
| --- | --- | --- |
| skill 100 | 5/5, 129 s | 5/5, 103 s, no fall |
| skill 75 | 2/5 | **0/5** (lookout 5/5; 47 falls, 0 deaths) |

## Pictures (the Novice's lit camera)
- `a_up_from_the_lookout.png`: scattered slabs and hung rocks, no stair. The slabs read as pale rounded tiles.
- `b_on_a_stone.png`: the next stones from one of them. The hung stones are drawn as one family of round cap over a cone,
  which looks like mushrooms: that is the renderer's form (`forms::stone`), not the layout.
- `c_down_from_high.png`: overlapping, unaligned. Most caps are still circles of one tone.
- `d_down_from_the_spur.png`: straight down the hole (with `wt/top14`'s spur copied in for the shot, not committed): a
  scatter, not two columns.

camcheck along the line: cramped 0.5 %, snapped 0.1 %, PASS.

## Plain faults
- A stumble off the line is still often fatal (above).
- A clumsy hand (skill 75) does worse than on the coil: the line now leaves the lookout for the far water, and a body that
  falls has further to go to get back. Most of its counted falls were on the foot, a few on the line.
- 21 of the 52 round stones are at or near the smallest allowed (3.3 to 3.4 m across). A search for a 4 m minimum left no room for a branch.
- The branches leave the line much higher than before: the root climb and the floating stones from one stone at 108 m,
  the bare stones at 101 m (were 36, 72 and 122 m). Lower down there was no room that kept every hop of theirs clear.
