# Shelf lead -- status (PARKED 2026-12-23, first steps offered; wakes only on the coordinator)

- OFFERED (12-23): a first step that shows, on the mountain and the tower, and a worn way to both (docs/world/shelf-r3/results.md). Six blind walks: six of six followed the way and got onto a first step (docs/world/playtests/2026-12-23_shelf/README.md). Gate PASS on the merge d2ac790c, line 43442d37; docs only since.
- Next, for when woken, in order: something on the mountain's rest shelf (23.5 m) that pays and says "this is the end for now"; the tower's root drawn as a root, not a red prize; something on the plain toward the sinkhole; natural shapes for the stair (it is ruler-made); then round two's climb.

- Job now (coordinator, 12-22): make the first minutes after climbing out of the Underfall worth it, by the owner's method (lure rounds, blind walks, start dense, natural shapes, intricate ground, build by rule then tune).
- Done earlier: S0 premise "the Moorings" (decisions/0002), accepted on 7 conditions, written for the old Underfall; evidence in docs/world/shelf-s0/. Now a source of lures, not a spec, until play says otherwise.
- Round 1 DONE (12-22): eight lures built, four blind walks (shelf-r1/results.md, walks/). No lure paid; the mountain is the pull; peg and stair need a visible first step. Cut: drover, hawser, bobbers, welling.
- OFFERED (12-23): round 1 after the cut -- mountain + Hanging Stair, peg (new first step), Tumble, tussock mat. 418 new solids, 13 drifts. Gate PASS at 8ecedc35 on line head 0a40ba81; only docs since. Nothing up here can be climbed for a reward yet. What is wrong, and the pictures: shelf-r2/results.md.
- On landing: Underfall lead takes `.chain(&PEAK)` out of `summit::solids()` and sets `the_top_is_twenty_five_rocks` to 13; Look lead reads `shelf::peak::PEAK`/`TALL`; `summit::PEAK` is deleted only after that. Until then nothing doubles (`shelf::put` skips rocks already there).
- OFFERED (12-23): the mountain's trap is reproduced and closed (7af9143b; gate PASS at 13e263e0 on line b0a83e68). Cause: the player's own raised stone in the V between two rocks, each pushing her into the other. 13 rocks added (443 solids). New test: every ground-level corner between our rocks must be walked out of, with and without a raised stone. Details: shelf-r2/results.md.
- For round two (12-23): five of five blind walkers found no first step on the mountain; one was pinned 700 frames at the grove's edge and found the top "long, empty and one colour".
- Left for when woken: round 2, "the mountain pays" (shelf-r2/brief.md, items 2, 3, 4, 6 not started).

- Agreed with the Underfall lead (12-22): arrival is the waterfall exit at (-24, 574), feet y 190.2, facing ~west. Theirs: x > -36 (exit stone, hole, rim, spur, three broken rocks). Mine: everything else on top, incl. RISE (NW boulders) and PEAK (the two-horned mountain ~360 m west, top y 273) from summit.rs, moved to my own file; they delete theirs in the same step. Keep: a pull visible from the exit, walkable ground from it, a clear sight from the spur tip into the pit. Evidence: both blind walkers who got out went straight to the mountain, found it unclimbable, called the top "flat and empty".

- From Systems (12-22): the Novice takes their first class at the first broken rock by the exit, `underfall::summit::BROKEN[0]` (~(-26.8, 565), y 190; the Underfall's ground). It is where the player stops first on top, so what is seen from there is the Shelf's next pull. Lands on the line after the Underfall's rounds 14-15.

- Keep BROKEN[0] (-26.8, 565; the Novice's first class) in clear sight of the exit.

## Needs from other seats
- Look lead (12-22): draws the mountain and the top's ground from underfall::summit::PEAK/RISE; swaps to shelf::peak::PEAK (same 12 rows, TALL = 8) once ours is on the line -- whoever of Look/Underfall reaches the line second makes the swap; tell Look the head. When the round is ready for looks, send Look the pieces in the order players notice them, with a picture of each.
- Engine lead: land (a height field) on top of the roof -- today the roof's top is one flat plate at y 190 and only rock solids can go on it (land is one height per point, and that point is the cave floor). Until then, natural shapes are built from solids.
- Creature lead: the top's animals from the generator once the place is described (light, water, cover, height, food, magic).
- Rig lead: `play` has `save <path>` (a file command a tester can use); `score` printed DOES NOT REPRODUCE in both planned walks; the walker's own body and footsteps read as an object; the Novice's opening text sends them to the wagon, down in the pit.
- Rig lead: `look <yaw>` is absolute; two walkers wrote `look 0 <pitch>` meaning "level, ahead", turned to face the pit and walked in.
- Underfall lead: the climb lets a player out about 3 m from the notch's edge; walking on is safe, turning back is a fall.
- Engine lead (12-23): a fighter in a corner of about 90 degrees between two round rocks, with a stone raised in the corner, cannot move: `Terrain::resolve` pushes her out of the rock, then `stones::resolve_body` pushes her back (`crates/sim/src/state.rs`, about line 8831). Held on 30 of 96 casts at the mountain. We filled our own corners; any other rock pile in the game may do the same.
- Look lead (12-23): the two filler boulders (`shelf::peak::NOTCH`) are drawn as ochre rock against the mountain's grey-mauve faces; they need the horns' own faces (`crates/game/src/forms/summit.rs`).
- Look lead (12-23, round 3): the way (`sim::shelf::way`) is drawn as pale pink cut-outs, wanted as dark trodden earth in the lid's own ground along `way::legs()`; the stair's blocks (`kit::block`, `peak::FOOT`/`HUNG`, `peg::START`) want one broken-stone form; the tower's swinging root (wood drift) reads as a red box; a dark green column drawn at about (-340, 525), with no solid, hid the stair in the first pass.
- Rig lead (12-23): five play-tool faults with frames, in the walks' README above; the first (`climb` reads the lake under the dry roof as water) stopped a walker at the mountain.
