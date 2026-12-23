# The foot: an easier way back, tried and not taken (2026-12-23)

`course.rs` is unchanged. `foot_widened.patch.txt` is the best of the tries: every hung stone of the foot's arm widened
where it stands until a gap beside it is 2 m, to 4.3 m radius at the most. `foot_runs.rs.txt` is the measuring example
(copy to `crates/play/examples/zz_foot.rs`; `zz_foot climb|way <skill> <first> <n> lookout|lid`, or `way ... x,z`).

Novice at skill 75, seeds 0-9, one code base:

| | unchanged | widened |
|---|---|---|
| apron to lookout: arrived, deaths | 9/10, 1 | 9/10, 1 |
| median time of arrivals | 61 s | 57 s |
| falls / hp lost, mean, before the lookout | 7.2 / 304 | 5.4 / 193 |
| whole climb (8 min): highest, median / best | 47 / 97 m | 51 / 91 m |
| deaths | 9 | 8 |
| time below the lookout after first reaching it, mean | 176 s | 219 s |
| hp lost, all of it at or landing below the lookout, mean | 841 | 805 |
| from the water at six places, 2 seeds each: median time | 60 s | 66 s |
| the same: hp lost, deaths | 3372, 1 | 3526, 0 |

The first climb is a little kinder; the way back is not. Widening the low boulders too (lookout 10/10, no death, 179 hp)
leaves `water_exits` 28 starts round the pillar where it asks over 30. Closer arm stones by the generator's own gap knobs
put hung stones over the apron's jumping places, or left 5 m gaps where they were nudged off them.

What stands in the way: the upper arm (stands 6 to 11, 12 to 22 m up) is over dry ground and shallows, and the water
is 1.6 m deep only north of about z 561 and beyond x -12 and x 19. Inside the shore's ring there is no room to hang the
upper way over deep water alone. It needs either catching ground under it or water.

## Pictures (unchanged foot, the Novice's camera)

- `foot_apron.jpg` (3,540 toward the lookout): the pillar and the lookout's column fill the frame; no first step is in
  view, and nothing shows where to go.
- `foot_water.jpg` (the shore plate at -16,561, where a faller comes out): two boulders 5 to 7 m high read as walls; which
  is a step, and in what order, does not show.
