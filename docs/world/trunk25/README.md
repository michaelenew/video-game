# The one giant trunk: its shape and the way up it (2026-12-24)

The trunk a player can reach, map `(-250, 640)` (`docs/world/trunks23`). Its outline is solids now, and it can be climbed. It is drawn
by a **plain stopgap** until the drawing lead draws it.

Table: `crates/sim/src/underfall/root.rs`. Tests: `underfall_root`, `underfall_trunks`, `underfall_way`.

## Biggest faults

1. **It is drawn flat**: one tone, hard edges at every bend, no bark. The shelves read as dishes. (The drawing lead's to replace.)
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

The stopgap is `crates/game/src/trunk_stopgap.rs` and one call in `arenas::solid_mesh`: throw both away. `look::growth::STEM_SOLID_HEAD`
still holds the old drum head.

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
