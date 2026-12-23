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

## The two picture faults, on the deep pool (2026-12-23): not fixed

`course.rs` is unchanged. Tried: two low broken rocks on the bed, solids like the pillar's and no stands of the climb
(`foot_broken_pieces.patch.txt`: the diff with its last positions, and a test that they leave no lane).

- **Apron** (3,540). A piece at the pillar's south-west side, (-1.8,546.8), top 2.1. At the old camera (pitch 0.35 up)
  only its top edge shows at the bottom (`foot_apron_try.jpg`); level, it reads as a long low ledge
  (`foot_apron_level_try.jpg`). **Dropped: it closes the gap between the first boulder and the pillar**, and swimmers
  behind it have no way out (`underfall_water`, `no_traps`). The level picture also shows the first boulder itself as
  a low slab at the right: most of the fault is the upward look from 6 m off the pillar.
- **Water** (-16,561). A piece under the third step, north of the pocket, (-7.5,560.4), top 2.3. It showed as a low
  step before the wall (`foot_water_try.jpg`), but a fall from line stone 70 lands on it and kills. A first place for
  it, (-12,556.2), filled the pocket between the boulders. No place was found that keeps out of the falls, leaves no
  wading lane and is a hop from a shore plate. The line's rows are being replaced, which moves where falls land.

Apron to lookout at skill 75, seeds 0-9, on the deep pool, unchanged foot (so before and after are the same): 10/10
arrived, no death, median 58 s (15 to 103), hp lost 139 mean (0 to 484).
