# Ease the intro (Underfall worker EASE, round 12, 2026-12-21)

Brief: the Underfall is the opening level and its one objective is the climb by the fall. With the skill knob
(`docs/world/playtests/round12/skill.md`) apron to lookout was 20/20 at skill 100, 12/20 at 75, 6/20 at 50, 3/20 at 25.
Ease the main line so a fall costs time, not the run; put the first step where the eye goes; measure the whole line.

## What this round found and shipped, in four lines

1. **Most of the table was the bot, not the stones.** A body whose hop came up short grabs the stone's lip and *hangs*; the bot
   kept the stick on the plan's way, which does not pull up, and hung there for the rest of the run. Mended (`crates/play`):
   the apron-to-lookout table is **19/20 at skill 75 (was 12) and 11/20 at skill 50 (was 6)** with the course unchanged.
2. **Lowering the foot's hops did not make a clumsy hand's run better** in any of four tries (section 3), and **the first step
   could not be moved or its gap plugged without making the foot worse** (section 4): so the foot and the first step are
   **unchanged**. What stops a clumsy run now is not a hop; it is the pockets of water between the pillar and the boulders, where
   a fall lands and a swimmer cannot climb out (section 5), and a fall from the line, which kills (section 6).
3. **Shipped, level data:** the main line from the lookout to the lid has lower hops (mean rise 2.5 m to 2.2, mean gap 2.9 to 2.4),
   wider stones, and a resting slab every eight stones (was twelve). At a perfect hand the whole line is **136 s** (was 156) and costs
   no health (was 547 of 1000 hp on the way). It adds 8 solids (67 to 75 stones on the line): the drawing budget is nearly spent.
4. **Tools:** `skill_falls` (a fall put on a hop; the lid as a goal), `course_dump`, `Session::fall_log`.

## 1. Which hops the clumsy runs fall at

`crates/play/examples/skill_falls.rs` (new; `skill_course` with every fall put on a hop). `Session::fall_log` (new, in
`crates/play/src/{lib,bot,path}.rs`) records, for every fall a walk ended on, where the feet left the ground, where the leg in hand
was going, and where the body came down; the example turns the first two into the course's stand indices. Falls per hop,
20 seeds at skill 75 and 10 at skill 50, bot as mended, the foot as it was and is (stand numbers; positions in metres):

| Hop (stand, x z) | Gap m | Rise m | Falls at 75 | Falls at 50 |
| --- | --- | --- | --- | --- |
| 3 (-8.0, 556.2) to 4 (-0.8, 563.1) | 3.2 | 2.2 | 10 | 44 |
| 2 (-8.1, 547.4) to 3 (-8.0, 556.2) | 2.4 | 2.7 | 9 | 41 |
| 103 (18.0, 564.9) to 102 (8.6, 563.7), the north ramp | 3.1 | 2.7 | 13 | 31 |
| 4 to 5 (9.4, 562.0) | 3.3 | 2.6 | 19 | 19 |
| 6 (14.6, 554.4) to 7 (11.3, 544.2) | 4.1 | 1.4 | 15 | 16 |
| 5 to 6 | 3.4 | 2.1 | 8 | 10 |
| 102 to 4, the ramp's last | 2.8 | 1.5 | 4 | 14 |
| every other hop (the foot and the line's first) | 2.0 to 3.5 | 1.5 to 2.4 | 29 | 29 |
| all falls | | | **107** | **204** |

A fall comes from the first hops of the arm (the boulders beside the pillar) and the ramp. Why a rise matters is arithmetic,
measured here: a held jump lifts the Novice 3.97 m; a jump let go after `n` frames lifts 1.39 m (3 frames), 1.77 (5), 2.12 (7),
2.44 (9), 2.73 (11), 3.00 (13), 3.25 (15), 3.46 (17). A quarter of a skill-50 hand's jumps are let go after 3 to 17 frames,
so a rise of 2.7 m is cleared only by a hold of 13 or more (4 in 15 of those) and a rise of 1.2 m by every hold.

## 2. The measure

`skill_falls <skill[,..]> <seeds> <minutes> lookout|lid`: the Novice from the apron, `climb course` asked over and over; a fall is any
unplanned drop of 2.5 m or more that ended an ask (as `skill_course`).

| Skill | Original table (brief) | Unchanged course, bot as it was (rerun here) | Unchanged course, bot mended (20 seeds) | + a tester who looks round and swims (v4; 20, and 10 at 50) |
| --- | --- | --- | --- | --- |
| 100 | 20/20, 15 s | 20/20, 15 s | 20/20, 15 s | 20/20, 15 s |
| 75 | 12/20, 50 s | 12/20 | **19/20**, 69 s | 20/20, 95 s, 107 falls |
| 50 | 6/20, 155 s | 2 of the first 13 (stopped) | **11/20**, 213 s | 4/10, 268 s, 204 falls |

(v4 is the harness the later tables use: after an ask that gets nowhere the tester looks round once, since the bot goes only over
ground that has been on the screen, and, if down at the water, swims to the apron, the north ramp's first stone or the nearest low
stone with `go .. swim`; a run is given up after nine asks in a row that gain nothing, not six. It is a stricter tester at 50.)
The foot is unchanged, so these are the shipped course's lookout rows. The brief's target, skill 50 reaching the lookout in 14 of
20, was **not** reached by any course I built.

## 3. What I tried on the foot, with the same harness (20 seeds at 75, 10 at 50; reached the lookout)

| Foot | Skill 75 | Skill 50 | Note |
| --- | --- | --- | --- |
| **As it is (shipped)** | **20/20**, 95 s | **4/10**, 268 s | 107 and 204 falls |
| Arm with rises 1.2 to 1.85 m (was to 2.7), gaps 1.6 to 3.4 (was to 4.1), tops 5.6 to 8.3 m (was 4.4), one stone more, and a front step (section 4) | 18/20, 76 s | 5/10, 312 s | 95 and 187 falls: the same, a fifth quicker; fails `no_traps` |
| Same, a catch plate in the pocket (`no_traps` passes) | 8 of the first 12 | 1 of 5 | |
| Same arm, no front step, the slot plugged with a low rock | 5 of the first 6 | 0 of 4 | |
| Same arm alone | 10 of the first 12 | 0 of 5 | |
| Arm of sixteen stones rising 0.9 to 1.5 m each, no braids | 6 of the first 13 | 1 of 6 | every test passes |

Rows with "of the first" were stopped when it was clear. The first two rows are *not* clearly different (10 seeds at 50 is 4 or 5
of 10 either way); every row below them is worse, and the failures are the same: **a "no way on" after a fall into a pocket**
(section 5). More, lower stones gave more falls into the same pockets, not fewer into the pool. The shipped foot is therefore the foot
as it was. Section 1's rise table is the guide: a hop of 1.2 m is made by every hold, but it is twice the stones on the foot, and the
pockets have to be mended first.

## 4. The first step from the apron: tried twice, not shipped

*Before*: `docs/world/light12/b_apron_after.jpg`. The eye goes to the pillar (a 13 m stone at the water, in the middle); the first
step is the boulder off to the right, edge-on; and what is in front of the pillar is the slot between its flared foot and the second
boulder, where a walker of round 11 waded in and wedged at (-3.7, 557.5).

- **A broad boulder in front of the pillar**, against its foot, a hand (1.2 m) over the apron (`a_apron_front_step.png`, the same
  camera: the first thing in front of the pillar is a step; it reads). It also closes the way out, south, of the water between the pillar
  and the second and third steps, so a fall off either has no floor to climb out from: `tests/no_traps.rs`
  (`the_novice_can_get_back_to_where_it_came_to`) says "2 cannot get back", the measure falls (section 3), and a walk toward the water
  wades into the channel beside it and stops at (-3.5, 549.6). A plate in the pocket passes the test and does not mend the measure;
  closing the channel (the step meeting the second at the water) leaves the west step no place that is not a wading lane
  (`course::lane_free`). Commits `687d646c` to `41850bda`.
- **"Close the gap"**: a low rock wedged where the third step's cone meets the pillar's, at the slot. It passes every test and it too
  makes the bot worse (section 3).

Both put a low stone beside the pillar where falls from the first steps land, and a body there can neither wade nor jump out. The
cause is the pillar's foot: **its lowest piece (`course::PILLAR[0]`) is 7.8 m in radius at the bed and 6.5 at the water, and every
boulder of the arm stands where its cone meets it**, so the water between is a V with no way out. A foot that does not flare (or a
plate in each pocket that the lane rule is told is a stepping stone) is the thing to do first; the front step is then one stone. That
is the Underfall lead's, not an easing.

## 5. Faults found, plainly

1. **The bot hangs from a ledge for ever** (`play`). A hop that comes up short grabs the lip (`state::hang_on`); the planner's input
   kept the stick on the plan's way, which does not climb; after the leg's 140-frame cap it gave up and idled, hanging. At skill 75,
   7 of the 8 runs the original table lost were this, at skill 50 5 of the 14 ("stuck at y 8.1, 10.1, 13.9": the stone's top less 1.9 m,
   the body's height). Mended: face the wall and press forward (`Leg::step` and the between-legs branch of `Path::frame`).
   Reproduce on the old bot: skill 75 seed 3, hung under stone 6 at (11.5, 10.1, 552.9).
2. **Pockets** (the pillar's flare; not mine to mend). Between the pillar and the arm's boulders are pockets of shallow water walled in
   by stone a swimmer cannot climb out of (the climb-out is 0.8 m; the cones rise at about 80 degrees): at (-3.7, 552.5) (floor
   -0.5 m, wading) and at (5.0, 560.9) (floor -1.6 m, `grounded true`: the body stands on the bed in water to its neck; `go .. swim` says
   "cannot a jump from here lands nowhere nearer", `climb course` "done"; the bot of the unchanged course gets out of the second by
   `climb course`, a lower arm does not). A person would swim; the bot does not, and the planner finds no way.
3. **A tier that is a hop on paper is a gamble for a hand**: the Novice's 3.97 m full jump and the tier's 3.0 m rise leave a 1 m margin
   that a 25 % short hold removes (section 1). Fine for the test (every mover, perfect hand), too much for an intro.
4. **A body in the lake and a stone of the line over it.** A test of another lead that looks down from 60 m for the lake or the apron
   finds the nearest hung stone instead (`view/tests/swim.rs` at (-30, 548), `play/tests/rig_faults.rs`): they passed with this line;
   `rig_faults` named a stone by its number, which moved (section 7).

## 6. What a fall costs, and the whole line

Foot (the course as shipped; v4 harness, falls that ended an ask):

| | Skill 75 (20 seeds) | Skill 50 (10 seeds) |
| --- | --- | --- |
| falls | 107 | 204 |
| median drop | 8.9 m | 6.5 m |
| median health lost per fall | 0 of 1000 | 0 |
| time to be as high again, median | 61 s | 72 s |
| falls never made good in the run | 1 | 54 |
| falls of 15 m or more | 9, median 241 hp | 7, median 236 hp |

A fall from the foot into the pool costs 10 to 70 s and no health (the lake is 3 m deep); **a fall of 15 m or more costs 150 to 580
hp (the worst 581, a 30 m drop off the line); two of them within a minute are a death, and in the Underfall the Novice who dies
wakes whole at the Lip** (y 48, z 30: 520 m from the apron; `observe.rs`, "you wake at"). So **a fall from the line does end the
run** for a hand that falls more than once between rests: it costs the whole way round.

The whole line, apron to lid, 25 game minutes, 3 seeds at 100 and 4 at 75 (shipped line), against the unchanged line:

| | Skill 100 | Skill 75 | Skill 50 |
| --- | --- | --- | --- |
| Shipped line: reached the lookout | 3/3 (15 s) | 4/4 | not run |
| Shipped line: reached the lid | **3/3, 136 s, hp 1000 all the way** | **0/4** (woke at the Lip after 1 to 21 falls; highest 51.8, 60.2, 48.0, 48.0 m) | not run |
| Unchanged line: reached the lid | 3/3, 156 s, **hp down to 453** | 0/3 (one on the clock at 180.8 m after 27 falls; two woke at the Lip) | 0/1 (woke at the Lip) |

That a perfect hand lost 547 hp on the way up the unchanged line is a fault of it (a planned drop of over 20 m somewhere on the
line); the shipped line has none. At skill 75 neither line is made: the line is 166 m of hops of 2 to 2.5 m with nothing under them, a
hand that misses one in thirty falls on it, and a second long fall kills. I did **not** put a catch under the line (a wide low slab
under it every 20 to 30 m is tens of stones, and the drawing budget is spent); a resting slab every eight stones is the one change
here that does anything for it, and only if the body falls onto it. That is the Underfall lead's decision.

## 7. What changed, in the tree

| | Before | After |
| --- | --- | --- |
| Line: rise per stone | 1.5 to 2.9 m (mean 2.5) | 1.5 to 2.5 m (mean 2.2; `LINE_RISE`) |
| Line: gap | 2.3 to 4.2 m (mean 2.9) | 1.9 to 3.0 m (mean 2.4; `LINE_GAP`) |
| Line: boulder radius | 2.0 to 4.25 m | 2.5 to 4.0 m (`LINE_DISC`); roots 4.0 to 5.4 m wide (`LINE_ROOT_WIDE`) |
| Line: a resting slab | every 12 | every 8 (`REST_EVERY`); none, and no board or long slab, over 155 m (the notch is too narrow: `REST_UNTIL`) |
| Line: stones | 67 | 75 |
| Branch 2 leaves the line at | 74 m | 72 m (`BRANCH_FROM[1]`; any of 70 to 80 builds; 74 had no room for its floating stones) |

**Shared with the branch worker.** The branches leave the main line at stones the line decides, so the line's change moves every
branch stone. I moved only `BRANCH_FROM[1]` and touched no branch stone, rule or knob; anyone who tuned a branch stone by position
has to look at it again. The foot, the shore, the ramps and the first step are as they were.

**Edits outside `crates/sim` (the Rig lead's files, kept minimal):**

- `crates/play/src/path.rs` (+15: the two branches that face the wall on a hang, `Path::planned_to`), `bot.rs` (+14: the fall log),
  `lib.rs` (+12: `Fall`, `Session::fall_log`); new examples `skill_falls.rs`, `course_dump.rs`. Nothing in the bot's tests changed.
- `crates/play/tests/rig_faults.rs`: `a_climb_stops_at_the_height_asked_and_the_course_goes_on` named the line's 65th stone (y 142, over the
  fall's top); the line has more, lower stones now, so it takes the first stone of the line at or over 138 m. And
  `a_landmark_is_not_arrived_at_from_where_it_is_not` looked down from 60 m for the apron's ground at (3, 545) and found a stone of the
  line: it looks down from 3 m.
- `crates/view/tests/swim.rs`: `in_the_lake` looks down from 3 m, not 60 (the same reason; it passed either way on this line).

## 8. Pictures (the Novice's own lit camera, `game --underfall --novice`, Xvfb, lavapipe)

All `DEMO=0 SHOT_IDLE=<file> SHOT_IDLE_EXTRA=200 SHOT_AT=<x,z,y> SHOT_FACE=<yaw> SHOT_PITCH=<p>` with
`DISPLAY=:N WGPU_BACKEND=vulkan` (as `docs/world/light12/README.md`; `y` is the height to stand on, the fourth number, so a stone
hung over the spot is not the ground).

| File | What | Environment |
| --- | --- | --- |
| `a_apron.png` | the apron looking at the fall, the course as shipped (the first step is off to the right, as in `../light12/b_apron_after.jpg`) | `SHOT_AT=1.2,533.5,3 SHOT_FACE=90 SHOT_PITCH=0.1` |
| `a_apron_front_step.png` | the same with the front step of section 4 (not shipped; commit `41850bda`) | same |
| `b_line_hop.png` | the line's first hops, from stone 20, the next stone ahead (gap 2.8 m, rise 2.1) | `SHOT_AT=17.6,560.8,28.7 SHOT_FACE=100 SHOT_PITCH=0.1` |
| `c_line_shelf_to_root.png` | on a long slab of the line (stone 22, 9 m long), looking along it toward the board of root (stone 23: gap 2.2 m, rise 2.0), which is in the spray; the width of the stand is the point | `SHOT_AT=7.0,575.6,33.1 SHOT_FACE=188 SHOT_PITCH=0.1` |

## Checks

`crates/sim/tests/underfall_*` and `no_traps` pass; camcheck over the arm: cramped 1.4 %, snapped 0.0 %, PASS (taken on the arm
as it was, which is the arm as it is); `scripts/versus-check.sh`: PASS. See the report for the whole workspace's run.
