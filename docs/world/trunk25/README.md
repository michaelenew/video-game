# The one giant trunk: its shape and the way up it (2026-12-24)

The trunk a player can reach, map `(-250, 640)` (`docs/world/trunks23`). Its outline is solids now, and it can be climbed. It is drawn
by a **plain stopgap** until the drawing lead draws it.

Table: `crates/sim/src/underfall/root.rs`. Tests: `underfall_root`, `underfall_trunks`, `underfall_way`.

## Biggest faults

1. **Letting go of pod A at the wrong moment over the trunk's side kills** (below: The two pods). (The pictures at the foot of this
   page are of the old stopgap drawing; the bark is on `docs/world/trunk26`.)
2. **The limbs are swung toward the shore.** To keep every fall under 400 they lie on bearings 322 to 345, clear of the long root,
   so from the shore they come partly toward the eye and their sag reads less than it does level side-on.
3. **One walk off costs 440**: from the burl toward the bark goes up the long root above the way and off its flank. The root is as
   it was; accepted.
4. **The wake ledge does not see the bay or the roots.** The builder's hill and its spiral (`layout::HILL`) stand on the sight line.
   Ruled: the hill stays; the bay is judged from the lake and the shore.
5. **The climb has not been walked by a person.** The times below are one pair of scripted hands.

## The shape

Bearing 0 is +x, 90 is +z; the wake ledge is at 290.

- **Shaft**: `layout::STEMS[0]` narrowed from 95 m to 76 m at the foot, 39.5 m at the roof. Four **swells** (`SWELLS`) keep it from
  being a cylinder.
- **Roots** (`ROOTS`), lengths along the line:

| root | toward | length | crest | crest / foot wide, at most |
| --- | --- | --- | --- | --- |
| the long root (the way) | 358 | 100 m | 56 to -1.5 | 9.6 / 24 m |
| the far great root | 258 | 118 m | 62 to 1 | 8.8 / 26 m |
| the forked root, and its fork | 16, 30 | 88, 45 m | 38 to -0.5 | 5.6 / 16 m |
| the west root | 236 | 75 m | 36 to -0.5 | 4.8 / 16 m |
| three small ones | 38, 215, 147 | 39 to 51 m | 13 to 18 | 4 / 12 m |

  The bare bay is between the far great root (258) and the long root (358), toward the wake ledge.
- **Head** (`BOUGHS`): four boughs of seven round tapers, beginning inside the shaft, their middles walking out about 5 m a piece;
  r 48, 40, 34 and 37 m at the roof. Reaches 114, 100, 92, 88. The bay is bare to the roof. `geology::ROOTS` start at their ends.

**Solids**: 1131 in the shape: 4 swells, 28 bough rounds, 633 root pieces (251 of them the long root), the rest the way's limbs and
shelves. The `budget` tests pass; the cost of an advance on the trunk was not measured again after the limbs.

## For the drawing lead

Draw from these; centimetres, heights over the lake, a bearing a 16-bit turn.

| what | function |
| --- | --- |
| shaft | `shaft_radius(y, turn)` (swells counted) |
| bough | `bough_at(b, y)`, a middle from the axis and a radius. There is no one radius a bearing for the head: there is air between |
| root | `root_at(r, s)` (middle, crest, half width at crest and at the bed, its cleft cut), `root_half(node, y)` for the flank |
| limb | `LIMBS`: the low limb, the crown limb, the fork; `limb_at(l, s)` (middle, top, half), `limb_deep(half)` (round: twice the half), `collar(l)` |
| burl, shelves | `RESTS`, `rest_solid` |

**What stands proud of what** (measured by `underfall_root` on roots): a root's solids stand at most 0.59 m over its crest and 0.58 m
outside its flank. They fall short of the face by up to 1.1 m, at the tips by the water; 20 of 3945 samples are over 0.8 m off either
way. So in those places a face drawn to the function stands further outside the solid than the 0.15 m asked. A bough's solids stand up
to 2.5 m off its smooth line, all above 66 m, out of reach. The limbs' solids were not measured against `limb_at`.

The bark is drawn now (`docs/world/look20/trunk`, `docs/world/trunk26`); the stopgap is gone.

## Mended against the line (12-24), and what moved for the drawing

The trunk passed its own tests and failed the full check with the line. Every number of the outline that changed (centimetres, map):

| what | was | is |
| --- | --- | --- |
| the north swell `(945, -4092)`, radius at the bed | 4000 | 3400 (the west herd swayed into its foot) |
| the long root, after the node at x -112 | one node `(-10009, 63477)`, crest -150, half 220, foot 400 | `(-10600, 63617)` crest 75, half 350, foot 400; `(-10009, 63477)` crest 70, half 350, foot 350. Same length |
| the forked root's end | `(-12350, 67627)`, crest -50, half 100 | `(-12717, 67417)`, crest 70, half 250: 4.2 m shorter |
| its fork's end | `(-13950, 70380)`, crest -50, half 80 | `(-14160, 70073)`, crest 70, half 200: 3.7 m shorter |
| crystals | 334 | 331: three of size 2, at (-147, 597), (-152, 599), (-161, 602), where a bough hung under them |

**For the drawing lead, one new stone** (49e9e536, `root::KNEE`): round, straight sided, middle (-299.2, 589.2), from the bed to 22 m,
radius 5 m, in the crotch of the west root and the shaft, level with the root's crest. It is not drawn yet. Without it the root's
flaring flank and the shaft held a falling body in the air for good (31 of 2337 drops); `tests/underfall_drops.rs` drops bodies all
round the trunk and none is held.

**A root that ends in deep water ends in a nose** (`root::NOSE`): from where its crest has come down to 0.85 m, one straight box to
the last node and a round end of the same half width, top 0.7 m, standing on the bed. No tapers or thin slabs there: a swimmer is held
off a flaring face and a stair of slabs can be climbed from one side only. Draw the end blunt and round, not diving.

Swum at from 16 bearings by the Novice, holding forward: every bearing that has 1.6 m of water to start in gets up on to the 0.7 m top
(long root 13 of 13 in 1.4 to 1.8 s from 6 m off; forked root 7 of 7; its fork 2 of 2). The other bearings are the root's own side or
water shallow enough to wade, and were not measured.

**The walked limbs step smaller** (55b984b2): the belly steps 30 cm at most, and a joint's disc no longer hangs under a sloping
underside. No node moved. Solid faces more than 0.8 m proud of the drawn section (`bark::Branch::section`, re-worked in a scratch
measure): low limb 1258 to 144, crown limb 2112 to 211, the fork 21.

**For the drawing lead: what is left proud is the disc at each limb's far end**, which stands a half width past where the drawn limb
stops. All the faces still over 0.8 m are there:

| limb | disc past the end | proud at most |
| --- | --- | --- |
| low | 1.25 m | 1.31 m |
| crown | 1.45 m | 1.46 m |
| fork | 0.90 m | 0.96 m |

Round each drawn end by its own half width and they lie on it.

## The ways up after the walkers (12-24, evening)

Blind walkers were called by the tree and none got up it. The forked root read as a stair and turned away under them; the long root's
cleft read as a stop; the walls could not be climbed out on. Changed in 1faec0c0 (this section's numbers replace those above where
they differ):

- **Both roots' ends are ways, and meet at the burl.** The forked root's stair is carried straight on by **the arched root** (a fourth
  limb), up to the long root's crest at 22.4 m, with no jump. Its fork walks to the same place.
- **The old stair past the bend ends in broken wood**: an 8 m face and two splinters.
- **The cleft's floor is 2.2 m higher.**
- **Three shelves**, each jump 3.3 m, so that no turn on the way passes 55 degrees.
- **The finish is pod B.** Pod A is a side way: the crown limb and fork switch back twice.

Measured (`underfall_way`), from the water off a root's end to pod B in the hands, no health lost: the Novice 33.5 s by the long root,
29.9 by the forked root, 31.6 by its fork; the movers 29.0 to 33.6. Not walked by a person.

**A walker's trap found, for Engine:** two lips within a body's radius, the lower met first, stop a walk (the step up finds the higher
one in its headroom and the body is pushed back). It stopped walkers where the forked root and its fork cross; a flat landing mends it
here.

**For Rig**: a pod in clear view on the way from the top of the crown limb's hanging end, (-138, 558.5), 45.9 m, heading 322 (pod B,
20 m), and from the fork, (-150, 599.6), 60.6 m, heading 358 (pod A, 37 m). Worked out from the shapes, not looked at in the game.

### For the drawing lead (1faec0c0)

Centimetres. All of it is in `root.rs`.

| what | was | is |
| --- | --- | --- |
| `ROOTS[0].cleft` | (6300, 6700, 560) | (6300, 6700, 780) |
| forked root, new node before (-14952, 66136) | | (-15300, 66178), crest 1600, half 250, foot 790 |
| forked root, `cleft` (the broken face) | none | (5440, 5790, 800) |
| forked root, two new nodes after (-14952, 66136) | | (-14518, 66385) 800/260/800; (-12847, 67342) 80/250/260 |
| its fork, new node after its first | | (-14917, 66635) 800/180/500 |
| `LIMBS[3]`, the arched root (`root::ARCH`), appended last: (x, z, top, half) | | (-17200, 63590, 2245, 330), (-17000, 63826, 2195, 310), (-16180, 64740, 1580, 280), (-15540, 65470, 1090, 260), (-15150, 65912, 800, 250), (-14952, 66136, 800, 240), (-14750, 66360, 799, 190) |
| `SPLINTERS`, new: (x, z, from, top, foot r, point r) | | (-15395, 66115, 1500, 1870, 75, 15), (-15465, 66300, 1500, 1730, 55, 12) |
| `RESTS[1]` | (-17900, 62320), 2460, (500, 340), 160 | (-18115, 62590), 2450, (440, 310), 150 |
| `RESTS[2]` | (-18200, 61540), 2820, (460, 280), 140 | (-18620, 61950), 2780, (360, 230), 120 |
| `RESTS[3]`, new | | (-18585, 61250), 3110, (420, 260), 140 |

- **The arch has no collar**, solid or drawn: it grows from no bark. Both its ends are buried. Its steepest is 30 degrees.
- **The broken face** at (-153, 662) wants a broken look; no corner disc stands at its head.
- The toes at the water came after it: the next section.

### The toes (48b6f2d4)

Four low spurs at the water, ways out of the lake, with no promise of a way up. `ROOTS[8]` to `ROOTS[11]`, appended last: (x, z, crest,
half, foot), centimetres. None has a cleft. They are solid and, like any root, made by `root_solids` from the nodes.

| root | nodes |
| --- | --- |
| `ROOTS[8]`, under the long root | (-17300, 62900, 70, 250, 260), (-16800, 61400, 70, 250, 250) |
| `ROOTS[9]`, between the roots | (-15200, 64300, 70, 250, 260), (-14900, 65500, 70, 250, 250) |
| `ROOTS[10]`, its arm toward the lake | (-14900, 65500, 70, 280, 290), (-13400, 65700, 70, 280, 280) |
| `ROOTS[11]`, in the hollow | (-14830, 67200, 620, 220, 450), (-17436, 68145, 80, 250, 260), (-18900, 68300, 70, 250, 250) |

- The flat ones are blunt logs awash, 0.7 m over the water.
- The hollow's toe walks up to the fork. It ends **against the shaft**: draw it running into the bark. Short of that a swimmer went
  round its end into a bare corner and stayed there.
- From the nose of `ROOTS[8]` and of `ROOTS[10]` the long root or the forked root is in view near its end. From the arm it is the forked
  root's own flank that is seen, about 4 m short of its end.

Measured (`underfall_way`): the Novice, swimming toward the tree with a jump a second from the six places where walkers failed, stands on
a root in 0 to 14.9 s; none stays closed. A step standing or walking by the roots costs 9.9 us on average, 9.6 before (nine places, the
quickest of 7 passes); the worst place, the long root's cleft, 11.3 (99th of its frames in a hundred 19.9, 19.2 before).

## The two pods

Hung (`glide::LAID`): **A** off the end of the fork at (-118.1, 598.5), hands at 66.2 m; **B** off the end of the low limb at
(-126.4, 549), hands at 45.9 m. Each is 2 m out from the wood and 6.4 m over it. Drawn by a stopgap pear on a stalk
(`game/src/pod_stopgap.rs`).

**Nobody takes one by accident**: running on off the end without jumping passes far under it, for every body, and so does a tapped
jump. Both hang past where the way up goes (A past the view, B past where the way leaves the low limb).

**Taken** by a held jump toward it, begun this far short of the wood's end (measured at 0.25 m steps):

| body | pod A | pod B |
| --- | --- | --- |
| Novice, Champion, Blood mage | 0 to 3.25 m | 0 to 4.5 m |
| Shadow Reaver, Elementalist | 0 to 4.75 m | 0 to 5.5 m |
| Dual mage | 0 to 1.5, 3.25 to 6 m | 0 to 1.5, 3.75 to 6 m |

Run up 0.8 of a half width off the middle, pod B is taken from one side only: the crown limb's hanging end is over the other.

**Flown** with the look held, the Novice (the movers within a few metres but where noted). Bearing 0 is +x, 90 is +z:

| look | pod A | pod B |
| --- | --- | --- |
| 0 | 194 m, 16 s, swim | 135 m, 11 s, swim |
| 45 | 211 m, 16 s, swim | 144 m, 11 s, land |
| 90 | 220 m, 16 s, land | 156 m, 12 s, wade |
| 135 | 215 m, 16 s, land | 9 m, back on to the limb |
| 180 | 12 m, back on to the fork | 136 m, 12 s, wade |
| 225 | 213 m, 16 s, land | 154 m, 12 s, wade |
| 270 | 165 m, 14 s, land | 110 m, 10 s, land |
| 315 | 210 m, 16 s, swim | 129 m, 11 s, swim |

**Staying on to the end costs nothing**: 96 whole flights (six bodies, two pods, eight looks), every one free and none ending stuck.
That took two lines in `glide::fly` (Engine agreed): a wall is no longer an end, and a glide is never raised by what it scrapes.
`tests/glide.rs` holds a body into the trunk from all round and into every root's corner: down every second, her middle never in the
wood (0 of 73,061 frames; her head neither).

**Letting go** (**measured before the falls rule** that is on the line now: in the Underfall no fall takes more than a third of a whole bar,
and water takes most of one; so the deaths, the 973 of 1,000 and the half-way figures below are out of date once merged, and were not
measured again) costs what a fall costs. The share of the flight's time at which it would kill, released every 10 frames (Novice / Dual
mage, of 1000 health; the plain look is straight off the limb's end):

| pod | plain | 0 | 45 | 90 | 135 | 180 | 225 | 270 | 315 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A | 0 | 0 | 0 | 7 / 6% | 11 / 16% | 0 | 0 | 0 | 0 |
| B | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |

**Straight off pod A, the worst moment to let go takes 973 of 1,000**: it does not kill, and leaves 27.

**Half way, the Novice**: nothing on most looks; pod A at 90, 135, 225 takes 621, 637, 649; pod B at 90, 180, 225 takes 110, 347, 345.
Every landing left the body free to walk or swim off.

**Neither the climb nor the roof is reached** (worked out from the glide's two speeds and every stand's top, not flown): within a glide of
pod A lie the climb's foot stones (to 5.9 m) and the old lookout at 24 m, which is not on the climb; the climb's next stand is at 46 m and
pod A is 9 m short of it. Pod B reaches nothing over 7.4 m. The glide only goes down, so never the roof at 135. Not checked: what a
class's air moves can add after letting go.

![From the fork's end](pod_fork.jpg)

`pod_fork.jpg`. Wrong: a flat yellow pear with no light or shade; the stalk is two straight brown bars that leave the frame and hang from
nothing; the eye is in the fighter's head when looking up, so no fighter; the dark upright lines by the fall read as part of it.

![From the low limb](pod_low.jpg)

`pod_low.jpg`. Wrong: the same flat pear and bar stalk; the limb one stands on is out of the frame, so how far off it hangs cannot be
judged.

No picture of hanging from a pod over the lake: the screenshot hook put the body in the water, not on the pod.

## The way up: two limbs and a fork


Up the long root from the water and over its **cleft** (jump 1), the **burl** at 21 m, **two shelves** (jumps 2 and 3: 24.6, 28.2 m),
on to **the low limb** (jump 4), out along it, up on to the hanging end of **the crown limb** (jump 5), in and up it, and out **its
fork** to the view.

| limb | leaves | thick at the bark | length | heights | ends |
| --- | --- | --- | --- | --- | --- |
| low | the bark at about 31 m | 8 m | about 87 m from the bark | 29.5 rising to 42.8, then 39.5 | 2.5 m, drooped |
| crown | the bark at about 60 m | 10 m | about 90 m | 59.5 to 60.5 at the fork, then down at 18 degrees to 44.5 | 2.9 m, across the low limb, 3.0 m over it |
| fork | the crown limb at its highest | 6 m | 49 m | 60.5, 61 near the end, 59.8 | 1.8 m, over the deep water |

Each is round, thinner all the way from where it grows, and none turns up at its end. A limb's solids are its back at full width
and a narrower belly, so a round face can be drawn with no foot off its edge; the last metres (half width 2 m or less) do not lean in.

Measured (`underfall_way`), by the Novice and every one of the movers:
- From the water to the fork's end: **41 to 44 s**, 5 jumps.
- Every run walked up and down, middle and both sides: no snag, no hang. The low limb's run is walked to 6 m short of where the
  crown limb lies across it.
- A dodge or a jump on the way catches on nothing. A swimmer gets on by the root's tip. A body in the cleft gets out.
- **436 walks off** (Novice and Dual mage): nobody killed, nobody left hanging; 414 cost nothing; the worst 400 of 1000, but the one
  walk up the long root (440, above).
- Nothing else stands within 3 m of it (stones on the lake bed aside), and all of it is west of x -90, off the waterfall climb.

## Water

Where the old bark stood is shallows 0.6 to 0.8 m deep on bearings 0 to 50 and 260 to 300, dry ground 60 to 240. It is deep from the
new bark on 325 to 355; on 310 from about 10 m out, on 300 from about 20 m. The way's limbs hang over 322 to 345.
The long root runs out under bearing 355, and a body walking off something 60 m up drifts some 20 m: that is why the high limbs stand
well off it.

## Tests

`lib`, `underfall`, `underfall_hang`, `no_traps`, `every_edge`, `underfall_table` (did not move), `underfall_trunks` (rewritten: the old
round head it pinned is gone; `trunk_radius` dropped), `underfall_root`, `underfall_way`, `underfall_columns`, `underfall_line_falls`,
`atlas`, `determinism`, `bred_world`, `knobs` (`root.rs` listed as level data), `no_floats`, `cold_start`, `budget`, `play`'s `placed`:
all pass. Not run: `gate.sh`, clippy, the `game` crate's tests, the browser build.

## Pictures (the game, the fighter's own camera, pitch -0.15)

![From the shore](shore.jpg)

`shore.jpg`, from (-140, 440): two long limbs sag out to the left of the shaft, the low one with the crown limb over it. Wrong: flat
planks of one tone; the head and the fork's line are cut off by the frame; the roots are a grey skirt from here.

![From the lake](lake.jpg)

`lake.jpg`, from (-60, 520), swimming: **the worst view.** This is bearing 328, and the limbs point at the eye: they read as a
crooked zigzag, not two long limbs. The price of keeping them off the long root and over deep water.

![On the low limb](on_limb.jpg)

`on_limb.jpg`: a clear road out over the lake, the crown limb overhead. Wrong: a plank, and both limbs show their bends as hard
corners.

![The hanging end](hanging_end.jpg)

`hanging_end.jpg`: the crown limb comes down across the path ahead, and it reads as the next thing to get on. Wrong: seen end on
it is a slab, with nothing to say it is the underside of a bough.

![The fork's end](fork_end.jpg)

`fork_end.jpg`: the view is the reward: the fall, its stones, the lake. Wrong: the end is a square cut.

Of the roots, which did not change (the wake ledge's picture is from before the limbs):

![From the wake ledge](wake.jpg)

`wake.jpg`: the hill and its spiral hide the trunk's lower half.

![At the long root's foot](foot.jpg)

`foot.jpg`: the root rises out of the water toward the shelves. Wrong: it is a row of wedges with hard edges, not a root.

![On the long root](on_root.jpg)

`on_root.jpg`: a clear road to the burl. Wrong: two grey walls and a ramp; nothing says wood.
