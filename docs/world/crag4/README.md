# The crag, climbed: porch to the top (crag4)

Built in `crates/sim/src/underfall/spray.rs` (`climb()`, `cairns()`, `rim()`), held by
`crates/sim/tests/fall_way.rs`. Pictures: `--underfall --champion`, `DEMO=0`, Xvfb and
lavapipe, release build, `SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`, the fighter's own camera.
Note: `SHOT_FACE` turns only the body. The camera looks where `SHOT_YAW` says (default
+z, north, into the crag); a shot of anything else needs `SHOT_YAW` as well.

**The climb is now a stair** (second pass): 46 ledges, rises 1.4 to 1.7 m, ledges
touching (no gaps, so nothing is a pit under the camera), 3.2 m long, 3.4 m out of the
face on the lowest tier, 8.5 m on the middle (a terrace, so the face is not at the
camera's back), 6 m on the top. Tier 0 runs west from the porch (14), tier 1 east (14),
tier 2 west (11) and up its west side (3). The top tier's setback is 10 m (`TIER_BACK`).
The top's south edge carries a broken rim (two 1 m walls, a gap for the cairn).

**1_wake_facing_fall.png** (default start). The pale stepped crag right of the fall, about
70 px tall; the stair is not readable at 546 m, the silhouette is unchanged.

**2_lake_looking_up_the_crag.png** (from (-62, 545), in the lake). The stair reads at once:
a diagonal staircase up the lowest tier, another across the middle, a third on the top.
The camera is under the lake's surface, so the crag is tinted and glassy (old fault).

**3_mid_climb_tier_one.png** (on the middle tier's stair, (-76, 613, 41), camera looking
east, `SHOT_YAW=0`). The stair climbing away in front of the fighter, the fall (white) beside
it. The camera is clear: nothing stands at its back.

**4_top_looking_at_the_hole.png** (top tier, in the rim's gap, (-68, 632, 80), `SHOT_FACE=-50
SHOT_YAW=-0.85 SHOT_PITCH=0.4`). The fall's water, a white banded column, rises on the right
into the dark lid; the lid's underside with its hanging roots fills the top, its pale rim
(pink mist) runs across the middle. The hole itself does not read as an opening: the hall
above it is dark, so the fall is seen going up into the dark, not a patch of light. That is
what "next is there" looks like from here; a lit hole wants a light, which is not built.

**What the grey bank in the old picture 4 was.** Not the lid or the fall: that picture's
camera was looking north (`SHOT_YAW` unset; only the body had been turned), so it was the
crag's own back and the hall's far wall in mist, with the roof above. The earlier "dark
ceiling" was the lid seen from under, as here.

## Camcheck (route up the crag, 46 stops, a stop on every ledge, stops mid-ledge)

- Before (4 m ledges, gaps, one 3.5 m ledge a stop, route through the pits): cramped 6.6 %,
  snapped in 1.3 %, FAIL.
- After: cramped 0.6 %, snapped in 0.7 %, PASS (a 19-stop version: 0.8 % and 0.5 %).
- The standard route still PASSES.

## Falls

`tuning::fall_free` 9 m, 25 a metre past it, health 1000: a fall past about 49 m kills.
Nothing leaps from the upper tiers into the lake: every drop off the middle or top tier
lands on a lower tier (26 m, about 425 damage), because the tiers step down in 18 m, 10 m
and 12 m shelves, and a 6 m jump cannot clear them. Only the lowest tier's lip is over open
water, 31 m up (about 550 damage, survivable). The top's lake-facing edge carries the rim and
the view is from the gap, set back 4 m.

## Known faults

- The hole does not read as an opening (above).
- The foot ledges (the original four) sit under the lowest tier's stair; their fronts are
  2.4 m strips. The tests land on the strips.
- The stair is plain stone boxes; no art.
