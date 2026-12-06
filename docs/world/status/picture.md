# Picture lead

Branch `claude/world-picture`. Owns how the new world is drawn: `crates/game`'s renderer and `crates/look`, for what the two tiers need.

## Built

Nothing yet.

## Now

1. **The far view** (first). A researcher is inventorying every distance limit and its cost; a developer is building a far-view bench (a stand-in Lip view: land to 1.5 km, a shelf 330 m up with edge and underside, a fall, a hill-sized animal -- drawn by the game only, nothing in `sim`) with fixed fighter-camera shots and a frame-cost readout, plus today's baseline on it. Rival approaches go on that bench next. It now has four views: `lip`, `up`, `animal`, and `down` (from the Shelf, 330 m over the basin -- the Shelf lead's need). **The stream's distance going 3D is this seat's** (coordinator, 2026-12-06): today `stream.rs` measures flat, so ground far below loads at full detail.

Researched: [what limits how far the game draws](../picture/far-limits.md). The blockers are the 1 km far plane, the stream clamped to 600/700 m, the painted wash calling everything past 450 m sky, no shadow past ~200 m, no land coarser than 8 m cells/64 m blocks, and a browser path with only flat fog.

**Performance is part of done** (plan §7f): a picture budget gets stated in a decision as soon as the bench's baseline is in; until a real card is measured, relative cost on the bench is the gate.

- **The shade's band** (agreed with the coordinator 2026-12-06): a developer is building it as an analytic shader term driven by a frame function (design A, `shade-option-a.md`), the shared core under every cause. The cause is chosen (coordinator, decision 0001, owner can overturn): **a drifting island** high above the Shelf, under the fixed sun, read as terrain; the Shelf's own fixed shadow is kept and drawn. The band's driver is now that island's footprint plus the fixed region. **Gate:** blind viewers shown stills from the Lip name the Strider and the Shelf as the biggest thing and the way up; the bench adds an island stand-in for those stills. If it fails, stills of (a) and (c) go back to the coordinator.

## Next

2. The shade (§2a), past the band: the cause once chosen; what `sim` knows is the engine lead's.
3. A 300 m fall, mist where it lands.
4. The small lights (engine decision 0002): drawn by this seat as a pure function of frame, place and the nearest fighter/hunter -- drift, gather on a still fighter, go dark near a hunter. What they do is the creature lead's; anything that affects play is a pure sim module. After the far view; talk to the creature lead through the coordinator.
5. **How a creature family is skinned** (creature lead's decision 0106: ~7 families, ~60 species cut by data tables; the look and its cost are this seat's). A researcher is reading the routes now; rival spikes with a Lakestilts wader picture follow the bench and the band.
6. As asked: animals that glow and go dark, the new animals' look, light under a roof, the Shelf's needs.

## Blocked / waiting

- The target view: the Underfall lead sends it (eye point, what must read at what distance) once its map's plan is written; the engine lead's second map (`--underfall`) lands in 2-3 days. Until then the approaches are proven on the existing valley map (coordinator, 2026-12-06).
- This machine has no GPU (4 cores, software Vulkan): frame cost here is CPU-side counts and timings plus relative GPU time on lavapipe. Absolute GPU cost needs a real card -- for the owner.
