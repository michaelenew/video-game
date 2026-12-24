# For Engine: a level swing passes over a short bred body (2026-12-24)

`swing_over_short.patch.txt`, against 5079e765: one condition in `state.rs` (the `Swing` arm
asks `aim::swing_stands` only when there are critters), and a sweep that shows it
(`crates/hunt/tests/over_a_short_body.rs`, prints, asserts nothing). It is the Engine lead's file,
so it is not applied here.

Row 17 (0.55 m tall) against the Dual mage, 40 starts: as it is, 12 won fleshed and 16
thin; with the condition gone, **40 and 40**, 20 blows landed of 48 swung, from 8 of 228. Held
still at 1.5, 2.5, 3.3 and 4.5 m, her autos miss it at almost every pitch from 45 degrees down to
10 up, fleshed or thin; with it gone they hit at every one down to level.
So the flesh was not the cause. It only changed which fights she got lucky in.
