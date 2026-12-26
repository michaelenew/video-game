# Running, against people

The owner, 2026-12-25: *"Pull references for real people running and match that
for acceleration, steady state, and deceleration. This should improve in game
running too."*

**Where the people come from.** 29 recordings of runs, starts and stops from the
Carnegie Mellon motion capture library (subjects 9, 16, 35, 104, 127), read from
the public copy `una-dinosauria/cmu-mocap`. The data used in this project was
obtained from mocap.cs.cmu.edu. The database was created with funding from NSF
EIA-0196217. No recording is in this repository, only what was measured.

**The run is now a person's run** (2026-12-25, later). The owner: *"Looks better
from the side, but from the back is still stiff. Get references for front, back,
and top"*, and then *"If you've got an animated skeleton, why not just use its
animation? It's already the full 3d run animation"*. So `RunForward` and
`WalkForward` are one whole stride each of a recording, on our skeleton
(`retarget.py` writes `crates/anim/src/clips/recorded.rs`): the run is 16_46, at
4.15 m/s, the walk 08_08, at 1.70. What is not the person's: the stride is
stretched to the ground ours covers, the foot's time down shortened, a foot that
is down is held to the floor, and what that person always leans to one side by is
taken out.

**The tools.** `cargo run -p view --example runout -- <out.run>` runs a fighter
in the simulation and writes its drawn joints; `measure.py` prints a row a step;
`cycle.py` lays one stride of ours over people's from the side and `round.py`
from behind and above; `film.py` and `around.py` draw them. To use another
recording, name it in `retarget.py`'s `CLIPS`, run it into `recorded.rs`, and bake.

| Seen from behind and above | That runner | Ours, first try | Ours now |
| --- | --- | --- | --- |
| Hips tip, side to side | 9 degrees | 3 | 11 |
| Hips turn | 18 degrees | 7 | 17 |
| Shoulders turn | 29 degrees | 20 | 33 |
| A foot moves in and out | 12 cm | 0.5 cm | 10 cm |
| A knee moves in and out | 9 cm | 1 cm | 6 cm |

**What is still not a person's.** They run at 4 metres a second and ours at 7.
The game reaches full speed in three frames and stops in three, where a person
takes a second and four steps: `view::lean` shows the effort of both (22 to 28
degrees forward setting off, 12 to 18 back stopping, measured from 104_54 and
104_57), and takes one step where they take four.

**Sideways and back** (2026-12-26). Nobody shuffles at seven metres a second (the
quickest sidestep in the library is 2.7), so a run to the side is the same stride
with the hips turned 55 degrees toward it and the waist wound back, the chest
staying on what it faces. Backward is the stride played the other way, which is
very nearly what people's legs do. Doing it turned up two faults that had been in
the game: a run to the side drew the clip for the other side, so the feet ran
against the ground at twice the body's speed, and a run straight back after a run
ahead (or left after right) kept the first one's legs for as long as it lasted.
`view/tests/presentation.rs` (`legs_turn_round_when_the_run_does`) holds both.
