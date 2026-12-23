# Look 16: the bred creatures' colours, second pass

## What it does now

- **A school's colour is never the larger part of an animal.** It is on the magic parts and is worn
  beside them as a **saddle, a mask or stockings** with a straight margin and a dark rim
  (`look::brood::marks`), grown until it is about 0.30 of the side view. Which one comes first
  follows where the parts are.
- **A body is quiet**: chroma at most 0.09 (schools 0.13 to 0.27), markings and seams within 0.10
  of the flank (schools stand 0.13 or more from every body albedo).
- Every body is at least 0.19 from fire and light (the general bound is 0.13).
- Underfall bodies are at least 0.08 from the lake in hue and chroma, not only in lightness.
- **The Wood was nearly black in its own light.** A skin there arrives at about its albedo
  (albedo 0 57 71 read 19 52 57), not at `palette::lit` of it. `seen` is now the albedo in both
  places, and Wood bodies are light (0.52 to 0.90).
- Stone, shapes and school hues are unchanged.

## A school's share of the side view

Painted area, orthographic side view of the body at rest (`brood::school_share`, held to 0.25 to
0.34 by a test). Stone's grey parts are not counted.

| kind | school | parts alone | as worn |
| --- | --- | --- | --- |
| 26 | fire | 0.06 | 0.29 |
| 29 | light | 0.11 | 0.29 |
| 30 | light | 0.19 | 0.29 |
| 31 | fire | 0.06 | 0.31 |
| 32 | dark (and light) | 0.22 | 0.31 |
| 52 | air | 0.04 | 0.31 |
| 53 | air | 0.07 | 0.29 |
| 54 | air | 0.19 | 0.31 |
| 55 | air | 0.11 | 0.30 |
| 56 | air | 0.06 | 0.30 |
| 57 | air | 0.08 | 0.30 |
| 58 | air | 0.02 | 0.30 |
| 59 | air | 0.20 | 0.30 |
| 60 | shape | 0.00 | 0.31 |
| 61 | shape | 0.17 | 0.30 |
| 62 | shape | 0.08 | 0.31 |

## Neighbours apart (Oklab, on screen; whole eye / red-green blind)

| least between two bodies | before | after |
| --- | --- | --- |
| same haunt | 0.048 / 0.016 | 0.048 / 0.018 |
| same place | 0.038 / 0.012 | 0.040 / 0.014 |

The "before" Wood figures were worked out through `lit`, which was wrong, so for the Wood the two
columns are not the same measure.

## Pictures

Underfall cameras as in `docs/world/look15/palette` (`before_*` are that round's `after_*`, the
game at b91d7dbb; `before_far.jpg` is at real size). Tiles read left to right, top to bottom.
`near` and `far`: rows 0-3, 4-7, ... 28-31, then 32,57,61,39. `15m`: 20-23, 24-27, 28-31,
32,57,61,39. Wood: `--arena "Great Wood" --open`, `SHOT_AT=-100,-240 SHOT_FACE=0 SHOT_YAW=0
SHOT_PITCH=-0.22 SHOT_BRED=10,4,<rows>`, rows 52-55, 56-59, 60-62 and 33, 34,39,45,51.
"Named" means the school's colour is seen.

| picture | what is still wrong in it |
| --- | --- |
| `before_near.jpg`, `before_15m.jpg`, `before_far.jpg` | the fault: the school's colour is the body; soft blotches; a loud teal U25; pale blue swarm on the lake |
| `after_near.jpg` | the U8 swarm is plum now and shows better than pale blue, but is still faint; tiny kinds are grey specks under water; legs under water are grey; U32's plum body is dim in the cave; tall kinds are cut off; kinds overlap in the last tile |
| `after_15m.jpg` | stone kinds (20-25, 27, 28) still cannot be named: their grey is small and near the water; 32's violet and 61's rose look more than a third in this three-quarter view, with the crest toward the camera |
| `after_far.jpg` | 25 m: fire, light, dark, air and shape are named; stone is not; swarms and tiny kinds are specks and U8's is nearly lost |
| `before_wood.jpg` | b91d7dbb: brown, teal and purple near black on bright grass; air's colour is soft patches |
| `after_wood.jpg` | the air swarm (52) is grey-blue blocks, reading like stone chips; several quiet bodies (the big grey one, the small pale ones) look plain grey; sides away from the sun are still dark; kind 58's saddle is a few small blocks on a thin animal; the grass ahead is one flat green |
| `other_places.jpg` | Pinewood start and Waterfall, before (left) and after. Pixels over 3 %: start 165 and 22,185 against 22,099 between two before-runs (a moving animal); Waterfall 6,595 and 2,581 against 6,541. Flat water, a white block and a box animal, not this round's work |
| `sheet.png` | a swatch, not the animals' shapes, and it draws the school much larger than the animal wears it |

Stone is still not nameable at range, and blood and shadow have no kind in the table.

## Cost

`skin_paint_report`, same machine, in the build queue: worst painting frame 2.7 ms cold and 2.4 ms
warm (before 3.2 and 2.5); worst frame that begins a kind 11.4 ms cold and 0.26 ms warm (before
10.7 and 0.03: the markings are placed there). 305,298 vertices (before 303,042). `coats()`, once
at startup, 46 ms (before about 45). No new meshes, materials or pipelines. One run each for the
final figures; load was about 2 to 3.
