# 0007 · The middle tier is the Meadow (records outside the snapshot)

**Asked:** the coordinator (2026-12-07): spike both rivals of exploration 0039 to the same bars, measure the bigger
World where it is paid, recommend one with the table. **Called:** the engine lead, on the coordinator's stated rule:
"if the outside-snapshot design passes determinism and late join cleanly it wins by default because it costs versus
nothing." It did.

## The two spikes (release, thread CPU time; patches in `docs/world/engine-wip/spike_meadow.patch`, `spike_records.patch`)

| Bar | 1 · Meadow, outside the snapshot | 2 · Records, inside the snapshot |
| --- | --- | --- |
| Agreement, 20 seeds x 20,000 frames, real GGRS pair | 0 mismatches; 1,032 promotions inside a rollback | 0 mismatches; 909 promotions inside a rollback |
| Mutation fails the run | reading the unconfirmed world: 20 of 20 seeds fail | reading hidden state: fails loudly. Reading a fighter: **not** caught by agreement (rollback re-derives it); caught by a purity test |
| Late join identical | yes, 6 join points -- needs a **new checkpoint message** (252-366 B herd, ~6.2 KB at 256) | yes, 40 of 40 -- free, it is in the World bytes |
| Herd on the Lip, per advance over no herd | +0.6 / +1.2 us (today's herd +13.7 / +14.5) | +0.05 / -0.01 us |
| 256 animals, per advance | +1.6 us idle; +16-18 us on the walk | +0.9 us |
| Worst 12-frame burst | +13 us median quiet | +70 us (256), +153 us with promotions |
| Allocations, 10,000 frames | 0 | 0 |
| World size | 26,208 B (+16 B), cap unchanged | 29,520 B at 256 (+3,328 B): cap 26 -> 29 KiB |
| Promotion pop | 0.21 m | 0.27 m |
| Cost to **versus** | none (16 B, hashed only when on) | every rollback burst +45-62 us (~7%), burst margin ~2.5-3.5x -> ~2.4-3.4x |
| versus-check | PASS | PASS |

## The call

**Design 1, the Meadow.** Both pass every bar. The records design is cheaper in a frame and gets late join, replay
and group merge for free, but it makes every versus rollback ~7% dearer and needs the cap raised; the Meadow costs
versus nothing, which plan §6 asks for and the coordinator named as the deciding rule.

## What the Meadow owes before it is done (the build slice)

- The checkpoint message on every world-send path (`send_world` and the note's three call sites), and group merge.
- A middle rule that keeps spacing (a free sway per animal popped 0.85-0.92 m; one shared sway popped 0.21 m).
- The 3 s rest as an Oven knob, not an exemption.
- Not yet tested: a change of place, disconnect, three peers, replay, a live mid-session join.
- Its own store is ~27 KB outside the snapshot (the 64-slot report tape dominates); not on the frame path.

## What would change it

The Meadow failing agreement or late join on the real send paths, or the owner choosing simpler netcode over
versus cost -- then design 2, with the cap at 29 KiB, is measured and ready.

## Built (2026-12-08)

The slice is on `claude/world-engine`: `crates/sim/src/meadow.rs`, the ledger's Meadow (`crates/regions/src/lib.rs`), the
checkpoint on the lobby's send path (`crates/net/src/raw.rs`, `lobby.rs`, `drop_in.rs`), three herds on the Underfall, the
knobs in the Oven. Two things the spike did not say and the build found:

- **A herd comes in whole and goes back whole.** One animal at a time came into a herd of bodies that had wandered, and
  the near pack's keep-apart shoved the new body up to 0.9 m; a herd promoted on one frame, standing in formation, pops
  0.04 m at the median, 0.12 m at p99.
- **A restarted lineup needs the Meadow at its own frame**, not the newest: `DropIn` restarts every peer's session at the
  frame somebody is seated, which is behind the confirmed frame. The ledger keeps the Meadow for each of the last 32 frames.
