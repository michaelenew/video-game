# The Shelf's filler rocks, drawn as what they sit in (look, round 16)

`sim::shelf::peak::NOTCH` (two boulders between the horns' feet) fell through
to the shore boulder: a smooth ochre cone between two faceted horns. They are
now part of the tall horn's mesh (`forms::summit::notches`): the horns' rows,
facets, ridge noise and colours, each face taking the noise of the horn
nearest it, with a broken head. The Tumble's and the mat's `PLUGS` needed no
change: they are the same solids as the lumps beside them and are drawn by the
same path. Nothing in `sim` changed.

Tests (`forms::summit`): every solid of the Shelf's mountain is claimed by the
mountain, every plug is a lump of its neighbours' kind, and the notches are
measured.

**Drawn against solid**, wherever a notch shows out of the horns, up to 9.4 m
over its foot: never outside (0.00 m), at most 0.47 m inside. Above that the
head is broken in up to 1.5 m below the solid's top, never over it. This is the
notches only: the horns' own surface stands metres off their solids higher up,
as before.

## Pictures

`DEMO=0 SHOT_IDLE=<png> SHOT_IDLE_EXTRA=200 SHOT_AT=x,z,y SHOT_FACE=deg
SHOT_YAW=radians SHOT_PITCH=p game --underfall --novice`

| picture | x,z,y | face, yaw, pitch | what is still wrong after |
| --- | --- | --- | --- |
| crevice | -336,580,190.2 | 180, 3.1416, 0.05 | No seam in colour. The head stands out as a lobe where the horns recede above (it is solid there), with an ink line round it, and its outline against the sky is level-ish |
| notch_w | -418,582,190.2 | -2, -0.035, 0.05 | The same lobe, less plain. A few ink lines where the facets cross the horns |
| both | -321,580,190.2 | 180, 3.1416, 0.08 | From 40 m the notch's head reads as a flat shelf hung between the horns. The horns' two thin spikes are as before. The ground is one pale flat plate |
| plug_a | -118,563,195 | 138, 2.41, -0.5 | Unchanged: the plug cannot be told from the Tumble. The whole Tumble is smeared tan lumps |
| plug_b | -81,585,195 | 224, 3.91, -0.5 | The same |
| mat | -80,607,193 | 175, 3.05, -0.45 | Unchanged: the plugs cannot be told from the hummocks, but **the whole mat is flat bright green drums**, not turf. A job of its own |
| flare_playing | -29.9,568.2,190 | -46, -0.807 (`SHOT_NOVICE=TAKE@40:2 SHOT_FRAME=49`) | The flare shows: shell and marks. A plain capsule |
| flare_over | the same, `SHOT_FRAME=140` | | Nothing of it is left: shell, ring and motes gone |

The plug spots are aimed at `(-122.5, 566.6)`, `(-85.3, 580.8)` and
`(-84.2, 607.4)`; the plugs are not marked in the pictures.

## Cost and the other arenas

`--profile` at the crevice, lavapipe, 60 s a run, alternating, other workers on
the same four cores; the last eight readings of each: before 147 to 149 and 149
to 156 ms, after 145 to 152 and 142 to 144 ms. No difference above the noise.
Mesh memory 149.0 MB both; 700 more vertex shader invocations; two meshes
fewer (the boulders are part of the horn's).

Waterfall (render frame 150): before/before 0 pixels differ, before/after 0.
Pinewood: before/before 422, before/after 623 and 289 (2 % fuzz).
