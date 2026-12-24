# The Underfall's roof: the same roof for half the triangles

`before_*.jpg` is the head this started from (abbea5cf), `after_*.jpg` this
work, taken the same way: from the wake ledge (`game --underfall --novice`,
`SHOT_IDLE`, `SHOT_IDLE_EXTRA=200`, 1280x760) and looking up
(`SHOT_AT=-21,24,100 SHOT_PITCH=0.22`).

## What differs to the eye

Side by side, nothing was found. Compared pixel by pixel (more than 4% apart),
about 3% of the picture differs, nearly all of it thin lines: the partings in
the rock sit a little differently, because they are straight across each piece
they are cut into and the pieces are larger.

Still wrong in all four pictures, as before: far strata break into dotted
lines, the lit edges of the folds are even pale bands, the slabs are flat
plates with ruled edges, and dark specks hang in front of the great fall.

## Where the cost was, and what was done

- The grid was 8 m over the whole middle of the pit. A square is now as coarse
  as holds the rock's shape (within 1 m, 2 m toward the mountains): 32 m where
  it is flat, 8 m where a fold tears it.
- Behind the end wall, and past 800 m either side where the rock runs into the
  mountains, it is one flat sheet. Past 600 m it has strata and no jointing.
- No vertex was shared and each corner's noise was worked out once a
  triangle. Both are once a corner now.
- A crack that is not split round a block draws its floor as one line.

## Cost

The roof's slabs and the lid's body and growth, without the lid's top.

| | before the rock (d9c5579a) | before this | now | target |
|---|---|---|---|---|
| triangles | 129 607 | 290 151 | 157 700 | 160 000 |
| vertices | 347 325 | 840 107 | 222 000 | 450 000 |
| made at load, natively | 0.72 s | 1.66 s | 0.70 s | 0.8 s |

The "before this" column is this job's own count on one machine; the earlier
note's 305 535 and 2.3 s were a test build's on a loaded one. The two older
times are not from this machine's quiet moment either, so read them as rough.
`pitroof`'s test `no_roof_mesh_is_empty_and_the_roof_is_in_its_budget` holds
the triangle and vertex targets and that no roof mesh is empty.

## Frame time and the browser's load, against d9c5579a

A software renderer on a machine shared with other builds (load 3 to 7), so
only a comparison, and a coarse one: single runs spread by 20% and more either
way, far wider than the 3% asked about. Median of the last eight readings of
`--profile` in each 100 s run, the two builds alternated. d9c5579a also
differs from this head in things that are not the roof.

| median (lowest to highest), ms | d9c5579a | now |
|---|---|---|
| from the ledge, 5 runs each | 546 (502 to 590) | 532 (438 to 585) |
| looking up, 10 runs each | 412 (293 to 492) | 414 (295 to 481) |

The browser build in headless Chromium, `?underfall&novice`, from the start to
the game's "cover lifts", three loads each, alternated: d9c5579a 46.8 s (46.0
to 47.7), now 46.6 s (42.6 to 48.6). The page of this work loads clean
(`web-smoke.sh`).
