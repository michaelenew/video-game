# Bytes plan: the morph into the World (systems lead, 2026-12-16)

**Asked of the engine lead before anything is spent.** The engine lead granted 32 B for `Lent`,
on the condition that `--morph` stays single-player until *what earns* a lent virtue is in the snapshot:
the morph's body and growth, and what it has eaten. A virtue sent as an input could be forged.
This plan puts all of it in, so the morph can be played online. Sizes were measured with
`size_of` by worker Q on 49fe10eb.

**World today: 23,296 B. Cap: 26,624 B. Room: 3,328 B.**

## What must be in the snapshot, per seat (MAX_PLAYERS = 8)

| item | today (outside World) | in World, option A (plain) | option B (packed genome) |
| --- | --- | --- | --- |
| body: `Morph` (genome 92, header 6, growth, tier) | `tend::Kept.morph`, 104 B | `Morph` as is, 104 | genome packed to 44 + header 4 + growth 4 + tier 1 = 53 -> 56 |
| appetite: fed, seconds fought | `Appetite`, 8 B | 8 | fought u8 + fed bit = 2 |
| the last second counted | `Option<u32>`, 8 B | u32, 0 = none, 4 | 4 |
| lent virtue | `Option<Lent>`, 8 B | 8 (the granted 32 B is part of this) | virtue u8 + until u32 = 5 -> 6 |
| eaten per species | `Vec<(SpeciesId,u32)>`, up to 136 B on the heap | `[u8; 17]` saturating, plus the species last eaten u8 = 18 | 18 |
| meals | u32 | u16, 2 | 2 |
| **the bag** (parts held) | `Vec<Item>` on the heap | `[Item; 8]`, 24 | 24 |
| **per seat** | | **168** | **112** |
| **x 8 seats** | | **1,344** | **896** |
| **World after** | | **24,640 (1,984 left)** | **24,192 (2,432 left)** |

### Why each row is there

- **The bag.** It is not in the table Q measured, but it has to be in World. A feed sent as an input
  names an item, and only an item in the snapshot can be checked against what the seat really holds. `World::picked` lasts
  one frame and holds nothing.
- **Eaten counts.** They become counts per species instead of an ordered list. That changes one
  behaviour: `leaning()` broke ties by order of eating, and the plan breaks them by the
  species eaten last (1 B), which is the same answer in every case I can construct. 255 meals of one
  species saturates, which is far past any walk's count (walk 19 reached 6).
- **Words, positions for drawing, refusals and counters stay outside World,** in `tend`: they decide only
  what is said and drawn.

## Conditions, as the engine lead set them for `Lent`, applied to all of it

- **Hashed only when the seat has a morph,** so a world with no morph hashes as today and no versus pin moves.
  This is proven by `versus-check` and `hunt --test pin`.
- **Applied inside `advance`**: hunger counting, feeding as an input (as `Travel::feed` already is),
  the lent virtue, eating and growth. This is under `determinism` and `ggrs_synctest`.
- **Clamped:** every value read back from a snapshot is held to the Oven's bounds (growth <= 1, tier <=
  `MorphStages`, fought <= `MorphFight`, lent `until` no further than `MorphVirtue` ahead).
- **Seats with no morph ignore all of it.**
- **No allocation:** every row above is a fixed array. The `Vec`s stay in `tend` for words only, or go.
- `tend` becomes a reader of the World's morph, as `sim::wreck` is of the kit.

## My recommendation

**Option A, 1,344 B.** It needs no packing code and copies `Morph` as it is, and it leaves 1,984 B.
If the engine lead wants the room kept for other seats, option B saves 448 B at the cost of a
genome packer and unpacker, which is code that has to round-trip exactly. I would rather
spend bytes than write that code, unless the room is needed.

**Not asked for:** a `last_hurt_by` on creatures, which would make the attribution of fought seconds
exact. Today the rule counts a second if any creature lost health while something of the
seat's was alive. Inside `advance` that is decided from World alone, so it is deterministic,
though only approximate.

## The engine lead's answer (2026-12-16): option A, with an amendment and three conditions

- **Seats, the amendment:** **8**, so `[MorphSeat; MAX_PLAYERS]` costs 1,344 B and World goes to 24,640.
  Every seat can hold a morph:
  - `World::players` is `[Player; MAX_PLAYERS]`;
  - `keep::Keep::eggs` is already `[u32; MAX_PLAYERS]`, so any seat can carry the egg a morph hatches from;
  - `game::bag::Held` keeps one morph per seat.

  The "x 4" in the `Lent` request was worker N's guess, not a constraint. No smaller
  `MAX_MORPHS` is true today.
- **Not option B.** A packer is a lasting source of desync bugs. Packing is a later, reversible change with
  its own round-trip test, made only if room gets tight.
- **Condition 1:** the bag uses the same `Item` as `keep::Loose` and the Novice's kit, so World has one item type.
  Pick-up from Loose into the bag and set-down from the bag into Loose stay in step, inside `advance`.
- **Condition 2:** gated by `world_bytes`, net's checkpoint and the budget tests. Report the size of the late-join message,
  which grows by about 1.3 KB.
- **Condition 3:** one test pins the new `leaning()` tie-break: in a tie, the species eaten last wins.
- `last_hurt_by` stays out.

## Built (systems lead worker S, 2026-12-16)

`sim::morph_seat`: `MorphSeat` per seat, option A, plain. **172 B a seat after padding, 1,376 B in
all (World 23,296 -> 24,672, then 24,704 with the told-only `drew`).** Hashed only for a seat that has a
morph (`0x40E9` block); `versus-check` pins unmoved. Decided in `advance` (`morph_seen` before the step,
`morph_after` after it): the fighting seconds (a creature lost health while the seat's own blow landed near
it, or something it owns was at work: `owners()`), the lent Edge and Ward, the clamps, and a feeding
(`Destination::Feed` reads the seat's own bag, hungry only). A kill's part walked onto goes into the bag in
`step_keep`; `Destination::SetDown` puts one back on the floor ahead. `Destination::Morph` wakes the seat
(first frame of a tape, so `score` reproduces). The wreck's parts are level setup in `tend`, and are handed
to the bag as `Travel::grant` words (**forgeable until they are `Loose` items**; a dev grant to a seat with a
morph is the same word). `turned` and `drew` are told-only (not hashed). `leaning()` ties go to the species
eaten last (`tests/morph_seat.rs`).
