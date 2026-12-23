# Shelf lead -- status (PARKED 2026-12-23, round 1 offered; wakes only on the coordinator)

- Job now (coordinator, 12-22): make the first minutes after climbing out of the Underfall worth it, by the owner's method (lure rounds, blind walks, start dense, natural shapes, intricate ground, build by rule then tune).
- Done earlier: S0 premise "the Moorings" (decisions/0002), accepted on 7 conditions, written for the old Underfall; evidence in docs/world/shelf-s0/. Now a source of lures, not a spec, until play says otherwise.
- Round 1 DONE (12-22): eight lures built, four blind walks (shelf-r1/results.md, walks/). No lure paid; the mountain is the pull; peg and stair need a visible first step. Cut: drover, hawser, bobbers, welling.
- OFFERED (12-23): round 1 after the cut -- mountain + Hanging Stair, peg (new first step), Tumble, tussock mat. 418 new solids, 13 drifts. Gate PASS at 8ecedc35 on line head 0a40ba81; only docs since. Nothing up here can be climbed for a reward yet. What is wrong, and the pictures: shelf-r2/results.md.
- On landing: Underfall lead takes `.chain(&PEAK)` out of `summit::solids()` and sets `the_top_is_twenty_five_rocks` to 13; Look lead reads `shelf::peak::PEAK`/`TALL`; `summit::PEAK` is deleted only after that. Until then nothing doubles (`shelf::put` skips rocks already there).
- FIRST when woken -- a near-trap on the mountain (from the Underfall lead's blind walk, 12-23, Novice turned Elementalist; not reproduced): stuck about 1,650 frames (27 s) in a crevice between its blocks at map (-350.6, 190.0, 580.0); out only by facing 270 and jumping forward; "nearly made me quit". Our no-traps test passes, so it accepts a way out a person does not find: close the crevice and tighten the test. Same walk: no first step found on the tower (twice; whether that build had our new step is not known), pinned 700 frames at the grove's edge, the top "long, empty and one colour", wished for something alive. Report: docs/world/playtests/2026-12-23_hill on claude/world-underfall.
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
