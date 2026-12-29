# Seed pod, four views, before | option 1 | option 2 | option 3

Taken 2026-12-28 from the fighter's own camera in the Underfall (`--underfall`), `places.sh`-style (`SHOT_PLACES`, 70 frames each), on the Look lead's commit 8cef3b01e (`POD_LOOK` 1, 2, 3) and, for "before", the line's own pod drawing (`3d504dbe6`).

| Sheet | Fighter (map metres) | Look | Pod |
| --- | --- | --- | --- |
| `pod_15m_before_1_2_3.jpg` | -104.5, 620.6 | yaw 90 degrees, 0.22 rad up | the practice pod low over the root stair, 15 m ahead |
| `pod_5m_before_1_2_3.jpg` | -104.5, 630.6 | 0.30 rad up | the same, 5 m |
| `pod_from_beneath_before_1_2_3.jpg` | -104.5, 634.6 | 1.15 rad up | the same, from under it |
| `pod_high_B_before_1_2_3.jpg` | -126.4, 519.0 | 0.98 rad up | pod B (`glide::PODS[1]`, 45.9 m up), 30 m off |

Notes: the class is the Champion (the HUD says so: `--p1 recruit` is not a name the flag knows at this commit); pictures are for looking, lit by the cave's own light, taken in one start so the later places are drawn after the first; no change was made to the drawing. Where "before" shows no pod the line's drawing is too small or too dark to see at that range.

## Round 2 (Look lead's a30886a9)

`r2_*_before_now.jpg`: before = the previous option 3 (the build at 8cef3b01e with `POD_LOOK=3`, the earlier sheets' last column), now = a30886a9, same four places. `r2_pod_15m_first_frame.png`: the pod from 15 m at the first frame the game draws (one extra frame asked for): the game started and drew it, no panic and no query conflict (B0001) in the log (`grep -ci panick` 0 for both runs).

## Round 3 (Look lead's d222a288)

Worst gap all round, metres, **out / in**. Solid radius in brackets.

| up (y) | -250, 640 | -780, 1040 | 690, 1180 | 230, 1300 | -340, 1210 |
| --- | --- | --- | --- | --- | --- |
| 0.5 | 14.9 / 0 (93) | 6.0 / 0 (38) | 14.9 / 0 (81) | 8.8 / 0 (46) | 10.5 / 0 (63) |
| 10 | 10.9 / 0 (89) | 4.5 / 0 (37) | 8.6 / 0 (78) | 5.7 / 0 (45) | 8.0 / 0 (60) |
| 20 | 8.0 / 1.7 (85) | 3.4 / 0 (37) | 7.1 / 0.2 (75) | 4.3 / 0 (44) | 5.8 / 0.3 (58) |
| 30 | 6.8 / 0.7 (81) | 1.8 / 1.2 (37) | 5.1 / 0.1 (73) | 3.5 / 1.2 (43) | 4.2 / 0.7 (56) |
| 40 | 7.6 / 0.7 (77) | 2.5 / 0 (36) | 5.5 / 0 (70) | 3.2 / 1.3 (42) | 3.1 / 1.5 (53) |
| 50 | 5.7 / 2.1 (73) | 2.9 / 0.3 (36) | 4.2 / 2.2 (68) | 3.4 / 0.8 (41) | 3.9 / 1.4 (51) |
| 60 | 5.7 / 2.6 (69) | 2.8 / 0.7 (35) | 5.9 / 0.9 (65) | 4.1 / 0.3 (40) | 4.3 / 0.5 (48) |
| 70 | 9.8 / 0 (65) | 5.4 / 0 (35) | 9.5 / 0 (62) | 6.5 / 0 (39) | 7.2 / 0 (46) |
| 80 | 17.7 / 0 (61) | 8.8 / 0 (34) | 17.6 / 0 (60) | 10.1 / 0 (38) | 11.9 / 0 (43) |
| 90 | 26.1 / 0 (57) | 16.9 / 0 (34) | 27.4 / 0 (57) | 17.5 / 0 (37) | 18.6 / 0 (41) |
| 100 | 40.0 / 0 (53) | 24.2 / 0 (34) | 40.8 / 0 (54) | 26.0 / 0 (36) | 29.4 / 0 (39) |
| 110 | 53.0 / 0 (49) | 36.4 / 0 (33) | 53.9 / 0 (52) | 37.0 / 0 (35) | 40.5 / 0 (36) |
| 120 | 69.1 / 0 (45) | 48.9 / 0 (33) | 71.5 / 0 (49) | 51.0 / 0 (34) | 49.1 / 0 (34) |
| 130 | 84.2 / 0 (41) | 67.1 / 0 (32) | 93.9 / 0 (46) | 67.1 / 0 (33) | 61.6 / 0 (31) |
| 134.5 | 93.8 / 0 (39) | 75.5 / 0 (32) | 106.8 / 0 (45) | 75.8 / 0 (32) | 68.7 / 0 (30) |

Worst vertex of the whole mesh, and how high the gap goes past a limit (1 m steps, 0.5 to 134.5):

| trunk | worst out (y, bearing) | worst in (y, bearing) | out > 0.1 m and > 0.5 m | in > 0.1 m | in > 0.5 m |
| --- | --- | --- | --- | --- | --- |
| -250, 640 | 93.9 m (135, 240) | 2.9 m (57, 315) | every height | y 15 to 68 | y 16 to 68 |
| -780, 1040 | 73.5 m (134, 308) | 1.3 m (32, 52) | every height | y 17 to 62 | y 23 to 61 |
| 690, 1180 | 106.1 m (134, 30) | 2.3 m (57, 22) | every height | y 20 to 66 | y 23 to 65 |
| 230, 1300 | 75.9 m (135, 285) | 1.5 m (41, 180) | every height | y 15 to 64 | y 22 to 63 |
| -340, 1210 | 68.7 m (134, 165) | 1.7 m (39, 338) | every height | y 19 to 66 | y 21 to 64 |

Bearing: 0 is +x, 90 is +z (away from the Lip). The mesh goes on to y 151, inside the lid.

### How high a body gets today, at -250, 640

Jumps (measured by `sim::fightspace`): full jump Champion 4.0 m, Blood mage 4.0, Elementalist 5.0, Reaver 5.1, Dual mage 6.0.

Beam search of random inputs (up to 80 steps of 0.4 s) on the Underfall's own world, counting only feet within 3 m of the trunk's surface;
world y, the lake at 0. A random search finds a floor, not the ceiling.

| | highest feet | highest stood on anything |
| --- | --- | --- |
| Champion | 18 | 9 |
| Shadow Reaver | 27 | 10 |
| Elementalist (her own stones) | 19 | 9 |
| Blood mage | 78 (airborne) | 48 (not diagnosed) |
| Dual mage | 57 (airborne) | 2 |

The starts were all round the trunk, some on the rising bank on its far side from the fall, which is where the 9 to 10 m of "stood" may come
from (not checked). No class gets onto the trunk itself: there is nothing on it to stand on. The Novice was tried only on a trunk behind
the wall (bare, flat ground): 7 m over the ground.

**The Blood mage and the Dual mage gain height in open air**, away from any trunk: searches reached 96 to 133 m, airborne, with repeated
mid-air boosts. Not diagnosed, and not tried by hand in the game: for the Engine lead.

### How high a shot gets

Worked out, not fired: the longest pointed reach, aimed up at the 85 degree limit, from 1.4 m above the feet. From the ground (y 2):
Elementalist 32 m (about y 35), Champion 25 (28), Blood mage 22 (25), Dual mage 16 (19), Reaver 14 (17). From the top of a jump add the
jump. Nothing reaches the flare (y 75) from the ground.

### The pictures (-250, 640)

![The body against the solid, facing the trunk](near_in.jpg)

`near_in.jpg`, the body against the solid on the Lip's side, facing it: **the whole screen is one dark green-black**. No body, no water, no
shape. The camera and the body are both inside the drawing.

![Facing along the trunk](near_along.jpg)

`near_along.jpg`, the same spot, facing along the bark: the body and the water show, but what stands to the left is the drawing's inside, a
flat slate field with a few stray lines on it, and the body wades where it looks as if there is wood.

![The trunk from the player's side](near_foot.jpg)

`near_foot.jpg`, from the shore side, about 190 m out: the best of them. The crystals give it scale. But it is one near-black green mass with
rings like a turned post, no bark, root or light on it; the foot meets the water in a clean edge with a pale rim; the head is a torn flat
star against the roof rather than boughs going into it.

## Part 2. The head is rock now (built)

`underfall/layout.rs` `heads()`: **three round tapers** on the near trunk, joints at y 65, 85, 110 and 135, radii 67.0, 69.5, 75.5 and 84 m,
the first being the shaft's own radius (no lip). Within 1.25 m of the table's "drawn between ribs" figure at y 75 to 135
(`tests/underfall_trunks.rs`). Below y 65 nothing changed. The pieces are hidden in the plan, so **no drawing changed and no file of
Look's**: the trunk is still drawn once, from its shaft.

What else reads those boxes: bodies, shots and the camera (they are large, so the camera holds off them): meant. `game::stream` draws nothing
for a hidden box. The lid's roof boxes only overlap them. The rent is nowhere within them. 27 `underfall*` test programs, `atlas`,
`determinism`, `ledges`, `every_edge`, `knobs` and `no_floats` passed with a first version (heads on all five, one column 0.6 m different);
`underfall_trunks`, `underfall` and `atlas` were run again on what is committed.

Measured off the mesh after (metres; worst all round):

| y | 70 | 80 | 90 | 100 | 110 | 120 | 130 | 134.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| out, before | 9.8 | 17.7 | 26.1 | 40.0 | 53.0 | 69.1 | 84.2 | 93.8 |
| out, now (the ribs) | 7.2 | 9.8 | 12.4 | 19.9 | 26.5 | 35.2 | 42.9 | 49.2 |
| in, now | 2.5 | 2.6 | 2.7 | 2.4 | 3.0 | 2.5 | 2.2 | 1.2 |

**What Look must do**, above y 75: flatten the ribs, and also the flute noise (+-3.5 % of the radius, +-2.5 m) and the beds, or the "in" stays
at about 3 m: the solid sits on the formula, the mesh wanders round it.

## Part 3. A way up -250, 640 (proposal, nothing built)

**The lead's ruling on it (2026-12-24): the place, the falls and the pods are right; the way itself is not yet.** Drawn, it is 21 steps at
nearly one spacing: a stair, which is what this pit must not have. Before it is built it becomes **runs and not hops**:
- **One great root you run up**, thick as a road (6 to 9 m), coming out of the water in one long curve: 24 m of height over 80 to 100 m of
  running (15 degrees or so, walkable), broken in two places where you jump the gap.
- The burl, then **no more than three shelves**, each big enough to stand a wagon on, to the low limb.
- **The low limb**, run as drawn, and **one more limb** leaning on it that carries you to the crown limb: not five knots.
- So about 8 hops, none alike, four runs, and the shape said in one line: up the root, across the fungus, out along two limbs.
Not measured: whether a body runs up a root made of turned boxes without catching on their edges. That is the first thing to try.

**Which and why**: it is the only one reachable; it is the great dark shape right of the fall in the first frame (20 degrees off the spawn's
facing); the water at its foot, bearing 300 to 350 (the Lip's side, 0 is +x, 90 is +z), is 2 to 3 m deep, so **every fall from a way on that
face is free**. It is well off the waterfall climb, which stays the one obvious way.

![From above](way_above.jpg)

![Side on](way_side.jpg)

In order, from the water (heights over the lake):

1. **A great root**, rising out of the water 48 m off the bark: eight humps, none alike, 1 to 21 m. 7 hops.
2. **Rest: a burl** where the root meets the trunk, y 24, broad enough to stand and look back.
3. **Shelf fungus** up a damp crack: six shelves of different sizes, y 27 to 41, leaning rightward.
4. **Rest and run: a low limb** that leaves the bark at y 44, bows 20 m out over the water and comes back at y 50: about 50 m of running.
5. **Knots** of old broken branches, five, y 53 to 65, on from the limb's end.
6. **The crown limb** at y 68, just under where the head starts to widen, running 60 m out toward the lake. The top.

**Hops**: 21, rises 2.3 to 3.3 m, gaps 2.0 to 5.3 m. The measured Novice reach at a 3 m rise is 6.1 m, and every edge 1.5 to 2.3 m over the
feet can be grabbed. **Quick**: about 290 m of path, mostly run at 7 m/s (measured), no climbing state anywhere: **about 50 s** (worked out).
**A fall** lands in deep water: no damage; the cost is the swim back to the root, under 100 m.
**At the top**: the first view over the whole pit from inside it, the crystals close overhead, and pod A.

**Taste, honestly**: the drawing shows the pieces zigzagging. Built, the sizes must differ more than the table's dots suggest, and Look's roots
and bark should run between the pieces so that they read as one tree's growth, not as steps.

### The smallest true pod

- **Take it**: jump into its stalk, as a ledge is caught; no new button.
- **It flies** toward where you look (flat only), turning slowly (60 degrees a second), 14 m/s forward and **4 m/s down** (a ratio of 3.5 : 1;
  a fall reaches 15 to 18 m/s). No moves while holding. A hit knocks you off.
- **Leave it**: jump lets go (you fall, keeping the forward speed); touching ground, water or a wall ends it. A landing from the glide is free.
- **Pod A**, at the end of the crown limb (-148, 560, y 68): 17 s, up to 235 m. Reaches the course's stones toward the Lip (-75, 375: 200 m),
  the shore a little short in water, or the middle of the lake (0, 600: 155 m).
- **Pod B**, under the low limb (-166, 592, y 47): 12 s, up to 165 m, to the mid-lake stones (-25, 550: 150 m). The halfway reward.
- **Pod C**, low over the long root's nose (-104.5, 635.6, y 4.2, 3.5 m over its floor; 2026-12-28): the first pod a player meets. A
  jump from the floor takes it; a glide west comes down on the root's ramp 6 m on (x -111, y 2.6 to 3.0), a few seconds and nothing
  gained. It hangs by the fork's tip in the drawing (the nearest, 70 m off). The owner: the pods were hard to figure out.
- A taken pod grows back in 10 s. It does not come back up: the way up is the root.

The reaches are arithmetic from the two speeds; whether the stones named are clear of the fall's curtain, which pushes a body down, is not
checked.

### What the Engine lead must build

A glide is a state with a clock in the World snapshot.

| field | where | bytes |
| --- | --- | --- |
| `glide: u16`, frames held, 0 is none (and which pod's speeds, if they ever differ) | per `Player` | 2 |
| `pods: [u16; 3]`, frames until each grows back | `World` | 6 |

`World` is 25,744 bytes of a 26,624 cap, `Player` 736: room. **Nothing new goes into `World::shift`**: the glide uses the player's own
position and velocity, and the pods' hanging places are a fixed table (as updraft vents are), not snapshot. If a pod ever hangs in the valley
its table is read through the map's origin, as drifts are.

**Nearest thing in the simulation**: `ride_the_air` in `state.rs` (an updraft: after gravity, it overrides the velocity of a body in the air,
and `fall_rule` starts a fall afresh from a push up) for the flight; the ledge hang (`Player::ledge`, a grip with a clock that a jump leaves)
for the taking and leaving. A drift (`sim::drift`) is **not** it: a drift is a function of the frame number, a glide starts when a person
takes it. The glide must also reset `fall_over` every frame, or letting go at the end is billed from the pod's height. Look: the pod, its
stalk, and the body's pose under it.

## For the Engine lead: the open-air flights

A fighter gaining height with nothing under or beside them, from the Lip's spawn (y 45), found by random search and then cut down (every
frame and key that could go, went; not proven shortest). Game replay format, **build e251e70**; both reproduce bit for bit:

    cargo run -p hunt --bin replay -- docs/world/trunks23/open-air_<class>_e251e70.replay --motion 1..440

- `open-air_dualmage_e251e70.replay`: 313 frames, **25 m up from one takeoff** without touching anything. A jump, Lance, Flurry dash four
  times, an air dodge, and jumps pressed in the air that rise at up to 48 m/s.
- `open-air_bloodmage_e251e70.replay`: 439 frames, **18 m over the spawn**. It returns to the floor between its set-ups (Black spike, jumps,
  air dodges, a drop off the Lip to a floor 9 m below); the last launch, a press of jump at frame 400 rising at 40 m/s, carries about 27 m
  from there.

`open-air_<class>_moves.txt` lists the keys as they are first pressed and the moves as they start, with height over the spawn. Not tried by
hand in the game, and not diagnosed.
`r3_pod_*_round2_round3.jpg`: left round 2 (a30886a9), right round 3, the four places as before. `r3_pod_15m_first_frame.png`: the first frame the game draws (one extra frame asked for). `r3_pod_C_from_below_side_root_top.png`: standing at -107, 633 (a little to the side, under the pod), looking 0.85 rad up at the root top and the pool of light. Start-up: no panic and no query conflict (B0001) in either log. Flicker or sorting of the additive core against the body cannot be judged from stills; none is visible in these.
Worst gap all round, metres, **out / in**. Solid radius in brackets.

| up (y) | -250, 640 | -780, 1040 | 690, 1180 | 230, 1300 | -340, 1210 |
| --- | --- | --- | --- | --- | --- |
| 0.5 | 14.9 / 0 (93) | 6.0 / 0 (38) | 14.9 / 0 (81) | 8.8 / 0 (46) | 10.5 / 0 (63) |
| 10 | 10.9 / 0 (89) | 4.5 / 0 (37) | 8.6 / 0 (78) | 5.7 / 0 (45) | 8.0 / 0 (60) |
| 20 | 8.0 / 1.7 (85) | 3.4 / 0 (37) | 7.1 / 0.2 (75) | 4.3 / 0 (44) | 5.8 / 0.3 (58) |
| 30 | 6.8 / 0.7 (81) | 1.8 / 1.2 (37) | 5.1 / 0.1 (73) | 3.5 / 1.2 (43) | 4.2 / 0.7 (56) |
| 40 | 7.6 / 0.7 (77) | 2.5 / 0 (36) | 5.5 / 0 (70) | 3.2 / 1.3 (42) | 3.1 / 1.5 (53) |
| 50 | 5.7 / 2.1 (73) | 2.9 / 0.3 (36) | 4.2 / 2.2 (68) | 3.4 / 0.8 (41) | 3.9 / 1.4 (51) |
| 60 | 5.7 / 2.6 (69) | 2.8 / 0.7 (35) | 5.9 / 0.9 (65) | 4.1 / 0.3 (40) | 4.3 / 0.5 (48) |
| 70 | 9.8 / 0 (65) | 5.4 / 0 (35) | 9.5 / 0 (62) | 6.5 / 0 (39) | 7.2 / 0 (46) |
| 80 | 17.7 / 0 (61) | 8.8 / 0 (34) | 17.6 / 0 (60) | 10.1 / 0 (38) | 11.9 / 0 (43) |
| 90 | 26.1 / 0 (57) | 16.9 / 0 (34) | 27.4 / 0 (57) | 17.5 / 0 (37) | 18.6 / 0 (41) |
| 100 | 40.0 / 0 (53) | 24.2 / 0 (34) | 40.8 / 0 (54) | 26.0 / 0 (36) | 29.4 / 0 (39) |
| 110 | 53.0 / 0 (49) | 36.4 / 0 (33) | 53.9 / 0 (52) | 37.0 / 0 (35) | 40.5 / 0 (36) |
| 120 | 69.1 / 0 (45) | 48.9 / 0 (33) | 71.5 / 0 (49) | 51.0 / 0 (34) | 49.1 / 0 (34) |
| 130 | 84.2 / 0 (41) | 67.1 / 0 (32) | 93.9 / 0 (46) | 67.1 / 0 (33) | 61.6 / 0 (31) |
| 134.5 | 93.8 / 0 (39) | 75.5 / 0 (32) | 106.8 / 0 (45) | 75.8 / 0 (32) | 68.7 / 0 (30) |

Worst vertex of the whole mesh, and how high the gap goes past a limit (1 m steps, 0.5 to 134.5):

| trunk | worst out (y, bearing) | worst in (y, bearing) | out > 0.1 m and > 0.5 m | in > 0.1 m | in > 0.5 m |
| --- | --- | --- | --- | --- | --- |
| -250, 640 | 93.9 m (135, 240) | 2.9 m (57, 315) | every height | y 15 to 68 | y 16 to 68 |
| -780, 1040 | 73.5 m (134, 308) | 1.3 m (32, 52) | every height | y 17 to 62 | y 23 to 61 |
| 690, 1180 | 106.1 m (134, 30) | 2.3 m (57, 22) | every height | y 20 to 66 | y 23 to 65 |
| 230, 1300 | 75.9 m (135, 285) | 1.5 m (41, 180) | every height | y 15 to 64 | y 22 to 63 |
| -340, 1210 | 68.7 m (134, 165) | 1.7 m (39, 338) | every height | y 19 to 66 | y 21 to 64 |

Bearing: 0 is +x, 90 is +z (away from the Lip). The mesh goes on to y 151, inside the lid.

### How high a body gets today, at -250, 640

Jumps (measured by `sim::fightspace`): full jump Champion 4.0 m, Blood mage 4.0, Elementalist 5.0, Reaver 5.1, Dual mage 6.0.

Beam search of random inputs (up to 80 steps of 0.4 s) on the Underfall's own world, counting only feet within 3 m of the trunk's surface;
world y, the lake at 0. A random search finds a floor, not the ceiling.

| | highest feet | highest stood on anything |
| --- | --- | --- |
| Champion | 18 | 9 |
| Shadow Reaver | 27 | 10 |
| Elementalist (her own stones) | 19 | 9 |
| Blood mage | 78 (airborne) | 48 (not diagnosed) |
| Dual mage | 57 (airborne) | 2 |

The starts were all round the trunk, some on the rising bank on its far side from the fall, which is where the 9 to 10 m of "stood" may come
from (not checked). No class gets onto the trunk itself: there is nothing on it to stand on. The Novice was tried only on a trunk behind
the wall (bare, flat ground): 7 m over the ground.

**The Blood mage and the Dual mage gain height in open air**, away from any trunk: searches reached 96 to 133 m, airborne, with repeated
mid-air boosts. Not diagnosed, and not tried by hand in the game: for the Engine lead.

### How high a shot gets

Worked out, not fired: the longest pointed reach, aimed up at the 85 degree limit, from 1.4 m above the feet. From the ground (y 2):
Elementalist 32 m (about y 35), Champion 25 (28), Blood mage 22 (25), Dual mage 16 (19), Reaver 14 (17). From the top of a jump add the
jump. Nothing reaches the flare (y 75) from the ground.

### The pictures (-250, 640)

![The body against the solid, facing the trunk](near_in.jpg)

`near_in.jpg`, the body against the solid on the Lip's side, facing it: **the whole screen is one dark green-black**. No body, no water, no
shape. The camera and the body are both inside the drawing.

![Facing along the trunk](near_along.jpg)

`near_along.jpg`, the same spot, facing along the bark: the body and the water show, but what stands to the left is the drawing's inside, a
flat slate field with a few stray lines on it, and the body wades where it looks as if there is wood.

![The trunk from the player's side](near_foot.jpg)

`near_foot.jpg`, from the shore side, about 190 m out: the best of them. The crystals give it scale. But it is one near-black green mass with
rings like a turned post, no bark, root or light on it; the foot meets the water in a clean edge with a pale rim; the head is a torn flat
star against the roof rather than boughs going into it.

## Part 2. The head is rock now (built)

`underfall/layout.rs` `heads()`: **three round tapers** on the near trunk, joints at y 65, 85, 110 and 135, radii 67.0, 69.5, 75.5 and 84 m,
the first being the shaft's own radius (no lip). Within 1.25 m of the table's "drawn between ribs" figure at y 75 to 135
(`tests/underfall_trunks.rs`). Below y 65 nothing changed. The pieces are hidden in the plan, so **no drawing changed and no file of
Look's**: the trunk is still drawn once, from its shaft.

What else reads those boxes: bodies, shots and the camera (they are large, so the camera holds off them): meant. `game::stream` draws nothing
for a hidden box. The lid's roof boxes only overlap them. The rent is nowhere within them. 27 `underfall*` test programs, `atlas`,
`determinism`, `ledges`, `every_edge`, `knobs` and `no_floats` passed with a first version (heads on all five, one column 0.6 m different);
`underfall_trunks`, `underfall` and `atlas` were run again on what is committed.

Measured off the mesh after (metres; worst all round):

| y | 70 | 80 | 90 | 100 | 110 | 120 | 130 | 134.5 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| out, before | 9.8 | 17.7 | 26.1 | 40.0 | 53.0 | 69.1 | 84.2 | 93.8 |
| out, now (the ribs) | 7.2 | 9.8 | 12.4 | 19.9 | 26.5 | 35.2 | 42.9 | 49.2 |
| in, now | 2.5 | 2.6 | 2.7 | 2.4 | 3.0 | 2.5 | 2.2 | 1.2 |

**What Look must do**, above y 75: flatten the ribs, and also the flute noise (+-3.5 % of the radius, +-2.5 m) and the beds, or the "in" stays
at about 3 m: the solid sits on the formula, the mesh wanders round it.

## Part 3. A way up -250, 640 (proposal, nothing built)

**The lead's ruling on it (2026-12-24): the place, the falls and the pods are right; the way itself is not yet.** Drawn, it is 21 steps at
nearly one spacing: a stair, which is what this pit must not have. Before it is built it becomes **runs and not hops**:
- **One great root you run up**, thick as a road (6 to 9 m), coming out of the water in one long curve: 24 m of height over 80 to 100 m of
  running (15 degrees or so, walkable), broken in two places where you jump the gap.
- The burl, then **no more than three shelves**, each big enough to stand a wagon on, to the low limb.
- **The low limb**, run as drawn, and **one more limb** leaning on it that carries you to the crown limb: not five knots.
- So about 8 hops, none alike, four runs, and the shape said in one line: up the root, across the fungus, out along two limbs.
Not measured: whether a body runs up a root made of turned boxes without catching on their edges. That is the first thing to try.

**Which and why**: it is the only one reachable; it is the great dark shape right of the fall in the first frame (20 degrees off the spawn's
facing); the water at its foot, bearing 300 to 350 (the Lip's side, 0 is +x, 90 is +z), is 2 to 3 m deep, so **every fall from a way on that
face is free**. It is well off the waterfall climb, which stays the one obvious way.

![From above](way_above.jpg)

![Side on](way_side.jpg)

In order, from the water (heights over the lake):

1. **A great root**, rising out of the water 48 m off the bark: eight humps, none alike, 1 to 21 m. 7 hops.
2. **Rest: a burl** where the root meets the trunk, y 24, broad enough to stand and look back.
3. **Shelf fungus** up a damp crack: six shelves of different sizes, y 27 to 41, leaning rightward.
4. **Rest and run: a low limb** that leaves the bark at y 44, bows 20 m out over the water and comes back at y 50: about 50 m of running.
5. **Knots** of old broken branches, five, y 53 to 65, on from the limb's end.
6. **The crown limb** at y 68, just under where the head starts to widen, running 60 m out toward the lake. The top.

**Hops**: 21, rises 2.3 to 3.3 m, gaps 2.0 to 5.3 m. The measured Novice reach at a 3 m rise is 6.1 m, and every edge 1.5 to 2.3 m over the
feet can be grabbed. **Quick**: about 290 m of path, mostly run at 7 m/s (measured), no climbing state anywhere: **about 50 s** (worked out).
**A fall** lands in deep water: no damage; the cost is the swim back to the root, under 100 m.
**At the top**: the first view over the whole pit from inside it, the crystals close overhead, and pod A.

**Taste, honestly**: the drawing shows the pieces zigzagging. Built, the sizes must differ more than the table's dots suggest, and Look's roots
and bark should run between the pieces so that they read as one tree's growth, not as steps.

### The smallest true pod

- **Take it**: jump into its stalk, as a ledge is caught; no new button.
- **It flies** toward where you look (flat only), turning slowly (60 degrees a second), 14 m/s forward and **4 m/s down** (a ratio of 3.5 : 1;
  a fall reaches 15 to 18 m/s). No moves while holding. A hit knocks you off.
- **Leave it**: jump lets go (you fall, keeping the forward speed); touching ground, water or a wall ends it. A landing from the glide is free.
- **Pod A**, at the end of the crown limb (-148, 560, y 68): 17 s, up to 235 m. Reaches the course's stones toward the Lip (-75, 375: 200 m),
  the shore a little short in water, or the middle of the lake (0, 600: 155 m).
- **Pod B**, under the low limb (-166, 592, y 47): 12 s, up to 165 m, to the mid-lake stones (-25, 550: 150 m). The halfway reward.
- **Pod C**, low over the long root's nose (-104.5, 635.6, y 4.2, 3.5 m over its floor; 2026-12-28): the first pod a player meets. A
  jump from the floor takes it; a glide west comes down on the root's ramp 6 m on (x -111, y 2.6 to 3.0), a few seconds and nothing
  gained. It hangs by the fork's tip in the drawing (the nearest, 70 m off). The owner: the pods were hard to figure out.
- A taken pod grows back in 10 s. It does not come back up: the way up is the root.

The reaches are arithmetic from the two speeds; whether the stones named are clear of the fall's curtain, which pushes a body down, is not
checked.

### What the Engine lead must build

A glide is a state with a clock in the World snapshot.

| field | where | bytes |
| --- | --- | --- |
| `glide: u16`, frames held, 0 is none (and which pod's speeds, if they ever differ) | per `Player` | 2 |
| `pods: [u16; 3]`, frames until each grows back | `World` | 6 |

`World` is 25,744 bytes of a 26,624 cap, `Player` 736: room. **Nothing new goes into `World::shift`**: the glide uses the player's own
position and velocity, and the pods' hanging places are a fixed table (as updraft vents are), not snapshot. If a pod ever hangs in the valley
its table is read through the map's origin, as drifts are.

**Nearest thing in the simulation**: `ride_the_air` in `state.rs` (an updraft: after gravity, it overrides the velocity of a body in the air,
and `fall_rule` starts a fall afresh from a push up) for the flight; the ledge hang (`Player::ledge`, a grip with a clock that a jump leaves)
for the taking and leaving. A drift (`sim::drift`) is **not** it: a drift is a function of the frame number, a glide starts when a person
takes it. The glide must also reset `fall_over` every frame, or letting go at the end is billed from the pod's height. Look: the pod, its
stalk, and the body's pose under it.

## For the Engine lead: the open-air flights

A fighter gaining height with nothing under or beside them, from the Lip's spawn (y 45), found by random search and then cut down (every
frame and key that could go, went; not proven shortest). Game replay format, **build e251e70**; both reproduce bit for bit:

    cargo run -p hunt --bin replay -- docs/world/trunks23/open-air_<class>_e251e70.replay --motion 1..440

- `open-air_dualmage_e251e70.replay`: 313 frames, **25 m up from one takeoff** without touching anything. A jump, Lance, Flurry dash four
  times, an air dodge, and jumps pressed in the air that rise at up to 48 m/s.
- `open-air_bloodmage_e251e70.replay`: 439 frames, **18 m over the spawn**. It returns to the floor between its set-ups (Black spike, jumps,
  air dodges, a drop off the Lip to a floor 9 m below); the last launch, a press of jump at frame 400 rising at 40 m/s, carries about 27 m
  from there.

`open-air_<class>_moves.txt` lists the keys as they are first pressed and the moves as they start, with height over the spawn. Not tried by
hand in the game, and not diagnosed.
