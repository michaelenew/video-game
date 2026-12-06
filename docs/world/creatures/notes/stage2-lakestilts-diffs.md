# Stage 2, Lakestilts: the minimal diffs, before any shared file moves

Written 2026-12-06 by the stage-2 developer, on `work` (merge e452f27e). Nothing
in `crates/` is changed by this note. Read from: `critter.rs`, `pack.rs`,
`species/hornback/mod.rs`, `game/src/critters.rs`, `oven.rs`, `input.rs`.

## What a pack critter is today (the facts the diffs rest on)

- **A pack is a species.** The Hornback herd is species id 2; its `Species` has
  `pack: Some(&PACK)` with `PackDecl { kinds: &KINDS, muster, leader, mind }`.
  Cow and bull are two `CritterKind`s of the one species. So the Lakestilts as a
  pack need **one** species id (the herd), not two: adult and young are its two
  kinds. The ids.md rows 64 (adult) and 65 (young) would become one row, "Lakestilt
  herd"; 65 stays free.
- **A critter has no body of its own.** `Critters { species, all: [Critter; 32] }`
  has one species for all of them; `Critter` carries `kind: u8` and
  `clock: u16`. Its box is `Critter::body(sp)`, from the kind's knob row
  (`CritterField::{Length,Width,Height,Walk,...}`, in the species store, one row
  per kind). **The hit box and the aim already read the knob row, so the family
  cut's sizes must be those rows**, not a second description (the overlay rule).
- **The game draws a critter as ten boxes**: `game/src/critters.rs`,
  `Piece::{Body, Head, Leg(0..4), Tail, Eyes, Horn(0..2)}`, `PIECES: [Piece; 10]`,
  spawned once per pool x slot x piece (`Bit(pool, slot, piece)`, line ~138),
  placed each frame by `place` from `held()` (a stock pose: pitch, roll, drop,
  stride, tail, head_turn, head_dip) and the box `Critter::body`. Paint is by
  `(species, kind)` in `Coats`. Two legs, a three-link neck and a 16-bone rig do
  not fit those ten pieces.
- **The family body is a sim-side `Pose` + `Rig::build`** (`family::walk`,
  `family::reach`): 16 bones, 15 parts, 496 B on the stack, 1.4 us, 0 B snapshot.
  The spike's entries borrow `SpeciesId::RIDGEBACK` only so `Rig::build` can read
  a scale; they need no registry row of their own.

## Pack options

Both keep the snapshot at **0 added bytes**: a `Critter` already has `kind: u8`
and `clock: u16` (the animation clock, already in the snapshot); the wader's walk
phase is `clock * speed / length`, exactly as `held()` computes `stride`. Drink =
`state`/`act` plus `clock`. `reach`'s target is derived from the critter's state
each frame, not stored. `size_of::<World>()` is unchanged; `tests/budget.rs`
(26 KiB cap) needs no edit.

### Option A: a static `cut` on `CritterKind`

Sim (shared file `crates/sim/src/critter.rs`):
- `CritterKind` (line 741) gains `pub cut: Option<&'static crate::family::Cut>`.
  `CritterKind` is `Copy` and built by literal in every pack species, so every
  existing literal needs `cut: None` (Hornback 2, at `species/hornback/mod.rs:86,97`;
  Gnawers and any test packs: count with `grep -rn "CritterKind {" crates`).
- Nothing else in `critter.rs` or `pack.rs` changes: the sim never reads `cut`
  (the box is the knob row).
- New species `species/lakestilts/{mod,rules,tuned}.rs`, the Hornback's shape:
  KINDS adult/young, PACK, a `PackMind`, knob rows; plus registry lines.
- `family/entries.rs`: adult and young resized to the page (3.6 / 3.8 / 1.8 m).

Game (`crates/game/src/critters.rs`):
- Kinds with `cut: None` unchanged. For `cut: Some(c)`: a second piece set
  `Piece::Part(u8)` for the family's 15 parts (pool x slot x 15; the pool is
  spawned once, so the worst case is 2 pools x 32 slots x 15 = 960 entities
  against 640 now: +320), placed from `family::walk` / `reach`, `Rig::build`,
  `part_to_world` (the game's `beast.rs` already draws species this way).
- `Coats` is by `(species, kind)`: paint entries in `crate::species::look`.
- `crates/game/tests/warm.rs`: any new material on the warm list.

### Option B: the kind chooses the cut at drawing time (no sim change)

- Sim: **no shared file changes**; the new species file only.
- Game: `crate::species::look` gains `body: Option<fn(kind: u8) -> &'static Cut>`
  (or a match in the Lakestilt look); `critters.rs` as in A for the draw, finding
  the cut as `look(cur.species).body.and_then(|f| f(c.kind))`.
- The link between a kind's knob row (the box) and its cut is by convention,
  held by a test (extend `tests/family.rs`: the knob row's Length/Width/Height
  equals the cut's box). That test is the only thing keeping the hit box and the
  drawn body one description.

**Recommendation: B**: the sim has no use for the cut, and the game keeps
per-species drawing in `look` already; no shared sim struct changes, same 0-byte
snapshot. Take A only if the sim should see the body (a hunter's plan reading the
neck's reach from the table).

Either way `critters.rs` must change (the ten-piece draw cannot show a stilt
body). The cut is evaluated by the renderer, so the herd's sim cost is the
existing critter step, like the Hornback herd's, not +1.4 us each. If the sim ever
needs the pose (a drinking head's height for the hunter): 10 x 1.4 = 14 us, about
4% of the 347 us advance.

## Ids

Facts (not what the id note assumed):
- `species::COUNT` is **14** (`species/mod.rs:130`), not 64. `SpeciesId(pub u8)`.
- Sized by COUNT: `oven.rs:2195` `SPECIES_CELLS: [[AtomicI32; 640]; COUNT]`;
  `oven.rs:2409` `SPECIES_CELL_COUNT = COUNT * 640`; `CELLS` = scalars + air +
  moves + view + that, asserted `< 65535` (`oven.rs:2410`) because a knob is named
  in 16 bits on the wire (`Knob::cell`, `oven.rs:2578`: `... + id * 640 + knob`);
  `input.rs:120` asserts `COUNT <= 32` because a hunt's `Travel` byte holds the
  species in 5 bits (`Travel::SPECIES = 0x1F`, `input.rs:239,258,435`).
- Loops to COUNT building `Vec`s (cheap, but each must handle `lookup -> None`):
  `game/bred.rs:310`, `keep.rs:270,1179`, `picker.rs:499`, `critters.rs:109`,
  `beast.rs:190,235,1249`; tests `arena.rs:425,435`, `tempers.rs:126`, `ledges.rs:386`.

### Option (b): world species at the next free ids from 14 up

Diff:
- `species/mod.rs`: `COUNT` 14 -> 15 for the Lakestilt herd (id 14); one more per
  later species (the Brackenmaw 15, ...). `SpeciesId::LAKESTILTS = SpeciesId(14)`;
  one registry line; the module; a `tests/species.rs` entry.
- `ids.md`: 64-95 / 96-127 become "the next free id from 14".
- Nothing else: `oven.rs` and `input.rs` follow COUNT. `input.rs:120` holds up to
  id 31, so **18 more species**.
- Oven cost per added species: **+640 cells** (2,560 B of `AtomicI32`, 640 more
  cell numbers). Headroom under the 65,535 ceiling =
  `(65,535 - (CELLS - 14 x 640)) / 640` further species: not measured here (one
  print in `tests/oven.rs`); the engine lead should have it before deciding.
- Bake: a species' tuned file holds only its own knobs (Hornback 450 lines, about
  21 KB of source; Siegeshell, the largest, 35 KB). `crates/sim/src/tuned.rs`
  itself does not grow per species.
- The two kinds' `CritterField` rows (13 x 2 = 26) sit inside the species' 640.

### Option (a): a sparse oven layout (sketch)

Keep ids 64-127 and stop sizing the oven by COUNT:
1. `oven.rs`: `SPECIES_CELLS` becomes `[[AtomicI32; 640]; REGISTERED]`, where
   `REGISTERED = species::all().len()` and a const `ROW: [u8; COUNT]` maps id to
   row (`NO_ROW = 255` for an unregistered id). `SPECIES_CELL_COUNT = REGISTERED * 640`.
2. `cell_of` (2431) uses `ROW[id]` (an unregistered id is refused, not
   `min(COUNT-1)`); `Knob::cell` (2578) uses `ROW[id.0] * 640 + ...`. For ids
   0-13 row == id, so **existing cell numbers, the bake and `Tune` stay
   identical**; only new species take rows after 13.
3. `input.rs:120` and `Travel`: five bits cannot carry id 64+. Either widen the
   species field (the mask, the temper shift, a wire version bump), or make hunt
   destinations by id below 32 only and change the assert to "every hunt target
   is below 32" rather than `COUNT`. A Lakestilt herd is not a hunt target.
4. Game `Vec`s at COUNT = 128 stay valid; each spot needs its `None` branch checked.
5. COUNT = 128 then costs a `[u8; 128]`. Per species the same +640 cells as (b),
   but the 16-bit ceiling is reached by about 100 registered species, not ~90 dense
   rows' worth of 128.
(a) keeps the engine decision's ids but is a change to the Oven, the wire (`Tune`)
and `Travel`: `tests/oven.rs`, `tests/knobs.rs`, the bake. It is the engine lead's.

## Checks run on the merge (e452f27e)

`cargo clippy -p sim --all-targets` and `cargo test -p sim family`: see the report
sent with this note.
