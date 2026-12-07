# Design A -- three tiers by distance ("the Meadow")

Status: paper. Numbers marked (F) are from facts.md, (D) are derived here from them, (G) are guesses the spike must replace.

## 0. The one idea

Three tiers, and **one rule that makes the hard parts small**: two animals may act on each other *within a frame* only if they are in the same tier. Across tiers they influence each other only through a **delayed, confirmed channel** whose delay L is longer than the rollback window. Tier is chosen by distance to the nearest *actor* (a fighter, or a near creature), never by distance to players alone, so a hunter drags its prey into near with it.

| Tier | Where it lives | Re-simulated on rollback? | In checksum? |
| --- | --- | --- | --- |
| Near | `World` snapshot (monsters, critters, packs) | yes | yes |
| Middle | `sim::meadow::Meadow`, owned by the session driver beside `regions::Ledger`; ~24 B/animal | **never** | only through what it feeds (S5) |
| Far | pure function of (range, index, frame) in `valley/sight.rs`, plus a small persistence table in the snapshot | n/a | table only |

Honest framing: the middle tier saves *CPU* (it is not re-run 12 times in a burst) far more than bytes (256 x 24 B x 13 copies = 80 KiB, (D)).

## 1. The channel: how the sim learns what is confirmed

Today it cannot. `advance_with(inputs, due)` (state.rs:3251) is the only door for non-snapshot outside input, and `regions::Ledger` (regions/lib.rs:168) is the precedent: it records `(world_before, inputs)` on a 31-slot tape (`TAPE`, lib.rs:45; `Tape::record` :100), is told the session's confirmed frame (`inputs_through` :505, ggrs_glue.rs:111), reads **confirmed worlds back off the tape** in `confirm_through` (lib.rs:543: `tape.get(f+1).before`), and feeds due items back in by frame (`due`, lib.rs:318; ggrs_glue.rs:128/148). I extend exactly that, and add nothing new in kind.

- `Meadow::confirm(&mut self, w: &World)` is called by the driver once per confirmed frame, strictly in order, on the *confirmed* world (the same `now`/tape read `confirm_through` already does). It reads only: `w.players` (pos, vel, alive, hurt), `w.monsters` positions and hunt state, `w.frame`, `w.map_origin()`, the near tier's **outbox** and **want** tables (s2), and `Terrain`. It writes only to itself and to a **report tape**.
- A report made from confirmed frame C is **due at C + L**, `L = MAX_ROLLBACK_FRAMES + 2 = 14` (net/lib.rs:86, p2p.rs:74 sets GGRS's prediction window to it). Why 14 and not 210 as crowds: crowds wait for network hops between *groups*; here every peer in the group already has every input, so the only lateness is the rollback window. GGRS refuses to advance more than 12 frames past its last confirmed frame, so when frame f is simulated, confirmed >= f-12, hence C = f-14 is always done. **The gate never stalls**; as a belt, `Ledger::may_advance` (lib.rs:~355) gains one line: frame f needs `meadow.through >= f - L`.
- The tape is `[Option<Report>; 64]` keyed by due frame, immutable once written (a re-run reads the same bytes, as `crowd` tape does). `World::advance_fed(inputs, &Fed)` where `Fed { crowd: &[Aggregate], meadow: &[Report] }`; `advance_with` delegates with an empty meadow list so every existing call site (ggrs_glue x2, tests) is untouched. Fixed array, no allocation.
- **Different confirmation on different peers is harmless.** Meadow(C) is a pure function of the sequence of confirmed worlds 0..C, and the confirmed world at C is bit-identical on every peer (the existing contract, checked by GGRS checksums). Peers differ only in *when* they compute Meadow(C), never in what, and the due frame is fixed by C. A peer that is 10 frames ahead in confirmation just holds reports in its tape longer. Offline, vs bot, replay: confirmed == head, same code path.
- **Why no rollback ever crosses a report's *production*:** GGRS only corrects frames > last confirmed >= C, so frame C itself is never re-simulated after Meadow consumed it. A rollback may cross the report's *due* frame C+L (L > 12, so the correction of anything C could depend on has finished before the report is due): the report is re-fed from the tape, identical.

Desync is otherwise invisible (Meadow is outside the checksum), so **(S5)**: every report applied is folded into `World.fed: u64` (8 B in the snapshot, hashed in `digest`, state.rs:4974, only when nonzero). Every 64 frames a *beacon* report carries `Meadow::digest()`. A peer whose Meadow diverged feeds different bytes, so its checksum differs at the next GGRS compare. Worst-case detection latency 64 + 14 frames (~1.3 s), (D). Unconsumed divergence in the middle is by definition not yet affecting the game; the beacon catches it anyway.

## 2. Near, and what changes in Herd / Pack / Lore

Today: `monsters: [Option<Monster>;2]`, one `pack: Option<Pack>` (460 B), `critters` 32 x 60 B, one `Lore` owned by one species (state.rs:3600-3660; facts). Hunt is hard-wired (open.rs:549 `begin_hunt`, `valley.den`).

- **Herd stays 2.** The hunter is a Monster. Not generalised.
- **Pack becomes `packs: [Option<Pack>;2]`**: slot 0 the hunter's (owner = monster slot, as now), slot 1 a *prey pack* (owner = NONE, kind table for waders and lights, `PackMind` already exists as the extension point, pack.rs:323). `Critters` stays one array but is **partitioned**: 0..32 slot-0, 32..48 slot-1 (48 total); `keep_apart` (O(n^2), pack.rs:1703) runs per partition: 32^2 + 16^2 = 1,280 vs 48^2 = 2,304 pairs. Digest writes for slot 1 only when `Some` (versus bit-exact, s7).
- **Lore stays single.** The prey have no hazards or noise ring of their own; their state is the `Critter` row plus `Pack.memo/per`. (A great one contesting another would need a second Lore: out of scope, and A does not solve it.)
- **A creature-vs-animal channel, deliberately narrow**, mirroring `Quarry` (state.rs:3600-3625: "positions and velocities, no buttons"): `Prey { id, pos, vel, alive }` x 4 nearest prey, handed to `monster.step_with` beside `[Quarry; MAX_PLAYERS]`; the hunter's bite appends to `strikes` (a 4-slot ring of `(target_id, frame, dmg)` in the snapshot). Order inside the step stays monsters, packs, species hook, fighters, and prey are read as of the previous frame like `herd_before` already is. Prey flee/darken by reading the hunter through `pack::World.herd` (pack.rs:344), which exists now.
- **Mood**: `Critter` gains `mood: u8, mood_t: u8` (2 B x 48 = 96 B). Middle record has the same two bytes; far has none (mood is *derived* from the leg phase `wander` already returns). So the creature lead's "byte or two" costs 96 B near, 0 elsewhere.
- **New snapshot tables** (all positions in **map coordinates**, so outside `World::shift` and `a_change_of_frame_changes_nothing` stays green): `want: u16`-bitmap + `seen[2][16]` (6 B each: id, x, z dm, mood) 192 B; `outbox[8]` (20 B each: id, pos, vel, hp, mood) 160 B; persistence table s5 108 B; `fed` 8 B; pending 16 B.
- **Snapshot arithmetic (D):** second Pack 460 + 16 critters 960 + moods 96 + seen 192 + outbox 160 + persistence 108 + fed/pending 24 + strikes 32 = **~2,030 B**. Spare today 432 (budget.rs:82). Deficit ~1.6 KiB. **Needs the owner: raise SNAPSHOT_CAP 26,624 -> 28,672** (+2 KiB; 13 copies +26 KiB, ~8%, still L2). Alternative if refused: 32 critters total (16 hunter + 16 prey): saves ~1 KiB, still short; then trim `effects` hit masks. I do not see it fitting without a raise.

## 3. Hand-over, in this code

**Radii (D):** a fighter's reach is 25 m (fightspace::reach) and the fastest thing is a 90 m/s blink (0018 s6). Promotion latency is request at t0, report due t0+L, so R_promote(fighter) = 25 + 90 x 14/60 = **46 m**, round 48; for a hunter (reach ~8 m, v ~20 m/s: (G)) 8 + 20 x 0.23 = ~13, take 25. Demote at 1.4x with a 3 s dwell (hysteresis). Middle reaches R_mid = 160 m (G: draw horizon); beyond that, far. Contact is therefore never cross-tier *for bounded movers*. Unbounded movers (a `Travel` into another place, reframe open.rs:95) are an exception: s9.

**Middle -> near (promotion).**
1. Frame t0 (speculative world): for each id in `seen` (positions as of t-L, so stale by L) within R_promote of an actor, set `want` bit. World state, rolled back like anything.
2. Confirmed C = t0: `Meadow::confirm` sees `want ∋ k`, emits `Report::Promote{k, state@C}` due C+L and keeps stepping k as middle until C+L (so the renderer never sees a gap).
3. Frame C+L: the world takes the record, **extrapolates** `pos += vel x L` (one `meadow::extrapolate` function, clamped to `ground_under`, ~1 us (G)), fills a `Critter` row with defaults for fields the middle form lacks (cooldowns zero), clears `want[k]`. The renderer draws middle animals through the *same* `extrapolate` (confirmed state at C drawn at head frame), so draw -> near has no pop. This is the "one aim" lesson applied: one function, two callers, enforced by a one_extrapolate test.
4. At confirmed C+L Meadow sees k is near (id in `w.critters`) and drops its copy.

**Near -> middle (demotion).** World at t decides (dwell expired), **quantises** the animal into the 20 B record, frees the slot, writes `outbox`. Quantisation is done in the world, so there is no bit-exactness question: the record *is* the state. Meadow adopts at confirmed t, acks with a report due +L; the world clears the outbox entry then. Between, the renderer draws from the outbox (extrapolated).

**Bit-exactness claim, precisely:** what is guaranteed is *agreement* (every peer, every rollback), not equality with an imaginary all-near sim. A promoted animal has L=14 frames of coarse history; that is a gameplay approximation, not a sync risk.

**Rollback crossing a hand-over:** snapshot at r contains `want`, `outbox`, critters consistently. Re-sim r..h: the world recomputes `want` (may differ if a corrected input moved a fighter: then no confirmed request exists, no report is ever produced, nothing is consumed); reports due in r..h are re-read from the tape unchanged. A speculative request that confirmation later retracts is erased by the rollback before its response is due, because correction happens within 12 frames and the response is at 14. This is the whole argument; it is exactly what the spike tests.

## 4. Animals acting on each other

- **Near-near** (hunter takes a young wader while lights go dark): synchronous, in snapshot, Prey window + `strikes` + pack-1 reads `herd`. Rollback-safe by construction.
- **Middle-middle** (a herd and a hunter both middle, or lights beside them): Meadow has its own fixed rules, ~1 us per animal: pursue, flee, strike resolved by `dice(id, frame)` (sight.rs `dice`), lights go dark when a hunter-class animal is within 30 m *as of the confirmed frame*.
- **Boundary, hunter near / herd middle**: the herd is *seen* through `seen[]` (<= 160 m, L-late) so the hunter can stalk; it cannot bite until the herd members within 25 m are promoted (13-14 frames of closing at 20 m/s is covered by the radius). Herd members react to the hunter from the Meadow, which reads the *confirmed* hunter, so they flee 12-26 frames late (0.2-0.43 s) at 25-160 m. Acceptable there; **it is not acceptable inside 25 m, which is why that band is near.**
- Lights near a hunter far from both players: lights within R_mid of *any actor, incl. a middle hunter* are middle; far lights do not react (cosmetic).

## 5. Persistence

Far has no identity today (sight.rs: only a herd walking). Give each herd member an id `(range, idx<16)` and make far position `wander(range, frame) + formation_offset(idx)`. A snapshot table `herds[18]`: `dead: u16, wounded: u16, regrow_at: u32` = 8 x 18... take 6 B with regrow in coarse frames = **~108 B**, beside `Journey`'s existing rest timer (open.rs `calm`:628, which today throws monsters/pack/critters away). Far iterates `idx` skipping dead bits; regrowth by the rest timer. Kills enter it two ways: a near kill writes it directly (in snapshot); a Meadow kill arrives as `Report::Kill` and is applied at due (so it is covered by `fed`). `calm()` becomes "demote everything to middle/far with its losses" instead of "discard". Far ecology never kills (G: cosmetic only; a pure function cannot mutate).
Known wart: on demotion to far an animal snaps to the far curve; hide it beyond R_mid + fog, or re-base the herd's curve phase on demote (open).

## 6. Cost and capacity

Per-advance budget 347 us; burst 1/4 frame = 4.17 ms (F).
- **Near**: today full hunt 44-86 us (F: Ridgeback 44.6, Broodmother 85.6). Two creatures at 15-35 us + 48 critters x 1.25 us (F: ~1-1.5) + fighters ~8 + packs' by-value copies of `effects` (11 KiB, F) x2 ~= **110-150 us (D)**. 12 x 150 = 1.8 ms + 12 x 35 us checksum (0.42 ms, F) + clones ~15 us = **2.3 ms = 55% of the burst budget (D)**. Capacity: **2 creatures + 48 small bodies near**.
- **Checksum**: 35 us flat per save (F) dominates; new fields add < 2 us (D). The flat cost is a separate finding: ~0.4 ms of every burst; worth fixing regardless.
- **Middle**: 24 B x 256 = 6 KiB, off snapshot, off the 13-deep ring. Per animal ~0.4-1.0 us (G). Animals update in 4 phases (`(frame+i)%4`, dt=4) so cost per confirmed frame = N/4 x c = 256/4 x 1 us = **64 us**; a 12-frame catch-up after a stall = 0.77 ms, and the burst + catch-up = 3.1 ms < 4.17 ms (D). Capacity: **256 middle** (nearest-first; overflow is demoted to far).
- **Far**: no sim; 18 ranges x 16 = 288 identities, ~0.1 us each at draw (G). Dozens alive further off: yes with room.
- Totals: ~48 near + 256 middle + ~290 far; the exit test (one hunter, a herd of ~12, ~10 lights near; dozens middle) uses a third of that.

## 7. Versus unmoved

Every addition is `NONE`/empty in versus and **hashed only when non-NONE**, the pattern digest already uses (state.rs:4995, `if self.ids != [0;..]`). `packs[1]`, `outbox`, `want`, `seen`, `fed`, `herds` default to values that write nothing. `Fed.meadow` is empty, `Meadow` not constructed. Guarantee by test, not by reading: record `state_checksum()` (state.rs:4967) of every versus pin at HEAD before the branch, assert equal after; existing determinism.rs, feel.rs and tests/versus.rs run unchanged. Only budget.rs:82's cap constant changes, by owner decision.

## 8. THE SPIKE (1-2 days, worktree, not merged)

**Riskiest piece: the confirmed-only middle tier with report-feed hand-over under rollback** -- because the whole design rests on "Meadow(C) is a function of confirmed worlds only" and "a rollback never races a report". If either leaks, desync appears and is invisible to the checksum.

Build: a stub `Meadow` (64 animals, 24 B, flee from `players`, promote/demote one critter kind), `Fed`/`advance_fed`, `want`/`outbox`/`fed` fields, in a throwaway `crates/net/tests/meadow_spike.rs` on the existing loopback/ggrs_glue harness.
- **T1 (determinism).** Two peers, random input delay 0..12 frames, forced rollback every ~5 frames, a scripted fighter walking at the herd (promotions) then away (demotions), 20,000 frames x 20 seeds. Compare `world.checksum()` on every confirmed frame between peers **and against a reference run with no network (confirmed == head)**. PASS: zero mismatches, and the run provably exercised >= 100 rollbacks whose window contains a due frame and >= 50 that contain a `want` set/clear. FAIL on any mismatch.
- **T1b (sensitivity).** Mutate Meadow to read the head world instead of the confirmed one; T1 must now FAIL. If it still passes, the test is blind and the result is void.
- **T1c (desync detection).** Flip one bit in one peer's Meadow state; GGRS desync is reported within 64+14 frames.
- **T2 (cost, release).** Meadow::confirm at 256 animals: mean <= 100 us, p99 <= 200 us; promotion catch-up <= 5 us; a counting allocator sees 0 allocations over 10,000 frames; `size_of::<World>()` delta recorded against the 2,030 B estimate (+-20%).
- **T3 (feel).** Hunter 40 m from a herd: record frames from herd flee-start to hunter start; report latency (expect 12-26).

## 9. What would make A lose

1. **Zero-lookahead influences between tiers**: a roar/shockwave that scatters a herd 100 m away *this frame*, or an arrival by `Travel`/reframe (a player appearing inside a middle herd). Contact with an unpromoted animal = "ghost herd". Mitigation exists (promote on reframe, forced-wake radius) but it is the soft spot.
2. **Middle fidelity must rise** (c >= 5 us): then Meadow costs near-like CPU and the saving vanishes.
3. **Cap refused**: without +2 KiB the near tier cannot hold a second pack.
4. **Late join/reconnect**: Meadow is outside the snapshot; a joiner needs a ~6 KiB Meadow checkpoint beside the world (open; not in spike).
5. **Tests T1 fail or T1b passes**; or hand-over pops visibly (quantisation, extrapolation vs reality).
6. **Reaction lag felt as wrong**: 0.2-0.4 s herd reaction at 25-160 m plays badly with the hunter's patience (T3).
7. The 0029 multi-world future (hex regions, several Worlds): animals crossing regions would need Meadow-to-Meadow hand-over; A leaves this untouched.
