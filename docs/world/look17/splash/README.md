# The water's splashes, round two: cost first (Look, 2026-12-23)

## What the splashes cost before anything was changed

**The simulation tick.** `cargo run --release -p sound --example splashcost`, the Underfall,
two swimmers, one core of the build machine, 200 batches of 100 calls. Typical (the best was
within 2% every time).

| | nothing in flight | every pool full, flying | every pool full, all ending that frame |
| --- | --- | --- | --- |
| `World::splashes` | 0.37 us | 111 us | 0.37 us |
| `World::spent_in_water` | 0.39 us | 0.5 us | 92 us |
| `sound::cues`, whole | 0.98 us | 112 us | 136 us |

"Full" is 8 bolts, 28 shards and 96 Fans (gusts not filled), which no fight reaches: the
measured peak of effects is 44. Most of the 0.8 us idle is each query building the terrain
(0.29 us). Without the two queries `cues` is about 0.2 us idle; `da74d917` itself was not
built. The cues run once for each new frame, never for a re-simulated one
(`Soundscape::observe`), so rollback does not multiply this. The worst case is under 1% of a
frame. **Nothing was changed for it.**

**The drawing**, with `SHOT_SPLASHES=n,-75,416` holding n splashes, runs alternating 0/1/4/16
twice over, inside the build queue (software drawing, lavapipe, other sessions on the machine;
load 4 to 7). Frame time is the median of the last twelve readings.

| splashes | frame, ms (two runs) | transparent pass, ms | its vertex calls | `draw`, CPU |
| --- | --- | --- | --- | --- |
| 0 | 262, 269 | 23.9, 24.8 | 23500 | 0.7 us |
| 1 | 267, 273 | 25.9, 25.7 | 24259 | 6 to 7 us |
| 4 | 257, 263 | 24.6, 24.5 | 26536 | 8 us |
| 16 | 261, 185 (the machine quieter) | 27.2, 17.3 | 35644 | 11 us |

What carries to a real graphics card: the counts and the CPU. A splash was about 760 vertices,
sixteen about 12,000; `draw` is microseconds. What does not: the fill cost, which is a few
milliseconds here and inside the runs' own spread. 112 entities existed always, of 20,489 in
the scene: not measurable, and cut anyway in the redrawing below (48).

## What was changed

- **Seen through the water.** The water is a blended plane per 16 m tile and the splashes are
  blended too. Bevy orders them by mesh centre, so a tile nearer the eye was drawn over a mark
  at 78%. The splash materials now sort 40 m nearer (`depth_bias`). They still depth-test.
  This is why the 12 m shot was dim grey before.
- **Why the 22 m run-out could not be seen last round.** Two causes, and the larger was the
  picture itself: the shot went +x and ended behind a rock pillar (`SHOT_FACE` steers it, not
  `SHOT_YAW`). Aimed into open water, the old mark shows faintly. It is now a pale boil with a
  ring, up to twice its size by distance from the eye; its centre is where the shot ended
  (x and z exact).
- **Shape.** Thick three-sided tongues of uneven height and spacing with a broken jet, broken
  foam in place of flat shards, facet and foot-to-top shade baked into vertex colours (a lit
  material gets almost nothing in the Underfall and drew one grey). Shots grow up to 1.5 past
  12 m.
- **Dodge.** Nothing thrown forward, lower at the back, two lines of foam following the swimmer.
- **A fan** run out under water makes three boils, not five on one another.
- **Three parts a slot, not seven** (48 entities).

## Second pass (same day)

- **Colour** back to a pale blue-white, lighter, the facets about half as far apart, the feet of
  the tongues taking the water's blue (`look::palette`, `SPLASH_*`).
- **Dodge**: the collar of teeth is gone. A small burst of short drops where it began and two
  lines of foam behind, apart from start to end; no ring.
- **A run-out beside its own splash** (within 4 m, 30 frames) is a faint ring only, decided from
  the marks held (`view::splash::Marks::echo`).
- **Bubbles** of a run-out drawn at half strength.

## Cost after

Vertices and fill, measured on the first pass (0 and 16 alternating, load 5 to 9): a splash about
1300 vertices (was 760), sixteen 44092 transparent vertex calls against 23500 with none; the
transparent pass 34 ms with sixteen against 23 to 29 with none (software drawing; was 27 against
24). Entities 20425, 64 fewer. Not measured on a graphics card.

`draw`'s CPU on the second pass's shapes, one run each, load 12 to 15, timed inside the system
and then removed:

| splashes | 0 | 1 | 4 | 16 |
| --- | --- | --- | --- | --- |
| `draw`, us | 1.1 | 8.5 | 8.5 | 9.4 |
| first shapes (112 parts) | 0.7 | 6 to 7 | 8 | 11 |

Frame times of that run (500 to 580 ms) are load and say nothing.

Waterfall and pinewood (`--open`, at 772,-4) on the first pass, and the Anvil on both: zero
pixels differ, before against before and before against after.

## Pictures

`--underfall`, `DEMO=1`, from the fighter's camera; shore at `-81,420,3` facing +x, swimming at
`-30,548,3`; spent shots `SHOT_FACE=180 SHOT_YAW=3.14`. Before is the previous day-round's
binary. Sheets are crops at real size; columns are 3, 10 and 20 frames after unless said.

| Picture | What it is | What is still wrong in it |
| --- | --- | --- |
| before_shots | rows 5, 12, 16 m | 12 m washed out by the water plane; flat pale cut shapes |
| after_shots, after_near_10, after_far_10 | rows 5, 12, 16 m | Tongues still read as cut shards close up, with little volume now that the facets are closer in shade. At 5 m the faint run-out ring still shows as a second loop behind the crown |
| after_held_25m | a mark **held by `SHOT_SPLASHES`** 25 m from the shore fighter, not a fired shot; no real shot from this shore crosses past 16 m | small; found because it is under the crosshair. No before picture |
| after_dive_10, dodge | top row before, bottom after | The foam lines are stubby chains of chevrons more than foam; the drops are all one little cone shape; at 3 frames there is little to see. Quiet on the bright lake |
| spent | left before, right after; rows: Fan at 8 m, 10 and 25 frames; bolt at 22 m, 10 and 25 frames | **The bubbles still read as a second patch** nearer you at 10 frames, at half strength too; they would need to be fainter again or not drawn from above. At 8 m and 25 frames the three boils run into one wide loud band (left as it was). At 22 m slight |
| after_spent22_25 | full frame | a low pale patch only; no ring can be told from it at that slant |

## Not done

Not tried in the game: the rewind key, a crossing between places, a dodge well under water.
Nothing was heard (the sound is unchanged). `cues` still builds the terrain twice a tick; one
query in the simulation returning both would save 0.3 us.
