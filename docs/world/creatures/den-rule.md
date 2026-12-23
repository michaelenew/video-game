# What a den rule on the Underfall's main way would do

2026-12-23, for whoever writes the rule in `ecology_place`. `cargo run --release -p hunt --bin opening -- way` (`--west` for the
west way): a Novice, bare hands, no Brackenmaw, put down every ten metres from the foot of the terraces to the fall, and
doing nothing for 20 s. Nothing here was changed.

**All of it is one stretch.** Of 56 stops on the main way 11 are hurt, and every one is in the first 130 m; the bad ones are from (22, 76)
round to (64, 130), the east bank. From there to the fall, and on the whole of the west way (36 stops), nothing touches somebody who stands still.

| stop (x, z) | lost of 1000 | dead at | by |
|---|---|---|---|
| (22, 76) | 708 | - | U32 682, U11 26 |
| (32, 78) | 112 | - | U32 62, U11 50 |
| (42, 80) | 921 | 16 s | U14 395, U32 372, U19 92, U11 62 |
| (51, 82) | 979 | 15 s | U32 496, U14 395, U27 56, U19 32 |
| (54, 91) | 961 | 14 s | U32 496, U14 395, U27 70 |
| (55, 101) | 943 | 14 s | U32 434, U14 395, U19 86, U27 28 |
| (58, 111) | 810 | - | U14 605, U23 205 |
| (61, 120) | 907 | 10 s | U31 440, U14 316, U23 151 |
| (64, 130) | 998 | 18 s | U14 553, U17 240, U23 205 |

| who | what | home | from the way |
|---|---|---|---|
| U14 | huge, hunts, charges: 9.0 m, 290 a blow | (48, 108) | 9 m |
| U32 | huge, hunts, ranged: 6.0 m, 248 from 24 m | (36, 90) | 11 m |
| U31 | huge, browses, ranged, fights: 6.3 m, 242 from 25 m | (84, 108) | 26 m |
| U23, U17, U27 | large grazer 73; medium and tiny shooters 34, 24 | | 8, 19, 19 m |
| U19 | the hunting swarm of 94, 32 a sting | (54, 84) | 2 m |

## The rule, tried by leaving them out

No huge creature that fights at home within N metres of the way:

| N | left out | stops hurt | stops that kill in 20 s | lost, mean of 56 |
|---|---|---|---|---|
| 0 (now) | none | 11 | 6 | 133 |
| 10 | U14 | 10 | 1 | 87 |
| 20 | U14, U32 | 11 | 1 | 58 |
| **30** | U14, U32, U31 | 11 | **0** | **27** |
| 45 | the same three | 11 | 0 | 27 |

- **30 m does it.** Something still comes at a stander at the same 11 stops, small enough to be fought: that is the
  opening's danger kept and its death sentence gone.
- U31 is a browser by its row and is only left out if the rule asks "does it fight" (`mind.hunts()`), not "does it hunt for food".
- Left out is not moved. Where the three go is the rule's other half: the west bank is the walkers' way, below.
- **The swarms** by home: U19 2 m from the way already; U00 (224) 46 m, U05 (57) 51 m, U08 (57) further. "A swarm nearer" would be one
  of those two; this tool leaves out and cannot move, so it was not tried.

## Is it where players go?

Of the 11 Novice walks still in this machine's logs, **2 went through the stretch** (54 s between them, 94 health lost there) and all 11 went by the west
side of x 0, where animals took 1,725 from them over the walks. Weak evidence: most of the 11 were put down by a test start, not at the wreck.
A Champion fighting the Brackenmaw lost 660 to animals at (40, 130), beside the stretch; at (60, 180), on the way past it, 417, though a
stander there is not touched: a fight goes to them and wakes them. (-60, 110) and (-46, 181), 383 and 220, are off the main way.
