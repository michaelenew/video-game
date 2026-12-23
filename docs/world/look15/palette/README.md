# Look 15: the bred creatures' colours

## What was wrong

Hue came from the hide, and nearly all hides sit in one warm band, so most kinds were tan, rust or
pink. A school of magic was a diluted, ribbed tint. Crests were flat boards with a bone rim.

## What it does now

- **A kind's body colour** is moderate and from the whole wheel, shared out over the roster
  (`look::brood::coats`), weighted to kinds that share a haunt. It is computed once, at setup.
- **A school's colour** is the only vivid one: solid on its magic parts, and in broad patches on the
  body round them. No body colour is within 0.13 (Oklab) of any school's.
- **Stone is unchanged**: its parts keep the stones' own grey and ember (`look::magic`), which is
  drawn by its own material. It gets no paint patches.
- **Shape**, which has no attack, is rose. It was painted stone grey. This is a choice of mine; the
  design names no colour for it.
- **Crests and frills** are dark at the root, paler toward an uneven margin, ribbed from the root,
  and drawn as a scalloped fan inside their box (over 85 % of its face).

**One change from the brief: the colours are not judged through `palette::lit`.** In the
Underfall's dim light a skin reads at about its albedo (albedo 109 74 59 arrived on screen as
116 81 67; `lit` says 174 136 116). With `lit`, amber came out orange and orange came out red. So
`brood::seen` is the albedo for Underfall kinds and `lit` for the Wood's, and the two floor colours
of the Underfall are read off a picture.

## Measured

Smallest Oklab distance between two body colours, on screen (whole eye / red-green colour-blind).

| | before | after |
| --- | --- | --- |
| Underfall, same haunt | 0.011 / 0.003 | 0.048 / 0.016 |
| Underfall, any two | 0.011 / 0.003 | 0.038 / 0.012 |
| Wood, same haunt | 0.010 / 0.010 | 0.062 / 0.036 |
| Wood, any two | 0.008 / 0.001 | 0.034 / 0.013 |
| least to its own floor (Underfall / Wood) | 0.261 / 0.163 | 0.171 / 0.170 |
| pairs under 0.04 colour-blind, Underfall same haunt | 35 | 21 |

Over both places, a body is at least 0.18 from its own school's colour. The tests hold 0.045
(haunt), 0.028 (place), 0.17 (floor), 0.18 (own school), 0.13 (any school).

**Which merge, red-green.** 33 kinds do not fit apart in moderate colours. The closest
colour-blind pairs in a haunt are 21/30, 9/32 and 7/14; in a place, 2/19, 47/51 and 35/60. Among
the schools, air turns pale blue-grey and is close to stone's grey, shape turns blue-grey, and fire
and light both turn ochre-yellow and are told apart by lightness only. `sheet.png` shows each kind
whole-eye and colour-blind, on its floor. It is `cargo run --release -p look --example brood`.

## Can the school be named? (from `after_15m.jpg` and `after_far.jpg`, 25 m)

| row | school | at 15 m | at 25 m | why not |
| --- | --- | --- | --- | --- |
| U20 | stone | no | no | nearly all under water |
| U21 | stone | no | no | tiny, under water |
| U22 | stone | no | no | under water |
| U23 | stone | weak | no | the grey block is small on a tan body |
| U24 | stone | no | no | stone parts not told from the pale body |
| U25 | stone | weak | weak | one grey plate on the back |
| U26 | stone and fire | fire yes, stone no | fire yes, stone no | the body is near stone's grey |
| U27 | stone | no | no | a speck |
| U28 | stone | weak | no | small grey blocks |
| U29 | light | yes | yes | |
| U30 | light | yes | yes | |
| U31 | fire | yes | yes | |
| U32 | dark and light | yes, both | yes, both | |
| U57 | air | yes | yes | |
| U61 | shape | yes | yes | |

**Stone does not read at range**, and paint on the body cannot mend it without a colour for stone,
which is the stones' own grey by design. Blood and shadow have no kind in the table.

## Pictures

From the game, `--underfall --novice`, `SHOT_AT=-24,134,20 SHOT_FACE=90 SHOT_YAW=1.5708
SHOT_BARE=1 SHOT_BRED=<metres>,<apart>,<rows>`; 9 m (apart 3.5, pitch -0.28), 25 m (apart 5,
pitch -0.14, shown at real size) and 15 m (apart 4.5, pitch -0.2). Each tile is four rows. Before
is f042284a. All stand on the lake, whatever their haunt, and the Wood's rows 57, 61 and 39 are
seen in the cave's light.

| picture | what is still wrong in it |
| --- | --- |
| `before_near.jpg` | the fault: tan, rust and pink; schools faint |
| `after_near.jpg` | tiny kinds are grey under water (tiles 0-3, 16-19, 20-23); U8's swarm is pale blue on blue water, much fainter than its old ochre (it lives on the dark ground, not the lake); patterns are soft; tall kinds are cut off at the top; kinds in tile 32 overlap; legs under water are grey |
| `before_far.jpg` | the same fault at 25 m |
| `after_far.jpg` | U8's swarm nearly gone into the water; tiny kinds are specks; no stone school can be named; eyes and patterns do not carry |
| `before_15m.jpg` | the fault, at 15 m, school kinds only |
| `after_15m.jpg` | stone kinds as in the table; a school's patch ends in a soft-edged blotch that can look like a stain; U61's crest is still a flat paddle seen edge-on; U32's violet covers so much that its body colour is a minor part |
| `other_places.jpg` | the Pinewood's Waterfall and start, before (left) and after: pixels changed by more than 3 %: Waterfall 431 against 3,248 between two before-runs, the start 49,136 against 49,005. Still flat ground, a white block by the water and a box animal, not this round's work |
| `sheet.png` | a swatch, not the animal's shape; the Wood's pastels are washed out by daylight and crowd each other |

Also still so: an orange-russet body (U9, U39) is not far from fire at a glance, and ochre bodies
not far from light, though duller. Frills seen edge-on are still posts. The Wood was not pictured
in its own light.

## Cost

Painting the Underfall (`skin_paint_report`): 303,042 vertices; a painting frame's worst was 5.5
and 6.2 ms at load 13. The last round's figure was 2.6 to 3.2 ms on a quieter machine, so no
before/after can be claimed. Sharing out the colours takes about 45 ms, once, at startup in every
arena. No meshes, materials or pipelines are added. Frame time in play was not measured.
