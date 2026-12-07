# Skinning the creature families (research, 2026-12-06; read from code, not run)

The creature lead's decision 0106 (on `claude/world-creatures`): ~7 families, ~60 species, each species a 40-integer `Cut` whose const fns build real `beast::Bone`/`Part` tables, `Leg`s and a `species::Species`; gait computed, not baked. It gives a skinner bones and boxes -- no surface, contour kinds, girth or paint. Test species: the Lakestilts (adult: 16 bones, 15 parts, a 3-link neck, two breakable shanks).

## Today

Four routes, all posed from the simulation's rig, boxes always the hit truth: **boxes**; **grown** (`grown.rs`, `bred.rs`: rounded-box lumps smooth-unioned and meshed on a 260-cell grid, one skinned mesh, 2k-120k vertices, ~2.5 s a species at startup, skin detail in `skin.wgsl`); **formed glb** (Ridgeback, Galewing, Mantis -- sculpted by `art/<species>/build.py`, ~102k triangles, four 2048 maps, 6-10 MB); **class models**. The Ridgeback glb is the best creature in the game; grown bodies are short of it ("armadillo dog"). Per creature: one skinned draw, one strokes entity, 40 joint entities; no instancing, no LOD, no frustum culling (`beast.rs:1281`); a pool of 13 bodies; a per-slot full mesh copy (`beast.rs:1488`) so breaks can be recoloured.

## Rivals

| | Look | Cost a body | Work | First Lakestilts picture | Risk |
| --- | --- | --- | --- | --- | --- |
| (i) Grown at runtime from the table | smooth, organic, below the sculpt | 50-110k tris at 260 cells; 5-10k at 80-100 (LOD from one number) | 4-8 days to make it good, ~0 a species after | hours (`grow(&Anatomy::of_species(..))` should take a family species as is) | 60 x 2.5 s growing; thin legs on a body-sized grid; the plain look |
| (ii) A sculpted glb a family, species by bone retarget | the Ridgeback bar | 30-100k tris; 5-10 MB a family | 2-4 days a family (15-25 for seven) + ~0.25 a species | 2-4 days | proportions skinning can't stretch (young vs adult); an artist-day a family |
| (iii) Offline-baked a species from the table (`art/lib/creature.py`) | near (ii) | 15-30k tris; 1-2 MB a species, 60-120 MB total | 6-10 days pipeline, then machine minutes | ~a week | bundle size; Blender in the loop |
| (iv) Swept tubes along bones + feather cards + shader | clean, stylised | 3-8k tris, built in ms | 6-10 days | days | may not clear the owner's bar |

**Recommended spike: (i) against (ii)**, four cameras from the fighter's camera (adult at 8 m, a herd of 20 at 60 m and at 300 m, one at 1 km), measured on: blind-reader match (the creature lead's 8-of-10), triangles/draws/entities with shadow passes, GPU time in the worst view (desktop and browser), grow/load time and bytes, and **the marginal cost of the second and third species including the young** -- the number that decides whether it scales. Either route also needs: a bigger pool, the per-slot copy gone (break state to a uniform), frustum culling and a LOD switch.
