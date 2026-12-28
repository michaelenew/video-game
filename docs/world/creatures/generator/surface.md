# The surface table: animals for open country, searched for threat

The Underfall's search breeds for a dark wet pit, so it keeps many thin legs,
clinging and segmented bodies; a first fight in daylight wants none of those.
This is a **separate** table (`breed::surface`, baked to `breed/bred_surface.rs`):
the Underfall's rows, `bred.rs` and `PLACES` (`MAX_KINDS / PLACES.len()` picks the
committed table) are not touched. Design, ten lines:

1. **Habitat** `surface::SURFACE`: full light, no water, low cover, flat (height 0.15), grazing and prey food on the floor, `roof: OPEN`, hard footing. Scored by the old `habitat::fit`, plausibility and reads (`habitat::judge`), unchanged.
2. **Threat** `surface::threat(g)`, nought to one, read off the genome alone, a weighted mean of six terms (weights are `const`s in `surface.rs`, tuning constants of a search like `habitat.rs`'s):
3. *legs* (3/12): stout walking legs (mean girth) up; each pair past three costs a third; no limbs or a many-legged trunk score nought.
4. *head* (3/12): a head that is a head (a very long neck costs a quarter): not merged, jaw teeth/fangs/maw, `long_head`, `carry`, `jaw` genes; no frill penalty: the owner prefers a full collar ("more triceratops"), which stands behind the skull and leaves the face showing (`flesh::collared`).
5. *weapons* (2/12): one kind of horns, tusks, a beak, spines, or claw or talon tips is full marks (all kinds score alike), minus a sixth for each further kind.
6. *build* (2/12): deep narrow trunk and hump (`narrow`, `hump`), a heavy mass slider; a sail on the back costs a fifth.
7. *size* (2/12): large and huge bodies, the band of `habitat::Band`.
8. **Score** = `(1 - 1/2) * habitat score + 1/2 * threat`; a body below `THREAT_FLOOR` (1/4) is never kept.
9. **Vocabulary**: every body has `menace.flesh` on (the flesh gene: a body wears the taper the 24 fleshed rows do); the menace genes vary at `RATES_MENACE`; the old table has them all off.
10. **Table**: best per cell, 24 kept, at most four of one build (stance, pairs, head kind, tail, which weapons); `breedcheck`-style bin `surface` writes `bred_surface.rs`; `tests/surface.rs` holds its properties, and an ignored test that the committed file is what the search writes.

## Owed (not built): a rear-and-slam move

The owner on the first hunt's quarry (2026-12-27): a front-heavy animal with large shoulders and smaller hind legs "may (may) rear and slam too". A possible move after its charge: rise on the hind legs, then bring the forelegs and the weight down in a slam at the fighter. For the fight's move list only; nothing is built, and the quarry keeps its one flash until the owner says.
