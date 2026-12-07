# The shade, option A (a designer, 2026-12-06; paper, not built)

**One analytic band, `dusk(p.xz) -> 0..1`, read by every surface shader.** (Named `dusk` in code: `Paint.shade`/`still::Shade`, `paint.rs:63`, `still.rs:106`, already mean the still-world shadow map.)

- **Where**: `paint.wgsl` (everything standing still), `skin.wgsl` (fighters and creatures -- creature bodies use `still::skin`, `beast.rs:1199,1306`, `still.rs:140-176`; the few plain `StandardMaterial` parts, `beast.rs:165-171`, move onto it), and `wash.wgsl` for far pixels.
- **In `paint.wgsl`**: (a) `shadow *= 1 - s` at `:539`, outside the shadow-lookup `#ifndef` so the browser gets it; (b) ambient scaled and cooled at `:527`; (c) the already-fogged colour multiplied after `main_pass_post_lighting_processing` (`:576`). With the key at 0 the existing `mix(SHADE, LIGHT, key)` (`:561`) cools it for free. (c) is what reads at 1.5 km: darkening before linear fog goes flat with distance, after it does not.
- **Delivery**: not a rewrite of every `Paint` (each `get_mut` rebuilds a bind group, `still::tell`, `still.rs:514-551`) but one shared 2x1 RGBA32F image on a fixed handle (as `still.rs:77`, `splats.rs:68`), bound once in `Paint` and in `Shaded`, read with `textureLoad`, 32 bytes written in place a frame from the frame number.
- **Edge**: ~40 m soft (the true penumbra from 330 m is ~3 m, but a ragged overhang under a lit sky is softer); ~25 px at 1.5 km, a 20 s walk up close; two octaves of `noise2` wobble; through `washed()` (`:546`) in the painted looks.
- **Ground lights up**: after the fog, `s * smoothstep(.62,.7, noise3(p*.35))` masked to natural ground by the rigidity channel `in.uv_b.x` (`:460`) -- built surfaces do not glow; noise only where `s > 0.05`; colour from `look`. Spore particles deferred (a new pipeline).
- **`look`**: a new `look/src/shade.rs` derives the multipliers, the cool tint and glow colour from `Palette::under(&sky).shade`, and holds a CPU mirror of the band so a test can compare it to the simulation's. `game/src/dusk.rs`: the image and its writer.
- **Wash**: raise `lens.w`, or darken the wash's `air` (`wash.wgsl:497-510`) by `dusk`.
- **Pipelines**: none new for paint or skin (one binding); creature parts moved to the skin material add a combination to `game::warm`.
- **Cost**: ~60 ALU a fragment, the glow noise only inside the band; one 32-byte write; no allocation.
- **Rejected**: a big shadow map from the Shelf (no caster, 2048² moving every frame, no baked map on the browser); Bevy cascades (150 m); a decal (sorts against props, cannot darken creatures, a blended pipeline); a global fog/sun shift (no edge); wash-only (no wash on the browser); per-Paint uniforms.
- **Risks**: far land not drawn (the far view first); WebGL2's limit on texture bindings and RGBA32F `textureLoad` in an already crowded `Paint` group (fallback: pack into the lights uniform). Secondary: the simulation's shade not band-like enough (fallback: a 64x64 R8 map at 2 Hz).
- **Cheapest test**: a band hard-coded in `paint.wgsl` after `:576`; two `SHOT_EYE` stills from the Lip and one up close, desktop and `./scripts/web-smoke.sh`; measure the luminance step across the edge and check a creature at the edge darkens.

## Where A and B differ (lead's note)

They agree on the core: an analytic band in the surface shaders, darkening **after** the fog so it reads far, procedural glow, no new shadow map, colours derived in `look`. They differ on three things a spike settles: **delivery** (B rewrites the `Paint` assets every 15 frames; A says that rebuilds bind groups and uses one shared image -- measure it, and check A's texture binding on WebGL2); **bodies** (B wraps creatures in a new `ExtendedMaterial`; A says creatures already use the skin material and moves the stragglers onto it -- A's reading is the one to check first); **the edge** (80 m with a warm rim vs 40 m with wobble -- judge on screenshots from the Lip and from under it). Waits on the far view.
