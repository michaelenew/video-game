# Round 12, SIDES: the 4.0-4.5 m stops, the dead ends, and the first look (2026-12-21)

Branch `wt/sides12`. Level data only: `underfall/spray.rs` (the builder's hill, translated), `underfall/layout.rs`
(`HILL`), a new test `crates/sim/tests/underfall_sides.rs`, and two tools in `crates/play/examples/`
(`sides12.rs`, the bot's stops from a given spot; `sides12_scan.rs`, the bot's own `hemmed_in` scan run over the whole
Underfall). The main line's stones, the first step, `aim.rs`, the Oven, `land.rs`, `water.rs` and the creatures are untouched.

## 1. The eight "4.0-4.5 m" steps: what they are

The walk files cut the bot's words at 160 characters and keep no position for a stop, so the eight could not be read
off them. I **reproduced the bot's own scan** (`play::bot::hemmed_in`: five rings out to 9 m, 24 bearings, the ground
under 30 m above each) at every standable point of the Underfall (a 4 m grid, x -200..200, z -60..560, which takes in
the Lip, the plain, the terraces, the hill and the shore) and at every tread of the hill and every stand of the course,
and asked for the stops that read as the round-12 ones do: **nothing in a held jump's reach (3.97 m), the next ground
above 3.97 and under 5 m**. There are **eight in the whole pit**:

| # | Where | Feet y | Next ground up | What it is | Decision | Why |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | landing (36, 24) | 36.0 | 3.97 m | the chimney wall's first lean band (x 0-12, z 29-33; bands 1.5 m tall, tops at 37.5, 39, 40.5 m) | left | see below |
| 2 | landing (0, 28) | 36.0 | 4.48 m | same | left | |
| 3 | landing (-8, 32) | 36.0 | 4.45 m | same | left | |
| 4 | landing (-4, 32) | 36.0 | 4.46 m | same | left | |
| 5 | landing (12, 32) | 36.0 | 4.50 m | same | left | |
| 6 | landing (16, 32) | 36.0 | 4.45 m | same | left | |
| 7 | mountain top over the Lip (-176, -56) | 185.2 | 4.89 m | the rock above the Lip, y 185 | none | unreachable by anyone on foot: a bare ledge 140 m over the Lip |
| 8 | mountain top over the Lip (-200, -40) | 185.6 | 4.40 m | same | none | same |

**Six are one place, the foot of the chimney** (`layout::CHIMNEY`, `crag.rs`), on the landing a Novice stands on after
the first drop. The bot stops there on `go lid hole` (the landmark's map point is the Lip's own face, so it
"arrives" at 2.4 m from it, at y 36, and the Lip is 9 m up) and on `go crag` from the Lip. What it reads as "ground
4.5 m up" is the **lean of the chimney wall**, tiled in 1.5 m bands, each a little narrower than the one below
(`crag.rs`, "it leans back as it rises"): the lower bands are ledges 0.1 to 0.3 m wide. They are not stands and
nothing can be landed on them. They are left because (a) the chimney is the Lip's way back up and is *by design* a
wall-jump (a quarter metre off its face's gap fails the Champion's kick, `tests/underfall.rs`), so its geometry is not
free to change in a side branch; (b) lowering them to 3.6 m would not make a route: from a ledge a hand wide the wall
goes on up 12 m; (c) what the Novice sees is a 9 m cliff with a wall beside it, which is plainly an end, not a near miss.
The words the bot says there ("the nearest higher ground within 9 m is 4.5 m up") are the rig's to improve (a step
narrower than a body is not ground to jump to); I have not touched `crates/play`.

**Every other stop with "4.0-4.8 m up" in its words has a step in reach beside it.** On the hill's treads and its dome
the bot says "ground 3.5 to 4.0 m up within 9 m is in a held jump's reach; the nearest ground above a jump is 4.0 to 4.8
m up": the first half is the next tread (2 to 3.3 m up), the second the one after, or the dome's slope (0.8, rising 4 m in
5). At the Haiku's stall at (-59, 211), y 17 -- the foot of the old crag -- the sweep reads 3-4 m in reach in every cell
(printed with `FINE=-72,-50,200,224`). Nothing there is a near miss: it is slope. No stone was lowered or capped.

The other strict stop on the walkable set is the **main line's** (course stand 81, a Root at 183.7 m: next ground
4.84 m up). That stone is the main line's other worker's.

## 2. Dead ends: stones with 70-84 m drops and no way down

Sonnet B stood y 67 to 89 on the fall's stones; Haiku's hand landings cost -117, -524 and -45. **Every stone a Novice
reaches has a way down that costs nothing**, by hops of at most the free fall (9 m, `LANDING_Y`), across at most a
Novice jump (4.5 m):

- The course's foot and main line and the hill's three ways were put through the graph in
  `tests/underfall_sides.rs::every_stone_a_novice_reaches_has_a_way_down_that_costs_nothing`: nodes are every Foot and
  Line stand and every tread, entry and cap of the hill (181); a stone is *reached* from the apron or a hill entry by hops
  up (a rise up to 6.0 m caught, a gap of 3.0 m or a run of 4.5 m) -- **88 are reached**; each must have a stone of the
  set at most 9 m lower within 4.5 m, and following the lowest one from every stone must reach the ground in under 400
  hops. It passes on every stone: the main line's stones are 2.25 to 3.0 m apart in height, so each has the one before
  it to drop to, and every stone of the hill's three ways has the tread under it (2.0 to 3.3 m down).
- There is **no stone whose only way down is a long fall**: the branches' stones (roots, floats, bare stones: rises of 7.6
  and 14 m) are not reached by a Novice at all (`the_novice_fails_every_out_of_reach_hop`); for the movers who do reach
  them the drop back is the rise (7.6 m is free; the absurd 14 m is for the Elementalist's stones and the Dual mage's
  wings). I did **not** add water drops: none was needed, and a 3 m pool is no safe landing from 70 m.
- **What B and Haiku met is the rig's, not the pit's.** `go` and `climb` plan *toward* a landmark and refuse a step that
  ends no nearer, so a stone with a way *down* (every one has) looks like a dead end to the bot, and a human reading the
  bot's "a drop of 71-84 m beside it" does not hear that the stone below is a hop. For the Rig lead: a `climb down` /
  `go down` intent, or a line in the stop: "the stone you came from is 2.9 m down, 3.1 m back".
- Falls: a fall of 9 m or less costs nothing (the landing is the proof, `tests/underfall_catch.rs`); the 524-hp fall
  was a hand-made jump off a high stone, not a way off one. `a_fall_from_anywhere_the_novice_can_stand_is_survived`
  (`tests/underfall_course.rs`) already holds that none of them kills.

## 3. The first look

`tests/underfall_sides.rs::from_the_wake_spot_the_builders_hill_is_not_beside_the_fall` measures it from the wake spot
(-21, 23.8) at y 45:

| | bearing of its edges | off the fall | distance from the wake spot | distance from the fall |
| --- | --- | --- | --- | --- |
| the fall (the great fall's two ends at the lid) | 0.3 to 4.0 degrees | | 566 m | |
| **before**: dome at (-75, 240), r 62 | -30.0 to +2.1 degrees | **-1.8 degrees: overlapping** | 223 m | 350 m |
| **after**: dome at (-160, 380), r 62 | -30.6 to -12.0 degrees | **12.3 degrees clear** | 382 m | 264 m |

The test asks for 10 degrees clear and 250 m from the fall. **Where it went and why there**: the basin's flat floor is
the plain's width (x -130 to +110 at z 150-250, widening to -250..+280 at z 420), and a hill is 124 m across with its
dome. The west edge of the plain is where the old hill stood (the dome already touched the mountain), so a lateral move
gains nothing; the gain is to go on up the west shore, where the wall falls back at 45 degrees. The map allows a hill
no further off the fall's bearing than about 17 degrees clear at z 420, which is the cost of "far from the fall"
(253 m) -- the other way round is nearer the wake and nearer to the other way across. **I could not screen it**: the crag
is 80 m over the plain and the eye is 47 m, so a screen would be a mountain. It still shows at the right edge of the first
look, a spiral on a dark flank 300 px off the fall instead of beside it (`a_first_look.jpg`); the owner should say if that
is far enough or if the stair should be turned (a mirror of the treads about the hill's middle would put its east way
on the far side; I did not do it, the baked ways are one rotation of the den's mouth).

What moved: `layout::HILL` (-75, 240) -> (-160, 380); in `spray.rs` every baked `x` and `z` (the treads, stands, the
den's mouth and porch, the foot blocks and spills, the entries and caps) by (-85, +140) m; the heights are kept (the
hill stands on its own plateau at 1 m). Three entry heights and two cap heights were re-read off the new ground (12
cm at the most), and the east way's entry moved 28 cm so its first hop stays 3.4 m. `tests/fall_way.rs` passes
unchanged, so does everything else of the hill's (`a_dive_off_the_hill_is_survived`, the den, the summit's look into the
lid's hole). **One thing it broke, and the fix**: round 11's west way is dry at z 300-330 only because the old hill's plateau held
the ground up over the shallows there (`go waterfall` from the wake spot stopped at 213 m off, wading, in
`play/tests/intents.rs`). The plateau is kept at the old place as `layout::bank()` (the same stadium, `HILL_WAS`), flat at
1 m, no dome; the dome and crag went with the hill. `play/tests/landmarks.rs` used the hill as its terrain screen: its two
marks and the look moved with it (marks at (-178, 427) and (-76, 164), look 111; the second test's mark at (-177, 478)),
nothing loosened.

The hill is now on the west shore's shallows (0.7 m of water, wadeable) and its plateau lifts a dry island out of them;
a walker reaches it by wading 40 m off the west way. `camcheck underfall "-160,380 -140,360 -131,380 -150,355 -185,395
-100,345"`: 180 frames, 0.0 % cramped, 0.0 % snapped. The drawing budget is not spent: no solid was added or made bigger.

## 4. Pictures (the Novice's lit camera, `game --underfall --novice`, Xvfb 1280x760, lavapipe)

| Picture | Environment |
| --- | --- |
| `a_first_look.jpg`: the wake spot after the change | `DEMO=0 SHOT_OPEN=a.png` |
| `c_way_down.jpg`: the way down the hill, on the front way's tenth tread looking down the stair | `DEMO=0 SHOT_RENDER=150 SHOT_OUT=c SHOT_AT=-131,380,43.1 SHOT_FACE=233 SHOT_PITCH=-0.3` |

There is no picture of an eased or capped step: **no step was eased or capped** (section 1). A second attempt at the
hill from the west way came out as water and reeds and is not kept.

## 5. Plain faults

- Section 1 could not be done as written: the eight stops cannot be located from the walk files, and the eight I found
  by running the bot's scan are not the testers' (they say crag and lid-hole routes; mine are the chimney's foot and two
  unreachable ledges). If the lead has the full stop lines, send them and the stones can be named.
- The hill still shows on the first look (section 3).
- The wake spot's view of the hill is against the dark west wall now, and I judged only one picture of it.
- The new test's graph is a model of the hops (`CATCH_RISE` 6.0, `CATCH_RUN` 3.0, `DOWN_RUN` 4.5); it is the rule on
  paper, with the real hops in `tests/underfall_course.rs` and `fall_way.rs`.
