# The Underfall's lake beast (kind 15)

Scope: the Underfall's lake and fall pool, simulation only. Up: [the Underfall](underfall.md).

Owner, 2027-01-02: "swimming should be a nerve wracking moment, so perhaps there is something big and nasty in the water
that starts coming for you if you enter the water ... a calculated choice where you have to judge the distance to the water
thing vs your swim speed, and if you fall from the waterfall climb it becomes a real scary moment even though you don't die
right away." Later: "The water beast wanders around the deep waterways and is faster than you, tracking you any time you are
in deep water." **BUILT in the simulation only** (no sound, no art, not yet seen in the game).

- **What it does now (2027-01-02, wandering):** kind 15 (5.5 m, `breed::world::BEAST_GENOME`, the generated table untouched) **wanders a closed loop
  of the lake's deep water**, `breed::beast::LOOP` (28 waypoints, map metres; about 936 m, **312 s a lap at 3 m/s**, knob `BeastCruise`),
  back out of the water. It is **awake whenever a fighter is on the lake** (box x -170..160, z 390..700) and wakes, and is drawn asleep,
  **where the loop has it at that frame** (`beast::on_loop_at`, a function of the frame alone, like a drift); awake, it keeps to the loop by
  aiming 12 m ahead of the loop's nearest point, so **no byte of the pool** is used and, sent off the loop, it **swims back** (full pace from
  10 m off) and goes on. **It tracks any fighter swimming in deep water (over 1.6 m, feet at the surface), at any distance**: `beast::sees`
  has no radius; shallows, stone and land are never gone for. **It is faster than a swimmer**: `BeastPace` 1.09, **4.2 against 3.85 m/s**.
  **Its strike is short and seen (2027-01-02, after the coordinator's "a teleport")**: its Rush carried it 16.5 m (3 body lengths) and the
  drawn body crossed it in about 7 frames (2.4 m a frame); now `BeastLunge` 3.5 m after a `BeastWind` 34-frame windup (`world::beast_lunge`, on its
  kit only; the kit's own startup if longer), spread over the 11 active frames: **0.68 m a frame at most** (test), 0.07 m a frame (its pace) out
  of a strike. It commits from about 6.5 m of its middle; from there a swimmer cannot outswim windup and lunge. With **nobody swimming it forgets at
  once** (`Brain::lose_track`): it no longer strikes at the shore after he is out. Its record position (`Live::pos`) still steps by the lunge when
  the move ends; the drawn body (`Actor::root`, balls) does not.
  **It strikes a swimmer and nobody else (2027-01-02, review):** `state::bred` drops the beast's blow on a fighter who is not afloat
  (`water::afloat`: over 1.6 m of water, feet at the surface), so a fighter on the pier/bridge, a bank or in the shallows takes **0** from its 5.5 m body
  and 3.5 m lunge even within reach (`it_strikes_a_swimmer_and_nobody_on_a_bridge_or_a_bank`: pier (-17, 587) and bank (-33, 658), a swimmer
  beside it, an hour of chase, 0 lost, beast to 3.2 and 4.0 m of him); a second player swimming the same water is bitten as any swimmer.
  **The pool never rests it** while it is alive and a fighter is on its lake (`Pool::tend` full swap, `on_its_lake`): a beast detouring toward a far
  swimmer is the farthest thing from every fighter and was swapped out and re-woken on its loop (a teleport). With eight awake it holds one slot;
  a newcomer nearer a fighter takes the slot of another awake one, farther off and unseen, never the beast's; if all seven others are nearer the
  fighter than the newcomer, the newcomer waits (true of the quarry's slot too) until the swimmer leaves the lake (`the_pool_never_rests_the_beast...`).
  **Kind 15 is laid only in the Underfall's arenas** (`kinds_of`; the lid's row went to kind 18), so its 5.5 m genome and lunge are by kind safely;
  `kind_15_is_laid_nowhere_but_the_underfall` holds it (a dry arena's hunt tool reading `genome_of(15)` gets the 5.5 m body, no water rule).
  It never gives up a swimmer (the brain's leash, stamina, ceiling and cool-down are off for it, `brain::pursue`). A swimmer it cannot
  swim straight at (over 160 m, or shallows or a solid between, asked for a body's width, `beast::detour`) is gone for **by the shortest of the
  water ways (2027-01-02: the loop plus 14 chords, `beast::CHORDS`, a Dijkstra over 28 waypoints in fixed arrays, `beast::route`) to the way's nearest point to him**, then straight.
  (Before, it went round the loop the shorter way, which for a faller from the middle of the lake led west round the island, away first.) Its centre **holds to 1.6 m of water** (`actor::keep_to_water`: it
  had reached 1.35 m at the apron shore). Bite: `BeastBite` 3.12 makes **311 (a third)**; its lesser lash is 112; never instant death.
- **The water (flood fill, `the_loop_is_deep_water_all_round_and_all_one_water`):** the lake south of z 390 (x -170 to 160) is 1.6 to
  5 m deep, the fall pool (x 0 to 50, z 595 to 660) 6 m and more; north of z 390 it is under 1 m, not the beast's. **4562 of the 4845
  deep 16 m2 cells in the box are one body of water with the loop**; the rest are small ponds. The loop is 2.3 m or more of water within 4 m of
  every point and **touches no solid** at a body's height. **Traps the loop goes round:** the pier (x -18 to 18, z 586 to 598), the stone
  field south of the apron (x 16 to 28, z 548 to 581), a sunken pillar (x -39 to -38, z 572 to 577, top 1.2 m under), an island (x -113 to -86,
  z 590 to 620) and the bridge piers. **The apron's pocket** (x -32 to 16, z 555 to 584) is closed on the east by the stones and the pier and
  is entered from the west only: the loop has a lobe into it, so the beast is seen from the apron (20 m off) and a swimmer there is reached.
- **Seen:** `it_is_seen_from_the_apron...`: awake at frame 0, always in deep water, back out, **in view of the apron 75% of the first minute**
  (and every frame of the first ten seconds), never more than about 85 m off.
- **The seconds a swimmer has (`the_seconds_a_swimmer_has_by_where_the_beast_is`, print with `--nocapture`; first bite, seconds from first
  floating; beast at the nearest, middle and farthest place of its loop to the swimmer):** 20 m out from the apron and floating: **1.9, 43, 49 s**
  (before the short lunge: 4.2, 38, 44); 20 m out and straight back to the way: bitten only if the beast is nearest (1.9 s), otherwise **never**.
  A fall from the climb landing at x -24, -18, -12, -6, swimming for the apron at once: nearest none (x -18: a lash at 0.8 s), middle and farthest
  **never bitten, out in 6 to 8 s**, at most two bites (622) asserted. **The beast closes on every faller (`the_beast_closes_on_a_faller_by_the_way_it_has_to_come`, 2027-01-02, route length -> seconds to within 10 m of a
  floating faller, landing x -24/-18/-12/-6):** nearest 0 (first bite 0.8 to 5 s); **middle 98 to 176 m of way -> 22 to 29 s (bitten 24 to 30 s); farthest 312 to 327 m -> 47 to 68 s**
  (it was 43/49 s at the apron before, and never for the middle-lake faller who swims off). A faller who swims **at once for the apron** is out in 5.7 to 8 s: from the
  nearest it is on him at once (one lash at x -18), from the middle and farthest he is out long before it can close and not bitten (the way is 25+ s off). No closed
  pocket: every start has a way; the lake is one water. The scary moment is the nearest-start swim and the wait for a floater; the far ones are a judgement. **Bites are 2 s apart at the least** (measured
  2.1 to 4.1 s; the rush's own recovery is 51 frames, `two_bites_are_at_least_a_second_apart`). A swimmer with its nose 5.5 m off (middle 8.25 m)
  makes the shallows unbitten; with its middle 5.5 m behind he is bitten.
- **Knobs (2027-01-02, review):** `BeastLead` (12 m, how far ahead on the loop it aims and the step of its way round) and `BeastRejoin` (12 m, full pace
  from this far off the loop) are in the Oven. Geometry, exempt with reasons in `tests/knobs.rs`: `DIRECT_M` 160 m, the body's half width 3 m and the
  three lanes, the 40 m stretch; the 2 m on-loop margin and the 0.5 m probe height are geometry too. The loop's leg lengths are a compile-time table.
- **Cost (`a_chasing_frame_fits_its_share`, release, thread CPU time, least of four runs, prints a `TIMING:` line; 2027-01-02):** the whole `advance` with the beast
  going round to a far swimmer **76 us mean, 228 us worst** (was 109 / 315 on the same clock; budget of one `advance` 347 us); cruising 28 us. **Where it went:** `detour`'s
  `clear_to` (three lanes of `deep_room`, a water lookup each 1.25 m) was about 65 us of the 80 the beast added, in every frame with the swimmer within 160 m; `route` (Dijkstra) was 3 us
  and `nearest` under 1 us, so an all-pairs table was not built (it would add a lazy table for 3 us). **Cut:** the water is asked every 2.5 m (stretch 80 m, `deep_room`'s 32 steps)
  instead of 1.25 m; the seconds tables are identical. **Tried and dropped:** the side lanes on alternate frames (cheaper again, but the farthest-start seconds moved 67.7 -> 58.8 s: a side
  shoal flickers the decision). The squared-distance `nearest` and the const leg table took out about 56 roots per `on_loop_at`/`point_at` and 27 per `nearest`.
- **Cost, second cut (2027-01-02, `no_second_by_a_crowded_home_is_over_budget` failed at home 29, p99 492 us):** a fighter on the shelf is a swimmer the beast sees, so `clear_to` ran every frame with ~190 water lookups, each new to the land's memory (`Land::sample`) as the line turned: 86 of 174 M instructions per 100 frames. Now the lane points are rounded to the metre (`on_lattice`, one per 2 m, 4 m past 32 m), the bed's depth is `Place::land_water` (the land alone, memoised) with stones asked of every 4th point of the middle line only, and the side lanes look for solids 40 m, not 160. `Place::touches` asks a bank at the half metre (the shelf animal pressed on a face looks round it by ~30 ways a frame). 174 -> 103 M instr (-41%). **Tried and dropped:** the same half-metre rounding in `girth::way`'s water probes (-12 M more, but the shelf animal then walked off the lip: `a_walking_animal_never_leaves_the_shelf`).
- **Climb-out:** `underfall_water` (water10): every deep cell within 12 m of a way (734) reaches the way; still passes.
- **Checks:** `crates/sim/tests/underfall_beast.rs` (19 tests: the loop, every chord deep and clear, the closing table, seen, faster, the table, far tracking, shallows and land,
  swims back, determinism and size, a bite a third, cold thread, no frame over a metre, the shallows a body ahead, bites a second apart). **Not verified:** the look of it in the water, a person's read of the
  lunge's tell (34-frame gather, then 3.5 m), the pool's effect on the apron being "quiet"
  ([Underfall fights](underfall.md#why-climb-before-the-fall)), a picture from the apron.
- **Traps for the next reader:** `Live` positions are not kept for a dormant beast, so it is **re-placed on the loop at the wake frame**;
  a test that teleports it must do so after the first `advance` (`put_beast`). The pursuit machinery has no path-finding: round obstacles it
  relies on the loop (`beast::detour`). Knobs: `BeastPace`, `BeastCruise`, `BeastBite`, `BeastLunge`, `BeastWind` (`BeastSees`, `BeastRound`, `BeastLap` are gone).
  Kind 15 stays listed in the lake knot (`homes::KNOTS`) only so its middle and the 70 m to the next knot are unchanged.
