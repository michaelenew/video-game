# Underfall lead -- status (ACTIVE: start dense; the rent torn)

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
**Slice built (12-07, "the first ten minutes as ground, Lip to herd"):** spawn moved to z 23.8 (1.2 m from the face; the camera starts 7 degrees left of straight out and 0.07 rad down so the herd is not behind the fighter's legs and the turf is the bottom fifth, `slice_first.png`; in the real frame the basin is haze-white and no herd is drawn -- fog, a Look call). The way folds back (Q6): leg A out (1-5), a 16 m hairpin ledge east (6), leg B back toward the face (7-8, the rim above in sight, the herd behind the ledges you came down), a 16 m turn east (9), leg C out toward the small fall (10-11); the foot is at (50, 97), the carcass (ribs, solid) at (58, 112) is the first sign and the prints start by it. Shore: two 2 m outcrops and five reed stalks 30-36 m from the herd's home, outside its room; 196 covered stand points at 25-40 m (`tests/underfall.rs`). Drops: all 9 m (free) but the 12 m at ledge 3 (75 of 1000, 0 held into its slide wall). camcheck PASS (0 jumps, 0 snaps, 0 walls cut, 0 eye in land, cramped 2.5%). Step cost, release: Lip 45.6 us, mid-way 44.8, shore 47-48 (herd alone 38-39).
**Sun behind the Lip (12-07, merged 4778dfa, not passed by eye):** the rent's light was landing on the meadow (x -218..-2, z 28..319). Giving the Underfall its own sun (0,14,-12.6) in `game::arenas::sun` moves the lit patch onto the lake (x -120..120, z 366..626, the fall's foot inside); the other two fixes (move the rent 340 m, flood the meadow) cost the first frame or the herd's shore. Nothing in the sim changes. But the real frame (`lip/built/sun_behind.png`) shows the basin as a white haze: the lake and the lit pool cannot be seen, and the Lip's turf goes bright. To judge again after the new spawn; the Look lead's eye wanted.

**Slice offered (12-07, 8eb73f9):** walkable end to end Lip -> fold -> carcass -> shore cover in the sim (every mover, tests). Combined first frame (new spawn + sun behind the Lip): `lip/built/slice_both.png` -- the basin is still haze-white (it was before the sun moved too, `slice_first.png`), so the lake, the lit pool and the herd are not seen; and a red bar crosses the middle of the frame at the horizon. **The blind playtest did not run**: the `blind-playtester` agent was refused at spawn ("zero tools: unrecognized [mcp__play__command]") -- the rig's inline `play` server does not load here.

**Now (12-08, building):** two owner rules. (1) Start dense (ahead of everything): a much lower Lip, a few ledges, the lid lowered to stay ~100 m over the eye, the herd's home and shallows brought to the foot of the way, cover/carcass/tracks/small fall/chimney foot/first fold inside a 20-30 s walk; the herd's new home will be posted here for the Creature lead. (2) The rent as one torn outline in `sim::underfall` (data), the lid's collision and drawing following it, the falls from notches, the light pool the same shape -- touches `game::forms`/`stream`/`lightwell` and `look::lightwell` (the Look lead's files), kept to the lid and the pool. The sweep for boxes/lines/discs waits until the dense layout lands.

## Needs from other seats

- **Rig:** `blind-playtester` cannot be spawned from the Underfall session: its tool `mcp__play__command` is not recognised (the inline server in `.claude/agents/` did not load). `target/release/play` is built.
- **Look lead:** the basin below the horizon is white haze in the real first frame with or without the new sun (`slice_first.png`, `slice_both.png`); r4_first (before the growth pass) showed the lake. The lake, the lit pool and the herd must read from the Lip.
- **Picture/HUD:** a red bar with a black underline spans the middle of the `--underfall` first frame at the horizon (x 254..1026, y 495..515 at 1280x760). What is it? It hides the shore.
- **Play tool:** observation lists the herd at a constant `d181.0` when it is ~330 m off (a range cap?).

- **Look lead:** the Underfall's sun is now behind the Lip (`game::arenas::sun`, your file -- moved for the rent's light, see above). With it the basin reads as white haze in the first frame (`lip/built/sun_behind.png`). Is that the haze/shaft gains, or the sun's glow in front of the eye? Keep any sun whose z is below -0.88 per unit of height, or the light leaves the water.
- Engine: the start camera should face the spawn mark's facing.
- Picture lead: the Lip's far view (Shelf, fall, Strider, funnel) per the target view.
- Creature lead: walk the ledge hunter against the chimney and the spur when it
  exists; the three small fixes (hunter vs alert herd, "loud move", startle bolt warning).
- Coordinator: Funnel numbers for the Picture lead; sign-off on an irregular shade -- owed, below.
