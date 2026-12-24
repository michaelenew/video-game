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
Engine mended it (3c009e41).

# Sixteen more (2026-12-24)

In: 0, 3, 6, 8, 9, 10, 11, 15, 16, 20, 21, 23, 25, 26, 30, 32, beside 7, 17 and 24, whose boxes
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
**0 and 8 are swarms: in the basin the game draws each member as one small box, so nothing of this is seen on them**;
only 8's herd on the lid is drawn whole. 9, 10, 11 and 16 are half a metre long.

**Fights**: see the next section; the table that stood here was measured before its rules.

# What it throws, and how far it strikes (2026-12-24)

Fleshed, some kinds hurt more. **It was not the reach of their blows; it was which move they chose.** A creature
picks among the moves it has measured as reaching you, and it measured them on its fleshed body.
Row 29's back kick touches nobody beside it, but its new hips did, by 8 cm: it threw that instead of the swelling it used
to throw there. Row 32's swelling no longer went all round it by the measure, so it spat and bit.

Three rules, for every fleshed kind:

- **It chooses as its plan does**: its reach, its sides and its length are measured on the tubes (`brain.rs`).
- **A hip strikes nobody** (`strike.rs`). A kick had been landing with it.
- **A bite goes no further than the plan's.** The muzzle had taken it 0.08 to 0.32 m further (rows 4, 7, 17,
  20, 32); the neck is thrown that much less.

And one for the look: **a grazer's low head is drawn back up its neck** by the length of its muzzle (6, 9, 25).
Row 25 has its head in the land for 3.2% of the time now, from 8.6; as tubes, 3.0.

Rows 7, 17, 24 and the waiting 4 and 29 keep every box at rest. In a move, a bite or a rush of 7, 17 or 24 ends 0.01 to
0.26 m shorter.

**Fights**, 160 a cell: 20 starts from 5 to 43 m, each with eight different rolls of the creature's own mind, tubes ->
flesh, the Reaver's Reave mended in both (`next/reave_stooped.patch.txt`, not in the game). Seconds, then damage
taken; all won unless it says. Nobody lost. A star is a change past three standard errors.

| Row | Champion | Reaver | Elementalist | Dual mage | Blood mage |
|---|---|---|---|---|---|
| 3 | 10->10 / 13->15 | 12->12 / 24->27 | 6->6 / 0->0 | 160->159 won, 32->32 / 6->11 | 10->12 / 2->3 * |
| 4 | 10->10 / 8->3 * | 14->15 / 9->8 * | 15->15 / 0->0 | 39->40 / 1->1 | 9->8 / 3->1 |
| 6 | 8->8 / 16->14 | 11->10 / 1->0 | 10->9 / 0->1 | 25->27 / 9->9 * | 10->10 / 1->0 |
| 7 | 11->9 / 13->11 * | 14->14 / 96->41 * | 12->12 / 11->5 | 160->159 won, 42->41 / 9->5 | 9->8 / 7->3 |
| 9 | 8->8 / 0->0 | 13->13 / 1->1 | 4->4 / 0->0 | 147->150 won, 26->24 / 0->0 | 8->7 / 0->0 |
| 10 | 9->9 / 3->3 | 19->19 / 2->3 | 3->3 / 0->0 | 159->160 won, 24->23 / 2->2 | 8->7 / 0->0 |
| 11 | 159->160 won, 11->10 / 36->31 | 158->159 won, 24->25 / 38->41 | 5->6 / 1->1 | 159->160 won, 39->41 / 19->22 | 7->7 / 1->2 |
| 15 | 8->7 / 6->9 | 11->11 / 0->3 | 13->13 / 1->0 | 25->25 / 0->0 | 8->8 / 1->1 |
| 16 | 12->12 / 25->30 | 27->27 / 22->27 | 3->3 / 0->0 | 157->158 won, 45->47 / 25->27 | 10->12 / 4->4 |
| 17 | 8->7 / 36->35 | 12->11 / 44->36 | 5->5 / 27->27 | 159->157 won, 27->28 / 152->169 | 7->6 / 1->1 |
| 20 | 8->9 / 11->14 * | 14->16 / 6->5 * | 10->10 / 0->0 | 35->37 / 2->2 | 10->10 / 6->3 |
| 21 | 8->8 / 23->32 | 15->14 / 14->7 * | 4->4 / 0->0 | 22->23 / 28->25 | 8->9 / 0->3 |
| 23 | 10->10 / 15->11 | 15->15 / 6->5 | 5->5 / 0->0 | 37->37 / 13->6 * | 12->11 / 4->3 |
| 24 | 11->11 / 13->36 | 17->16 / 16->12 | 5->5 / 0->0 | 160->158 won, 35->36 / 3->4 | 12->12 / 5->5 |
| 25 | 8->8 / 0->0 | 13->13 / 0->0 | 6->6 / 0->0 | 32->32 / 0->0 | 88->120 won, 67->49 / 0->0 * |
| 26 | 17->17 / 172->146 | 24->23 / 64->48 | 10->11 / 15->18 | 61->62 / 74->81 | 15->15 / 35->39 |
| 29 | 11->10 / 99->125 | 17->18 / 94->147 * | 6->6 / 0->0 | 43->44 / 42->33 | 9->10 / 19->10 |
| 30 | 7->7 / 10->10 | 9->9 / 5->4 | 5->5 / 2->2 | 25->25 / 5->13 | 7->7 / 3->3 |
| 32 | 11->11 / 76->54 | 17->17 / 15->25 | 8->8 / 61->68 | 157->157 won, 53->52 / 64->50 | 12->10 / 66->35 |

**Earlier numbers were one roll of the dice each.** Forty starts on one seed called row 20 against the Champion a
quadrupling (8 -> 29); over eight seeds it is 11 -> 14.

**Row 29, still**: the Reaver takes 94 -> 147. It is all its flash of light, begun as often as before (393 -> 403),
no wider, and landing 224 times, from 143. **That is the script's dodge, not the body.** It dodges three frames
before a move's first striking frame and cannot be touched for twelve; the flash strikes on its twelfth, so a dodge
made on time is caught every time, and only one made late, out of a swing, gets through. Fleshed, she is more often
free to dodge on time. The answer to a flash is to back off, and the script never does.

**Row 25 and the Blood mage.** She follows it at its own speed, 3.7 m/s, and swings at where it was a quarter of
a second ago, so she is short for as long as it runs, fleshed or not. As tubes she won when it ran into the rock eight metres
from its home and stood there; fleshed, it often got past. Now she wins 30 of 40, from 26 as
tubes.

## 14 and 28 in, on builds of their own (2026-12-24)

Under today's outline and its floor of 150 (`numbers.md` section 8): 28 has bare legs under a full body, 14 a trunk of
even depth. 31's passes too and waits for its skin. 14 is on the floor exactly: a change to it or to 25 may tip it.
160 fights a cell from 20 starts (the dice changed nothing here, so read it as 20). Won; seconds; damage taken, thin -> fleshed:

| | Champion | Reaver | Elementalist | Dual | Blood |
|---|---|---|---|---|---|
| 14 | all; 13 -> 14; 93 -> 136 | all; 24 -> 25; 59 -> 62 | all; 11 -> 10; 8 -> 40 | all; 77 -> 78; 393 -> 44 | all; 11 -> 11; 47 -> 41 |
| 28 | all; 12 -> 14; 87 -> 103 | all; 23 -> 23; 204 -> 179 | all; 7 -> 8; 50 -> 12 | 20 -> 19 of 20; 52 -> 55; 331 -> 363 | all; 16 -> 16; 2 -> 20 |

14 on the Dual mage: its swallow caught her in 640 of 1192 where she stands to cast, 8.5 to 8.9 m off; it now ends at
8.4 m and catches her in 8 of 1160. 14 on the Champion: its swelling lands more (128 of 248, then 264 of 328).
The one 28 did not finish against the Dual mage ran out of time; nobody lost.
