# Look lead (was the picture lead) -- ACTIVE, 2026-12-26

- **2026-12-28 (coordinator's job): THE SEED PODS, drawn so a new player jumps into one.** One worker (Sonnet), worktree summit, branch look22/pods = main a98af26c + Underfall's low pod; brief docs/world/look22/briefs/look22-pods-brief.md (18ddb08b). Three options as pictures from the fighter's camera at 15 m, 5 m and from beneath, in the Underfall's light; drawing only (crates/game/src/pod_stopgap.rs and a small crates/look pod module); sim untouched. Then to the coordinator for the owner. The Hearth wedge was dropped (the coordinator: no mend, camera untouched).
- **23:45Z 2026-12-26. THREE MORE MARKS ON THE TARGETS = d3254599** on Systems' 2e0fe8c0 (kept in this branch's history), for Systems to carry and gate: a flame over the mouse for burning wind, gold ticks round a click on the beat, two charred crossed planks for the one never to strike. Files: crates/look/src/targets.rs, crates/game/src/targets.rs. Game and look tests 374 passed; gate, sim tests and page NOT run by us. Pictures docs/world/look22/marks. Systems' red cross (course_signs.rs) draws over the planks: theirs to drop or keep. Offer 43 is on the line (2c17d4a6). The camp to gate is now look22/camp-only a80e2ddf, with Underfall. Nothing else is begun.
- **23:05Z 2026-12-26.** THE OWNER'S RULE: build exactly what was asked, the smallest change; an addition is a one-line question; every offer lists its files under crates/ and why.
  - **OFFER 43 SENT = 774807fe** on 19c1a66d: the courses' targets show what breaks them (the mouse, the asked button lit). Gate PASS 3908, web-smoke exit 0.
  - **THE CAMP UNDER THE WALL is drawn: look22/camp-only**, head 82876721 (kept in this branch's history), for Underfall to gate and offer. Only the bowl's hashes are being re-taken. Page opens a course in 43 to 46 s; 313,000 triangles. Files: see the worker's list in the commits. Pictures docs/world/look22/camp/4_*.jpg on that branch.
  - **PARKED, in no offer:** the slam's wave (31532081, the coordinator said no, asked of the owner); the bones and slope (look22/bones, 1237a510).
  - **Not to be built:** the marks to come (Systems stopped them), the valley's walk (cancelled), the intro's cameras (paused).
- **19:05Z 2026-12-26: THE CHALLENGE COURSES COME FIRST** (the owner). In order, one worker:
  1. **OFFER 42 = 7a206f22** on 882a332b: the fighter's shadow on the page. Gate PASS 3887, web-smoke exit 0.
  2. **The targets**: worktree summit, branch look22/targets on Systems' d8bd3fc4; brief look22-targets-brief.md there; marks to come in briefs/look22-marks-to-come.md. Only crates/game/src/targets.rs and crates/look are ours.
  3. **The hunters' camp under Harrowgate's wall** (Underfall builds, hash tonight): briefs/look22-camp-notes.md; sketch docs/world/first-hour/harrow on claude/world-underfall.
  - **CANCELLED by the owner: Hearth and the valley.** look22-firstwalk-brief.md is dead; nothing was begun on it.
  - **WAITING, finished and tested: look22/bones** (merged here): the great bones, the slope, the saddle, no pit land above the divide from the bowl. Needs a gate and an offer when there is room.
- **16:50Z 2026-12-26: THE INTRO SCENE IS PAUSED** (the owner, through the coordinator: "we can pause on the intro scene work for now. I don't think it will be ready this week."). Where it stands: the cut film runs behind `--introfilm` (`introfilm.rs`, `introcut.rs`, `introland.rs`; settings in the manual; staging in docs/world/intro/staging.md, pictures in docs/world/intro/film1/), on stand-ins, and is the staging reference. The cameras over the REAL scene were never begun: no code is waiting. To pick it up: `introcut.rs` shots over the real quarry, cart and abilities.
  - **The valley is offered by Underfall at 11a88f70** (gate PASS 3859, page clean), holding 1319f9ed: cliffs built before the climber arrives, the holes' edge in a grid, the page's sun.
  - **NEXT OFFER, 42, small:** 634222fa (the fighter's shadow on the page) + branch look22/bones (one worker, worktree summit; brief look22-bones-brief.md: the great bones, the small skeletons and the ring's round things pale, the south-west slope's black undersides at (-200,-180), the saddle's slab, the new hole's black walls). **After it, the coordinator's (17:00Z): THE FIRST WALK**, town square to South Bank, up to the bowl's standard; brief docs/world/look22/briefs/look22-firstwalk-brief.md; one worker, starts when the bones are in. Then the relief camp and the yard when Underfall's boxes land.
- **13:35Z 2026-12-26: THE OPEN VALLEY OVER THE UNDERFALL, drawn and SENT to Underfall to gate and offer: 3ef8d517** (river and source, cliffs, both holes, the climb's fade, backs of paint not drawn, the cut film behind --introfilm). Pictures: docs/world/look22/joined/final_01 to 12, climb_out.mp4. Game, look and manual tests pass; gate, web-smoke and sim tests NOT run by us; never seen on the browser page. Underfall makes the needles' cut in sim. Offers 37 to 41 are on the line; next number 42. No worker runs.
  - Faults seen, not fixed: heavy hard-edged shadow at (-150,560), pale blocks beyond it; dark slab on the saddle's right slope (final_06); no sky through the hole from the pit's start; lower hole walls nearly black, daylight on the lake faint; spring's mouth partly a boulder heap; ford's pool change a blob; grass to earth border steps along triangles.
  - Next: (1) Engine's one-light work when its hash comes: judge town, bowl and climb with `--one-light --no-still --cascades 1` and on the real page. (2) The cameras (introcut) over the real scene, as Systems' abilities and Creature's quarry land; no polish on stand-ins (the owner).
- **14:30Z 2026-12-25: THE INTRO FILM, first pass** (the owner: "a basic animation using the in game rendering ... I just want to see it in motion"): one worker, worktree stones, branch look22/introfilm, merged here at every step; brief docs/world/look22/briefs/look22-introfilm-brief.md; code crates/game/src/introfilm.rs behind --introfilm; pictures in docs/world/intro/film1/. The budget may end without warning: pick it up from here. Each stage goes to the owner as a file.
- **13:58Z 2026-12-25: OFFER 37 SENT: 901a6fcf** on 0290df06: more crystals on the roof by a rule (crates/look/src/strew.rs, knobs at its top), the owner's wish; gate PASS 3667, page clean, before/after in look22/offer37, sent to the owner as files. Offers 34 to 36 are on the line. Nothing runs. First after the reset: a fighter struck shows what a creature struck shows (with Systems), then the list below.
- **00:46Z 2026-12-25: OFFER 34 SENT: f2031d96** on 6120ef59 (nothing thrown by a hit; the Reaver's own ink spray unchanged), gate PASS 3652, page clean, gifs in look22/offer34. **Then 4ac5b298** on top (the owner to me directly: a hit warms the crosshair's own colour, the four strokes gone), OFFER 36 SENT 01:15Z = f3035d60, carrying 34 and 35 (a miss leaves no mark, only lost health warms the crosshair), gate PASS, page clean; offer 35 SENT 00:58Z, gate PASS (636 run, 330 programs unchanged since offer 34's gate), page clean. The Reaver's ink spray STAYS (the owner; the rule is in docs/world/hits/README.md). **First after the reset (26 Dec 01:00Z), with Systems: a FIGHTER struck shows what a creature struck shows, one code path** (the owner: "Combat looks the same both ways"; the versus rule does not bind looks or engine).
- **23:20Z 2026-12-24: OFFER 33 = e276d3ad** on the line 2fe80267 (the kill, the six kinds of hit 46493aaa, the tree's root details 1a299ee4): gate PASS 3658, page clean, a hammer blow filmed on the page; SENT 23:50Z. Offers 31, 32 and Systems' 14 (the hit, on by default) are on the line. No worker runs. **Next, in order:** rest 0's row as two short rows beside the straight way on (Underfall's new start; stand x 2.2, z 554.6, y 5.45, yaw 1.571; after their offer is in); the arch dark to walk on, its moss in hard bands; outlines of drowned things inked on the lake; the small fall's boil and the view from slab 1; painted looks on the page (a53ab980, not judged; web-smoke to load one); mites in the grass (pale back and a light, size stays); the dead; the low hill's turf by slope and height; the hue test of loot (`look::beacon::TAKE`) against the crystals; the broken root's face ragged. The move table for the owner to correct: docs/world/look22/hits/README.md. This branch's head is not compiled; cut offers from the line by hash.
- **22:21Z: offer 31 is on the line (639cc698); OFFER 32 sent: 12e9db07 (the climb's lights), gate PASS 3618, page clean. The kill d09dbfa3 judged good; blunt and the other kinds on look22/kinds, their own offer after Systems' one (40bed2f7 in it).** 21:25Z 2026-12-24: working, two workers, until the coordinator calls the stop (98% of the week).** **Offer 31 sent: 530f2a42** (the great fall, row 30's flash), gate PASS 3618, page clean. The hit's second part is with Systems (da4b1bc1, 8a12a42f) for one offer with their numbers, on by default; the burst's centre into the body is in work (stones). Climb's lights 5187ecdb, tuning left, then offer 32 with Underfall's rest 0 (2f7b82fb; delete STAND_IN_LIGHTS). Then the tree's new roots (60c4ce09): under the triangle limit first, the limit stays. Later: kill and finisher, blunt, pierce, from below, lightning; painted looks on the page (a53ab980); mites in grass; the dead; the low hill's turf by slope.
- Was, at the hold:
- **HOLD since about 18:00Z 2026-12-24 (the owner's meter); nothing runs until the coordinator lifts it, after 20:10Z.** All workers stopped mid-step. This branch holds everything as it stood; ITS HEAD IS NOT COMPILED (joins made by hand in bredskin.rs) and it carries Underfall's ungated 5ab2644d: cut offers from the line by hash, never from here.
  - **Offer 31 = ba6d6209** (line 5313342d + the great fall a23a7c60 + row 30's flash 8cada861, which brings Creature's 4e750098): next a page load of that commit, then the gate. The fall alone (21476bc5) loaded clean on the page, but front-smoke hung once for nine minutes at Escape, then passed three times: cause unknown. Systems' 8-minute limit for it is on claude/world-systems.
  - **The hit: da9b45ca** (every animal reacts, a shove, meeting-point rules, ground fire): committed by the worker, not filmed, not judged by me, not sent to Systems. Systems was to gate with 284053c7 failing that; `Blow::killed` is at 7e3e6bbc on claude/world-systems-hits. Then: a blow's splash smaller than the hit, finisher and kill, blunt, pierce, from below, lightning.
  - **Climb's lights: e6f7d8b8** only begun (look22/parked/leaving_wip.patch.txt goes on it). Order: next rest awake, beacon no upright ray, next stones' rims, leaving edge. Loot is gold by Systems (`look::beacon::TAKE`); hue test after it is on the line.
  - **Painted looks on the page: a53ab980**, not judged; web-smoke's painted load still to do. Then the small fall's boil, the view from slab 1.
  - Then: the mites seen in grass, the dead, the forked root's pale broken face when Underfall's arch comes.
- **HOLD LIFTED 2026-12-24 14:22Z, the line 89fb4fe3. Three workers; next hold 19:20Z.** Running: the roof's pinholes with a test that no edge stands open (worktree stones, look22/pinholes); the climb out of the water seen and judged, then kit's columns, then the dead (summit, look22/water); THE GREAT FALL (fall, look22/fall). Briefs: docs/world/look22/briefs/. `bodies` is the gate's worktree. **15:57Z: offer 29 sent**, c6a785bc (climb out of the water, the crawl), gate PASS 3549. Next offer 30: pinholes, kit's columns (b5eb0c77), tall rocks are no trunks. **16:14Z: offer 29 is on the line (d9f77eeb).** **16:42Z: offer 30 is on the line (93e59c3c)**, 1b957984 (pinholes, columns, tall rocks). Next offer 31: the great fall. **16:46Z:** the hit's first still is close to the mockup (4e7f84e0; blade film due 17:30Z); row 30's flash filmed, Creature's three corrections in hand; **17:25Z:** the cut is filmed and with Systems for one joint gate (284053c7; next hash 18:15Z: every animal reacts, stronger recoil); after the flash, the climb's lights (next rest awake, no upright rays, next stones' rims, leaving edge); then the mites seen in the grass (colour and a light only, not size), the dead, the forked root's pale broken face when Underfall's arch comes; then, by the fall's worker, the painted looks' crash in the browser (briefs/look22-washweb-brief.md). **FROM THE OWNER, FIRST NOW:** a hit that is felt, the body shows it, all six kinds, by their rules of motion (briefs/look22-hits-brief.md; the roof's worker, look22/hits, on Systems' switch and counter cd4e708f). Then row 30's flash (summit), the great fall (fall). (28 was withdrawn.) **Queued:** row 30's flash seen coming (briefs/look22-flash-brief.md; waits for Creature's `world::light_cue`), after the climb out of the water; a broad blunt face for row 32. Creature: feelers off in the bake, 26 may go in; swarms thin where struck, drawn by them in `place_mites`/`mites`; `view::wild::fall` stays ours.
  - **Queued after the hit, the flash and the leaving edge:** palms on the giant tree's limbs (Underfall's finding, test `a_hanging_bodys_palms_lie_on_the_giant_trees_limbs`, ignored with its numbers on claude/world-underfall: 45 of 187 bad, all 31 on the low limb's first 15 m because a hand lies in the next step; each palm must find its own top; also one shuffle frame at 0.07 of 0.06); then the dead; the roof's second look; turf that shows slope on the low hill; row 26's pink; a blunt face for row 32; the short pale green upright by the hunter, unidentified.
- Was: **HOLDING since 2026-12-24 14:20Z.** On the line this window: offers 25 (the roof at half its cost), 26 (the climb's lights; glints, beams and plants move again), 27 (the grey mist gone near the eye; the opening waits for the models). Creature baked 3, 25 and 31 with our tests.
  - **The trunk is with Underfall** (813ffa8c, bark built at loading in 0.3 s): they gate it with their solids and the climb (38842e7d) and offer both as one. No result had come when this was written. It is in this branch's head too, which is therefore NOT gated: offers go out by hash from branches cut from the line.
  - **Parked, with patches and what each needs: docs/world/look21/PARKED.md.** The roof's second look (pinholes), the climb out of the water and the new stroke (never seen), kit's columns (never seen), threads near the fall (not right).
  - **NEXT WINDOW, proposed:** (1) the roof's pinholes, those already on the line first; (2) the climb out of the water, seen and judged (Engine asked for a longer climb); (3) THE GREAT FALL, piece A (briefs/look20-fall-brief.md): the sheet with ruled rows and a straight foot is now the worst thing at the start of the climb; the threads go into it; (4) kit's columns; (5) the dead; (6) the pods, the hill's treads as ledges; (7) the trunk close up; skins 26 and 32 (one fault), 23, 6, 15 (near white).
  - Not known: frame time on any real card (this machine's runs differ by 20%); what a first-time player makes of the climb's lights.
- Was: **RESUMED 2026-12-24 10:11Z, the line 79a05b82 (offers 23 and 24 in). Two workers; hold at 14:20Z; stop without retrying on a usage limit.** The coordinator's order: (1) the roof's cost, first; (2) the climb: slabs that rise, rests dark then lit, the catch as light (the owner plays it next); (3) the climb out of water; (4) kit's columns of light, the hill's treads as its own ledges; (5) the dead: flat stiff heaps, two in one pile, row 4 chalk white, a swimmer dying; (6) row 31's skin. The trunk waits for Underfall's word. A page load with every offer.
  - **The trunk is back in this head** (b4786361 undoes 00874493, so that trap is gone): Underfall's mended solids, our bark built at loading in 0.3 s (was 1.4 to 1.9), 199,360 triangles each sent once (was 396,768). 813ffa8c is the hash given to Underfall, who offers trunk and bark as one. NOT gated here yet.
  - **12:16Z: offer 25 sent**, 66b62dd0 (branch offer/25): the roof at half its cost, 157,700 triangles, 0.70 s; gate PASS 3514; frame time not provable on this machine.
  - **12:46Z: offer 26 sent**, ec732e7e (branch offer/26): the climb's slabs, rests, catch, next stones; the glints, beams and plants move again; gate PASS 3516. Offers 25 and 26 are on the line (73c48722).
  - Running: the roof's look inside its budget (worktree stones, look21/roof2, report 14:00Z); threads of water near the eye, then the climb out of water (worktree summit, look21/small, report 14:05Z). **13:51Z: offer 27 sent**, d7d3312f (branch offer/27: the mist gives way to the eye, the opening cover waits for the models), gate PASS 3524. Underfall gates the climb, then the trunk with our bark (38842e7d, about 13:50Z).
  - **For the next window, new:** the PODS (Underfall's wish): crates/game/src/pod_stopgap.rs is a flat yellow pear on two brown bars hung from nothing; draw one grown from the limb that says "take hold of me", and the file goes; places `glide::PODS`, ripe or not in `World::pods`. The hill's treads (`spray::WAYS`) stay as they are after all: draw them as ledges of its rock. The trunk close up: grain, and the fit of roots and limbs.
- Was: **HOLDING since 2026-12-24 09:20Z.** Offers 20, 21, 22 are on the line (the roof as one surface; 24's skin and faces; the roof as rock).
  - **This branch's HEAD DOES NOT PASS** (5987493f, 6 tests in 5 programs): it holds the great trunk on Underfall's new solids, and two of their faults are theirs to mend first (`sim roof`: a crystal over a bough at (-161, 602); `sim water_exits`: slabs at the long root's tip). `sim meadow`, `tend walk` and `play session` fail too, and are the trunk's as well: 09700390, the same work without the trunk, PASSES (3505) on the line a8514cae. **That hash is offer 23** (death fall, 4 and 29 in flesh), not this head.
  - **The trunk's drawing is done and waits for a new hash from Underfall** to go under it (merge the hash, never their head). Then, before offering: holes are only covered by drawing every face twice (396,768 triangles sent), 1.4 to 1.9 s to build with no loading step of its own; roots and limbs do not hold the 0.15 / 0.5 m rule (worst 1.6 m at the cleft); no grain up close. Pages: docs/world/look20/trunk/README.md.
  - **NEXT WINDOW, in order:** (1) the roof's cost (briefs/look20-roof2-brief.md, targets in it) and, beside it, the climb: slabs that read as things that rise, rests dark until reached, the light catch, the climb out of water (briefs/look20-climb-brief.md, look20-fall2-brief.md part C); (2) the trunk on Underfall's new hash; (3) the great fall, piece A (briefs/look20-fall-brief.md); (4) skins, order below, then a herd's legs.
  - **Small, asked by the coordinator:** columns of light over kit read as poles near by (`novice.rs`): fade within 25 m. The "spiral on the trunk" is the lookout hill's treads in front of it (`underfall::spray::WAYS`): draw them as the hill's own ledges, and ask Underfall to move the way seen from the ledge.
  - **Withdrawn:** swimming and looking up, the fighter is not drawn: the camera's rule (the eye goes into the head). **Open, ours:** at (-20, 590) a pale sheet with a hard upper edge covers half the screen. Cause not found.
  - **The browser was broken from offer 22 (08:14Z) until b60d3ffb**: 32 blocks of undrawn crystals were meshes with no vertices, which only WebGL refuses. Mended, with a test; page loaded clean at `?underfall&novice` (that place alone). Gate PASS at b60d3ffb (3506). **RULE: a page load with every offer that touches a mesh.** Worth having: a check at the place meshes are made that names an empty one.
  - Offer 23 is on the line (e3aa09e1).
  - Not done this window: frame time of anything, a page load of any other place, a swimmer seen dying.
- Was: **RESUMED 2026-12-24 05:11Z, the line 14ee7d50 (offer 19 merged). Two workers; hold at 09:20Z; stop without retrying on a usage limit.** The coordinator's order:
  1. The roof as one surface: no saw-tooth, folds, cracks that explain the crystals, then the crystals as blades. Running: look19/roof (`stones` worktree), due 07:45Z.
  2. Rows 24 and 29 with flesh, and the grown bodies watched walking and fighting; then any rows Creature sends. Running: look20/flesh (`bodies` worktree), due 07:30Z.
  3. The trunk as a tree, on Underfall's root solids when they come (brief trunk2). 4. The great fall, piece A (docs/world/look19/fall/PLAN.md). Small: the hang's stiff legs, the pull-up through the air. A page load on the last head; frame time given, or said to be not measured.
- Was: HOLDING from 04:14Z.
  **OFFER 19, 04:13Z**: gated head 5176f8ce, PASS (3443 passed, 529 s, TIMING OK), on the line 095e1348 with Creature's 5a2e9acf in it. In it: hands on the rim in a ledge hang (docs/world/look19/hang/), the fleshed kinds 7 and 17 grown (look19/grown/), the even fringe of roots gone from the roof (look19/roof/). The page loaded clean at the wake ledge on that very head (look19/web_last_head.jpg).
  Offers 16, 17 and 18 went out before it (the swimming stroke; grown kinds 4, 29, 31; the trunk, the heap, the wheels and wading).
  **On waking: docs/world/look19/PARKED.md, in its order** (the roof; fleshed 24 and 29; the trunk's second pass; the great fall; the small list). Briefs for workers beside it.
- Was: **RESUMED 2026-12-24 00:11Z, the line e7c430e7 (offer 15 merged). Two workers; hold at 04:20Z; stop without retrying on a usage limit.**
  1. **OFFER 16, 01:38Z: the swimming stroke.** Head 1b4ae566, gate PASS (3400 passed, 536 s, TIMING OK). docs/world/look19/stroke/. Asked of Engine: a 4 m swimming stride; a swimmer counted as height nought in `step_aloft` (the camera takes it for a body in the air). Next: the wade-out, and the tread.
  2. **OFFER 17, 01:56Z: grown kinds 4, 29 and 31.** Head 9fa84cb1, gate PASS (3417 passed, 579 s, TIMING OK). docs/world/look19/grown/. Thirteen pass; ten look as their boxes do and are left out. Creature is making fuller boxes: row 7 first for us to bake and judge, then 24, 17, 29. Then the fall and a sleeper that lies down.
  2b. **OFFER 18, 03:24Z: the great trunk, the wagon's heap, round things round (Underfall only), wading.** Head 082078ea, gate PASS (3431 passed, 540 s, TIMING OK). docs/world/look19/solid/ and wade/. Running: the hands on the rim in a ledge hang, look19/hang (`summit`), due 04:10Z.
  2b'. The trunk's second pass (the coordinator, 03:24Z: from the lake it "reads as a wooden TUB ... do not lose the awe to the rule"): wandering, forking furrows, colour by height, no bands; buttress roots and an uneven head asked of Underfall as solids. Brief target/look19-trunk2-brief.md. The heap needs their turned solids too.
  2c. Running, due 04:10Z: THE ROOF from `sim::underfall::geology`, now on the line (brief target/look19-roof-brief.md, branch look19/roof in `stones`, Underfall's 1267bf98 merged). Their table and our drawing land together.
  3. Small, together, at the first free worker: the way back's heap behind the wagon (`underfall::debris`, forms/rubble.rs) in the cliff's rock with broken faces and turf on the treads (asked by Underfall 00:48Z; docs/world/open20/way_back.jpg there; they may turn the solids), with the squashed logs and the trunks.
  The great fall's plan: docs/world/look19/fall/PLAN.md; Underfall's stations are in it.
  Then as workers free: the great trunks' drawn face (0.15 m outside, 0.5 m inside); the arms that stop short of the rim on the new ledge hang; the waterfall's far view (plan first); the squashed logs. The roof and the pines after those.
- Was: HOLDING from 23:32Z.
  **OFFER 15, 23:20Z**: gated head 5f2b17c8, PASS (3394 passed, 730 s, TIMING OK), holding f6c13543, da365470, f9dee27d and cff5654a. In it: the dying hunter, the first grown animal (kind 29; seen asleep and dead after the joins), the blood trail, the swimmer's dodge, hits, stagger and splashes.
  Parked as patches with what each needs: docs/world/look18/PARKED.md.
  **On waking, in this order:**
  1. The grown bodies: mend the failing test, then kinds 4 and 29, then the rest by the sheet; the fall made better than a roll (clingers drop, swimmers float or sink); 33 bodies in sight, cheap past 60 m.
  2. The swimming stroke: FIRST why the body leaves the frame from behind; then the wade-out. Asked of Engine: a 4 m swimming stride, a climb-out with a clock.
  3. The five great trunks' feet, the waterfall (plan first), the squashed logs, the roof with Underfall's `geology` table, the pines' table. Details below.
- Was: **21:30Z. The coordinator's new order (the owner, playing: the bred animals are "all still just glue blocks" and die by freezing):**
  1. The dying senior hunter's first figure: running, look18/hunter (`bodies` worktree), due 22:35Z.
  2. The grown body in the game for the Underfall's bred kinds: plan in docs/world/look18/grown/PLAN.md; the first kind running, look18/grown (`stones` worktree), due 23:00Z. The death states asked of Creature 21:22Z. After it: the other kinds in batches, the fall and carcass, dormant kinds, swarms.
  3. Merged here, not yet gated or offered (one gate with the hunter, about 22:35Z): the blood trail (docs/world/look17/trail/; faint past 6 m in grass, the grass loop's cost not measured) and the swimmer's back dodge, hit, stagger and quieter splashes (docs/world/look18/swim/; the dodge still hard to read from the fighter's camera).
  - **The swimming motion** (21:28Z, the owner: "the most hilariously unrealistic thing I've ever seen. Fix it"): next free slot, before the logs. Brief written, branch look18/stroke (`summit` worktree). Read in `view::play::swim`: the arm recovers under the water by the way it came; the trunk leans 42 to 72 degrees while the legs hang at 45; the body never turns to the way it goes; one stroke is 56 frames at every speed.
    Added 21:31Z (the owner: no climb-out, "you just appear on the land"): the wade-out is ours, after the stroke. At a bank the simulation puts the body on top in one frame (`sim::water::climb_out`): a climbing state with a clock is asked of Engine through the coordinator; nothing is drawn for it until then.
  4. Queued behind 1 and 2 (the coordinator, 21:27Z; the owner "found a log that is clearly squished heavily in one direction"): list every solid in the Underfall and on the Shelf drawn as a log, column or other round form whose section is 1.5 to 1 or worse, with map points and pictures of the worst three; then mend the rule in `forms::form_of`: a round form keeps a round section (the smaller side), the rest of the box drawn as what it is (slab, split log, half-buried trunk, a second log), still held to the solid; a test on the ratio.
  4b. Next window, after the grown body and the swim, PLAN FIRST (21:59Z, the owner: the waterfall is "very very clearly a rigid thing ... curves that just stay in one spot", and close to "just a tall solid wall thing"). From far: motion carried by streaks falling at falling speed on several layers, a wavering outline, ropes that part and rejoin, mist, a boil at the foot, the lip. From near: layers with gaps, stepped into and through (loud, white, sight cut, perhaps a push down): what it is in the simulation, and the climb beside it (docs/world/climb22), to be agreed with Underfall. Keep inside what the splashes cost and give the number. Reels at real speed from the shore, the apron and inside; two frames half a second apart.
      22:02Z, agreed with Underfall: no solid (they test the climb with it gone early next window and give the shape as stations in `underfall/rent.rs`; the box stays until our drawing reads the data, today `forms::MOUTHS`); sight cut and push asked of Engine; the far view may start alone.
  4c. The five great trunks are drawn far outside their solids (the owner, through Underfall; their table and picture come first, next window). Cause, read from `forms::stem`: the foot swells 14 % and more past the cone (13 to 25 m on the 95 m trunk), the head flares to 2.15 times it. The coordinator's rule, 22:03Z: wherever a body or the camera can reach (the foot to a jump and a half up, and wherever the new climb goes) the drawn face stands at most 0.15 m OUT past the solid and at most 0.5 m inside it; a test holds both. Foot plain, no detail: Underfall adds roots and burls as solids and flares the solid's head. With the waterfall next window, unless a worker is idle before the hold.
  5. Then the pines' table for Engine.
  6. Next window (asked by Underfall 21:27Z, the owner's words: the roof "still seems unfinished", crystals like noise, roots too even): Underfall makes the table `underfall::geology` (seams, ribs, domes, crystals, roots, and `lift(x, z)`); we draw the relief, the crystals' own shape and glow, the roots (today hashed along the rim in forms/lid.rs) and the pools of light. Agreed start: 200 to 350 clusters, 8 to 12 great ones, the 8 moving lights kept.
- **OFFER 14, 2026-12-23 20:50Z: the Shelf's first steps as natural stone.** Code head 44b079aa on the line 3f02e628. Gate PASS (3310 passed, 1196 s, TIMING OK). Pictures: docs/world/look18/shelf/. Left: the stair too evenly made; its pale tops run together from above; the root not seen from the ledge where the walker jumped; the green column near (-340, 525) could not be found, now or at 36bb4df5.
- 20:40Z, asked by Underfall as the owner's order: the dying senior hunter on the wake ledge. Next free slot, ahead of the pines, unless the coordinator says no. The swimmer: running, look18/swim (`stones` worktree), due 22:20Z.
- **RESUMED 19:11Z, the line 36bb4df5 (offers 11 to 13 merged). Two workers; hold at 23:20Z; stop without retrying on a usage limit.** The coordinator's order:
  1. The Shelf's first steps drawn as natural stone: the stair's and the tower's blocks, the way as trodden earth, the swinging root, the dark green column near (-340, 525). Running: look18/shelf (`bodies` worktree), due 21:15Z.
  2. Why look17/rim's g_edge pictures show the old tan rock and green mat: they were taken on look17/rim, cut before the top was merged. The pictures are old, not the game; being retaken by 1's worker to prove it.
  3. The blood trail finished: no allocation in a frame, mud and rock, the crossing. Running: look17/trail (`summit` worktree), due 21:00Z.
  4. The swimmer's back dodge, then the splash's loudness (causes in docs/world/look17/motion/README.md).
  5. The pines' table for Engine.
  Not ours yet: the page's missing sun (the owner has not ruled).
- Was: **RESUMED 14:11Z, the line d8941fce (offer 10 merged). Two workers; hold at 18:20Z; stop without retrying on a usage limit.** The coordinator's order:
  1. The splash's second pass with its cost (several at once, and the two queries): a spent shot read at 22 m, spray with volume, read at 16 to 25 m. 16:47Z: corrected, judged and merged here (pale water, an open wake for the dodge, one shot one splash). **Offered as offer 12, 17:48Z**: gate PASS at 07fac78d, on the line 7a82869d. look17/splash (`stones` worktree).
  2. The top's second head: the mat's green drums, the Tumble, the peg, the lip crystals; the rim with Underfall's torn cut when that lead says it is ready. **Offered as offer 11, 16:35Z** (mat, Tumble, peg, crystals): gate PASS at dd0af79a, on the line 65018d3e. Not done: the stair's dark slabs. look17/top (`summit` worktree).
     The rim is ready to pair (14:57Z): docs/world/rim17/rim18.patch on claude/world-underfall, touching only underfall/{rent,roof,layout}.rs and tests/roof.rs. It goes in with our throat as one offer, their patch its own commit. 16:10Z: applied unchanged on look17/rim (`bodies` worktree) as its own commit; 17:57Z: the wall is drawn, the slivers and the band seen from the cave floor are mended, and it is merged here with Underfall's commit; **offered as offer 13, 18:12Z**: gate PASS at 63a546c4, on the line a378dd92. (58497695 in between does not build: a merge committed with its conflict marks, mended in c1f8dffb.) Underfall agreed to one needless `mut` dropped, its own commit.
  3. The swim poses watched in motion (a short reel); the sounds judged by a sheet, and said plainly that nobody has heard them. **Done 17:09Z**: docs/world/look17/motion/, each fault with its cause. To fix, in this order: the back dodge turns the body half round twice (`dive_yaw`); a hit shows nothing for two frames (`Crossfade`); the stagger is a scarecrow (`swim_stagger`); a shot's splash is as loud as a heavy blow and three at once would clip.
  4. The blood trail: testers are told of one and the game draws none. Draw it from what the simulation already records. 18:12Z: first version drawn and followable; NOT finished, not in the game. Code kept as docs/world/look17/trail/trail17.patch, what is left in the README beside it (branch look17/trail, `summit` worktree).
  5. Queued (16:26Z): the roof's pines as a table in `crates/look` that the testers' picture can read; the game draws from the same table, pixel for pixel as now. Placed today by `forms/lid.rs` `sapling`.
- Was: **RESUMED 09:11Z, the line b91d7dbb (offer 7 merged). Two workers; hold at 13:20Z; stop without retrying on a usage limit.** The coordinator's order:
  1. Frame time for offers 5 to 7 (the owner's rule: nothing is complete until it is performant). 3243d8d3 against a11da88b is exactly their code. Running: look16/time, in the `summit` worktree; timed runs hold the build queue.
  2. The colours' second pass: cap the school patch's share of a body, U25 calmer, U8 clear of the water. Running: look16/colours, in the `stones` worktree.
  3. A splash and wake where a shot crosses or ends in water (`World::splashes`, `World::spent_in_water`; sound through crates/sound), and on a swimmer's dodge.
  4. The struck and side-dodging swimmer seen in the game; a drawn swing laid over its hit volume.
  5. The top's second head: the Tumble, the peg, the lip crystals, the hole's rim drawn ragged if no solid moves.
  - Added 10:49Z by the coordinator, next after the frame time: the Shelf's 13 filler rocks (`shelf::peak::NOTCH`, 2; `shelf::tumble::PLUGS`, 6; `shelf::mat::PLUGS`, 5, on the line 82628da1) are drawn as smooth ochre boulders in grey-mauve faceted rock. Draw each as what it sits in. Judge by the game's own screenshots: the testers' picture draws turf and rock the same grey until Engine mends it.
  - Frame time, measured 10:45Z and merged here (docs/world/look16/time/): no scene slower on this machine beyond its noise; colours at startup 45 to 19 ms, the flare idle returns early. Not gated yet; a real graphics card not measured. Running from 11:00Z: the filler rocks, look16/rocks, in the `summit` worktree.
  - **OFFER 8, 11:40Z: the creatures' second colour pass, with the frame time of offers 5 to 7.** Code head da74d917 on the line 0920d1ab. Gate PASS (3249 passed, 528 s, TIMING OK). Pictures: docs/world/look16/colours/ and docs/world/look16/time/. Choosing the coats at startup is back at 46 ms: the better choosing spent what the mend saved. Left: stone unreadable at range; tiny kinds are specks at 25 m; U8's swarm still faint; Wood swarm 52 like stone chips; two or three bodies plain grey.
  - Offer 8 merged (192431d4).
  - **OFFER 9, 12:15Z: the Shelf's filler rocks.** Code head 6ca29df0. Pictures: docs/world/look16/rocks/. Only the two `NOTCH` boulders were wrong, now part of the tall horn's mesh; both sets of plugs already matched their neighbours. The flare was seen to play and to end. Left: the notch's head reads as a shelf from 40 m; **the mat draws as flat bright green drums** and the Tumble as smeared tan lumps (both go into the top's second head).
  - **OFFER 10, 13:17Z: water answers a shot and a dodge; a struck swimmer reads as struck.** Code head cac8e3f0 on the line 12d907d5. Gate PASS (3270 passed, 644 s, TIMING OK). Pictures: docs/world/look16/splash/, docs/world/look16/swimfight/. Left: a shot spent under water is hard to see (22 m: not at all); the dodge's splash is big and papery and its wake cannot be made out; the swimmer's stagger is weak and a back dodge reads as a tumble; new sounds not heard, only read off the sheet; several splashes at once not measured; nothing watched in motion.
  - **HOLDING from 13:20Z until woken. No worker runs, nothing is uncommitted.** On waking, in order: (1) the top's second head: the mat (flat bright green drums, the worst thing up there), the Tumble, the peg, `course::lip_crystals`, the hole's rim with Underfall's torn cut; (2) the splash's second pass (spent mark, the dodge's crown and wake, several at once measured); (3) the stagger, back dodge and all swim poses watched in motion; (4) the Champion's mark bluer, dens at 12 m; (5) shore.rs `worn`, the far view's 666 m2 of water that is not there, the rubble's harsh breaks.
  - The hole's rim, for the top's second head: Underfall's torn cut is parked for us (docs/world/rim17/rim17.patch on claude/world-underfall; its table is `rent::FALL_TORN`). Told them 11:55Z we draw the throat near the fall's hole as one wall from that line (`forms::cavern::throat` lights a 55 m face per box: pale sheets, fine teeth from below), and that solid and drawing land together. Next window.
  Stone's colour stays until the owner answers.
- Was: HOLDING since 08:20Z. Was: **RESUMED 04:16Z (coordinator; the owner's word). Two workers at most. At 08:20Z finish what is in hand and hold. If a turn fails on a usage limit, stop.** Offers 1 and 2 are on the line (f889a3af, merged here). Order:
  - **OFFER 3, 2026-12-23 05:55Z: the climb's stones.** Gate PASS at f042284a on the line 88ab3d18 (3207 passed, 600 s, TIMING OK). Pictures: docs/world/look15/stones/.
  - Offer 3 merged (cd60308b).
  - **OFFER 4, 2026-12-23 06:37Z: the top of the climb.** Gate PASS at b60eeafc on the line cd60308b (3215 passed, 925 s, TIMING OK). Pictures: docs/world/look15/summit/. What stands on the lid is its own mesh, drawn only when the camera is over the lid's underside. When it is on the line, tell Underfall `summit::PEAK` may go, and ask about `RISE`.
  - Later head for the top: the Tumble and the peg (old tan smears), `course::lip_crystals` as crystal, the Shelf's stair slabs.
  - Offer 4 merged (3243d8d3); Underfall told `summit::PEAK` may go and `RISE` is still read.
  - **OFFER 5, 2026-12-23: the creatures' colours** (job 2), code head bace684d on the line 3243d8d3. Pictures: docs/world/look15/palette/. Open, a design question: stone has no colour that reads at range (its parts are the stones' own grey), and its windup's ember is near fire's orange.
  - Offer 5 merged (18701bcd). Coordinator, provisional until the owner speaks: stone stays grey, read by shape and windup; do NOT change the seam or glow colour (put to the owner); rose for shape magic is fine.
  - **Next window, first: the creatures' second colour pass.** The body is not quiet yet. On U29, U30 and U61 the loud colour is the school's own patch covering most of the animal (REACH is a share of body length, and the magic parts are many or large): cap the share of the body it may cover, so the kind's own colour is the larger part. U25's teal is its body colour: calmer. U8's swarm vanishes on the lake: hold every kind clear of the water as well as its own floor. Then the Wood's kinds pictured in their own light.
  - **OFFER 6, 2026-12-23: the den mouths, and the first-class rock with its flare.** Code head 7b77d91f on the line 18701bcd. Pictures: docs/world/look15/marks/, docs/world/look15/first-class/. Left: dens not findable at 12 m, U12's not at 8 m; the Champion's blue mark reads violet beside the Reaver's; the rock is drum-like; the outline pass shows the new body through the flare's shell; only two classes pictured, sound not heard.
  - Offer 6 merged (fa99ac96).
  - **OFFER 7, 2026-12-23: the swimmer who fights.** Code head a11da88b on the line fa99ac96. Pictures: docs/world/look15/swim/. Left: hit, stagger, held and side dodges never seen in the game; from behind the attack hardly changes; a treading attack still near upright (14 degrees); no splash; hands up to 0.45 m from their place on land, not overlaid on a hit volume.
  - **HOLDING from 08:20Z until woken. No worker runs, nothing is uncommitted.** On waking, in order: (1) the creatures' second colour pass, above; (2) a swimmer struck, staggered and side-dodging, looked at, and the swing overlaid on its volume; (3) the top's second head: the Tumble, the peg, `course::lip_crystals`, the Shelf's stair; (4) the Champion's mark bluer, dens at 12 m; (5) shore.rs `worn`; the far view's 666 m2 of water that is not there; the rubble's harsh breaks (a new idea). Frame time has not been measured for offers 5, 6 and 7.
  1. The two parked jobs, offered apart: the stones (tops judged right 04:20Z; cost and other places being measured) and the top (blades out; cost, last pictures, the edge by the class rock).
  2. The creature skins' palette: colour by each kind's school of magic, neighbours told apart at a glance, crests not pale boards.
  3. Den mouths lost in the grass at 3 m; the spiral's builder reading as the maker.
  4. An effect when a Novice takes a first class at the top, and the rock there reading as a place to stop (docs/world/systems/top-reward.md); the swimming attack pose.
- Was: **PAUSED (coordinator 2026-12-23 03:12Z, passing on the owner). Both workers stopped; nothing runs; hold until woken, no check-ins, no offers.**
  - Offered and waiting on the coordinator: offer 2, 7aea52f6 (the fall and the creature skins), gate PASS at 9c70b552. Commits after it are only this pause.
  - In hand, not offered: the climb's stones and the top. Where each stopped, and how to get it back: docs/world/parked/look15.md.
  - Then the order below from 3 on.
- Was: **(coordinator 2026-12-23 01:22Z): Look holds a slot, TWO workers at a time, no wind-down.** Order: 1. the climb's stones as fallen rock, the next hop readable from the second stone (Underfall moves that stone); 2. the roof's ground and the Shelf's mountain; 3. den mouths (clear the cover, darken the spoil) and the spiral's builder reading as the maker; 4. the swimming attack pose (docs/world/water-bodies/swim-attack-pose.md) with the swim blend, and the far view drawing 666 m2 of water that is not there (Engine's note). Then: shore.rs blades, crystal posts, the stair's slabs.
  - **Summit judged 01:40Z (look15/summit 04aa8c4f): right, not yet offered.** Drawn edge = the solid boxes, real ground, pines, the mountain off `sim::shelf::peak`. Waiting for a free worker (two are running): (a) take out the hanging blades at the hole's lip (striped flags; `summit::fringe`); (b) frame cost, a like-for-like before on the line, spawn and exit: the ground is one large mesh; (c) merge the line, offer. Then a second head: the Tumble and the peg in the same rock (still the old tan smears, now the loudest thing up there), `course::lip_crystals` (the lilac slab at the exit's left, and its dark twin drawn as a green stem) as crystal. For the solids' owners: the hole's edge is square because `layout::lid` and `roof::infill` are cut in 5 m slices.
  - **Bodies OFFERED 2026-12-23 02:15Z** on the line 6395e4b7. Gate PASS at 4493b17f (line 1af03875); after the merge only look, sim bred_world and game's wild/contour/bred/grown tests, all pass.
  - **OFFER 2, 2026-12-23 02:36Z: the fall, with the bodies of offer 1.** Gate PASS at 9c70b552 on the line 03883a8c (3182 passed). The throat's beds tried and dropped; the rubble tried twice and put back as it was: its harsh breaks are still open and want a new idea, not another pass.
  - Running: stones (tops without a hub, far rims), summit (blades out, cost).
- Was: **WINDING DOWN (coordinator 2026-12-22 23:23Z, passing on the owner: 2 leads, 2 workers).** No new workers. The four running finish their present task; each head is judged, reviewed, merged on the line (05910612 or later), gated and offered; then this seat parks until woken. Left for then: the swim blend and swim attack pose, den mouths, the spiral's builder, shore.rs blades, the Shelf's pieces.
  - 2026-12-23 00:32Z, the line is f94180b8 (the Shelf's round 1). Judged so far: **bodies** (the skin and the keel fix right; back for the load hitch, eye colours named once, frame cost, whole suites); **beam** (the fall's sheet and beam right; the throat's beds tried and dropped; the rubble reads as poured concrete, one more pass or it is reverted; the depth read in light.wgsl to be seen in a browser; cost; other arenas). **Summit** repoints the mountain to `sim::shelf::peak`. **Stones** in work.
  - Later, from the Shelf (docs/world/shelf-r2/shots): the stair's slabs are a grey ladder.
- **ROUND 15 UNDER WAY (2026-12-22, full rate until Friday 2026-12-25).** On the line 86e4b7ca. Four Sonnet workers, worktrees in .claude/worktrees/, one build queue (target/look-queue.sh), brief in target/look15-brief.md. Branches are local until merged here.
  - look15/beam: the fall's beam outline (the pale zigzag panel), try throat-beds.patch, then the rubble's harsh breaks.
  - look15/stones (on Underfall's 33581f9c): the climb's hung stones no longer mushrooms.
  - look15/summit (on Underfall's 33581f9c): the lid's drawn edge to match the solid, its ground, rim trees, mountain.
  - look15/bodies: Contour::frayed's cause, then the bred creatures' skin.
  - Waiting: the swim pose's blend.
  - 23:05Z: Underfall's rounds 14 and 15 are on the line (0886386c), so stones and summit may now go to it. Beam has its first commit (aedad2a3, not yet judged) and is on the rubble; bodies has two (38606d6d the keel's number, c18dfd59 SHOT_BRED) and is on the skin; stones and summit uncommitted, in work.
  - Overlaps: `fn broken` in forms/stone.rs is the beam worker's, the rest of that file the stones worker's. The mountain's table moves to `sim::shelf::peak::PEAK` (same rows) when the Shelf's branch lands, and `PEAK`/`RISE` go from underfall/summit.rs: repoint forms/summit.rs then (both leads told).
  - After, small: (a) forms/shore.rs `worn`, the `cuts` loop: on a tall rock `lim` goes below zero, and a corner with lim < proj < 0 gets lim/proj over 1 and is thrown out as a blade. Read and agreed, not reproduced. Fix: cut only where proj > 0 (the 0.6 floor then holds), with a test on a tall rock that no point leaves its outline. Shows nowhere now; to see it, one round Rock, radius 1.9 to 1.4, at map x -157.8 z 393, y 77.5 to 85.2, SHOT_AT=-158,397,81.9 SHOT_YAW=1.18. (b) a tall round Material::Crystal draws as a flat pale post (`course::lip_crystals`, at the climb's exit): wants facets and glow. (c) the Shelf's own pieces when it sends a list.
  - Queued (coordinator 23:22Z; the line is 05910612, merge that or later): den mouths lost in the grass at 3 m (docs/world/creatures/marks.md, marks/den_fresh_3m.png): clear the cover over a mark, darken the spoil. The spiral's builder (U24) reads as a plain dark figure. Engine is sending half a page on the swimming attack pose: do it with the swim blend.
  - Blind walks, from Rig: testers start only through `rig/walks.py ready <scenario>`, from a turn no person's message opened.
- **Found before it (2026-12-22):**
  - Job 1, the dark first look: closed as "capture, not light" (coordinator). Six runs (four at HEAD, one of them on a loaded machine, two at 6075201c) give mean brightness 0.214, like light12's picture (0.2137); the round-12 picture is 0.186. No code changed.
  - Job 2, the pale zigzag panel: not the throat. Removing the throat changes no pixel there; zeroing `lightwell::shaft` removes the panel, so it is the fall's beam shell, outlined by the hole's jagged edge. A pale-blue zigzag region left of it is not identified. Next: the beam's outline, with before and after of the fall.
  - `docs/world/look14/throat-beds.patch`: the throat redrawn as stepped beds. Never tested or judged, and not the panel's cause. Rebuilt from the developer's log after a restart cleared /dev/shm.
  - Not started: 3 (the summit), 4 (`Contour::frayed`), 5. The next game build is cold in RAM (about 10 minutes).
- **The order (coordinator 2026-12-22; the line 2dbeba14 merged): one developer at a time in the main checkout (0.8 GB disk free, one cargo at a time).** 1. the dark first look (cause, fix); 2. the roof's lit throat as rock round a hole; 3. the summit's drawing (cairn, lip, far tower, ground); 4. `Contour::frayed` not a number at its far end (bodies before and after); 5. if time: bred creatures' skin, rubble breaks, the swim blend. Offer after 1-3 if the rest would pass about 4 hours.
- **Passed and merged (line 481afbac).** Next turn, in order: the roof's lit throat (the pale zigzag panel at the foot), the rubble's harsh breaks, blending the swim pose, a look at things in motion, then bred creatures' skin.
- **Offered 2026-12-20 (7e8287c8):** course stones merged c6210332 (look/course-stones, reviewed and fixed); the fall's light as light, flecks, swim pose, sloped water merged 2629aa00 + review fixes 7e8287c8. Pictures docs/world/stones12/, docs/world/light12/. Still wrong: the pillar draws the eye from the apron and the first step is off to the right; the roof's lit throat is the pale zigzag slab at the foot; bred creatures not touched.
- **Was (coordinator 2026-12-20, the line 7572972a merged 4c4e62f1): the jump course's foot reads as a way up.** Blind walkers reach the foot and none steps on. Two Sonnet workers, worktrees and a shared target in /dev/shm (disk ~0.9 GB free):
  - look/course-stones: every round/turned stone drawn as what it is (boulder, step with a lit flat top, broken rubble, wet climbable plate, roots, floating stones, lit undersides) inside the same collision; a far form to win back vertex headroom (+4.7% of a 5% allowance); profile at the wake spot before and after. Pictures in docs/world/stones12/.
  - look/fall-light-air: the fall's shaft as light in air (no panel, no slabs, no pale wash from the north), the glint as shimmer, no hot band; then water on a body (a swim pose from the sim's depth, the waterline at the sim's surface). Pictures in docs/world/light12/.
  - Not this round: bred creatures' skin (item 5), unless room.

**Skins still to bake, in order** (Creature, 08:39Z; boxes final): 26, 32, 23, 15, 3, 6, 25, then 31 on its new boxes (put it in `FLESHED` with its skin; rule `bred_own_build`; picture docs/world/creatures/notes/flesh/three_builds_of_their_own.png). 14 and 28 go in fleshed as boxes. 4 and 29 are baked (3a601b94 on look20/flesh).

**08:02Z: offer 22 sent and merged (08:14Z), "the first roof that answers the owner"; not complete until its cost is cut: docs/world/look20/briefs/look20-roof2-brief.md, targets in it.** 816e70f9, the roof as rock with long blades, gate PASS 3465. Offer 21 merged. Working: the trunk (bark, due 08:45Z) and the death fall, sheet, climb-out (due 09:00Z). **Roof, left:** its cost (306,000 triangles, 2.3 s at load, was 0.7), dotted far strata, roots from `geology::ROOTS`, light. No new skins before Creature's list, about 08:30Z.

**06:35Z:** the trunk is being drawn (worktree `summit`, look20/trunk). Rows 24 and 29 merged with four faces (offer 21 sent 06:45Z and held: fleshed, 29 hits twice as hard, so it is back on its old boxes until Creature clears it; sent again 07:19Z at 497fe023, gate PASS 3464; animals' download +0.6 of 10 MB). **Held back:** the new fall (aa7ec3f5 on look20/flesh): bodies rise and hang before they roll. NEXT SLOT, in order: mend that fall and 29's pale sheet from a raised limb; then Underfall's climb lights (docs/world/look20/briefs/look20-climb-brief.md; the coordinator told, may overrule); with the climb out of water beside it (Engine's `Grip::Out`; a stroke is now 4 m in 62 frames, three kicks a stroke suggested); then the great fall; then row 4 and Creature's new rows. The trunk is drawn to c47012d7; its limbs, burl and shelves wait for Underfall's reshaping.

**06:22Z: offer 20 sent**, e84a26d0, the roof steps 1-3 (one surface, folds, cracks), gate PASS 3460. Cost not measured. The roof worker goes on: rock that reads as stone, then cost, then blades and combs, light. **Merged, the line e0cb92ad.** Coordinator: the roof is a soft cloud; hard edges, blocks, ledges, strata. **Download:** the page is about 52 MB; animals may add up to 10 MB without asking, the running total said in each offer (0 of 10 so far, counted from offer 20); past that, a plan first.

**05:28Z, from Underfall:** the shaft goes from 95 to 76 m radius; seven roots in one table, `sim::underfall::root`; a head of four boughs; a bare bay at 268-350 degrees; about 07:00Z. We asked for the bare shape first, from one public function. The trunk then goes ahead of the great fall. **05:35Z:** the bare shape is up at 716ecfa4 on `claude/world-underfall`; the brief is `docs/world/look20/briefs/look20-trunk-brief.md`; it starts with the first free worker. **05:38Z:** the two rough spots are mended, and the boughs part from the trunk, at 7bd81d89, which we draw to (never that branch's head: it holds a climb Engine is still reading); it goes to the line only together with our drawing.

**06:05Z, from Creature:** fifteen more fleshed bodies are in their gate (0, 3, 6, 8, 9, 10, 11, 15, 16, 20, 21, 23, 26, 30, 32); we bake 26, 32, 23, 15, 3, 6 first, after 24, 29 and then 4 (4 and 29 each go with their number in `FLESHED`). Before more than a few: what the page can afford to download. Creature draws two herds (rows 8 and 5) as whole bodies in `wild.rs` (`place_mites`, `KindSkin`). Ours after the trunk and the fall: legs that swing in a herd, then skins for 8 and 5.

Widened by the owner: aesthetics AND animation. One small step at a time (lead-brief PACE).

- **Offered (2026-12-08): the true first frame fixed**, `look/first-frame` fb10089, merged here.
  - **Cause:** the Underfall's low sun (0,14,-12.6), which the Underfall lead's slice added, sits behind the viewer and front-lit every face in the first frame. With the old sun and nothing else changed, the frame went dark and blue again. Fog, haze, shaft, mist and camera were not the cause. On our growth work the lake already drew: `slice_both.png` predates it.
  - **Fix:** `arenas::key(id)` lights the scene and the sky with the ordinary sun on the Underfall. The lightwell still reads `arenas::sun`, so the rent's patch lands where their slice puts it, and none of their lines is edited.
  - **The red bar** was the HUD's quarry row drawn for the resident herd. It is now hidden when `resident()`; b6df408 was docs only.
  - **HUD:** the morph line and "(N beaten)" are hidden on the Underfall only.

  Shots from the true spawn and camera: [before](../lip/built/true_before.png), [after](../lip/built/true_after.png). Frame time is about 310 ms both ways (dev-opt build, lavapipe). All checks pass, and it merges clean with the Underfall branch. Left: a grey band between the stems and the lake; the herd is not visible as specks from the spawn; the fighter is partly see-through at this camera.
- **Done (not yet offered): the Brackenmaw readable at fight range** (8ca11b3 + 61b60c94, merged f17e0424). Cause: the hide albedo was 1-3% linear in a sunless shade. Fixes:
  - The hide is lifted, with a fill term for this body only (`detail.on.z`, zero for every other body).
  - The plates are cream, and they are drawn from above (`a_plate_is_drawn_from_above`). The worker's first "winding fix" was wrong and has been reverted.
  - The weak points are painted exactly at their boxes, as a rounded rectangle with a dark ring (`look::brackenmaw::patch_at`), never bigger than the hit.
  - The flank slab is gone, and the trunk is drawn in at its ends, measured on the built body.
  - Cost is at parity: 186.0 to 185.6 ms medians.
  - Still weak: the withered leg is not clearly thinner at 20 m; the back is flat, with no hump; the head does not read at 30 m; at 30 m the weak points are specks.
  - The pagoda is the Underfall's way down (Sand pillars fall to Form::Plain under Stone aprons drawn as Masonry); it goes to the Underfall lead.
- **Done: the herd's defences read** (34f02523, merged a39f3db3).
  - `view::waders` reads the critter's own move clock (`Defence`). The wind-up eases in over the first 30% of the startup and holds to its last frame; the startup is the sim's own row, so the warning lasts exactly as long. Jab: neck coiled, bill drawn back. Charge: head low, body pitched, one foot pawing. Kick: leg cocked. The mob and the sentinel also hold a lowered "closing" neck as they come.
  - In real frames: the jab reads at 4-10 m and the charge at 6-10 m. The kick never fires in the stage (nobody can corner an adult), so it is judged on sheets only.
  - The Brackenmaw's attack wind-ups were already readable from the sim's poses (pounce crouch, rear-up, snap), so nothing changed there.
  - The rim: from the spur, the stalk is not hidden. The Brackenmaw is a dark low shape beside the herd at about 95 m (f450, f545, f600).
  - Cost at parity (314.5 to 308 ms medians).
  - Follow-ups:
    - the charge's neck snaps at its stage changes;
    - the "closing" pose snaps in and out;
    - no test steps a real herd through `cue()`;
    - the wing flare does not show from the front;
    - from the front, the jab is close to drinking.
  - Sim notes for the creature lead:
    - the kick never fires (CornerPress 1.5 m against about 2 m spacing, and no solid near the herd);
    - the snap's 20-frame startup is too short to be a tell;
    - the rush has no wind-up;
    - the 14 m wake range means the stalk cannot be watched at fight range;
    - there is no public take phase.
- **Accepted into the gate (4cf06351): the Brackenmaw's read and the herd's defences.**
- **Done (merged, not yet offered): the health bar and the take's signs** (look/bar-and-signs, 5d694da7).
  - **The health bar.** The creature's bar is not new and not the Underfall's own. QuarryRow is a root child of the HUD column with SpaceBetween, so it lands two thirds down the screen, across the fighter, in every creature fight since at least 413f68a7. The rival's bar was moved into `head` that day; the creature's was missed. Proposal: top right, opposite the fighter's bar (signs-reel/bar_mock_top_right_*.png). Not changed.
  - **The signs** (`forms::trail`, one mesh built at load): a continuous worn band, clawed prints with heave, a drag furrow (drawn only), curled feathers; the old kill's boxes drawn as vertebrae and ribs (`bone_of`, every carcass box tested); the fresh kill drawn afloat (feet 0.1 m under the surface; the sim has it on the bed, and no aim, sight or hit reads a dead body). The Land is built once at load (OnceLock), so no frame of a take allocates. The colours are in look::Palette. Cost +0.9 ms, inside the spread.
  - Left:
    - nothing of the take reads from the true spawn (about 100 m, under the rim);
    - the bank's shade greys every warm colour;
    - the ink pass outlines the worn band's margin;
    - the feathers close up are white shards;
    - the fresh kill is a speck at 30 m;
    - the dead pose pops in one frame.
  - Sim notes:
    - the signs table ends in water (TO and PATCH are 0.85 m under);
    - there is no drag data;
    - the kill lies on the bed;
    - there is no death clip;
    - there is no `Terrain::water_at`.
- **Done (merged): the motion follow-ups** (b463323f, 6a735bfd).
  - `Defence::weights()` (lead, wind, thrust, run) are pure functions of state, act, timer and speed.
  - The charge's run-up eases in over 6 frames and out over 12.
  - The closing stance eases with the body's speed and hands over to the wind-up from the closing line.
  - The jab rears, with the head high and cocked sideways, so from the front it is no longer a drink.
  - The test `stepped` drives real herds through `cue()`: worst step 0.124 against a cap of 0.15, and the wind-up is exactly the startup.
  - Cost: parity.
  - Left:
    - a flinch or a fear abort mid-tell still cuts the pose in one frame (as before);
    - the stance drops if the duty is lost or a wall stops the body;
    - the run-up's smoothness assumes charge active ≥6 and recovery ≥12, which nothing asserts;
    - the crown test allows 3.65 m against a 3.6 m box;
    - the wings are still small from the front.
- **In the gate (92411203): the take's signs, the way down's rock, the motion follow-ups.** "The rock is right."
- **Queued after the ground cover (the coordinator, 2026-12-09; the line head 64119918 carries the creature lead's fin and trail):**
  - the Brackenmaw's fin (`brackenmaw::fin`, `fin_tip`, `wake`): it draws pale and should read dark against the water, with a wake behind it (creatures/notes/take/thread-fin-f101.png);
  - blood and drag marks from `underfall::trail::marks` (World::trail), drawn;
  - the far shape of the hunter stalking low.
- The Underfall lead's `trodden` fix is at 30fe0ca on claude/world-underfall, not yet on the line.
  - Probed: the bank in front of the fight camera now grasses, except the herd's patrol path (`underfall::LOOP`, z about 89-90, x -30 to +30), which they are giving a noisy, wandering edge.
  - A worn track the herd uses is kept, as in life.
- Ground cover is back with the worker for review fixes:
  - the far forms double-draw whole chunks at the band seam, to be fixed by a per-plant fade;
  - logs and scree pop at 36 m;
  - the stats only ever go up;
  - the colours move to look.
- For the coordinator: grass past 32 m. The strokes do not exist in the default look, and the painted looks wash the Underfall white. Accept near-only grass, or tune a painted look for the Underfall.
- **Queued, after the ground cover offer (one worker at a time):**
  - the health bar top right, opposite the fighter's, for every creature fight (approved), with the manual/HUD tests;
  - the Underfall's ambient (`arenas::dress`), judged on the fighter and the creatures together from the fight camera on the dry bank. The fighter must read as well as the Brackenmaw does now, without flattening the lit pool against the shaded bank.
- **Merged on the line (e2a609eb): ground cover and the growth's far forms.**
  - The coordinator's read: the far forms are good; the grass is thin tufts on flat green, not yet "intricate".
  - Grass past 32 m: (a), near-only for now. Any (b) or (c) work needs a mock picture first.
- **Offered (2026-12-09): dense near cover and the mottled ground** (look/ground-cover bb6ebcb3, merged).
  - Within 14 m: grass mats of 8-14 blades on 0.3 m cells; clover, seed heads and flowers; leaf litter and moss under crowns; pebbles at the water; moss at stones' feet.
  - Ground colour at every distance from damp, lee, rock, trodden and three noise scales.
  - The take's feathers are toned down and shrunk (they were 78 cm and near white). Scree is darker.
  - Cost: +0-8% over the line head, +7-15% over bare.
  - Left: past 30 m the meadow is flat mint under the haze; no moss on the terraces.
- **Now (one worker; two offers, after 1 and after 2):**
  1. Dense near cover. Within about 15 m the ground reads as covered: mats and drifts, low plants, moss and litter under the trees, pebbles at the water. Also mottle in the ground's own colour at every distance. Cost reported as built, not pre-thinned.
  2. Trees, bushes and boulders as real forms.
- **Resumed 2026-12-19 after the usage limit (line 2af809b6 merged b0850681). Half rate: I am the only lead working, at most two Sonnet and two Haiku at once, keep the round small. Cut to the top: (1) daylight down the fall's hole, (2) the waterfall roar and its reach; then offer. Not this round: polishing the flat ceiling or the mound (the owner wants the cave made by a simulation later, backlog 4, and the way up the fall a jump course, backlog 5).**
- **Now (the coordinator's turn, 2026-12-18; the line ccbc5f56 merged 82007528: Underfall rounds 6-7, Rig round 8, bred kinds). Head: THE FALL AS A GOAL** (eight blind walks, none headed for it). 1 Sonnet + 1 Haiku, leads steer only.
  1. (a) First pass merged b599927b (look/fall-daylight 9eca3d4b): warm cream daylight pool and shaft at the fall, the fall's lip and throat raised (THROAT_GAIN_FALL 260), the spray warm and drifting; cost flat. OFFERED 2026-12-19 with the roar; PASSED and merged (line 7bee0878). HOLDING, no workers (half rate; Creature lead goes next). Top of next turn: the shaft as light in air (soft, falling off, no edges), not a beige panel from the wake spot or grey slabs at the foot; the glint as shimmer, not spokes; the hot white band at the foot. Then: creature magic indicators with the Creature lead (docs/world/creatures/magic/design.md) and its section 6 palette (dark, shadow and blood told apart by form). Second pass MERGED 07796a24 (look/fall-daylight-2 b004e961): the cyan slab was the new hole's spot light, now 0.2 of the day with a soft cone and its pool pulled to pale daylight; the fall's shaft and spot doubled; a glint of seven swaying ribbons on the lake from the foot toward the Lip (sim frame); also fixes a startup panic in the roar system (two GlobalTransform queries, B0001). The fall is now the brightest, most contrasty thing in the first look (docs/world/fallgoal/open2_after.png). Cost 253.5 to 243.6 ms medians (noise); waterfall 0 px, pinewood noise. Still wrong: the fall is ~70 px wide at 450 m; the glint reads as a sunburst of straight lines; the shaft columns are grey, hard-edged slabs up close. Was: Haiku, look/fall-daylight: a warm daylight shaft down the fall's hole beside the sheet, the pool, the lip and throat brightest, the spray lit; judged from the wake spot. (b) MERGED 016cb35f (look/fall-roar 1f12ea4b, reviewed): reach 700 m from the nearest point of a fall's sheet; gain 0.089 at the wake spot (562 m, rumble only), 0.241 halfway, 1.0 at the foot; panned toward the fall; rendered once at startup (~50 ms); every one-shot cue now on its own side (rodio 0.20.1 swaps the ears; mirrored, tested). Not yet heard by ear. Was: Sonnet, look/fall-roar: a waterfall roar in crates/sound (a continuous bed, gain and mix from the distance to the fall's column in cue.rs; the game only plays it); its reach goes to the coordinator for the Rig lead.
  2. Then: step 3's still-wrong list; the giant tree column as a near-black mass; the fall re-taken up close on the line.
  3. The new hill (rounds 6-7): smooth face, a stair of laid slabs, the den a grey box; what drawing can do.
  4. Bred creatures: sail and frill as boxes; skin and colour by the classes' rules of magic; a sheet.
  Cost before and after at the wake spot for each; one offer for the whole head.
- **Holding (the coordinator, 2026-12-17): step 3 merged on the line at 203c28d0; no work until told.** Top of the next turn, from the coordinator's look at the pictures, with my own still-wrong list:
  1. Up close the fall shows fine horizontal striping (light3_crag_merged.png). Note: that picture was taken before the fall fix (f34b3d3f, before 02f813bd); fall_lake_after.png is the same view after it. Re-take up close on the line and judge.
  2. The giant tree column on the right of the pit is a near-black mass: no bark or form reads.
  3. The crag reads as stacked boxes (the Underfall lead's shape): say what drawing can do for it (forms that break a block's silhouette and edges, bevels and lean, rubble skirts at the feet, moss and staining on treads, value by facing).
  - Own list: the throats' contrast (THROAT_GAIN), the west-end dashes on pale rock, ferns unconfirmed, far fog, halo rays, the window strip's height, plants under the lights (plan item 4), heaps after the Underfall's boxes change.
  - Queued: skin and colour for the bred creatures; drawn-only small life placed by the generator.
  - (Withdrawn by the Underfall lead; the coordinator will order it through my turn) From the Underfall lead (round 7, "the fall is not a goal": blind walkers never head for it): the fall's hole reads as daylight from the wake spot -- a pale warm shaft down through the hole over the pool, the spray lit, visible above the terraces (they hide everything nearer than ~95 m). Today the hole is unlit; the fall is one of six things in the first look (docs/world/col6/wake_first_look.png on claude/world-underfall). Levers on my side: SHAFT_FALL (cut to a fifth in step 2 to show the water) brought back as a column that does not cover the sheet, a warmer daylight tint against the cool crystals, the spray lit by the hole, the throat's sky gain at the fall hole. Sim-side, they offered a marker; my ask: keep crystal clusters off the fall hole's rim so its daylight is the one warm bright thing there.
- **Offered (step 3, claude/world-picture at the commit after f06d590a): the roof and walls as rock, the throats in beds, crystals that glow with halos, the holes' sky on the ground, trees see-through round the fighter, the fall's dashes gone, rubble/shelf-fungus/perch/fern/bone forms. Waiting for the coordinator.**
- **Now (the coordinator's turn, 2026-12-17; the line 12912d56 with Underfall round 4 merged f15228da): step 3 with 1 Sonnet + 1 Haiku.** Sonnet (look/roof-rock, f678b239 + review fixes 3d6f60c3, merged 9407b953): the roof underside as lumpy rock with pendants and stalactites (cavern.rs, a 16 m lattice far), the hole walls in sky-lit beds, the back wall in cut beds, side walls as slate under the roof; crystals saturated to the tip with one additive halo each (own layer); the holes' sky baked into the glow grid; the glow lights faces by their turn to the light (one 4-channel read). Open stop 453 to 360 ms on lavapipe, triangles 2.02 M to 1.22 M; waterfall 0 px, pinewood noise only. Still wrong: the throats' long faces flat; the crag mostly blue (re-take on the round-5 crag); far wall and roof fog out. Haiku (look/tree-window, 8e8a71ee, merged 87ac49c2): the Underfall's trees and low growth see-through round the eye-to-fighter line with the boxes' window and ghost; pinewood 0 px differ; about +3% on lavapipe; review running. Then Haiku (look/round5-forms, 93389352, second pass under way: the heaps read as floating flat stones, the shelves as bark; perch, ferns and bones not yet in frame). Merged tree checks: tests all pass (release), clippy no new warnings; the crag re-taken after round 5 (docs/world/roof/light3_crag_merged.png): reads in light and shade, still blocky, and the fall beside it shows dark horizontal dashes. Then Sonnet (look/fall-throat): the fall's dashes at their cause, then the throats' long faces as broken rock. Round 5 is on the line (acf6fdbb, merged e4daf498); next free worker takes its forms: rubble for `spray::which_heap` and `debris::heap`, boards as limbs or fungus, the giant's perch, ferns. The crag read from the lake (docs/world/crag5/1) added to the Sonnet's rock item: rock under crystal light must show its shape.
- **Holding (the coordinator, 2026-12-17): step 2 merged on the line (0500adc1); no workers while the Underfall and Creature leads have the turns. Step 3 next when told: roof and walls as rock, the throats, crystal heads that glow, the lip's sky term, then plants under the lights. `--release` is now the fast everyday build; players' builds use `--profile ship`.**
  - Queued from the Underfall lead (2026-12-17, the coordinator's order; reaches the line with their next offer): the tree columns' boards and perches (`sim::underfall::columns::column_solids`, Wood boxes now drawn as dark Deck) should read as "climb" from the ground: limbs or shelf fungus with a pale mark or faint glow, so the spiral shows under the crown in cave light. Also the perch at the giant draws as a big grey hexagon in front of the camera. Pictures: docs/world/trees5/1 and 4 on claude/world-underfall.
- **Offered (light step 2 plus review fixes, look/roof-light-2 58348b0d, merged on claude/world-picture): the fall lit with moving streaks, crystals drawn with a lazily baked light field in paint and an 8-light pool for bodies, throats glowing, soft cloud over the holes; nothing leaks outside the Underfall (mist, light pool, crystal chunks, pond water fixed after review). Web smoke: the page starts clean; its replay step times out identically on a2def350 (pre-existing, not this change). Waiting for the coordinator.**
- **Was (step 1 merged on the line, a2def350): one Sonnet on light step 2** (look/roof-light-2): first the fall readable as falling water from the wake spot (the objective), then the crystals drawn and lighting the pit (baked field plus a pool of about 8 point lights), then the hole throats sky-lit, then the sky through the holes. The bones and fern forms wait for the Underfall's round 4 on the line.
- **Merged (light step 1 plus no-shrink, look/roof-light 7fd00d7d, merged ada2839c; review fix: the mid band hands over at the near band's distance):** the sun and sky stop lighting the pit; a pool, a shaft and a spot light per hole; cave air; no plant changes size anywhere. Cost on lavapipe: start 432 to 406 ms, bank 384 to 315, wreck plain 373 to 289. Still wrong: far too dark until the crystals; the holes' own throats are black; pools light only ground and water; the new hole's shaft is a hard pale wedge; the fall's mist hides the falling water; the sky through the holes is flat blue. Pictures docs/world/roof/light1_*. Waiting for the coordinator before step 2.
- **Was (the roof on the line at 96759423, merged e1bd1a0e): one Sonnet on light step 1 plus the no-shrink fix** (look/roof-light). Agreed plan: the roof's light, by docs/world/roof/light-plan.md.
  1. Daylight from the two holes; the pit no longer lit as open.
  2. The crystals and their light: emissive drawn, a light field baked at load, a pool of about 8 point lights for what moves.
  3. The roof and the side walls as cave rock.
  - Next after the step-1 merge, a Haiku-sized pass (the Underfall lead, 7c1778fc on claude/world-underfall, not yet on the line): `forms::growth` arms for the two new variants: Scree 4 (`growth::BONES`, 855 pale elongated bones, r the long half, h 3-14 cm; drawn as grey stones now) and Sedge 5 (`growth::FERN`, 2858 fern fans under the crystals; drawn as tussocks now). `growth::glow(x,z)` (0..=1000, crystal light on dry ground) is a candidate input to step 2's baked light field. Waits for the line so it does not collide with look/roof-light.
  4. The plants re-ruled under the holes.
  - Alongside step 1 (agreed by the coordinator), a FAULT TO FIX in the shipped work: plants shrink and regrow as you walk (the cover's sink at 20-32 m; the growth's sink cross-fade). Against the owner's rule for the first area. The fix is a hashed per-tuft thinning and a dithered form swap.
  - Then: a tree between the camera and the fighter goes see-through, as the great wood's do; then the bar and the creature cues.
- **Coming (the owner, via the Underfall lead, 2026-12-16): the Underfall is roofed.**
  - Daylight comes only down two holes: the fall's, and the one over the wreck.
  - Elsewhere the light is crystals growing irregularly from the ceiling, with leafy growth under them. Their look and their light are ours.
  - Asked of the crystal table: a growth direction, a seed or variant, and whether a cluster is over floor or water.
  - Plan: light by neighbourhood plus emissive, budgeted first.
  - The roof re-opens the Underfall's lighting: the fighter's ambient, the rock's and the growth's shade lift. Judge them again when it lands.
  - **Landed at b65c2007 on claude/world-underfall** (not yet on the line).
    - The crystal table is `crystals::table() -> &[Cluster]`, with fields at, dir (down, leaned up to 0.3), size 1..5, seed and over_water: 1265 clusters, 497 over water.
    - Ours to fix:
      1. The roof (roof.rs, underside 134.7, top 190) draws as plain rock boxes stepped in 4 m columns round the new hole.
      2. look::lightwell still lights from the old rent outline. The holes are now rent::FALL_HOLE and NEW_HOLE_BACK to the lid's FRONT.
      3. The pit is still brightly lit under the roof.
      4. growth.rs reads the old rim (`rent::shade_front_z`), so the plants need re-ruling under two holes.
    - Pictures: docs/world/roof/.
- **The Underfall lead's asks (2026-12-16):**
  - The stream's clamp panic on boxes under 0.24 m: FIXED (3e8b9967; the deck's beams and the cordwood's posts, with a thin-box test).
  - Rubble heaps for the debris stairs: QUEUED, keyed on `debris::heap(&Solid) -> Option<usize>` (claude/world-underfall 512ea09b: column*4 + level; column 0 is x -21, 1 is x 79; level 0 is at the Lip's face, through 3 at the plain) once it is on the line, built on the boulders' worn-rock form.
- **Offered (2026-12-16), offer 2: the growth's forms** (look/growth-forms 5178d70f, merged 47cf24da, reviewed; no blockers).
  - Trees: tapered, flared trunks with buttress roots and limbs; crowns of 14-18 clumps with gaps; conifers in drooping tiers; four silhouettes by variant. The far forms are the same habit at a fifth of the clumps.
  - Bushes: stems, a dark skirt, 9-15 clumps.
  - Boulders and the shore's leaning slabs (`Prop::Lean`, the blue pillows): worn stone, lent the shade's light.
  - Cost: resident growth vertices -21-24%; frame time unchanged within noise.
  - Follow-ups:
    - colour literals left in game (trees.rs, growth.rs bush, shore.rs), which belong in look;
    - the tree budget test samples one seed;
    - the boulder's ground sample assumes offset 0 (true today);
    - the dome rises about 0.2-0.4 m above the collision top;
    - logs and reeds are not lifted;
    - leaves at 5 m read as lumps, and willow strands as pods;
    - no wind on growth.
- **Then the queue:**
  - the bar top right;
  - the Underfall's ambient on the fighter;
  - the dark fin and wake;
  - the trail marks;
  - the stalking far shape;
  - the far ground white at (60,800) and (135,745);
  - the cost of a tree reach to 890 m with far forms.
- **Offered (2026-12-09): ground cover and the growth's draw cost** (look/ground-cover 41033d19, merged).
  - Growth plus cover costs +5-6% of bare ground at open, bank and terrace.
  - The growth's far forms fade per plant (no doubles).
  - Grass is near only, to 32 m. Past that is open, the coordinator's choice.
- **Ground cover, second pass** (look/ground-cover 52ae0979, not merged).
  - The growth's own cost: +24% at the first frame and +15% on the bank and at the terrace, from vertices (about 915k at the bank). Bands and culling didn't help.
  - The cover on top of growth: unmeasurable. The mid band is dropped (inked cards read as pyramids), the far tint is calm, and nothing stands in the water.
  - The growth swap is in at the marked place; their reeds and sedge are the only ones.
  - The new flags `--no-growth` and `--no-cover`.
  - Now:
    - cheap far forms for growth (clumps as cards past 40 m, trees past 150 m), with the Underfall lead told;
    - the meadow past 32 m as grass by brush strokes.
  - Asked the Underfall lead whether `trodden` = 1000 over the whole dry bank is intended; it leaves the bank bare.
- **The line merged (47957cb4), with the Underfall's growth** (be00bf4: 789 trees, 3260 bushes, 160 boulders, 76 logs, 5249 scree, reeds and sedge, drawn as merged chunks).
  - The coordinator's order: first measure the growth's own draw cost, bare against growth (an off switch is to be added), and fix its drawing if it costs more than a few percent; then the ground cover, measured on top of it.
  - After the owner sees the ground cover: the trees, bushes and boulders, which are faceted blobs on sticks and blue pillows.
- **Now (one worker): ground cover, budget first** (look/ground-cover from 92411203).
  - The budget is written down in the first commit (docs/world/ground/cover-budget.md).
  - Grass on the dry bank and the meadow first, then reeds, moss and low plants.
  - The field sits behind one function, so growth's table and its damp/lee/trodden/rock drop in at one place when they land.
- **TOP OF THE LIST (the owner, 2026-12-09): the ground is intricate.**
  - After the rock worker, the order is:
    1. Ground cover on every natural surface, instanced and not simulated: grass in tufts and drifts, low plants, moss and lichen, reeds and sedge, leaf litter, density from one field by position. Offer it on the shore and meadow first.
    2. Forms for the Underfall lead's placements: trees at 5 m and at 300 m, water-worn boulders, logs, thickets.
  - Budget before building: distance bands, culling, no per-frame allocation, measured against the bare ground.
  - Pictures by SHOT_OPEN and SHOT_IDLE only.
  - **Field agreed with the Underfall lead (2026-12-09).**
    - Their table is `sim::underfall::growth`: kind, x, z, footprint radius, yaw, size and variant. Collision is built from the same entries: trunks, boulders and big logs collide; thickets, scree and reeds don't and are drawn from the table.
    - Use their pure functions `growth::damp`, `lee`, `trodden` and `rock`, not a second derivation. The rest of the field is mine, in look/game.
    - Bare or trodden on purpose (all covered by `trodden`):
      - the way-down walking line (the spur at x about -28, down to (-28,84));
      - the herd's shore round (0,125);
      - the carcass ground (8,78) and the prints from (18,82).
    - No tall sedge between the cover spots (19.5,94), (-17,95) and (-21,96) and the carcass and herd; low grass is fine there.
    - The commit to build against is to follow.
  - The health bar and the signs drop below this.
- **Done (merged): the way down's rock, lit and painted** (6d35a67a, 5c9b649d, pictures 44c0a85e).
  - The cause was light. The lid shades the whole way down, and the fill stands behind the cliff, so a white face drew as (22,39,60).
  - Vertex colours are now true albedo, at or under 1. `Palette::bounce` returns a tint and a gain. The gain rides in the vertex alpha, and paint.wgsl multiplies only the ambient's diffuse part by it. The sun, the fill and the ambient's specular are never lifted, so a sun shaft shows its beds.
  - Every other surface is bit-identical: 0 differing pixels on the Waterfall, and a test pins it.
  - The faces have warped beds, laminae, curved joints, rim stains and a damp foot. The tops are cut every 1.5 m, with joints and a weathered rim. The Lip's bluff face uses the same lift, so it is one cliff.
  - Cost is at parity.
  - Pictures: lip/built/rock_{spawn,spawn_down,15m,15m_wide,40m,80m,below,landing}_{before,after}.png.
  - For the Underfall lead:
    - the landing, footing and pillars are 38 m plumb faces with 0.6 m of relief, so they read flat at 15 m;
    - the corners show as vertical seams;
    - the chimney wall (x 0..12) and the spill rib (x 44..50) still draw as plain black Rock boxes.
  - For the coordinator: the fighter is a near-black silhouette in the lid's shade on the dry bank. A higher ambient for the Underfall (`arenas::dress`) is the likely fix.
- Brackenmaw and young bodies in the coordinator's gate.
- **Offered (2026-12-08): THE BRACKENMAW'S AND THE YOUNG'S BODIES**, `look/brackenmaw` (7799a8a, 9608026, de747ea, 47af1ac), merged here.
  - **Brackenmaw:** grown at runtime from its own skeleton (`game/src/brackenmaw.rs`, `view/src/brackenmaw.rs`, `look/src/brackenmaw.rs`); three grids, no shadow past 40 m, a fixed culling box; separate bone plates and a spoked fan; a thin withered left foreleg; weak points (throat, belly) in the box beast's weak red, with a softer flank and tail root. A six-pose far shape past 70 m on the Underfall: a dark low body among the pale herd.
  - **Young:** their own cut (bigger head, stub bill, shorter neck and legs, plump, duller mottled down); a lying far pose for a killed bird.
  - **Cost:** at parity with boxes (first frame -0.6%, close -1.5%).
  - **Pictures** (`docs/world/creatures/brackenmaw-reel/`): take_first, take_herd_zoom (staged: the Lip hides nearer than ~98 m and the take was not reached in a run), fight_near, weak_points_near, young_near, brackenmaw_near, the sheets.
  - **Still bad:** the weak red is faint at 30 m (colour only, the skin can't glow); the barrel is boxy and the plates read as hoods; the near body is nearly black on its shadow side; the withered leg is too thin to read at 20 m; no take or telegraph caught in a game frame.
  - **Sim needs (not changed):** a public take phase (the drawing matches `looks()` strings, now pinned by a test); a real dead clip; a longer neck in the cut if "heron-like" is wanted.
- Far walk, Lip and pool accepted, in the coordinator's gate.
- **Offered (2026-12-08): THE FAR HERD WALKS; THE LIP IS ROCK; THE POOL KEEPS ITS COLOUR**, `look/underfall-motion` (920ed95, 81dda51, 509f8ba, aa6d481, eb0c41f), merged here, review fixes on top.
  - **Walk:** the far shape has eight poses on one material (stand, drink, four walk beats, two bolt beats), chosen by `view::waders::far` from the snapshot with the skinned body's own gait and phase. The far height is `view::waders::scale`, so the leader no longer shrinks at 70 m. `motion_herd.png`/`.gif` show frames 60-124 walking and 140-200 bolting, from the true spawn.
  - **Lip:** `Form::Bluff`, drawing only: jointed slabs, turf and bare rock, a crumbled scalloped lip, a stratified face. Collision is unchanged (flat to 3 cm under the spawns). `ledge_before.png`, `ledge_after.png`, `motion_first.png`.
  - **Pool:** `look::lightwell::PATCH_GAIN` from 0.8 to 0.36; it reads cyan, brighter than the water around it.
  - **For the Underfall lead:** the Lip's edge is a ruled line at z=25 in the collision, and a truly broken edge needs the collision to follow it. Shore cover wants water-worn boulders in clusters (round or turned collision), a reed bed with an organic edge drawn as leaf clumps over thin stalks, driftwood logs, and cobble and mud under the cover.
  - **Cost:** first frame +1.7% (234 to 238 ms medians).
  - **Still bad:** the Lip is in shadow, so it reads grey-teal rather than sunlit; at 12 px the poses read as shapes changing rather than smooth steps; no lying-down pose for a dead bird at range; the fall's mist is bright.
- Air and herd at 100 m accepted, in the coordinator's gate.
- **Offered (2026-12-08): THE UNDERFALL'S AIR AND THE HERD AT 100 M**, `look/underfall-air` (0030672), merged here on the line head.
  - **Air, Underfall only:** fog from 174 m (`Sky::fog_from`, 0 for every other sky); ink fades 70-420 m (`Sky::ink`); fall and stems shaded light to dark down their height (`Palette::down_the_height`, a no-op elsewhere); stems smooth, 48 round, beds 1.5-4 m. Skies sheet diff: only the Underfall's own cell changes (`skies_before.png`, `skies_after.png`). Caveat: in the 24 m doorway blend a neighbour's fog moves slightly toward the Underfall's.
  - **Herd:** the purple marks were the old sighted boxes in the Ridgeback's colour, and the stale `rent_first.png` predated the far shape. At 100 m the world's own pack was a skinned body thinner than its ink. Now past 70 m (12% hold) the far shape draws it, with thicker limbs. `air_first.png`, `air_herd_zoom.png`: long-necked pale birds with orange bills, about 12 px tall.
  - **Literals:** into `look::waders`; dead-and-faded hidden in the far shape.
  - **Rent:** the lid already follows `rent.rs` (checked, not rebuilt).
  - **Cost:** +3.5% on the first frame (231 vs 239 ms medians, inside noise).
  - **Still bad:** the ledge underfoot is a flat dark slab; the far wall is soft shapes with no detail; the far shape does not walk (a walking herd past 70 m glides); the sentinel shrinks a little at the hand-over; the lit pool by the fall is very white.
- Cost fix accepted (+1% / +3%), in the coordinator's gate.
- **Offered (2026-12-08): THE LAKESTILT AT THE COST OF A BOX**, `look/lakestilt-cost` (3c1fa5d, b2ee071, 3b833fb), merged here.
  - **Cost:** three grids by camera distance (6.6k verts under 14 m, 1.6k to 60 m, 0.7k beyond, 12% hold); no shadow cast past 40 m; our own fixed box for culling, the body moved to the bird each frame. Lavapipe, three alternating runs each, medians, boxes / old bodies / new bodies: herd 30-40 m off 238 / 279 / 241 ms (+1%); herd 18-26 m off 214 / 254 / 220 ms (+3%).
  - **Bolt:** body level, neck straight out, legs reaching (`bolt_sheet.png`, poses 7-8 and 19-20).
  - **Far herds:** `far_waders.rs`, one shared ~100-triangle unskinned shape drawn from the sighted Meadow records in place of the grey boxes, Underfall only; no sim change needed (`far_herds.png`).
  - **Backdrop note:** fog begins at 1040 m and the ink fades with it, so the fall and stems at 300-800 m get full ink and no air; `forms::skyfall` is one flat tone a row. Needs: fog from about 150-200 m on this sky, ink fading before the fog, a light-to-dark gradient down the fall and stems. Not built.
  - **Review nits left:** the far shape's emissive and 0.85 shade are literals in `game` (belong in `look::waders`); a dead faded record would draw standing (cannot arise from sleeping packs).
  - **Later:** the body judged from the dense layout (8c14839: the Lip at 45 m, the herd at (0,125), 101 m from the spawn), with stills from the true spawn and from cover at 25-35 m; and `Form::Lid` following the rent's outline once that data lands.
- **Offered (2026-12-08): THE LAKESTILT LOOKS AND MOVES LIKE AN ANIMAL**, `look/lakestilt` (d3eb495, 8d1315d, 59fc674), merged here.
  - **Body:** a family cut grown at runtime, with no Blender (skinning-families route (i)). Adult 3.6 m, young 1.8 m.
  - **Poses,** read only from the snapshot: head up and down follow the hit box's height; the drink is the neck down with the legs under the body; alert is a rigid post with a warm bill; the walk's stride matches its speed; the bolt is low, neck thrown forward, at 8 m/s; then flinch, the sentinel's sweep, and dead. Slow clocks run on power-of-two periods, so the wrap is seamless.
  - **Standard:** [animal-look-and-motion.md](../playbook/animal-look-and-motion.md).
  - **Reel:** [lakestilt-reel](../creatures/lakestilt-reel/). All four clips are from the follow camera, with the fighter in frame, walking in from 40 m.
  - **Readers,** one per still, fresh. Three of them were shown neutral file names; the first noticing reader saw the name and was discarded.
    - Calm: "calm and unhurried, perhaps mildly curious about the player".
    - Noticing: "still and upright with their heads raised and turned toward the player, so they seem alert and watchful, perhaps wary".
    - Bolting: "heads forward and bodies low, as if travelling together or fleeing something off-screen; a single still cannot show whether they are alarmed".
    - Returning: "calm to wary at most".
  - **Cost:** +41%. With ten on screen, boxes 181 ms against bodies 254 ms (lavapipe medians of three alternating runs). The time goes in about 9k vertices a body, skinned in six passes (four of them shadow cascades). Cheaper, not built: no shadow beyond about 40 m, a 70-cell LOD at range, frustum culling for skinned bodies.
  - **Checks:** all pass (view budget and no-allocation, warm, wasm).
  - **Needs sim:** Alert's frames-left and the bolt bit are not public, so there is no ripple before the bolt; `DownAdult` 1.2 m.
  - **Next:**
    - the cost fix;
    - the Meadow's far herds drawn as far shapes;
    - the body judged at 20-40 m;
    - `Form::Lid` following the rent's outline as data.
- **Offered (2026-12-08): the true first frame fixed**, `look/first-frame` fb10089, merged here.
  - **Cause:** the Underfall's low sun (0,14,-12.6), which the Underfall lead's slice added, sits behind the viewer and front-lit every face in the first frame. With the old sun and nothing else changed, the frame went dark and blue again. Fog, haze, shaft, mist and camera were not the cause. On our growth work the lake already drew: `slice_both.png` predates it.
  - **Fix:** `arenas::key(id)` lights the scene and the sky with the ordinary sun on the Underfall. The lightwell still reads `arenas::sun`, so the rent's patch lands where their slice puts it, and none of their lines is edited.
  - **The red bar** was the HUD's quarry row drawn for the resident herd. It is now hidden when `resident()`; b6df408 was docs only.
  - **HUD:** the morph line and "(N beaten)" are hidden on the Underfall only.

  Shots from the true spawn and camera: [before](../lip/built/true_before.png), [after](../lip/built/true_after.png). Frame time is about 310 ms both ways (dev-opt build, lavapipe). All checks pass, and it merges clean with the Underfall branch. Left: a grey band between the stems and the lake; the herd is not visible as specks from the spawn; the fighter is partly see-through at this camera.
- **2026-12-08, after the usage limit:** the developer's work survived on `look/lakestilt` (d3eb495, 8d1315d, plus uncommitted edits it is finishing). It is the only worker. Merged the line at da62d71.
  - **This round:** reshoot the reel from a fighter's camera with the fighter in frame; alternate cost runs (the first measure was +27% under load); the drink pose; and the reviewer's two nits (a vanishing herd if `grow_at` fails; overflow past 16).
  - **Next round, added by the coordinator:**
    - The Meadow's far herds (`regions::Ledger`, three herds on the Underfall, outside World past about 150 m) drawn cheaply as far shapes, if nothing draws them yet.
    - The body judged at 20-40 m: start dense, the herd is moving in close.
    - `Form::Lid` to follow the rent's outline given as data (natural terrain has a natural shape), once the Underfall lead gives it.
  - The offer carries a true-camera picture or the reel.
- **Now (a bigger slice, a developer on it): THE LAKESTILT LOOKS AND MOVES LIKE AN ANIMAL.** The coordinator passed f502740: "90 m against a true ~100: the frame's scale is earned; the still loop is closed". The slice:
  1. A drawn body for the adult and the young, by the families route (skinning-families.md, decision 0106), to the standard of cast-look.md.
  2. Motion read only from the snapshot's moods and clocks. The head-up must read from 30 m as "it has noticed me", and the bolt as fear.
  3. A one-page standard in docs/world/playbook/.

  Evidence: a reel from a fighter's camera (calm, noticing, bolting, returning), one fresh reader per clip, frame time with ten on screen, and the view budget and warm tests.
- **Offered (2026-12-07), the last still-frame step:** `look/r2-stems` 026a8ab, merged here. The coordinator closes the still-frame loop with this one.
  - The stems are drawn by `forms::stem`: beds, fluting, ribs, and a flared head that runs 16 m into the lid. Underfall Rock rounds only.
  - `FAR_FOG_BEGIN` 0.18 -> 0.4. The stems, a kilometre off in shade, had been greyed out, and the far wall is less washed.
  - The canopy is greener (`rim_leaf`, `GROWTH_HAZE`), and the strata are calmer (1.8-4.2 m).

  Shots: [first](../lip/built/r5_first.png), [alt](../lip/built/r5_alt.png). Cost about 248 -> 228 ms (lavapipe, within noise); GPU mesh 81.9 -> 80.6 MB. All checks pass; the reviewer found no must-fix.

  **One reader (no gate):**
  - Height: "roughly 90 m (plausible range 60-120 m)". The truth is about 100 m over the eye; every earlier reader said 30-40.
  - The trees read as "green shrubs and small trees"; the stems as "grey-brown mushroom-shaped pillars".
  - First want: "walk the meadow toward the waterfall and check what lies past the pool and the pillars". Then the green band (the spawn is moving).

  **Next (not started, the coordinator will send it):** the Lakestilt's drawn body and how it moves.
- **Offered, NOT passed (2026-12-07), fourth pass, growth right-sized:** `look/r2-growth` (86d47cd, 8960b4f), merged here. The changes:
  - Hundreds of 10-20 m saplings along the rent's rim and over the top, in the existing growth mesh. Lone giants were tried and dropped: one read as a floating blob, one as a spire.
  - Many fine roots, and long vines and threads of water 55-140 m below the underside.
  - About 25-30 strata of 1-3 m on the cut face.
  - The stand-in herd is gone; the herd's sign table is drawn as one flat-quad mesh. The wing beat no longer goes negative.

  Shots: [first](../lip/built/r4_first.png), [alt](../lip/built/r4_alt.png). Cost 239 -> 246 ms (+3%, lavapipe, within noise); meshes in view 1529 -> 1522; GPU mesh 82.8 -> 81.9 MB. All checks pass, and the reviewer found no must-fix.

  **The cold reads failed on height:**
  - First frame: "about 40 m, with a plausible range of 25 to 60 m".
  - Alt: "about 30 m, plausible range 25 to 40 m".
  - The truth is about 100 m over the eye. Both readers now measure by the **stems**, as "a few storeys tall". The stems stop in haze with flat tops and never visibly reach the lid, so they are the ruler that lies now.

  Gains:
  - The trees read as "crystal-like growths" on the lip, small against the lid.
  - The spray reads as "a white mist".
  - The alt's reader asked first about the place: "where the water goes after it lands".

  Weak: the right piece's face is zebra-striped; the roots read as hatching; the canopy is blue-teal (mushrooms from below); the green band (the spawn is moving).
- **Offered, NOT passed (2026-12-07), third pass, scale:** `look/r2-scale` (dbb5f30, 2737234), merged here. The Underfall's start camera now looks out at the falls (yaw pi/2, pitch 0; `--underfall` only). Changes: the spray is a soft mist veil; nine birds in the rent, driven by the frame; a STAND-IN herd of eight 3-4 m waders at 365-385 m (nearer is under the Lip's edge), to delete when the creature lead's Lakestilts land; far fog from 0.18 of reach; the underside is cool slate. The rim item was skipped (the story has nothing built on the rim). Shots: [before](../lip/built/r3_before.png), [first](../lip/built/r3_first.png), [alt, pitch 0.17, no fighter](../lip/built/r3_alt.png). One camera cannot hold the rent's near edge (48 deg up) and the lake (17 deg down) in a 58 deg lens. Cost 254 -> 277 ms (+9%, lavapipe, relative); GPU mesh 76.8 -> 82.8 MB. All checks pass; a reviewer found no must-fix. **Cold read failed:** "a huge floating landmass ... roughly 40 m (plausible range 25-60 m)", true about 100 m over the eye; "nothing in the frame is a known-size object at the same depth". It asked first "why the foreground is a flat dark-green slab" -- the Lip's own turf edge-on fills the bottom 40% and hides the lake. The herd is not in the first frame, and the birds are specks. Review nits: the wing beat's scale goes negative (scale.rs:301); mist keys on any tall water rather than on the arena; meshes are re-added on each stream-in.
- **Offered, NOT passed (2026-12-07):** R2 in the real renderer, two passes (`look/r2-lid` 537ba0e, 1bd4e57, merged here so the line can see it). The lid is drawn as land: lit underside, root masses, 40-90 m trees, haze, clouds through the rent. Cost 254 -> 283 ms (+11%, lavapipe, relative); GPU mesh 76.8 -> 83.1 MB. All checks pass. **Every cold read failed:** second pass, spawn "a sweeping teal-blue overhang or ledge ... teal bushy trees on top of it ... stalactite-like growths"; up "a ceiling or vault overhead". Every reader put it at "tens of metres", with trees "5 to 10 m". Diagnosis: nothing in the frame gives scale. Found: the see-through fighter was the shot (a pitch above the horizon puts the eye in the head by design); the real start pitch looks down, so a player's first frame may not hold the lid; the sun lands the rent's light on the shore meadow, not the lake; the fall's spray reads as boulders.
- **Merged (9248bdc), offered:** the Lip's frame legible ([far_legible](../lip/built/far_legible.png), [far_rim](../lip/built/far_rim.png)): `Form::Shelf` (ragged lit rim, dark cool underside, hanging masses), the fall as a ragged sheet with white ropes and spray at its foot, a far sky's fog beginning at 75% of reach (Underfall only). Cold read (fresh reader): "the underside of a cave roof or a plateau held up by those pillars, seen from below", "a thin waterfall" -- partial: overhead and water, but not yet "land". Cost (lavapipe, relative): 261 -> 251 ms, GPU mesh 79.0 -> 76.2 MB. **Weak:** the hanging masses barely show; the fall's spray is behind the fighter in this frame; the Shelf is read as "far off". The fighter's see-through is the normal camera-close fade.
- **Before that (110db91):** the far sky -- the Shelf, stems and basin drawn to 1.5 km from the Lip.
- **Was the step:** the Lip's first frame on `--underfall` carries the far question -- the Shelf overhead on its stems and a skyfall at range, drawn as far silhouettes (renderer only, nothing in sim); before/after picture and frame time. The shade is NOT in this step (its band is an unbuilt patch).

Branch `claude/world-picture`. Owns how the world is drawn (`crates/game` renderer, `crates/look`).

- **Done (paper):** what limits distance ([far-limits.md](../picture/far-limits.md), with the Lip's target view); the shade drawn two ways ([a](../picture/shade-option-a.md), [b](../picture/shade-option-b.md)) and its three causes costed ([shade-cause.md](../picture/shade-cause.md) -> decision 0001, the island); skinning the families ([skinning-families.md](../picture/skinning-families.md)).
- **Half-done, unchecked, never built or screenshotted:** the far-view bench (stand-in Lip view, 4 views incl. `down`, cost readout, `scripts/far-bench.sh`) and the shade band (`look::dusk`, `game::dusk`, shader terms) -- both stopped by the usage limit mid-work. Saved as patches against main `8f6b7c9` in [wip/](../picture/wip/); also committed in local worktrees `.claude/worktrees/agent-ae47b364dfb2b2b25` and `agent-a56ceabee99c6893a`.
- **Next small step:** apply `wip/far-bench.patch` on this branch, make it build, take the `lip` still (eye 120 m up, Shelf edge 900 m, island ~13° up, Strider 40/85/110 m at 1 km).
- **Then:** the band on top of it; stills of the island for the coordinator's blind test; the frame-time budget decision; 3D stream distance (this seat's); the Lakestilts spike (grown vs sculpted). Queued before the park, not started: a rough grown picture of the creature lead's first three (Lakestilt adult and young, Brackenmaw) once their family code lands; the Shelf's funnel (hem ~85 m up, 280-420 m radius, bulbs) on the bench with its own picture test.
- **Needs from other seats:** the Underfall map (`--underfall`, engine lead); the final target view (Underfall lead).
- No GPU here: cost is relative on the bench until a real card is measured (steps owed in for-the-owner.md).
