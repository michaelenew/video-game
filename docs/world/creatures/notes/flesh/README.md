# Bodies with flesh: the first four (2026-12-24)

`breed/build/flesh.rs` reshapes a built body: thick thighs and thin shins, haunches and
shoulders, chest, belly and hips, a narrowing neck, a muzzle. The box drawn is the box
hit. In: rows 7, 17, 24. Row 29 is made for it and waits for its skin (`FLESHED`).
`bred_flesh` in the Oven turns it all off.

`four_at_15m.png` is the size on screen at 15 m; `four_close.png`;
`four_silhouettes_one_scale.png`, before and after.

**Row 7, before and after**: seen area from the side 5.03 -> 5.54 m2, from the front 6.05 ->
6.23 (without the frill 3.48 -> 4.57). A level swing meets its side 0.56 m further
out (0.61 -> 1.17), its front the same (2.02 -> 2.03), its rear nearer (0.54 -> 0.35). A shot
from ahead has 2.75 m to hit, from 1.83. 24 fights each: Champion 10.9 -> 9.2 s, Reaver
13.9 -> 14.4 s, all won.

**What stops it going further**: every two kinds of a place must differ by 150 in a thousand
in outline (`tests/generate.rs`). Row 7 is 152 from row 14: rear haunches 1.3 times what
Look saw, where twice was asked for, and the frill 83% high, where 75% was. **All 33 on
these settings: 19 fall under 150**, the worst at 71. So the rest need more than a
recipe: flesh as a gene, off for the cast, with the table chosen again on fleshed bodies.

**Kind 11's** four extra boxes are the wing's, folded in 4 and open in 6; mended by the flesh pass
when it is fleshed. Wood rows 38, 54, 59, 60 do the same.

**Row 17 and the Dual mage** (asked for by the coordinator; the scripted hunter, one fight from each metre
5 to 44, `bredfight --kind 17 --class dual --from 5,6,...`):

| | won | clock ran out | she dealt nothing | blows landed, mean |
|---|---|---|---|---|
| thin | 16 of 40 | 24 | 1 | 13.0 of 206 |
| fleshed | 12 of 40 | 28 | 15 | 8.3 of 228 |

Champion and Reaver win 40 of 40 both ways, a little slower (7.4 -> 8.1 s, 10.6 -> 12.1 s). So
the clock was most of it already, and the fuller body adds something of its own: in 15 fights
she swings about 270 times and touches nothing, while it begins three moves or fewer in 18. It
shows 0.77 m to a shot from the side, from 1.13. **Answered,
05:25Z**: not the flesh. A level swing passes over any short bred body when there are no critters about
(`state.rs`, the `Swing` arm); with that condition gone she wins 40 of 40, fleshed or thin. The
Engine lead has it (`notes/next/README.md`).
