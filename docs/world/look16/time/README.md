# What three pieces of drawing cost (Look, 2026-12-23)

**Verdict: none of them is too dear.** No frame anywhere got measurably slower. One thing was worth fixing
(the colours' 45 ms at startup, now 19 ms) and one was fixed on request (the flare's idle draw).

Before is `3243d8d3`, after is `a11da88b`; between them: creature colours, den mouths with the first-class
flare, and the swimming poses. Both binaries are release builds with the same uncommitted logging patch in
`profile.rs` (every frame's time, and vertices in view).

## How it was measured, and what carries

Headless, 1280x760, lavapipe on four cores, `--profile`, standing still, `DEMO=0` (swim: `DEMO=1`). Each run
32 or 45 s; the second half is read. Three runs a side (two for flare and swim), before and after alternating,
all through the build queue; no other game, cargo or rustc process was seen at a run's start or end. Load was
2 to 3.7, mostly the previous run's own.

- **Carries to a real graphics card:** vertices, triangles, meshes, mesh memory, and CPU time of the main
  thread and the task pool.
- **Does not carry:** frame time. It is 150 to 450 ms here and almost all software fill; it moves 10 to 20 %
  between identical runs. "Driver" CPU (not shown) is lavapipe's own.
- **Not measured:** draw calls (the profiler does not give them; meshes in view is the nearest), and CPU time
  of single systems (no trace build).

Figures are the runs in order. Frame time is median (95th percentile) in ms; CPU is main + pool, ms a frame.

| Scene | Side | Frame ms | CPU ms | Meshes in view | Vertices | Triangles |
| --- | --- | --- | --- | --- | --- | --- |
| 1. Four creatures at 9 m | before | 251 (271), 217 (226), 219 (230) | 23.2, 20.4, 21.8 | 2303 | 806.9k | 907.0k |
| `SHOT_AT=-24,134,20` | after | 261 (278), 231 (254), 231 (260) | 22.8, 22.9, 21.3 | 2305 | 808.4k | 907.6k |
| 3. U07's den at 8 m | before | 291 (310), 276 (298), 273 (296) | 22.6, 23.3, 21.0 | 2185 | 1126-1129k | 911-916k |
| | after | 274 (299), 294 (318), 272 (283) | 20.4, 22.5, 20.9 | 2185 | 1123-1126k | 911-916k |
| 5. Swimmer mid-attack | before | 226 (245), 219 (226) | 19.3, 19.8 | 1203 | 622.4k | 760.5k |
| | after | 220 (231), 221 (233) | 17.8, 19.0 | 1204 | 622.4k | 760.5k |
| 6. Versus stage | before | 203 (227), 183 (198), 177 (183) | 16.9, 16.3, 16.9 | 116 | 168.2k | 207.8k |
| | after | 202 (237), 188 (212), 177 (194) | 17.4, 17.2, 16.9 | 116 | 168.2k | 207.8k |
| 6. Pinewood | before | 430 (458), 407 (418), 417 (429) | 25.0, 25.8, 25.7 | 240 | 586.4k | 784.4k |
| | after | 412 (423), 416 (437), 411 (420) | 24.6, 25.2, 25.2 | 240 | 586.4k | 784.4k |

Before and after overlap everywhere. The creature scene's middle run is 219 before and 231 after (5 %), inside
a before-only spread of 217 to 251, with 0.2 % more vertices; nothing there points at a real cost.

**Mesh memory** (GPU): creatures 161.5 to 161.6 MB, den 171.8 to 171.6 (less grass), versus 53.1 to 53.2,
Pinewood 166.7 both.

### 4. The flare

The simulation is frozen with `SHOT_FRAME` 8, 20 and 80 frames after the take (at 80 the flare is over), on the
after build, so the flare is the only difference. Before has no way to take a class in a picture.

| Age | Frame ms | CPU ms | Meshes | Vertices | Triangles |
| --- | --- | --- | --- | --- | --- |
| 8 | 162 (189), 165 (171) | 18.4, 18.4 | 839 | 984.7k | 881.7k |
| 20 | 155 (178), 162 (168) | 17.4, 18.8 | 839 | 984.7k | 881.7k |
| over | 163 (179), 157 (161) | 18.3, 19.7 | 817 | 982.9k | 879.3k |

22 meshes, 1.8k vertices and 2.4k triangles for 66 frames. Its two shells and ring are see-through, so on a real
card their cost is fill, which this machine cannot judge; they are round one body, or two.

### 2. The first waking

`skin_paint_report` (the painter's own cost, same machine):

| | before | after |
| --- | --- | --- |
| Meshes, vertices, bytes | 880, 303042, 17.7 MB | the same |
| Cold, in all / worst begin frame / worst paint frame, ms | 332 / 14.2 / 2.90 | 333 / 10.7 / 2.71 |
| Warm | 193 / 0.03 / 2.20 | 198 / 0.07 / 2.46 |

No frame over 16 ms of the painter's, before or after. In the game, the worst of frames 2 to 10 is 1.7 to 1.9 s
on both sides (the place loading, software pipelines), and of frames 11 to 40 is 262-297 ms before and
264-324 ms after, which is the frame time itself.

### 5. The swimmer's pose

`pose_for` on the after build, microseconds a fighter a frame: attacking 0.96 dry, 1.89 swimming; idle 0.68,
1.42; dodging 1.10, 0.90. So at most 1 us more a swimming fighter. `view/tests/budget.rs` passes on both sides
in the same 2.1 s; it prints no time and has no swimming attack in it.

### 6. Launch to first frame

Seconds from launch to the first `Update`, three runs: versus 4.15, 3.96, 4.01 before and 3.99, 3.92, 3.91
after; Pinewood 4.33, 3.88, 3.87 and 3.88, 3.81, 3.86; Underfall (creature scene) 5.19, 5.00, 5.02 and 5.68,
4.97, 5.26. The 45 ms is below this noise, so it is timed by itself below.

## What was changed

| What | Before the fix | After |
| --- | --- | --- |
| `look::brood::coats()`, once at startup in every arena | 45.5 ms | 18.6-18.8 ms |
| `game::ascend::draw` with nothing playing | walks all 21 parts a seat every frame | returns before the parts |

- `coats()` stops after the first pass that changes no kind's colour: the passes go 64, 24, 4, 0 changes, and
  the other eight repeated the fourth. Same colours (the hash of the result is the same before and after).
  Not moved to "only where a creature can be": it would be paid on walking into one, as a 19 ms frame. Not
  baked: a table would have to be remade on every colour change.
- The flare's draw keeps one flag. The idle cost was never measurable.

Left alone: `look::cover::Field::cool`, called every frame in the Underfall, 0.18 us. The swim pose.

## Pictures

None committed: no drawing changed. The scenes were looked at to see they held what they claim. The fixed
build was not run for pictures.

## Checks

`fmt`; `look` tests (91 passed, 1 ignored); `game`'s wild, ascend, cover and marks tests (11 passed, 1 ignored).
Clippy did **not** finish for `look` and `game`: with dependencies it stops on lints already in `crates/sim`, and
with `--no-deps` it waited on the build queue past the deadline.
