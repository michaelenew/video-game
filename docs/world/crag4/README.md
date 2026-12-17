# The crag, climbed: porch to the top (crag4)

Built in `crates/sim/src/underfall/spray.rs` (`climb()`, `cairns()`), held by
`crates/sim/tests/fall_way.rs`. Pictures: `--underfall --champion`, `DEMO=0`,
Xvfb and lavapipe, release build, `SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`, from
the fighter's own camera.

**1_wake_facing_fall.png** (default start). The pale stepped crag stands right of the fall,
about 70 px tall. The way up the face is NOT readable here (a ledge is 3.5 m of 83); what
reads is the stair-shaped silhouette, as before.

**2_lake_looking_up_the_crag.png** (from (-62, 545), in the lake, looking up). The climb
reads: the foot ledges and above them a staircase of pillars rising to the right up the
lowest tier, a second row of pillars on the middle tier and a third on the top. The camera
is under the lake's surface, so the crag is tinted and glassy (the old fault).

**3_mid_climb_tier_one.png** (on a ledge of the middle tier, (-76, 616), looking west along
the way). A ledge 3.5 m long in front of the fighter, the next pillar's face on the left,
the wall behind. Dark: the hall is unlit here.

**4_top_looking_at_the_hole.png** (top tier, (-66, 630, 80), facing the hole, pitch 0.3).
**Does not show the hole.** A pale grey bank and dark ceiling fill the picture; I could not
tell what the grey is (the camera may be pushed in by the tier's back). The line from the top
to the hole is proven clear by `the_top_of_the_crag_looks_into_the_hole_in_the_lid`, but
nobody has *seen* it yet. Needs a better-aimed picture.

## Known faults

- `camcheck` on a route up the crag FAILS the bar (cramped 6.6 %, snapped in 1.3 %): the
  walker crosses the gaps between ledges along the floor 30 to 80 m down, and a fighter
  facing the lake has the face behind its camera. Routes along each tier top and the foot
  ledges pass (0 to 0.4 % cramped). Ledges 6 m deep instead of 4 m made it worse (11.8 %).
- A fall from above about 49 m kills (25 damage a metre past 9 m, health 1000): off the
  middle and top tiers to the floor. It does not strand anyone.
- The top tier's top is 36 by 16 m; the middle's is a 9 m strip with the top's ledges on it.
- No art for the ledges (plain stone pillars), and the cairns are single rock boxes.
