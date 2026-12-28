# Getting the bred creatures into the world: what exists

> The "Landed" parts say what is in the game; the map above them was written before the build.

2026-12-17. Read-only map for the next slice: the Underfall's baked dozen spawned in the `World`, drawn, and fought by a
test hunter (at least three of them). Every number below was measured on this head with `--release`, or read from the
file cited. Estimates are marked **est.** Probe programs that measured sizes and times live outside the repo, in
`/tmp/claude-0/s/135256672461/scratchpad/` (`sizes*.rs`, `bench.rs`, `bodycost.rs`, `newcost.rs`, `newsplit.rs`), each
compiled with `rustc -O` against `target/release/libsim.rlib`.

## Landed (2026-12-17, the same day): option (c), at its smallest

Everything below this section is the map that was read first; this is what was built from it
(`crates/sim/src/breed/world.rs`, `homes.rs`, `state/bred.rs`; the fights are in [`fights.md`](fights.md)).

- **In the snapshot, 420 bytes** (the engine lead's grant was 512): `World::bred: Pool`, four `Live` records of
  **104 B** (`size_of`) and a `slain: u16`, one bit a row of the table. World **24,988 B before, 25,408 B after**
  (`tests/world_bytes.rs`; **the 23,296 B the map quotes is not this head's** -- it left out `morphs`, 1,696 B, and a
  few small fields), under the 26,624 B cap with 1,216 B to spare.
- **Dormant is a row, not a record.** A creature that is not awake is its row in `breed::homes`, a fixed map point
  chosen by a rule off its genes: a creature that is not a land animal lives in the near shallows, one that clings at the
  foot of the way down's last terrace, the rest spread over the basin floor, all at least 67 m from the start. So a
  dormant creature has no position in the snapshot and **none in `World::shift`** (the point is the map's own); the awake
  ones are in `Pool::shift`, and `tests/bred_world.rs` holds both.
- **Wake and rest are inside `advance`, from the snapshot alone**: a fighter within `bred_near` (45 m) of a home wakes
  that creature, whole, facing the fighter, the nearest first; every fighter beyond `bred_far` (70 m) puts it back, at
  full health; a dead one stays dead (`slain`). Four at once, the most; the hunter never needed a fifth.
- **The derived half is outside, by kind and the Oven's edit count** (`with_kind`, a per-thread table; `warm()` builds the
  dozen, about 4 ms each, when the Underfall is stocked). Every field a step reads is overwritten from the record first,
  so **a rollback cannot tell whether it was warm** (`tests/bred_world.rs`: cold, warm and rebuilt-mid-fight agree;
  net's `ggrs_synctest_finds_no_desync_with_the_underfalls_dozen_awake`).
- **The brain is the same brain in a mode** (`Brain::lean`): a ring of **3** glances, not 32, kept 16 bytes each, the gap
  between them raised to `ceil(15 / 2) = 8` frames so one a reaction old is always in the ring, and no record of how
  often it has thrown each move. `Brain::keep` and `resume` take it in and out of a 60-byte `Lean`; a brain run through
  them every frame makes the same choices (`a_lean_brain_that_is_kept_and_resumed...`). `tests/breed.rs` is untouched.
- **Cost, four awake and fighting** (`tests/bred_cost.rs`, interleaved, thread CPU time, medians of 11): **+10.7 us an
  advance** (7.6 -> 18.4 us; the budget is 347 us) and **+76.6 us a 12-frame rollback burst** (69 -> 146 us; the
  quarter-frame is 4.17 ms). A frame with them awake allocates nothing.
- **Drawn as boxes** (`crates/game/src/wild.rs`): one box a part of the built body, posed from the record by the creature's
  own drive. No skin; no swarm of 77; no interpolation between snapshots.
- **Fought** by `hunt::bred` (`bredfight`): twelve hunts, ten won, two unresolved; see `fights.md`.

## Round four (2026-12-17): swarms drawn as many, twenty-nine kinds, the four nearest awake

(`crates/sim/src/breed/world.rs`, `homes.rs`, `swarm.rs`, `crates/view/src/wild.rs`, `crates/game/src/wild.rs`; the
generator's side is `first-proof.md`, round 4; the fights are `fights.md`, "Round three".)

- **Bytes.** `size_of::<Live>()` is **108 B**, `Pool` **448 B** (four `Live`, `slain` a `u64` for up to 64 kinds, `on`),
  the engine lead's ceiling 512; **World 25,440 B** (`tests/world_bytes.rs`'s cap is 26,624). Four slots, as granted; no
  field was added to a `Live`. `slain` growing from a `u16` to a `u64` is the whole cost (and the alignment it brings),
  and `fold` still hashes the pool only while it is stirring.
- **A swarm is the `Live` it already is.** A swarm's count and spread are its genome's, its middle is where the creature
  stands, its heading the way it faces: `world::swarm_of(&Live)` builds `swarm::SwarmRecord` from those, so there is **no
  extra byte and nothing more for `Pool::shift`**; every member's place is `SwarmRecord::fill`, a pure function of the
  record, the frame and the floor, so a rollback re-derives them. **A swarm is hit as one body**: `world::balls` is the
  creature's single body at the middle with one health; members are not separately killable, and a swarm that dies stops
  being drawn as many (`swarm_of` is `None` for the dead).
- **Drawn as many.** `view::wild::mites` writes every member of every live swarm into a fixed array (`MAX_MITES`, the
  table's swarms together: **354**); `game::wild::place_mites` moves a fixed pool of that many boxes to them -- each the
  biggest part of the creature's own body at rest (`world::member_half`, cached in the derived half), at the swarm's
  heading, with the creature's coat -- and `place` no longer draws a living swarm's one body. **Cost, measured**
  (`crates/view/tests/swarm.rs`, release, `World::terrain()` included, best of five, on a shared machine so two runs
  differ): **a swarm of 77 members 52 to 60 us** a picture (the table's own: 64 members 45 to 49 us, 70 members 19 to
  27 us, the 220 about 190 to 260 us), **all three swarms awake at once, 354 members, 335 to 395 us** -- about a sixth of the
  2,083 us eighth-of-a-frame `view` is given, and a 77 about 3 % of it -- and **zero allocations** in 300 pictures,
  terrain included. About a microsecond a member, almost all of it the floor under each (`Place::top`) and the check it is
  not inside a solid (`Place::buried`).
  `Place` gained `top` (the floor and any bank or step on it, which `floor` does not know) and `buried` (inside a solid's
  own shape): a sector's three lines pass either side of a corner, so a member that was put inside a solid is drawn in
  toward the middle (`tests/bred_world.rs`: every swarm, at its home and along the terrace's foot, three frames each,
  has its count of members, the same twice and from a copy, none inside a solid).
- **Twenty-nine kinds.** `world::KINDS` is counted off the table (the leading Underfall rows) and is asserted under 64.
  `homes` is three tables worked out from the genes once (`OnceLock`, not per frame): **12 shallows, 6 wall, 40 floor**
  points, a creature taking the next free one of its haunt (water dwellers in the shallows, clingers at the terrace's
  foot with their perch, the rest on the floor: 6, 2 and 21 of the 29), a hex lattice twelve metres a side with a
  **minimum spacing of ten metres between any two homes** across all three tables (`homes::MIN_SPACING`,
  `tests/bred_world.rs::the_table_has_a_home_for_every_kind_and_no_two_are_stacked`), every one dry or wet as its haunt
  says, level, roofless, within three metres of the lake's surface and at least 67.5 m (1.5 wake distances) from both starts.
- **The four nearest are awake** (`Pool::tend`, in `advance`, from the snapshot alone): with a slot free the nearest sleeper
  a fighter is within `bred_near` of takes it; with none free the newcomer takes the place of the awake one **farthest from
  a fighter** (a carcass first, then by where it stands now) if its home is nearer, and that one goes back to rest whole.
  Each swap lowers the sum of the awake distances, so it ends; at most `2 * LIVE` a frame. `tests/bred_world.rs::the_four_
  nearest_are_awake_and_a_nearer_one_sends_the_farthest_back_to_rest`: in the middle of the floor more than four homes are
  in reach and the four awake are the four nearest; walking to a sleeper's home wakes it and sends the farthest back; none
  asleep in reach is nearer than the farthest awake; back where it was it wakes whole. `ggrs_synctest` and the determinism
  tests are green.
- **The derived cache** builds all 29 kinds on a thread in about **135 to 165 ms** (4.6 to 5.6 ms each, `warm()`, the first call on a fresh
  thread, release, three runs) and takes **33.8 KB a kind, 0.98 MB a thread** (`world::derived_bytes`); not in the snapshot. A
  load of 150 ms is noticeable and not a stall: it is done when the Underfall is stocked, and `warm_for` for a world that
  arrives any other way. A native build with several threads builds each thread's own.
- **Still not real**: the swarm's members do not collide with fighters or each other and cannot be hit one by one; the
  dormant ones do not wander; a creature evicted by a nearer one in the middle of a fight goes back to rest whole, so a
  fighter who walks through the Underfall's floor meets creatures that were awake and leave, and a half-killed one is
  healed (**round five: no longer**); the homes are a lattice, not an ecology; the Great Wood's table (31) has no homes and
  is not in the world (**round five: it is**).

**Stubbed or not real** (2026-12-17 round two, [`fights.md`](fights.md#round-two-every-class-a-flinch-hunters-that-fight-clingers-on-the-face):
the ranged classes now hurt them -- a path meets them (`aim::Contact::Bred`) and every effect's reach goes through `gore_critters_by`;
a hit flinches (five Oven knobs); the hunters pick a fight; the clingers start on the terrace face): knock-back is still
not a thing, a few abilities (`shoulder`, `bite_for`, the Dual mage's storm and chain) walk `self.monsters` themselves and
do not reach them; the swarms are one body; a fighter's scent is the one point it stands on; the Underfall is gloom everywhere
(the lid is out of the roof query's reach; the holes and the crystals are not modelled); light-shy and light-drawn genes
therefore see no lamp but a lit fighter's; the clingers hang five metres up the last terrace's face (`homes::perch`) and drop; dormant creatures do not wander, and a rested one is whole; the cache is per thread, so a web build with one
thread is fine and a native build with several builds each thread's own.

## Round five (2026-12-17): wounds that stay, the abilities that missed them, the Great Wood

(`crates/sim/src/breed/world.rs`, `homes.rs`, `state/bred.rs`, `state.rs`, `aim.rs`, `class.rs`; tests
`tests/bred_world.rs`, `tests/bred_abilities.rs`, `tests/bred_wood.rs`; the fights are `fights.md`, "Round five".)

- **Bytes.** `Live` 108 B (unchanged), **`Pool` 464 B** (four `Live`, `slain` a `u64`, **`wounds` two `u64`**, `on`), under the
  512 B ceiling; **World 25,456 B** (26,624 cap). Fields were added to the pool, none to a `Live`, no slot.
- **A wound outlasts a rest** (`Pool::wounds`): two bits a row of the table, 62 rows' worth, how many **quarters** of its
  health a creature lost when it went back to rest, **rounded to the nearest and never past three** (so a creature that
  was one blow from dead wakes at a quarter, not dying). Both ways to rest keep it -- every fighter left, or a nearer
  sleeper took its slot -- through the one `Pool::rest`; it wakes with that much gone (`born`). **It does not mend while
  it sleeps**: a sleeper has no clock, and a clock a kind is bytes the pool has not got; a rule keyed to the frame number
  would heal at an arbitrary moment. A new match (a restart, a new world) is what heals them, and a kind that is slain
  needs none. Hashed only when non-zero, and `stirring()` counts it, so a pool nobody has hurt and sent to rest hashes as
  it did (no pin moved). `tests/bred_world.rs::a_wound_outlasts_a_rest`: half-killed, taken off by a nearer one waking, back
  at half; and by every fighter leaving.
- **The abilities** each reach through `Pool::hurt` (`fights.md`, "Round five"; `tests/bred_abilities.rs`). Nothing was added
  to the aim model: `aim::chain_next` takes the dozen's bodies the way it takes the critters' (its `spent` mask is a `u64`;
  the critters' bits were already past a `u32`); the rest are volumes tested against `world::balls` by the two helpers
  `World::bred_swung_at` (a swing's volume) and `bred_reached` (a column, line or slab).
  **One finding on the way**: the Bulwark's thrown shield (`shields_strike_the_quarry`) was gated on `creatures_here()`, so in a
  place with no monster no shield had ever reached a creature of any sort, bred or not (`tests/bred_abilities.rs`).
- **The Great Wood is in the world, in the same pool.** The Wood is a place of the valley map (`arena::wood`, a reach, origin
  `(0, 0)`, the clearing 400 m across 160 to 400 m south of the town's gate) and a fighter walks into it over the Needle's road
  (`tests/wood.rs::the_road_to_the_wood_can_be_walked`). **One pool serves whichever place the fighters are in**
  (`world::kinds_of(arena)`: rows `0..29` in the Underfall, `29..60` in the Wood, none anywhere else), not a second pool:
  a second would be 464 B more against a 512 B ceiling, and the place is a function of the arena, so no byte of the
  snapshot says which. Only that place's rows are candidates to wake; the creatures already up when a fighter walks out
  rest as every fighter passes `bred_far`. `World::keep_the_wood` turns the pool on and builds the Wood's 31 bodies
  (`warm_wood`, about 150 ms the first time on a thread) as **any world of the valley** is built -- it can walk into the
  Wood on any frame -- and `warm_for` does the same for a world off the wire.
- **The Wood's homes** (`homes::wood_haunt`, by the same kind of rule off the genes): **what flies or clings** keeps to the
  trees (**4**, the grove: nine metres off a trunk's surface at the foot of four of the giants round the Great Tree);
  **what burrows** to open soft ground (**6**: level ground at the clearing's flanks, 45 m or more from a trunk);
  **a grazer** to the clearing (**11**, the same, away from the trees); **the rest** spread over it (**10**, 14 m off a
  trunk or more). A six-metre lattice of the level clearing (z 236 to 440 m south, x within 170 m) was thinned by
  farthest-point sampling, a haunt at a time, so **no two homes are nearer than 14 m** (`MIN_SPACING` is 10) and the
  nearest is 85 m from the Needle's seam (`bred_near` is 45): nobody wakes at the gate. Homes are in the **valley map's
  metres**, as the Underfall's are in its own; the dormant ones are rows, with no position to shift, and the awake ones
  are in `Pool::shift`, which `World::shift` already calls (`tests/bred_wood.rs::a_live_wood_creature_is_carried_across_a_change_of_frame`,
  with `tests/valley.rs::a_change_of_frame_changes_nothing`). **No clinger was bred for the Wood**, so there are no perches
  and none were built; one bred later would sleep at the foot of a tree until somebody gives it a face.
- **The derived table is boxed** (`BUILT`: `[Option<Box<Kind>>; 60]`): sixty kinds of 33 KB laid inline are two megabytes
  of a thread's own storage, which a test thread's 2 MB stack could not build; boxed when built (never in a frame), it is
  sixty pointers. `derived_bytes()` is still the Underfall's.
- **Not done**: no clinger perches in the Wood; the Wood has no hunter fights (`bred_hunt` is the Underfall's rows, and says
  so); rows 60 and 61 of the table are place 0 but trail the Wood's, so `KINDS` (the leading run) does not count them and
  nothing wakes them; the Grasp does not anchor on a bred creature.

## Summary

- **Nothing bred is in the World.** `breed::` is not referenced by `state.rs`, `pack.rs`, `monster.rs`, `critter.rs` or
  `valley.rs`, and no spawn path reads `breed::bred::TABLE` (its readers are `breedcheck`, `generate` and the generator's
  tests). A bred creature has no `SpeciesId`, and every spawn, step, hit and draw path is keyed on one.
- **The World has two creature slots, 216 B each** (`MAX_MONSTERS` 2, `monster.rs:52`), a 32-slot critter table at 60 B
  a body (`MAX_CRITTERS` 32, `critter.rs:52`), and a pack. Both are species-table driven.
- **A bred `Actor` is 31,280 B and costs 3.5 ms to build** (plus 0.6 ms for its `Brain`). It cannot be in the snapshot,
  and it cannot be rebuilt each advance. Its derived half has to be built once per genome and cached outside the snapshot.
- **Byte budget:** 23,296 B of 26,624 B, headroom 3,328 B. A lean bred record (**est.** 120 B) fits 12 creatures with
  1,440 B to spare. A faithful one (**est.** 370 B) does not fit 12.
- **Time is not the constraint.** (Before landing, measured in isolation: 0.45 us per bred creature per advance for step and think. **Landed, in the World: +10.7 us an advance with four awake, about 2.7 us each -- about six times the isolated figure** (`tests/bred_cost.rs`; the engine lead, 12-17). Still about 3 % of the advance.) Isolated estimate for 12: ~5.4 us
  of a 347 us advance.
- **The hunter** reads only `World` (`Plan::act(&self, w: &World)`) and fights `w.monster()`, the first slot only.

---

## 1. How a creature gets into the World today

**The World's creature fields** (`crates/sim/src/state.rs`, `pub struct World` at 1731):

| Field | Line | Bytes (measured) | What |
| --- | --- | --- | --- |
| `monsters: Herd` | 1766 | 432 (2 x 216) | Hand-written creatures, one per slot. `Herd = [Option<Monster>; MAX_MONSTERS]` (`monster.rs:56`). |
| `critters: Critters` | 1776 | 1,924 | One pack's small bodies, up to 32 (`critter.rs:67`, `MAX_CRITTERS` at `critter.rs:52`). |
| `pack: Option<Pack>` | 1780 | 460 | The pack's brain (`pack.rs:146`). A pack without a body (the Gnawers) has this and no monster. |

**`Monster`** (`monster.rs:681`, 216 B measured): `species: SpeciesId`, `temper`, `pos`, `yaw`, `yaw_rate`, `speed`,
`health`, `poise`, `strain`, `breaks: [i32; MAX_BREAKABLE]`, `doing`, `brain: monster::Brain` (`monster.rs:616`),
`hit_used`, `frozen`, `stride`, `beat`, `slowed`, `rooted`, `marks`, `bleeding`, `curse`, and the rest. Everything
species-specific is read through `species.get()`. The creature's mind is `monster::Brain`, which is hand-written per
species, not the breed brain.

**`Critter`** (`critter.rs:212`, 60 B): one small body of a pack. Its fields are `pos` (12), `vel` (12), `yaw` (u16),
`health` (i16), `timer`, `clock`, `kind` (index into the pack's `CritterKind`s, `critter.rs:741`), `state`, `act`,
`flags`, `role`, `slot`, `target`, `mount`, `perch` (6), `seared` (8), `swung`, `struck_objectives`. The pack species is
one per World (`Critters.species`, `critter.rs:67`).

**Spawn: hunts and the valley.**
- `World::hunt_all` (`state.rs:2007`) takes `[Option<SpeciesId>; MAX_MONSTERS]`. For each named species it sets
  `w.monsters[slot] = Some(Monster::new(id))` (line 2025) and makes the first pack's `Pack`. Everything in the world is
  reached from a `SpeciesId`.
- `World::arrive_all` (`state.rs:2083`): a valley `Room` takes its herd from `replay::herd_of(species)`; anything else
  calls `hunt_all` with no creatures. The Underfall is not on the valley's map (`underfall/mod.rs`, top comment), so
  `valley/ranges.rs` and the valley `SpeciesId` lists do not place Underfall creatures.
- **The Underfall's creatures** (`underfall/mod.rs`). `stock` (line 200) is called from `hunt_all` when the valley is on
  and the arena is the Underfall. It sets `w.meadow` (the herds live in the Meadow, `meadow.rs`
  `Link` at line 89) and calls `brackenmaw(w)` (line 227), which builds the Brackenmaw's `Monster`, sets `DEN` and
  `LOOP` offsets, and stores it at **`w.monsters[0] = Some(m)` (line 263)**. The Lakestilt herd is not spawned by
  `stock`. It is Meadow records (`meadow.rs:210-224`, `Record` at 143) that promote to a pack near a fighter.
  `stock_whole` (line 209) is the no-Meadow test path: `pack::muster(LAKESTILTS, ...)` (`pack.rs:608`).
- The **Brackenmaw** is the only Underfall creature in a `Monster` slot. The **Lakestilts** are a pack of
  `Critter` bodies, with Meadow records outside the snapshot.

**Step.** `World::advance` (`state.rs:3316`) steps creatures first, then the pack:
- monsters: the loop at `state.rs:3712` calls `beast.step_with(...)` per slot, with a deliberately small `Quarry`
  window (no buttons).
- pack: `pack::step` at `state.rs:3755`, after the creatures, so riders are carried by a final pose.
- the species' own rules follow.

**Draw.** Hand-written creatures are drawn by `crates/game/src/beast.rs`:
- `place` (line 461) poses every part from `sim::beast::Rig` and the species' own part table. One box per part, a sphere
  at each joint. `BODIES = MAX_MONSTERS + 1 + sighted::BODIES` (line 117) = 2 + 1 + 10 = 13 pools.
- The **Brackenmaw** is drawn as an animal by `crates/game/src/brackenmaw.rs` (`draws()` at line 53; `place` at 662),
  posed by `view::brackenmaw::pose` from its snapshot.
- The **Lakestilts** are drawn by `crates/game/src/waders.rs` (skinned, posed by `view::waders::pose`).
- A pack's other small bodies are ten boxes per slot in `crates/game/src/critters.rs` (`place` at 426).

**Not found:** any spawn path that reads `breed::bred::TABLE`, any `SpeciesId` for a bred creature, any World field
holding a `breed::actor::Actor`.

## 2. How the breed system runs a creature

| Type | File:line | Size (measured) | Role |
| --- | --- | --- | --- |
| `Genome` | `breed/mod.rs:628` | 128 B | The genes. Static: the baked rows are in `bred::TABLE` (`breed/bred.rs:20`). |
| `Actor` | `breed/actor.rs:87` | **31,280 B** | The body in the world: `genome`, `posture` (132), `at`, `facing`, `act`, `kit: [Option<(MoveSpec, Motion)>; 20]` (23,840, of which `Motion` is 1,160 each), `velocity`, `caps` (12), `surface`, `in_water`, `roll`, `age`, and a `cache: Option<(Drive, Body)>` (7,016). |
| `Body` | `breed/build.rs:75` | 6,656 | The built boxes for one drive. Rebuilt when the drive changes. |
| `Brain` | `breed/brain.rs:99` | **2,392** | The mind: `glances: [Option<Glance>; 32]` (`brain.rs:100`, 36 B each, 1,152 total), `next`, `last_glance`, `rng`, `readings: [Option<Reading>; 20]`, `extent`, `last`, `rest_until`, `thrown: [u32; 20]` (`brain.rs:109`, its variety), `mind` (24), `len`, `eye`, `reach`, `home`, `returning`, `sprung`, `fury`. |
| `Drive` | `breed/drive.rs:45` | 356 | One frame of motion (lift, surge, pitch, feet, trunk, curl, arms, wings, beat). Derived each frame from the gait and move; not state. |
| `Place` | `breed/place.rs:18` | (trait) | The questions an actor asks of its floor: `floor`, `water`, `roof`, `wall`, `clear`, `room`, `light`, `slope`. `impl Place for Terrain` at `place.rs:67`. `World::terrain()` is at `state.rs:2414`. |

**Is any of it in the World snapshot?** No. `World` holds none of these types. The breed types are read only inside
`breed/` and by `keep.rs`/`appetite.rs`/`input.rs` for the trophy enum, which is not a creature.

**How it runs.** `Actor::step_in(&dyn Place)` (`actor.rs:627`) moves the body; `Brain::think(&Actor, now)` (`brain.rs:287`)
decides; `Brain::act(choice, &mut Actor)` (`brain.rs:794`) starts a move. `Actor::hit` (`actor.rs:754`) and
`hit_in` (`actor.rs:773`) build the body to test a strike. Nothing in `sim/src` outside `breed/` calls them, so a bred
creature has no live hit path today.

**Measured construction.** `Actor::new(&Genome, at, facing)` (`actor.rs:169`) takes **3.5 ms** per creature, and
`Brain::new` (`brain.rs:129`) takes **0.63 ms**. That is the posture, the kit and the `verdict::read` of every move. It
must be done once per genome, at load or bake time, and cached outside the snapshot. The Brain's `readings` are derived too.

**What a bred creature needs in the World per frame.** The static half is the genome index (a `u8` into `bred::TABLE`)
and the derived kit and posture (cached per genome). The dynamic half, with sizes **est.**:

| Field | Bytes, lean | Bytes, faithful | Why |
| --- | --- | --- | --- |
| table index | 1 | 1 | which genome |
| `at` x, z (cm, i32) | 8 | 8 | position; `y` from `Place::floor`: 2 (lean) / 4 |
| `facing` (u16) | 2 | 2 | heading |
| `velocity` x, z (i16) | 4 | 12 | last frame's travel (glanced by others) |
| `act` (kind, index, frame, bearing, distance, phase, turn) | 8 | 16 | the move in progress or the walk |
| `health` (i16), `age` (u16) | 4 | 8 | |
| brain: `target`, `rest_until`, `rng`, `last`, `flags` | 11 | 22 | the decision state |
| brain: `home` (guards only) | 0 | 12 | |
| brain: `thrown` (variety) | 20 (u8 each) | 80 (u32 each) | |
| brain: glance ring | 56 (4 x 14: pos, vel, frame) | 224 (8 x 28, i32 frame) | the reaction window; 15 frames = `HUMAN_REACTION_FRAMES` |
| **total** | **est. 120** | **est. 370** | |

The full `Actor` plus `Brain` as built is 33,672 B. Only the dynamic record of about 120 or 370 B can be in the snapshot.

## 3. The World's byte budget

Measured this run with `cargo test --release -p sim --test world_bytes -- --nocapture` (passed):

| Field | Bytes |
| --- | ---: |
| `effects` (96 slots) | 8,064 |
| `players` (8) | 5,760 |
| `ground` (128 patches) | 2,048 |
| `critters` | 1,924 |
| `lore` | 1,156 |
| `debris` | 1,008 |
| `crowd` | 768 |
| `pack` | 460 |
| `monsters` (2 x 216) | 432 |
| the other 22 fields | 1,662 |
| **World, total** (the fields sum to 23,282; the struct is 23,296) | **23,296** |

- **Cap:** `SNAPSHOT_CAP` = 26 x 1024 = **26,624 B** (`tests/budget.rs:142`, `tests/lore.rs:15`).
- **Headroom: 3,328 B.** This matches `afford.md`, §3. The status notes' 26,400 B is not this head.
- A bred record of 120 B for 12 creatures: 1,440 B, World 24,736 B, headroom 1,888 B.
- A faithful 370 B record for 12: 4,440 B. It does **not** fit (3,328 B).
- The two `Monster` slots that exist cost 432 B. Ten more would add 2,160 B: World 25,456 B, headroom 1,168 B.

## 4. How the game draws

**`crates/game/src/bred.rs`** (864 lines). What it draws:
- `anatomy_of(g, body)` (line 52) takes a genome's built body and grows it through `grown::grow` (`grown.rs:565`), which
  is the cast's own flesh and plates. `build_of` (218) reads the genes as growing knobs (feathers, beak, paw, talons,
  scythe, armour, rings). The colour is blended from the cast by `affinity` (309).
- It is **a static mesh per genome**, drawn once. Animation (`locomotion::drive` plus `build::body_driven`, line 703)
  is in a test (`bred_gait`, line 669), not in a live path.
- **Its only live callers** are `game/src/touch.rs:275` (`touched`), which the `lines()` exploration (`bred.rs:466`) and
  its tests use. `heel.rs` and `keep.rs` use `breed::locomotion`, `breed::build` and `breed::morph` for a morph at heel,
  and the morph's state is held by the game in `bag.rs` (`Morph`, 140 B), not in the World. That is the one bred body
  that is drawn live. It does not fight.
- **Trunks:** not handled. `Form.trunk` (`breed/mod.rs:491`) and `Drive.trunk` are not read by `game/`.
- **Limbless bodies:** `Stance::Limbless` (`breed/mod.rs:115`) is not matched. The stance match is `Level` and `Upright`
  only (`bred.rs:200`, `256`).
- **Fins:** `Tip::Fin` (`breed/mod.rs:274`) is not in the foot match, which covers Talon, Claw/Pad, Pad/Claw and Hoof only
  (`bred.rs:235-238`). The sim builds a fin as a blade box (`build.rs:1629`).
- Nothing was run: these are from reading the code. The game is not run here.

**Hand-written monsters** (see section 1): `game/src/beast.rs:461` from the species' part table and `sim::beast::Rig`;
`game/src/brackenmaw.rs` and `view::brackenmaw` for the animal; `game/src/waders.rs` and `view::waders` for the Lakestilts.

## 5. The hunter

**What it is.** `crates/hunt` is the scripted player, "not simulation" (`hunt/src/lib.rs`, top). Its `Plan` trait
(`lib.rs:74`) has `watch(&mut self, w: &World)`, `act(&mut self, w: &World) -> Input`, and `intent`. A plan sees **only
the World**. The reaction delay is `REACTION` = 15 frames (`lib.rs:54`).

**Pick and fight.** The hunter is keyed on `SpeciesId`:
- `plans::card(id)` (`hunt/src/plans/mod.rs:90`) returns a `Card` with the plan, the words, and which moves buck a rider.
- `play_card_in_with` (`hunt/src/lib.rs:423`) builds the world with `World::hunt_in(classes, [Some(species), None], place)`
  or `hunt_of` (`lib.rs:435-437`).
- The plan targets **`w.monster()`**, which is the first Monster slot only (`state.rs:3060`; the Brackenmaw plan reads it at
  `plans/brackenmaw.rs:145` and `166`). With two slots and one hunter, the bot sees one creature.
- The report takes `species: &'static Species` (`hunt/src/report.rs:73`, filled at `358`). It needs a `Species` to print
  per-move and per-part lines.

**What a bred creature needs for the hunter:**
1. A `Species` value (or a generalised report) so the report can name its moves and parts.
2. A `Card`, or a generic bred plan that is a `Plan`. Its input must come from the World, so the bred record must be in
   the World. The plan can read no more than a player can (it "does not read the creature's mind", `lib.rs`, top).
3. Target selection beyond `w.monster()`: a loop over the bred pool, or one hunt per creature.
4. Three fights: the slice says "at least three". Either three separate hunts (three worlds, one creature each, no
   change to `MAX_MONSTERS`), or three creatures in one world (needs a pool, section 7).

**Not found:** a bred plan, a bred `Card`, any `SpeciesId` mapping from a genome, a test hunter that fights a bred creature.

**What M3, M5 and M6 ask a fight test to show** (`docs/design/monster-design.md`):
- **M3 · One line and a number** (line 33). The creature's document has one line naming the fight and the approach it
  teaches, and the harness shows the number that makes the line true (for example, the share of hits landed from above).
  A test should print that number. Not found: any test that reads the line.
- **M5 · Size against the whole kit** (line 45, with L7, `level-design.md:71`). The creature's height and its soft
  places are set against what the five movers reach with everything they have (the reach tables in `courses.md` and
  `cargo run -p sim --bin frametable`). The numbers are written down. `sim::fightspace` already measures a reach of 25 m
  and a jump of 3.9 m (`CLAUDE.md`); a creature-level check does not exist. Not found: a test that compares a creature's
  height to those numbers.
- **M6 · Tested before it is tuned by hand** (line 50). The hunter's report (wins, fight length, what landed, the
  unanswerable count) is in the creature's document before the owner is asked to play. M2 makes the unanswerable count
  zero (line 28). The report is printed by `cargo run -p hunt --bin fight` (`hunt/src/bin/fight.rs`). M6 is a process
  rule, and no test enforces it.
- **M1** (line 19) is the gate: a creature is loadable only once a body collides, parts can be hit, a move telegraphs, it
  notices and turns, and "a fight the scripted hunter can play".

## 6. Cost per frame

**Budget.** `TICK_HZ` = 60 (`crates/sim/src/lib.rs:80`). A frame is 16.67 ms. One `advance` is 1/48 of a frame, **347 us**
(`tests/budget.rs:99-110`). A rollback burst gets a quarter of the frame, 4.17 ms (`CLAUDE.md`). A sim frame may not
allocate (`CLAUDE.md`, `tests/budget.rs`).

**Measured bred creature, one advance** (release, one run, wall clock, 600 frames x 12 creatures, a flat floor, each
creature glancing at a target 4 m away; `bench.rs`, `bodycost.rs`):

| Cost | Per creature | 12 creatures | Share of a 347 us advance |
| --- | ---: | ---: | ---: |
| `step_in` plus `think`, the sim's per-frame cost | 0.45 us (441-449 ns) | 5.4 us | 1.6 % |
| plus `body()` every frame (the game's drawing, or a hit test) | 3.05 us | 37 us | 10.5 % |
| `Actor::new` + `Brain::new`, once per genome | 4.2 ms | 50 ms, one-off | not per frame |

The body rebuild ran about 44 % of frames (3,138 builds over 7,200 creature-frames). The bench did not call `hit()`, so it
does not include a strike's hit test (`actor.rs:754`), which also builds the body.

**Rollback.** 12 creatures x 12 re-simulated frames = 65 us, inside the 4.17 ms quarter.

**The existing per-body figures** (`afford.md`, measured 2026-12-17). A critter costs 0.44 us per advance, plus a
quadratic from `pack::keep_apart` (`pack.rs:1705`): 0.014 us x N^2. A bred body in the World would not go through
`keep_apart` unless it joins a pack, so the 0.44 us figure is the right comparison. A Meadow record costs about 9 ns per
confirmed frame (`meadow.rs:466`). The view costs 2.0-2.2 us per skinned wader (`afford.md`, section 2); bred drawing has
no measurement.

**Estimate for 12 bred creatures stepping at once: est. 5-6 us per advance for the sim, plus 12-40 us if all are drawn
or hit-tested each frame.** That is under 15 % of a 347 us advance.

## 7. The smallest honest path: options

Each row is a way to get the dozen into the World. Bytes are against the 3,328 B headroom.

| Option | What it touches | Bytes (World) | Per frame | Verdict |
| --- | --- | --- | --- | --- |
| **(a)** Bred creatures in the existing `Monster` slots | `monster.rs:52` (`MAX_MONSTERS`); `state.rs:2007` (`hunt_all`) and `3712` (step); `species/mod.rs` (a `SpeciesId` per bred creature, 17 rows today); `game/beast.rs:117` (`BODIES`: 13 pools, +1 per slot); hunt plans | +216 B per slot; 12 slots = +2,160 B; World 25,456 B; headroom 1,168 B | Monster step cost **not measured** | Cheap in bytes, but it runs the species' hand-written `monster::Brain`, not the breed `Brain`. It would show bred shapes with hand-written minds. Two fights at a time. Not the smallest honest path. |
| **(b)** A new pool of bred actors in the World | A new `World` field (`bred: [Option<Slot>; N]`), hashed, and in `World::shift` (position fields must be there, `CLAUDE.md`); a step hook in `advance`, after the monsters and before the pack; a `Place` for the map (`World::terrain()`, `state.rs:2414`); a static per-genome cache of `Actor` (3.5 ms each, built once, outside the snapshot); a game pool in `game/bred.rs` or a new file; a hunt `Card` or bred plan | Lean 120 B x 12 = 1,440 B, World 24,736 B, headroom 1,888 B. Faithful 370 B x 12 = 4,440 B: **does not fit** | 0.45 us per creature sim (5.4 us for 12); +3 us per creature each frame it is drawn or hit-tested | **Smallest honest slice.** It fits, the time is cheap, and the hunter can see it through the World. It needs the lean brain (drop the glance ring to 4 entries, and the `thrown` counters to u8). |
| **(c)** Only nearby creatures are live; the rest are dormant records | A Meadow-style record outside the snapshot (`meadow.rs:143`, `Record` 32 B, `Meadow` 2,176 B, `Link` 16 B in the snapshot); promotion to the live pool when a fighter is within the near line (the Lakestilt mechanism, `meadow.rs:210-224`); demotion back to a record | Snapshot: 16 B `Link`, plus live slots: 4 live x 120 B = 480 B. Dormant: 12-26 records x 32 B outside the snapshot | Dormant: ~9 ns per record per confirmed frame; live: 0.45 us each | Fits the teeming goal and the existing machinery. More work than (b): a new record type for a bred genome, and a promotion rule. Right for the whole Underfall (26 creatures or more), not for the first slice. |
| **(d)** Game-side only, like the bag's morphs | `game/` only (`bag.rs`, `heel.rs` pattern) | 0 | Drawing only | Draws the dozen with no fight. Satisfies "the game draws their bodies" and nothing else. Not a path to the hunter. |

**Recommendation for the first slice (a judgement, not a measurement):** option (b), with 12 slots of the lean record
(est. 120 B), a per-genome `Actor` cache built once at load, and three separate hunts for the three-fights check. Option
(c) is the way to the full Underfall once the first slice works. Option (a) is the cheapest in bytes and does not run
bred behaviour.

**Open questions for the builder:**
- The lean record's brain loses memory (glance ring and `thrown` counters). Does the breed brain still choose the same
  moves with a 4-entry ring? `breed::brain` tests should decide this, not the estimate above.
- Is `Actor::new` (3.5 ms) fast enough in a test to build 12 per fight? A bake-time table is the safe answer.
- Where does the drive come from for a bred creature's body on the map? Only `Place::floor` is read today
  (`place.rs:67`), so `Terrain::relief_at` is the floor for an actor on the Underfall (`World::terrain()`).
- The hit path (`Actor::hit`) has no caller in `sim/src` yet, so it is new work.

## 8. Not found

- Any spawn of a bred creature in `World` or in any arena (`underfall/mod.rs` has `ARENA.creature: None` and
  `hunt: None`).
- Any `SpeciesId` for a bred creature.
- Any live call to `Actor::hit` or `hit_in` in `sim/src` outside `breed/`.
- Any game draw of a bred creature that poses it from a `Drive` in a live path (the `bred_gait` pose is a test).
- Any hunter plan or report for a bred creature.
- A test that enforces M3, M5 or M6 for a creature.
- Trunk, limbless or fin handling in `game/src/bred.rs`.

## Follow-up owed (the engine lead, 12-17, not blocking) -- done 12-17

A World taken in by another path -- net `take_world`/`DropIn`, a replay, a group restart -- built each kind inside its first awake frame (about 4 ms, allocating), because only stocking the Underfall called `breed::world::warm()`. **Now every way a World is taken in warms**: `breed::world::warm_for(&world)` (free when warm) is called from `net::raw::read_world` (every world off the wire: `carry_from`, `world_from`), `net::drop_in::DropIn::start` (a newcomer let in, a lineup change), `net::ggrs_glue` on a load of a saved cell, and `net::group::Session::take_merged` and the merged world of a hand-over. A replay (`sim::replay::Start::world`) and a game's restart go through `World::arrive`, which stocks. `net/tests/bred_warm.rs` starts a fresh thread (nothing built) and takes a world off the wire.

## Struck, it knows it (2026-12-23)

A blow took health and could make a creature flinch, and told its brain nothing: 22 of the 64 baked
kinds (17 of the Underfall's 33) stood at home and were beaten by a fighter standing still beside
them, because nothing they sense by had found them or because a rule let them be (nobody carries a
lamp; a scavenger keeps out of fights; nobody is under the perch). Now `Lean::strike`, from
`Pool::hurt`, sets two spare bits of the brain's flags, no byte more:

- **struck**: its next glance finds the nearest fighter, whatever its senses would have missed. It
  still takes a reaction to act on it. (The nearest, not the one who struck: with two fighters a shot
  from afar is laid on whoever is closer.)
- **roused**, until it loses them or gives the chase up: a lamp-lover forgets the lamp, a scavenger
  with no fear in it turns and fights, prey and the timid go and keep twice as far off, an ambusher
  springs, a clinger lets go, and one that had given up a chase is no longer deaf to you.

`tests/struck.rs`: all 52 kinds that fight strike back, all 12 that fear leave. A fighter who
strikes nobody meets them as before.

## A sleeper is drawn, and nobody sees one put back (2026-12-23)

A creature that was not one of the four awake was not drawn at all, so every wake was an animal appearing 45 m off, and
every rest one vanishing or snapping home. What replaces that, and replaces "facing the fighter" and "every fighter
beyond `bred_far` puts it back" above:

- **A resting creature is a body** (`Pool::resting`, `Pool::body_of`): its row of the table, stood at its home and looking
  toward the way in (`homes::WAY_IN`), settled to its depth or its perch, with its wounds. A function of the table, the pool and the ground:
  no byte of the snapshot. The game, the swarms (`view::wild::mites`), the testers' picture and the play tool draw and
  list it as they do an awake one, out to `world::SEEN_FROM` (600 m: past the length of the Underfall, and in the
  valley's fog). The Wood's are drawn from the rest of the valley too (`world::drawn_in`).
- **A wake changes nothing to see**: it wakes as it lay, and its own brain turns it.
- **It is put back only unseen** (`Pool::may_rest`): standing as its resting body stands, or with neither it nor its home
  on anybody's screen (`aim::on_screen`, opened by the body's width). Wanted back and seen, it keeps its slot and, with
  nobody to fight, walks home and lies as it lay (`Brain::lie_down`).
- **The slots stay four.** A newcomer takes the slot of the farthest awake one that may go; with none, it stays the
  resting body it is until one may. A carcass in sight goes last of all, but goes: the dead never keep a sleeper asleep.

`tests/no_pops.rs` walks the three ways and the Wood looking ahead, to both sides and back, and counts every body that
appears, vanishes or jumps on the screen: none.

## Knots (2026-12-28)

The owner: "like there's a monster every couple of meters ... but no species clusters." The ecology placed each of
the Underfall's 33 kinds alone, so the median kind's nearest neighbour was 23 m off and it was a different kind
(picture: [clusters-before-after.png](clusters-before-after.png), left). `homes::KNOTS` now names **six groups of kin**
and `homes::KNOT_HOMES` the 17 homes that moved (`home()` reads `SETTLED`, then `KNOT_HOMES`, then the bake):

- **How kin was chosen:** the generator's cell (`bred::TABLE[k].cell`: band, feeding, mode), so a group is one role in
  the web. **A walker will not see a family**: body plans differ inside every group (legs, head, tail), and
  `look::brood::coats` spreads body colour so that kinds living near each other are *far apart* on screen. It reads
  the homes, so moving them changed which kind has which colour. A swarm kind is the middle of its group: the mites
  (0 with 12), the west hunters (19 with 27, 13, 17), the lake (5 with 15, 4), the scavengers (8 with 6, 18, 10, 16);
  and the east grazers (23, 9, 29) and east giants (14 with 28; 14 keeps its baked den, `tests/chase_ends.rs`).
- **Spans** (largest distance inside a group): 16, 29, 48, 16, 25, 17 m. Circles are drawn only for the three of
  about 15 m. Numbers (`tests/bred_world.rs::kin_lie_together_with_open_ground_between`): median nearest
  group-mate 12 m; nearest group middles 70 to 193 m, none under 70.
- **Lone, not knots:** the islands' four (20, 7, 21, 25: `SETTLED` lairs, 55 m across), the west giants (24, 31, 32:
  huge dens kept 45 m apart by `HUGE_APART` and 30 m off every way), the teacher (30, met alone within 30 m:
  `tests/teacher.rs`), lairs 1 and 22, the clingers 2 and 3 (a perch is found by the `WALL` point), 11 and 26.
- Homes are snapped to ground the bake itself offers (dry or wet by haunt, level, roofless, outside the wreck's 50 m
  and the teacher's 30 m); `MIN_SPACING` 10 holds. 26, the hurler, is on a flat 7 m square and open ground
  (`tests/stone.rs` stages its blows there; `tests/budget.rs` times a crowded home, and rock on every side made it dear).
- Tests moved with it: `tests/bred_world.rs` stands between two knots (-60, 180) and takes 12 as the mites' neighbour
  (so does `crates/play/tests/mites_on_a_kill.rs`, a neighbour that follows a moved home); `tests/carcasses.rs` kills
  four, not nine (no home has ten in reach now); `tests/ecology.rs` reads `KNOT_HOMES` as hand-set. Placement only.
