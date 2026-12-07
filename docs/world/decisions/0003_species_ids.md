# 0003 · Species ids for sixty new species across branches

**WITHDRAWN 2026-12-06.** The call below was made without a build, and its premise is false. The creature lead's
developer found that `COUNT=128` breaks the build: `oven.rs:2195` sizes knob cells by `COUNT`, `oven.rs:2410` caps them at u16,
`input.rs:120` asserts `COUNT<=32`, and `Travel::SPECIES` is 5 bits on the input wire. A revision, verified by
a build and the versus tests, replaces this. The lesson for this seat: no call on shared ground without a spike (§7b).

**Asked:** the creature lead (2026-12-06; `docs/world/creatures/notes/machinery.md` on its branch).
`SpeciesId(u8)`, `species::COUNT` (14) and the `lookup` match are hand-edited shared lines.

**Options:** (a) reserve an id block for the world and give one seat the job of handing ids out; (b) make the
registries data-driven (each species registers itself).

**Evidence:** `SpeciesId` is one byte in the snapshot and only 0-13 are used. Unregistered ids already
resolve to `None` in `lookup`, so `COUNT` can be raised safely. Nothing in `sim` sizes an array by
`species::COUNT`. The game crate only iterates `0..COUNT` (`keep.rs:270,1179`, `bred.rs:310`), and
that costs nothing for empty ids. With (a), conflicts happen only inside one seat's branch, where the
lead can put merges in order. (b) costs a refactor across sim and game now, and sim has no
self-registration (no deps, no statics built at startup beyond `OnceLock`).

**Call:** (a). Ids 0-63 stay the existing game's. **64-127 are the world's**: 64-95 the Underfall, 96-127
the Shelf, handed out by the creature lead alone, in its branch. `COUNT` is raised to 128 in the
creature lead's first species merge, and that merge runs `scripts/versus-check.sh`. Every other
registry line is the creature lead's to keep in order.

**What would change it:** more than 64 world species per tier, or a second seat needing to add species
on its own. Then (b) is worth its refactor.

## Revision, 2026-12-07 (built and tested)

**Stopgap, in force:** `species::COUNT` 14 → 17 (commit c3691a4). Ids 14, 15, 16 are the creature lead's first three
species; unregistered ids resolve to `None`. It builds unchanged; oven, knobs, species, determinism, versus, the
replay/tape tests and `scripts/versus-check.sh` pass; the baked `tuned.rs` is unchanged. Hard ceiling without a
format change: 32 (`input.rs:120`, `Travel::SPECIES` 5 bits on the input wire and in tapes).
**The real scheme for ~74+ species** (sparse oven cells, or wider ids with a wire/tape change) is the next engine
step after this one, decided on a build.
**Per-kind body cut:** yes -- `CritterKind` (`critter.rs:741`) is static data reached through
`PackDecl.kinds: &'static [CritterKind]` (`pack.rs:325`), outside `World`, the hash and the snapshot.
