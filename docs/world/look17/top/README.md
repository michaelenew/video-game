# The things standing on the lid (look, round 17)

The mat, the Tumble, the peg and the lip's two crystals fell through to the
generic drawings: flat green drums, smeared tan lumps, a lilac slab and a
green stalk. They are drawn now by `forms::field` (the lit crystal by
`game::crystal`, unlit, as the cave's are), inside the solids the simulation
holds. Nothing in `sim` changed. Colours are `look::summit` and
`look::crystal`.

- **The mat** (`shelf::mat`): tussocks with a level grazed crown at the
  solid's top, a worn shoulder, ragged sides in their own share of straw,
  grass hanging over and standing out, a foot in the ground's own colour. The
  bushes are the same shape in darker heath.
- **The Tumble**, the mat's scree and the peg's first step: broken blocks in
  the mountain's stone, broad faces, a flat top with cracks, lichen and on
  some a skin of turf, rubble at the foot.
- **The peg**: grey ribbed stem with dark grooves, growth rings and splinters
  on the cut top, ledges in the same stone.
- **The crystals**: six-sided points, one lit, one dark.

What stands on the mat, Tumble and peg is hidden while the camera is under the
lid (`OnTheLid`, which now carries its own height). The two crystals are not:
they are seen from the Lip.

## Drawn against solid

Measured by the tests in `forms::field`, on every solid.

| | outside the solid, most | inside it, most | top off level |
| --- | --- | --- | --- |
| hummocks (75) | 0.19 m | 0.24 m | 0.6 cm |
| bushes (8) | 0.20 m | 0.20 m | 0.5 cm |
| blocks (244) | 0.19 m | 0.53 m | 4.5 cm |
| peg: drums, cut top, ledges | 0.09 m | not measured | 0.0 cm |

The blocks' 0.53 m is a broken corner or a fracture in a side; a body stopped
by the solid there stops short of the rock it sees. Grass blades, sprays and
rubble stand further out than these figures (up to about 0.4 m) and up to
0.25 m over a top; they cast no shadow and are walked through. The crystals
are not measured: the lit one's top comes to a point where the solid's is
0.6 m across.

## Pictures

`DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg
SHOT_YAW=radians SHOT_PITCH=p game --underfall --novice`, yaw being the face
in radians.

| picture | x,z,y | face, pitch | what is still wrong after |
| --- | --- | --- | --- |
| mat_in | -78,604,193 | 182, -0.22 | **Still reads as round stumps** more than tussocks: the solids are steep flat-topped cones and the drawing keeps to them. The rim is a plain ring with an ink line. Blades read as painted triangles. The mat's logs are unchanged |
| mat_far | -42,596,190.2 | 163, -0.06 | From 30 m it is a row of green blocks; the raggedness is lost. One summit boulder fills the right |
| tumble_on | -92,566,202 | 172, -0.22 | The tops are flat polygons that read as paving stones more than fallen blocks, pale and much alike. The tall block behind is a plain grey column |
| tumble_far | -96,512,190.2 | 78, 0.02 | The ridge reads as a stacked wall: flat tops at near heights, which is the solids. Pines (not this job) hide the left |
| peg_foot | -108,623,190.2 | 212, 0.22 | Ribs very regular and straight, more basalt columns than a stem. The foot meets the grass in a hard line |
| peg_far | -90,645,190.2 | 222, 0.28 | The same regularity; the drums' joints are plain steps. The hanging root (a drift, not drawn here) is a small brown box |
| crystals | -45,548,190.2 | 52, 0.3 | The lit one is painted bright and has no halo, so in daylight it does not look lit. Both are very smooth and straight |
| exit | -24,574,190.2 | 196, -0.12 | Peg, Tumble and mountain are one family of grey; the Tumble and the mountain's foot merge. The lit crystal is a flat blue slab at the left edge. Square-stepped lip as before |
| stair | -316,548,190.2 | 181, 0.22 | **Not done**: the stair's slabs are dark flat boxes, the same before and after |

## Cost

`--profile`, lavapipe, 60 s a run, before and after alternating, two each, the
machine shared with other workers (load 5 to 10).

| view | vertex invocations, main pass | mesh memory |
| --- | --- | --- |
| the spawn | 1.17 to 1.19 M -> 1.29 to 1.34 M (+12 %) | 148.5 -> 153.3 MB |
| the exit (-24,574) | 0.96 M -> 1.07 M (+11 %) | 158.8 -> 163.7 MB |

The new meshes: hummocks 103k vertices, bushes 9k, blocks 103k, peg 34k.

First view built whole, ms: before 2137, 2253, 2084, 1868; after 1853, 1934,
2010, 2631. No difference above the noise.

Frame time is too noisy here to tell: at the spawn before 468 to 520 ms,
after 386 to 733; at the exit before 232 to 331, after 263 to 314.

## Other places

Waterfall and Pinewood (render frame 150): before/before 0 pixels differ,
before/after 0.
