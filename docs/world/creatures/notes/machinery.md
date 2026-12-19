# Creature machinery today: how one is made, what it costs, what it can and cannot do

Researcher's notes for the creature lead, 2026-12-06. Read-only research; no repo
code was changed. Sizes in section 2 I measured with a scratch crate outside the
repo (`size_of` on the real types). The cargo toolchain tried to self-update on
first use, so no repo test or hunt was run by me.

## 1. How a creature is made today (a checklist)

Two kinds. A **body creature** is a skeleton with parts (a `Monster`). A **pack
creature** is many small boxes and no skeleton (a `Critter` each, plus one pack
brain). A body creature may also own a pack (`docs/design/critters.md:1-24`).

Body creature, in order (recipe: `docs/design/species.md:143-215`):

1. **The table**, `crates/sim/src/species/<name>/mod.rs` (570-870 lines for the
   existing ones). Bones, mirror/neck/follows, parts with flags (`mountable`,
   `solid`, `breakable`, `weak`, `vuln`), legs, moves (`MoveDecl`), clips/stock,
   its own knobs (`species_knobs!`), `FightDecl` (hazards, perception filter,
   hearing, collision, hooks, lore layout). `Species` is `species/mod.rs:802`,
   `FightDecl` is `species/mod.rs:362`. Copy the Ridgeback's file. The Warden
   (id 13, 231 lines) is the cheap precedent: it reads the Ridgeback's skeleton,
   parts and baked poses and differs only in tuning (`species/warden/mod.rs:1-25`).
2. **Registry, sim**: `pub mod` plus an arm in `lookup` (`species/mod.rs:133`), a
   `SpeciesId` constant (`species/mod.rs:89-109`) and **`COUNT`, now 14, raised by
   hand** (`species/mod.rs:130`). Ids `GNAWERS..SIEGESHELL` were pre-reserved; new
   species need new ids and a bumped `COUNT`, so parallel branches edit the same
   lines. `SpeciesId` is one byte in the snapshot.
3. **Generated files**: `tuned.rs` (empty `KNOBS` array to start) and `baked.rs`
   (pose table; all rest pose to start). Then `cargo run -p sim --bin bake_tuning`,
   and `bake_tuning -- --set <id>=<value>` (`species.md:152-186`, `critters.md:207-218`).
   A new species starts with hide 0 and moves at zero frames, so it cannot be hurt
   and never attacks until tuned (`species.md:171-178`). Every magnitude must be an
   Oven knob (`CLAUDE.md`, `tests/knobs.rs`).
4. **Animation**: `crates/anim/src/beast/<name>/` with an `Authored` impl and
   recipes, registry arm in `crates/anim/src/beast/mod.rs`, then `cargo run -p anim
   --bin bake_beast -- --species <name>` (`species.md:179-186`). 9 folders exist,
   700-1,000 lines each. **Hand-authored per species; no generic fallback** (an
   unbaked species reads as the rest pose, `species.md:160-170`).
5. **Measure**: `cargo run -p sim --bin beastcheck -- --species <name>` (surfaces
   against every class's hop; M5).
6. **Hunter plan**: `crates/hunt/src/plans/<name>.rs` (`Plan` plus `Card`; the
   existing ones are 1,000-1,640 lines, `hunt/src/plans/mod.rs:46-114`), registry
   arm there, then `cargo run -p hunt --bin fight -- --species <name>`. Required by
   M1 and M6 (`monster-design.md`). The report's pack lines, windows and
   "unanswerable" count come free.
7. **Look**: `crates/game/src/species/<name>.rs` (a `Look`; 44-84 lines) plus its
   arm in `game/src/species/mod.rs`.
8. **Arena / place**: `crates/sim/src/arena/<name>.rs` naming the species, two
   registry lines, a sky line in `crates/look/src/skies.rs`, optional dressing
   (`arenas.md:247-290`). In the valley it also needs a `valley::Kind::Room(species)`
   or a `Range` (`valley.rs:218-227`, `valley/ranges.rs:50`).
9. **Sound**: nothing per species. `crates/sound/src/cue.rs:334-400` reads every
   creature generically: a growl as long as the startup (sized by head height), a
   whoosh weighted by move damage, a strike by hide or plate. There is no idle
   call and no per-species patch; a species voice is new work in `crates/sound`.
10. **Tempers come free** (`temper.rs`) if the species reads its knobs through the
    creature (`species.md:197-213`).
11. **Checks that cover every registered species with no edit**: `tests/species.rs`
    (well formed, stands, moves, can be hurt; loops `species::all()`), `tests/lore.rs`,
    `tests/oven.rs`. Plus `tests/budget.rs` scenarios if the fight is heavier than
    the range, and a creature document with the one-line fight (M3) and the hunter
    report pasted in (M6).

Pack creature (no skeleton), `critters.md:283-338`: `Species::pack_only(..)`
(`species/mod.rs:872`), `CritterKind`s, a `PackDecl` (`pack.rs:323`), a `PackMind`
(every method defaulted), one `CritterPaint` per kind in the look, a hunter plan.
No anim, no `baked.rs`. The dev pack `gnats` is 85 lines of table, a 148-line plan,
a 44-line look; Gnawers 1,842 lines of sim, Hornback 3,627 (line counts by me).

Optional seams for a creature that differs (`species.md:215-330`): `appetite`,
`prowl_to`, `commit`, `hide`, `struck`, `landed`, `marks`, `presence`, `clip`,
`hearing`, `pace`/`glance`, `repose`, `guard`, `sight`, and the per-tick `frame`
hook. If a new creature must touch `monster.rs`, `beast.rs`, `state.rs`, `oven.rs`,
the rig was not data yet; the fix goes in shared code (`species.md:228-232`).

## 2. Hard limits today

| Limit | Value | Where |
| --- | --- | --- |
| Full creatures in a world | **2** (`MAX_MONSTERS`) | `monster.rs:52` |
| Small bodies (critters) | **32** (`MAX_CRITTERS`). `critters.md:12-22` still says ten; stale | `critter.rs:52` |
| Pack brains | **1** (`World::pack: Option<Pack>`): "one pack per fight" | `state.rs:1760-1766`; `critters.md:361` |
| Hunts | **1** per world; two hunting groups never merge | `group.rs:18-19` |
| Snapshot cap | **26 KiB = 26,624 B** | `sim/tests/budget.rs:82` |
| `World` today (measured) | **26,192 B: 432 B spare** (plan says "about 0.5 KiB") | scratch `size_of` |
| Fighters | 8 | `state.rs:48` |
| Bones / parts / breakable parts / moves | 40 / 48 / 12 / 16 | `beast.rs:47-55`, `species/mod.rs:198` |
| Species | `COUNT = 14`, id is a u8; knob store 640 per species | `species/mod.rs:130`, `oven.rs:2145` |
| Pack memory for a species | 13 words `memo`, plus a u32 per fighter `per` | `pack.rs:113`, `:186` |
| Lore (a hunt's species state) | 72 cells x 16 B (`40 + 8*(8-4)`), 1,156 B; hazards up to 16 | `lore.rs:50-53`, `hazard.rs:53` |
| Floor signs | 24 | `sign.rs:21` |
| Arena solids (a fight on its own) | 64; the valley has no cap | `arena/mod.rs:261` |
| Sleeping bodies drawn at once | 10 bodies, 3 packs | `game/src/sighted.rs:18-20` |
| Rollback window | 12 frames | `net/src/lib.rs:86` |

**Snapshot cost, measured** (`size_of`):
- one `Monster` slot **216 B**; one `Critter` **60 B** (docs say 48, it has grown);
  `Critters` (32 slots) 1,924 B; `Pack` brain **460 B**; `Lore` 1,156 B; a `Player`
  720 B (x8); the effect pool is 128 x 88 B (`effects.rs:58`).
- A **species** costs **0 snapshot bytes**: its table is static and a species id is
  one byte on the body. It costs only what it keeps in `Monster::own` (4 x i32,
  `monster.rs:764`), the pack `memo`, or lore cells, all already allocated. So the
  snapshot limit bites on how many bodies are alive, not how many species exist.
  One more creature slot is +216 B, ten more critter slots +600 B; 432 B spare
  covers one more monster slot and not much else.

**Frame budgets** (tests named in `CLAUDE.md`):
- `advance`: 1/48 of a 16.67 ms frame, about 347 us (`sim/tests/budget.rs:50`), at
  60 Hz (`lib.rs:74`). The file says measured worst case is about 50 us.
- Rollback burst 1/4 frame (`net/tests/budget.rs:40`); one frame of view 1/8
  (`view/tests/budget.rs:44`). Timing budgets sit 5-40x above measured cost; the
  **no-allocation check and the snapshot cap are the hard ones** (`CLAUDE.md`).
- A full ten-critter pack cost about what the Ridgeback does, 15-63 us
  (`critters.md:137-141`). The pack's separation loop is all pairs over
  `MAX_CRITTERS` (`pack.rs:1708-1712`): about 496 pairs at 32 against 45 at ten.
  I did not measure it.

**Far bodies already cost nothing in the snapshot.** The valley's sleeping
creatures are a pure function of the frame number (`valley/sight.rs:1-20`;
`wander` `:151`, `roam` `:189`, `stand` `:237`), drawn by the renderer each frame
(`game/src/sighted.rs`). Only the live hunt is in the world. Its limits: one herd
per range along a seeded loop (turn, walk, graze; `LEG` 1,200 frames, `:38`); no
time of day, food, drink, shade or other animals; keyed to a place (`sight::base`
needs `Kind::Room`, `:78`). `crowd.rs` and `group.rs` are about **players** (far
fighters as aggregates; merging worlds), not creatures; they are only a model for
a far tier.

## 3. Moods and states today, and how far C1, C3, C5, C7 reach

What exists:
- **The brain** (`monster.rs:616`, `Brain`): a glance (position and velocity every
  few frames), a lead, move scoring (range, arc, rider, variety, "wounded commit
  harder", cooldowns, a seeded weighted draw; `monsters.md:710-780`). `Doing` is
  the action state: Prowl, Startup, Active, Recovery, Flinch, Stumble, Toppled,
  Dead, Climb (`monster.rs:262-308`). **A `Monster` has no mood field.**
- **Strain and desperation**: thresholds fall with health (`monster.rs:833`,
  `:1982-1989`). The only generic "hurt changes the fight".
- **Grace**: attacks held off until woken (`monster.rs:670`; wake in
  `valley/open.rs:344-372`).
- **Valley temperament** per range: `Hunting`, `Territorial{ring}`, `Peaceful`,
  `Skittish` (`valley/ranges.rs:35-46`). Peaceful grazes and fights if hurt;
  skittish runs to the far side (`valley/open.rs:395-402`). Per range, not per
  animal, and woken only by fighters.
- **Pack mood**, one byte: `CALM, HUNTING, SCATTERED, ROUTED, BROKEN`
  (`pack.rs:94-104`), with morale, rout and regroup knobs. The only real mood
  machine, and it is for critters.
- **Species-owned moods through hooks**: the Hornback herd's five states
  (`species/hornback/mind.rs:112-122`), the Broodmother's ENRAGED bit
  (`broodmother/fight.rs:106-143`), Sandmaw hunger and deafness through `hearing`
  (`species.md:251`), `pace`/`glance` from own state.
- **Temper** (`temper.rs:1-60`): four levels of **difficulty only**, a per-hunt
  byte of shares on glance, lead, decisiveness, despair. Not a mood.
- **Perception** (`perception.rs`): per-species filter (sight cone, blind arc, line
  of sight, over cover, feel radius) plus hearing from a noise ring. Fighters only.

| Standard | Verdict | Evidence |
| --- | --- | --- |
| **C1 a daily life** | **Not at all for a live body; partly for a far one.** No time of day, hunger, drink spot or shade anywhere. A far herd does a seeded wander-and-graze loop (`sight.rs:151-235`); a live creature that is not hunting only prowls or holds (`prowl_to` hook, `species.md:~230`). A life must be built as a frame-number function (far) plus a species `frame` hook (near). | `sight.rs`, `monster.rs:262` |
| **C3 moods that change the fight** | **Partly.** Mechanism per species (hooks, `Monster::own`, pack memo, lore cells). No shared mood type; nothing drives a mood except fighters and hits. "Wounded goes home" is only roam's give-up and walk-home (`valley/roam.rs:20-35`). | `hornback/mind.rs:112`, `pack.rs:94` |
| **C5 parts that break** | **Supported in the fight, not beyond it.** Up to 12 breakable parts with own health; a break stumbles, changes turn, sag and gait via legs, and `struck`/`hide` let a species add effects (`beast.rs:55`, `species.md:42-47`, `:336-340`). A `Monster` is rebuilt per hunt (`Monster::new`, `monster.rs:767`); no wound persists into a later life. | `beast.rs:55` |
| **C7 ages** | **Not at all as a variable.** Size is a species knob (`species/common.rs:161`), not per animal; two of one species are the same size; no age field on `Monster` or `Critter`. Routes: a young one is a separate species, or a critter kind (own health, size, moves), which is how the waders are planned (`docs/world/status/creatures.md`). | `common.rs:161`, `monster.rs:681-765` |

C4 signs: floor signs are telegraph shapes for a fight (`sign.rs`), not tracks or
smells; there is no scent or track system.

## 4. Without a fight; on each other; reactions; "the hunt"

- **A creature can exist without a fight only asleep or held.** Far: yes, fully
  (`sight.rs`). Near: a body is in the world only inside a hunt. A `Peaceful` or
  `Skittish` range holds its creature with grace raised and `pack.mood = CALM`
  (`valley/open.rs:358-397`); the intent "a herd of peaceful Ridgebacks" is in
  `ranges.rs:1-9`. So a watched, living animal has **no simulated life behind it
  today**: the far loop is a seeded walk, the near one stands there.
- **Creatures do not act on each other.** The brain is handed `Quarry`, fighters
  only (`monster.rs:555-570`, built `state.rs:3605-3615`); critters see only
  `pack::Seen` of fighters (`pack.rs:118-125`). The engine lead said the same
  (`docs/world/status/creatures.md`). Footholds that exist: (a) `decoy_for` swaps a
  fighter's `Quarry` for a thrall or heart effect, so a creature can be sent at a
  point that is not a fighter (`state.rs:16882-16915`); (b) pack ownership
  (`Pack::owner`, `pack.rs:154`) and `pack::spawn` into freed critter slots
  (`critters.md:127-135`); (c) floor hazards hurt critters and creatures by
  position (`hazards.md` section 2, `critters.md:373-378`); (d) lobbed moves land
  on a chosen point (`MoveDecl::lobbed`, `commit`). A hunter taking prey is
  feasible as a scripted move aimed at a chosen critter using `pack::hurt`
  (`pack.rs:793`) and rout; real prey/predator targeting needs engine work.
- **Critters reacting to a creature (go dark, flee): not today.** Pack fright comes
  from deaths in its own ranks and from fighters (`pack.rs:700-730`, `Alarm`,
  `Seen`); nothing reads `monsters[]` as a threat. A species can do it itself in
  `PackMind::frame`/`steer`, which is handed the herd to read its owner by
  (`critters.md:140-165`). Cheapest path: the small life is **owned by the hunter**
  (`Pack::owner`) and its mood is set from that owner. Two packs at once (lights
  plus waders) is blocked by the single `World::pack`; the engine lead is deciding.
- **"The hunt" machinery** is `pack.rs` (1,751 lines): one glance for the pack, a
  rear-biased ring of places round a fighter, tokens limiting how many attack at
  once, staggered thinking, an optional leader, morale (scatter, rout, regroup,
  break), spawning into freed slots, `Alarm`, `Grace`, a den (`critters.md:93-139`).
  It is built to **surround a fighter**, not stalk prey. A pack hunting a
  non-fighter is not supported.
- **One live hunt**: `World::hunted()` lists up to two species (`state.rs:2358`);
  ranges are spaced so a party meets one (`ranges.rs:30-31`). A hunt can follow a
  fighter out of its range and gives up later (`valley/roam.rs:1-35`).

## 5. How long past creatures took (git)

The checkout is shallow (`git rev-parse --is-shallow-repository` is true); the
earliest commit is 2026-10-19. **Per-creature commit counts and first-to-whole
dates for the original ten cannot be recovered from git.** The docs record:

- **Ridgeback** (`docs/design/monsters.md:2-9`): proposed 09-11, built 09-12,
  rebuilt 09-13, hardened 09-23, sharpened and scripted hunts 09-25, made a data
  species 10-01. About **two weeks** to a fight that held, "eight play reports, four
  rebuilds" (`bestiary.md:6-8`), the first one, finding the machinery as it went.
- **The ten others** (headers of `docs/design/creatures/*.md`): every one proposed
  09-30, built 10-01. The plan said "a few hours of AI time" each
  (`bestiary.md:324`). They were built in parallel on shared machinery P1-P8, one
  new idea each (`bestiary.md:322-347`). "Built" meant a registered table, bakes, a
  hunter plan, a report, not good: `plans/polish-fights.md` (started 10-01, done)
  fixed contract breaches creature by creature, and `bestiary.md:443+` lists what
  each had left open.
- **Sculpted bodies** (optional art): Ridgeback grown and formed 10-23 (`095bf47`
  15:38 to `ca5cb3f` 23:22, 3 commits); Galewing and Mantis `b8cbc9a` 10-24. Only 3
  of 11 have a `.glb` (`game/src/grown.rs:181-185`).
- **The Warden** (a borrowed body, a place and a climb): prototype 10-29, replanned
  11-02, built 11-03 (`5345d62`), walls 11-04 (`opening.md:2-5`). About **6 days**,
  mostly the place.
- Nothing here times the plan's page, life, fight sequence. The one clean number:
  machinery-complete species on a ready rig were "built" in a day each by parallel
  workers and good in weeks. The line's own clock is
  `docs/world/creatures/notes/line-timing.md` (table empty).

## 6. Rendering: hand-built model or procedural?

- **No creature needs a hand-built model.** The default draws any species from its
  table: a box per part placed by the sim's rig, a sphere at each joint
  (`game/src/beast.rs:1-25`). On top, a **grown body** is built from the same table:
  smooth union of parts, surface-netted, skinned to the bones, painted by rule
  (`game/src/grown.rs:1-30`), with armour, horns, feathers, beak, chitin and claws
  worked out by rule (`carapace.rs`, `horns.rs`, `anatomy.rs`). `--box-creatures`
  falls back to boxes (`grown.rs:187-190`).
- **Bred bodies are already drawn this way with no authored art**
  (`game/src/bred.rs:1-25`): genome to bones, parts, legs and moves
  (`sim::breed::build::Body`, `breed/build.rs:71-94`), then the growing.
- **Hand art is optional polish**: `MODELLED` has 3 entries (Ridgeback, Galewing,
  Mantis) (`grown.rs:181-185`). The `art/<x>/build.py` pipeline is for the
  **classes**, not the creatures (`CLAUDE.md`).
- **Packs are drawn as boxes sized from `Critter::body`** (body, head, four legs,
  tail, eyes) with stock poses (crouch, scuttle, leap, rear, maul, dig, climb) and
  one paint per kind (`critters.md:245-262`); a silhouette is added in the species'
  look. No anim.
- **Motion is the hand-authored cost**: a body creature needs baked clips from
  `crates/anim/src/beast/<name>/`. `sim::breed` can supply a skeleton, a gait and a
  move set from a description, and `tests/strides.rs` checks every body moves
  plausibly, but **a `Body` is not a registered `Species`** (`breed/mod.rs:59`:
  "Nothing here touches the `World` yet"), and clips are not generated. Turning a
  bred body into a runnable species is manual.
- A new material type needs a pipeline warm-up (`game::warm`, `tests/warm.rs`);
  reusing existing paint avoids that.

## 7. Ten lines for planning

1. A body creature touches about 10 files in 5 crates: sim table 570-870 lines, hunter plan 1,000-1,640, animation 700-1,000; a pack creature skips skeleton and anim (85-1,800 lines).
2. Limits: 2 bodies, 32 critters, 1 pack brain, 1 hunt; `World` is 26,192 B against a 26,624 B cap, so 432 B spare. A species costs 0 snapshot bytes; live bodies do (Monster 216, Critter 60, Pack 460).
3. Far creatures are already free: `valley/sight.rs` computes a seeded herd wander from the frame number and draws 10 bodies and 3 packs, but has no food, time or shade and is tied to a place.
4. No creature has a mood, a day, an age or a relation; only pack mood (5 states) exists, and species hooks (Hornback herd states, Broodmother enrage) fake the rest per creature.
5. Creatures target fighters only; creature-on-creature and critters fleeing a creature do not exist. Footholds: `decoy_for`, `Pack::owner`, `pack::spawn`, lobbed moves, hazards.
6. Two critter herds at once (lights and waders) is blocked by the single `World::pack`.
7. Ages: young as a separate species or a critter kind; size is per species (`Common::Scale`).
8. Registry edits (`SpeciesId`, `COUNT = 14`, four registries) are shared and will conflict across 60 species; pre-reserve ids and ask the engine lead.
9. No hand model needed: boxes or grown bodies draw from the table, bred bodies too; clips are the hand work, and `breed::Body` is not yet a runnable species.
10. Git is shallow (from 10-19). Ridgeback took about 2 weeks to good; the ten were "built" in a day on ready machinery, then a polish pass; nothing times page, life, fight.
