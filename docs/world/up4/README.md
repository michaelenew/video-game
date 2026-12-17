# Up beside the fall: the crag, its four ledges, the den

Built in `crates/sim/src/underfall/spray.rs`, held by `crates/sim/tests/fall_way.rs`.
Pictures: `--underfall`, champion, `DEMO=0`, Xvfb and lavapipe, release build,
`SHOT_IDLE` with `SHOT_IDLE_EXTRA=200`, from the fighter's own camera.

**1_wake_facing_fall.png** (default start, from the Lip). Right of the fall, a pale,
three-tier stepped mass stands in the mist: a ziggurat against the grey wall. It is the
only pale shape beside the fall, and its steps read as a stair-shaped silhouette. At 546 m
it is about 70 px tall (the fall is about 190). The den mouth and the four ledges are NOT
readable here: they are 6 m of the mass's 83. What reads is "a pale stepped place beside
the fall, higher than anything else near it".

**2_pool_edge_foot_of_climb.png** (from (-100, 560) in the lake, west of the first ledge).
Poor picture: the camera is under the lake's surface (the lake is 3 m deep here) and close to
the crag's flat face. The first ledge shows at the left edge as blue masonry steps.

**3_den_mouth_looking_out.png** (from the porch at (-40, 593)). The porch (blue masonry)
in the foreground, the den's mouth behind the camera's shoulder as a corbelled hole in the
sand-coloured face, the tunnel floor running in. The lake and the Lip are lost in blue haze.

**4_lake_approach.png** (from (-30, 490), 100 m in front, looking up 0.3 rad). Best picture:
the whole crag beside the fall, three tiers, and at its foot a row of four ledges rising
toward the fall with the den's mouth in the face above the last. The stones in the spray lie
in front of the fall's foot.

## Known faults

- The crag has no art: the renderer draws a plain sand box as a flat, unlit slab. It wants
  the Look lead's form (strata, wet streaks, the mouth as a round hole).
- The den's mouth (7.5 x 7 m) is too small to read at the wake spot; it reads from about
  100 m. A light in it (idea 15's warm glow) would carry it, and is not built.
- The ledges are small against an 83 m crag.
- The foot of the climb is 3 m under the lake's surface (the first ledge stands clear
  of it at 0.3 m); the camera is under water at the foot. The lake's own depth, not changed.
- Picture 1's lower right differs from the others in how the Lip's rim is drawn (lavapipe,
  a different frame); nothing of this work is there.
