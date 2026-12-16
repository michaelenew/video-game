# Teeming by rule: the Great Wood's generator, the Underfall's table, and a plan

Status: research, 2026-12-16. No code changed. Base: `claude/world-underfall` at `fc39f336`.
Owner's ask: the Underfall should feel teeming, by rule rather than hand authoring. Tweak
spacing and kinds in a few numbers, then look until it has the right feel.

## (a) The two approaches side by side

The Great Wood has **two** generators, and the Underfall has one. The Wood's forest is the
closest cousin of the Underfall's table.

| | The Great Wood (valley) | The Underfall table |
| --- | --- | --- |
| Source | `sim::valley::layout::growth` (forest grid), `sim::arena::wood::GIANTS` (14 giants), `sim::valley::trees::grow` (the grown skeleton) | `sim::underfall::growth::generate` with `HABITS`, `density_at`, `candidate`, then `relax` and `splat` |
| What decides a place | A jittered grid (`SPACING` 600 cm); a hash (`dice`) against a per-reach density in thousandths (`WOODS`); slope and tree-line thinning | A jittered grid per habit (`cell`, `tries`); `density_at` reads the land's fields; a smooth noise (`clump`, `gaps`) makes clumps with bare gaps |
| Hand-placed? | The 14 giants, yes (a table of x, z, radius, height). The forest, no | Nothing. Every entry comes from the rule |
| Grown or placed | Giants are **grown** where they stand, from a `Site` (ground, neighbours, seed): pipe model, colonisation, roots that follow the land | Everything **placed**; a tree's shape is a variant and a height, not a skeleton |
| Spacing | Forest: one candidate per 6 m cell, kept or dropped by density; giants: neighbours shade each other's crowns | Per-habit cell (280-1100 cm), `tries` per cell, then `relax` makes neighbours of one kind unlike in size and removes rows of three |
| Kinds | Sentinel, Elder, Strangler (giants); pine and broadleaf boxes (forest) | Tree (4 habits), boulder, log, bush, scree, deadwood, reed, sedge (8 kinds, `KINDS`) |
| Knobs live in | Plain constants in code (`WOODS`, `SPACING`, `GIANTS`, `crown()`, `bole()`), and in `trees.rs` (`STOOD_ON`, `GOLDEN`, lobe sizes) | Constants in code (`HABITS`, `CARCASS`, `Z_LAND`, `BOOM`), and the arms of `density_at` |
| Oven? | No. Listed as level data, exempt in `crates/sim/tests/knobs.rs` (`LEVEL_DATA`), "judged by looking at them" | No. `growth.rs` is level data in the same list |
| Determinism | Integers in centimetres, `i64` intermediates, `isqrt_wide`; `Dice` is xorshift32; same site, same tree | Integer hash mixing (`hash`, `pick`), integer value noise (`noise`), no floats; the table is built once in a `OnceLock` |
| Pinned by | `tests/wood.rs` (same site same tree, pipe model, roots downhill, three shapes, no tree in another) | `tests/underfall_table.rs` (FNV hash of every entry and solid, `TABLE_LEN`, `TABLE_HASH`, `SOLIDS_HASH`); `tests/growth.rs` (trodden ground stays bare, no tree on the way down) |
| Tuned by | `cargo run -p look --example atlas` (plan sheet), and walking the game; `tests/wood.rs` jumps the stair | `cargo run --release -p sim --example growthmap -- x0 x1 z0 z1 ppm out.ppm` (PPM of every entry over the fields); `cargo run -p look --example cover` (the grass) |
| Boxes | About one box per pad and one per stood-on limb per giant (`trees::solids`); the forest is one box per tree (550-880 cm tall) | 718 solids: 217 trunks (hard trees), 216 boulders (several layers each), 47 big logs. Only `hard` entries make solids |
| Build cost | At plan build (`layout::plan` calls `wood::grow`, `wood::build`, `wood::ways_up`); not per frame | 520 ms once, release, at first use (`growthmap` prints it); not in the snapshot |
| Per-frame sim cost | Zero beyond the boxes; trees are not in the snapshot | Zero beyond the hard solids; no entry is in the snapshot (`growth.rs` header) |
| Drawn by | Giants: `game::grove` (a tube per segment, leaf clumps, pads), LOD by distance (exploration 0028). Forest: plain boxes through `forms::form_of`, by material | `game::growth` (chunks: trees 32 m, reach 420 m; low growth in its own chunks); `forms::growth` (near and far forms); boulders and logs from their solids via `arenas::solid_mesh` |

What the Wood shows and the Underfall lacks: **a plant that reads its neighbours** (the
giants' crowns lean off each other; the Elder's crown is grown into the space the others
leave). The Underfall approximates this with `relax` and `splat`, which are after-the-fact
checks rather than growth. What the Underfall shows and the Wood lacks: **a habit per kind
with a clump noise, and a table that is one hash to verify**. The Wood's forest uses a
single density per reach and no clump noise.

## (b) Extending the Underfall's table: small life and clutter

The rule for every new thing is the same as `growth.rs` already states: a kind has a habit
(cell, tries, clump, gaps), a `density_at` arm reads the fields, and the table is one hash.
Nothing is hand placed. Each kind below is classed by what it is to the simulation, not by
how it looks.

**Who owns what**
- **Ours (Underfall lead): where things go.** A new `Kind`, its habit row, its `density_at`
  arm, its footprint, its `hard` flag, and its place in `table()`.
- **Look lead: how it is drawn.** Colours and forms (`forms::growth`, `look::cover`), and
  the moss, litter and fungus palettes that `look::cover` already has (`moss_cushion`,
  `litter_leaf`). The table says where a thing is and roughly how big; the Look lead says what it looks like.
- **Creature lead: anything that lives.** Whether a burrow is a den a creature uses, whether a
  shed scale is left by a species, whether bones mean a predator has been. The table only says
  where the sign is. A burrow that nothing enters is a mark; one that a creature enters is the
  creature lead's spawn or hide, and is never a table row.

**Collision (solids) versus only drawn.** Only `hard` entries make solids, so a new kind is
drawn-only unless it is set `hard`. Drawn-only kinds are free in the simulation. Make a kind
hard only if a body must hide behind it or stand on it.

| Kind | Rule (habit and density) | Collision | Drawn by | Owner |
| --- | --- | --- | --- | --- |
| **Bones** | Within ~8 m of `CARCASS` and along the herd's drag, thinning with distance; a noise cluster, `gaps` high | None | Existing `Scree` or `Deadwood` form, a pale variant first | Ours places; Look colours; creature lead decides what the bones are |
| **Shed scales** | In the lee of boulders and of the herd's loop, outside `trodden` (the herd's trodden shore stays bare by rule) | None | Small flat plates, Look's palette | Ours places; creature lead decides which species sheds |
| **Fungus** | On a `Tree` trunk or `Log`: a host-bound kind, placed at a height up the host (`y` from `height`, `h` from the host's bole); strongest in `lee` and `damp` | None (a shelf is drawn on the trunk, not a ledge) | Shelf brackets on the trunk, Look's | Ours places on hosts; Look draws |
| **Moss** | Not a table row. The field already is it: `lee` drives `look::cover` tufts and `moss_cushion` | None | Look's ground cover (`look::cover::ground`) | Look, no table change |
| **Puddles** | Low ground: a local minimum of `height` within a few metres, where `damp` is high but no water is in `Land` | None, and **not `Land` water**: a puddle in `Land` changes swimming, fall and clear checks (`layout::clear`, `s.water`) | A disc with sheen (Look) | Ours places; Look draws; the water stays a picture |
| **Roots** | A tree's buttress: short ridges from the trunk foot along the land, following `height` step by step, half buried (the rule the Wood's `trees::roots` already states) | None | Tubes over the land, drawn with the tree chunk | Ours places; Look draws |
| **Pebbles** | `Scree` already is this; add a density arm near water's edge and on `rock` | None | Existing scree form | Ours |
| **Burrows** | Rim of a `Scree` or `Boulder` cluster, a hole at the foot of a `rock` slope, not on `trodden` | None (a hole is drawn dark, not a pit) | A dark ellipse and a mound (Look) | Ours places; creature lead decides what uses it |

**Knobs, per kind** (all integers, in `HABITS` and `density_at`, judged by
`growthmap` and `tests/growth.rs`, not the Oven, as `knobs.rs` already exempts `growth.rs`):
`cell` (spacing), `tries` (how many candidates a cell throws), `clump` (the size of a noise
cluster), `gaps` (how much bare ground the clumps leave), and the `density_at` arm's
per-mille. For a new kind, these five are the whole tuning surface.

**Rules that keep it honest**
- Every new kind must pass `relax` the way the others do (no two alike, no row of three).
- Every new kind's table entries must stay off the `trodden` ground and off the walking line
  (`tests/growth.rs` already checks trees and boulders; extend the same check to any `hard` kind).
- A new kind changes `TABLE_LEN`, `TABLE_HASH` and, for a hard kind, `SOLIDS_HASH` in
  `crates/sim/tests/underfall_table.rs`. Update them in the same commit as the table, and say why in the feel or decision log.
- A roofed pit is the case the lid (`rent`, the lid's shade in `lee`) was built for: moss and
  fungus should read the lid's shade, so the answer to "why is a sealed hollow so alive" is
  visible in the rule (the shade is where the life is).

**What it costs.** Drawn-only kinds add zero boxes and zero snapshot bytes. They add
vertices, which `game::growth` already measures in chunks (`docs/world/ground/cover-budget.md`
set the rule: a far form a fifth of the near one). Hard kinds add solids, which are
read by `Terrain::near` and never walked whole.

**Open questions for the owner**
1. Are bones the carcass's, or a predator's (the creature lead's answer decides the rule)?
2. Should puddles ever be water to a body, or always a picture? (Recommend picture.)
3. Is a burrow a den the creatures use? (Creature lead.)

## (c) The cheapest first step

**Add `Bones` as a drawn-only kind, placed in a ring round `CARCASS`, drawn by the existing
scree form.** It needs:
1. One `Kind::Bones` (drawn-only, `hard: false`) and one `HABITS` row, `cell` 300, `tries` 2,
   `clump` 900, `gaps` 700, plus one `density_at` arm that is zero beyond 8 m of `CARCASS`.
2. The `KINDS` array grows from 8 to 9, and `thinned()` and `counts` follow.
3. `game::forms::growth` maps `Bones` to the scree form (no new mesh code).
4. `cargo run --release -p sim --example growthmap -- <a box round the carcass> out.ppm`
   to look at the placements over the fields, and one screenshot of the carcass from the Look
   lead's standpoint.
5. Update `TABLE_LEN` and `TABLE_HASH` in `underfall_table.rs` in the same commit; `tests/growth.rs` must pass.

It adds no solid, no simulation state, no look work beyond the existing form, and one hash
change. It also answers the owner's question in the cheapest way: a sealed hollow with bones
round its kill is a sign that something hunts there.

Measured for this note (release): 23,968 plants (3,687 trees, 217 colliding; 8,372 bushes;
6,185 scree; 3,463 sedge; 1,365 deadwood; 400 reeds; 280 logs; 216 boulders), 718 solids, built
in 520 ms. The Wood's giants are 14 hand-placed trees; its forest is one box per grid cell that
the density keeps.
