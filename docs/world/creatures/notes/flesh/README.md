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

# Sixteen more (2026-12-24)

In now: 0, 3, 6, 8, 9, 10, 11, 15, 16, 20, 21, 23, 25, 26, 30, 32, beside 7, 17 and 24, whose boxes
are what they were to the last digit. **Waiting for a skin: 4 and 29.** `sixteen_more.png`, before over
after, each at its own scale; `sixteen_more_15m.png`, the six largest at their size on screen at 15 m.
Every pair is still 150 apart in outline or more, with 4 and 29 in and with them out; the least is 152 (7 and 14).

**On the first settings five looked worse or no better** (6, 8, 21, 30, 32), and most of the splayed
ones had blocks hung at the hip. Six rules were added, each for every kind built so:

- a leg held out to the side has a haunch no deeper than it is long; a flier's are lighter;
- a trunk broader than it is long is a dome, not a stair with its tallest step behind the head;
- a head carried high looks ahead and not at the sky, less as the neck is thrown back;
- a sail or a ridge stands clear of the deeper back, and a shell on a level back covers it;
- a many-legged trunk's legs have thighs and shins;
- a magic marking on the back keeps to one piece of the trunk through a move (row 21's jumped).

**What each reads as.** Better, plainly: 3, 6, 9, 15, 20, 21, 23, 26. Better: 11, 16, 25 (its abdomen is
untouched), 32. Little changed: 10, and 30, which is still a box on four stubs with a muzzle.
**0 and 8 are swarms: the game draws each member as one small box, so nothing of this is seen on them**, and
their fights are the same but for a blow or two. 9, 10, 11 and 16 are half a metre long.

**Fights**: the scripted hunter, 16 starts from 5 to 44 m, tubes against flesh, **with the short-body swing
mended in both** (`next/swing_over_short.patch.txt`, not in the game when this was written). No fight was lost.
Where 40 starts moved past chance:

| Kind | Class | Won | Mean time, s | Damage taken |
|---|---|---|---|---|
| 25 | Blood mage | 26 -> 15 of 40 | 53 -> 90 | 0 -> 0 |
| 32 | Blood mage | all | 11.5 -> 7.9 | 53 -> 9 |
| 32 | Dual mage | all | 49.8 -> 53.7 | 79 -> 145 |
| 21 | Reaver | all | 87 -> 92 | 188 -> 67 |
| 20 | Champion | all | 8.0 -> 8.6 | 8 -> 29 |
| 6 | Dual mage | all | 23 -> 27 | 9 -> 11 |
| 29 (waiting) | Reaver | all | 16.2 -> 19.3 | 102 -> 203 |
| 29 (waiting) | Champion | all | 11.0 -> 10.3 | 105 -> 146 |

Row 25 runs away; the scripted Blood mage follows it swinging just short, and is short more often now.
**The Reaver does badly against the smallest with either body**: 3 to 25 of 40 against 9, 10, 11 and 16, on the clock.

**In the land**: row 25 has its head in a slope for 8.6% of the frames, from 3.0 (up to 1.15 m, its head hangs
low and is longer now); row 15 for 4.1%, from 2.0. None of the ten larger ones went into rock for more than 0.4%.
