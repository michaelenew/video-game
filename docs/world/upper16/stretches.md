# The switchback stretch, lookout to 70 m (work in progress, not in the game)

`stretch1..3.rs.txt` are whole copies of `course.rs` with the first 22 line stones replaced. `course.rs` itself is unchanged: none
of them joins the line above, and they fail the course tests. To run one: copy it over `course.rs`, copy `stretch_runs.rs.txt` to
`crates/play/examples/zz_falls.rs`, build `-p play --example zz_falls`, then `TOPY=70.4 zz_falls <first seed> <seeds>`.

Skill 75 from the lookout, 10 seeds, 4 minutes each, same base code:

| | top | falls from the stretch back on the line | ...within 9 m on rock |
|---|---|---|---|
| old coil | 6/10 | 60% of 42 | 60% |
| stretch 1 (best) | 7/10 | 57% of 44 | 82% |
| stretch 2 (easier first hops) | 6/10 | 26% of 19 | 74% |
| stretch 3 (foot's way kept clear overhead) | 4/10 | 61% of 62 | 73% |

Stretch 1 with the unchanged upper line: 68 slips fail in `underfall_line_falls`, lake view 22% (needs 33), six course tests fail.

The search (`search_anneal.py`, over `search_falls.py` and `search_geo.py`) anneals all 22 stones against falls flown by the
game's own gravity. It reads scratch files, so its paths need setting first. Legs came out as an uneven coil that changes its sense.
