# Stops, round 6: what was built

Rules from `docs/world/stops6-ideas-h.md`: R3 (log bridges) and R7 (sign stands).

## Counts

- **R3 log bridges: 0.** No channel under 6 m with dry banks is crossed by a way.
  The only wet ground is the shallows and the lake (`layout::land`). A scan of the
  land in 0.5 m steps over x -120..120 m and z 0..260 m, by rows and by columns,
  found no such channel. The one narrow run it found is a 0.5 m sliver at a shore
  sample (x -4, z 98), not a channel. The test `no_channel_under_six_metres` in
  `crates/sim/tests/underfall_stops.rs` holds this.
- **R7 sign stands: 10**, one solid each, from 11 clusters of teeming signs (growth
  `BONES`) within 110 m of (0, 80) m, which holds 409 signs.
  - 1 cluster got no stand: the carcass ring at about (1.8, 90.3) m lies on the
    way's walking line, and every spot within a stand-length of it is within 5 m of
    the line.
- **Solids added: 10** (`stops::solids()`), in `plan.extras` after `columns::put`.
- **Pin:** the growth table is unchanged, so `underfall_table` was not re-pinned.

## Where the stands are (map metres, ground height)

| # | at (x, z) | ground | signs in cluster |
|---|-----------|--------|------------------|
| 1 | 26.1, 74.8 | 0.94 | 313 |
| 2 | 25.3, 51.5 | 18.00 (terrace) | 14 |
| 3 | -0.1, 68.1 | 9.00 (terrace) | 8 |
| 4 | 29.2, 75.3 | 0.96 | 6 |
| 5 | 47.8, 59.1 | 9.00 (terrace) | 4 |
| 6 | 52.2, 63.5 | 9.00 (terrace) | 4 |
| 7 | -97.0, 110.4 | 1.83 | 5 |
| 8 | 82.1, 52.6 | 18.00 (terrace) | 4 |
| 9 | -100.8, 124.3 | 1.96 | 4 |
| 10 | -53.0, 117.0 | 1.05 | 4 |

Each stand is a block 1.2 m square, 1.0 m over its ground, sunk 0.5 m. Each is
1.0 m out from the cluster's outermost sign, or a further 2 or 3 m out, or round
the sign, whichever is first clear of the walking line, the hard table entries and
the other stands.

## Tests

`crates/sim/tests/underfall_stops.rs`, all 5 pass:
- `there_are_a_few_stands_and_none_is_a_crowd`
- `every_cluster_has_a_stand_within_four_metres_of_a_sign` (at most one cluster unstood, on the line)
- `every_stand_is_one_dry_block_on_the_ground_it_stands_on`
- `no_stand_is_on_the_walking_line`
- `no_channel_under_six_metres`

Also run and passing: `underfall`, `underfall_columns`, `no_traps`, `fall_way`,
`underfall_table`, `knobs`, and `cargo test --release --workspace --no-fail-fast`
(exit 0).

## Picture

`sign-stand.png`: the Novice (`--underfall --novice`, `DEMO=0`) at (26, 70) m,
looking along +z at stand 1 (`SHOT_YAW` pi/2, `SHOT_PITCH` -0.3).

## Faults

- **The stand is not visible in the picture.** Five framings were tried
  (`SHOT_AT` near stand 1 at four yaws and pitches). In none is a 1.2 m block at
  the reticle, and the bones are not visible either. I did not find out whether the
  stand does not draw, sits where the view does not reach, or whether the
  framing is wrong. The collision and the placement are tested, the render is not.
  This needs a look before the stands are called seen.
- **Five of ten stands stand on terrace tops** (the way down's 9 m and 18 m
  terraces, not the plain). A stand on a landing is a seat above the rubble, but it
  is also a 1 m step on a ledge the way down is walked along. Keep an eye on it in
  play.
- **The carcass ring has no stand** (see above). The route passes through it, and
  the stand is a block, so it is left out on purpose.
- Stands 1 and 4 are 3 m apart on one 313-sign ring. Both are kept because the
  greedy clustering put them in two clusters.
- Bones are the only sign sort in the growth table. The print trail in `signs.rs` is
  a fixed line and is not counted.
