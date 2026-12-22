# The fall's course (course8)

Built in `crates/sim/src/underfall/course.rs` (level data, in `tests/knobs.rs` `LEVEL_DATA`), held by `crates/sim/tests/underfall_course.rs`
(the stands walked with the real body: `tests/pilot`), `tests/underfall_reach.rs` (the measured gaps), `tests/fall_way.rs` (the mound by the
fall and the den, unchanged but for the field's stones). Pictures: `--underfall --novice`, `DEMO=0`, Xvfb + lavapipe, release build,
`SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`.

## The rule

One **main line** is the section's one objective and the pit's only exit: from the lake's bed, up a foot of boulders and stalagmites to
a lookout 24 m over the lake, up a winding line of hung stones to the lid 190 m over it, and one hop out onto the lid beside the notch.
**Every hop of it is Novice tier** (rise <= 3.0 m, run <= 4.5 m edge to edge, a stand 3 m across or more). **Out of reach** is a set of
**bonus branches** off the line, never a gate on it, at the 7.6 m x 3.0 m rule (the Novice fails, the Dual mage's spring makes it) and one
at 14 m (nobody). Each branch ends on a ledge with a lit crystal, its dark twin and (two of them) a marked cache. The line and the
branches are built by hash and search, no table of positions: sizes, rises, bearings and gaps are each their own.

Knobs (centimetres, frames): `TIER_RISE` 300, `TIER_RUN` 450, `STAND` 300, `LOOKOUT` 640 square at `LOOKOUT_TOP` 2400, `LINE_RISE` 170 to 280,
`REST_EVERY` 9, `ROOT_PCT` 20, `REACH_RISE` 760, `REACH_RUN` 300, `ABSURD_RISE` 1400, `BOB_TRAVEL` 150, `BOB_GO` 90, `PAIR_PHASE` 180,
`LINE_R` 1000 round `AXIS`, `ARM_FROM`/`SWEEP` for the foot's spiral, `BRAID_PCT` 85, `BRANCH_*`.

## Sections by kind

| section | kind | what |
| --- | --- | --- |
| the foot | Novice | a braided spiral of 16 boulders and stalagmites from the bed to the lookout, a bypass beside most hops (512 ways up), loose boulders and spires between |
| the lookout | Novice, rest | a 6.4 m slab on a pillar, 24 m up: the first resting place; a lit crystal, its dark twin, a marked cache |
| the line | Novice | ~70 hung boulders, boards of root and every ninth a wide slab to rest on, winding round an axis in the pit (3 or more turns), then onto the lid |
| the root climb | bonus, out of reach | 4 boards of root, 7.6 m apart over 3.0 m, to a ledge |
| the floating stones | bonus, out of reach | fixed stones and two bobbing light/dark pairs (drifts half a cycle apart), to a ledge |
| the bare stones | bonus, absurd | 3 stones 14 m apart, to a ledge |
| the lid's shoulders | seen from the Lip | a lit crystal (west) and a dark twin (east), 36 m tall, on the lid at the notch |

## Counts and cost

137 stands: the foot 43 (16 on the spiral with its lookout and pillar, braid bypasses, loose boulders and spires), the line 78 (about
8 resting slabs, about a fifth boards of root), three branches of 5, 5 and 4 levels. **143 solids** in the plan (the stands less the
4 bobbing ones, plus 8 crystals and twins on the ledges and 2 on the lid) and **4 drifts** (two light/dark pairs). Cost, alternating
runs of `tests/course_cost.rs` before and after, least of five, us per `World::advance`: at the Lip 19.16 -> 19.18; both fighters at the
foot of the foot (8, 534) 17.58 -> 19.53 (+1.95, 11 %); in the spiral (3, 548) 17.97 -> 20.60 (+2.6, 14 %): about 0.6 % of the 347 us a
step may take. The drawing cost at the wake spot was not measured. `scripts/versus-check.sh` PASS, timing OK.

Camcheck (`cargo run --release -p view --example camcheck -- underfall "<stops>"`, stops from `camcheck_stops`): up the foot at the
landing of each stand cramped 4.7 %, snapped 0; at the middle 4.5 %, 0; the standard route 3.1 % and 0.5 %: all pass.

## Plain faults

- The lookout's camera sits inside a dark mass (the pillar under the lookout is drawn wider than it collides); the picture from it was
  taken twice and filled by wall, so none is kept. **Fixed in round 9** (`docs/world/course9/README.md`): the pillar is three stacked rocks.
- The foot's spires are drawn as one dark green block from the lake; the roots read as logs; the floating stones are plain lumps. The
  Look lead's.
- A bobbing stone does not sink when stood on (a drift is a function of the frame number only), so the "half-deflated" part of backlog 6 is not
  there; light and dark are the crystals' materials only.
- The lookout's view up the fall is partly the line's own stones (3 of 7 lines clear).
- A fall from the upper line is survived only by the lake: the least health left in 12,960 falls was 2 of 1000 (155 m).
- The mound by the fall and its three ways are kept as they were; the spray's field of stones is gone (the foot replaces it).

## Pictures

1. `1_first_look_from_the_wake_spot.png`: the Lip, the fall with the course's stones on it.
2. `2_the_foot_of_the_course.png`: on a boulder of the foot, the spiral going on.
3. `3_from_the_highest_point_before_the_exit.png`: the last stone of the line, the lid and the surface beyond it.
3b. `3b_the_exit_on_the_lid.png`: on the lid beside the lit crystal.
4. `4_from_the_lake_the_whole_course.png`: the whole course on the fall.
