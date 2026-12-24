# The one giant trunk: its shape and the way up it (2026-12-24)

The trunk a player can reach, map `(-250, 640)` (`docs/world/trunks23`). Its outline is solids now, and it can be climbed. It is drawn
by a **plain stopgap** until the drawing lead draws it.

Table: `crates/sim/src/underfall/root.rs`. Tests: `underfall_root`, `underfall_trunks`, `underfall_way`.

## Biggest faults

1. **It is drawn flat**: one tone, hard edges at every bend, no bark. The shelves read as dishes and the limbs as brackets on a wall.
2. **The wake ledge does not see the bay or the roots.** The builder's hill and its spiral (`layout::HILL`) stand on the sight line: from
   there you see the head and the hill before it. Ruled: the hill stays; the bay is judged from the lake and the shore.
3. **The climb has not been walked by a person.** The times below are one pair of scripted hands.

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

**Solids**: 866 beside the shaft: 4 swells, 28 bough rounds, 633 root pieces (251 of them the long root), 201 of the way's limbs and
rests. An advance costs 9.5 to 12.8 us beside and on the trunk (budget about 350). Measured.

## For the drawing lead

Draw from these; centimetres, heights over the lake, a bearing a 16-bit turn.

| what | function |
| --- | --- |
| shaft | `shaft_radius(y, turn)` (swells counted) |
| bough | `bough_at(b, y)`, a middle from the axis and a radius. There is no one radius a bearing for the head: there is air between |
| root | `root_at(r, s)` (middle, crest, half width at crest and at the bed, its cleft cut), `root_half(node, y)` for the flank |
| limb | `limb_at(l, s)` (middle, top, half), `limb_deep(half)`, `collar(l)` |
| burl, shelves, knot | `RESTS`, `rest_solid` |

**What stands proud of what** (measured by `underfall_root` on roots): a root's solids stand at most 0.59 m over its crest and 0.58 m
outside its flank. They fall short of the face by up to 1.1 m, at the tips by the water; 20 of 3945 samples are over 0.8 m off either
way. So in those places a face drawn to the function stands further outside the solid than the 0.15 m asked. A bough's solids stand up
to 2.5 m off its smooth line, all above 66 m, out of reach. The limbs' solids were not measured against `limb_at`.

The stopgap is `crates/game/src/trunk_stopgap.rs` and one call in `arenas::solid_mesh`: throw both away. `look::growth::STEM_SOLID_HEAD`
still holds the old drum head.

## The way up

Up the long root from the water and over its **cleft** (jump 1), the **burl** at 21 m, **three shelves** (jumps 2 to 4: 24.6, 28.2,
31.6 m), **the low limb** out (jump 5; 68 m long, 34 to 39 m), **the leaning limb** back in to the bark (jump 6; 63 m, 41 to 50 m),
a **knot** (jump 7), **the crown limb** out (jump 8; 108 m, 56 m up), ending over the lake with the fall in view. Every limb starts
inside the bark in a collar; only its far end is in the air.

Measured (`underfall_way`), by the Novice and every one of the movers:
- From the water to the crown's end: **54 to 55 s**.
- Every run walked up and down, middle and both sides: no snag, no hang. Going down is still small hops, as in root24.
- A dodge or a jump on the way catches on nothing. A swimmer gets on by the tip (further up the flanks are a wall). A body in the
  cleft gets out.
- **540 walks off** (Novice and Dual mage): nobody killed, nobody left hanging; 475 cost nothing; the worst 779 of 1000.
- Nothing else stands within 3 m of it (stones on the lake bed aside), and all of it is west of x -90, off the waterfall climb.

## Water

Where the old bark stood is shallows 0.6 to 0.8 m deep on bearings 0 to 50 and 260 to 300, dry ground 60 to 240. It is deep from the
new bark on 325 to 355; on 310 from about 10 m out, on 300 from about 20 m. The way's high pieces hang over 300 to 355.

## Tests

`lib`, `underfall`, `underfall_hang`, `no_traps`, `every_edge`, `underfall_table` (did not move), `underfall_trunks` (rewritten: the old
round head it pinned is gone; `trunk_radius` dropped), `underfall_root`, `underfall_way`, `underfall_columns`, `underfall_line_falls`,
`atlas`, `determinism`, `bred_world`, `knobs` (`root.rs` listed as level data), `no_floats`, `cold_start`, `budget`, `play`'s `placed`:
all pass. Not run: `gate.sh`, clippy, the `game` crate's tests, the browser build.

## Pictures (the game, the fighter's own camera)

![From the shore](shore.jpg)

`shore.jpg`: it reads as a tree: two great roots fanning into the water, boughs parting at the head, the way on the left. Wrong: flat;
the limbs read as brackets and the shelves as discs; the head is cut off by the frame.

![From the wake ledge](wake.jpg)

`wake.jpg`: the hill and its spiral hide the trunk's lower half (taken before the way's limbs were thickened).

![At the long root's foot](foot.jpg)

`foot.jpg`: the root rises out of the water toward the shelves. Wrong: it is a row of wedges with hard edges, not a root.

![On the long root](on_root.jpg)

`on_root.jpg`: a clear road to the burl. Wrong: two grey walls and a ramp; nothing says wood.

![On the low limb](on_limb.jpg)

`on_limb.jpg`: the limb runs out over the lake at the fall. Wrong: a plank with a sharp kink.

![The crown limb's end](crown_end.jpg)

`crown_end.jpg`: the view is the reward: the fall, its stones, the lake. Wrong: the end is a square cut.
