# Trail 7: the cart's trail (F6). The notch (F4) was dropped.

The lead dropped F4 (`ledge.rs` is back to the base outline): it is not legible
from the wake spot, and it broke two tests (`growth` three-in-a-row, `play` morph
goto). What follows keeps the notch's record for the lead; the F6 build and its
cue (`the cart's trail`) stand.

Built from `docs/world/fall-lures-a.md` (F4, F6), with B4 (`fall-lures-b.md`)
and the cut A4 "cairn road" (`docs/world/lures.md`) read first. One arm, for a
blind test. Pictures: `wake_first_look.png` (the Novice's first look, default
spawn, `--underfall --novice`, as `docs/world/col6/wake_first_look.png`) and
`trail_from_the_wreck.png` (Novice standing at (-30, 82) m, yaw 0, pitch -0.12).

## What was built

**F4, the notch** (`crates/sim/src/underfall/ledge.rs`, `TERRACE_ONE`, the
first terrace under the landing, y 27 m). A ragged V cut back into its front
along the sight line from the wake spot to the fall's foot: 12 m wide at the
mouth (x -25..-13), floor at about z 47 m, the front at x -20 cut from 52 m to
47 m. 9 outline points replace 4. No new boxes (an outline edit: the rock's
collision is tiled from it, as before).

**The notch is shallow, and the reason is a rule.** The first design cut it
13 m deep (to z 38). `tests/underfall_rocks.rs` (`each_tier_reaches_past_the_one_above`)
keeps every tier 6.5 m past the one above it, because a body that walks off
an edge falls nine metres and is carried about six. The landing's front is at
40 to 41 m there, so the notch's floor cannot go under about 47 m.

**F6, the cart's trail** (`crates/sim/src/underfall/cart_trail.rs`, hooked in
`underfall/mod.rs`'s plan after `stops::put`, before `roof::put`). Eleven
pieces in a chain from (-17, 82) m, beside the main way (`stops::ways`),
east along z 80 and then south to (36.5, 369.3) m: 4 broken crate pairs (2 boxes
each), 4 cart wheels (1 box each, stood on their rim), 3 planks (1 box each).
**15 boxes**, all wood, no loot, no items. Each piece's height is the land's own.
Spacing 24 to 39 m. The chain stops where the ground goes under a knee of water
(about 0.8 m deep at the last piece).

The module is `cart_trail.rs`, not `trail.rs`: `underfall/trail.rs` already
exists (the Brackenmaw's thread, `crates/sim/src/underfall/trail.rs`), and I did
not touch it.

**Cue rows** (`crates/sim/src/underfall/lures.rs`, `cues()`):
- `the notch` at (-20, 27, 47) m, reach 6 m.
- `the cart's trail` at (-17, 1, 82) m, reach 8 m (the first piece).
The walk log records `lure seen` / `lure reached` for both through
`crates/play/src/lures.rs` (play was not edited; `cargo test -p play --test lures` passes).

**Knobs**: `cart_trail.rs` is in `tests/knobs.rs` LEVEL_DATA (its numbers are
where pieces stand, in centimetres; level data, not feel).

**Growth table re-pinned** (`tests/underfall_table.rs`, with a comment): the
notch moved the walking line's front at x -28 by a few centimetres, so 8 keep-clear
entries moved (28596 to 28604 entries). The solids hash is unchanged.

## How the chain was found

A search along the main way: from each piece, the next is the furthest point
(20 to 38 m, 4 to 5 m to the right of the way) that the line of sight reaches
from a standing eye (1.6 m over the ground) to the next piece's near face
(0.9 m high), with 10 cm either way on both heights, asked by `aim::line_clear`.
The sight is taken 2.5 m out from each piece, so the boxes on the two pieces
are not in it. The search, its inputs and its outputs are the table in
`cart_trail.rs`; `tests/underfall_trail.rs` checks every link again.

## Tests (`crates/sim/tests/underfall_trail.rs`, 8 tests, all pass)

- The sight line from the wake spot (-21, 47, 24) to the foot (3, 575) is clear.
- The notch's floor is within 2 m of that line; the front at x -20 is cut back.
- The cues name both rows; the trail cue is on the first piece.
- The first piece is in sight from the way off the terraces (0, 90).
- Each piece is in sight of the one before (with the 10 cm margin), and at most 40 m from it.
- No piece stands on another solid, none within 3 m of the main way.
- The chain stays on walkable ground (no piece under a knee of water).
- Every class in `sim::class::MOVERS` walks the way past each piece, end to end.

Other suites, run after the change (the final state, unless noted): `underfall` 16 pass; `underfall_stops` 10;
`underfall_columns` 6; `no_traps` 6 (312 s); `fall_way` 18 (2 ignored); `roof` 5;
`underfall_rocks` 11 (1 ignored; `each_tier_reaches_past_the_one_above` and
`no_edge_runs_straight_for_more_than_six_metres` pass with the final notch);
`underfall_catch` 1; `underfall_table` 1 (re-pinned); `cargo test --release -p play --test lures` 2;
`wreck` 6 (its cue test now names the three cues, see below).

**Two tests fail on the final state, and both come from the notch (F4)** (a
test run with the notch's outline reverted passes `morph`; the growth row
failure came with the table change the notch made):

- `sim/tests/growth.rs` `nothing_is_alike_or_in_a_row`: "1 of three in a row".
  The triplet is at (-130.5, 818.6) m, far from the notch. The growth table is
  seeded, so a change to one entry shifts the placements after it; the notch
  moved 8 entries (28596 to 28604), and one of the shifted plants now stands in a
  row. I did not change `growth.rs`. The fix is in the generator (its row rule
  or its seeds), which is not this arm's to change.
- `play/tests/morph.rs` `a_part_is_taken_by_one_goto_or_by_take`: the `goto -34 82`
  stops at (-32.2, 79.1) when the walker picks up a hornback horn on the way, and
  the test's retries do not reach the gnawers tooth. It passes with the notch
  reverted and fails with it in, and it passes with the trail boxes removed too
  (so the trail is not its cause).

The lead has to choose: keep the notch and accept these two tests needing work
in their own files, or drop F4 (F6 and the trail cue do not depend on it).

`cargo run --release -p view --example camcheck -- underfall "..."` (the standard route):
**PASS.** 1937 frames; cramped 65 frames (3.4%, limit 5%); snapped in 8 frames
(0.4%, limit 1%); camera jumped 0; wall cut away 0; eye in the land 0. The
cramped frames are at the way's edge at legs 1 to 3 near (-23, 36) to (-25, 18)
m, around the notch. I did not measure the camcheck before the change, so I do not
say whether the notch added any. The result did not change after the first
piece moved.

`cargo clippy --release --workspace --all-targets`: exit 0. Two `drop_non_drop`
warnings in my test file came after that run; I removed both drops (no-op
calls), and `cargo fmt --all` is clean.

## Faults, and what the picture shows

1. **The notch is not legible from the wake spot.** In `wake_first_look.png`
   the Lip's own floor fills the bottom of the frame, and the first terrace's
   front is below it. The fall, the pool and the crag heaps read as before;
   the notch does not. A 4 m notch in a 27 m face does not frame the fall from
   the Lip. Only a bigger notch would, and the catch rule forbids it unless the
   terraces below are moved too.
2. **The terraces hide the wreck from the Lip.** The wreck is about 65 m off, and
   `docs/world/col6/README.md` says the terraces hide everything nearer than
   about 95 m. So the trail is not seen from the balcony at all. It is first in
   sight from (0, 90) m, where the way comes off the terraces onto the plain. This
   is a change from the brief's "a dark line from the Lip".
3. **The trail starts 20 m east of the wreck, not at it.** The first piece is at
   (-17, 82) m: the hulk is at (-37, 88), and the wreck's own salvage pieces
   lie around it. A start at 14 m put a piece in the line from the way down to the
   herd (`the_descent_faces_the_shore` failed), so the start moved out. The
   first piece also first sat 1 m off the walk from the way's foot to the
   wreck, which stopped `morph`'s goto; it is now 4 m south of that walk, and
   `underfall_trail.rs` checks the clearance from that walk too.
4. **The trail does not reach the fall's foot.** The chain stops at the shallows
   (about z 369 m, 0.8 m under). From there to the foot at (3, 575) is deep water,
   which is not walkable. The trail leads to the lake's edge, not to the fall.
5. **Legibility of the trail is not measured.** In `trail_from_the_wreck.png`
   (Novice at (-30, 82), looking east, pitch -0.12) the first crate stands
   straight ahead about 13 m off, under the crosshair, as a dark maroon box in
   the grass. A second, pinkish box lies lower right. The wagon-shaped dark green
   object to the right is the wreck's own bench and wheel. The pale green column
   over the Novice is not part of this work, and I did not identify it. From one
   still I cannot say whether a newcomer reads the line. A blind walk is the test.
6. **`aim::line_clear` gave different answers for the same sight in a different
   order of queries.** While searching, the same eye and top gave a true answer
   after some earlier queries and false alone, and the same happened across
   threads (its caches are per thread). I did not find the cause, and I did not
   change `valley/land.rs` or `aim.rs`. The workaround is local: each sight is
   asked on its own thread in its own world, with a 10 cm margin on both heights
   (`underfall_trail.rs`, `cold_sight`). Someone who owns `aim` or `land` should look
   at this. A determinism problem there would matter beyond this trail.
7. **The walkers keep to the way, not the boxes.** The walk test goes along the
   main way and passes each piece on its way side. It does not walk the boxes or
   stand at them, because the boxes stand off the walked line.

## What I did not do

- The brief asked for `aim::line_clear` against the terrain's queries only. The
  sight test uses it through a fresh world per query, which is what caused fault 6.
- No blind walk. The cue rows exist; the pass rule ("walker names the reason and
  heads toward the foot") needs testers.
- A full `cargo test --release --workspace` after the last change was not run
  again; the earlier full run listed three failing tests (`morph`, `growth`,
  `wreck`). `wreck` is fixed (the cue test names the three cues); `morph` and
  `growth` are the two above.
