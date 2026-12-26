# Line 13: a fall on the main line costs time, not the run (Underfall, 2026-12-21)

## How a fall costs (measured, `tests/underfall_line_falls.rs`)
A fall is free to about 9 m (0 hp), then about 50 hp a metre (10 m 45, 15 m 150, 20 m 275, 30 m 530, 46 m 934).
A body in water 1.6 m or deeper (`water_swim_from`) is never footed: a fall into it costs nothing, from any height.
The lake is that deep only north of z 566; south of it (round the lookout) it is 0.5 to 1.6 m and a fall onto it kills.

## Before (round 12's line, R 10 m, 8.5 stones a lap, 19 m a lap)
Every stone, 8 directions, at rest and with a step's momentum: worst 49 m, 999 hp (stone 52 onto stone 30; also
stone 16 onto the foot, 957). 424 of 1200 falls cost 150 hp or more; about 13 % killed (the Novice wakes at the Lip).

## Now
The line is a **lead-in** of three round stones from the lookout and a **coil**: a pattern of seven stones
(`COIL_SLOTS`, a rest slab and six discs, radius 4.5 m round `AXIS` (-11.5, 573.5)), two laps of it, repeated, so the stone
under a stone is the one a lap before (8 m under: a free fall) and the stone under a gap is the one half a lap on. It stands
by the exit (the lid arrival is the same), so the last hop is one stone. It is tried by its hashes (`try_line`) until
it ends at the exit in 75 stones with room for the branches. Hops are as in round 12 (rise 2.0 to 2.5, gap 2.0 to 4.0,
a resting slab a lap). Branches still leave stones of the line at 36, 72 and 122 m (`BRANCH_FROM`, unchanged); every
branch stone moved with its line stone (the line's stones are all new). Solids: 75 on the line, as before.

## After
At rest, off every stone of the coil in 8 directions (584 falls): 0 fall onto the line or water costs 150 hp or more;
**the worst that matters is the foot's rock under the coil**: 67 of them land on the shore's plates and the arm's boulders,
which are 0.4 to 7 m high, so a fall from the coil onto one is a fall of 20 to 180 m (the plates at (-10.4, 569.9) and
(-1.4, 574.9) and boulder 4 are the ones). That is the Foot's: the plates are a ring hugging the foot and
the coil has to stand over some of them; removing the two under it breaks `no_side_of_the_foot_is_a_wall` by 1.7 m
(NEAR_STEP 5 m), which I did not take. A stumble (2.5 m/s) outward lands in the shallows south or on the shore too
(110 of 592 cost 150 hp or more). A fall from the last stone lands on the bonus branch under it (89 m).
The lead-in (stones 0 to 2, 26 to 31 m) stands over the arm's boulders and the shallows: its worst fall is 453 to 529 hp
(a skill run: 30 m, 529 hp). Tests: `a_slip_off_the_coil_costs_time_not_the_run` (what lands on the line or water: all under 150,
none dead; rock capped at 70), `a_short_hop_off_the_coil_is_not_the_end_of_the_run` (a stumble toward the next stone and
the last), `a_slip_off_the_lead_in_is_a_fall_and_no_more` (under 500, nobody dead).

## Skill (`skill_falls <skill> 5 25 lid`, apron to lid, 25 game minutes, unchanged example)
| | Round 12 line | This line |
| --- | --- | --- |
| skill 100, reached the lid | 3/3, 136 s, 1000 hp | 5/5, 129 s, 1000 hp, no fall |
| skill 75, reached the lid | 0/4 (woke at the Lip after 1 to 21 falls) | 2/5 (134 s, 221 s); 72 falls, 0 deaths, none woke at the Lip; median regain 24 s; worst fall 529 hp (lead-in), next 300 |
The three that did not arrive stopped at y 162, 52 and 48 on "no way on" (the bot's, after falls on the foot), none dead.

## Pictures (Novice's lit camera)
`a_over_the_pool.png`: on a coil stone (y 45.5) looking down at the next stones and the pool (`SHOT_AT=-14.0,569.1,45.5 SHOT_FACE=100 SHOT_PITCH=-0.7`).
`b_up_the_coil.png`: in the water under it looking up (`SHOT_AT=-11.5,573.5,-1.3 SHOT_FACE=90 SHOT_PITCH=0.9`): the surface, not the coil: a poor picture.
camcheck along the coil and lead-in: cramped 0.9 %, snapped 0.0 %, PASS.
