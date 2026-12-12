# Engine lead -- status (2026-12-07)

- Done: `scripts/versus-check.sh` (51 tests, green; 8m18s cold, 30s warm); build budget `docs/world/budgets/build.md`;
  species COUNT 14->17 stopgap (0003 revised); 0002. Offered to the coordinator at 71e53b1+.
- Checked at 71e53b1: fmt clean; clippy warnings only, none that block (two seen, in pair.rs and beast.rs, which this change did not touch; the rest not read); cargo test --workspace --no-fail-fast, 203 binaries, 0 failed.
- Frame budget finding: `docs/world/budgets/frame.md` -- the flaky test is the machine, but a valley chase is 190-250 µs of 347 (1.4-1.8x headroom). Many lives must pay for itself.
- Underfall as its own map (b5de626): `atlas::of(ArenaId)`, stub `sim::underfall` (ArenaId 91, one flat place), `--underfall` / `?underfall`, camcheck. No World/hash change. Reviewed; chase cost before/after within noise (Champion chase 185.4 -> 189.1 µs median, Elementalist flat). Known gap: no runtime map switch (stream cache not reset).
- Chase cost cut (4974853): land `isqrt` in u64 when it fits; checksums equal every frame, 6 classes x 22 scenarios; chase 204 -> 190 µs. Gate proposal for the owner: 0004 (thread CPU time; timing on its own line in versus-check). Workspace 214 binaries 0 failed; clippy warnings only (29, existing).
- Land-height cost (5aa2320, 3b70e92): a sample visits only the way pieces near its 8 m cell; the land's memo no longer sends half-metre neighbours to one slot; `resolve_among` asks each point once. Heights and per-frame checksums identical (6 classes x 22 scenarios + herd idle/scripted/startled, 2,000 frames). Release, min/median: Underfall herd 24.2/25.0 -> 14.3/14.9 us; valley chase Champion 154/156 -> 93/104 us, ShadowReaver 172/181 -> 108/129 us (noisy machine). No World change. versus-check PASS; workspace all pass but the budget.rs timing test under load (passes on rerun, with and without the change).
- BUILT (a88681a) -- a resident herd is not a hunt: `World::hunting()` is "any monster or a pack", so the Underfall herd turns cairns off and credits a hunt won. Split it in two: `creatures_here()` (the old meaning: friendly fire, targets, shadow facing, blows landing) and `hunting()` = a monster, or a pack that is not resident. Resident = no monster and the place says so (`underfall::is`, later a per-place flag): zero bytes, nothing hashed. Each of the ~20 callers is sorted into one of the two by reading it. Versus never has a pack or monster, so no pin can move; versus-check proves it on the build.
- Built a88681a: creatures_here() / resident() / hunting(); per-frame checksums identical (6 classes x 22 scenarios); 5 tests in underfall_herd.rs. Cairn heal on the Underfall untested -- the stub has no cairn. The Underfall's own "down on the Underfall" branch (state.rs ~3538) is now unreached; the peaceful stand_back does the same.
- 0004 decided A + D, built 804a730: budget.rs times on thread CPU time (Instant fallback); versus-check prints TIMING apart from the pins. Worst frame 197-206 us of 347 (one 260 us first run).
- 0039 middle tier drafted (8a832f2): near <150 m / middle to ~500 m / far; two rivals; the deciding spike named, not built.
- BUILT -- the Meadow (decision 0007, exploration 0039 design 1), as a slice: `sim::meadow` (records outside the snapshot, a 16 B `Link` hashed only when on, stepped only on confirmed frames by `regions::Ledger`, reports due at confirmed + 14 read off the records' own pending slots, a middle step that takes no World and no fighter); the Underfall keeps three herds in it (near rim, west and south-east shallows) and none in the world; near 150 m / far 210 m / rest 3 s are Oven knobs (`Meadow` family, baked). `Ledger::advance` is how every driver makes a frame now. A late joiner, a restarted lineup and a merge: `net::raw::carry_bytes` puts the Meadow's checkpoint after the world's bytes on the lobby's send path; group and region sessions keep no Meadow and refuse a Meadow world (`Refused::Meadow`). Tests: `sim/tests/meadow.rs`, `regions/tests/meadow.rs` + `meadow_cost.rs`, `net/tests/meadow.rs` (real GGRS pair, mutation, late join with a control) and `meadow_room.rs` (real lobby, also over a lossy line). Not tested: a change of place, disconnect, three peers at once, replay of a recorded Meadow match, the browser's channel itself (only a lossy stand-in), group sessions with a Meadow.
- Half-done in `docs/world/engine-wip/`: many-lives spikes A/B (patches, unfinished), designs + critique (hybrid B favoured).
- Next small steps, one at a time: (1) still_for (world-only, unhashed);
  (3) species ids past 32; (4) finish the many-lives spike, note 0039; (5) floors.
- Budgets for other seats: see this file's history (2026-12-06): 432 B snapshot spare; Monster 216 B / 15-35 us;
  Critter 60 B / 1-1.5 us; one hunt, one pack, 2 monsters, 32 critters (species ids: 14-16 now, max 32).

## Needs from other seats
- Underfall lead: a cairn on the level (so its heal can be tested), and delete the now-unreached "Down on the Underfall" branch in `World::step` (state.rs ~3538) or tell me to.
- Underfall lead: replace the stub -- rewrite `plan()` in `crates/sim/src/underfall/mod.rs`, add its arena tables/PLACEs and register them in `ids()`, `is()`, `place()`, add the ids to `arena::lookup`, set `START`. The stub is in `arena::all()`, so the sweeps (spawns, relief, rim, four, skies) will test the real level too.

## Slice now (2026-12-08): the Meadow safe for real play
One worker at a time (coordinator, 2026-12-08). Order: (1) one shared Meadow read for play/eye/renderer, open at frame 0, hp/mood bits on a record; (2) the hunter counts as an asker in `Meadow::confirm`; (3) `V3::flat_len` 181 m saturation and `aim::in_view` seeing through the Lip -- IN PROGRESS (worker, local branch `fix-distance`); (4) place change / disconnect / replay / groups carrying a Meadow.
Parked, kept for later: pictures from the Lip are in `docs/world/pictures/` (ff2b0a8; not yet reviewed); item (4)'s half-written work is in the worktree branch `meadow-paths` (unpushed, unreviewed); browser late-join and the near-tier ceiling are not this wake.

### Progress (2026-12-08, later)
- Item 3 done and merged (fix-distance): `V3::flat_len`/`len` sum squares in 64 bits; correct to 3,000 m. 132 of 138 checksum runs identical; the 6 that moved are the valley-at-the-wall Siegeshell hunt, which measures past 181 m (expected). versus-check PASS.
- The Lip sight: not a leak with today's ground (the line to every herd body stays >= 0.98 m above the land), pinned by `tests/sight_over_the_lip.rs`. But `aim::sight_clear` never asks the land at all -- being fixed with items 1 and 2.
- The "650-690 m" herd was the far third herd (homes (-243,545), (160,700)), measured in f64 by play: not saturation, not a tier misread.
- Now: one worker on items 1 (shared Meadow read, open at frame 0, hp/mood bits), 2 (hunter as asker), and the land check in sight.

### Items 1-3 done (2026-12-08) -- offered
1. `Meadow::records(&World)` -- one read for sighted.rs and the rig's eye (their copies deleted); `Meadow::is_record` is the one promote rule; the ledger opens its Meadow at frame 0 (new and restart). Record gains `hp` (whole percent; always 100 today, since only whole herds return) and `mood` (calm / alert: an asker within twice the near line / fleeing: walking home fast) -- inside existing padding, still 32 B; World unchanged at 26,208 B.
2. Any live monster is an asker in `Meadow::confirm`, read from the confirmed world: a herd near a hunter stays bodies with every player far. Reading "hunter" as the creature is a judgment call -- the sim has no hunt-target mark.
3. `aim::sight_clear` now asks the land (`land_clear`, a look every 4 m, at most 64, 0.25 m skin): +0.3 us a call on a 20 m line, +1.2 us at 330 m; budget.rs means within noise (worst frame ~160-190 us of 347). versus-check PASS. A 330 m Underfall line that read as seen now reads hidden.
Not done: hp/mood not yet in play's `obs` (rig-side, `Distant` carries them); game binary not run.

### Sent back once, fixed (2026-12-08)
The line's Brackenmaw lives in monsters[0] at the Underfall, and "any live monster asks" kept the home herd as bodies forever. Now a Brackenmaw asks only while hunting: `brackenmaw::hunting` = awake on a fighter (`!at_its_loop`, the same per-monster piece `World::resident` uses) or in a take. `resident` itself is untouched; it ignores the take phase, so the two differ during a sleeping take -- the creature lead's call whether `resident` should check it too. Meadow test worlds clear the hunter (`world()`), with `world_hunted()` for the hunting tests, so no test depends on the home herd demoting inside the first take.

### Next (2026-12-08 evening)
The Meadow slice is on the line. Now, one worker at a time:
1. The first frame is complete: the Underfall streams by render frame and the first shown frame is a white void (~170 frames to match the final). Build the spawn view before frame 1 is presented; same for a place change; a "wait for stream idle" for the shot rig. Worker running.
2. Then: the Lip's step cost crept 17.3 -> ~20-21 us; suspect `Atlas::near` returning every box for a query touching >64 tiles. Profile, fix, numbers by alternating runs.
- 1 done (bd9e73c9): a cover holds until the first view is built uncapped, pipelines idle and the still shadow map drawn; the first shown frame is within noise of the settled picture (before: ~200 frames, 20+ s on lavapipe). Cover ~9 s on lavapipe (pipeline compile), real GPU unmeasured. Mid-play stream unchanged: max 6-9 ms per frame on lavapipe in both, alternating 3+3. Shot rig: SHOT_IDLE, SHOT_OPEN, SHOT_RENDER. web-smoke first step passes on base and ours. Place changes keep the capped stream. Pictures: docs/world/pictures/underfall_first_frame_{before,after}.png.
- 2 worker running.
- 2 done: the Lip's cost was not Atlas::near (1.5% of a step) and mostly build-layout noise (same HEAD 16.9 vs 22 us in two builds); the real cost was the resident Brackenmaw rebuilding its climb shapes every frame, now remembered per species. Lip 22.1 -> 14.5 us, budget worst 140 -> 101 us, 132/132 checksums identical.
- Both offered at c0e98ba8 (line merged). Stopped.

### Slice now (2026-12-12): going up must feel right
The owner, on --underfall: "you can progress part of the way up a steep slope then just stop, the camera gets all tight up to the character". One worker at a time:
1+2. Reproduce on the Underfall and a valley reach (where each mover stops vs `terrain_steepest`, what the body and the camera do), then fix the camera jam on slopes, one eye for aim and drawing. Worker running.
3. Then the stop itself: cost a band (slower, scramble, slide back), a readable too-steep ground, a mantle at a lip; build the smallest that removes "part way then stop" with the rim rule, MOVERS traversal tests and versus pins holding; a design call goes to the owner behind a knob.
Small: SHOT_OPEN sometimes unlit; SHOT_IDLE default gives black.
Method changed (owner via coordinator, same day): 3 workers at once, competing answers on one table. A: camera rises + a band at the limit. B: land unlike a wall + mantle at a lip + a too-steep query for Look. C: pull-in floor with the fighter faded + everything slowly climbable to a steeper hard limit (design-level). Same three slopes, every MOVER, pictures, alternating costs. Brief: one shared text; the lead reads the table only.
