# Worker brief, ready: Lakestilts stage 2 (one Sonnet developer, worktree, no pushing)

Start from `claude/world-creatures`; commit locally on `work` only. CLAUDE.md binds.
Read: `creatures/lakestilts.md`, `notes/stage2-lakestilts-diffs.md` (a pack IS a species; the young is a KIND; Hornback herd is the precedent), decision 0106, `crates/sim/src/family/`, `docs/world/budgets/frame.md`.

1. Register species 14, Lakestilts, as a pack species like the Hornback herd: kinds adult (crown 3.6 m; sentinel 3.8 m if kinds allow) and young (1.8 m), sizes from the family cuts. No change to World, Critter, CritterKind fields, aim.rs, Terrain, the Oven's shape -- else stop and report.
2. Living before fought: stand, walk, drink (sentinel head-down/up on an irregular rhythm), young kept inside; startle (seen by an alert adult within 16 m, a blow on a wader, a loud move within 10 m: drop > 2 m, sprint/dash/blink, an attack that hits) -> Alert (all heads up: the first sign) -> 2 s leg-ripple -> bolt away from the startler. Moods: calm/drinking, uneasy, alert, bolting. State only in the pack's own memory.
3. Spawnable on an existing arena (7 adults, 3 young) and loadable by the play tool (`docs/world/playbook/tools/play.md`).
4. Tests: 1,200 frames on the ground; a startle bolts away; zero allocation; determinism; per-step cost of `World::advance` with and without the herd, dev and release, printed.
5. Page fix: lakestilts.md says one species (id 14), adult and young as kinds.
6. Watch once with `scripts/play.sh`: stand 20 s near the herd, then sprint at it; 5 lines with frames; one `eye` picture in `notes/lakestilts-stage2/`.
7. Checks: fmt, clippy --workspace --all-targets, scripts/versus-check.sh, cargo test --workspace (only `a_frame_of_simulation_fits_its_budget` failing: rerun once, report the number).
Report: commit, costs, every check's result, shared needs not met. Notes in `notes/lakestilts-stage2.md`.
