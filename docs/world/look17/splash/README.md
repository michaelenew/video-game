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
