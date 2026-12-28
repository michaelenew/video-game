# Seed pod, four views, before | option 1 | option 2 | option 3

Taken 2026-12-28 from the fighter's own camera in the Underfall (`--underfall`), `places.sh`-style (`SHOT_PLACES`, 70 frames each), on the Look lead's commit 8cef3b01e (`POD_LOOK` 1, 2, 3) and, for "before", the line's own pod drawing (`3d504dbe6`).

| Sheet | Fighter (map metres) | Look | Pod |
| --- | --- | --- | --- |
| `pod_15m_before_1_2_3.jpg` | -104.5, 620.6 | yaw 90 degrees, 0.22 rad up | the practice pod low over the root stair, 15 m ahead |
| `pod_5m_before_1_2_3.jpg` | -104.5, 630.6 | 0.30 rad up | the same, 5 m |
| `pod_from_beneath_before_1_2_3.jpg` | -104.5, 634.6 | 1.15 rad up | the same, from under it |
| `pod_high_B_before_1_2_3.jpg` | -126.4, 519.0 | 0.98 rad up | pod B (`glide::PODS[1]`, 45.9 m up), 30 m off |

Notes: the class is the Champion (the HUD says so: `--p1 recruit` is not a name the flag knows at this commit); pictures are for looking, lit by the cave's own light, taken in one start so the later places are drawn after the first; no change was made to the drawing. Where "before" shows no pod the line's drawing is too small or too dark to see at that range.

## Round 2 (Look lead's a30886a9)

`r2_*_before_now.jpg`: before = the previous option 3 (the build at 8cef3b01e with `POD_LOOK=3`, the earlier sheets' last column), now = a30886a9, same four places. `r2_pod_15m_first_frame.png`: the pod from 15 m at the first frame the game draws (one extra frame asked for): the game started and drew it, no panic and no query conflict (B0001) in the log (`grep -ci panick` 0 for both runs).

## Round 3 (Look lead's d222a288)

`r3_pod_*_round2_round3.jpg`: left round 2 (a30886a9), right round 3, the four places as before. `r3_pod_15m_first_frame.png`: the first frame the game draws (one extra frame asked for). `r3_pod_C_from_below_side_root_top.png`: standing at -107, 633 (a little to the side, under the pod), looking 0.85 rad up at the root top and the pool of light. Start-up: no panic and no query conflict (B0001) in either log. Flicker or sorting of the additive core against the body cannot be judged from stills; none is visible in these.
