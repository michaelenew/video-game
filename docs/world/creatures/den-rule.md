# What a den rule on the Underfall's main way would do

## Done (2026-12-23)

**The rule.** On the Underfall, no huge creature that fights at home has its den within 30 m of a way through the place: the main way first, and
the other way and the west way too. It is the last step of the placement (`WAY_OFF` in `crates/sim/src/breed/ecology_place.rs`): what the
older rules put too near is moved, and nobody else moves for it. The ways are read from the place's own layout, not from a copied list.

**Who it asks about.** "Does it fight", not "does it eat meat". `Mind::hunts()` says yes for a browser with no fear in it, so U31 is caught. It says no
for a scavenger that guards a den and for prey, though both fight when they are huge (no fighter is big enough to frighten them), so the rule asks a
little more: `fights_at_home`. Nothing in today's table needs the extra.

**Where the three went.** Open, dry, level ground up the crossing, with nothing standing near it and room round it to be fought in, and
45 m or more from any other huge den. All 33 kinds still have a home; the other 30 did not move.

| who | was | from the main way | is now | main way | nearest way | why there |
|---|---|---|---|---|---|---|
| U14, the charger, 9 m | (48, 108) | 9 m | (174, 342), the strip on the far east shore | 124 m | 57 m, the other way | hunters keep east of the basin's middle, and this is the only open ground there |
| U32, the hunter that spits | (36, 90) | 11 m | (-102, 222), the west meadow | 153 m | 72 m, the west way | the meadow's nearest corner to where it feeds; the east strip has room for one |
| U31, the browser that spits | (84, 108) | 26 m | (-102, 270), the same meadow | 150 m | 72 m, the west way | clear of the ways; 48 m from U32 |

**Before and after** (`opening -- way`, a Novice who stops every ten metres and does nothing for 20 s):

| | stops hurt | stops that kill | lost, mean |
|---|---|---|---|
| main way, before | 11 of 56 | 6 | 133 |
| main way, after | 11 of 56 | **0** | 27 (worst stop 445) |
| west way, before and after | 0 of 36 | 0 | 0 |
| other way, before | 3 of 50 | 3 | 55 |
| other way, after | 3 of 50 | 0 | 17 |

The smaller hunters by the way are where they were (U19, U27, U17, U23, U11). Homes within 45 m of (40, 85) went from 8 to 6, of (60, 100) from 9 to 6.

**What it costs.** The west meadow is wild ground now: a Novice who stands on U31's den loses 924 of 1000 in 20 s, where nothing touched them before.
U14 is far from where it feeds, which nothing in the game reads yet.

`tests/ecology.rs` holds the rule and fails on the old table. The table is written by `cargo run --release -p sim --bin ecology`.
[`marks.md`](marks.md) names dens by rows from an older table; none of the three leaves a mark.

## The evidence, as it was written before the rule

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
