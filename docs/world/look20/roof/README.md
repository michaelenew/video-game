# The Underfall's roof, one surface that explains its crystals

From the wake ledge (`game --underfall --novice`, `SHOT_IDLE`,
`SHOT_IDLE_EXTRA=200`, 1280x760). "Up" is `SHOT_AT=-21,24,100
SHOT_PITCH=0.22`.

## 1. One surface (`1_one_surface.jpg`: above before, below after, up)

The saw-toothed line was the staircase of the roof's slabs, thirty
centimetres under the lid's own underside, each drawn its own way. Both are
one surface now (`forms/pitroof.rs`): flat triangles on a grid fixed to the
map, lit smoothly.
Still wrong in it: soft and featureless, like cloud (answered by 2 and 3);
the far wall at the pit's end is a flat dark band.

## 2. Folds (`2_folds.jpg`: up; from under the west fold)

The table's lift, broken in blocks on the steep face, with strata cut along
the depth of the hang, the face in shadow and the long side paler.
Still wrong: the long side's strata come out as pale patches like ice floes;
the dark face has a hard black edge; from below the west fold reads as a
flat oval more than a bed, and a pine hides most of the second picture.

## 3. Cracks (`3_cracks.jpg`: up; from under the greatest;
`3_cracks_first_frame.jpg`: the first frame)

A strip along each of the geology's lines: black inside, broken lips, pale
mineral and damp beside a seam, earth and root hair beside a rooted one, a
few short side cracks.
Still wrong: the stain is smeared in streaks across the crack where it is
wide; the long seam's stain runs nearly the same width for a long way; the
rooted cracks and their hair are too small and dark to read from the ledge;
the crystals are the game's own still (small ones in a row like beads).

## 4. Jointed rock, lips, broken cracks, blades

`4_rock_and_crystals.jpg` (up, after; from under the greatest, taken one
build earlier) and `4_first_frame.jpg`. Blocks long across the pit, each
with its own tone and tilt, ledges and parted beds; the folds' lips stand
out as overhangs; the cracks pinch, step and split, with mineral in patches;
the great crystals are a few long blades by their habit, the strung ones in
knots.
Still wrong: the lit underside of a lip is a thin pale stripe from the
ledge, and the west lip can still read as a dark line; the quiet rock
between is flat panels with ruled-looking partings; dark specks (the old
stalactites, now drawn at every distance) dot the middle in builds before
their removal; combs and curtain cannot be told apart from the ledge (only
the burst and a spar read); the small knots hardly show; the mineral patches
are too faint to see from below; rooted cracks and roots from the table are
not drawn as roots.

## Cost (a test build's timing of the meshes, one run each, 4 cores, loaded)

The roof's underside, face, what hangs, cracks and slabs, without the lid's
top (315 776 triangles, unchanged):

| | before (d9c5579a) | now |
|---|---|---|
| triangles | 129 607 | 305 535 |
| vertices | 347 325 | 886 259 |
| made at load | 0.72 s | 2.3 s |
| meshes | 3 + 409 | 3 + 409 |

The first cut of the jointed rock took 62 s to make; the surface's slow
parts are now kept on a four-metre lattice. Frame time: not measured.
Crystal roots are worked out once at load and only read each frame.
The light along the way was not measured.

## The head that was offered (816e70f9): `5_ledge.jpg`, `5_up.jpg`

Taken by the lead after the last commit (the specks are gone). Still wrong,
beyond the list above: far strata at the left break into fine dotted lines,
which will probably crawl when the camera moves (not watched in motion); the
fold's lit edge is one even pale band. Roots across the roof are the old ones.
