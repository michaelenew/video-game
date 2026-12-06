# Cost critique: X1 (the Pasture, living sky) vs X2 (the Stand)

Grounded in: capacity.md; stream.rs (REACH clamp 160-600 m, SLACK 60, 3 ms build budget, near relief 60 m, boxes distance-merged; distance_to is FLAT, so a basin 350 m below is "near" by that test); sky.rs (dome RADIUS 480, unfogged, rides the camera; look::Sky reach default 900); main.rs (one sun with shadows_enabled and four cascades, second light unshadowed); valley.rs draw_vent (translucent 24-segment cylinder, drawn once per vent); sim::drift (one box, function of the frame); budget.rs (zero allocation, 26 KiB cap).

## X1: the Pasture (a 1.5 km Drift overhead, shade is its shadow, clocked vents)

### 1. Simulation
| Live thing | First 10 min | Busiest hour moment | Fits today? |
|---|---|---|---|
| Drift body, shadow, wake, lap | 1 function of frame | same | Free (pure function). Needs a fixed-point sine/lap table: tiny |
| Shade strength at a point | read by vents, Leewards, light | same | Free, but it is read per vent and per animal each frame: a few dozen reads, trivial |
| Clocked vents (breath, shade-modulated) | ~6-10 near the player | 20-30 in reach | Free in snapshot. Sim cost: each vent is a cylinder test; today's vents are static, so a clocked one adds one modulo per vent. Fine |
| Floating chips (Windows) | 0-3 drift boxes | 6-9 | Exists. Each is a box, no snapshot. Free |
| Small bodies (fin-mice, motes, dewmites, skimmers, gnats, caul-crawlers, Pickers) | 3 species at once in view: mice + motes + one grazer herd = 3 species | 6+ species | **Over.** Limit is 32 bodies of ONE species with one herd brain. Ten minutes already shows mice, grazers (Combback), motes, plus Stooper: 3 species. Motes and gnats can be pure functions (free, drawn only). Mice and Combbacks cannot (they react to the breath/shade: the tell is the point) |
| Full creatures near | Stooper (6:00), Combback herd is small bodies | Warden at Perch + Stooper + Sail stoop + a hunt | 2 full creatures: ten-minute Stooper fits (1). Hour peak: Warden + Stooper + Shade-diver/Rim-hounds = 3-4. **Over by 1-2** |
| Hunts | Stooper takes Combback at 6:00 | Moult scavenger fight + Springs wolves | One hunt is enough for 10 min; the hour wants two concurrent hunts only if the player strays. Fits if one place is live at a time |
| Sail | scripted pass | circling the Moult | Pure function (never touched). Free |
| Warden | seen at 15 min | at the Perch | One fixed-position creature: fits |
| Strider "pose" seen from the Shelf | 9:00 | | Scripted function of frame, drawn from the Shelf's frame: free in sim, but the Strider is currently a full creature in the Underfall's frame, so seeing it from the Shelf means drawing a creature that is 350 m outside the loaded sim. New (cross-frame draw only) |
| Snapshot | nothing new stored | | 0 B. 432 B spare is not touched |

Lift needed for "many lives": about 2 -> 4 full creatures and 1 -> 3 species of small bodies for the hour; the ten-minute view only needs 3 species and 1 creature. Everything the Drift itself does is free.

### 2. Drawing: worst view
Standing at the third Window (120 m hole), looking down. On screen: the basin 350 m below, the Hangs' undersides, 3-6 mist sheets, the Drift's belly overhead (1.5 km), a rain wake, circling Sails.

- **Basin at 350 m.** stream.rs measures distance flat, so the whole basin directly under the hole is inside the 160-600 m reach and would load as near tiles (60 m relief radius is flat too, so mostly flattened-relief, but all land tiles in 600 m flat: up to ~1,400 16 m tiles, built at 1 place/48 boxes/3 ms a frame). The Drift needs a far LOD of the basin; X1 lists it as "new, medium". I agree and it is the biggest single drawing cost: either a distance that is 3D (cheap change in stream.rs, exists as one function) or a baked basin impostor. The 3D-distance change alone is probably sufficient (350 m vertical + 250 m flat = past 400 m: coarse blocks).
- **The Drift's belly.** A 1.5 km body overhead exceeds the dome (480 m, rides the camera, unfogged) and the 900 m default reach. It must be a mesh at altitude inside the far plane, or a dome-layer card. 3,000 triangles is fine, but "vertex-coloured paint.rs, fogged into the sky" needs the fog to blend to the dome horizon at 900 m, which holds. A mesh bigger than the far plane clips; it needs scale, not size. Budget: cheap.
- **Moving shadow on terrain, the real problem.** There is one shadowed sun with four cascades covering only the near field; a 1.5 km soft-edged oval crossing 1.7 km of Shelf and the basin is not a cascade shadow. X1 says "a light multiplier, no shadow map". That is a new shader term: paint.wgsl (every standing surface), the land and the Underfall tiles all need a uniform of (ellipse centre, radii, softness) and a multiply. That is a **new uniform on the shared paint material plus a land variant**, not a new pipeline if it lands as a uniform in the existing shader; but any change to paint.wgsl means a rebuilt pipeline set and `game::warm`, and "a shader that fails to compile is silent". It also must reach the splat strokes (splats.wgsl) or the shade shows up on the base paint and not the brush: a second shader. Estimate: 2 shaders, one uniform, per-pixel cost of one ellipse distance: affordable on desktop and browser (a handful of ALU ops).
- **Holes in the floor.** Planned (§5 a cut). Cost is boxes, not pixels. The net below is plain boxes.
- **Mist.** One translucent cylinder per vent already exists as a pattern (draw_vent, 24 segments, translucent 0.10). 6 near vents = 6 overlapping translucent layers at full-screen overdraw in the slot view. Overdraw, not triangles, is the browser risk. Cap 6 is right.
- **Rain wake and 200 particles.** A scrolled cylinder is one new material (scrolling UV). 200 particles: fx.rs has particle machinery; fine.
- Verdict: desktop fine; browser fine if the shade is a uniform, mist is capped, and basin distance is 3D. Pipelines to warm: Drift mesh (reuses paint), mist curtain (reuses translucent standard), rain cylinder (new scrolled material = **one new pipeline**), shade uniform (changes every paint pipeline).

### 3. Engine work
| Item | Status | On the S1 critical path? |
|---|---|---|
| Drift lap/shadow/wake functions | new, small | Yes: the first ten seconds is the oval + belly in one glance (X1's own "prototype first") |
| Shade uniform in paint.wgsl / splats.wgsl / land | new, medium (touches shared shaders) | Yes |
| 3D-distance streaming or basin LOD | new, medium | Yes (ride up and the step-off look straight down) |
| Belly mesh beyond dome | new, small | Yes |
| Clocked vents | new, small | Yes (Combs at 1:00) |
| Rain wake material | new | No (can be a card) |
| Floors/cut/Hangs | planned (§5) | No for ten minutes; yes for 9:00 Window view (cut + net) |
| Many lives | planned (§3d) | Not for S1; needed by the hour |
| Strider seen from above | new, medium | 9:00 beat, not the ride |

## X2: the Stand (still canopy, pulse, Old Sail in the cloud)

### 1. Simulation
| Live thing | 10 min | Hour peak | Fits? |
|---|---|---|---|
| Pulse (phase by distance, deep breath every 4th) | ~10 vents | 30 | Free: function of frame and vent position. Phase by distance is one multiply per vent |
| Chips in the Gaps | 0-3 | 6 | Exists |
| Old Sail | 1 function, no collision | same | Free |
| Shade | exists | exists | Unchanged. Zero |
| Small bodies | mice + motes + Combback + skimmer: 3-4 species | 6+ | Same over-limit as X1 (one species at a time). Same cure: pure-function motes and gnats |
| Full creatures | Stooper (6:00); Shearer glimpsed at 8:00 (far, could be a scripted function) | Shearer + Vane + Throat-warden + Stooper | Shearer is one creature; Vane and Warden make 3. Over by 1 |
| Hunts | one | Springs wolves + Shearer's rim hounds | Same as X1 |
| Snapshot | 0 B | | 0 B |

Both need the same lift for the hour; X2 asks a little less for the ten minutes because the Shearer at 8:00 is far enough to be scripted.

### 2. Drawing: worst view
The Brow looking down and in. Underfall as a cup 330 m down (X2 says "already streamed by distance": true for the ground, but same flat-distance caveat, so the same 3D-distance fix applies, smaller since the Brow is at the edge, not over the middle), fins 500 m out (about 40 boxes via form_of, distance-merged: exists), the Throat's mist wall at 3 km (beyond reach 900 and fog: faded or absent, a card at best), 48 mist cards (cap "at most 48 on screen" is high for the browser: big translucent overdraw. Cut to ~16), the Old Sail (one 3,000-triangle mesh in the cloud, no shadow cast, "flat mark"), the existing shade.
- No moving shadow on terrain beyond what exists. No shader change. No new huge mesh at distance (Old Sail is 400 m wing: fits inside the 900 m reach if kept near the deck).
- Cheapest of the two by a clear margin. New pipeline: possibly none if mist reuses translucent standard (vent cylinder is the proof).

### 3. Engine work
| Item | Status | S1 critical |
|---|---|---|
| Clocked vent with phase by distance | new, small | Yes |
| 3D-distance streaming (cup 330 m below) | new, small-medium | Yes, but the Brow is at the rim so basin tiles are partly 600 m flat anyway |
| Old Sail mesh in the cloud | new, small (a mesh on a lap, like a drift draw) | No |
| Spill lean | shader sway on grass only, new small | No |
| Holes (Gaps), floors, Hangs | planned | 9:00-equivalent (Gaps) only, not the first ten |
| Many lives | planned | Not S1 |

## Verdict
**X2 is the cheaper to make performant, by roughly half the draw risk and a third of the engine work.** X1's unique costs are all in rendering and all on S1's critical path: a shade term in the shared paint and splat shaders (touches every pipeline), a mesh larger than the dome, the cross-frame Strider drawn from the Shelf, and a rain material. None is large, but together they are the only items that can break the first ten seconds, which is exactly the beat X1 hangs on. X2 has no such item: its sim is free pulse functions and its draw is existing forms plus capped mist. Simulation cost is equal (both zero snapshot, same over-limit small-body and creature count at the hour, same "many lives" lift of about 2 to 4 creatures and 1 to 3 species).

**Single cut to X1:** make the Drift's shadow the existing shade, not a new one: keep the belly, wake and Sail as drawn functions of the frame, but do NOT add a shade uniform to the paint shaders; leave the dusk oval as the Underfall's current shade effect and only have the belly's position agree with it by choosing the lap. This drops the largest shader risk and keeps the heart (the shade has a body). Cost: the on-Shelf light dimming and vent modulation lose their smooth shade read, replaced by a fixed schedule from the same lap.

**Single cut to X2:** drop the mist-card count from 48 to ~16 and let the far Throat wall at 3 km be a baked card in the sky layer, since reach is 900 m. That removes the one browser overdraw risk and keeps the pulse, the heart.
