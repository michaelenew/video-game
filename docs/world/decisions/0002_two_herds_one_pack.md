# 0002 · Two kinds of small life near the player, with one pack brain

**Asked:** the Underfall lead, via the coordinator (2026-12-06). Phase 1 needs the
lights and the waders (up to 10, 3-4 m) near the player at once; there is one
`World::pack`.

**Options**
- (a) One pack, both kinds as kinds of one new species. 0 snapshot bytes; the
  lights take critter slots, pay full per-critter cost, share one `Spacing`, and
  their deaths count toward the waders' rout (`pack::killed`).
- (b) The lights brainless: a pure function of the frame, their cell and the
  nearest fighter/hunter, outside the critter table. 0 bytes, O(lights), no `shift`.
  Cannot remember "the player stood still N frames" except from velocity.
- (c) A second pack brain. The critter table is keyed by one species, so a second
  pack means a second `Critters` table: about +1.9 KB against ~0.5 KiB spare. Out.

**Evidence:** researcher read of `critter.rs:67-71,225`, `pack.rs:173,383,685,921,1705`,
`state.rs:1995,3188-3205`, `species/hornback/mind.rs` (no build run).

**Call:** waders are a new species in the one pack, modelled on the Hornback herd
(grazing/alarm in `pack.memo`; `RoutShare`, `LeaderRouts`, `ScatterFrames` 0 if one
loss should not rout them). Lights are (b). Visual-only parts live in the renderer.
Anything that touches play (being seen) is a pure `sim` module with no snapshot field.
The hunter is a pack-less `Monster`. Its taking a wader is new sim code either way
(no creature-vs-critter damage exists). The Phase 1 stopgap is a scripted move calling `pack::hurt` on a
chosen young wader. The general version comes from many lives (§3d, note 0039).

**What would change it:** the lights must be struck, or must carry state that velocity cannot stand in for. Then
they become a second kind in the same pack, with a per-kind `Spacing`. Many lives
lands a cheaper second tier for small life.
