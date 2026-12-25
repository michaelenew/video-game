# Running, against people

The owner, 2026-12-25: *"Pull references for real people running and match that
for acceleration, steady state, and deceleration. This should improve in game
running too."*

**Where the people come from.** 29 recordings of runs, starts and stops from the
Carnegie Mellon motion capture library (subjects 9, 16, 35, 104, 127), read from
the public copy `una-dinosauria/cmu-mocap`. The data used in this project was
obtained from mocap.cs.cmu.edu. The database was created with funding from NSF
EIA-0196217. No recording is in this repository, only what was measured.

**The tools.** `cargo run -p view --example runout -- <out.run>` runs a fighter
in the simulation and writes its drawn joints; `measure.py` prints a row a step
for either; `cycle.py` lays one whole stride of ours over the people's;
`film.py` draws both from the side (`running.mp4`).

| | People | Ours before | Ours now |
| --- | --- | --- | --- |
| Knee as the foot lands, running | 38° | 33° | 38° |
| Knee once the weight is on it | 53° | 17 to 24° | 48° |
| Hips, highest to lowest in a step | 7 % of the leg | 6 %, never below standing | 5 %, below standing |
| Shoulders turn each way | 7 to 11° | 16° | 7 to 10° |
| Trunk, setting off | 22 to 28° forward | 18° | 23 to 25° |
| Knee landing, first steps | 80, 68, 55, 43° | 29, 38, 32, 29° | 45, 64, 51, 42° |
| Trunk, stopping | 12 to 18° back | hardly | about 13° back from how ours stands |

**What is still not a person's.** The recordings run at 3.5 to 4.8 m/s and ours
at 7, so the thigh's height and the heel's fold are opened from the measured
shape by judgement. The game reaches full speed in three frames and stops in
three, where a person takes a second and four steps: the body now shows the
effort, but takes one step where they take four. Changing that is a change to
how the game plays, and is the owner's.
Sideways and backward runs, and the walk, are as they were.
