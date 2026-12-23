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

## Cost after

Same method, 0 and 16 alternating. Other sessions were on the machine (load 5 to 9).

| splashes | frame, ms (two runs) | transparent pass, ms | its vertex calls | entities |
| --- | --- | --- | --- | --- |
| 0 | 263, 310 | 23.4, 29.2 | 23500 | 20425 (64 fewer) |
| 16 | 294, 313 | 34.1, 34.0 | 44092 | 20425 |

A splash is now about 1300 vertices (was 760). That and the larger painted area cost more fill:
about 5 to 10 ms of software drawing with all sixteen up, against about 3 before. On a graphics
card 21,000 vertices is small; the fill was not measured on one. `draw`'s CPU time was **not
re-measured** (it was 11 us walking 112 parts; it now walks 48). 1, 4 and the dodge's own cost
were not re-measured.

Waterfall, pinewood (`--open`, at 772,-4) and the Anvil: before twice and after once, `DEMO=0
SHOT_FRAME=40 SHOT_RENDER=200`, zero pixels differ in every pair.

## Pictures

`--underfall`, `DEMO=1`, from the fighter's camera; shore at `-81,420,3` facing +x, swimming at
`-30,548,3`; spent shots `SHOT_FACE=180 SHOT_YAW=3.14`. Before is the last round's binary.
Sheets are crops at real size. Columns are 3, 10 and 20 frames after unless said.

| Picture | What it is | What is still wrong in it |
| --- | --- | --- |
| before_shots | rows 5, 12, 16 m | 12 m washed out by the water plane; flat pale cut shapes |
| after_shots | rows 5, 12, 16 m | 5 m: the same bolt's run-out further on is drawn over the splash and reads as one stack; its rising bubbles look like flat squares lying on top. Tongues still read as shards close up. Crown and jet shade little from each other. All grey-white: little of the water's colour |
| after_near_10, after_far_10 | full frames | as above |
| after_held_25m | a mark **held by `SHOT_SPLASHES`** 25 m from the shore fighter, not a fired shot; no real shot from this shore crosses past 16 m | small; found because it is under the crosshair. No before picture |
| after_dive_10, dodge | top row before, bottom after | The body now shows. The two wake lines join the crown into **one loop** and do not read well as a trail, least at 3 frames. Side tongues lie flat and spiky. On the bright lake the shaded faces are greyer and read less than the old pale ones |
| spent | left before, right after; rows: Fan at 8 m, 10 and 25 frames; bolt at 22 m, 10 and 25 frames | At 8 m and 25 frames the three boils and rings run into one wide band, too loud. Under-water bubbles are drawn over the water at full strength and read as a second patch nearer you. At 22 m it is seen if you look where you shot, still slight |
| after_spent22_25 | full frame | a low pale patch only; no ring can be told from it at that slant |

## Not done

Not tried in the game: the rewind key, a crossing between places, a dodge well under water.
Nothing was heard (the sound is unchanged). `cues` still builds the terrain twice a tick; one
query in the simulation returning both would save 0.3 us.
