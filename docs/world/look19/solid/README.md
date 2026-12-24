# Drawn things that did not match what is solid, or what they are

Before is `596c9700`, after is this branch (`trunk_3m` was taken before the
head commit, which does not reach what it shows). Headless lavapipe, 1280x760,
`--underfall --novice` unless said. Spots are `SHOT_AT=x,z,y`, `SHOT_YAW`
(`SHOT_FACE` the same bearing in degrees), `SHOT_PITCH`. Each picture pairs
before (left) and after (right).

## 1. The great trunk at (-250, 640)

From the lake's bed to the lid the drawn face is at most 0.099 m out of the
solid and 0.469 m inside it (`forms::bark::tests`; the rule is 0.15 and 0.5).
The solid is the cone, and above y 65 Underfall's three tapers
(`layout::heads()`, not on this branch: their radii are copied in
`look::growth::STEM_SOLID_HEAD`). 87,760 triangles, where five stems of about
6,000 each were (worked out from the old mesh's 48 sides, not counted).

| picture | spot, yaw, pitch | what is still wrong |
| --- | --- | --- |
| `trunk_3m.jpg` | -154.3,618.6,3 / 2.92 / 0.15 | Close to, the bark is big flat blocks of colour with soft bands: no grain at the scale of a hand. Very dark. The camera sees through the lake's surface. |
| `trunk_30m.jpg` | -128,612.7,3 / 2.92 / 0.25 | Furrows are colour more than shape (under 0.5 m of relief on a 90 m radius); moss lies in soft smears rather than clumps; the foot meets the lake with a straight edge and no root (Underfall's solids to add). |
| `trunk_lake.jpg` | -20,590,2 / 2.93 / 0.2 | Reads as bark low down; the head, now held to the solid, is a plain rounded drum under the lid in the haze, its ribs told by colour hardly show, and it has lost the buttress look. The fighter fills the middle. The silhouette is ruled. |
| `trunk_wake.jpg` | the first frame's spot / 1.57 / -0.2 | The trunk is a small dark shape at the right; its bark is barely legible at this light and distance. |

**The four other stems are not drawn** (they stand wholly behind the wall that
ends the pit, z 960). The same build with and without them, from the wake
spot, the lake's middle (0,600,2), the apron (0,66,9) and the hill
(-160,380,90): the apron is identical, the others differ only in moving things
(the fighter, motes, the beams). A view from the Lip's top had the fighter's
own gear filling it and shows little either way. The mountain climb on the
lid was not looked at. Leaving them out saves four draws and about 24,000 triangles; with the near
trunk's bark the trunks together go from about 30,000 triangles to 87,760, so
the frame is about 58,000 triangles the worse (worked out, not timed).

## 2. The way back's heap

`forms::rubble::way_back`: broken blocks (`forms::climb::broken`) in the Lip
cliff's strata, turf, dust and chips on the treads. **Square boxes seen.**
The turned solids (`5e6f383a`) were cherry-picked, then withdrawn by
Underfall and reverted here: no sim change of the heap is in this branch. The
drawing takes turned boxes for later, and the test lays one of its own. On
the square boxes treads are within 0.048 m, faces within 0.238 m. The
spray's stands on the hill still go through `rubble::rubble`, unchanged.

| picture | spot, yaw, pitch | what is still wrong |
| --- | --- | --- |
| `heap_wagon.jpg` | -31,34,36 / 0 / -0.1 | The faces are triangular facets of differing tone, busier than the cliff's smooth folds; square and stacked, three courses of blocks and no slide of rock; no loose stones or earth joins them to the ground. |

## 3. Round things keep a round section

A test (`a_round_form_keeps_a_round_section`) holds every log's box from 10 to
1 either way to sections no worse than 1.5 to 1. A broad flat box is a deck of
split logs, flat at the box's top; a tall thin one a stack; the Underfall's
thin upright wheels are wheels; its jump course's roots (1.3 m by up to 4.4 m)
are round roots side by side.

The worst found, map points (x, z, y): the Underfall's cart wheels, drawn as
logs 1.5 m tall and 0.2 m thick (7.5 to 1) at (6.3, 79.4, 0.7),
(62.3, 142.4, 0.8), (54, 256.7, 1.6), (36.5, 369.3, 0.9); the course's roots,
about 3 to 1, at (-25, 535, 114), (-12.6, 535, 122), (3.8, 549, 137); and in
other places the Kilnworks' decks, 12 m by 0.5 m (24 to 1), at (0, +-25, 6.5).
No squashed Trunk or Column was found.

**The log rule was every arena's, and the lead has held it to the Underfall** (03:15Z): in the
versus stages it changed what is fought on, and Kilnworks' deck let light through its seams. Were it
let out again, it would change: Low meadow (one, 3.75 to 1),
Quarry and its bigger two (four each, to 9 to 1), Gorge and its bigger two
(one each, 5.7), Kilnworks (seven), and any of the Hearth's wooden boxes that
the town does not draw itself (not checked which). The Commons' 1.5 by 1 log
is as before.

| picture | spot, yaw, pitch | what is still wrong |
| --- | --- | --- |
| `log_kilnworks.jpg` | `--arena kilnworks --open`, 0,6,8 / 1.57 / -0.25, `SHOT_RENDER=120` | Spots of light fall through the seams between the split logs into the shadow under the deck (their section thins to nothing at the edges); the planks are one flat orange with little grain, plainer than before. |
| `log_wheel.jpg` | 10,76,1 / 3.45 / -0.05 (taken before the rim was lightened) | Dark against the grass; a plain ten-sided rim. |

No picture was taken of the course's roots: the one spot tried left the
fighter in the water below them.

## Other places

`--arena pinewood --open`, the Waterfall (`SHOT_AT=772,-4`, yaw 1.57, pitch
0.1), pixels of 972,800 differing by more than 3.2 %: before against before
14,724; the two befores against after 582 and 14,674. Within the noise.
`waterfall.jpg` (before, after): nothing in it is this work's. The after is
from the build before the revert and the heap's last change, neither of which
reaches this place. The Pinewood's own start was not compared.

## Not done

The ledge hang (job 4). Frame time was not measured (other games and builds
shared the machine). No browser run.
