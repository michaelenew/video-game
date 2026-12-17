# Teeming by rule, first steps (2026-12-16, branch `teem4`)

Built from section (b) of `../teeming-by-rule.md`, in `growth.rs`'s own way: a habit row
and a density arm per sort, named constants, no hand placing.

## What was added (all in `crates/sim/src/underfall/growth.rs`)

A new `Kind` would have broken the exhaustive matches in `game::forms::growth` (Look's
file, not touched), so each new thing is a **sort**: an existing kind with a `variant`
the drawing can read (`Habit::sort`, `sort_density`, `sort_ok`, `sorted`).

| Sort | Kind and variant | Rule | Knobs |
| --- | --- | --- | --- |
| Bones | `Scree`, variant `BONES` (4) | Ring round `CARCASS`: half-density in the core, peak to 7 m, falling to nothing at 17 m; a sparse scatter elsewhere (more in lee). Small (r 6-34 cm, h 3-14 cm), drawn-only. | `BONE_CORE`, `BONE_RING`, `BONE_PEAK`, `BONE_SCATTER`, `BONE_NEAR`, `BONE_FAR_TRY`; habit cell 120, tries 3, clump 700, gaps 450 |
| Ferns | `Sedge`, variant `FERN` (5) | Dry ground under rich crystal patches: density follows `glow` (below), wetter and sheltered ground first, not on bare rock, held off trodden ground. Low (h about 30-80). | `FERN_FLOOR`; habit cell 200, tries 3, clump 900, gaps 500 |
| Leafy bushes | `Bush` (existing) | `density_at` Bush arm gains `glow * GLOW_BUSH / 1000`. | `GLOW_BUSH` 700 |

**`glow`** is a new field on the existing grid (`Fields::glow`, `growth::glow(x, z)`,
`0..=1000`): each dry-ground cluster from `crystals::table()` lays a cone of its worth
(`GLOW_WORTH` by size, `GLOW_REACH_BASE + GLOW_REACH_PER_SIZE * size` cm of reach),
the richest wins where cones meet. Bigger and richer clusters therefore give a bigger
and stronger leafy patch. Clusters over water add nothing.

Neither sort is solid (`hard` false), so `SOLIDS_HASH` did not move. They stay in
`relax` (nothing alike, no rows; the sizes are spread wide so a dense ring survives it)
and the lens (ferns and bushes over a knee are thinned there).

Step 3 (a third kind) was not done: fungus needs a host and a new form, pebbles is
more scree. Burrows, shed scales and puddles are still open.

## Counts

| | before | after |
| --- | --- | --- |
| Table | 23,968 | 28,158 |
| Bush | 8,372 | 8,860 |
| Scree | 6,185 | 7,034 (of which bones 855) |
| Sedge | 3,463 | 6,316 (of which ferns 2,858) |
| Others, solids | unchanged | unchanged (718 solids) |

Bones: 15 within 3 m of the carcass, 83 within 7 m, 335 within 17 m, 347 within 30 m;
about 510 more scattered across the rest of the map.

Build-once cost (release, `growthmap`, machine loaded at load average 4-8): was 517 ms;
now 610-740 ms (about +100-200 ms, mostly the two new habits' candidate scans). Not in
a frame; not in the snapshot.

`tests/underfall_table.rs` re-pinned: `TABLE_LEN` 23968 -> 28158, `TABLE_HASH`
0x4d8bedb47fadccf3 -> 0x96f420ae4b59080a (the table has about 4,200 more entries, and
the relax pass is run over a bigger table, so a few existing entries moved too),
`SOLIDS_HASH` unchanged. Two tests added to `tests/growth.rs`
(`bones_ring_the_carcass_and_thin_outwards`, `ferns_gather_under_the_crystals`).

## Pictures

- `carcass-plan.png`: `growthmap -2 26 66 92 30`, the carcass at about (13, 12.5) m in
  the picture; bones are the cream dots (thick round the drag's end, thinning outward).
- `crystal-plan.png`: `growthmap 98 122 148 172 30`, under the richest crystal patch
  (glow 780 at x 110, z 160). Ferns are the bright green discs among the bushes.
- `shot-carcass-2.png`: the fighter's camera, `--underfall`, `DEMO=0`, `SHOT_IDLE_EXTRA=200`,
  `SHOT_AT=3,78.5 SHOT_FACE=0 SHOT_PITCH=0.15`: the bank by the carcass; the pale
  stones among the sedge in the foreground are bones drawn as scree.
- `shot-crystals-1.png`: `SHOT_AT=108,150 SHOT_FACE=60 SHOT_PITCH=0.03`: under a rich patch,
  thick bushes and ferns (the sedge form) at foot level.

## Known faults

- The screenshots are not good. Low or negative `SHOT_PITCH` gave a blank sky-blue frame in
  every try (a fighter at x 8 z 76, 100,158 and others), so I could not look down on the
  carcass itself; its bones are only seen in the foreground of `shot-carcass-2`. Not
  chased.
- Bones and ferns are drawn by the scree and sedge forms as they are, so a bone is a grey
  stone, not a bone, and a fern is a sedge tussock. Look needs the variants (below).
- Bones scatter also lies on the trodden shore and the way down (drawn-only, a few cm high,
  so it does not touch play); the ring is not held off the carcass's own cleared rect.
- `glow` reads the crystals table only for dry-ground clusters, so a patch over the lake
  gives nothing; a lit meadow past the lid has no crystals (none hang there).

## For the Look lead

- `Scree` with `variant == growth::BONES` (4): pale bone colour, longer than wide
  (a rib or a long bone: `r` is the long half, `h` 3-14 cm). Today the form picks stone.
- `Sedge` with `variant == growth::FERN` (5): a fern frond fan rather than blades.
- Both `variant`s are above the kinds' own 0..3, so the forms' `match p.variant` arms
  need a case (or a default) for them; nothing else changes. The far forms need no change.
