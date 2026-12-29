# Underfall lead -- status (ACTIVE: round 1 -- A: nothing traps, worker `untrap`; lures: three ideators at once, `lures-a/b/c`, brief docs/world/lures-brief.md, table docs/world/lures.md), worker on branch `untrap`; then B: eight lures)

**The hunters' camp under Harrowgate's wall: OFFERED at 2c5ad497a (2026-12-27)**, Look's drawing (a80e2ddf), the
Lever's mend (e86f33dc) and the bowl's edge in it. Gate PASS 992 s, 3,926 passed; page quick form, exit 0;
`?course=sword` usable after 55 s here. Plan `docs/world/first-hour/harrow/README.md`, pictures `harrow/offer/`.
Nothing is running; nothing more is to be built unasked.
**The relief camp by the pit**: taken out of the branch (the owner: build only what is asked); saved at 86ac67539, undo 6912f8bf2 to bring it back. **The bowl's edge**
(`bowl::RING`, `sim::edge`): done, read by Engine. **Dropped by the owner:** everything in Hearth and the valley
(the footbridge and hunt ground are on the local branch wt/yard, 82811b7c7), the intro's scene.

**The bowl, OFFERED at 11a88f70 (2026-12-26):** gate PASS, page clean, pictures and
what is still wrong in `docs/world/bowl33/README.md`. Next: Look's bones, terraces
and page shadow (their own offer); Engine's breaking ground on `bowl::TRAIL`,
`RUN`, `BODY`; blind walks by Rig. How to move a swell: `docs/world/bowl32/README.md`.

**Built (offered 2026-12-07, e956074):** the Lip -- the balcony (decision 0005) --
as real ground on `--underfall`: the rock block 120 m over the lake, the way
down (12 ledges, 9 m drops, a 12 m drop beside a slide wall, catch aprons),
the chimney as the only way back up, the basin and lake as land, the Shelf and
stems as boxes. `tests/underfall.rs` (9): every mover walks down to the shore
and up the chimney; the spur and the bare face cannot be climbed (with a
control); falls cost what the comments say.
Checked: workspace tests 2215 pass; versus-check PASS (at 35052d9; later
commits touch only `underfall`); camcheck PASS (route below; cramped 3.2%,
the route clips a wall for 23 frames); step cost on the Lip 4.6 µs release
(stub 6.5, noise); a real headless first frame (`docs/world/lip/built/`).
camcheck route: `underfall "0,10; -10,30; -16,33; 6,49; 11,61; 15,73"`.
**Known:** the game starts the camera along +x whatever the spawn faces (the
real first frame needed SHOT_YAW); the Shelf and fall are not drawn at that
range yet (Picture lead); the rail hides the first 9 m of the way down; eyeview
mirrors east/west.
Earlier: decisions 0001-0003, 0005; story proposals with the owner.
**Shelf composition (12-07, offered, not built):** decision 0006 -- recommend A (Shelf lid carried out over the Lip, 103 m over the eye, the fall through a rent), but with an edge of the Shelf in the first frame; three fresh readers: only A put them under something, none said "land overhead". Pictures `lip/shelf/`.
**R2 built (12-07, offered, 75ff0f3):** the coordinator called R2; the Shelf is sim ground over the Lip -- lid underside 230 / top 285 from z 60, in 4 pieces round the rent (x -120..120, z 110..420), stems to 230, the great fall stand-in z 422..434, a second at x 50..58; ledges, aprons, chimney untouched. Strider head clears the underside by 145 m. The Funnel's sag is now 145 m (230->85): ~19° over the same run-out, ~36° needs ~220 m (Look/Stem call). camcheck PASS, cramped 3.2% unchanged (with look-down 130 on each stop; the default lands the route on the lid top). Step cost 5.7 µs release (noisy vs 4.6). Workspace 2216 pass, versus-check PASS, fmt clean. Real first frame `lip/built/real_r2.png` shows **no lid, rent or fall** -- the renderer does not draw the Shelf at that range, so the roof is checked in the sim only; the sketch `real_r2_sketch.png` shows the intent.
**Slice built (12-07, "the first ten minutes as ground, Lip to herd"):** spawn moved to z 23.8 (1.2 m from the face; the camera starts 7 degrees left of straight out and 0.07 rad down so the herd is not behind the fighter's legs and the turf is the bottom fifth, `slice_first.png`; in the real frame the basin is haze-white and no herd is drawn -- fog, a Look call). The way folds back (Q6): leg A out (1-5), a 16 m hairpin ledge east (6), leg B back toward the face (7-8, the rim above in sight, the herd behind the ledges you came down), a 16 m turn east (9), leg C out toward the small fall (10-11); the foot is at (50, 97), the carcass (ribs, solid) at (58, 112) is the first sign and the prints start by it. Shore: two 2 m outcrops and five reed stalks 30-36 m from the herd's home, outside its room; 196 covered stand points at 25-40 m (`tests/underfall.rs`). Drops: all 9 m (free) but the 12 m at ledge 3 (75 of 1000, 0 held into its slide wall). camcheck PASS (0 jumps, 0 snaps, 0 walls cut, 0 eye in land, cramped 2.5%). Step cost, release: Lip 45.6 us, mid-way 44.8, shore 47-48 (herd alone 38-39).
**Sun behind the Lip (12-07, merged 4778dfa, not passed by eye):** the rent's light was landing on the meadow (x -218..-2, z 28..319). Giving the Underfall its own sun (0,14,-12.6) in `game::arenas::sun` moves the lit patch onto the lake (x -120..120, z 366..626, the fall's foot inside); the other two fixes (move the rent 340 m, flood the meadow) cost the first frame or the herd's shore. Nothing in the sim changes. But the real frame (`lip/built/sun_behind.png`) shows the basin as a white haze: the lake and the lit pool cannot be seen, and the Lip's turf goes bright. To judge again after the new spawn; the Look lead's eye wanted.

**Start dense (12-08, branch `dense`, not pushed):** the owner's rule, "330 m is far too many". The Lip is 45 m over the plain (was 120), the way down is a landing and three ledges (was twelve; drops 9/9/9/9/8 m, all free; the 12 m slide drop went), the lid came down with it (`SHELF_UNDER` 150, top 205: 105 m over the Lip, 65 m over the Strider's head; the Funnel's sag is 65 m, not 145), the herd is homed at (0, 125) in a new near-shallows bowl (lake grows toward the foot, the deep water and the great fall are where they were), carcass at x 8-14, z 78 (`crates/sim/src/underfall/layout.rs` `carcass()`, line 542; this note said (52, 70) until 2026-12-17), prints (46,74) -> (-2,100), cover (outcrops and reeds at z 89-99), a small fall site ("the spill", a rock rib x 44..50 on the Lip face, water to be drawn). Run speed 7.0 m/s; spawn to the cover ~23 s for every mover. First frame: the lake, the lit pool and the herd (101 m, 24 degrees down) are in the one picture; start pitch is now -0.18 (negative looks down; at the old 0.07 the Lip's turf edge hides the herd). Light: sun unchanged; lid 150..205 through the rent lights z 295..555, x -120..120. Not done: the ledges are still boxes; the spill is a water box like the great fall; the rent outline is the other worker's.

**Slice offered (12-07, 8eb73f9):** walkable end to end Lip -> fold -> carcass -> shore cover in the sim (every mover, tests). Combined first frame (new spawn + sun behind the Lip): `lip/built/slice_both.png` -- the basin is still haze-white (it was before the sun moved too, `slice_first.png`), so the lake, the lit pool and the herd are not seen; and a red bar crosses the middle of the frame at the horizon. **The blind playtest did not run**: the `blind-playtester` agent was refused at spawn ("zero tools: unrecognized [mcp__play__command]") -- the rig's inline `play` server does not load here.

**Start dense (12-08, offered, e0d760f):** the Lip lowered to y 45; three 9 m drops and a fold-back to the plain; the chimney back up (L13 control kept); the lid at 150/205 (`LIP_Y`+105), so ~100 m over the eye; the herd's home (Meadow herd 0) at (0,125) in a new irregular shallows, 101 m from the spawn; the carcass (52,70) and prints to the herd; cover at z 89-99, 150 covered points at 25-40 m. Spawn to cover 22.7 s at run speed (7 m/s), something every 5-10 s. Drops all 8-9 m and free; a miss 25 of 1000. Strider head clears the lid by 65 m (arithmetic, not walked); the Funnel's sag is 65 m (~9 degrees). The light lands z 295..555 (the wading water, the fall's foot). camcheck PASS (cramped 1.2%). Step cost 26 us with the herd, 6.5 without. Workspace green, versus-check PASS. True first frame `lip/built/dense_first.png` (before: `dense_before.png`): the lake, the lit pool, the falls and the herd from the spawn. Not done: ledges are still boxes; the spill (small fall) is a rock rib, its water undrawn; the stems are still four alike; the torn rent (WIP `lip/wip/rentshape.patch`, worktree `rentshape`) is next, rebased onto this.

**The rent torn, not cut (12-08, offered):** the rent is one 78-point outline, `sim::underfall::rent` (x/z only; heights stay on `SHELF_*`): a tongue toward the Lip, bays, lobes, a stepped fallen-in corner, a notch for each fall; z 110..584 now, so the far edge sits under the top of the dense first frame and the sky shows over it with the rim's growth (`lip/built/rent_after.png`, up through it `rent_after_up.png`). The lid's collision is tiled to it (`layout::lid`, slices of 5 m; `tests/rent.rs`), the lid is drawn as one mesh from the same points (`game::forms::lid`, hung from the lid beyond the rent; the other lid boxes are `Plan::hidden`), the light pool and shaft are the outline slid along the sun (`look::lightwell::margin`): with the lid at 135/190 the lit patch's box is z 280..705 (x about -130..130 slid not at all), in the outline's shape. The lid's near rim is a ragged line from data (`rent::FRONT`). Lid underside is now `LIP_Y`+90 (135 m: 50 m over the Strider's 85 m head, the least allowed) and the start pitch -0.15. Five stems, no two alike, one nearer and bigger.

**The rent torn (12-08, offered, 57a468b):** one outline (`underfall/rent.rs`, 78 points, x/z) that the lid's 308 collision boxes, its drawing (`game::forms::lid`) and the light pool all follow; the falls leave from notches; the near rim ragged (`FRONT`). Lid lowered to `LIP_Y`+90 (underside 135, top 190) so the far edge sits in frame: the Strider's head clears it by exactly 50 m (arithmetic). Start pitch -0.15. Five stems, unequal, one near and big at (-250,640). The meadow's straight shadow edge is gone. True first frame `lip/built/rent_first.png` (herd, lit water, fall, a thin strip of sky with rim growth); up through the rent `rent_after_up.png`. Workspace 2302 pass, 0 fail; versus-check PASS (worker); camcheck on the dense route PASS (cramped 1.2%); step cost on the Lip unchanged (5.9 us without the herd).

**The first frame and the shore are natural ground (12-08, offered, ce0fcf3):** (1) the spawn is on a spur at x -21 / -17 (was -3 / 3; `lip::SPAWN_X`), the start look straight out (`UNDERFALL_YAW` pi/2): the herd stands about 10 degrees to one side of the fighter's body (105 px clear in `lip/built/shore_first.png`), the hunter's den 12 degrees to the other; `HERD_HOME` (0, 125), the loop and the drag end (10, 90) untouched. (2) The Lip's edge is one outline, `underfall/lip.rs` (`EDGE`, 65 points): bays up to 13 m deep, spurs, a crumbled notch, straight only over the spawn's spur, the stub beside it, the chimney's face and the small fall's rib (longest run 16 m); the top tier is 273 slices (`lip::tier`, half a metre of x each, fronts the least the edge is across the slice, rounded down to a quarter metre), the block under it one box at the landing's level (`lip::body`: what a bay leaves is a ledge, so a step off is the same nine free metres), the back one carrier box; `Form::Bluff` (the Look lead's file, kept to the edge) draws the top, the face and the ledge from the same points. Past x +-104 the edge is at the face because the land under the Lip climbs past it there. **The chimney moved from x -44..-32 to x 0..12** (the east end of the landing, `layout::CHIMNEY`): with the spawn 12 m from it, its dark 18 m wall filled the right fifth of the first frame (first try, `shore_first` before); it is out of frame now. L13 control and every mover's climb pass. (3) Shore cover is one table, `underfall/cover.rs` (`PROPS`, `SPOTS`): 50 solids of cover -- 23 round layers (ten boulders of two or three layers each, radii a sphere's profile, some sunk to the shoulder in the shallows' edge), 14 turned (two leaning pairs of three-step slabs, two driftwood logs), 13 reed stalks 25 cm across in two ragged beds -- replacing the two outcrops and six stalks; `forms/shore.rs` draws a boulder layer lumpy by height and bearing and a stalk with a head of blades (both only on the Underfall, from the solid's own numbers). Three named spots (east heap (19.5, 94), west heap (-17, 95), the log (-21, 96); 34.5-36.6 m from home): from each the herd's home, the fallen body and the ribs are in sight standing, and a crouch is hidden from 2-4 of five herd points (`tests/shore.rs`). Nothing on the hunter's corridor (x -3..12, z 88..101), the loop points, or the herd's room (z > 101); ground height unchanged. Checks: `tests/lip.rs` (5), `tests/shore.rs` (3), `tests/underfall.rs` (15), `rent`, `underfall_herd` (13), `meadow` (14), release all pass; camcheck PASS (route re-based on the new spawn; 0 jumps, 0 snaps, 0 wall cuts, 0 eye in land, cramped 1.2%); step cost, release, us per advance (with herd / without): Lip 32.7 / 17.3, east heap 32.6 / 17.4, west heap 32.8 / 17.6 (the base commit on the same machine: Lip 45.4 / 25.7 [first, noisy row], cover 33.4 / 17.3, shore 33.0 / 17.4: no change). Pictures: `lip/built/shore_first.png` (true first frame), `shore_cover_1..3.png` (east heap, west heap, the log). **Not done:** the way down's ledges and the landing are still boxes (the landing shows as a flat tan Sand box to one side of the spur in the first frame, with a ruled front: the same outline-as-data treatment, `Ledge` as rock, is the next slice); the leaning slabs are drawn by the generic dry-stone form (blue pillows) and the logs by the generic log form: the Look lead may want their own; no Strider exists in the sim (grep: a comment in `layout.rs` only), so the lowered lid's clearance is arithmetic still (underside 135, head 85: 50 m).

**The way down is rock (12-08, branch `ledges`, offered):** (1) **What the 190 was**: not a stray box. It is the Shelf's lid. The lid's near rim is ragged from z 60 and the rent's tongue only reaches z 110, so part of the bank and the ground either side of the herd's room is under rock 135 m up; `SHOT_AT=x,z` without its third number asks for the floor from y 1000 and is told the lid's top, 190, and the first `shore_cover_1.png` ("feet 190.00 m", no fighter) was that; so was the creature seat's "high box at about y=190 near (-13..-16, 111..113)" -- a thing settled from the sky lands on the lid. **But part of it was a fault, and is fixed**: asked from *under* the lid (y 100) the floor at (-14, 112) was still 190. The lid's first slice past the tongue's tip (`x -1500..-10`, `z 110..115`) was a box 1490 m across; `Terrain::hangs` asks the land under a box's *middle*, which is the mountainside (190 m up), so the terrain read it as a mass standing on the mountain, not a roof, and gave a thing set down on that strip the top of it from any height. `layout::lid` now cuts the slices round the rent at `LID_INNER` (180 m) and draws the outer sides as 60 m chunks as far as the shallows reach (x +-420, where the land climbs), so every box's middle is over the land it is over; the herd at (-243, 545) stands in its shallows (`tests/meadow.rs` caught the first cut). `tests/underfall.rs` `what_is_under_the_lid_is_the_shore_from_under_it` fails on the old lid; the lid is 348 boxes (was 308; the rent test caps it at 400). The cover pictures are retaken the right way: `SHOT_AT=x,z,100` (a third number under the lid), `SHOT_YAW` and `SHOT_FACE` at the herd's home, from each `cover::SPOTS` spot (`GAME_ARGS="--underfall" DEMO=0 SHOT_FRAME=60 SHOT_AT=19.5,94,100 SHOT_YAW=2.133 SHOT_PITCH=-0.08 SHOT_FACE=122.2 ./scripts/screenshot.sh out.png 40` for the east heap; the west heap is `-17,95,100` with yaw 1.054 / face 60.4, the log `-21,96,100` with 0.944 / 54.1; yaw is radians from +x toward +z, face is degrees). Each shows the fighter, feet 0.81 / 0.18 / 0.40 m. (2) **The two dark slabs on the water right of the herd** were the herd's sign (`sim::underfall::signs`, drawn by `game::scale::signs`): the pale trodden patch at (1, 102) and a print of the trail, laid flat on the water's *surface* in the shallows (the quads sat at `max(ground, water)`), where a dark quad on blue reads as a slab afloat. A first try, laying them on the bed, left their outlines showing through the water. **They are no longer drawn where there is water over the ground**: the trail stops where the water starts (the sim table is the creature lead's and is unchanged; `lip/built/cover1_slabs_before.png` is the picture before). (3) **The way down is nine outlines**, `underfall/ledge.rs` (`ROCKS`): the landing, the three pillars, the two footing shelves along the face (they were a straight strip, 86 m and 118 m long) and the three aprons, each a closed polygon in whole metres, x-monotone, no edge straight for more than 6 m (edges that turn under 10 degrees are one run; the edge on the Lip's face is exempt, it is the cliff), each inside the footprint `layout::ledges` still gives it; the collision is tiled to it (`ledge::slices`, 25 to 100 cm of x a box, the front rounded in to a quarter metre: 574 boxes, was 8) and `game::forms::ledge` draws the same points as one mesh each, hung from the last slice of the rock (a carrier, as the lid's is): flat top with a crumbled rim, strata under it, bulging in a little and never out, an underside on the shelves. The drops (9/9/9/8-9 m, free), the fold-back order, the chimney (x 0..12 on the landing, L13 control) and the herd's sight from every ledge are unchanged; **the gap at the place the way crosses is 4 m, and wider elsewhere** (`tests/underfall_rocks.rs` holds 3-4.2 m nearest between neighbours). Checks: `tests/underfall_rocks.rs` (10: x-monotone; no edge straight over 6 m; no vertical edge but at the ends; each in its footprint; the gaps; the collision is the outline -- a point 1.2 m inside is under a box with the rock's top, one 0.3 m outside under none; a body stands at the top; no apron roofs a ledge; one carrier each), `tests/underfall.rs` (16: every mover walks down and up the chimney, harness now between the stretches of rock where the way crosses -- `ledge::core`, which takes off early and lands short, so it asks more than a person), `forms::ledge` (2), knobs (`ledge.rs` exempted as `lip.rs` is). Workspace: `cargo test --release -p sim` 1791 pass, 0 fail; `cargo test -p game` 145 pass; fmt clean; clippy clean in these files. camcheck on a route down the middle of each rock re-based on the spawn, `underfall "-21,23.8,100; -16,33,100; 4,34,100; 10,40,100; 11,48,100; 14,52,100; 16,59,100; 24,61,100; 33,58,100; 34,50,100; 45,50,100; 52,62,100; 40,85,100; 15,100,100"`: PASS (0 jumps, 0 snaps, 0 eye in land, 0 cramped, wall cut away 1.6%); routes that walk the edges of the pillars (the straight line off a ledge's edge into the gap) cut a wall 2.8-5% of frames (the camera is above and behind a 38 m column when the fighter steps off its edge); not compared with the box version on the same line. Step cost, release, us per advance, with herd / without, best of five, second pass (cold first row discarded; this machine is shared, runs differ by 20%): Lip 34.0 / 23.7 and 33.6 / 20.0, east heap 38.1 / 23.8 and 51.6 / 31.4 (noisy), west heap 33.4 / 20.2, log 33.1 / 19.4 (before: Lip 32.7 / 17.3, east heap 32.6 / 17.4, west heap 32.8 / 17.6): the herd-on numbers are the same; the herd-off numbers are up 2-6 us, which is the 566 more boxes in the tiles round the spawn. Pictures (`lip/built/`): `ledges_first.png` (true first frame, `SHOT_FRAME=60`, no yaw or pitch: the landing's tan ruled slab is gone, ragged rock where it was), `ledges_from_below.png` (the way down from the plain, `SHOT_AT=40,78,100`), `shore_cover_1..3.png` (retaken), `cover1_slabs_before.png`. **Not done:** the rocks are dark in the shade under the lid (strata colours are the palette's, judged lit only in these shots; the Look lead's eye wanted); the pillars' sides are plumb below their rim (the collision is a column, the drawing only bulges in); the footing shelves hang 8 m on the cliff with a flat underside; the patch of trodden ground is simply not drawn (it is in the shallows): move it to the dry bank in `signs.rs` if it is wanted; the lid chunks beyond x +-420 and the outer sides still read as standing on the mountain, which they are; no blind playtest was run (asked not to).

**The way down is rock (12-08, offered, 1cf1ab8):** (1) the "190" was the Shelf lid's top: a shot placed with `SHOT_AT=x,z` settles from y 1000 and lands on the lid. But one real fault: the lid slice at z 110..115 was a box 1490 m wide whose middle stood on the mountainside, so `Terrain::hangs` read it as standing ground, not a roof, and asked from under the lid at (-14,112) the floor was 190. `layout::lid` now cuts slices at `LID_INNER` 180 and 60 m chunks to x +-420 (348 boxes); test `what_is_under_the_lid_is_the_shore_from_under_it`. Cover pictures retaken from the fighter's camera on the ground (feet 0.81 / 0.18 / 0.40 m). (2) The floating slabs were the herd's signs (trodden patch (1,102) and a print) laid on the water's surface; a mark under water is no longer drawn. (3) `underfall/ledge.rs` `ROCKS`: nine outlines (landing, three pillars, two footing shelves, three aprons), no straight run over 6 m; 574 collision boxes tiled from them; `forms/ledge.rs` draws them from the same points. Drops, fold-back, chimney (L13) unchanged; every mover walks down and up; `tests/underfall_rocks.rs` (10). sim 1791 pass, game 145 pass, versus-check PASS, camcheck PASS on the route in the report (0 cramped, wall cut 1.6%). Step cost with/without herd: Lip 34.0/23.7 (was 32.7/17.3); herd-off up 2-6 us from the extra boxes in the spawn's tiles; shared machine, +-20%. Pictures `ledges_first.png`, `ledges_from_below.png`, `shore_cover_1..3.png`, `cover1_slabs_before.png`. Not done: the rocks are dark in the lid's shade (Look); pillar faces plumb; leaning slabs still drawn as blue pillows (Look); camcheck routes that step straight off pillar edges cut a wall 2.8-5% (not compared with the boxes).

**Rig findings on 7b141e2 (12-08, not yet acted on):** (1) a straight walk south off the spawn spur goes off the landing, across a y26 shelf, then off a sheer ~25 m face near (-16,47) for -651 (was one 10 m drop for -25): a regression against "every drop free, a miss costs 25" -- the footing shelf's outline left a drop the old ruled strip caught. (2) At (17.7,64.2) y17 the ledge tops are 0.25-1 m strips at y17 vs y18; the way on is a 1 m step up; the only drop is 16 m sheer to the lake (-176). (3) At the take's kill (~f600) the route faces away from the herd (yaw 345-30 vs 100); blind walk 6 had nobody see the shore at 9-12 s. Proposed fix (one worker): catch aprons under the y26 shelf's outer edge so no fall off the way down exceeds ~10 m; merge the y17/y18 strips into one top; turn the fold's last leg toward the shore.

**Every fall off the way down is free; the descent faces the shore (12-08, branch `catch`, offered):** acts on the rig's three findings above. (1) **The way down is a stair of terraces** (`underfall/ledge.rs`, six outlines: the two footings and the landing at y 36, three terraces at 27 / 18 / 9, each a band along the face reaching 8 m past the front of the tier above and rounded off into the mountainside at x +-108 / 116 / 124); the three pillars, the three aprons and the 4 m hops are gone, so there is no 1 m strip or step (finding 2) and no sheer face under any edge (finding 1). A body walking off an edge is carried about 6 m in the 9-m fall (7 m/s, 18 m/s terminal), so 8 m is the catch. **The property**, `tests/underfall_catch.rs`: a point every metre along the Lip's edge and along every outline, a mover a metre inside walked straight out (the outline's normal, and each compass line that points out), for every `MOVERS`, a fresh world each; the worst *single fall* is asserted <= 25 of 1000 and <= 11 m. **Worst: 10 of 1000, 9.9 m** (Dual mage, off the first terrace at (-93, 41.5) toward the south-west, where the mountainside slopes under it); most are 0. A run with the jump held is reported and not asked (232 of 1000, 18 m: a jump carries 25 m, no ledge is that wide). Asked inside x +-100 (`WINDOW`): past it the face stands over the mountainside, which is too steep to stand on (a step off the footing at x -111 is a 28 m slide for 240); the terraces round their ends into it. The footing under the small fall's rib is 7 m deep now (a walk off the rib overshot a 3 m footing). (2) **The descent faces the shore**: the route (`tests/underfall.rs` `route()`) goes straight down the three terraces from the spur and bends 7 m west, so every leg faces the water; `the_descent_faces_the_shore` stands a fighter on the stretch, looking where it walks, and asks `aim::in_view_from` (40-degree cone, clear line) for the herd, the hunter's loop west end and the den. **The stretch: the third terrace's last five metres, (-28, 65) to (-28, 69) at y 9, then the plain (-28, 72) to (-28, 84) at y 0.9, facing 97 degrees from +x toward +z (the way's heading; on the plain, straight at the herd, bearing 65); the herd is 62-66 m off, the loop 24 m, the den 26 m (terrace only, it is off to the side once the fighter turns to the herd).** From further back on a terrace its own lip hides the water (the herd comes into view 5 m from the edge, the loop and den 2 m); that is the geometry of a stair. The carcass moved to (8, 78) and the prints start at (18, 82), at the foot. (3) **Boxes**: the way down is 615 collision boxes (574 on 2c6f628): landing 53, footings 35 + 51, terraces 134 + 159 + 183; the slicer (`ledge::slices`) is adaptive now -- a slice runs on while the edge stays within 75 cm of itself, so a straight stretch is one box -- and a terrace's collision begins 2 m under the front of the rock above it (`Rock::under`), so none of it is in the spawn's tiles: **boxes in the tiles round the spawn 60 -> 26**. Step cost, release, us per advance, best of five, alternated on this machine (pre-rock `1cf1ab8~1` / base `2c6f628` / this): the Lip without the herd 18.7 / 21.2 / 20.3, with 31.7 / 36.2 / 34.9; east heap 18.8 / 20.2 / 20.2 and 31.4 / 34.4 / 34.4; west heap 19.5 / 24.4 / 24.3 and 32.3 / 34.8 / 34.5; the log 18.8 / 25.4 / 25.1 and 31.7 / 34.7 / 34.4. **So it is not back to 17-19**: it is about 1 us under the base at the Lip and unchanged at the cover. Experiments (not kept): taking every terrace out of the collision changes nothing at the Lip or the cover; taking the lid out is 0.7 us at the east heap and nothing at the log. The cost does not follow the boxes near the body; the 26 vs 60 near the spawn made no difference. It follows something that counts the whole table: `Atlas::near` hands back *every* box for a query that touches more than 64 tiles (`MAX_TILES`), and the herd-off cost went 18.7 -> 21.2 with 566 boxes. The pre-rock west heap / log are 5 us under every later build, which neither the terraces nor the lid explain; worth a profile (not done). (4) Not done: the faces are plumb (a lean in `forms/ledge.rs` would pinch the terraces' rounded tips); the Lip's tier (273 slices) is not adaptive (`tests/lip.rs` holds its slack to 30 cm + slope); the lid is not coarsened (`tests/rent.rs`). **For the rig lead:** `crates/play/tests/goto.rs` `a_fall_the_game_undoes_is_said_and_a_landing_is_named` (unchanged) fails on this geometry: panic at goto.rs:169, `champion: no hurting drop off the start's level` -- it needs a hurting drop within 60 m of the Underfall's start, and every fall there is free now (all nine metres, 0 hp); the other 4 goto tests and the rest of the play crate pass. The first frame's water is drawn once the stream has built the far lake: the three big terrace meshes delayed it (a ruled haze edge at SHOT_FRAME 60), so a terrace's face is built only 12 m deep (`forms/ledge.rs`). Pictures `lip/built/catch_first.png` (true first frame), `catch_from_below.png` (the stair from the plain, in the lid's shade), `catch_stretch.png` (the fighter's camera on the third terrace's last metres, the herd and the hunter on the water). camcheck `underfall "-21,23.8,100; -23,34,100; -25,46,100; -27,56,100; -28,66,100; -26,76,100; -20,86,100; -8,100,100"`: PASS (0 jumps, 0 snaps, 0 wall cut, 0 cramped, 0 eye in land). sim 1799 pass; play, game (150) pass; versus-check PASS; fmt clean, clippy clean in these files.

**What grows and lies on it (12-09, branch `growth`):** `underfall/growth.rs`, one deterministic table (`table()`, integers only, hash of position, habitat rule per kind, clump noise, spacing, a relax pass that removes rows and makes alike neighbours differ): 13.9k entries -- trees 789 (217 trunks collide), boulders 160 (all collide, 336 round layers), logs 76 (13 big ones collide), bushes 3260, scree 5249, branches 570, reeds 439, sedge 3396. Collision 566 solids (map extras 1307 -> 1873); nothing solid stands on a terrace, the Lip's bays, the take's loop/corridor/herd room, the walking line, the carcass or a sight line from a cover spot (`tests/growth.rs`). Look's fields, pure functions in cm: `damp`, `lee`, `trodden`, `rock`, `density(kind)`, `height`; bare on purpose: walking line, herd wallow/loop/drag, carcass and prints. Drawn by `game::growth` (chunks, trees to 420 m, low growth to 130 m) from `forms/growth.rs`; boulders/logs by their solids. Step cost (alternating 6x, one binary, us, with growth / bare): Lip 27.2/28.7 herd, 15.4/15.5 without; east heap 29.7/30.4, 14.9/14.7; west heap 30.2/28.3, 20.8/20.2; log 33.3/32.0, 22.2/22.4; thickest trunks 28.4/26.7, 14.9/14.0 (+1-1.6 at the densest spot, rest noise). The first frame's grey slab is the landing's west lobe (y 36, `ledge::LANDING`, x -41..-33, front z 41): dressed with bushes/scree along every terrace lip (`fringe`), but still a flat top; its shape is ledge.rs's. Pictures `lip/built/growth_*.png`. Not run: blind playtesters (asked), wasm check.

**The growth serves the play (12-09, branch `serves`):** (1) **The lens** (`growth::vantages`, `BOOM`, `KNEE`, `in_the_lens`, `thinned`): nothing taller than a knee (0.5 m) stands in plan on the chase camera's boom (9.5 m behind each vantage: `camera::eye` reaches 9.19 m at level look) for the two facings used -- the herd and the way walked -- along the whole walking line (every metre), the third terrace's stretch and plain (`x -30..-26`, `z 65..84`), the lowest terrace about `(-12, 72)` and the three places of cover; on the line from each watching vantage to the herd's home; and within 1.5 m of `WAY_HOME`. It is a mask over a metre grid built from those segments, and a candidate taller than a knee that touches it is not placed (a sedge tussock in it is kept to a knee instead); a final pass takes what the relaxing grew over. `tests/growth.rs` `the_lens_is_clear` checks it independently (other sample phases; the real `camera::eye` at the pitch that looks at the herd, level and 0.1 rad down; a table entry's crown for a tree; the segment's height against each entry's span for the line to the herd): 978 camera positions, 88 sight lines, 0 in the way -- and **102 in the way with the lens off** (the control: bushes at (-13.2, 69.7) and (-12.7, 71.9) are the one in `thread-fin-f101.png`). Thinned by the lens: Bush 65, Reed 8, Sedge 4 (kept low), Boulder 1, the rest 0. `the_way_home_and_the_den_are_open`: nothing hard within 2.5 m of the way home or 5 m of the den, nothing taller than a knee within 1.5 m. (2) **The far meadow** was empty because `Z_LAND` (420 m) stopped trees, bushes, logs, scree and branches past the lake's near half, the fields stopped at 800 m, and the meadow the falls land on (z > 584, the lid's end, sky open) had no rule of its own. Now: the table runs to z 890, the cutoff is gone, the lit ground gets a groves-and-thickets bonus (`Site::lit`), and the pool's outwash keeps it damp to 220 m (`damp`), so the lit end is the richest. 24,068 entries (was 14,033; the near basin is unchanged), 794 solids (was 566: more boulders and big logs out on the meadow, 200+ m away). **Drawing reach is the Look lead's**: `game/src/growth.rs` draws trees to 420 m and low growth to 130 m from the camera, so from the Lip (z 24) nothing past z 444 is drawn at all; the meadow shows only when the camera is near it. To see it from the Lip `TREE_REACH` would have to be about 800 (not changed). The ground out there draws white in a shot from (60, 800) (stream/ground colour, not the table). (3) **The landing's west lobe**: its front is no longer a straight 4 m run at z 41 but headlands two metres across and notches (`ledge::LANDING`, x -50..-31, nowhere further out than before; `tests/underfall_catch.rs` holds: worst single fall unchanged), its top is humped down in hollows where turf and soil gather and slumped in shelves (`forms/ledge.rs` `relief`, `soil_held`; only ever down from the walking surface), and a terrace face is battered (leans back 4 cm a metre) as well as lumped. (4) **Trodden bands wander** (`growth::wander`): each track's half-width varies +-0.7 m and its centreline +-0.5 m (walking line +-0.5 / +-0.35 m) from noise of distance along it (4-9 m wavelengths); `LOOP` itself is unchanged, the centre stays >= 800; `a_trodden_band_wanders`. Checks: sim 1823 pass, game 154, play pass, versus-check PASS, camcheck PASS, step cost unchanged (alternating base/new binaries, 3 runs, best: Lip 24.0/24.1 us with herd, 13.0/13.1 without; east heap 24.7/24.9; log 28.2/29.1); table build 412 -> ~720 ms release. Pictures `lip/built/serves_*.png`. Not done: the chimney wall (`layout::CHIMNEY`) and the spill rib (x 44..50) are still plain Rock boxes (the form dispatch is in `forms/mod.rs`, not in the files this pass owned); the terraces' faces are battered in the drawing only.

**The quick slice (12-09, branch `quick`):** (1) **The growth table builds in 0.40 s, was 0.97 s** (release native, median of 5 processes; debug 0.46 s, was 1.14 s; wasm32 under node 22, 0.43 s, was 1.23 s, a cdylib of `sim` timing `growth::table()` in a fresh instance, median of 5). Where it went: `Site` took 2.9 us a point for 260k points -- the walking-line bands' wandering noise worked out for every point however far from the band (now skipped by a squared-distance test that cannot change the answer, `growth::within`), the slope's four land samples worked out for every kind (now when asked, `Site::slope`), each rock's outline walked for a point nowhere near it (a box first, `rock_boxes`) -- and `relax` (HashMap and a sorted Vec a question, now a dense grid counted into place, and a square test before the square root). `tests/underfall_table.rs` pins an FNV-1a hash of every field of every entry in order (24064 entries) and of `solids()`, taken on the old code: unchanged. (2) **The patch** was the way down's own mesh hung from a sliver: five of the six rocks' carriers (the last slice) were under 0.8 m across, so `holds_the_camera` was false and the mesh was drawn in the window paint, cut along the eye-to-fighter line, with its ghost on the far end of the rock; a low camera cut a six-metre hole in the third terrace's top and the land eight metres down showed through (a magenta top and a red land showed it). `ledge::pieces` now hangs each rock from its broadest slice that holds the camera; `tests/underfall_rocks.rs` (`every_rock_is_drawn_from_a_box_that_holds_the_camera`). `lip/built/quick_lowest_terrace.png` is the same shot, patch gone. (3) **The chimney and the spill are rock** (`underfall/crag.rs`, `tests/underfall_crag.rs`): see the Look note below. Kept: the chimney climb for every mover and its control, the catch property, the lens, `forms::the_lids_mouths_are_the_falls`. Step cost unchanged (alternating runs, best of 3: Lip 27.0/15.2 us with/without the herd, was 28.9/15.7; cover 27.4/14.7, was 27.9/15.4). Pictures: `lip/built/quick_first.png`, `quick_lowest_terrace.png`.

## Needs from other seats

- **Rig (12-12): one binary per slot per session.** `rig/play-mcp.py` launches the game once per server process from `PLAY_BIN` (set at session start) and keeps it; `start` resets the world but not the binary. So the three slots all play whatever `target/release/play` was at their first call, and a tester cannot be given a different build or a different mix of lures. Round 1 therefore plays ONE merged build of all ideators' lures, with testers varied by class. To test different mixes across builds, the rig would need a per-slot binary (e.g. `PLAY_BIN_<N>` read per `start`, or a restart of the game process when the binary on disk changes) or a sim-side mix switch in `start`.

- **Look lead (the chimney's wall and the spill's rib, 12-09, branch `quick`):** both are now outlines, `sim::underfall::crag::CRAGS` (`Crag`: `outline` in centimetres at the foot, `bottom`/`top` in metres, `lean` and `ends` in centimetres: `crag::section(c, y)` is the polygon at any height, the far side leaned toward the face and each end drawn in as it rises, never out), tiled to collision by `crag::slices` (`layout::walls` and `parts`). They are still drawn as `form_of` draws any Rock box, **one masonry box per slice** (about 50 for the chimney, 30 for the rib), because `forms/mod.rs` is yours. To draw them as rock: take `crag::section` at the foot and at the crown (two polygons, same vertex count) and loft between them as `forms/ledge.rs` hangs a face from `ROCKS` (strata, bulge in, never out), hang the mesh from one slice (as `ledge::pieces` picks a carrier: the broadest that `holds_the_camera`) and leave the other slices unseen (`parts`' `unseen` range). The chimney's front (z 29, the side a climber kicks off) must stay plumb and plane: 25 cm more gap fails the Champion's kick (`tests/underfall.rs`), so do not bulge it out; relief and lean are on the back and the ends, which is the side seen from the terraces.
- **Look lead (windowed paint on rocks):** `arenas::solid_mesh` and `stream.rs` draw every box that does not `holds_the_camera` in the window paint (`window.rs`: a cone cut along the eye-to-fighter line, 3 m across at the fighter), with the ghost's footprint the *carrier box's*. A rock hung from a sliver is cut with a hole the ghost never fills (the straight-edged green patch in `serves_lowest_terrace.png`); fixed for the way down by choosing a carrier that holds the camera (`ledge::pieces`, `tests/underfall_rocks.rs`). Any other mesh hung from one box of a bigger thing (the lid is one: its carrier is a box 1490 m broad, fine) wants the same, or a ghost footprint of the whole mesh.
- **Look lead (shore cover, 12-08):** the leaning slabs (`cover.rs` `Lean`: three turned rock steps a side) are drawn by the generic dry-stone form, blue pillows; they want a slab: thin, flat-faced, a tilt (a stair's steps could be one mesh read from the table). Logs (`Log`: turned wood) come out as the generic log, blue-grey; driftwood wants grey, barkless, a snapped end, roots. The reed head is five crossed blades; a bed wants leaf clumps (`forms/shore.rs` `reed`). Boulders (`forms/shore.rs` `boulder`) are faceted and stack in plates; cobble and mud under the cover is not drawn. (The way down's landing, pillars, footing and aprons are rock by outline data now, `forms/ledge.rs`, drawn in the Lip's palette: yours to judge lit.) The `forms.rs` edit here is one line (`pub mod shore;`), the `arenas/mod.rs` edit two special cases (a small Rock round solid on the Underfall is a boulder layer, a thin Grass box a reed stalk), and the `forms/bluff.rs` edit the Lip's edge only.
- **Look lead (far basin wall, 12-08):** the far wall behind the stems is a flat white haze band with a dead-straight top and foot (`lip/built/rent_after.png`, behind the fall); it needs a torn, layered skyline and its own colour against the haze, the way the lid's face has strata. Not touched here.
- **Creature lead (start dense, 12-08):** `HERD_HOME` is now **map (0, 125)** (was (0, 352)): `sim::underfall::HERD_HOME`, used by `stock`. The herd's room is the near-shallows bowl, knee deep (0.7 m), about x -30..30 by z 100..160 (48 x 40 m round home, open water, no solid in it); dry bank behind it from z 100 back to the foot, with cover (rock outcrops x -13..-2 and 10..23, reed stalks x -31..-16) at z 89-99, 26-37 m from home, outside the room. **The hunter's take should happen in the shallows round (0, 125)**: 101 m and 24 degrees below from the Lip's spawn (reads as animals, not specks), 77-93 m from the landing and the first ledge, ~25 m from the cover. The stampede along the near shore runs z 100..160 with the bank to the east (x 30..) and west; deep water starts z ~395. Nothing else in sim refers to 352 now (tests use `HERD_HOME`).

- **Rig:** `blind-playtester` cannot be spawned from the Underfall session: its tool `mcp__play__command` is not recognised (the inline server in `.claude/agents/` did not load). `target/release/play` is built.
- **Look lead:** the basin below the horizon is white haze in the real first frame with or without the new sun (`slice_first.png`, `slice_both.png`); r4_first (before the growth pass) showed the lake. The lake, the lit pool and the herd must read from the Lip.
- **Picture/HUD:** a red bar with a black underline spans the middle of the `--underfall` first frame at the horizon (x 254..1026, y 495..515 at 1280x760). What is it? It hides the shore.
- **Play tool:** observation lists the herd at a constant `d181.0` when it is ~330 m off (a range cap?).

- **Look lead:** the Underfall's sun is now behind the Lip (`game::arenas::sun`, your file -- moved for the rent's light, see above). With it the basin reads as white haze in the first frame (`lip/built/sun_behind.png`). Is that the haze/shaft gains, or the sun's glow in front of the eye? Keep any sun whose z is below -0.88 per unit of height, or the light leaves the water.
- Engine: the start camera should face the spawn mark's facing.
- Picture lead: the Lip's far view (Shelf, fall, Strider, funnel) per the target view.
- Creature lead: walk the ledge hunter against the chimney and the spur when it
  exists; the three small fixes (hunter vs alert herd, "loud move", startle bolt warning).
- Coordinator: Funnel numbers for the Picture lead; sign-off on an irregular shade -- owed, below.

- 12-12, lures C built (branch `lures-c` a75ae4e, local): cairn line, pale snag, stem stair, the jam; 141 solids, 6.8 KB map data; blind walks pending, to run on the merged build with A and B. Its finding passed to `untrap`: the 30 m pool (z 650-800) catches `goto` at about (10,645).
- 12-12, lures A built (branch `lures-a` 1826681, local): shelf stair, the throat (updraft), the bucket (drift at the fall), cairn road; 127 boxes, 1 drift, 1 vent; step cost +0.2 µs (noise); sim 1840/0, game, play, versus-check PASS. Clashes to settle at merge: A3 bucket (7,569) and C4 jam (2,566) stand in the same spot before the fall; A4 and C1 are both cairn lines.
- 12-12, A (nothing traps) merged b6d0df6 and OFFERED. The owner's treed basin is the plunge pool under the great fall (0,730), floor y -30, a 27 m bank of 1.3-1.6 slope all round. Fixed by one path `Way` cut into the north bank (34,600)->(9,667), slope 0.3-0.7. `tests/no_traps.rs`: flood from spawn on a 2 m lattice with each mover's real walk and jumps, reverse search to the herd's water; before 7.3k trapped cells for all five movers, after none. Real sim: 10/20 pool escapes before, 20/20 after (24-42 s typical). Engine item: `Terrain::downhill` judges steepness per axis, so diagonal ground climbs at about 1.4x the limit. Possible pocket behind the Lip's back wall (x 23..47, z -81..-71), not confirmed.
- 12-12, lures A+B+C merged 400b363 (C4 jam cut before testing: same spot as A3). no_traps and full sim pass on the merged map; target/release/play rebuilt 21:08. Blind testers started on it: slot 1 champion, slot 2 bloodmage, slot 3 dualmage.
- 12-12, blind round on 400b363: three testers (champion, bloodmage, dualmage) all chased the brackenmaw from frame 0, played 25-50 s and never looked at a lure. No lure evidence. BLOCKED, asked the coordinator: (a) a walk-only start without the predator (rig), (b) longer runs, (c) offer without evidence. Rig bug: audit-transcript.py voids every run on the literal `mcp__playN__command`. Blood mage frozen at (-8.6,95.8) for about 300 frames; worker `stuck` reproducing.
- 12-12, the rig's walk start, lure lines and relaunching slot server merged (bfbc084). Coordinator chose a runner session: `Underfall playtest runner` (session_018Vt8YwBYtxQCPTkqZTudik, Sonnet) runs round 1, six blind runs (hunted and walk x champion, bloodmage, dualmage). It writes walk-reports to docs/world/lures-round1/ and one evidence table per lure in lures.md, then idles for later rounds.
- 12-12, the Blood mage "freeze" fixed (merged d47c034): it was hanging from the top of a reed stalk (a 0.3 m Grass box from cover.rs's reed beds), which has no room on top, so W never climbs and only crouch or pulling away lets go. Reed stalks no longer have collision. New `no_traps::no_solid_on_the_underfall_is_a_post_a_body_can_hang_from` (Grass under 4 m, thinner than a body) and `play/tests/stuck.rs` replays the blind walk. For Look: the two reed beds may no longer be drawn, since they were drawn from their boxes. For the rig: the `stuck` wake could say that crouch or S lets go of a hang. Open: about 116 thin wooden posts (y 2-6) and rock stair risers pass the same post test on Wood and Rock -- not looked at.
- 12-12, round 1 evidence in (runner 2, 4db1b21; 6/6 audits pass). No lure reached by anyone. All six went to the brackenmaw first, on both starts. Seen: B1, B2.foot/top and B3 in all six; C1's first shard in five; A3 once. Never seen: A1, A2, A4, C2, C3. Lead cuts these five (worker `cut1`); A3, B1-B3 and C1 go on to round 2. Rig faults sent: the lure lines leak into the tester's replies (testers quote "lure cues B1"), so the round is not blind; the 10-minute minimum is not obeyed (53 s and 61 s, stopped by choice); walk-report breaks on class names with a space. Also two Dual mages died of a steady -1 hp drain: `cut1` is finding the cause.
- 12-12, cut merged (e3397de): A1, A2 (and its vent), A4, C2 and C3 deleted, 162 boxes and 7.8 KB; standing: A3, B1, B2, B3, C1. The Dual mage's "-1 hp drain" is her own bar-imbalance burn (dual.rs `step`; nothing decays the bars), not the Underfall. For her kit owner: docs/design/dual-mage.md line 46 ("nothing burns her") contradicts line 100 and the code; the play tool shows no status for the burn. Run 3's "stuck off the herd" was the play tool's own stall detector, not ground; not reproduced. The rig's leak, minimum and class-name fixes are merged. Round 2: `Underfall playtest runner 3` (session_018Vt8Z1Zphv4tKZQ9WHxKhd), six runs with resumes.
- 12-12, round 2 evidence in (runner 4, a87161e; 6/6 audits; five runs of about 10 min, one death at 0:57). On A3, B1-B3 and C1: seen widely, reached only on the way (B3 x2, B2.foot x1, C1 shard x1), never approached by choice, never named in a report. All twelve runs went to the brackenmaw first. Reported to the coordinator: nothing to offer; proposed cutting all five and a fresh ideator round briefed with this evidence (near the Lip, competing with the hunter, readable in the obs). Checking: run 4 ended "stuck" in the plunge pool (-76,672) from f17360; the runner is extracting the log.
- 12-12, coordinator: cut all ten round-1 lures (worker `cut2`); round 2 ideators started at once, briefed with the new "Round 2" section of lures-brief.md (near, readable in the obs, at least two ideas on the columns and the great fall): `lures2-a` the columns, `lures2-b` the great fall, `lures2-c` near and barren. No blind trials until the rig lead says the testers are calibrated against the owner. Side fixes offered on their own: the reed-stalk hang (d47c034); the plunge pool's banks (worker `pool`) to follow.
- For the coordinator to carry: the Dual mage doc, docs/design/dual-mage.md, says at line 46 "nothing burns her", but line 100 and the code (dual.rs `step`, bar-imbalance burn of about 1 hp/s just past the band, never decaying) say she burns. Testers die of it without knowing; the play tool shows no status for it.
- 12-15, resumed after the 12-12 usage-limit stop. The cut is real on claude/world-underfall (f2daaf8): lures_a/b/c are deleted, 373 boxes and 2 drifts; the empty cue table `sim::underfall::lures::cues()` is agreed with the rig lead; shore tests are updated for reeds with no collision. Two workers at most: `pool` is resumed (broad banks plus the 8-bearings test), and so is ideator `lures2-a` (the columns). The `lures2-b` (the great fall: the Draught, the Terraces) and `lures2-c` (broken column, fin and court, gate in the lake) ideators committed before the stop (a9992c4, 80fcc2b); their reports are not in yet, and they are parked. The clean head is offered when `pool` lands.
- 12-15, round 2 columns ideator done (`lures2-a` 01f41b1f, local, parked):
  - A2-1, the banded column: a new 135 m stem at (-100,240) with a spiral of 40 brackets up to a gallery 110 m up.
  - A2-2, the toed tower: 55 m, at (80,250), with a flue updraft to its gallery and ledges back down.
  - Each is about 193 m from the foot of the way down, because the basin's sides are too steep for a stem.
  - The obs cannot name either from afar (`eye` can) and has no line for vents. A rig need if they're to be readable.
  - No_traps was not run on the final geometry; that's for the merge.
  The fall ideator (`lures2-b`) is resumed to finish and report.
- 12-15, the rig's calibration 2 (picture and scene words, 6 blind testers): 5 of 6 wanted the waterfall (one swam to it and was "blocked by a wall of water"). 6 of 6 wanted to go UP -- the cliffs, the starting ledge, the roof hole -- and every one was stopped by a cliff it could not climb. 0 of 6 wanted the columns ("a forest of pillars", walked past). About 30,000 frames of empty walking after the fight. Partial pass; the coordinator decides. For the Underfall: a way back UP the cliffs to the Lip and above it is the strongest want seen so far. Today the Lip is one-way (the chimney is a wall-jump). Passed to the fall ideator.
- 12-15, round 2 fall ideator done (`lures2-b` 97068c4d, local, parked):
  - WB1, the Draught: an updraft beside the fall's east flank lifts you to a 51 m rock crown, with five 9 m ledges back down.
  - WB2, the Terraces: eleven pale drums on the west flank up to a basin 27 m up.
  - Both are reached from the lake bed, 16-30 m off the sheet, and each is in sight of the other.
  - About 470 boxes (22.5 KB) and 1 vent: heavy, to be trimmed if either survives.
  - Neither reads from the Lip (550 m) or in the obs.
  - Gates pass on the merged tree (no_traps included); the full sim, game, play and versus-check were not run.
  Near ideator (`lures2-c`) resumed to finish and report.
- 12-15, coordinator: with f2daaf8 in, `take.rs::a_long_stalk_is_creeps_with_still_gaps_between_them` fails ("stalking it stands 1.80 m tall" on the Brackenmaw's second stalk, line about 630); the line does not fail. My offers ran a chosen list, not the whole suite. From here every offer runs `cargo test --release -p sim` whole. The `pool` worker bisects it after the banks (reeds c6463df, untrap 7655e43, the cut, the banks), and either fixes it in our data or writes a repro for the creature lead. The assertion is not loosened.
- 12-15, the owner: two workers for the WHOLE fleet. Until the coordinator says the engine lead has offered, the Underfall runs one worker: `pool`, which does the take.rs failure first, then the banks. The near ideator (`lures2-c`, 80fcc2b plus uncommitted work in /home/user/wt-lures2-c) is stopped and parked. When trials run: at most two live agents (the runner counts), half the walks on Haiku testers and half on Sonnet, with the table split by model.
- **The plunge pool's banks (branch `pool`, 12-15):** nine slumped banks (`layout::slump`, path-kind ways, each 50-70 m across, 0.4-0.6 on the line) and the old north chute widened to 30 m; a walk straight at a compass bearing leaves the pool for at least 7 of 8 bearings from every start (`no_traps.rs` `a_player_who_walks_out_of_the_pool_in_any_direction_gets_out`; it was 1-3 of 8). Measured ALONG the slope (gradient vector, 2 m central difference, rays every 5 degrees from the pool's middle, r 60-150): 47 of 72 bearings run no steeper than 1.04 (the 1:1 fill sides of the slumps are the steepest part of a break; the middles are 0.6-0.65); the 25 between are the old wall, 1.07-1.9 (worst 1.92 at (106,778)). The north-east stretch the engine lead named (x 55..90, z 634..670) is now 0.55 at most. `no_traps` passes with `SlopeRound` on (tested on a scratch merge of world-engine fe4973f4) and off; SlopeRound can be turned on once this is in.
- 12-15, pool banks merged (`pool`, 1be4c34e plus picture bd1364c7):
  - Nine slumped breaks, each 50-70 m across, round the plunge pool at 0.4-0.6 along the slope; the north chute is widened.
  - Along-slope, 47 of 72 rim bearings have a break at 1.04 or less. The engine's NE stretch is now at most 0.55.
  - New test `a_player_who_walks_out_of_the_pool_in_any_direction_gets_out`: before, 1-3 of 8 bearings; after, 7-8 of 8 from every start, for every mover.
  - no_traps passes with SlopeRound on (a scratch merge of world-engine fe4973f4) and off.
  - Growth table re-pinned (23968 entries).
  - The whole `cargo test --release -p sim` passes except one test.
- REPRO FOR THE CREATURE LEAD: `take.rs::a_long_stalk_is_creeps_with_still_gaps_between_them` fails. It is bisected to c6463df (reed stalks lose collision).
  - With the stalks gone, the stalking Brackenmaw's route changes. At stalk frame 518 it walks into the player's west-heap cover boulder (cover.rs `Prop::Boulder{x:-1500, z:9820, r:165, h:150}`, about (-14.8,98.2)).
  - It stops, and is carried 4 frames up the boulder's stacked round pieces, from (-13.1,96.8) to (-15.7,100.2), posed 1.78-1.80 m tall. A player sees the hunter pop up.
  - This is a real fault exposed, not a test window. Not fixed here: the stalk path should not mount cover (creature), and moving the boulder would change the player's cover.
  - The assertion is not loosened.
- 12-15, coordinator: the head 9b28f7a1 is held until the creature lead fixes the stalk (a stalking hunter never mounts cover) on top of it and offers one head. My worker slot went to the creature lead. No worker, runner or tester until a slot is freed. Next when freed: round 2 trials on the parked builds (lures2-a columns, lures2-b fall, lures2-c near), mixed, both starts, half Haiku and half Sonnet testers, at most two live agents.
- 12-15, the owner's opening (the caravan) and rulings, from world-engagement.md §2g on the line (merged at 3b72b11e). The ideator brief is rewritten as "Round 3" in the owner's words, with a question list for the caravan start (wreck, pass, waking, morph, the one way ahead, the monster, the first mid-sized goal). In lures.md, the round-2 builds are ruled: the Draught, the tower and the bracket spiral are dead; the Terraces and the stems are raw material; C22 and C23 are unjudged. No slot is held. First slot: ideators on the caravan start and the fall's jump course. Trials wait on the rig's movement pass.
- 12-15, more from the owner (§2g end), folded into the round 3 brief in their words: the columns are trees whose top branches canopy the Underfall or punch up as smaller trees; crystals grow irregularly from the ceiling for light, with leafy growth clustering under them, stalactite style; this is a direct extension of what's built (the terraces become the pass's rubble, with the caravan's wreck and dead on it); and an opening cutscene ends where the player comes to. Caravan questions answered by this are struck.
- NEEDS (for the coordinator, owner, creature and engine leads; not designed here). A build of the wreck would need:
  - things that exist in the world to be picked up: armour, basic weapons, and the morph (the morph is in the wreckage);
  - a place for them to go when picked up: the fighter's carried state, in the snapshot (engine);
  - a way for a pick-up to change the fighter (what armour and a weapon do);
  - something that shows and names them, to a player and to the play tool's obs;
  - for "acquire ... to help survive", whatever the survival subsystem turns out to be ("unclear yet");
  - for the cutscene, the point and facing where the player comes to, given by each build.
- 12-16, the owner's revision folded into the round 3 brief, in their words: the Underfall is a pit you fell into through a second hole; the waterfall's hole is a creek's widened leak, with stalagmites; the hollow is the old tunnels, with a caved-in narrow part left for later; the objective is to get up, by the fall, in 10-15 minutes naive; a pillar near the start, off the straight path; blind cave dwellers are the creature lead's.
- For the coordinator, (1) the built Underfall against a pit:
  - Contradicts, or needs reading anew:
    - The Lip is a high natural shelf you spawn on and walk off. In a pit you fell in, so you come to where you landed, on the debris.
    - The rent's open sky and the lit meadow: does the pit have an open top, or a roof (the lid, its underside at 135) with holes? Today it is both.
    - The lid and its stems as the hollow's roof: "surface collapsed" says open, "the pillars would be part of giant trees up top" says a roof you rise through.
    - The far plain out past 1 km, and the growth to 890 m: a pit you leave in 10-15 minutes has an end; there is no tunnel mouth or cave-in today.
    - There are no stalagmites at the fall.
    - The chimney's wall-jump back up to the Lip contradicts nothing ("no path up" is to the surface) but means something new.
    - The herd and the hunter live in the open light today, not as cave dwellers.
  - Stays as it is: the fall itself, the lake, the plunge pool and its new banks, the terraces (now the debris), the herd's water and the cover, the den, the growth table (its habitat rule takes the crystals' clustering), no_traps, and the catch.
- (2) Time today, from the spawn on the Lip to the great fall's foot (0,583), for a mover at walk speed 7 m/s:
  - The way down is about 90 m of path with free drops.
  - The floor from its foot (-8,100) to (0,583) is about 485 m.
  - Total about 575 m: roughly 1.5 to 2 minutes of plain walking.
  - This is ARITHMETIC, not a timed walk: the lake bed and water may be slower, and the hunter is not counted.
  - So 10-15 minutes is about 5 to 10 times what stands between you and the fall today.
- 12-16, the owner: a roofed pit with two holes; the waterfall is the objective; many interesting paths to it; density over size (cut empty space behind the fall); teeming, with a question why; the Novice plays the opening. The round 3 brief is rewritten so ideators compete on paths to the fall, on teeming and its question, and on where the walls close in behind the fall.
- CONFLICT raised with the coordinator: every Underfall traversal test (no_traps, the pool's 8-bearings test, catch, the descent, the lures' climbs) is sized to `sim::class::MOVERS`. The Novice does not exist in sim yet. The way down, the pool's banks and any jump course need the Novice's walk and jump to be sized against, and the tests need it among their walkers.
- 12-16, round 3 started (one worker slot). The Novice's first numbers, from the Systems lead: walk 7 m/s, held jump about 4.0 m, one dodge of 3.5 m. Everything the Novice must cross is sized to these. Evidence (docs/world/systems/walks-01.md on claude/world-systems): in 3 of 4 blind Novice walks, the Novice was pinned under 6-9 m walls and could not get back up to the wreck. Worker `lures3`: ideas in volume, then the cheapest build of several stops together.

## 12-16 — share raised to 2 Sonnet + 2 Haiku

Coordinator: my share is now at most 2 Sonnet and 2 Haiku at once. Running: the round 3 Sonnet builder (`lures3`) and a Haiku ideator (`lures3-h1`, ideas only, at least 20, to docs/world/lures3-ideas-h1.md). Trials will split walks Haiku (newcomer check) / Sonnet (does the stop work), reported per model.

## 12-16 — Novice traps

Systems' 8 blind Novice walks: deaths trace to wall pockets and 6-9 m drops a plain jump can't climb back (ours). A wagon cue led 3 of 3 walkers to the loot. Sonnet worker `novtraps` extends no_traps with a Novice placeholder table (4.0 m jump, 3.5 m dodge); if the pit fails it, the pockets are listed in docs/world/novice-traps.md rather than the test loosened. Running: `lures3` (Sonnet), `novtraps` (Sonnet). Haiku ideas merged (0601aaae).

## 12-16 — round 3 build merged (ba918899)

`lures3` (9a5230ef) merged: six stops in `underfall/lures3_a.rs`, 162 boxes (7.8 KB), no drift, nothing in the snapshot. Root stair (-70,205), hulk (-37,88), echo ring (30,290), drip garden (-50,540), plug (-154,252), gouge (-98,272). Cues L3-1..6 added. 16 ideas in docs/world/lures3-ideas.md, 22 more in lures3-ideas-h1.md. Worker's whole sim suite: 1859 passed, 0 failed. Sized against the Champion's held jump (3.97 m) with no dodge, every step at most 3 m.

Honest reading of the pictures (docs/world/lures3/): the stops read poorly from a distance. The ring reads only from about 55 m, the plug is hidden behind the shore trees, and lumps draw as blocks. The "plain" is knee-deep water. Good enough for a cheap blind trial, and not an offer.

Found for others:
- Look: `game::stream` panics (clamp min>max) on any box thinner than about 0.24 m. Lumps need outline drawing like ledge.rs.
- Creature and Systems needs are listed in lures3-ideas.md.

Next: wait for `novtraps`, then run blind trials (Haiku for the newcomer check, Sonnet for whether the stops work).

## 12-16 — Novice traps: merged; the real gap is the way back

`novtraps` (0cf64b72) merged: `nothing_traps_the_novice` passes with 0 pockets, with "4.0 m" read as length (rise 1.71 m). It cannot see the Systems walkers' deaths, because those were one-way drops. They fell off the 9 m terraces and could not get back up to the wagon and loot (walks-01/02 on claude/world-systems). Our tests only prove the way down to the herd's water; "the way back to the start exists" is untested. Sonnet worker `novback` adds that test under both readings of 4.0 m (length and height) and lists the one-way drops in docs/world/novice-one-way.md, without changing the level. QUESTION for the coordinator/Systems: is the Novice's 4.0 m the held jump's height or its length?

Answer (Systems lead, 12-16): the Novice's 4.0 m is its HEIGHT. About 54 frames in the air, 6.4 m long running from a walk. Walk 7.0 m/s. One dodge of 3.7 m in 27 frames (6 to start, then 21). It is the Champion's body. `novback` was told to gate on the height reading and to update the placeholder to match.

## 12-16 — no way back up the Lip; debris stairs started

`novback` merged (decf2866). Using the Novice's height reading, 260,918 of 264,777 reachable nodes (98.5%) cannot get back to the spawn. The cause is the Lip's five 9 m terraces: the only climb is the chimney's wall-jump. The hulk stop is fine (0 stranded). The test is #[ignore] until fixed, with the drops listed in docs/world/novice-one-way.md. The jump measurement in no_traps is fixed: it had been clipped to 2.83 m by the proving ground's walls, and the Champion's full hold now measures 6.30 m long and 3.97 m high. Decision (mine, from the owner's "terraces are the fall's debris" and "the way back exists"): rubble stairs up the terraces in at least two places, rises of 3 m or less, then un-ignore the test. The Sonnet worker `debris` is running.

## 12-16 — debris stairs merged (a6d89a9d); round 3 trials started

`debris` (6c934da4) merged. Two columns of rubble flights up all four 9 m faces at x -21 (ending under the spawn) and x 79. Rises are 2.25 m or less, with no gaps, in 88 boxes (underfall/debris.rs; tests/debris.rs). `the_novice_can_get_back_to_where_it_came_to` is un-ignored and passes: 0 of 264,844 nodes are stranded from the spawn or the hulk. Whole sim suite: 1863 passed, 0 failed. The camcheck route passes. One narrow exemption in our own `underfall_rocks.rs` sky test skips heap footprints. Pictures are in docs/world/lip/built/debris_*.png. Honest read: the flights are clearly climbable but read as built steps, not fallen rock. NEED (Look): a rubble-heap form for these boxes; DryStone is refused because a terrace "hangs" over the land's y 0.

Trials: runner 4 (session_018Vt8YzQdY3fACiSeSZbED3), pinned to a6d89a9d, runs four walks. `underfall` and `underfall_walk`, Champion standing in for the Novice, one Haiku and one Sonnet tester on each, at most two live. Results go to docs/world/lures3-trials.md on `trials3`.

12-16: Systems lays the wreck's eight pieces at the start (`Travel::NOVICE`, `salvage::WRECK`), currently at about (-30, 2), behind the spawn. Agreed: the place owns where they lie. When the wreck is final, the Underfall gives them a table of spots for salvage::WRECK to read. The trial runner pushes its results to claude/world-underfall (its rules forbid a new branch).

## 12-16 — round 3 trials: 0 of 24 chosen; five stops cut

Trials (docs/world/lures3-trials.md, a6d89a9d; 2 Haiku and 2 Sonnet, Champion standing in for the Novice). No deaths and no permanent stranding: two testers went into the low water and came out. All six cues were seen by all four testers, but no stop was chosen. The one "reached" (the hulk's roof, H-hunt) happened mid-fight. All four went for the Brackenmaw first. None set out for the waterfall by name. The closest was Haiku H-hunt, 14 m from its foot while following the herd. What they wanted next, all four: a way UP the cliffs, the Brackenmaw's den, a heal, something to do after the kill. Every one of the four said each of these.

By model:
- Haiku: 2 of 2 got within 74 m of the fall.
- Sonnet: 0 of 2 got nearer than 146 m; they roamed far, out to 1332 m.

Decision: cut the root stair, ring, drip garden, plug and gouge (deleted). Keep the hulk as the wreck, where Systems' pieces will lie (`PIECES` table). Sonnet worker `cut3` is running.

Reading for round 4: a stop can't compete with a visible creature, and it can't be found if it doesn't read. Their asks point at the objective itself: up, the den, recovery.

Rig note for the rig lead: the hunted Haiku tester sent `save` with the runner's scratchpad path, so the path leaked into its context.

Coordinator (12-16), on round 4:
(1) The finding that matters most is that nobody went to the fall. Is it the place or the testers? Get a tester's-eye picture of the fall from the start. A Haiku worker (`fallpic`) is taking those pictures.
(2) Fights finding the player fits the owner's plan. Kill drops and healing belong to Systems.
(3) A way up and the den are ours: going up should be rewarded.
Offer the rubble stairs on their own once they're clean, after the whole sim suite runs, with pictures. Plan: run the whole suite once `cut3` lands, then offer.

Fall view (docs/world/fall-view/, 93a00777): the tester's first picture is 320×180, with the rig's creature labels printed over the fall, and it names no landmark. In the real game the fall is dead centre from the spawn (about 22% of the frame's height). Nothing beside it reads as a way up. Reported to the coordinator, with an ask that the rig label landmarks like creatures, or nothing.

## 12-16 — OFFER: the way back (rubble stairs) and the round 3 cut, head below

Whole `cargo test --release -p sim` on 1f404da4: 1859 passed, 0 failed, 6 ignored (log at target/suite-1f404da4.log).

| what | evidence |
| --- | --- |
| Rubble stairs up the Lip's four 9 m faces, at x -21 and x 79, rises of 2.25 m or less (debris.rs, 88 boxes) | `the_novice_can_get_back_to_where_it_came_to` passes: 0 of 264,844 nodes stranded, against 98.5% before. tests/debris.rs |
| Five round-3 stops cut, the hulk kept as `underfall::wreck`, plus a `PIECES` table for Systems | 148 boxes and about 7 KB deleted. tests/wreck.rs |
| `debris::heap` for Look's rubble form | tests/debris.rs |
| no_traps jump measurement un-clipped | Champion's full jump measures 6.30 m (it read 2.83 m before) |

Pictures: docs/world/lip/built/debris_*.png (they read as built steps; Look is drawing a rubble form) and docs/world/fall-view/.
Known: play's `goto::the_ground_ahead_is_told_in_words` fails here, because the stairs changed the start's readout. It is fixed on claude/world-rig 6afd8124 and arrives with the rig head.
Time: lead about 40 min. Workers about 6 h: debris 3.7 h, cut 0.8 h, novback 0.7 h, novtraps 0.5 h, pictures 0.5 h.

## 12-16 — THE ROOF first (owner)

Owner: "I still see the sky from the underfall." Orders (coordinator):
(1) The roof first, ahead of round 4: a roofed pit with two holes (the fall's, and the one over the wreck), daylight only down those, walls closing the pit behind the fall, and crystal clusters on the ceiling (we place them; Look draws them).
(2) Teeming by rule, like the great wood's generator.
(3) Offer 6e04b045 is next in the gate after Systems.
Running: Sonnet `roof` (find why the sky shows, close it cheaply, a crystals table, pictures from the start) and Haiku `teem` (research the wood's generator, then a plan in docs/world/teeming-by-rule.md).
NEED (Look): draw the crystals and their light from the `roof` worker's table once it lands.

## 2026-12-16 — the roof is in (b65c2007)

- Roof worker (Sonnet, about 3 h): `underfall/roof.rs` closes the sky except for two holes: the fall's (`rent::FALL_HOLE`) and the new hole over the spawn and the wreck. `underfall/crystals.rs` has 1265 clusters by rule; `tests/roof.rs`.
- Pictures: docs/world/roof/. No sky shows except through the holes. The pit is still bright, which is the Look lead's to dim (sent).
- The back wall is at z 1150, held there by the `no_traps` flood guard (200k cells, z 900). Nearer needs that guard and the wall changed together; this is open.
- Lines changed in others' tests, each forced by the roof: underfall.rs (the herd's room is now under `SHELF_TOP`), thread.rs (asks from y 100). Nothing loosened.
- Also: the lures play test fixed (e7cb22a8); frozen-after-waking fixed (dc3efb9f, the Systems lead's find).
- The whole workspace suite is running on b65c2007; the re-offer waits on it.

## 2026-12-16 — round 4 started (line 96759423; offer 775a9d3e merged)

Four workers, within 2 Sonnet + 2 Haiku:
- Sonnet `wall4` (/home/user/wt-wall4): the back wall nearer the fall's foot, with no_traps' flood guard changed together; pictures in docs/world/wall/.
- Sonnet `teem4` (/home/user/wt-teem4): teeming by rule. Bones round the carcass, leafy growth under the crystals, and one more drawn-only kind if cheap; table re-pinned; pictures in docs/world/teem/.
- Haiku ideators: stops placed by rule (docs/world/stops4-ideas-h.md); "up beside the fall", the cliffs and the den (docs/world/up4-ideas-h.md).
Next: pick from the ideas and build the stops and the way up with Sonnet once the wall or teem worker frees a slot.

### Round 4 pick (from stops4-ideas-h.md and up4-ideas-h.md)
Both lists point at the fall. Build next, as Sonnet slots free:
1. A way up beside the fall: shelves and stones in the spray at the fall's foot, placed by rule, densest at the fall, sized to the Novice. Ends at the den mouth in the wall beside the fall, about four ledges up.
2. Trees as columns with branch ledges, by rule (the owner's own idea).
3. Stepping stones across the lake toward the fall's foot, by rule.
Held: crystal density over the climbs (needs the teem worker's crystals reading first), the drag trail to the den, the hunter's perch (the creature lead's animal), the pillar near the start.

### Back wall merged (94ae2c0f)
- `wall4` (Sonnet, about 2.5 h): the wall is now at z 960, 90 m behind the pool's last walk-out and 377 m behind the fall's foot.
- The no_traps flood went from 214k to 152k nodes; the guard is now >130k, and it must reach z 940.
- The whole workspace suite: 2564 passed, 0 failed. Camcheck passed.
- Fault: the wall is plain boxes and reads as a dark backdrop.
- Next: `up4` (Sonnet, /home/user/wt-up4) is building the way up beside the fall, ending at the den mouth.

### Teeming merged (7c1778fc)
- `teem4` (Sonnet, about 3 h): by rule, 855 bones round the carcass and scattered elsewhere; 2858 ferns and more bushes under the crystals (`growth::glow`).
- No new solids. The table went from 23968 to 28158 entries and was re-pinned. Build time once: 517 ms before, 610-740 ms after.
- Whole suite on teem4: 2566 passed, 0 failed.
- Faults: bones draw as grey stone and ferns as sedge until Look adds the two variants (sent).
- Next: `trees4` (Sonnet, /home/user/wt-trees4) is making trees climbable columns.

### The way up beside the fall merged (afdb616c)
- `up4` (Sonnet, about 3.3 h): `underfall/spray.rs`.
  - Measured: there is no wall beside the fall. The fall comes through the lid's hole over a flat lake bed (y -3).
  - So it built a pale three-tier crag west of the fall (tops at 31, 57 and 83 m), four ledges to a porch 9.9 m up, a den mouth 18 m deep, and stones in the spray by rule.
  - tests/fall_way.rs: up and down for every mover. Whole suite 2571 passed, 0 failed. Camcheck passed.
- How it reads: from the wake spot it is the one pale shape beside the fall, a stepped mass. The ledges and the den don't read at 546 m.
- Lead's call: the stepped crag promises a climb to the top that the place doesn't keep. Next, `crag4` (Sonnet) makes every tier climbable, with the top a perch looking into the fall's hole.
- Faults for the Look lead: the crag is plain boxes; the den has no light (a warm glow would read at range); the foot of the climb is 3 m under the lake.

### The crag climbable to the top, merged (cb0e64fa)
- `crag4` (Sonnet, about 2 h): 23 ledges in switchbacks up the three tiers, with a cairn on each top. Every mover climbs up and back down.
- Whole suite 2577 passed, 0 failed. no_traps passes.
- Seen from the lake, the climb reads as stair-stepped pillars (docs/world/crag4/2).
- Open faults:
  1. camcheck up the crag FAILS the bar (6.6% cramped against 5%, 1.3% snapped against 1%): the camera cramps against the face when a fighter faces out. That's the engine lead's camera; reported to the coordinator.
  2. The picture from the top shows no hole. The worker is retaking it; whether the top really shows the way out is open.
  3. Falls over about 49 m kill (fall_free 9 m, 25 a metre, 1000 health), so a jump off the upper tiers to the lake floor is death, but not a strand.

### Trees as columns merged
- `trees4` (Sonnet, about 5 h): `underfall/columns.rs` reads growth's table and picks 8 trees by rule. 41 boxes: wooden boards spiralling up each trunk to a perch.
  - Two of the perches cross to the 9 m terrace. Six are views of the fall; the giant at (99,110) has a 14 m perch.
  - Every mover goes up and down. Suite 2572 passed, 0 failed. Camcheck passes up the giant.
  - The growth pin is unchanged.
- Our own tests/underfall.rs shore test now skips within 7 m of a column trunk, because the giant's boards are over its strip.
- Faults:
  - Nothing says "climb": from the wake spot and from the ground they read as ordinary trees.
  - The boards are plain dark boxes and clash with the drawn crowns.
  - The perches sit under the canopy.
  - For the Look lead: boards as limbs with a pale fungus or light mark, so the spiral reads from below.

- 12-17: whole workspace on 9fc3e036 (columns merged, conflict fixed): 2583 passed, 0 failed, 18 ignored; fmt and clippy clean. Waiting on the crag4 reshape (camcheck up the crag, the dive) before offering round 4.
- 12-17: crag4 reshape merged (eee7cd3e): a 46-step stair, camcheck up the crag 0.6% cramped / 0.7% snapped (was 6.6/1.3, FAIL); a rim with a gap on the top's lake edge; drops from the upper tiers land on lower shelves. Picture 4 retaken (the old one was the camera facing north): the fall rises into the lid, but the hole does not read as an opening (unlit). Whole suite running on the merge.
- 12-17: round 4 offered at 93f25b15 (suite 2583/0/18; one clippy warning in novice.rs, the Systems lead's, told them).
- 12-17: round 4 merged by the coordinator (line 12912d56, light step 2 merged here). Orders: (1) the crag rebuilt by rule as broken natural rock, several ways up, camcheck and dive shelves kept; (2) every round-4 picture retaken under cave light from --novice, subject visible; (3) tree columns say "climb" from the ground; then stops by rule. Workers: rock5 (Sonnet, crag), climb5 (Sonnet, columns + their pictures), shots5 (Haiku, wall/teem/den pictures).
- 12-17: disk full (161 MB) from old worker targets; removed 12 merged worktrees and their builds -> 40 GB free. Rule from now: a worker's target is deleted when its work merges. Back-wall picture retaken (docs/world/shots5/wall_1_back_wall.png).
- 12-17: climb5 merged (c91ec0fd): column boards and view perches under each crown (crown floor per habit), first board 1.7 m; the giant from the south shows the spiral (docs/world/trees5/). Faults: the wake spot still sees no column; crossings' boards hidden in conifer tiers; boards drawn as dark Deck boxes (asked Look).
- 12-17: crag rebuilt as broken rock merged (f3f413c5, 4064a840): strips, skirts, outcrops, slumps, nine heaps on three separate routes; camcheck all three pass (porch way 0.9% snapped, near the line); 5,655 dives, 0 into the lake, except a known hole: a north leap off the back edge kills (old crag had it too); back5 worker closing it by shape. 199 boxes. Faults: heaps draw as spires/columns, pictures murky, crag small and still tiered from the wake spot. Suite running on d824af0a.
- 12-17: back talus merged (075d938d): 7170 dives, 0 into the lake; a dive from the top onto rock still kills (fall rules unchanged). Our clippy warnings cleared (d46efb8b). Round 5 offered at 09841aeb: 2629 passed, 0 failed, 19 ignored.
- 12-17: round 5 merged (line acf6fdbb). HOLD, no workers (Creature and Look have the turns). Queued for when told: stops by rule; a tree column visible from the wake spot; the crag reading as a way up from the wake spot.
- 12-17: Look drew rubble, shelf-fungus boards, broad perch, ferns, bones (under review). Their ask, queued: spray heaps are 3.6 m boxes up to 34 m tall, so they read as chimneys; rebuild them as wide-footed slopes that step in as they rise.
- 12-17: round 6, our turn. Line b0fc15de merged (Look step 3 draws roof, walls, rubble, fungus, ferns, bones). Orders: crag as broken rock reading as a way up from the wake spot; heaps wide-footed and stepped; a column seen from the wake spot; stops by rule, dense first; performance; blind walks per model on what changes. Workers: crag6 (Sonnet, items 1-2), col6 (Sonnet, item 3), stops6 ideator (Haiku). Sharing 4 Sonnet/4 Haiku with the Creature lead.
- 12-17: stops R3/R7 (logs6, ea4cc970) CUT, not merged: no narrow channel exists for bridges (the land has none); the 10 sign stands are 1.2 m blocks that don't show in any picture. Kept branch wt/logs6 for its stops.rs scaffold. Next stops: one Sonnet on the dense rule (a stop every ~60 m on the way, kind by place: knoll lookout, crystal shelf, lee alcove, else cairn).
- 12-18: col6 (elder column for the wake view) CUT: terraces hide everything under ~95 m, the elder ended at the frame's edge, unreadable. The picture shows the route column (62,131) already reads from the wake spot under Look step 3 (docs/world/col6/).
- 12-18: crag6 merged (9a40f55b): heaps are nested ramps of wide short boxes, dressing broad stacked blocks; 194 boxes (was 234); three routes + den way; 7905 dives 0 in the lake; camcheck passes at landing stops (front 0.9/4.5, near the cramped line) but FAILS at mid-tread stops on two routes (front 1.5%, west 1.8% snapped). Honest read: from the shore it is now a ziggurat with rubble stairs: reads as a way up, not as natural rock. A natural silhouette likely needs raised land relief under the crag (ways only cut down today: engine ground, ask).
- 12-18: coordinator: do not accept the ziggurat; raise the land under the crag (a mound from the height function, boxes only for treads and broken blocks). Asked the engine lead for one ruling: a raise way in valley/land.rs, or a relief in underfall/layout.rs. If the ruling is slow, offer the rest of round 6 with the crag named as still wrong. Column cut accepted.
- 12-18: stops6 merged (be23ed39): 15 stops by one rule along the main way (every 40 m; kind by place: 2 lookout knolls, 4 crystal shelves, 1 notch, 8 cairn-shelves), 43 boxes; farthest point of the way from a stop 27.9 m; every mover up and down each. Faults: they read as built stacks; lake stops stand on square 3.3 m plinths (not natural); few lookouts (flat ground) and one notch; nothing on the middle terraces.
- 12-18: Mound kind merged (6c1b333f; valley/land.rs, Land::raised, smoothstep, slope 1.5h/r stated, index by radius, tests/mound.rs; cost noise: sample 162-166 ns, Lip advance 13-15 us); sent to the engine lead for review. The crag on it is NOT built: den can't go under a heightfield, flanks must stay <= ~2.4 for survivable landings, routes become 80-100 m spirals; two of three ways found. New Sonnet worker on it from the first's tools. Blind walks (Sonnet, Haiku): neither named the waterfall; neither noticed a stop; the Haiku tester saw the crag as 'a golden shrine with pillars' (docs/world/playtests/round6/).
- 12-18: round 6 (the rest) offered at bac7350b: 2787 passed, 0 failed, 27 ignored; versus-check PASS. Crag on raised land still in progress.
- 12-18: round 6 merged (line aadb32c8). Round 7 orders: (1) the fall is not a goal: competing cheap lures, built together, blind-walked per model, measure 'heads for the fall unprompted and says why'; (2) the crag on the mound, finished; nothing added to the ziggurat; (3) lake stops on natural rocks/shoals, stops as found places; (4) something on the middle terraces by rule. Workers: crag (Sonnet, running), stops7 (Sonnet, 3+4), two Haiku lure ideators (A: sight/light/build, B: the player's text).
- 12-18: coordinator ruling: a text walker may read what a human at that spot sees or hears, no more. So a GENERAL 'landmarks in view' line in play/observe.rs (aim::in_view from the walker's camera; never special to the fall), listed for the Rig lead to review. Roar by distance only if the game plays the fall's sound: it doesn't (no waterfall cue in crates/sound), so no roar text; the missing sound is a request for its owner. Compare lure arms against a no-lure walk with the same landmark line. Look not to be woken (I had asked; withdrew it); light down the hole goes in the offer for Look's turn. Workers: crag (Sonnet), stops7 (Sonnet), trail7 (Haiku: notch + cart's trail), marks7 (Haiku: landmark line).
- 12-18: Look (reply crossed my withdrawal) has light down the fall hole queued at the top of its next turn: a warm daylight shaft beside the sheet, spray lit, throat sky gain. Their one sim ask, ours to do: keep crystal clusters off the fall hole's rim (~25 m of FALL_HOLE's outline) so the daylight is the one warm bright thing there. Queued for the next free worker.
- 12-18: landmarks line merged (3c40d6e7, play/observe.rs, general, aim::in_view from the walker's eye; wake spot: 'landmarks: waterfall d570 ahead | tree d140 R38 | crag d600 R5 | ...'). For the Rig lead's review. Note: it reads spray.rs consts (CRAG_X, FACE_Z, tier_top), which the crag rebuild may change.
- 12-18: the crag on raised land merged (43a28797, 76b64ddb): four mounds (dome h/r .55 walkable, crag 1.26 wall, two shoulders .55), summit 79.5 m; three ways up (front 21, east 27, north 28 treads), 107 boxes (was 194); camcheck all pass at landing and mid-tread (front .3-.5/2.9); 20,760 dives, 0 die (least left: 1 hp, Blood mage off the north way: no margin); rim/door assert in Land::raised; relief_at == height on 100 points; costs: sample over the hill +10%, Lip advance +3% (unexplained). Growth on the hill +1066 plants, re-pinned; sedge seed 227. Faults: treads read as cut stairs/cards; den a grey gatehouse; wall smooth. Fixed play's landmark line (it read the removed tier consts) and cached its table.
- 12-18: crystals kept 25 m off the fall hole's outline (7ec77bb4; 1265 -> 1251 clusters), the Look lead's ask. Coordinator: the line_clear report is a possible determinism fault, the engine lead's next; push the smallest repro ASAP; name every 'ask each sight cold' workaround in the offer; offer at a natural stop (the engine lead needs the slot).
- 12-18: stops7 merged (40f54810): no boxes; boulders and turned slabs; lake stops on shoals of overlapping round rocks; a stop on every tread (4 terrace cairns); EDGE_ROOM 3.5 m from drops over 3 m (underfall_catch); 16 stops, 53 solids, farthest 29.9 m. Faults: one lookout left; the shelf slab still a turned box; the notch unpictured. Edited tests/pilot/mod.rs (round/turned tops read through the solid's own queries). Underfall tests pass on the merge with the hill.
- 12-18: round 7 offered at 4016a0de (checked on 2eed09f5: 2801 passed, 0 failed, 27 ignored; versus PASS). Lure walks: 0 of 4 headed for the fall (control and trail, Sonnet and Haiku). The landmarks line is gated off with pictures; the fall has no sound. Slot freed for the engine lead.
- 12-18: round 7 merged (line fad7d62b). HOLD: the Rig lead takes the slot (landmark gate, camera pitch on attack, kills announced), then Look (light down the hole, a fall sound). Do not start.

## Next order (round 8, when the coordinator gives the turn)
1. The fall as a goal, second round: being seen is not being wanted (0 of 4). The owner's hook is "what's up there / out there": lures give a REASON, not a pointer: something visibly at the fall's foot or up at its lip a newcomer would want (loot glint, a creature that keeps going there, the caravan's goods washed to the foot, a second survivor's sign, the only daylight). Test together with a control once the Rig lead's fixes are in. (Loot and creatures are other leads' ground: ask.)
2. The way up reads as a laid stair of even slabs: break it (uneven sizes, gaps, natural ledges).
3. The den as rock, not a gatehouse.
4. The 1-hp north-way dive: give it margin.
5. Explain the Lip's +3% advance cost or remove it.
6. The cold-sight pattern out of crates/sim/tests/underfall_trail.rs.
- 12-19: our turn, round 8 (replaces the order above). Half rate: the only lead working; 2 Sonnet + 2 Haiku max; small rounds. Line 0dae7ea2 merged. Order: (1) a one-page plan of sections under the owner's "up, and just out of reach" principle, with a measured test (Novice makes the first kind, fails the second, a mover makes the second); (2) the fall's jump course by rule (stalagmites and boulders at the foot, the Novice's reach ending partway with a reward, then roots and floating stones it cannot make, something visible at the lip); decide the mound's fate; (3) the wreck nearer the wake spot. Workers: plan8 (Sonnet), wreck8 (Sonnet).
- 12-19: plan merged (b27712be): docs/world/underfall-sections.md and tests/underfall_reach.rs. Measured: Novice lands 4.0 m up, caught 6.25; Dual mage's spring 9.25 caught. Gaps: Novice tier 3.0 x 4.5 m; out of reach 7.6 x 3.0 m (Novice fails, Dual mage's spring makes); absurd 14 m. Mound: reshape (keep dome, shoulders, den as the collapse's spoil heap; retire the crag and its tread-ways; the course replaces them). Lead decision: reshape. Course worker (Sonnet) started.

**2026-12-19, round 8: wreck merged.** The wagon lies on the landing at (-34, 34), 16 m from where you wake; the gear is in its lee; the four salves lie down the terraces, one on each, and the last by the cart's trail. The cage and its parts stay on the plain (the Systems lead's). Four play tests (Rig's) walked to the old site; their standing points were moved, with the same assertions, and they are listed for Rig's review. Found on the way, not fixed: from (-21, 40), one `take maul` (14 m) stops short and asks for a second take, which is what take_piece.rs says should not happen. The course worker is still building.

**2026-12-19, round 8 corrected (owner via coordinator).** The pit has one objective: cross it, climb the fall, get out. The Novice climbs one main line from the foot of the fall to the lip and out; "out of reach" is bonus branches off it, never a gate. The caravan fell in at the wake end; the mound by the fall is the fall's talus, not the collapse. Plan rewritten (docs/world/underfall-sections.md); the course worker redirected mid-build.

**2026-12-19, round 8, second correction (owner via coordinator).** Keep the spiral: the crag and its tread-ways stay, the mound is a stone-setting creature's (its den), a bonus lookout beside the fall; the wild course at the fall is the Novice's main line out. A few quiet signs of the same maker, if cheap. More land on the way to the fall (land bridges, a floating island, ledge overhangs, no wading) is round 9's first item: the course is not near done.

**2026-12-19, round 8, third note (owner via coordinator).** The spiral may move: it becomes the builder's own stop on the crossing, far from the fall, with the den (round 9, with the land). The mound by the fall becomes random rubble then. Standing principle: one interest per place; order against randomness, sparingly. This round the crag stays as it is in the tree (interim) and the worker builds only the course.

**2026-12-19, round 8: course merged** (000f3a6a, then the line, c8156be9). underfall/course.rs: a braided foot to a 24 m lookout, 78 hung stones winding to the lid and one hop out; every hop Novice tier; the Novice and every mover walk it foot to out. Three bonus branches (roots 7.6 m, floating stones with two bobbing light/dark drift pairs, absurd 14 m bare stones), each to a ledge with a crystal pair. 143 solids, 4 drifts; advance +11-14% at the foot (about 0.6% of the budget). Crag kept as is (interim). Full checks and blind walks (Sonnet, Haiku, slots 1-2) running.

**2026-12-19, round 8 checks on c8156be9 + fmt:** full release workspace 2930 passed, 0 failed, 34 ignored; versus-check PASS (timing OK); fmt clean; clippy: 0 warnings in our files. Blind walks: both head for the fall, neither climbs a stone (docs/world/playtests/round8/). Drawing cost at the wake spot, with and without the course: running.

**Drawing cost at the wake spot** (scripts/profile.sh, lavapipe, 60 s, `--novice`; the line with the course reverted vs the head): frame 395 -> 467 ms (+18%); vertices drawn: early prepass 835k -> 1150k (+38%), opaque 963k -> 1179k (+22%), transparent 152k -> 177k. The course's round stones are drawn at full detail from 550 m. Not yet performant: a want for Look (a far form for Round/Turned) or fewer, larger stones in the line. Course8's first-look picture predates the wreck move (it says 66 m); docs/world/wreck8/wake_first_look.png is the current first look.

**2026-12-19: round 8 offered** to the coordinator at 1df79e66 (course, wreck, plan; checks green; blind walks 0 of 2 climb; drawing +18% at the wake spot). Holding until told to go.

**2026-12-19, round 9 (go from the coordinator; line c4f3edb5 merged, 7a03d947).** Order: land on the way to the fall (bridges, a floating island, overhangs; the Novice's line dry); the course's first step low and plain from that land, no wading corridor, the foot's spires fewer and lower in front; the spiral and den to a crossing stop (one sign of intent); the fall mound to rubble; the course's drawing cost at the wake spot back within a few percent; the lookout pillar if cheap. Success: blind walkers step onto the course unprompted and climb. Workers (Sonnet): land9 (land, apron contract layout::APRON at about (3,540), spiral move, rubble) and course9 (first step from the apron, foot, fewer larger stones, cost A/B, pillar).

- 2026-12-20, round 9: course9 reported (wt/course9 bb0b95a9, not merged yet). First step 1.2 m over a provisional apron; foot 43→20 stones, 3 spires behind only, a test holds no wading lane; lookout pillar now three stacked cones drawn as it collides. Cost: round 8's +18% was a profile read before its counters settled (~3 min under lavapipe); at the plateau round 8 was +11.3% vertices, round 9 is +2.9% (stems over 12 m were the cost). Full suite and versus-check pass on its branch. Lookout sight test re-sampled (7/21 clear, was 3/7) -- flagged for the offer. Waiting on land9.
- 2026-12-20, round 9: land9 reported and both merged (ad948311). The course's apron now reads `layout::APRON`; the course's hop tests stand the walker on the apron's real ground (0.8 m at the climb's edge, not the dome's 1.25 m middle) and pass. Line merged (f6843d73). versus-check PASS. Full suite running; blind walks (Sonnet slot 1, Haiku slot 2) running. Wake-spot profile to run after the walks.
- 2026-12-20, round 9: blind walks 0 of 2 climbed -- both reached the foot wading the lake bed (`goto`'s straight line is wet), neither used the crossing (docs/world/playtests/round9). First full suite: 2937 passed, 2 failed, both ours from the merge (a chance row of three sedges; the growth table's pin) -- seed 229 and a re-pin. Suite, clippy and the wake-spot profile re-running.
- 2026-12-20, round 9 OFFERED at d7509d07+1: fmt clean; clippy 0 warnings in our files (46 elsewhere); versus-check PASS; full `cargo test --release --workspace` on the merge with the line: 2939 passed, 0 failed, 34 ignored. Wake-spot drawing cost settled: 1180k vertices vs 1139k before the course (+3.6%), 127.8 MB vs 125.7. Blind walks 0 of 2 climbed (both waded the bed to the foot). Holding.
- 2026-12-20: round 9 gated clean and merged whole (line e3ccb317). HOLDING: the Engine lead takes a short turn on water (deep water slows; the bed stops being a road). Round 10 follows it: the foot reads as a stair from west and south, then re-walk with water that resists. Lookout test at 7 of 21 accepted for now. Every worker brief from here says: never `pkill Xvfb`; kill only your own display by its pid.
- 2026-12-20, ROUND 10 started. Line merged (98bae1ea, Engine's water). Our walk tests pass under the new water. Two Sonnet workers: water10 (the land against water: dry ways knee-deep at most, climb-out onto the apron, a strand sweep of the lake, a way back up to the wreck's shelf, the y 9.5 hang, the approach picture with the rubble) and foot10 (the foot reads as a stair from west and south, sight tests, cost ≤ +5%). Blind walks after the merge.
- 2026-12-20, round 10: water10 and foot10 merged clean (no line changes since). Water: the ways are dry (0 cm), 0 stranded cells of 66,661 deep, 12/12 sectors climb onto the apron; a slab stair back up to the wreck's footing (scramble.rs); the y 9.5 hang was a ledge hold on our narrowing heap treads, fixed in data (326/15,832 hangs to 0); four write-ups for Engine in docs/world/water10. Foot: a west first step, first three steps boulders, spires 3 to 1, two sight tests; profile 1,178k (+3.4%). Full suite and blind walks running.
- 2026-12-20, round 10 OFFERED: fmt clean; clippy 0 in our files; versus-check PASS; full release workspace on the merge 2966 passed, 0 failed, 35 ignored; wake-spot profile settled at 1,178k vertices (+3.5% over 1,139k), 127.9 MB. Blind walks 0 of 2 climbed, neither on the apron: Sonnet went north up the west bank (the main way is 80-90 m east), swam to the foot and met a 6-7 m wall of boulders from the north-west; Haiku spent the walk trying to get back to the wreck, and goto never found the new stair 40 m off its line. Holding.
- 2026-12-20, ROUND 11 started (line 38ef063d merged). One aim: a walker who heads straight for the fall arrives dry at a first step it can see. Two Sonnet workers: line11 (dry land up the west bank under the walker's own line to the apron's west side; the rubble made a pile; the stair to the wreck beside the line a walker tries) and foot11 (step-out stones 0.2-0.8 m over the surface on every side of the foot, an every-15-degrees test, cost ≤ +5%). Walks after: three (two Sonnet, one Haiku).

- 2026-12-20, round 11: foot11 reported (wt/foot11 817b1501): 12 step-out plates 0.35-0.69 m over the water round the foot, two ramp boulders on the north-east, west braid stone lowered; every-15° test and real-body swims from N/W/NW green; profile +0.24% on round 10. Open: a NW swimmer walks 5-6 stones round to the ramp; plates read as lily pads. Waiting on line11 before merging.
- 2026-12-20, round 11: line11 and foot11 merged (71f1c99d). Full suite 2975 passed / 0 failed / 36 ignored; clippy nothing in ours; versus-check PASS. The "cone" in water10/3c is a Shelf stem 291 m off, not the rubble; the rubble is now lower lumps under 72 boulders. Profile and three blind walks (Sonnet slot 1, Haiku slot 2, Sonnet slot 3) running.
- 2026-12-20, round 11 walks: Sonnet 1 reached the apron dry via `goto 3 500` (first in four rounds), walked north off it into a channel between foot boulders; no stone. Haiku never left the wreck. Sonnet 3's `goto -10 500` from the terrace went 120 m west; swam past the plates. Profile 1,192k (+4.7%), 128.6 MB. Offered.
- 2026-12-20, round 11 merged whole by the coordinator (line 7572972a). Holding: the working slot is Look's. Round 12 is next after it: a first step in front of the gap between the foot boulders (or the gap closed), then three walks.
- 2026-12-21, round 12 started: merged the line 4b49f66f (Look's stones and light, the new intents rig with the skill knob). Two Sonnet workers: ease12 (which hops clumsy runs fall at, ease the main line until skill 50 mostly reaches the lookout, the whole line to the lid at 100/75/50, the first step where the eye goes from the apron) and sides12 (the eight 4.0-4.5 m branch steps, ways down from high branch stones, the spiral hill out of the first look's sightline).
- 2026-12-21, round 12: sides12 and ease12 merged (bf1689a4).
  - sides12: the spiral hill moved to (-160,380), 12.3 deg clear of the fall from the wake spot, but still at the first look's right edge. A way-down test is added. The eight 4.0-4.5 m steps were not identified (the walk files truncate the stops).
  - ease12: the bot's ledge hang mended in play (lookout 19/20 at skill 75, 11/20 at 50, course unchanged). The line from the lookout to the lid eased: 75 stones, rise 2.2 m, gap 2.4 m; skill 100 reaches the lid in 136 s with no hp lost. The foot and the first step are NOT changed: four tries were all worse, because of the pockets at the pillar's flared foot.
  - Full suite, profile and walks next.
- 2026-12-21, round 12 walks:
  - Sonnet 1 escaped to y 190 via `climb crag` and `climb lid hole` (after wedging in the foot slot again).
  - Haiku climbed the builder's hill to y 83.7.
  - Sonnet 3 reached the apron and stood on the foot stones at y 11.4.
  - Checks: suite 3020/0/36; versus-check PASS; profile 1,177k (+3.3%), 127.7 MB.
  - Offered.
- 2026-12-21, round 12 merged whole by the coordinator (line 89af7f22). Holding: the slot is Engine's (the swimmer leaving a flared stone, which blocks the front step). For round 13, workers' skill runs are capped at about 2 h of wall time each. The darker first-look picture is the same command as Look's, so its cause is not yet known.
- 2026-12-21, round 13 started: merged the line 50fb4c61 (Engine: swimmer lifted onto stops up to 0.8 m; Rig: go down/back, whole stop lines, look kept on attack). Workers:
  - foot13 (Sonnet): the front step before the pillar; close the slot at (-3.7,557.5); skill to the lookout at 75/50.
  - line13 (Sonnet): route the line so any fall costs < 150 hp and < 90 s, never the Lip; whole-line skill at 100/75.
  - top13 (Haiku): a small end at y 190 (a view back down the hole, a far landmark, a clear stop).
  - Skill runs capped at 2 h per worker.

- 2026-12-21: round 13 — top13 reported (wt/top13 61269b2f, not yet merged): summit.rs, nine boxes at y 190 — a lip slab jutting 10 m over the fall hole (view down), a ledge with a cairn and two standing stones beside the exit stone (the stop), a 63 m tower 600 m NW (the next "out there"); tests/underfall_summit.rs, 6 pass; versus-check PASS. Faults it names: the Lip is not visible from the hole (the roof hides it), the tower is walkable, the lip reads pale, cairn drawn as boulders. Waiting on foot13 and line13 before merging all three.

- 2026-12-21: owner via coordinator — builds too slow (2.3 h of a round), BUILD ALERT rule for any build over 10 min. Answered where the time goes (a cold target per worktree, up to three cargo runs at once on 4 cores, the release game build ~19 min cold / ~4 min warm, a cold suite-target at the end; 24 stale worktrees in the container). foot13 and line13 told: `-p` only, game once for pictures, one cargo at a time, BUILD ALERT lines in their reports. My merge check will reuse the warm main target rather than a new suite-target.

- 2026-12-21: round 13 — foot13 reported (wt/foot13 da33a0ae, kept, NOT merged): front step boulder (1.0,542.3) top 2.45, slot plug (-3.2,549.4) and pit rock (-3.1,555.4); new test `a_blind_walk_north_off_the_apron_never_stands_wedged_in_water` passes (12 wedges on the old course). But skill apron→lookout fell 10/10, 9/10 → 4/10, 1/10 (75/50); every variant was worse. The hop off the step lands a bot waist-deep in the bay (-5.2,552.8), where a wader is not lifted out. Asked Engine (via coordinator) to lift a wader the way a swimmer is lifted. BUILD ALERT sent: game build 29 min cold.

- 2026-12-21: round 13 — line13 reported and merged with top13 and the line (6fbc74c7). The line now ends in a tight coil (7 stones, r 4.5 m round (-11.5,573.5), two laps) by the exit: a slip off the coil lands on the lap below or in deep water, under 150 hp and never fatal (was: worst 999 hp, ~13% of falls killed). Still wrong: 67/584 coil falls land on foot rock under the coil and kill; lead-in slips up to ~530 hp. Skill to the lid: 100 5/5 (129 s), 75 2/5 (was 0/4), no deaths. BUILD ALERT from line13: game build 11.2 min cold. summit/line_falls/course tests pass after the merge; full checks running.

- 2026-12-21: round 13 checks on a859b7f5 — fmt OK; clippy nothing in our files; versus-check PASS (timing OK); full suite 3055 passed, 1 failed, 37 ignored (56 min, BUILD ALERT sent). The failure is Engine's tests/water_exits.rs case a1: the submerged-top line stone it pushes at, (-22.79,572), was removed by line13's coil; asked Engine to repoint it, file untouched. Our fall_way hill-to-hole sight fixed for the coil stone (a859b7f5). Profile at the wake spot: 1,183k opaque vertices (r12 1,177k), 128.1 MB. Slots 1-3 pinned; three walks started (Sonnet 1, Haiku 2, Sonnet 3).

- 2026-12-21: round 13 — kept a stone with its top just under the surface for Engine's water_exits a1 (course::SUNK, x -30..-27, z 570..573, top -0.10, rock, in 3 m of water west of the coil). Every mover pushed at it from 1 m off is lifted onto it and stays at -0.10. Our course, table, line_falls, no_traps and knobs tests still pass. Editing a1 itself (to find its stone) was refused to me as another lead's test: Engine has the stone's place. Walks done and audited (docs/world/playtests/round13-underfall): Sonnet 1 climbed the course to y 142.4 via `climb waterfall` (the first to take the main line) and walked off: 0 hp lost; Haiku 2 stayed at the Lip's height; Sonnet 3 tried the lid hole, was blocked by a 9 m ledge, and was knocked out once in a fight. Offered.

- 2026-12-21: coordinator holds round 13 until Engine repoints water_exits a1 (Engine merges our head). Listed the 25 old worktrees for it: 6 hold unpushed, superseded candidates (lures2-a/b/c, the Lip's balcony/prow/reveal), 1 has an untracked scratch file, 18 are clean; nothing deleted. Round 14 notes: the summit must become natural terrain (the boxes are placeholders), and the coil's regular spiral is an ordered shape by the fall, which the owner does not want. Holding.

- 2026-12-21: on the coordinator's word, removed the 19 clean old worktrees (plain `git worktree remove`, branches kept); the 6 with unpushed commits and the dirty one are untouched. Holding.

- 2026-12-21: Engine repointed water_exits a1 to search for its stone (claude/world-engine 14988531); on f177716c it finds course::SUNK and passes 8/8. Round 13 reaches the line through Engine, per the coordinator. Holding.

- 2026-12-22: Engine's answer on foot13's bay (-5.2,552.8): not a trap, no water change. Holding jump gets out in 79 of 80 tries (5 movers x 16 bearings, about 1 s), tapping 57 of 80, walking alone 0 of 80; the clumsy bot stays in because it does not jump there, which is Rig's (Engine tells the coordinator). So wt/foot13 no longer waits on Engine; it waits on the bot and on round 14's order. Engine also made course.rs gap/place/clear_of cheap (11 s to under 1 s a load, output byte-identical), on claude/world-engine: merge before the next course change. Holding.

- 2026-12-22: ROUND 14 started (line 2dbeba14 merged). (1) foot13 merged into the working head to rerun apron→lookout at 75/50 with the Rig's jumping bot; it stays only if no worse than 10/10, 9/10 -- a revert follows if not. (2) coil14 (Sonnet, wt/coil14): break the coil's regularity, get the 67/584 fatal falls onto foot rock down. (3) top14 (Sonnet, wt/top14): the summit as land, a look down that shows the pit, a far thing worth going to. (4) The lid hole has no walkable way from the floor, and that is intended: the course up the fall is the one way out.

- 2026-12-22: round 14 (1) -- foot13 is OUT (merge reverted). With the Rig's jumping bot, apron→lookout, 10 seeds, 8 min: with foot13 75 3/10, 50 0/10; without it 75 10/10 (50 still finishing). What stops the bot (SKILL_DEBUG traces, seeds 1, 4, 6): it falls 5-9 m off the arm into the water between the arm, the pillar and the new stones -- (-6.6,560.6), (4.1,558.6), (-6.7,552.0) -- and stays there waist-deep for the rest of the run. Its planner finds no step up from there ("climbed 0.0 m in 0 steps") while saying in the same line that ground 1.8-3.1 m up is within a held jump. Without foot13 a faller there wades south along the bar to the apron and starts again: the plug closes that way back. So half is ours (a stone that shuts the walk out) and half the Rig's (no jump planned out of waist-deep water). A front step has to come without the plug, or with a walk out.

- 2026-12-22: the baseline finished: without foot13, apron→lookout at skill 50 is 7/10 (median 208 s; it was 9/10 with the old bot), 75 is 10/10 (median 88 s). With foot13: 0/10 and 3/10. Waiting on coil14 and top14.

- 2026-12-22: round 14 (3) -- top14 merged (9401e2da): summit.rs is now 25 rounded or turned rocks: a spur over the fall's hole whose tip looks down on the pit, the lake, the falls and the climb; broken rim rock; a split, leaning mountain 360 m west, seen on stepping off the exit. Its own checks pass (192 tests, camcheck 0.5% cramped). Still wrong: the ground between the rocks is the lid's own flat pale plate, and no land can go over it (land is one height a point, and under the lid that is the cave floor); from the spur's tip the drawn trees hide the mountain; the mountain reads as stacked layers. For Look: the lid's drawn edge reaches about 7 m past where it is solid, so a player who steps on that turf falls; the trees round x -40..-20, z 530..558; the lid's colour and relief. BUILD ALERT sent (game, 10.2 min, cold in a seeded worktree). Waiting on coil14.

## Round 14 (2): the coil is gone, merged (wt/coil14)

- 75 stones laid by hand-table (`course::FALLEN`), no lap, no even step. Looked at in four pictures (`docs/world/coil14`): no stair from any side.
- Slips past the lead-in at rest: none costs 150 hp (was 56 of 592, 37 fatal). A running stumble still can: 53 of 600 fatal (was 58).
- Skill 75 to the lid: 0/5 (was 2/5); to the lookout 5/5. Skill 100: 5/5, 103 s.
- The look down from the summit's spur: 38% of the lake and 85% of the fall in sight (old coil 29% and 73%). The summit test asked one sight line, which a new stone stands in; it now asks for the share.

## Round 14: walks, and what is open

- Second stone made wider and nearer (the hop past it was 5.4 m, over the 4.5 m tier). Slips at rest: still none fatal past the lead-in.
- Play bot (Rig has read it): sightings wait for a jump to land. The same for the time cap was tried and taken out: it broke Rig's `wading` test.
- Three walks: two Sonnets climbed out to y 197 (first ever), Haiku stopped at y 84 at the lid hole's dead end. `docs/world/playtests/round14-underfall`.
- **Open: skill 50 no longer reaches the lookout (0/10)**; three cures tried, none kept.
- **Open: Look's `the_table_names_the_courses_stones` fails** (one solid a stone assumed). A two-line fix is ready; the permission check refused my commit of it and the user has been asked.
- Frame at the wake spot: 1,186k vertex runs (r13 1,183k), 128.3 MB of meshes (128.1).

## Round 15 (coordinator: round 14 not merged; the climb and top wanted on the line with the foot mended)

- Worker shore15 (one Sonnet, `wt/shore15`): broad shore plates back, the line's stones moved off them. Targets: apron to lookout 75 10/10 and 50 7/10; standing slips 0 deadly; stumble slips at most 53 of 600.
- "Lid hole" is a name in the play tool only, over a real second hole no one can reach. Asked Rig to change it.
- Left for a later round, by the coordinator: nothing to do at the top, and the mountain that cannot be climbed.
- Look's stone test: still waits on the user's answer, or on Look.

## For a later round: the second hole's ledges (coordinator's decision, 2026-12-22)

- Keep the ledges; put a small find where they end, as a bonus branch. The hole stays visibly out of reach above it, and it must not read as the way out.
- Measured from round 14's slot 2 log: from the ground at about (-152, 353) y 24 up 59.3 m in 20 steps to **(-152.4, 397.4) y 83.7**, where the steps end. Seen on the way or after: (-129, 395) y 52, (-133, 408) y 60, (-143, 412) y 65, (-159, 407) y 76. One tester climbed it. Round 13's slot 3 headed for the same hole and was stopped at a ledge low down.

## Round 15, widened (2026-12-22, line 86e4b7ca merged)

- Look's stone test: fixed (33581f9c), approved by the owner in this seat. For Look's review.
- Up to four workers a lead until 2026-12-25 (owner, by the coordinator). Three are out, on files that do not collide:
  - shore15 (`wt/shore15`): the shore and the climb's line, `course.rs`.
  - find15 (`wt/find15`): a small find where the second hole's ledges end, a new file.
  - steps15 (`wt/steps15`): the eight 4.0-4.5 m steps, and the hold under the overhang at (89.2, 7.7, 69.9).
- Told the Shelf lead where the climb comes out and what is seen. Proposed: the exit, the hole's rim and the spur stay ours (x > -36); the rest of the top, the mountain included, is the Shelf's. **Agreed by the Shelf lead** (`RISE` and `PEAK` are its, in its own file). When it says its file is in, delete `RISE` and `PEAK` from `summit.rs` and mend their three tests in the same step; until then leave them. The Shelf's arrival is at this hole; no way up a stem is planned in the first pass.
- steps15 is merged: 26 lone steps of 4.0-4.5 m found, 25 makeable (hands catch to 6.25 m; the play tool speaks only of the jump), one at (67.6,171.1) inside a drawn trunk, left. The hold at (89.2,7.7,69.9) is mended in `columns.rs` (111 of 960 stuck before, 0 after; nothing drawn changes). Left: five shelf-edge holds that crouch lets go of, (-97,65) y 7.1 and 9, (100,177) y 4.6, (-94,198) y 4.3 and 6.
- Offer rounds 14 and 15 together as soon as the foot is no worse than the line; the rest follows in small heads.
- **The skill tables before Rig's 808fd86a counted a death as reaching the lookout** (a dead body wakes at y 45, over the 22.5 line). Round 13's and 14's lookout figures at 75 and 50, and so round 15's target, are suspect. Being re-measured on the line's climb (`d45d90e3`) with Rig's 8418372f; the foot is judged old against new with that tool only. Rig's fixed figures for round 14's climb: lookout 100 10/10, 75 10/10, 50 3/10; lid 100 10/10, 75 0/10, 50 0/10, 7 of 10 dying of falls at both 75 and 50.
- Systems has a first reward for getting out (a Novice may take a first class at the top; claude/world-systems-top). It holds until rounds 14 and 15 are on the line. Place given: the first broken rock by the exit, `summit::BROKEN[0]` (-26.8, 565.0), not the spur's narrow tip. **Tell Systems when we offer; do not move or remove that rock without telling it.**

## Rounds 14 + 15 OFFERED (2026-12-22, head 440b7418)

- `gate: PASS in 972 s at 440b7418` (3077 passed, timing OK), on the line at 2cf14fc3.
- Fixed tool, 10 seeds. Lookout: 75 old 10/10, new 10/10; 50 old 2/10, new 3/10. **Top: 75 old 5/10 (4 died), new 0/10 (7 died): worse above the lookout**, said in the offer.
- shore15 dropped: worse on standing slips (2 deadly) and on hops (4.78 m). Kept on the local branch `wt/shore15` (1486a98f).
- Next, running: upper16 (`wt/upper16`, the upper climb for a medium hand); find15 (`wt/find15`, the find on the builder's hill, y 84), both for small heads after this one.
- For Look, with find15's report: `game/src/forms/shore.rs` throws long blades from rocks much taller than wide.
- **Rounds 14 + 15 are on the line** (0886386c; the coordinator's gate on the merge passed, 3086 tests). Systems, Look and Shelf told. The number to bring back is skill 75 to the top (was 5/10, now 0/10), with no stair. Skill 50 reaches the top 0/10 on both climbs.
- **Before `RISE` and `PEAK` leave `summit.rs`: the Shelf's file AND Look's summit work must both be on the line**, and Look is told first (its drawing reads both; it will not compile without them). Look is on the lid's edge, the top's ground and the climb's stones now.
- Two workers at most from now (the owner, by the coordinator). Order: upper16, then find15; an offer each.
- find15 seen and sent back once: the summit's view of the whole fall is the find; the crystal spire drew as a flat blue post and comes out. A rock pillar as the mark from below, a low rock to stand on at the view.
- **upper16, why a medium hand no longer gets out** (skill 75, 10 seeds): on the old coil 65 of 79 falls off the line landed about 9 m down on the lap below and kept their height; on the new line 16 of 58 do, and the rest go back to the water. Also wider gaps (3-4 m, was 2-2.8) and smaller tops (radius down to 1.65 m, was 2.3+), and falls at the foot add up (217 falls, was 156). Moving six low stones did not help (top 0/10). **Decided: six to ten broad, irregular catching ledges under the line, and the worst hops shorter.** Two layouts at most, then the best is reported.
- **find15 is merged here**: one flat rock on the builder's hill (`underfall/perch.rs`, (-146.9, 398.3) y 82.6) to stand on at the view of the whole fall. The crystal and the pillar were both cut: as drawn they looked made. Nothing on the summit marks it from below; the next blind walk shows whether anybody goes. Being gated for a small offer. `docs/world/perch15/README.md` holds three drawing faults for Look.
- **The Shelf's round 1 is merged here** (line f94180b8). The mountain is raised from `sim::shelf::peak` now, not from `summit::solids()` (13 rocks left there: spur, broken rim, rise). `summit::PEAK` stays only until Look draws from `sim::shelf::peak::PEAK` and `TALL`; then delete it. Its change to our drift test (every course stone is on the map; the map may hold more) is right.
- **Offered: f620e4c4** (the view on the builder's hill; the mountain handed to the Shelf). `gate: PASS in 845 s` (3132 passed, timing OK) on the line at f94180b8; camera check on the walk to the rock PASS. Running: upper16, its catching ledges.
- **upper16, catching ledges tried and dropped** (2026-12-23). Skill 75 to the top: 12 ledges 0/4, 21 ledges 0/4 (lookout 4/4 both). A ledge sits under one or two stones only and catches about 1% of the falls; the line is 170 m of stones over about 45 by 40 m. (My "60%, as the coil's 65 of 79" was not a like measure: by the slip check the coil scores about 35%.) Both layouts also broke the lake view (29%, 33 asked) and three Dual mage hops. Layouts kept in `docs/world/upper16`.
- **Now: short uneven switchbacks**, so that the line itself passes 5 to 9 m under itself as the coil's laps did, with no circle and no even step. Proved on one 50 m stretch first (75 from the lookout to its top 8/10; 60% of the bot's own falls caught); three stretches at most.
- **f620e4c4 is on the line** (d016e599). Merged the line at 6395e4b7 here.
- Skill figures move with the line (Rig: seeds 0-5 at 75 to the lookout 6/6, then 5/6 on a newer line; perhaps the new water speeds). Old and new climbs are compared on one head only; upper16 stays on its present base until it is done.
- **upper16, three switchback stretches** (lookout to 70 m, 10 seeds at 75, one base): old coil 6/10; stretch 1 **7/10**; 2: 6/10; 3: 4/10. The bar set (8/10) was over what the coil itself does; stretch 1 matches it. Falls taken within 9 m on rock: coil 60%, stretch 1 82%. It does not join the line above, hides the lake (22%, 33 asked), and two of its three failures timed out after falls back to the foot, so **the foot's way back up matters as much as the stretch**. In `docs/world/upper16`; nothing is in the game. Being looked at before it is decided.
- Stretch 1 looked at: a scatter from the hill, no spiral. Put to the coordinator: go on with it (the foot first, then the whole line), or leave the climb as it is. **Waiting for the answer; no worker is running.**
- **Decided (coordinator, 2026-12-23): go on.** foot16 first (`wt/upper16`, one Sonnet): an easy way back up from the water, falls into deep water and not onto rock; report. Then the line in stretch 1's manner; report at half height. Old and new on one line head with the same seeds, and how much of a miss is the bot's own (its skip from line stone 3 to 5). The summit's lake sight stays at 33% or more.

## PAUSED (2026-12-23, the owner's word through the coordinator). Holding until woken; nothing offered since f620e4c4.

- **On the line:** the climb as fallen rock, the top, the view on the builder's hill, the mountain handed to the Shelf.
- **Open, the one job:** a medium hand (skill 75) does not get out (0/10 to the top; the old coil 5/10). Decided: A, the foot first, then the line in stretch 1's manner to the top, with reports after the foot and at half height.
- **Stopped at:** foot16, a few minutes in. **No stone was changed.** Only the "before" was being measured, and that run is partial: `docs/world/upper16/foot_before_partial.log.txt` (skill 75; seed 6 unfinished; not a table to judge by). What it shows so far: many falls at the foot's stands 3>4, 4>5, 5>6, 6>7 and 9>10; those from 9 and 10 cost 150 to 300 hp each, because they land on foot rock or in water too shallow.
- **To take up again:** the tool is `docs/world/upper16/foot_runs.rs.txt` (copy to `crates/play/examples/zz_foot.rs`). Measure the unchanged foot whole first, old and new on one line head with the same seeds, and count the bot's own skip from line stone 3 to 5 apart. Must hold: 0 deadly standing slips, stumbles at most 53/600, the summit's lake sight 33% or more.
- **Kept beside it:** stretches 1 to 3 and layouts 1 and 2 (whole copies of `course.rs`), the search scripts, `shore15_dropped.patch`. Worktrees left on this machine: `wt-upper16` (`wt/upper16`), `wt-table15` (the old coil with the fixed tool, scratch). Everything worth keeping from them is in this branch.
- **When woken, also:** delete `summit::PEAK` once Look draws from `sim::shelf::peak`; blind walks (through `rig/walks.py ready`) of the view rock and the climb.

## RESUMED (2026-12-23 04:16Z, the owner's word through the coordinator). Two workers; finish and hold at 08:20Z.

- foot16 (`wt/upper16`): the foot, as before; line stones 1 to 3 are not its.
- view16 (`wt/view16`): the hop after the second stone moved aside so that it reads; the view rock made findable from the summit.

**The foot, reported (12-23, 05:35Z): no stone changed.** Widening the hung stones made the first climb kinder (hp lost 304 -> 193, skill 75, 10 seeds) but not the way back (from the water 60 s -> 66 s; below the lookout 176 s -> 219 s). Cause: stands 6-11, 12-22 m up, hang over dry ground and shallows. Table, patch and pictures: `docs/world/upper16/foot.md`. Skill 50 is not compared. Waiting on the coordinator for which way; `view16` still running.

**Answered (12-23, 05:31Z): A and B together.**
- A, the plunge pool: the exact footprint sent to Engine (deep, 1.8 to 3 m, x -17..0 and 5..20, z 551..561; the apron and everything south of z 547 between x -11 and 16 stays). When Engine names a head: rerun water_exits, no_traps, underfall_land, underfall_course, underfall_fall_way; measure the climb before and after. Stands 7, 8 and 9 are over the apron and its rim: water cannot help there.
- B, the line in stretch 1's manner to about 95 m (`wt/upper16`): started, hard stop 07:50Z.
- Next for view16's worker when free: a first step that shows from the apron; the water-side boulders not reading as walls.

**view16 taken (12-23, 06:05Z), no gate yet.** Line stones 2 and 3 moved aside: from the second stone the next hop shows left of the body and the four stones no longer line up as one post (`docs/world/upper16/second_before.jpg`, `second_after.jpg`; still wrong: stone 3 is partly behind it). The view rock is bigger, with two slabs leading to it (`docs/world/perch15`): plain from the summit's middle and from one arrival; still wrong: a sliver from the main treads, nothing from the last tread, smooth and one colour. Taller was tried and hides the hole from the north way.
Next for that worker: the foot's two picture faults. Engine reports the pool built, head to come; it also warns that the worst dive off the hill (-150.4,374.9) leaves 1 health and the worst fall off the course 4: recheck with every offer.

**The pool, measured (12-23, 06:50Z); Engine's 66c629a0 merged (its gate PASS at 3394511d).**
- From the water, skill 75, six places x 2 seeds: back to the lookout 10/12 -> 12/12; hp lost in all 3912 -> 2356.
- Engine's 800 bodies off the five stones: 334 caught by the pool, none hurt; 314 on another stone (214 hurt); 152 on the bank (133 hurt); none died.
- Whole climb, skill 75, 6 of 10 seeds so far: no clear change, nobody at the top either way; deaths 4 before, 4 with it. The rest and skill 50 are still running.
- Our fall, water and climb tests on the merged head before this merge: 200 passed, 0 failed.
- Engine's blind Novice, starting on the stone at (-6.6,552.6), fell in once, got out and climbed the whole course to the top (one walk, not the moved stones 2 and 3).
- **Blind walks since 17 December never showed a bred creature in the picture**, only in the words (Engine, fixed): do not compare new walks with old ones on creatures popping or being unseen.
- **Next at the foot, by Engine's table** (2240 falls off the 14 stands 10 to 25.5 m up, none died, least health 584; last section of `docs/world/water-bodies/plunge/README.md` on the engine branch): move the shore plates 23 to 29 out from under stands 10, 11, 16 and 36, after `wt/upper16` and `wt/view16` are in. The pool is not to grow (agreed with Engine).

**The foot's two picture faults: not fixed (12-23, 07:00Z), no stone changed.** A low rock before the pillar trapped swimmers; a step at the water lay under a killing fall from line stone 70 and read as a loose slab. Numbers and pictures in `docs/world/upper16/foot.md`; to try again when the new line is in. Good news from the same runs: with Engine's pool, apron to lookout at skill 75 is 10/10, no death, 139 hp a run (before the pool 9/10, one death, 304).

## OFFERED 8fc3233c (12-23, 07:50Z): gate PASS in 2401 s, 3227 passed. Holding until about 09:10Z.

- **The line in stretch 1's manner: not taken**, `course.rs` unchanged (`docs/world/upper16/line.md`, `line_*`). It catches more falls but nobody gets higher, deaths 10/10 at skill 75 (8/10 today's), and `underfall_line_falls` fails with 10: the old rows above hang over the same water. Measured without the pool.
- **The pool, final.** Skill 75, whole climb, 10 seeds: top 0 and 0, deaths 8 -> 5. Skill 50, apron to lookout, 10 seeds: 4/10 with 4 deaths -> 7/10 with 2 (the first seven seeds alone said 3/7 and 6/7 with none; the last three were less kind).
- **Next (agreed with the coordinator):** no more re-laying. Today's layout; widen the 27 stones under 2 m in radius and close the widest gaps; pool in; skill 50 and 75, 10 seeds, to the top; report at the first measured result.
- **Also next:** delete `summit::PEAK` (Look has moved off it; tell Look before touching `RISE`; the comment at `shelf/mod.rs:53` is Shelf's); the plates 23 to 29; the hole's edge, square 5 m slices in `layout::lid` and `roof::infill`; blind walks of the view rock and the climb.
- The blind Novice who reached the top used the tool's `climb course`: the way is there, not proof that a person can do it.

## RESUMED (12-23, 09:11Z). Two workers; hold at 13:20Z. 8fc3233c is on the line.

- wide17 (`wt/upper16`): today's layout, the 27 small stones widened, the widest gaps closed; to the top at skill 50 and 75.
- find17 (`wt/view16`): the view rock findable from the main way up; `summit::PEAK` deleted. Then a blind walk.

**The view rock's way (12-23, 10:20Z), taken; no gate yet.** Four low slabs of bare rock beside the walk from the last tread to the brow (`perch::BREAK`, pictures in `docs/world/perch15`). Still wrong: the nearest reads as a flat-sided block, the far ones are small and dim, nothing shows from lower treads. `summit::PEAK` deleted.
- **Blind walk 1** (`docs/world/playtests/2026-12-23_hill`, from the hill's foot): did not reach the summit, so it says nothing of the rock. The bot's `climb` stopped on the front way at y 43.3 (next step 3.9 m up); by hand they got to y 56.9, ran off the edge, lost 260 then 645, and left the hill for the fall. **The front way loses people: a job for later.**
- They then climbed the whole fall with `climb course` and came out on top on 95 health.
- Stuck 27 s on the Shelf's mountain at (-350.6, 190, 580): told Shelf.
- **For the Rig lead's review**: `start underfall_hill` in `crates/play/src/lib.rs`, `lures.rs`, `tests/placed.rs` (now on the last step of the hill), and one function made general (`stand_facing_in`).
- Climb, first version widened (not merged): skill 75 to 50/95/140 m 6/0/0 -> 10/3/2 of 10; top still 0. Mending is being measured.
- **Blind walk 2** (from three steps under the hill's top, audit PASS): turned away from the hill and never saw the rock's way either. **A fault found**: hung by the hands at (-144.3, 66.0, 411.7) on the front way's next tread and could not pull up. `wt/view16`'s worker is on it, with the step at y 43.3 and the edges people walk off.
- **Blind walk 3** (from the last tread, audit PASS): passed within 5 m of the view rock and said nothing of it. **The testers' picture draws turf and rock the same grey**, so a walk cannot judge this cue; no more walks on it. Told the coordinator, Rig, Creature (a 5 m creature that let itself be killed) and Shelf (no one finds the mountain's first step).

**The hill's front way, looked into (12-23, 10:35Z): no tread changed.** The hold is the game's rule, not the ground: a stick more than 45 degrees off straight in means "along the edge", and there it is blocked (`state::hang_on`; sent to Engine with the case; `tests/underfall_hill_holds.rs`). The step at y 43.3 is 2.79 m and fine: the bot had not seen its top. Walking off the outer edges costs up to 876 (from y 51.8), none kills from full health; a broken rock lip was not tried (may look made).
- Next for the second worker: the hole's edge, drawn and solid as square 5 m steps.

**The hole's rim (12-23, 12:00Z): built, not taken** (`docs/world/rim17`, `rim17.patch`, 245 sim tests passed on it). It needs Look's drawing first: `forms::cavern::throat` lights a 55 m face on each short box, which shows as a pale sheet.

**The climb widened (`wt/upper16`), so far.** Version 2: skill 75 to the top 2/10 (today's 0). Mending (a salve at the lookout and each rest, measured in the tool only): 75 to the top 2 -> 3, deaths 7 -> 2; **50 to the top 0 -> 0**, so no salves for the climb's sake. The wall at skill 50 is the hop from line stone 5 to 6; version 3 is for that.
- Look agrees with the cut as it is and will draw the hole's throat as one wall from `FALL_TORN`, next window at the earliest; solid and drawing go in together. **Ours before then**: overlap the rows by a centimetre or so, so that no point on a seam is without ground (the roof's older seams have it too), if no test forbids it.

**The climb, version 2, taken (12-23, 12:30Z): today's layout widened** (`course.rs`; numbers `docs/world/upper16/climb_numbers.txt`, pictures `docs/world/climb17`). Skill 75, 10 seeds, 15 min: to the top 0 -> 2; 50/95/140 m 6/0/0 -> 8/3/2; median height 54 -> 86 m; deaths 7 -> 7; falls ending at the foot 92% -> 82%. Skill 50: to the top 0, best 46 m (today's not measured on the same terms).
- Version 3 (a stone just under the water below line stone 6 trimmed, `96f8264c` in history) moved the killing falls elsewhere and got nobody higher (4 seeds): not taken. The stone is a real trap: box x -39.44..-35.36, z 572.16..577.10.
- **Still wrong**: the owner's rule is not met. Falls off foot stones 6 to 11 take most of the health; slips off line stone 0 cost about 399 on a shore plate; from the apron no first step shows; from stone 0 the stones beyond pile into one column.

## GATE FAILED on 6dc351c9 (12-23, 12:43Z, 871 s): 3261 passed, 2 failed. NOT OFFERED.

- sim `no_floats`: it read `APRON.0.0` in `course.rs` as a decimal. Mended (the pair is taken apart first); that test passes again.
- play `rig_faults` (`a_landmark_is_not_arrived_at_from_where_it_is_not`): from the foot's stone 5, now 4.28 m in radius, `go course` ends on a ledge of the lookout's pillar at (8.29, 4.50, 549.04) and says `arrived`, 3.1 m off. Rig's test and tool: asked Rig to rule. If the stone must change, the climb is measured again.
- **Next, in order**: Rig's ruling, the line merged, the gate, the offer (climb version 2, the view rock's way, `underfall_hill`). Then the bottom 25 m (shore plates 23 to 29, line stone 0, foot stones 6 to 11), judged at skill 50 to 50 m.
- Also to do: Engine's 5db24605 mends the hold on the hill (run our case, correct the 45-degree note in `underfall_hill_holds.rs`); two pockets on the Lip a body cannot walk or dodge out of, (-37.7, 36.0, 34.3) and (-15.2, 18.0, 54.5) (jumping not tried); the testers' picture now shows rock through turf, so the view rock can be walked again; the rim's rows overlapped before Look's drawing.

## OFFERED 7c212fac (12-23, 13:06Z): gate PASS in 1015 s, 3263 passed. HOLDING until woken.

- Rig ruled the `arrived` fault the tool's and mended it (2a42d141); the stone and the test stand.
- Engine's 5db24605 (the hilltop hold) came on the line after this gate: merged here since, not gated together. First thing next: run our hold case on it and correct the 45-degree note in `tests/underfall_hill_holds.rs`; measure the climb's baseline again, as it changes how a hang climbs.
- Then the bottom 25 m, as above.

## RESUMED (12-23, 14:11Z). Two workers; hold at 18:20Z. 7c212fac is on the line.

- foot18 (`wt/upper16`): the bottom 25 m, judged at skill 50 to 50 m, then to the top.
- lip18 (`wt/view16`): the two pockets on the Lip; the rim's rows overlapped, ready for Look; then a first step that shows from the apron.

**14:11Z window, so far.**
- The two pockets on the Lip are no traps: a body there is in a ledge climb, which a half-second look reads as held (`tests/lip_pockets.rs`; told Engine). No ground changed.
- The rim, our half, ready: `docs/world/rim17/rim18.patch` (2 cm overlaps; 231 sim tests and 49 forms tests passed on it). Waits for Look's throat.
- The climb's baseline on today's code: skill 50 to the lookout 8/10, 50 m 0/10, best 45.7 m, deaths 7; skill 75 to 50/95/140 m/top 8/3/2/2, deaths 7.
- **First step from the apron: two rocks tried and dropped** (`docs/world/first18`, before and after). At a level look the broad flat-topped boulder at the right already reads as the step; the rocks were dark humps in front of it. The old fault was mostly the camera looking up from 6 m off the pillar.
- The channel's bank at (1.8, 291.7) is walkable at a quarter pace (slope 1.01 of 1.05); left; a walk-out test added (`tests/underfall_channel.rs`).
- The climb: version 1 (foot stones moved over the lake) took skill-50 deaths 7 -> 0 but fails `underfall_line_falls` and the lake view: next window. Version 3 (sunk stone trimmed): 50 m 0 -> 1 of 10, deaths 7 -> 6. Version 4 (wider foot stones on top) being measured.
- **The view rock is found** (blind walk 4, audit PASS, the testers' picture now drawing rock through turf): from the last tread they followed the stones over the brow on to the rock itself in 5 s and looked at the view for 7 more. One walk. **Going down the hill hurt them again** (85, then 579): four walkers of four have fallen off that hill.
- **The hill's way down: tried, not taken** (`docs/world/hill18`). 117 free ledges on the east face took straight walks off the summit from 29 that kill of 108 to none, mean loss 734 to 226, but the hill looked like a heap of blocks from the plain, and it made a trap and six bad hangs. Next: one visible chain of big ledges each way, north-east and south-east.
- **The moved foot, shape 2** (`wt/upper16`): skill 50 to 50 m 0 -> 4 of 10, deaths 7 -> 3. Sim list 204 passed; play 44 of 45: Engine's start `underfall_stones` stands on a stone that moved; asked Engine.

**The moved foot taken on to this branch (12-23, 17:35Z), not offered yet.** `course.rs` shape 2, the sunk stone trimmed (`spray.rs`). Seeds 0-9, 15 min, before / after:
- skill 50: lookout 8 / 10, 50 m 0 / 4, 95 m 0 / 0, deaths 7 / 3, median height 31 / 38, best 46 / 63 m
- skill 75: 50 m 8 / 8, 95 m 3 / 4, top 2 / 1, deaths 7 / 3, median time to 50 m 114 / 72 s
- Pictures `docs/world/upper16/foot_moved.jpg`: the next stone is in view on all five; from stones 2 and 6 which of two is next is a guess.
- **Waits on Engine's yes**: the start `underfall_stones` and its test (`play` `placed`) made to follow the stone. If no: revert that one commit and hold the foot.
- Next: at skill 50 most health now goes in falls on to other foot stones; line stone 0 on to a shore plate, about 400 a slip; `course::SUNK`.
- Look has drawn the rim's wall and offers it with our rim18 next window. The solid's edge still reads as square steps from the top (theirs to us, not urgent).

## HOLDING. OFFERED 318506b0 (12-23, 18:14Z, on Engine's yes to 52325afc): gate PASS in 841 s, 3295 passed.

- Engine agreed to 52325afc (the start `underfall_stones` and its test follow the stone).
- When woken: merge the line (Shelf's first steps, Look's splash), gate again if the line touches what we do.
- Then, my pick: (1) falls from one foot stone on to another and off line stone 0, at skill 50, to 6 of 10 at 50 m; (2) two visible chains of big ledges down the hill, north-east and south-east. The rim comes in with Look's wall.
- Nothing is running. Worktrees: wt-upper16 (`wt/upper16`, merged here), wt-view16 (`wt/hill18`, merged here; `wt/rim18` is kept as `docs/world/rim17/rim18.patch`).

## RESUMED (12-23, 19:11Z). Two workers; hold at 23:20Z. 318506b0 is on the line, the rim with Look's wall too.

- foot20 (`wt/upper16`): slips between foot stones and off line stone 0; what shows from foot stones 2, 5 and 6; skill 50 to 50 m, then to the top, and what stops it above 63 m.
- hill20 (`wt/hill20`): two visible chains of big ledges down the builder's hill.
- The lead: three blind walks of the hole's torn edge from the top (`start shelf novice`).
- **The hole's edge reads** (12-23, 19:20Z; three blind walks from the top, audit PASS, `docs/world/playtests/2026-12-23_edge`): nobody fell in by accident; "a sheer drop" at the first look. The testers' picture changed at the same time as the rim, so which did it is not known. Told Shelf: all three stop at the mountain's 8.2 m step, y 213.5.
- **New job from the owner (12-23, 20:30Z): the dying hunter's orders** (`docs/world/open20`). Placed on the wake ledge, not at the wreck. Asked Systems for the panel and the words, Look for the figure. Built by the next free worker.
- The climb: 4822 of the 8160 health lost at skill 50 is one jump, lookout to line stone 0; shape 1 shortens it. The hill: 16 ledges in two chains, shape 1 a go, shape 2 to bed them in and break the even line.
- **The hunter's orders built** (`underfall/orders.rs`, a201a280 and the commit after; Systems reviewed the first and asked for two mends, both in: the way out is said second and heard to 90 m, so a runner hears it; the rig says `says`, not `pet`). The screen reads "Recruit". Look draws the figure from about 21:30Z on a201a280.
- **Next job from the owner (12-23, 21:26Z): the roof.** "Reads like someone added crystals with a brownian noise generator"; it is (`crystals.rs`: a jittered 14 m grid thinned by noise). Ours: `underfall/geology.rs`, seams, cracks, ribs and domes first, then crystals only along them and at seeps in a few great clusters, roots out from the trunks along cracks. Look's: relief, the crystals' shape, lights. Split sent to Look; starts next window, one worker on it alone. Judged by the owner's eye from four places: the wake ledge, the shore by the wreck, the apron, the hill.
- **A RULE FOR THE CLIMB (the owner, playing, 12-23 21:29Z): "Some of the disks on the climb up the waterfall have ungrabbable ledges ... Every ledge needs to be grabbable".** Every edge of every stone, from every side a body can reach, for the Novice and every mover. First guess: a hold needs the hanging body clear beside the stone to 1.9 m under its top (`Terrain::ledge_near`), and our stones flare, or have a second rock 8 cm under the top (`FLANK_DOWN`), or lumps below. A sweep, a table, a test that fails on any refusal, then mend.
- **The hill's two ledge chains: not taken** (`docs/world/hill20`): 64 to 67 of 100 to the bottom under 100 lost, nothing seen from the summit, a new way up. A walkable ridge is being studied on paper.
- **THE CLIMB RESHAPED BY THE OWNER (12-23, 21:39Z)**: "too slow and unforgiving ... no checkpoint"; sections with catches and stretches that carry, whole height kept. Plan with a side-on drawing: `docs/world/climb22`. To the coordinator before building; starts next window. No more tuning of single slips.
- The hill's way down: closed. Two chains and a ridge do not work (`docs/world/hill20`).
- The skill bots DO hang from ledges (19 in 235 s at skill 75). The full sweep with reasons is running (`wt/ledges21`).

## HOLDING. OFFERED cff5654a (12-23, 22:16Z): gate PASS in 763 s, 3343 passed.

**In it:** the dying hunter's orders (Systems reviewed a201a280; both fixes in), "Recruit" on the screen, an ignored test of the climb's
ledges (`course_ledges`, never run), and records. `course.rs` is unchanged.

- **The climb's foot: closed.** Twenty seeds at skill 50, 50 m reached: today 7, shape 3 6 (deaths 6 and 9). Nothing taken; notes in
  `upper16/foot_slips.md`. The one-minute plan replaces most of it.
- **Ledges** (`docs/world/ledges21`), with Engine: 1 mm of slack takes held-and-climbed from 20,615 to 29,337. Boulders bulge past the reach
  and need more. The owner's replay: 7 plain failures, 3 rounding, 4 bulge.
- **The climb plan** (`docs/world/climb22`): spray out; light catches, stone carries. Asked the owner: one great rock column, or stone to
  stone. Asked Engine: the state (about 24 bytes) and who builds it.
- **The great fall** loses its solid: Look plans for it; the box stays until Look's drawing reads the data.
- **The giant trunks** (`docs/world/trunks23`): drawn far wider than solid; no way up; no pods.

**Next window, in order:** 1. the trunks' page (gap off the mesh, picture from inside, reach, a way up, the smallest pod), nothing built.
2. The roof, one worker alone: table and top-down picture to Look first. 3. The proof of the lit rest and the rising slab, ugly, on one body.
4. The climb with the fall's box gone, then the fall's stations to Look. 5. Three blind walks from `start underfall novice` once the hunter is
drawn. 6. When Engine's ledge rule lands: run `course_ledges`, measure the climb again, mend the note in `underfall_hill_holds.rs`.
Not urgent: a swimmer in the pocket near (-11, 552) west of the foot is stuck for the bot (2 of 20 runs today); is a person?

**22:31Z.** Look has drawn the hunter (claude/world-picture 24552260, on my older a201a280); it goes with cff5654a. Looked at: it reads. Next
window: try `HUNTER` at (-2450, 4500, 2450) from the wake camera, then the three blind walks. Engine's ledge rule tried early on 7a112285:
`ledges21/after_engine.md`.

## RESUMED (12-24, 00:11Z). Hold at 04:20Z.

**OFFERED a641af92 (03:05Z): gate PASS in 710 s, 3428 passed.** The first gate (0b829e98) failed on four tests, all from turning the rubble heap by
the wagon; the heap is square again, the turned one a patch (`open20/turned_heap.patch.txt`).
In it: the roof's geology and its 321 crystals; the one reachable trunk's head solid from y 65; the two falls' shapes as data; a test that a
Novice gets back up to the hunter; `course_ledges` passing under Engine's rule; pages.

- **Three blind walks with the hunter's orders** (`playtests/2026-12-24_hunter`): 3 of 3 know the way out; all want to go back to the hunter.
- **The climb's proof** (`climb24`, code as a patch, not to land): the light catch works on every body; the slab must give a leaver no speed
  (Engine's, in drifts). Engine's rulings: fields on Player; test `lift` for last frame's place; ggrs_synctest with boarding and leaving.
- **The trunks** (`trunks23`): only (-250, 640) is a player's. The coordinator said yes to the way up without pods: running on `wt/root24`.
- **The great fall's box** can go when Look's drawing no longer reads it.
- **Asked of the owner**: light catch, right in feel? A rock column or stone to stone? The hunter's come-back lines? The trunk's pods?

## HOLDING (12-24, 03:47Z). a641af92 is on the line (eeb0c3c6). Nothing offered since.

- **The way up the trunk** (`root24`): walked in 44 s by all six bodies, not offered: the limbs hang off the trunk. Patch and ruling on its page.

**Next window, in order**
1. **The trunk's shape with Look**: great roots uneven, in `underfall/root.rs`, one table both read; the head in three to five unequal lobes, in
   line with `geology::ROOTS`; then the way up, laid out again from the trunk outward (the page's four rules).
2. **The climb**, if the owner says yes to light and stone: Engine makes a ridden slab give a leaver no speed; we test `lift` for last frame's
   place and boarding and leaving under ggrs_synctest. Then the column or stone to stone.
3. **The heap by the wagon turned**, once Rig has mended the walker (first on Rig's list).
4. The fall's box out when Look's water reads `rent::GREAT`. The hunter's come-back lines when the owner has chosen.
5. Measure the climb again under the new ledge rule (the proof's seeds without the catch: best 121.7 m at skill 50).

## RESUMED (12-24, 05:11Z). Hold at 09:20Z.

**OFFERED 5d4b491e (08:34Z), the one-minute climb: gate PASS in 798 s, 3489 passed.** The first gate (08c5aef7) failed on two; mended. Offered as a
hash and not as this branch's head, which also holds the trunk without its bark. Page `docs/world/climb25`; walks `playtests/2026-12-24_climb`.

**The trunk** (`docs/world/trunk25`): narrower shaft, eight roots, four boughs, two sagging limbs and a fork; the way up in 41 to 44 s, 5 jumps.
Final; Look draws shaft, roots and boughs now, the limbs last. Not offered without the bark. My stopgap: `crates/game/src/trunk_stopgap.rs`.

**Next window, in order**
1. **The climb's foot**: the old pillar, lookout and spire out (they hide the first stone; two of three blind walkers hunted for it). Look at
   `water_exits`, `burst.rs` (finds the lookout) and the pocket at (-6, 549) before moving any boulder there.
2. **The climb by hand**: nobody has. Ask the owner. Then skill 50 by a hand that knows slabs (Rig).
3. Look's four for the climb: slabs, rests dark and lit, the streak, the next stones. When the rests are drawn dark, take
   `.chain(super::seam::lights())` out of `crystals.rs`.
4. The trunk offered with its bark. Then the pods (Engine), and maybe a fall from the lid one can steer.
5. The rubble by the wagon turned, when Rig has mended the walker. The hunter's come-back lines (owner). The fall's box out (Look).

**08:51Z: THE CLIMB IS ON THE LINE** (4a65e6fc, through Engine's e6224393, 3502 passed). Look gates the trunk with its bark tonight.
**First next window**, before the rest of the list: the light's way back goes round the rest and not up through it (`climb25/catch.gif`, about frame
210); then the pillar out, and the start turned to face the first stone.
Engine has built a glide: see it before planning the pods.

## HOLDING (12-24, 08:58Z).

**09:16Z, from Look: the trunk FAILED its gate** at 5987493f (on claude/world-picture: the line 4a65e6fc, our trunk to c6e43518, their drawing).
Never tested before together with the line. Ours to mend before the trunk is offered:
1. `roof::every_crystal_hangs_from_the_roof`: at (-161, 602) a bough's solid is the lowest rock (125 m) under a crystal at 135. Crystals keep off
   the boughs (`geology::TRUNK` still says a round 90 m; ask `root::bough_at`).
2. `water_exits`: stones #4123 to #4126, (-104.4, 635.8) to (-105.5, 636.1), tops 0.12 to 0.56 m, half 0.4 by 3.3 to 3.5: the crest slabs at the long
   root's tip cannot be climbed out on from most sides.
Not traced (ours, or the fleshed animals'; Look runs a gate without the trunk and tells us): `meadow` (the_pop_at_promotion, a_hand_over_moves...: 2.89 m),
`tend_walk` (hunted_it_hides: no cover found), play `session` (scene_words_describe_the_view_without_names).

**The coordinator's order for the window at 10:10Z:** 1. the catch's path goes round the stone. 2. The pillar out, the start faced. 3. The trunk's
solids through the full gate on OUR side before they go under Look's drawing again. 4. The hill (`spray.rs` `WAYS`): from the wake ledge its box treads
stand before the tree and read as a spiral built on the trunk; move or take out the way crossing the face seen from the ledge, so that the first
view shows the tree's foot. (Its other tread-ways, the stop on top and `underfall_hill_holds` stay whole.)

**09:25Z, Look's gate without the trunk PASSES** (09700390, 3505, on a8514cae): so `meadow` (both, 2.89 m), `tend_walk` (no cover found) and play `session`
(scene words) are the trunk's as well: FIVE things to mend, all ours. First guesses, not looked at: a grazing or hiding place that now lies in or
under a root (the roots cover ground the old cone did not); the session test's words name what is in view, and the trunk changed.

## RESUMED (12-24, 10:10Z). Hold at 14:20Z.

**THE CLIMB, GATE PASS: 99c0cb25** (on the line 2dceaed3), 3,524 passed, 868 s. The light carries a faller round the stone; pillar, lookout and
spires out; the first stone 12 degrees off straight ahead. Page `docs/world/climb26`. Its first gate (3e0836cc) failed on three play tests, and the
pictures showed the pillar's rock still standing (`course::solids` added it whatever the stand list said): both mended.

**THE TRUNK, on this branch** (38842e7d and pages): the five faults mended, noses at the roots' tips, a crease filled that held a falling body for good
(`tests/underfall_drops.rs`), Look's bark 813ffa8c, two pods laid (`glide::PODS`; a wall no longer ends a glide, nor raises it: Engine agreed).
Gate: 3,537 passed, ONE failed, play `intents::go_to_a_seen_landmark_arrives_dry`: the walker's wording, Rig mends it (13:48Z).

**The hill's way: tried and put back** (1d0d155e): bodies slid down the bare face for up to 26 s without a jump. `docs/world/trunk26`.

**OFFERED 99c0cb25, the climb** (14:05Z); page loaded clean, replay says build 38842e7. **The trunk's gate** with the climb, Rig's a7e4ad26 and the line
5843e7c1 runs on 36c1eac5; its result is the last thing written below.

**Next window, in order**
1. **The climb's start: clear or sink the decoys** (coordinator, 14:02Z): two boulders and a dozen flat stones round the first stone lead nowhere and
   look as good as it. Look first at the start with Look's climb lights in. Mind `water_exits`.
2. The trunk, if its gate did not pass.
3. A film of the new way back (`climb25/catch.sh.txt`, one run at a time, longer wait). A blind walk of the climb. By hand: nobody has.
4. The hill's face, once the coordinator has ruled on the pace of banks: Engine found that every steep bank lets a body creep (13 cm, then a short
   fall, again and again; 2,197 of 11,000 drops over 8 s). Until then the treads stay in. Then the front way moved too.
5. The pods drawn (Look; `pod_stopgap.rs` is a yellow pear), a picture of somebody hanging from one, letting go measured again under the falls rule.
6. The rubble by the wagon turned (Rig's walker). The hunter's come-back lines (owner). The fall's box out (Look). The shoulder at rest 6.
   Engine's `tests/creases.rs` (aac85b9a) sweeps the whole Underfall for places that hold a body: run it on new ground.

## 12-24, afternoon (next hold 19:20Z)

**17b3f059 is on the line** (6ea23a28): climb, trunk with bark, two pods. Gate PASS, 3,546. The page's room check fails for everybody (wall clock; Systems).

**Rig's blind walks** (`playtests/2026-12-24_hunt1`, `_climb2` on claude/world-rig): nobody got up. Three of five ended on the boulder at (-0.8, 563.1); it
and its stair come out first (worker, wt/climb27). Their picture drew no lights.

**Running**: wt/climb27 (decoys, film, rest 6), wt/hill27 (the low hill, coordinator's go on `hill27/wake_both.jpg`; the crag behind `layout::CRAG_LAID`).

**Queued, from the walks**: the giant tree's root WALLS seen from the water look climbable and are not: one walker lost 100 s swimming along them and got
boxed in between two. Either every root's side takes a hand from the water, or the wall plainly says no and the nose plainly says yes.
The hurt hunter is asked for help by three of five and never reacts again: the come-back lines (`open20/come_back_lines.patch.txt`) wait on the owner.

**The tree's roots, where walkers failed** (Rig, 16:01Z; next job, in wt-view16 when the climb worker is done):
- From the water: tried at (-109, 600), longest at (-143, 619), then (-138, 650), (-102, 669); boxed in at (-180, 682) and (-172, 689).
- A blind walk begun ON the long root (-112, 638): went to the cleft's floor (-135, 639), was told a 5 m face lay across, looked over the edge, saw
  the fall and its lights, and left for good after 23 s. Never said "tree", saw no pod. **The cleft is where it is lost, and nothing beyond it calls.**
  So: the cleft passable by a Novice who only holds forward and jumps; something seen beyond it (the burl's top, a limb, a pod's hang) from the root's
  end; the walls between roots either climbed from the water or plainly not.

**The hurt hunter** (Rig, `playtests/2026-12-24_hunter`): 8 of 11 walkers wanted to talk to or help them, 7 to HELP. The two come-back lines (owner's
word awaited) answer only the walker who comes back armed. For the owner: may a salve be given to them (Systems'), and a word for one who climbs out?
**Tree walks**: the coordinator wants the start where a pod is in view. Give Rig a place and heading on the way up with the cleft's mend.

## HOLDING (12-24, 18:05Z, at once; not before 20:10Z, on the coordinator's word)

**This branch is Rig's f72a684d and pages**: the climb's new places and first step, the low hill, Rig's offer, the line 5313342d. NOT OFFERED.
Gate at 84feef23: 3,602 passed, four red: two play tests (mended in f72a684d, rerun, pass) and **two in Engine's tests/slides.rs, STILL RED**: its bank
(-260, 340) is where the low hill is walkable now. To ask Engine: may LONG move? Two candidate banks to be measured. No page load, no gate on this head.
Blind walks on 84feef23 (`playtests/2026-12-24_climb5`): one of two out at the top; the first step works; rest 0 still loses people.

**First next**: `docs/world/wip27/README.txt` (three workers' unfinished steps, as patches). Then: ask Engine about LONG; rest 0 and the slab; the tree's
roots with the picture lead's list; one gate for all, a page load, the offer; the hash to Rig, Creature (lair at (-206, 361), once on the line), Look.
Said to nobody yet: the low hill's west shoulder leads nowhere ("a notch with no way higher"): lead the eye from it to the ring.

**The climb's start to be laid out again (12-24, 21:40Z, not offered):** the leaning rocks on the first rest are out (85224520): two blind walkers, neither reached the lift, one jumped from the rocks at the fall (`climb28/README.md`). Full gate and a fresh page load running on 85224520 (tree's roots, wider first slab, stand-in lights, bark budget). On branch wt/climb29, on paper first: the first rest and lift go between the second stone and the fall, the lift makes the turn. Clean run by script 52.9 to 56.0 s by class. Blind walks again after 26 Dec 01:00Z, the tree's pair first.

**OFFERED (12-24, 23:37Z): 0af43a2a**, the climb's start straight at the fall (`docs/world/offer30/README.md`). Gate PASS 3,657, page PASS. The tree's root
and Look's climb lights are on the line (49a08112). Next: the blind walks after 26 Dec 01:00Z (the tree's pair, then the climb, both on the line's head).

## HOLDING (12-24, 23:39Z, on the coordinator's word: the week's meter)

No worker running, nothing unpushed. 0af43a2a is in the coordinator's gate. **First next**, when called: that gate's result; the blind walks (after 26 Dec
01:00Z); then the low hill's west shoulder and rest 6's shoulder. Waiting on the owner: low hill or tall; the hunter's two lines and the salve.

## THE BOWL IS ON THE MAP (12-26, 03:05Z) -- NOT PASSING, NOT OFFERED

One map: the bowl (`underfall/bowl.rs`) is `Plan::upper`, the roof tops out at `layout::ROOF_TOP` (180), both holes are open. Climb out, walk the bowl, fall in at
either hole and live: tested. **18 sim tests fail** (2,537 pass, at 65396418): 3 on `arena::ground_among` (Engine: from inside the pit it returns the top of what stands
on the bowl), 15 that ask for the pit's floor from y 500 or 1000 (Creature's: ask from 130). **For a green base use eb6d314a or the line.** Costs: a step on the
bowl 30 to 39 us (22 to 25 before), in the pit unchanged; map 16.4 MB (9.8). Waiting for: Engine's mend, the long mound, falling water; Look's open day (their
`forms` find the lid by `SHELF_TOP`: now `ROOF_TOP`). Next here: the shaping (`docs/world/bowl30/README.md`, "Wrong, the land's"), near third first.

## 12-28: pod C and the knots are on the branch (f90c5814e + this note); OWED next window

Pod C (low, over the long root's nose) and six knots of kin are on `claude/world-underfall`. **Owed, one piece of work:** knot members re-chosen by body plan
and colour (about 2 h; today "same role, not same look"), with the owner's open question on real packs (second lairs per kind). Not started: the rubble at the wake
ledges (owner: the ledges you climb down where you wake, not the Shelf over the pit), the first bag item with its beacon (not the egg).
