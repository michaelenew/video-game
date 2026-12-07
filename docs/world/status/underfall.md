# Underfall lead -- status (ACTIVE: building the Lip-to-herd slice)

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
**R2 built (12-07, offered, 75ff0f3):** the coordinator called R2; the Shelf is sim ground over the Lip -- lid underside 230 / top 285 from z 60, in 4 pieces round the rent (x -120..120, z 110..420), stems to 230, the great fall stand-in z 422..434, a second at x 50..58; ledges, aprons, chimney untouched. Strider head clears the underside by 145 m. The Funnel's sag is now 145 m (230->85): ~19° over the same run-out, ~36° needs ~220 m (Look/Stem call). camcheck PASS, cramped 3.2% unchanged (with look-down 130 on each stop; the default lands the route on the lid top). Step cost 5.7 µs release (noisy vs 4.6). Workspace 2216 pass, versus-check PASS, fmt clean. Real first frame `lip/built/real_r2.png` shows **no lid, rent or fall** -- the renderer does not draw the Shelf at that range, so the roof is checked in the sim only; the sketch `real_r2_sketch.png` shows the intent.
**Now (12-07, building):** the slice the coordinator set -- spawn at the Lip's edge (start camera sees the lake), the rent's light onto water, the way down as a walk (Q4, Q6, fall costs by intent), the shore as cover at 25-40 m from the herd; then a blind playtester Lip to herd. Workers: one builder (ground), one designer (where the light lands).

## Needs from other seats
- Engine: the start camera should face the spawn mark's facing.
- Picture lead: the Lip's far view (Shelf, fall, Strider, funnel) per the target view.
- Creature lead: walk the ledge hunter against the chimney and the spur when it
  exists; the three small fixes (hunter vs alert herd, "loud move", startle bolt warning).
- Coordinator: Funnel numbers for the Picture lead; sign-off on an irregular shade -- owed, below.
