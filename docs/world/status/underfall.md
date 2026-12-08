# Underfall lead -- status (PARKED: start dense and the rent torn, WIP saved)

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

**Start dense (12-08, branch `dense`, not pushed):** the owner's rule, "330 m is far too many". The Lip is 45 m over the plain (was 120), the way down is a landing and three ledges (was twelve; drops 9/9/9/9/8 m, all free; the 12 m slide drop went), the lid came down with it (`SHELF_UNDER` 150, top 205: 105 m over the Lip, 65 m over the Strider's head; the Funnel's sag is 65 m, not 145), the herd is homed at (0, 125) in a new near-shallows bowl (lake grows toward the foot, the deep water and the great fall are where they were), carcass (52, 70), prints (46,74) -> (-2,100), cover (outcrops and reeds at z 89-99), a small fall site ("the spill", a rock rib x 44..50 on the Lip face, water to be drawn). Run speed 7.0 m/s; spawn to the cover ~23 s for every mover. First frame: the lake, the lit pool and the herd (101 m, 24 degrees down) are in the one picture; start pitch is now -0.18 (negative looks down; at the old 0.07 the Lip's turf edge hides the herd). Light: sun unchanged; lid 150..205 through the rent lights z 295..555, x -120..120. Not done: the ledges are still boxes; the spill is a water box like the great fall; the rent outline is the other worker's.

**Slice offered (12-07, 8eb73f9):** walkable end to end Lip -> fold -> carcass -> shore cover in the sim (every mover, tests). Combined first frame (new spawn + sun behind the Lip): `lip/built/slice_both.png` -- the basin is still haze-white (it was before the sun moved too, `slice_first.png`), so the lake, the lit pool and the herd are not seen; and a red bar crosses the middle of the frame at the horizon. **The blind playtest did not run**: the `blind-playtester` agent was refused at spawn ("zero tools: unrecognized [mcp__play__command]") -- the rig's inline `play` server does not load here.

**Parked (12-08 03:05, usage limit; resets 02:30 UTC next window):** both builders stopped mid-work, untested. WIP kept as `lip/wip/dense.patch` (start dense: low Lip, herd at the foot; game test `forms::the_lids_mouths_are_the_falls` was failing at the stop) and `lip/wip/rentshape.patch` (the rent as one torn outline, `underfall/rent.rs`, lid boxes and light pool following it, `tests/rent.rs`). Their worktrees (branches `dense`, `rentshape`) are intact; resume them, then merge dense first and the rent onto it.

## Needs from other seats

- **Creature lead (start dense, 12-08):** `HERD_HOME` is now **map (0, 125)** (was (0, 352)): `sim::underfall::HERD_HOME`, used by `stock`. The herd's room is the near-shallows bowl, knee deep (0.7 m), about x -30..30 by z 100..160 (48 x 40 m round home, open water, no solid in it); dry bank behind it from z 100 back to the foot, with cover (rock outcrops x -13..-2 and 10..23, reed stalks x -31..-16) at z 89-99, 26-37 m from home, outside the room. **The hunter's take should happen in the shallows round (0, 125)**: 101 m and 24 degrees below from the Lip's spawn (reads as animals, not specks), 77-93 m from the landing and the first ledge, ~25 m from the cover. The stampede along the near shore runs z 100..160 with the bank to the east (x 30..) and west; deep water starts z ~395. Nothing else in sim refers to 352 now (tests use `HERD_HOME`).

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
