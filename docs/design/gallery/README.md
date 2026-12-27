# Gallery — every creature, its arena, and a telegraph

> Taken on 2026-10-01: characters, skins and the painted look have changed since.

Headless captures of the bestiary as built (2026-10-01), for
[review.md](../review.md). Desktop renderer under a software Vulkan driver,
1280 × 760 scaled to 960 wide; the HUD is left on (the picker's list at the
right, frame number at the top). Player one is the Bulwark, standing still
(`DEMO=0`); the second fighter is player two.

How each was taken, so it can be taken again (`./scripts/screenshot.sh` with
these in the environment): the arena shots are `GAME_ARGS="--hunt <x>"`
with `SHOT_FRAME` 150–240 and a `SHOT_PITCH`/`SHOT_YAW` that puts the creature
on screen; the telegraphs are `SHOT_MOVE=<move>` with `SHOT_FRAME` 10–15, the
creature placed winding that move up at player one.

## In their arenas

| | |
| --- | --- |
| ![](ridgeback.jpg) **Ridgeback**, the proving ground — `--hunt ridgeback`. | ![](gnawers.jpg) **Gnawers**, the Commons: the pack coming in along the wall, the Big One at the right. |
| ![](hornback.jpg) **Hornback herd**, the low meadow: the bull and the herd beyond the boulders. | ![](hornback-escort.jpg) **The crossing**: the cart on the road, the herd ahead of it. |
| ![](mireback.jpg) **Mireback**, the Mire: the toad, and a brazier on its plinth. | ![](sandmaw.jpg) **Sandmaw**, the Pan: nothing to see — it is under the sand until it chooses to be; the rock islands. |
| ![](pair.jpg) **The Pair**, the Den: a cat on the far platform. | ![](broodmother.jpg) **Broodmother**, the Hollows: her legs and body under the vault. |
| ![](veilstalker.jpg) **Veilstalker**, the Ashwood: nothing to see, by design — snow, ash pits, braziers, the stream. | ![](mantis.jpg) **Mantis**, the Shrine: coming in between the columns. |
| ![](galewing.jpg) **Galewing**, the Cliffs: the bird overhead, out of reach. | ![](siegeshell.jpg) **Siegeshell**, the Last Valley: its legs and shell, walking at you. |

## A telegraph each

| | |
| --- | --- |
| ![](ridgeback-telegraph.jpg) **Ridgeback, the bite**: its floor marker filling under you. | ![](gnawers-telegraph.jpg) **Gnawers, the pile-on**: the ring crouching, each with its lane. |
| ![](hornback-telegraph.jpg) **Hornback, the charge**: the bull's lane drawn ahead of it. | ![](mireback-telegraph.jpg) **Mireback, the belly flop**: the ring of warnings under the toad's landing. |
| ![](sandmaw-telegraph.jpg) **Sandmaw, the rise**: the column breaking the sand and the circle it comes up in. | ![](pair-telegraph.jpg) **The Pair, the pounce**: the landing circle under you, the cat on the platform. |
| ![](broodmother-telegraph.jpg) **Broodmother, the slam**: her footprint drawn on the floor. | ![](veilstalker-telegraph.jpg) **Veilstalker, the tail spear**: the shimmer and the lane — all you see of it. |
| ![](mantis-telegraph.jpg) **Mantis, the lunge**: its lane down the court. | ![](galewing-telegraph.jpg) **Galewing, the Stoop**: the circle where it will hit, the bird above. |
| ![](siegeshell-telegraph.jpg) **Siegeshell, the stamp**: the foot over you and its disc. | |

## The jump courses

Taken 2026-10-04, rounds four and five, with `GAME_ARGS="--arena <name> --p1 <class> --p2 <class>"`,
`SHOT_FRAME=60`, `DEMO=0` and a `SHOT_PITCH` per course (about −0.2 looking out,
near level at the Spiral and the Spire); see [courses.md](../courses.md). The panel
at the right is the course list and the run. Grass is a path island, sand a
stepping stone, snow a checkpoint, wood the nest; grey rock is never the route.
Every tier is an unplayed guess. The panel lists each course's big jumps (round five).

| | |
| --- | --- |
| ![](course-stair.jpg) **The Stair** (easy), the Champion. | ![](course-causeway.jpg) **The Causeway** (easy), the Blood mage. |
| ![](course-spiral.jpg) **The Spiral** (hard), the Elementalist: ledges climbing round the pillar, the pad on the left, the chimney's balcony up and right. | ![](course-falls.jpg) **The Falls** (hard), the Reaver: the stair and the arch ahead. |
| ![](course-slalom.jpg) **The Slalom** (hard), the Dual mage: stones between the pillars, the cave mouth beyond, the span's runway on the left. | ![](course-fork.jpg) **The Fork** (hard), the Champion: the high road's wall up and right, the low road's stones ahead. |
| ![](course-spire.jpg) **The Spire** (barely possible), the Elementalist. | ![](course-gulf.jpg) **The Gulf** (barely possible), the Reaver: the runway, the 18 m gulf, the high line up and right. |
| ![](course-reach.jpg) **The Reach** (proving ground), the Reaver on the hub: the gap lanes ahead, a yellow block per five metres at each takeoff. | ![](course-waterfall.jpg) **The Waterfall** (hard), the Reaver: the shore's basalt pavement, the pool's stones and the cliff behind, the falls down its middle. |
| ![](valley-waterfall.jpg) **The Waterfall in the valley**, the Champion at the head of the Pinewood (`SHOT_AT=772,-4`): the road ends at the pool, the cairn at the foot, the ledges up the cliff either side of the falls. | |

## The valley

Taken 2026-10-08 with `GAME_ARGS="--arena <place>"` (Hearth with nothing, since
it is where the game starts), `SHOT_PITCH=0.12` and the Bulwark's demo
throwing slams; see [valley.md](../valley.md). The line under the scoreboard
is the valley's: the place, and how many creatures the journey has beaten.
The plan beside them is `cargo run -p look --example valley`.

| | |
| --- | --- |
| ![](valley.png) **The plan**, every place from above, Hearth at the top: seams boxed (gold open, grey behind a waystone), waystones yellow, cairns white, vines green (vines removed 2026-10-16; the sheet is older), updrafts pale rings. | ![](valley-hearth.jpg) **Hearth**: the square, and the stair up the inside of the wall to the lookout on the left. |
| ![](valley-ring.jpg) **The Ring**, through Hearth's north door: the proving ground in sand, the one place you can fight each other. | ![](valley-mouth.jpg) **The Mouth**: the road out of the gate, the river on the left, the scree rising to the Step. |
| ![](valley-bank.jpg) **The Bank**: the den's mouth at the foot, the ten-shelf stair up the face, the vine at its south end (since removed). | ![](valley-shelves.jpg) **The Shelves**: on the first terrace, the traverse's ledge along the right-hand wall. |
| ![](valley-pinewood.jpg) **The Pinewood**: the trunks, the Highlands' stair up the left wall, the chimney's ledges between the giant trunks ahead. | ![](valley-saddle.jpg) **The Saddle**: on the west platform's turf, the ridge running out ahead to the spires. |


## Crossbreeding lineages (`breed/`)

Nine lineages from `sim::breed` ([exploration/0022](../exploration/0022_crossbreeding.md)), drawn by `scripts/breed-sheet.py`: `lineages_low.png` is drift alone (no trophies, 60 generations), `lineages_med.png` one trophy every four generations, `lineages_high.png` a trophy every generation, six lineages each; the `_posed` sheets are the same bodies mid-stride, which is nearer what they will look like moving, and the `_flight` sheets the same with wings spread (airborne if it flies, flared on the ground if not); limb segments are drawn along their bones, wings by what they are made of (feathered, membrane, furred). Each frame is the built body isometric on a gridded ground, its limb plan and minors; a red frame is a generation a major moved.

### How they move (`breed/motion/`)

Drawn by `scripts/breed-motion.py` from `breedcheck -- film` and `-- strides` ([exploration/0022](../exploration/0022_crossbreeding.md) §10). `moves_<name>.png`: one row per move, seven frames -- rest, a third into the windup, cocked (the tell), mid-strike, struck, the end of the held punish window, recovered. Red spheres are what the strike hits (fainter: earlier frames of the sweep; a flat red disc is a shockwave along the floor, which a jump clears); orange rings through the windup are where it will land, drawn from the hit. The row's header gives its frames, its answer, and the lane and range the hit was *measured* to reach. `in_game_keep.png` is the game itself (2026-10-18, `--range sky-shrine`, staged): a pink egg and a gold trophy under their columns of light, and a Hornback morph fed three Galewing feathers at the player's heel, with the lines about it at the bottom left. `moves_hornback_spades.png` is a Hornback on a digger's forelimbs, the mole that burrowing passes on as; under the floor nothing is drawn, the ground churning over it is a brown ring, and the orange ring through an eruption's windup is where it will come up. `gaits_<name>.png`: one row per gait, slowest first, eight moments of its cycle and a footfall diagram (dark: the foot is on the floor).

## The Shadow Reaver, as a character

The first class drawn as a character rather than a mannequin
([exploration/0024](../exploration/0024_a_character_done_properly.md),
2026-10-20), in the painted look. Each is `GAME_ARGS="--versus --p1 reaver
--p2 champion --look brushed"`, `DEMO=0`, `SHOT_FRAME=120` and a
`SHOT_PORTRAIT`, cropped.

| | |
| --- | --- |
| ![](reaver/front.jpg) **Her**, `SHOT_PORTRAIT=0,25,2.5,1.0`; her shadow, in ink, behind her. | ![](reaver/side.jpg) **From the side**, `0,95,2.5,1.0`: the coat tails, the pauldron on her left. |
| ![](reaver/face.jpg) **Her face**, `0,15,0.85,1.63`: the hood's brim, the mask over the nose. | ![](reaver/reaping.jpg) **The Reaping**, `SHOT_REAP=1 SHOT_FRAME=14`, `1,150,4.5,1.0`: five of her, in ink. |
| ![](reaver/tally_4.png) **Four marks**, `SHOT_TALLY=4 SHOT_FRAME=3 DEMO=0` from the fighter's own camera, cropped: small dark pips, as before. | ![](reaver/tally_full.png) **Five**, `SHOT_TALLY=full`: bigger crimson pips whirling under a turning crown -- unmistakably not four. |
| ![](reaver/tally_broke.png) **A full tally breaking**, `SHOT_TALLY=broke`: all five fly apart at once. | ![](reaver/tally_sentence.png) **The Sentence**, `SHOT_TALLY=sentence`: the ring on the floor closes as its time runs out. |
| ![](reaver/tally_echo.png) **The echo**, `SHOT_TALLY=echo`: the ring going out from him as it goes off. | |
| ![](reaver/cut.jpg) **A cut**, `DEMO=1 SHOT_PRESS=L:2 SHOT_FRAME=10`, `0,70,3.0,1.0`: the Reave's ribbon (straight here because the software renderer draws one picture for every five frames). | |

## The Reaver's setups and cash-ins, filmed (2026-12-16)

The promise card ([0040](../exploration/0040_reaver_setups_and_cash_ins.md), R6 and R16), from the
Reaver's own camera, in `reaver/battery/`: **real sequences, played from the buttons**, not
`SHOT_TALLY` states (except R6, which only asks for four marks against five at a distance). Each is
`./target/debug/game --versus --p1 reaver --p2 <bulwark|champion>` with `DEMO=1`, a `SHOT_PRESS`
script for her (`SHOT_PRESS2` for him, added for this) and `SHOT_FRAME=<frame>`; which frame is
which was found with `cargo run --release -p sim --example shotplan` and the scripts are below.
Cropped to 960 wide; the HUD is on. **Taken before `E` went from 120 to 80 and before Gallows led its target** (the frames and the contacts are the same; his health bar in the Sentence and Gallows pictures is the older, larger loss).

- **S1, five marks** (`SHOT_LOOK=-4133`, the Bulwark 8 m off at the far end of the Anvil):
  `R:2,_:19` then `M:2,_:10` fourteen times. Marks land at frames 52, 89, 125, 161 and 193 (the
  fifth is the shadow coming home), the hold breaks at 433.
- **S2, the Sentence and its echo** (`SHOT_LOOK=0`): `W:50,E:2,_:44,L:2,_:30,W:25,L:2,_:30,W:20,L:2,_:300`;
  lands at 68, echo at 307.
- **S3, a Plunge on an attacker** (`--p2 champion`, `SHOT_PRESS2=_:76,L:2`):
  `W:25,SPACE:40,P-8192+L:2,_:100`; lands at 81, stagger 44.
- **S4, Gallows on a jumper** (`--p2 champion`, `SHOT_PRESS2=_:213,SPACE:30`, `SHOT_LOOK=-4133`):
  S1's first twelve throws, then `_:20,W:28,_:6,P4000+SPACE+L:2`; five marks cashed at 233, two left.

| | | |
| --- | --- | --- |
| ![](reaver/battery/r16_five_f186.jpg) **Wind-up to five, f186**: four marks, *faint violet dots* above him -- seen at 8 m only by looking for them; he is a small dark figure on the Anvil's box, the same blue, and the dots are drawn over the wall behind his head. | ![](reaver/battery/r16_five_f193.jpg) **Five reached, f193**: the crimson ring and five discs. Unmistakable; no fault but size at this distance. | ![](reaver/battery/r16_five_f205.jpg) **After, f205**: held, ring turning. |
| ![](reaver/battery/r16_flicker_f385.jpg) **The hold, f385**: steady. | ![](reaver/battery/r16_flicker_f418.jpg) **Last 40 frames, f418**: visible... | ![](reaver/battery/r16_flicker_f419.jpg) **... and f419**: *gone*; it blinks off in blocks of three frames. Reads, but it is the whole ring and every pip vanishing, not a flicker. |
| ![](reaver/battery/r16_flicker_f424.jpg) **f424**: back. | ![](reaver/battery/r16_flicker_f425.jpg) **f425**: gone. | ![](reaver/battery/r16_break_f430.jpg) **Break, f430**: the ring just before. |
| ![](reaver/battery/r16_break_f434.jpg) **f434**: the five discs bunched in one clump, the ring gone. | ![](reaver/battery/r16_break_f445.jpg) **f445**: all five flying apart, ring gone. Plain. | ![](reaver/battery/r16_sentence_f60.jpg) **Sentence wind-up, f60**: nothing on him; her body and the box hide the cut. *No telegraph.* |
| ![](reaver/battery/r16_sentence_f69.jpg) **Landing, f69**: the violet burst on him and the red ring on the floor -- but the **ring is behind her body and half of it is lost**; from her camera at melee range she stands between it and the lens. | ![](reaver/battery/r16_sentence_f100.jpg) **After, f100**: the ring on the floor round him, partly behind her. | ![](reaver/battery/r16_echo_f304.jpg) **Echo coming, f304**: the closing ring. |
| ![](reaver/battery/r16_echo_f308.jpg) **Echo, f308**: a small ring starting at his chest and *two violet dots* above his head -- the two marks it lays, close to invisible. No flash. | ![](reaver/battery/r16_echo_f320.jpg) **f320**: the ring going out, wide, red, clear -- the one part that is plain. | ![](reaver/battery/r16_plunge_f77.jpg) **Plunge, f77**: her dive and his poke winding up, overlapping on the screen. |
| ![](reaver/battery/r16_plunge_f81.jpg) **Contact, f81**: a violet star at his head, small, behind her ghosted landing. *The hit itself is small.* | ![](reaver/battery/r16_plunge_f95.jpg) **Staggered, f95**: a violet ring and a white spot on him. Reads as "something is on him"; not as a stagger. | ![](reaver/battery/r16_gallows_f222.jpg) **Gallows wind-up, f222**: five marks over a jumper. |
| ![](reaver/battery/r16_gallows_f233.jpg) **Cash-in, f233**: the slash on him in the air, five marks gone, two faint dots left, his bar nearly gone. | ![](reaver/battery/r16_gallows_f247.jpg) **After, f247**: she hangs at the top of the drive in a white burst and he has been thrown eleven metres, tiny and far, the two kept marks two specks over him -- *the carry is hard to see and harder to follow up.* | |

**R6, four against five at 4, 8 and 15 m** (`SHOT_TALLY=<4|full|0>@<metres>@25`, `SHOT_YAW=0.44`),
measured against the same picture with no marks: five's mark art is 126, 97 and 63 px wide and the
four's 63, 49 and 28 -- **2.0, 2.0 and 2.25 times**, six and a half times the pixels, crimson
(171, 63, 66) against a washed violet (136, 96, 94; 92, 80, 103 at 15 m).

| | |
| --- | --- |
| ![](reaver/battery/sheet_r6.jpg) **Left column four, right five; 4, 8 and 15 m.** Five reads at every distance. Four is faint at 4 m, a few specks at 8 and **not visible at 15** -- a fault of the four, not of the card, which asks that five be plainly different. | ![](reaver/battery/sheet_s1.jpg) **S1 on one sheet**, cropped round him. |

**Why the older pictures (`reaver/tally_*.png`) had marks "in front of a wall with no opponent":**
the victim was in them -- the dark figure under the pips -- but small, the same blue as the box
behind him, and `SHOT_TALLY` stood him six metres in front of her in front of the Anvil's box with
the marks drawn at head height over it. Wrong staging and low contrast, not a missing body. The
marks are drawn in the right place.

## The Reaver's art pass, filmed (2026-12-16)

Real sequences from her camera (the scripts S1-S4 above, plus `Q:2,_:90` for the lotus), each frame
a separate run stopped on `SHOT_FRAME` and waited for with `SHOT_LOG=1`; in `reaver/art/`, one sheet a
line of the card in [0040](../exploration/0040_reaver_setups_and_cash_ins.md). Faults:

| | |
| --- | --- |
| ![](reaver/art/a1_count_1to4_and_five_at_4_8_15m.jpg) **A1**, 1-4 marks at 8 m, four at 4 and 15 m, five at 4 and 15 m (`SHOT_TALLY`). The 4 m shots are framed badly: the row is cut by the edge. | ![](reaver/art/a2_five_lands_f186_193_196_203.jpg) **A2**, the fifth landing: the row, the flare, the snap, the ring. The flare's pale pink is the tonemapper's. |
| ![](reaver/art/a3_hold_runs_down_f390_410_425_436.jpg) **A3**, the hold running down: the ring closing to a clump. | ![](reaver/art/a4_break_f436_438_441_445_450.jpg) **A4**, the break: streaks that read as fat petals. |
| ![](reaver/art/a5_cash_in_one_mark_five_marks_gallows.jpg) **A5**, a one-mark Reave, a five-mark Reave (`SHOT_TALLY=1@2.2@0`, `L:2`), then Gallows: the big ball hides the victim. | ![](reaver/art/a6_plunge_reel_side_then_her_camera.jpg) **A6**, the reel from the side, then from her camera, where her own body hides most of it. |
| ![](reaver/art/a7_sentence_lands_and_counts_down.jpg) **A7**, the Sentence at landing and 32, 132, 222 frames in. | ![](reaver/art/a8_echo_f290_307_310_316.jpg) **A8**, the echo; the flash is modest at a small echo. |
| ![](reaver/art/a9_gallows_kept_marks_f247_262.jpg) **A9**, two kept marks on a jumper 11 m off. | ![](reaver/art/a10_lotus_thrown_f10_18_67.jpg) **A10 (missed)**: the lotus thrown, the shadow and the blades not one thing. |

## The Reaver's art pass, second round (2026-12-16)

The lotus thrown as one figure (A10), and no white wash (A13, A14). Sheets `b10_*`, `b13_*`, `b14_*` in
`reaver/art/`, six frames to a sheet from her camera, each frame filmed on its own run
(`SHOT_FRAME`, `SHOT_LOG=1`); the `a*` sheets above are the before. Verdicts and faults in
[0040](../exploration/0040_reaver_setups_and_cash_ins.md).

| | |
| --- | --- |
| ![](reaver/art/b10_lotus_thrown_8m_f10_11_12_14_17_22.jpg) **A10**, `Q:2` at about 8 m: path, spokes, ring and bigger stars. | ![](reaver/art/b10_lotus_thrown_15m_f10_12_14_20_30_45.jpg) **A10** at about 15 m. |
| ![](reaver/art/b13_five_mark_reave_f10_13_16_20_24_28.jpg) **A13/A14**, a five-mark Reave at melee range (`SHOT_TALLY=full@2.2@0`, `L:2`). | ![](reaver/art/b13_gallows_cash_f234_235_237_240_244_250.jpg) A Gallows cash-in on a jumper. |
| ![](reaver/art/b13_echo_f308_310_312_314_317_322.jpg) The full echo. | ![](reaver/art/b14_break_f436_438_440_443_447_452.jpg) The break, crimson and violet. |
| ![](reaver/art/b14_count_4_at_8m_4_at_15m_5_at_15m.jpg) The count after the colours changed: four at 8 m, four at 15 m, five at 15 m. | |

## The Reaver's art pass, third round (2026-12-17)

The lotus as a thrown thing (A15-A17): no floor diagram, the blades at 0.44 m flying as a tight cluster
with short violet and crimson trails and opening where it lands. `c15_*` in `reaver/art/`, six frames to a
sheet from her camera, one capture at a time; the `b10_*` sheets above are the before. Verdicts in
[0040](../exploration/0040_reaver_setups_and_cash_ins.md).

| | |
| --- | --- |
| ![](reaver/art/c15_lotus_thrown_8m_f10_11_12_14_17_22.jpg) **A15**, `Q:2` at about 8 m. | ![](reaver/art/c15_lotus_thrown_15m_f10_12_14_17_22_40.jpg) **A16**, at about 15 m; the disc over the target is a mark pip, not the lotus. |
