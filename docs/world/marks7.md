# Landmarks in view (marks7)

**The ask.** Blind testers read the `play` replies and never learn of the
Underfall's great fall, 550 m away, though a human at the spot sees it. Nothing
in a reply named large things.

**What the line says.** One line in `obs` (and in every reply that carries an
observation), after the bodies and the fallen, and before the wall and the
signs:

    landmarks: waterfall d570 ahead | tree d140 R38 | crag d600 R5 | tree d110 R19 (+3 more)

- each name is a large thing on the map that the walker's screen shows, and is
  not hidden by anything in between;
- `d` is the distance from the feet to the thing's foot, rounded to ten metres;
- the bearing is the one the other lines use (`ahead`, `R38`, `L43`);
- at most four are named, nearest and biggest first (the gap over the height),
  and the rest are counted (`(+3 more)`);
- it is not printed in a picture reply (`--sight picture`), which names nothing,
  as the ground does not.

**How it is decided.** `aim::in_view` from the walker's own eye with the
walker's look, the same test every seen body uses. A landmark is tested at its
two ends and its middle along the floor, each at its foot, its middle and its
top, and is named if any of those nine points is on the screen and not behind
anything. So a thing is never named through terrain: the crag is named by its
top, the fall by its edges, and a point behind the crag is not named
(`crates/play/tests/landmarks.rs`).

No new ray-against-shape code: the sight is `aim::in_view`, and nothing in
`crates/sim` was edited.

**The table.** Built in `crates/play/src/observe.rs` (`underfall_landmarks`)
from what `sim` exposes of the Underfall, and only on the Underfall
(`sim::underfall::is`). Units as `sim` keeps them: `spray` in centimetres, the
rest in metres.

| name | foot (map) | half-width | top over foot | read from |
| --- | --- | --- | --- | --- |
| waterfall | x 0, y -3 m, z 590 m | 18 m | 138 m (the lid's underside, 135 m) | `spray::FOOT_AT`, `rent::FALLS[0].x`, `layout::SHELF_UNDER`, `spray::FLOOR` |
| crag | x -68 m, y -3 m, z 620 m | 42 m | 83 m (the top tier) | `spray::CRAG_X`, `FACE_Z`, `BACK_Z`, `tier_top`, `TIERS` |
| lid hole | middle of the back edge, at the lid's underside | half of `NEW_HOLE_X` (50 m) | 55 m (to the lid's top) | `rent::NEW_HOLE_BACK`, `NEW_HOLE_X`, `layout::SHELF_UNDER`, `SHELF_TOP` |
| tree | each column's perch | its footprint radius | its height | `columns::columns()` (at most `MAX_COLUMNS`, 8) |

The table is built per reply, which is cheap (a few entries). It does not scan
the solids: the only terrain work is `aim::in_view`, and only for landmarks the
cone already holds. Beyond 1000 m a landmark is not asked about.

**Why the fall needs its edges.** From the spawn the centre of the fall is
behind the Lip's own stone steps (`x 0..4, z 29..48`), which stand in the line
from the chest; the west edge (x -18) is clear at every height. A landmark
named by its middle alone would be missed from the wake spot. The test is the
sim's own sight, not a change to it.

**Sample, from the wake spot.** `start underfall champion`, `look 90`, `step 30`,
`obs` (the walker faces +z, at the fall; the bodies and the wall lines are
omitted here):

    landmarks: waterfall d570 ahead | tree d140 R38 | crag d600 R5 | tree d110 R19 (+3 more)

Facing away (`look 270`) the line is absent and the reply reads `view: nothing`.

**Tests.** `crates/play/tests/landmarks.rs`:

- from the wake spot facing the fall, the line names `waterfall d570 ahead`;
- facing away, neither the waterfall nor the line is in the reply;
- a landmark behind the crag is not named; the same landmark in front of it is
  (`set_test_landmarks`, a test hook as `set_test_cues` is for the lures).

**Not done.** The table is the Underfall's; other places name nothing.
Parts of the lake and the lid's far edges are not in it. The distance counts
the flat gap to the foot, not to the nearest point of the fall's water.
