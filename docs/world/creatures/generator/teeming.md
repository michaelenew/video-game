# Teeming: how many animals a place can show, and what it costs

2026-12-17. Read-only research. No code under `crates/` changed; no commit. Scratch measurements live in
`/tmp/claude-0/s/135256672461/scratchpad/teem/` (`src/main.rs` timings, `walk.py`, `walk2.py`, `combo.py` walk models).
**M** = measured on this box (release, scratch crate linking `sim`). **E** = estimated from the cited doc or by
arithmetic. Units: sim and view are per frame, microseconds; the frame budget is 348 us for the sim advance and
2,083 us for the view (CLAUDE.md, `afford.md`).

## Headline numbers

- **A swarm is the cheap way to teem.** One live slot holds up to **255** animals (`MAX_SWARM`). Placing all 255 costs
  **13.7 us** (open ground) to **16.7 us** (behind a wall), M. Drawing them as far shapes adds about 18 us (E). About
  **35 us** of view for 255 animals, out of 2,083 us.
- **The Underfall already has 30 Lakestilts on the map,** in three herds of 10 (7 adults, 3 young). They are asleep as
  32-byte Meadow records, outside the snapshot. Ten are live at once; the other 20 are drawn as far sightings. **So
  the critters already sleep and wake, and 30 are visible at once from the Lip.**
- **Waking four bred creatures per stop:** with the engine's own 150 m wake line, one player on a 1 km walk across the
  designed 1100 x 1060 m place meets about **3.3 distinct** bred creatures out of 14 (E, Monte Carlo). With no
  radius at all, about **8.8**. Every swap is a record copy plus a cache index, E under 1 us. The one expensive step is
  a cold build (**1.5 ms** M, plus about 0.6 ms of Brain E), and that must happen at load, never on a wake.
- **Nothing ambient is drawn.** No birds, motes, fish or flocks are drawn without the sim. The only bird is a colour
  function with no caller.

## The table

| tool | visible animals at once | World bytes | sim us/frame | view us/frame | what the player sees |
| --- | --- | --- | --- | --- | --- |
| **1. Swarm**, one live slot, 255 members | **255** (M: `fill` 255 gives 255 points) | **24 B** (M, `size_of SwarmRecord`) | **~0.5** (E, afford.md) for the record; `fill` is not called by sim yet | **~35** = `fill` 13.7 (open) to 16.7 (walled) M, plus 255 far shapes at 0.07 = 18 (E) | a cloud or shoal that turns as one and parts round walls; one hitbox, no member can be hit alone |
| swarm of 60 | 60 | 24 B | ~0.5 (E) | ~7 (`fill` 60 at 54 ns each M, plus 60 x 0.07 E) | a small cloud |
| **2. Existing Lakestilt critters**, Underfall today | **30** (10 skinned near + 20 far shapes) | **1,924 B** for 32 slots (M, the table, whether used or not) + 16 B `Link` | **~6.6** (near 10 bodies, E from `0.44N + 0.014N^2`; Meadow keep 0.6 M) | **~23**: 10 skinned at 2.1 M = 21, 20 far at 0.07 M = 1.4; skinned draw and the fixed 32x4 `place` pass unmeasured | a herd on the water, walking and drinking; the near one is hit-testable |
| the 32 critter slots, capacity | 32 of one pack | 1,924 B (M) | 0.44 us per body + 0.014 N^2 (M, `afford.md`) | 2.1 per skinned body (M) | a pack of 32; no species' muster reaches it yet (Lakestilts 10, Gnawers 7, Gnats 7) |
| **3. Bred, four live slots, rotating** | **4** at most; **0.7** on average per stop at 150 m on a 1 km walk (E) | **512 B** for four (budget; a lean record is 120 B E, so the budget fits) | **1.8** (0.45 us per body per advance, M in `into-the-world.md`) | **8.4** if skinned (2.1 M per body); bred draw is a static mesh per genome today, so E at most this | the four nearest creatures wake as you come near them and sleep as you leave |
| bred wake, one swap | 1 | copy of the record, E 120 B | E under 1 (index into the cache) | 0 | nothing; a creature appears where it was |
| bred cold build | n/a | 31,280 B per Actor, **outside** the snapshot (M) | **1,540** M (`Actor::new`) + 630 E (`Brain::new`) | n/a | a hitch of about 2 ms if done on a wake; so do it at load |
| **4. Ambient life, purely visual** | **0** | 0 | 0 | 0 | nothing; the place is still between the fighter and the herds |

*Bytes for the table's bred slots are the engine lead's 512 B ceiling; a live swarm slot that stores only its
`SwarmRecord` is 24 B (M). Storing the full bred record instead is 120 B lean (E, `into-the-world.md`).*

## 1. Swarms

**What it is.** `crates/sim/src/breed/swarm.rs`: `SwarmRecord` is 24 B (M): a middle `at`, `heading`, `spread`,
`count` up to 255 (`mind::MAX_SWARM`). `member(i, frame, parting)` is a point of a golden-angle spiral, wandered on its
own clock, and held in what its sector leaves open. `fill(frame, place, out)` writes every member into a caller's slice:
no allocation.

**Measured** (`teem/src/main.rs`, release, M):

| members | open ground, ns per call | per member | behind a wall at x = 3 m, ns per call |
| ---: | ---: | ---: | ---: |
| 1 | 147 | 147 | 177 |
| 16 | 1,134 | 71 | 926 |
| 64 | 3,221 | 50 | 3,373 |
| 255 | **13,655** | 54 | **16,738** |

`parting` alone is 170 ns open and 206 ns walled. `member()` for 255, with the parting given, is 17.3 us (68 ns each).
The sector work is 16 lines per swarm, so the cost is the members, not the walls.

**Answers.** One live slot shows **255** animals; a swarm of 60 shows 60. Placing 255 costs 13.7 to 16.7 us (M).
Drawing them is the renderer's: 0.07 us each as far shapes (M, the far-herd shape in `afford.md`), so about 18 us, plus
the placement. The GPU cost of 255 instanced shapes is not measured here.

**Not yet wired.** The record is not in the snapshot and no code calls `fill`. The doc comment says so
(`swarm.rs`, module comment). Wiring it is the job that makes these numbers real.

## 2. The existing critters

**What exists.** `crates/sim/src/critter.rs`: `MAX_CRITTERS` 32 (M: the table is 1,924 B, `world_bytes`). One pack
per World. The Underfall's herds are `Herd` records in `meadow.rs` (`UNDERFALL`, three herds at (0,125), (-243,545),
(160,700) m), each muster (`species/lakestilts/mod.rs:102`) `(ADULT, 7), (YOUNG, 3)`: **10 per herd, 30 in all**.

**Count today:** 30 Lakestilts on the Underfall, in three herds, **M** from the table. Asleep in the Meadow:
20 when one herd is in, 30 when none is.

**Do they sleep and wake?** **Yes, already.** `meadow.rs` keeps a `Record` (32 B, outside the snapshot) per animal in
tiers `MID`, `PROMOTING`, `NEAR`, `DEMOTING`. A herd is promoted **whole** when one fighter comes within
`meadow_near_cm` = **150 m** (tuned, M: `tuned.rs:861`), and demoted only when every fighter is past
`meadow_far_cm` = **210 m** and it has rested 180 frames (about 3 s, `tuned.rs:862-863`). Promotion and demotion are
delayed 14 frames (`LAG`) so a rollback never sees them. Sleeping herds are drawn as sightings (`game/src/sighted.rs`,
`far_waders.rs`), up to 3 packs and 10 bodies.

**Cost** (M, `afford.md`): live bodies `0.44 N + 0.014 N^2` us, the square from `keep_apart`'s pair scan; the Meadow
costs 285 ns base plus 9 ns per record per confirmed frame. Thirty records cost about 0.6 us.

**How many the 32 slots could show.** 32 is the table's capacity for one pack. The muster caps a pack, so the
Lakestilts show 10 live. Visible at once on the Underfall: 10 skinned plus 20 far, **30 in all**. To show more of
these, the muster table or the one-pack limit has to change first.

## 3. Waking a different four per stop

**The walk.** `crates/sim/src/underfall/growth.rs:202` `walking_line()` is the way down the Lip: **7 points, 84 m**
long (M, `teem/src/main.rs`), from (-21, 24) to (0, 90) m. Three climbing routes (`underfall/spray.rs:666`, the porch
way and the two flanks) run from the lake's bed to the top.

**The place.** The code builds only the Lip: `ARENA` bounds are x -130..130 m, z -70..25 m (`underfall/mod.rs:96`).
The designed size, about 1100 x 1060 m (`places.md`), is not in the code. Two models, so both are shown.

**The radius.** I used **150 m**: the engine's own near line for a herd (`MeadowNear`). A 50 m radius (the Oven's
minimum) gives about 1 distinct creature (E).

**Monte Carlo** (`walk.py`, E, creatures placed uniformly, 4,000 trials, stops every 5 m). The bred table has no home
positions, so placement is random. Counts are distinct creatures met on the walk, out of the pool.

| place and walk | pool | wake 150 m: distinct met | no radius (nearest four always) |
| --- | ---: | ---: | ---: |
| designed 1100 x 1060 m, 1 km straight walk | 14 | **3.3** (p10 1, p90 6) | 8.8 |
| designed, same walk | 26 | 6.1 | 12.0 |
| designed, same walk | 40 | 9.4 | 14.8 |
| built Lip bounds, 84 m walk | 14 | 5.5 (p10 4, p90 7) | 5.5 |

The pool of 14 is the Underfall's bred rows (`breed/bred.rs`: 14 rows with `place: 0`, M). The built Lip meets
more of them because all 14 sit within 150 m of an 84 m walk.

**With two of the 14 as swarms of 60** (`combo.py`, E): on the designed walk at 150 m, **31** animals are met
on the walk on average (p10 1, p90 65), and the bred slots show **6.6** animals per stop on average (peak 27). With no
radius, 84 met and 38 per stop (peak 70).

**Cost of a switch.** A swap moves the dynamic record (120 B lean, E) and indexes the cached body: under 1 us (E).
Copying the whole 31,280 B `Actor` is 655 ns (M), so the cache must be by index. A **cold** build is `Actor::new` 1.54 ms
(M) plus `Brain::new` 0.63 ms (E): about 30 ms for 14 genomes, once, at load. The cache is 438 KB outside the snapshot.

## 4. Ambient life drawn with no sim

Searched `crates/game/src` and `crates/look/src` for bird, mote, fish, butterfly, firefly, flock, moth, pollen, dust,
leaf, ember, drift and ambient. **Nothing is drawn as ambient life.** What the search found:

The near misses: `look/src/palette.rs:864` `bird()` is a colour with **no caller**; `game/src/scrape.rs` `Mote` is dust
off the player's wall; `glint.rs` is an off-screen windup bar; `crystal.rs` draws the roof's crystals static and
emissive; `lightwell.rs` is daylight shafts ("light, not things"); `fx.rs` is effect meshes.

So the answer for tool 4 is **zero visible animals and zero cost**. A purely visual flock or motes would be new
work; the Underfall's designed motes (`web-underfall.md`, "Motes 0.12 m") were never built.

## Combined teeming budget: the Underfall at one stop

| piece | visible animals | World bytes | sim us | view us |
| --- | ---: | ---: | ---: | ---: |
| 4 bred slots, within the engine lead's ceiling: 2 swarms of 60 (24 B each, M) and 2 singles | 122 | **512 budget** | 1.0 swarms (E) + 0.9 singles (M per body) | 15 swarms (E) + 4 singles (E) |
| 10 live Lakestilts, near herd (M) | 10 | 1,924 + 16 (M, already in the World) | 6 (E) | 21 (M) |
| 20 Lakestilts as far sightings (M) | 20 | 0 (outside the snapshot) | 0.6 (M) | 1.4 (M) |
| **total** | **about 152 in view** | **World about 23,808 B** (23,296 + 512; headroom about 2,800 B of 26,624) | **about 9** of 348 | **about 41** of 2,083 |

**Met on the walk (1 km, designed):** about **31** animals (E, p10 1, p90 65), counting a swarm's 60 members each; about
3 distinct creatures. **Per stop:** about 37 animals on average (6.6 bred plus 30 Lakestilts, E); the peak is about 57
only if the two peaks coincide (upper bound).

## What is estimated, and what would settle it

- The 1 km walk, the designed 1100 x 1060 m place and the creatures' positions are assumptions (the code builds only
  the Lip). The owner's layout of the rest of the Underfall settles them.
- The view figures for bred and swarm bodies are not drawn yet; 0.07 and 2.1 us are from other bodies (`afford.md`).
  `fill` is timed in a scratch harness, not in the game's frame. A `--profile` run with the swarm wired settles it.
- Scratch programs: `/tmp/claude-0/s/135256672461/scratchpad/teem/` (`src/main.rs`, `walk.py`, `walk2.py`, `combo.py`).

## Update (2026-12-17, round four): the swarms are in the world

A swarm is now one `Live` record (no extra byte) drawn as its members by `view::wild`; `fill` is timed in the game's own
path (`crates/view/tests/swarm.rs`): **a swarm of 77 about 55 us a picture, 220 members 190 to 260 us, all three of the
Underfall's swarms at once (354) 335 to 395 us** (terrain included, a shared machine), no allocation. That is about a
microsecond a member and **twenty times the estimate above** ("about 15 us for swarms (E)", which priced a member at what a
critter's pose costs and not at the floor under it): a 220-swarm is the expensive one, about a tenth of the `view` budget
(an eighth of a frame) by itself, and all of them a sixth. The members are one box each, the creature's
own biggest part, not its whole body; they have no collision and are not hit one by one. See `into-the-world.md`, round four.
