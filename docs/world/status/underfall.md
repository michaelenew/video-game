# Underfall lead -- status (ACTIVE, paced)

**Built (offered 2026-12-07, e956074):** the Lip -- the balcony (decision 0005) --
as real ground on `--underfall`: the rock block 120 m over the lake, the way
down (12 ledges, 9 m drops, a 12 m drop beside a slide wall, catch aprons),
the chimney as the only way back up, the basin and lake as land, the Shelf and
stems as boxes. `tests/underfall.rs` (9): every mover walks down to the shore
and up the chimney; the spur and the bare face cannot be climbed (with a
control); falls cost what the comments say.
Checked: workspace tests 2215 pass; versus-check PASS (at 35052d9; later
commits touch only `underfall`); camcheck PASS (route below; cramped 3.2%,
the route clips a wall for 23 frames); step cost on the Lip 4.6 µs release
(stub 6.5, noise); a real headless first frame (`docs/world/lip/built/`).
camcheck route: `underfall "0,10; -10,30; -16,33; 6,49; 11,61; 15,73"`.
**Known:** the game starts the camera along +x whatever the spawn faces (the
real first frame needed SHOT_YAW); the Shelf and fall are not drawn at that
range yet (Picture lead); the rail hides the first 9 m of the way down; eyeview
mirrors east/west.
Earlier: decisions 0001-0003, 0005; story proposals with the owner.
**Shelf composition (12-07, offered, not built):** decision 0006 -- recommend A (Shelf lid carried out over the Lip, 103 m over the eye, the fall through a rent), but with an edge of the Shelf in the first frame; three fresh readers: only A put them under something, none said "land overhead". Pictures `lip/shelf/`.
**Next small step (not started):** the lake's edge (§2d 6:00), to `lip/lake-edge-needs.md`.

## Needs from other seats
- Engine: the start camera should face the spawn mark's facing.
- Picture lead: the Lip's far view (Shelf, fall, Strider, funnel) per the target view.
- Creature lead: walk the ledge hunter against the chimney and the spur when it
  exists; the three small fixes (hunter vs alert herd, "loud move", startle bolt warning).
- Coordinator: Funnel numbers for the Picture lead; sign-off on an irregular shade -- owed, below.
