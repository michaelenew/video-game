# The fall as the goal (Look developer, 2026-12-19)

Pictures, all `game --underfall --novice`, `WGPU_BACKEND=vulkan DEMO=0`, Xvfb 1280x760, lavapipe, release.
`open*` is `SHOT_OPEN=<out>` (the Novice's wake spot); `mid*` is `SHOT_IDLE=<out> SHOT_IDLE_EXTRA=200
SHOT_AT=0,330,100 SHOT_FACE=90 SHOT_PITCH=0.25`; `foot*` is the same with
`SHOT_AT=-20,520,40 SHOT_FACE=90 SHOT_PITCH=0.3`. `*_before`/`*_after` are the first pass (b599927b);
`*2_after` is the second pass.

Second pass. What held the eye at the wake spot was not the new hole's drawn pool but the **spot light**
down it (a 7 500 lux cone, hard-edged where it met the lake) with the drawn pool and the sky's ground
light on top. Now: the new hole's spot is 0.2 of the day's lux with a soft cone (`SPOT_NEW`,
`SPOT_INNER_NEW`), its drawn pool 0.08 (was 0.36) in a paler daylight colour (`NEW_DAYLIGHT_SHARE`) over
a longer feather (`FEATHER_NEW`), its share of the sky's ground light a quarter (`crystal::SKY_SHARE`).
The fall's spot is 2.2x and its pool 2.2 (was 1.1); its shaft is 1.0 held 0.9 at the lid. New: a glint
on the lake (`game::lightwell::glint`, `GLINT_*`): seven broken ribbons of the fall's daylight fanning
from its foot toward the Lip, fading with distance, swaying on the sim's clock (`scale::Drift`).
Also fixed on the way: `game::sound::roar` panicked at startup (two queries on `GlobalTransform`).

Third pass (2026-12-20, `docs/world/light12`): the shaft and the glint are light, not surface
(`game::lightwell::Light`, `light.wgsl`; `BEAM_*`, `GLINT_*` in `look::lightwell`).
