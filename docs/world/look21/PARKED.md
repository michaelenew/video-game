# Parked at the hold of 2026-12-24 14:20Z

Work in progress, kept here as patches because its branch (look21/small) is only on one machine. Apply with `git am` on the line at 73c48722 or later, in this order.

| patch (docs/world/look21/small/) | state | what it needs |
| --- | --- | --- |
| `wip_climb_out_and_stroke.patch.txt` | hands on the lip, chest, knee, stand; three kicks a stroke, a long glide. Its own tests pass | NEVER SEEN in the game: film it from the fighter's camera, judge it as a person moving; water running off. The climb lasts 8 to 26 frames (0.13 to 0.43 s: `water_out_quick`, `water_out_slow`), perhaps too short to read: Engine asked |
| `wip_kit_columns.patch.txt` | columns gone within 25 m, whole by 40, thin far off (novice.rs, tended.rs) | NEVER SEEN. keep.rs draws columns of its own for eggs and trophies: are the poles in the first view those? |
| `wip_threads.patch.txt` | near the great fall, threads and not the sheet | NOT GOOD YET (`threads_lake_after.jpg`): a ruled level edge a fifth of the way down with sheet above it, perhaps another box of the fall with its own paint; a brown wash at both sides. Better built into the new great fall than mended alone |
| `../roof2/wip_roof2.patch.txt` | the roof's pale bands dim and broken, the slabs unequal and less ruled, inside the triangle budget. Gate PASS 3524 and page clean at ec7ca6fd, on the line 5843e7c1 | NOT OFFERED: dozens of white PINHOLES in the roof (`roof2/pinholes_before_after.jpg`, below), where corners of neighbouring stones no longer meet; they would twinkle in motion. A few are on the line already (above in the same picture; since the roof's cost was cut or before, not traced). Mend: every corner on a shared edge is a corner of both; a test that no edge of the roof is open but its rim; then film the camera turning |

Not started: the dead (stiff heaps, two in one pile, row 4 chalk white, a swimmer dying); the hill's treads as ledges (settled now: they stay); the pods.
