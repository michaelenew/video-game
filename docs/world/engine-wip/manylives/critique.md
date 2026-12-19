# Critique: A (Meadow, confirmed-only middle tier) vs B (Life records in the snapshot)

## 1. Wrong or unsupported claims, and what sinks each

### Design A

- **"Critters stays one array, partitioned 0..32 / 32..48" is wrong as stated.** `Critters` has one `species` (critter.rs:67-70) and `sp()` is read everywhere, including aim.rs:327/948. A prey pack of a different species cannot share the array. A needs a second `Critters`, or a per-slot species. That touches `Scene.critters`, the aim scene, the renderer and `Pack`. The ~2 KiB budget does not include it.
- **"Reads only: players, monsters... writes only to itself" is true. "Same code path offline" is not.**
  - Replays (`regions::Ledger::for_tape`, hunt/tests/replay.rs:23) and every driver that calls `advance_with` would each need Meadow wired in.
  - A tape of inputs no longer reproduces a game unless Meadow runs beside it.
- **The L=14 argument has 2 frames of slack and no test of the edge.**
  - GGRS's prediction window is 12 (net/lib.rs:86, p2p.rs:74), so a report made at confirmation of C arrives 12 frames after C at worst, due at C+14.
  - `confirm_through` (regions lib.rs:543) reads `tape.get(f+1).before` from a 31-slot tape. The ledger has already been burned once by exactly this class of bug: books begun from "whichever frame a peer first confirmed" parted four desktops (regions lib.rs:~500 comment, 2026-10-22).
  - Disconnects (GGRS jumps the confirmed frame), a peer with `drop_in` base-frame offsets (ggrs_glue.rs:166-170), and a stalled `may_advance` gate are not mentioned.
- **Late join is waved off as "open", but it is the biggest cost.**
  - A whole `World` goes by `raw::world_bytes` at lobby.rs:1349 (`send_world`), group.rs:1085 and 1116, and region.rs:657.
  - Meadow is not in it. The joiner's Meadow is wrong, and the checksum cannot see that until `fed` is consumed or the 64-frame beacon fires.
  - `group.rs` `take_merged` (:722) merges two Worlds. A would have to merge two Meadows, which the doc never considers.

**Most likely to sink A:** an invisible desync class in new `net` plumbing. It shows up as late join and group merge failures, plus replay and tape drift, long after the spike passes. Second: the reaction lag of 12-26 frames, and a stale-velocity pop at hand-over (the middle fled from the confirmed player, the near body now flees from the current one).

### Design B

- **"No ray, so `one_aim.rs` is untouched" is wrong.**
  - Fighters hit what the aim scene lists. Critters are explicitly in `aim::first_along` and `stands_at` (aim.rs:327, 948; the stoop for knee-high critters).
  - A record that is hittable but not promoted must be in that scene, or a crosshair passes through a visible animal. `life::hit` as a separate cylinder test is the "second model" CLAUDE.md forbids.
  - Skillshots, swings, the Reaver's pointing_at, `sight_for_attack` and the overlay all need to learn records. This is the real integration cost and the doc does not budget it.
- **"Promotion is not a correctness path" is therefore false.** The aim scene and the hit resolver have to treat records as real bodies. The cheap way out is to promote anything a ray or hitbox might reach, which means a lookahead radius, which is A's problem again.
- **The mixed case is the whole game and is unverified.** B admits it did not read monster.rs. Creatures take `[Quarry; MAX_PLAYERS]` only (state.rs:3600-3625). "Needs `Monster.prey`" is new brain work in a 216 B struct.

**Most likely to sink B:** hit and aim integration, and records visibly behaving differently from bodies (tier independence). The determinism risk is small.

## 2. Capacity, re-derived

- **A: near 2 creatures + ~48 small bodies (if a second `Critters` is solved), ~256 middle, ~290 far.** The middle number is driven by a 1 us guess, and the tape/ledger work is extra. Re-derive after the spike. The near total of 48 is only reachable once the second-species array exists. Until then it is 32.
  - The worst-frame sum (105 us) rests on guesses. Everything is in the burst re-sim, so B pays 12x on records (about 77 us extra per burst, by its own number). That is small.

## 3. Do the spikes test the riskiest part?

- **A's T1/T1b/T1c is a good spike for desync, and T1b (mutation test) is the right idea.** It is incomplete.
  - It is loopback-only. Add: a peer joining mid-run; a disconnect mid-run (confirmed frame jumps); three or four peers; replay from tape (must match); packet loss and jitter pushed so confirmation lag sits at exactly 12, hitting the 2-frame slack.
  - PASS = 0 mismatches over 20 seeds x 20k frames **and** a counter proving reports were consumed while confirmed lag was 11-12.
  - Add a hard criterion: **late-join world+Meadow checkpoint bytes match a continuing peer's `Meadow::digest()` at the join frame.**
- **B's spike tests the wrong thing.**
  - Rollback across promotion is nearly free by construction (everything is in `World`), so criterion 1 will pass trivially and tell you little.
  - Criterion 5 ("within 15%", 200 seeds) is a statistic with no stated variance; it cannot fail cleanly.

## 4. Hybrid worth borrowing

- **From B:** nothing in the middle is outside the snapshot, so hits, aim, checksum, late join, merge and replay are free. Use B's **herd row + per-record offsets** (the row does the terrain work once; records never query `Terrain`) and the **dead-mask in `Journey`**.
- **From A:** **tier by lookahead.** Records beyond A's R_mid (160 m) are the part that never interacts. Use A's rule that two animals act on each other within a frame only if in the same tier.
- **Concretely:** keep every alive animal in the snapshot as a B record (12 B) up to ~100 m, and promote to a real `Critter` at A's radius (~48 m for fighters). A's far persistence table (~108 B) is the same thing as B's mask: take B's, since it is bigger.

## 5. What raising SNAPSHOT_CAP costs

- Saved and copied **every frame, flat**: `advance_each` (ggrs_glue.rs:173-183) does `world.checksum()` then `world.clone()` per SaveGameState. `handle_requests_kept` (:128, :148) also does `before = world.clone()` per advance plus `ledger.record` (`clone_from` into a 31-slot tape, regions lib.rs:100-110).
- **Copies kept alive: GGRS ring ~14 + ledger tape 31 = ~45, not "nine".** budget.rs:54-78 is stale. 26 KiB: ~1.2 MiB. 32 KiB: ~1.45 MiB. 28 KiB: ~1.3 MiB. That is probably beyond a phone or wasm L2, so the cost is cache pressure and not the 1.15 us memcpy.
- **Checksum scales with fields hashed, not bytes.** `digest` (state.rs:4974-5030) writes one u32 per empty slot and the whole thing is FNV on structured fields; `base_hash` is a separate (oven) cost and may be the real 35 us (unverified). Both designs hash "only when set", so a larger table costs ~0 in versus and ~1 us live.
- **The whole World goes over the wire, so the cap is a protocol question:** `raw::WORLD = size_of::<World>()` (raw.rs:20). `send_world` lobby.rs:1340-1360, group.rs:1085/1116 and region.rs:657 chunk it at 1 KiB, resend every 300 ms (lobby.rs:61), and `world_from` rejects a length mismatch (raw.rs:56). So:
  - **It is the reason A's Meadow checkpoint is a separate, new message.**
- B's "I did not check if anything sends a whole World" is answered: yes, three places, and they are fine for B and a hole for A.

- Capacity (B): 2 creatures + 32 bodies of one species, 256 records, ~576 far; A: near ~48 once a second `Critters` exists, ~256 middle, ~290 far. Within 2x of each other; complexity, not capacity, discriminates.
- B's spike: replace criterion 5 with a player skillshot and swing hitting a record at 30 m and 5 m through `aim.rs` only, identical to a promoted body; one_aim.rs green.
- Verdict on the cap: cost is memory and cache, not CPU; prefer the smaller raise and re-measure the burst at ~45 copies.