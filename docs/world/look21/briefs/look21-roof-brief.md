# The roof: its cost first, then its look

Read /home/user/video-game/target/look21-common.md first; it binds you. On the line since 08:14Z (offer 22). Look at docs/world/look20/roof/README.md and 5_ledge.jpg, 5_up.jpg. NO new detail before 1 is done.

1. COST. Now 305,500 triangles, 886,000 vertices (before the rock: 129,600 and 347,000), 2.3 s to build natively (before: 0.72); frame time and the browser's load never measured.
 TARGETS (the lead's): at most 160,000 triangles and 450,000 vertices; at most 0.8 s to build natively; in the browser no more than 1.5 s over the roof before the rock; frame time from the ledge and looking up within 3% of d9c5579a's, in at least five alternated runs.
 Measure first: where do triangles and time go (lattice, partings, lips, cracks, behind the walls)? Then the likely savings: rock nobody can see from any standing place gets big flat triangles; partings only within about 250 m of where players go; neighbouring vertices of one flat face shared; the noise worked out once a corner and not once a triangle. The picture from the ledge and looking up may not get worse.
2. LOOK, the coordinator's faults: looking up, the slabs are big flat polygons with ruled edges, plates more than weathered rock (chip the edges, vary the sizes, a few rounded and stained; do it by moving corners, not by adding them); the two pale bands left and right read as painted stripes (break them: lit only where the lip turns down, none for stretches); the far strata break into dots: film it with the camera turning and see whether they crawl.
3. Roots from `geology::ROOTS`, joined to the trunk's boughs (which now split into ribs at the top); combs and curtains told apart from the ledge.

LEAD, 10:15Z: only part 1 (COST) now. Do not touch the look but to keep it: 5_ledge.jpg and 5_up.jpg are what it must still look like, hard edges, cracks and all. If a target cannot be met without the picture suffering, stop at the best you have and say what the next cut would cost the eye.
Ideas for where it goes: the far walls and everything behind them; the lattice where a slab is flat (a flat stone needs its outline only); both faces of partings; the crystals' blades at far range. Build time: is it one thread at load? The noise is worked out again for each triangle corner?
MEASURE FRAME TIME with ./scripts/profile.sh (its header says how) on the software renderer: d9c5579a against yours, alternated A B A B, five of each, from the ledge and looking up; median and spread. A figure on this machine is a comparison only; say so.
BROWSER: how long the page takes from the start to the first picture, d9c5579a's roof against yours: time it in headless Chromium the way scripts/web-smoke.sh loads it (WEB_ROOM=0 WEB_QUERY='underfall&novice'), three loads each, alternated. A page load of your last commit, clean, is part of the job.
A mesh with no vertices stops the browser: make a test over every roof box, lid and crack that none is empty.
