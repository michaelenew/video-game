# Design B -- everything alive is in the snapshot, made small

Status: paper. Numbers marked (facts) are from manylives/facts.md; (guess) are mine and unmeasured. I read state.rs World (1715-1870), digest (4974), critter.rs (Critter 212), sight.rs (wander 151, roam 189), ggrs_glue.rs (save 173-183, ledger 128/148). I did NOT read monster.rs's brain closely; every claim about how a Monster picks a target is a guess.

## 0. The premise, and what it refuses

Plan 3d wants a "middle" tier that is not saved. Its price is that rollback correctness has to be re-proven for state outside the snapshot, on peers that confirm different frames, and the checksum cannot see it (facts: "invisible to checksum"). B pays bytes instead. Nothing alive lives outside `World`. A rollback restores every animal by construction; the checksum covers every animal; a desync in an animal is a detectable desync.

The bet is that bytes are cheap and CPU is not the binding constraint. The arithmetic below says CPU is not (a life record costs about 0.02 us/frame; 256 of them cost less than a Gnawer pack). Bytes are binding, so most of this document is about bytes.

Three tiers, all deterministic, only the first two in the snapshot:

| Tier | What it is | Where it lives |
| --- | --- | --- |
| Full | Monster slot / Critter slot, as today | `World.monsters`, `World.critters`, `World.pack`, `World.lore` (unchanged) |
| Life | 12-byte record + a 16-byte herd row | new `World.life` |
| Far | pure function of (range, frame, herd row) minus a dead mask | one u32 per range, in `Journey` (valley/mod, 136 B today) |

The invariant that carries the design: **a record is the animal; a body is how it is being shown and hit.** Promotion changes fidelity and what a fighter can do to it, never what other animals do to it. Section 1 makes that concrete.

## 1. The record, and hand-over

Record (12 B, guess at layout; `life.rs`, new):
- `id: u16` stable, unique per world (range index << 5 | herd slot; solitary small life get ids from a counter that is itself in the snapshot).
- `species: u8`, `herd: u8` (row index), `mood: u8` (section 5), `aux: u8` (mood timer in tick units).
- `off: [i16; 2]` x,z in 1/32 m relative to the herd row's anchor (+-1 km). y is not stored: it follows the row's ground height and is snapped to `ground_under` on promotion and in the renderer.
- `yaw: u8` (256 turns), `age_size: u8` (4+4 bits, C7), `hp: u8` (fraction of species max, 1/255), `body: u8` (critter slot 0-31, or 255 = shown as record).

Herd row (16 B, guess): `anchor: V3`-ish as two i32 plus y i16, `heading u8`, `goal`/phase `u16`, `mood u8`, `dead: u32` mask over member ordinals (survives the row), `range u8`. 32 rows. The row does the expensive things (terrain queries, wander along the road as `sight::wander` does, 151) once per herd; members are formation offsets from it. That is why a record is cheap: it never asks `Terrain`.

Shift (CLAUDE.md "a new field that holds a position goes into shift"): only the row anchors hold a world position; records are offsets. `World::shift` moves 32 anchors, and `tests/valley.rs::a_change_of_frame_changes_nothing` catches a miss. This is a deliberate choice: per-record absolute positions would be 256 shifts to forget.

**Promotion** (Life -> Full), decided at the start of the frame from snapshot state only: any fighter within R_up of the record (guess R_up = 28 m: the movers' reach is 25 m, fightspace.rs, plus a 12-frame closing margin), and a free critter slot (lowest free index, so deterministic). Because the record stays alive while its body exists (`body` = slot), the hand-over is small. Carried: `pos = anchor + off` exactly on the 1/32 m grid, `yaw`, `kind/role` from species+age, `health = hp * max / 255`, state canonical for the mood (Grazing -> idle with `clock = (frame + id*37) as u16` so a herd does not animate in unison), `target` = nearest fighter if Fleeing/Defending. Not carried (none exists): vel (zero), `seared` hits, mount/perch. While full the BODY is authoritative for pos, vel, health; the RECORD for id, species, mood, age, herd, target. Each tick the record re-reads pos (quantised) and hp from the body, so demotion is just clearing `body` and killing the slot.

Bit-exactness: Life -> Full -> Life with no motion is the identity, because dequantise then quantise on a power-of-two grid is exact. Full -> Life -> Full is NOT identity (vel, clock, and sub-1/32 m position are lost), and is allowed only at rest. Demotion needs: no fighter within R_down = 1.5 R_up (hysteresis; the cure for flapping), body `act == 0` and not hurt/mid-state, no pending hit. A body in a move simply is not demoted. A hurt animal stays full until it is dead or healed; this is the single most important rule against ratcheting loss of damage.

If no critter slot is free the record stays a record. Fighters can still hit it: `life::hit(record, hitbox)` tests the shared `state::hitbox` volume against the species cylinder (math.rs shapes, no ray, so one_aim.rs is untouched; CLAUDE.md "overlay draws what the hit test uses" is respected because both read `hitbox`). Failure to promote degrades gracefully. That also means promotion is not a correctness path.

Critters constraint (facts): `Critters.species` is one species at a time (critter.rs:41-47 region), the Pack is one, Lore has one owner. So at most ONE species is ever promoted to bodies at once (the herd being hunted, the one with a Pack brain). Everything else stays record-grade: small lights, a second herd, birds. That is not a bug in B; it is the shape: small life are the first customers of the record, and they never need a body (their "touch" is `life::near(fighter)` and a mood flip).

**Rollback crossing a promotion.** The snapshot at frame f contains the record, the row and the critter slot exactly as of f. A load to f-9 restores the record with `body = 255` and an empty slot; re-simulation promotes again (or not, if the corrected input moved the fighter). Both peers re-simulate the same corrected inputs, so they agree. Nothing remembers that a promotion once happened. The only way to break this is state read during promotion that is not in the snapshot; the rule is that `life::tick` takes `&mut World` plus the `Terrain` and nothing else. (`ledger.record(&before, ..)` at ggrs_glue.rs:128/148 clones the world each frame: that includes the life table, fine.)

## 2. Determinism

- Fixed-point only; positions on an integer grid; `dice(id, frame)` is the existing hash style from sight.rs (`dice(k, leg)`), never a running RNG, so the stream cannot drift across a rollback.
- Coarse tick: record `i` ticks on frames where `(frame + id) % N == 0`, N = 6 (guess; 10 Hz, the "a little late" of plan 3d). Stagger means no 256-record spike on one frame. The phase uses `frame`, which is in the snapshot.
- Scratch (a 16x16 grid of u8 counts for neighbour queries: "is any hunter within 12 m of this light") is rebuilt from snapshot state each tick on the stack. It is derived, never carried.
- Iteration order is table order. Acts (section 3) are collected and applied in (actor id, victim id) order.
- Checksum: hashed only while any row is live ("hashed only while set" is the repo idiom, state.rs digest 4990-5010), so every versus pin is untouched. Hash 12 B as 3 u32 writes per live record: 256 records is about 770 writes, about 1 us (guess, FNV at about 1 ns per write) on top of the 35 us flat (facts).

## 3. Animals acting on each other

Today there is no creature-vs-creature channel (facts: creatures read only fighters, state.rs 3600-3625). B adds one: `life::resolve`, one phase after `pack` and before fighters (the existing order is monsters, pack, species, fighters). It does three things, always on the record view:

1. **Perceive**: each hunter-mood actor (a Monster slot or a record) picks its prey: the nearest record or critter of a prey species within sense range and downwind (species table, C2 relations), via the stack grid. Ties break on lower id.
2. **Decide acts**: `Act { actor, victim, kind: Stalk | Strike | Startle | Dark }` into a `[Act; 16]` on the stack. Strike: actor within 2 m (or its `hitbox` for a full Monster, the same `state::hitbox`) and `dice(actor, frame) < species p`. Startle: any record within 20 m of a Strike flips to Fleeing and its row follows. Dark: a light record within 12 m of a hunter-mood actor goes Dark; it clears after its aux timer.
3. **Apply** after all decisions, so tier order cannot change an outcome. A kill sets the row's `dead` bit, frees the record, kills the critter body if any, and may drop a `keep::Loose` trophy.

Decisions read the RECORD (mood, target, quantised pos, hp). A full body does not decide predation by itself; its AI decides how it walks and flees. That is the cost of the invariant, and it is stated honestly: with a full herd the bodies follow their own pack brain, so positions diverge from the records' by a few metres, and predation is still decided on the quantised view. Tier independence is therefore approximate (the same hunt succeeds or fails statistically the same way), not bit-identical; the spike measures how approximate.

The three cases:
- **All records** (hunter record, herd records, lights records): the cheapest; stalk is a goal on the hunter's row aimed at the herd row, strike as above. 0.1-0.2 us per actor tick (guess).
- **All full** (hunter Monster, herd critters): the Monster's hitbox against the critters' bodies in step 2; the critters flee because their Pack brain is given the hunter's position through `pack::World` (where `herd` is already passed, facts: "Critters read herd via pack::World.herd"). Needs a `Monster.prey` override so the brain can chase a non-fighter; I guess it reads fighters only (state.rs 3600) and a ghost-quarry trick in an unused seat is not available in an 8-seat group, so this is new work in monster.rs. Unverified.
- **Mixed (hunter full, herd records)**: the main case. The hunter's `hitbox` tests against record cylinders (`life::hit`); a struck record is promoted that frame if a slot is free (so the player sees a body fall) and decremented either way. Herd records beyond 28 m are what the hunter stalks; a fighter near the kill promotes the herd members near it.

## 4. Persistence

- Dead is a bit in the row's `dead` mask, and when a row is recycled the mask goes to a per-range u32 in `Journey` (18 ranges x 4 B = 72 B). Today `valley/open.rs:628` (Calm) discards monsters, pack, critters, lore, so kills are forgotten. B changes Calm to leave rows and masks alone; the per-range rest timer that Journey already keeps clears the mask (the herd regrows) after the rest.
- Wounded: not persisted past a recycle (guess, deliberate; the owner can ask for more, +1 byte per far animal).
- Calm and `reframe` (open.rs:95) shift anchors only. `begin_hunt` (open.rs:549) / `sight::stand` become: materialise records from the far function (below) rather than writing Monsters at the drawn positions.

**Far** is `sight.rs` plus identity: animal k of range r is at `herd_middle(r, frame)` (sight.rs:297) plus a formation offset from `dice(id)`, alive unless its dead bit is set. Zero bytes per animal beyond the mask. Materialising it as a record is exact, since the function is pure and the decision to materialise is a function of fighter positions already in the snapshot. Dematerialising a herd (records -> far) happens only beyond sight (46 m horizon, 0029) and the row's phase is re-chosen so `wander(range, frame')` is near the row's anchor; a jump of a few metres out of sight. If a hunter-mood record is the one leaving, it simply stops existing and the far hunter is a `dice` event: a guess, and a flavour decision, not a correctness one.

## 5. Mood

`mood: u8` = 3 bits kind + 5 bits sub-state; `aux: u8` its timer in ticks. Kinds (C3): Calm, Wary, Hunting, Fed, Wounded, Fleeing, Defending, Dark/Asleep. One shared enum `life::Mood` is used by records, by critters (their `state` byte keeps its own meaning; the new mood is written beside it in the spare `flags` bits, guess) and by Monsters, which gain one byte (`Monster.mood`, 216 B -> 217 plus padding; unknown if padding already holds it). Hunters read prey mood (Wary prey is stalked slower) and prey read hunter mood: C2 relations go through this byte. Added to `digest` only when non-default so pins stay put.

## 6. Cost and capacity

Bytes. Spare today is 432 (26,192 of 26,624). Candidate reclaims (facts table): effects 11,264 (128 x 88; sized for POOLED_FOR=4 fighters; a world of two needs 64) -- but a fixed array cannot be half used without making `World` generic over seats or `unsafe` overlays, both of which touch versus code, so REJECTED; ground 2,048 (Blood mage only, but still needed whenever she plays); players 8 x 720 (needed for groups of 8, 0029); debris 1,008, crowd 768, critters 1,924 (used). Reclaim by overlay would break the "versus unmoved" guarantee more than it buys. Conclusion: **raise the snapshot cap**. `SNAPSHOT_CAP` is a test constant (budget.rs:82), not a hardware limit. Proposal: 32 KiB (guess; the owner decides). That buys 6,576 B, spent:

| Item | Bytes |
| --- | --- |
| 256 records x 12 | 3,072 |
| 32 rows x 16 | 512 |
| 18 per-range dead masks (Journey) | 72 |
| act scratch | 0 (stack) |
| mood byte, ids counter, misc | ~64 |
| **Total** | **~3.7 KiB**, leaving ~2.9 KiB of the raise |

Per-save cost of the raise: clone 1.15 us for 26 KiB (facts) so about 0.3 us more; checksum +1 us; the ledger's per-frame clone +0.3 us. A 12-frame burst: about 12 x 1.6 = 20 us. GGRS keeps about 14 cells: +90 KiB RAM. OPEN RISK: I did not check whether any code sends a whole `World` over the wire (group merge, drop-in, `net/group.rs`); if one does, 32 KiB is a transport question. Check before committing to the cap.

CPU (guess, to be replaced by the spike): record tick 0.15 us per tick, at N = 6 that is 0.025 us/frame/record; 256 records = 6.4 us/frame, 12-frame burst +77 us. Compared with 347 us/advance and today's worst hunt, Broodmother 85.6 us (facts), plus 35 us checksum per save. Row work: 32 rows x 1 us terrain query per tick = 5 us/frame. Hunter full 15-35 us, critters 1.5 us each (facts). A worst plausible frame: hunter 35 + 32 full critters 48 + 256 records 6 + rows 5 + resolve 3 + fighters 8 = 105 us, 30 percent of a 347 us advance; the burst 12 x (105 + 36) = 1.7 ms of a 4.2 ms quarter frame.

Capacity, stated as numbers: **Full** 2 Monsters + 32 critters of one species (unchanged; the herd under attack). **Life** 256 records (3 KiB; CPU would allow about 2,000). **Far** 18 ranges x 32 identity-stable animals = 576, with kills persisting, and unlimited beyond that as pure function. So "dozens more alive further off": yes, hundreds.

keep_apart is O(n^2) over 32 slots (pack.rs:1703) and stays inside Full; records have no pairwise cost (formation offsets).

## 7. Versus: what changes (must be nothing)

1. `World.life` is zero for every versus world, and `if self.life.any() { life::tick }` is the only addition to `advance_with` (state.rs 3251); the early-out is one branch.
2. Digest writes nothing when empty (state.rs 4974 idiom), so `state_checksum` pins, ridgeback_pin.rs and every `*_pin.rs` are unchanged.
3. The only versus-visible change is `size_of::<World>` (about 3.7 KiB larger) and its copy cost, +0.3 us per save and clone. Not behaviour.
4. `Monster.mood` and the critter flag bits are written only by `life::`; no versus code path sets them.
5. Guarantees, by test: the existing pins; `no_floats.rs`; `determinism.rs`; `budget.rs` with the new cap and a new assertion that the empty-life advance is within 2 percent of today's median (measured, not guessed); and a new test that a versus run's `World` has an all-zero life region at every frame.

## 8. THE SPIKE (one to two days, a worktree, never merged)

Riskiest piece: **the record/body hand-over under rollback, with a hunter acting on it.** Everything else in B is bookkeeping; this is where the "authority split" (record owns mood/target, body owns pos/hp) can fail.

Build: `life.rs` with 256 records, 8 rows, a Hunter record, fighters scripted by a fixed input tape that walks through a herd; promotion into `Critters` with one test species (a wader), demotion with hysteresis, `resolve` for Strike/Startle/Dark, digest hooks, a raised cap. No art, no terrain beyond flat.

Pass/fail (all must hold):
1. **Rollback across promotion**: run 600 frames straight; run again with a 12-frame rollback forced at EVERY frame within 3 frames of a promotion or demotion (alternate wrong and right input in the re-sim). Final and per-frame checksums equal to the straight run. Fail on a single difference.
2. **No flapping**: a fighter oscillating on R_up for 600 frames causes at most 2 promotions per animal; zero demotion of a hurt body.
3. **Round-trip**: Life -> Full -> Life with no motion returns the identical 12 bytes; a hurt critter's `hp` after 100 promote/demote cycles is unchanged.
4. **Cost**: 256 records, 32 promoted critters, hunter record: mean `advance` <= 20 us over the empty-life baseline, p99 <= 50 us over; a 12-frame burst including save + checksum <= 1 ms over baseline; `size_of::<World>` <= 32,768; clone delta <= 0.5 us.
5. **Tier independence (statistical)**: the same hunt at R_up = 0 (all records) and R_up = 28 m (herd promoted), 200 seeds of fighter tape: kill count and median time to first kill within 15 percent. Fail means predation on the quantised view is not a credible stand-in for full bodies, and B needs bodies to be puppeted by records (a bigger change).
6. Every versus pin and the `a_change_of_frame_changes_nothing` test pass with the table empty.

## 9. What would make B lose

- The cap rise is refused, or something sends a whole World across a wire (unchecked, section 6). Without the raise B has 36 records.
- The authority split leaks: any case where a body's own AI and a record's decision disagree visibly (the hunter strikes where the herd is not). Spike 5.
- Writing each species' behaviour TWICE: a coarse record rule and a full body brain, times thirty species (plan 3a), with C1-C8 each. This is B's real recurring cost and the likeliest reason A wins; a tiered design with one rule set per species run at two rates is cheaper to author. Mitigation: records use a small table of generic rules (graze, follow row, flee, stalk, dark) parameterised per species; only hunters and great ones get bodies with their own brains.
- Only one promoted species at a time (Critters.species, one Pack, one Lore.owner): a scene with two promoted herds, or a hunter that owns critters (Broodmother) while a herd is promoted, cannot be shown with bodies. B degrades them to records, which is visible.
- Quantisation at 1/32 m and 6 Hz makes records look mechanical close up; fine if promotion radius is above sight at close range, bad if the player sees records at 15 m from a slot shortage.
- The measured 35 us checksum is flat and probably not a hash of live bytes (guess in facts): if it IS size-proportional, 6.5 KiB more per save is 12 x 6 us = 70 us, still fine.
- If rollback frequency or depth rises (facts: 2.4/s, 1.7 frames each, max 12), cost is linear and small here; B does not get worse with rollback, which is its argument against A.
