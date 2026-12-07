# Look lead (was the picture lead) -- ACTIVE, paced, 2026-12-07

Widened by the owner: aesthetics AND animation. One small step at a time (lead-brief PACE).

- **Merged (110db91, line d63aec7):** from the Lip on `--underfall`, the Shelf's underside overhead, four stems and the basin to 1.5 km now draw ([before](../lip/built/far_before.png) / [after](../lip/built/far_after.png)); a "far sky" (reach > 1200 m: dome, far plane, wash sky test, stream to 1500 m) gated to the Underfall by a look test. Cost on lavapipe (relative): frame 246 -> 281 ms (+14%), meshes in view 992 -> 1182, GPU mesh 62 -> 74 MB. **Weak:** the fall reads as a thin dark pole; no land past 1.5 km; browser path not looked at.
- **Now (one step, a developer on it):** make the Lip's frame legible -- the fall reads as water (width, white, streaks, mist); the Shelf reads as land (broken rim, relief under it, sky between rim and wall); why the fighter is see-through. Then a fresh reader shown it cold must say "there is land up there" unprompted.
- **Was the step:** the Lip's first frame on `--underfall` carries the far question -- the Shelf overhead on its stems and a skyfall at range, drawn as far silhouettes (renderer only, nothing in sim); before/after picture and frame time. The shade is NOT in this step (its band is an unbuilt patch).

Branch `claude/world-picture`. Owns how the world is drawn (`crates/game` renderer, `crates/look`).

- **Done (paper):** what limits distance ([far-limits.md](../picture/far-limits.md), with the Lip's target view); the shade drawn two ways ([a](../picture/shade-option-a.md), [b](../picture/shade-option-b.md)) and its three causes costed ([shade-cause.md](../picture/shade-cause.md) -> decision 0001, the island); skinning the families ([skinning-families.md](../picture/skinning-families.md)).
- **Half-done, unchecked, never built or screenshotted:** the far-view bench (stand-in Lip view, 4 views incl. `down`, cost readout, `scripts/far-bench.sh`) and the shade band (`look::dusk`, `game::dusk`, shader terms) -- both stopped by the usage limit mid-work. Saved as patches against main `8f6b7c9` in [wip/](../picture/wip/); also committed in local worktrees `.claude/worktrees/agent-ae47b364dfb2b2b25` and `agent-a56ceabee99c6893a`.
- **Next small step:** apply `wip/far-bench.patch` on this branch, make it build, take the `lip` still (eye 120 m up, Shelf edge 900 m, island ~13° up, Strider 40/85/110 m at 1 km).
- **Then:** the band on top of it; stills of the island for the coordinator's blind test; the frame-time budget decision; 3D stream distance (this seat's); the Lakestilts spike (grown vs sculpted). Queued before the park, not started: a rough grown picture of the creature lead's first three (Lakestilt adult and young, Brackenmaw) once their family code lands; the Shelf's funnel (hem ~85 m up, 280-420 m radius, bulbs) on the bench with its own picture test.
- **Needs from other seats:** the Underfall map (`--underfall`, engine lead); the final target view (Underfall lead).
- No GPU here: cost is relative on the bench until a real card is measured (steps owed in for-the-owner.md).
