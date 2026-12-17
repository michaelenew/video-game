# Trees as columns, readable from the ground (branch `climb5`, 2026-12-17)

Change in `crates/sim/src/underfall/columns.rs` (knobs at its top); test
`crates/sim/tests/underfall_columns.rs` unchanged and passing. Pictures: `--underfall --novice`,
`DEMO=0`, Xvfb and lavapipe, release, `SHOT_IDLE` (+200), the Novice's own camera.

## The rule

The last pass put the views at 45 % of the tree's height and chose by height, so boards and
perches sat in the leaves. Now each tree's **crown floor** is read from how the drawing builds
it (`CROWN_FLOOR` in hundredths of height by habit: broadleaf 45, conifer 14, gnarled 38,
willow 15, off `game::forms::growth::trees`). A view column must have at least 5 m of bare
trunk (`MIN_CLEAR`), is chosen by that bare trunk (not height), and its perch is `CLEAR_UNDER`
(1.3 m) under the crown floor. This drops the conifers (tiers from 14 % of height hide the
trunk) from views; they remain only as the two terrace crossings, whose perch has to be at the
terrace's height. First board 1.7 m over the ground (was 2.3), perch 3.8 m across (was 3.0),
boards 0.45 m thick (was 0.4), columns at least 25 m apart (was 35), route weight 3 m.
Boards stay 1.6 m across: 1.9 m and 2.2 m failed the climb test (the wider board is over the
head of the one under it).

## The eight columns (map metres; heights over the tree's own foot)

| Tree | Habit | Crown floor | Boards | Perch | Kind |
| --- | --- | --- | --- | --- | --- |
| (-97, 65) | conifer 16 m | 2.3 | 1.3, 3.2, 5.1 | 5.1 | crossing (terrace 9 m) |
| (89, 69) | conifer 15 m | 2.1 | 1.5, 4.4, 7.2 | 7.2 | crossing |
| (99, 110) | broadleaf 34 m | 15.4 | 2.6, 5.2, 7.8, 10.3, 12.9 | 12.9 | view, the giant |
| (-105, 130) | broadleaf 26 m | 11.8 | 0.4, 3.3, 6.3, 9.2 | 9.2 | view |
| (62, 131) | broadleaf 13 m | 5.7 | 1.7, 4.4 | 4.4 | view, on the route |
| (-55, 125) | broadleaf 13 m | 5.7 | 1.7, 4.3 | 4.3 | view, on the route |
| (100, 175) | broadleaf 16 m | 7.0 | 1.7, 3.7, 5.7 | 5.7 | view |
| (-92, 173) | broadleaf 14 m | 6.1 | 1.7, 4.8 | 4.8 | view |

Every view perch is under its crown; only the two conifer crossings are not (their boards are
in the tiers below the 9 m terrace perch). (-105,130)'s first board is 0.4 m over the tree's
own ground because the foot ring is on a slope.

## Pictures

1. `1_giant_from_the_south_boards_under_the_crown.png`, `SHOT_AT=99,129,100 SHOT_YAW=-1.57
   SHOT_PITCH=0.45`: the giant from 18 m, looking up. Four boards in a spiral up the bare trunk
   and the foliage above them. **This is the one that says climb.** Fault: the boards are plain
   dark grey-green boxes in cave light; they read as blocks, not branches, and are easy to miss
   in the dark.
2. (route column from 15-20 m: **not captured**. Two attempts were filled by another tree's
   trunk and leaves; the second did not write a new file. The route columns at (62,131) and
   (-55,125) have only two boards each.)
3. `3_from_the_wake_spot_toward_the_columns.png`, `SHOT_AT=-21,24,100 SHOT_YAW=1.9
   SHOT_PITCH=0.15`: from the wake spot. **No column is visible**: the nearest are 60 to 100 m
   away and hidden in the forest. This remains the main fault: nothing at the wake spot says
   climb.
4. `4_giant_perch_view_to_fall.png`, `SHOT_AT=99.1,113.5,17 SHOT_YAW=1.57 SHOT_PITCH=0`: the
   view from the giant's perch toward the fall, with the pool, fall and far shore; the perch's
   own grey board, in front of the camera, is a rock-like hexagon and the crown fills the top.

## Known faults, and a request for the Look lead

- The boards are `Material::Wood` boxes drawn by `forms::form_of` as a dull dark grey-green
  Deck. Under the cave light they hardly separate from the dark trunk. Request: draw column
  boards (`columns::column_solids`) as limbs with a light mark (pale bracket fungus or a
  glow), and consider raising their value so a spiral reads from 20 m and across the pit.
- Conifer crossings: their boards hide in the tiers. Fixing this needs a broadleaf near a
  terrace (none exists) or the tiers drawn higher.
- Only the giant and the (-105,130) tree have a long spiral; the route columns are short.
