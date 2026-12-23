# Can a swimmer keep the Brackenmaw at a distance? (2026-12-23)

For the owner's choice.
`cargo run --release -p hunt --bin waterfight -- --keep --seeds 10`, and `--calm`.

**In short.** Not as the game was: with its pounce mended, somebody who swam away
and stayed in deep water was killed in nearly every fight, at 0.75. Now, with three
knobs set for it over water, somebody who keeps swimming and dodging lives 98
times in 100, and somebody who stands and trades dies in three classes of five.
Set from a bot's table, for the owner to overrule; nobody has played it.

**Three faults came out of this; the first and last are mended.**

1. *The pounce missed everywhere past 327 m down the map.* A creature's aim is
   kept in centimetres in sixteen bits, which stopped at 327 m; the Underfall
   runs to 960 and the deep of the lake is at 330 to 450. There the pounce, and
   its mark on the floor, lay tens of metres behind it. Mended
   (`Monster::aim_at`, `tests/maw_swims.rs`). **Every fight in the deep
   measured or walked before this had no pounce in it.**
2. *A hurt creature swings at nobody.* `Monster::appetite` scales a move's score
   by how well the distance and angle fit, then adds "wounded animals commit
   harder" **unscaled**. From 1% of its health gone, every move that does damage
   scores over nothing at any range, so it stops and swings at the air. Every
   creature of that brain has the line, on land too; only the Brackenmaw was
   measured. The Creature lead
   has mended it (4db2ba26, their own offer), and the first table is with that in. Moves begun with her over
   16 m off, of all begun, a fight, at 0.75: Champion 30.3 of  51.9, Shadow Reaver 27.6 of  51.5, Elementalist 35.9 of  82.5, Blood mage 15.5 of  28.8, Dual mage 24.6 of  38.9. With "Aggression when
   wounded" at 0: none in any fight.
3. *The pounce landed at height nought.* On land more than about 2 m up it passed
   under a fighter's feet. It lands now at the height it stands at.

## What is set, provisionally, for the owner to overrule

The rule asked for: a mover who keeps swimming and dodging lives most of the
time, and one who stands and trades does not. Set on the Brackenmaw, over water
only, each a knob of its own (F7, Brackenmaw, "water"):

| Knob | Was | Is |
| --- | --- | --- |
| Afloat, moves at (x its pace on foot) | 0.75 | **0.55** |
| Afloat, waits this long between pounces | the move's own, 6 s | **12 s** |
| Afloat, a pounce is wound up this much longer | 0 | **45 frames** (1.25 s in all) |

Its mark on the floor is set as the windup begins, so the longer windup is time
to swim out from under it.

Each cell: **fights lost of 20; health she lost**, with all three faults
mended, the Creature lead's merged on a scratch copy:

| Hand | Mover | 0.75 | 0.65 | **0.55 (set)** | 0.43 |
| --- | --- | --- | --- | --- | --- |
| swims away | Champion | 11; 92% | 12; 76% | 0; 24% | 0; 16% |
| swims away | Shadow Reaver | 20; 100% | 8; 79% | 2; 30% | 0; 21% |
| swims away | Elementalist | 16; 88% | 8; 78% | 0; 33% | 0; 29% |
| swims away | Blood mage | 11; 81% | 8; 81% | 0; 36% | 0; 16% |
| swims away | Dual mage | 12; 90% | 0; 47% | 0; 31% | 0; 23% |
| backs away, throws | Champion | 20; 100% | 20; 100% | 12; 87% | 0; 48% |
| backs away, throws | Shadow Reaver | 0; 0% | 0; 3% | 0; 4% | 0; 2% |
| backs away, throws | Elementalist | 15; 93% | 16; 99% | 0; 59% | 0; 12% |
| backs away, throws | Blood mage | 4; 71% | 6; 79% | 4; 74% | 4; 79% |
| backs away, throws | Dual mage | 0; 29% | 0; 21% | 0; 27% | 0; 12% |
| stands and trades | Champion | 17; 98% | 20; 100% | 12; 90% | 17; 95% |
| stands and trades | Shadow Reaver | 0; 12% | 0; 12% | 0; 12% | 0; 12% |
| stands and trades | Elementalist | 20; 100% | 20; 100% | 20; 100% | 20; 100% |
| stands and trades | Blood mage | 0; 11% | 0; 10% | 0; 6% | 0; 5% |
| stands and trades | Dual mage | 20; 100% | 20; 100% | 20; 100% | 20; 100% |

Until the wounded bonus is mended too, the middle rows are much gentler (at 0.55
nobody backing away and throwing dies at all).

**Why three knobs and not one.** The pounce alone does not do it: at 0.75, with
no pounce at all, a mover who swims away still died ten times in ten, since it
catches them and rakes. The pace alone does not either: at 0.55, with the pounce
as it is on land, ten in ten. A shorter reach for the pounce was tried and did
nothing worth a knob. Of the Champion's twelve losses while backing away: his
buttons in water keep him in reach.

**Dry land is as it was** by these changes (ten seeds a class: 30 of 60 won, 31
before). The wounded bonus's mend does change it, a great deal: the scripted hunts
(`fight --hand`, 40 a class) won 36, 19, 32, 33 and 29 before it and 14, 2, 11, 27
and 23 after, and the same with the pounce's changes added.

# How it was measured, and what the faults looked like

The tables from here on are from before any of that was set.

It starts 23 m off, hunting, over deep water; ten seeds a cell, three minutes at
most. Its pace afloat is a share of its gallop, 9 m/s; a fighter swims at 0.55
of a 7 m/s walk, 3.85 m/s. So its "0.55" is 4.95 m/s, and 0.43 is as fast as a
swimmer.

Each cell: **fights won / lost of ten; health she lost; health it lost; share of
the time she was over 8 m from it.** It breaks off for its den at 35% health.

## Swimming away, never throwing

| Mover | 0.75 (now) | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 10; 100%; 0.0%; 9.0 s | 0 / 10; 100%; 0.0%; 11.3 s | 0 / 10; 100%; 0.0%; 14.3 s | 0 / 10; 100%; 0.0%; 17.7 s |
| Shadow Reaver | 0 / 10; 100%; 0.0%; 9.0 s | 0 / 10; 100%; 0.0%; 11.3 s | 0 / 10; 100%; 0.0%; 14.3 s | 0 / 10; 100%; 0.0%; 17.8 s |
| Elementalist | 0 / 10; 100%; 0.0%; 9.0 s | 0 / 10; 100%; 0.0%; 11.3 s | 0 / 10; 100%; 0.0%; 14.3 s | 0 / 10; 100%; 0.0%; 17.7 s |
| Blood mage | 0 / 10; 100%; 0.0%; 9.0 s | 0 / 10; 100%; 0.0%; 11.3 s | 0 / 10; 100%; 0.0%; 14.3 s | 0 / 10; 100%; 0.0%; 17.7 s |
| Dual mage | 0 / 10; 100%; 0.0%; 9.0 s | 0 / 10; 100%; 0.0%; 11.3 s | 0 / 10; 100%; 0.0%; 14.3 s | 0 / 10; 100%; 0.0%; 17.7 s |

## Backing away and throwing, as the game is

| Mover | 0.75 (now) | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 0; 33%; 3.0%; 7.2 s | 0 / 0; 34%; 3.3%; 8.8 s | 0 / 0; 21%; 1.8%; 11.9 s | 0 / 0; 34%; 3.1%; 17.4 s |
| Shadow Reaver | 0 / 0; 10%; 71.4%; 37.4 s | 1 / 0; 8%; 67.9%; 59.4 s | 1 / 0; 14%; 72.7%; 40.8 s | 0 / 0; 4%; 65.0%; 45.6 s |
| Elementalist | 0 / 0; 24%; 54.7%; 35.1 s | 0 / 0; 22%; 59.7%; 27.7 s | 0 / 0; 9%; 62.7%; 33.6 s | 0 / 0; 21%; 51.0%; 39.0 s |
| Blood mage | 1 / 1; 25%; 64.3%; 27.9 s | 0 / 0; 9%; 54.7%; 21.2 s | 0 / 0; 20%; 69.6%; 34.9 s | 1 / 0; 16%; 51.6%; 35.7 s |
| Dual mage | 0 / 0; 31%; 6.1%; 16.5 s | 0 / 0; 20%; 7.9%; 20.1 s | 0 / 0; 0%; 2.0%; 71.9 s | 0 / 0; 19%; 2.8%; 25.1 s |

## The same, with the second fault switched off

| Mover | 0.75 (now) | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 10; 100%; 8.7%; 7.2 s | 0 / 10; 100%; 11.4%; 8.8 s | 0 / 10; 100%; 11.3%; 11.9 s | 0 / 10; 100%; 6.5%; 17.4 s |
| Shadow Reaver | 0 / 0; 16%; 72.8%; 10.9 s | 0 / 0; 28%; 84.1%; 8.4 s | 0 / 2; 64%; 66.5%; 13.3 s | 0 / 0; 35%; 77.6%; 18.3 s |
| Elementalist | 0 / 10; 100%; 24.3%; 7.8 s | 0 / 10; 100%; 26.5%; 9.7 s | 0 / 10; 100%; 28.0%; 12.9 s | 0 / 10; 100%; 30.0%; 18.8 s |
| Blood mage | 0 / 10; 100%; 14.1%; 5.5 s | 0 / 10; 100%; 14.7%; 6.4 s | 0 / 10; 100%; 13.4%; 8.1 s | 0 / 10; 100%; 19.7%; 12.3 s |
| Dual mage | 0 / 10; 100%; 33.0%; 8.9 s | 0 / 10; 100%; 31.4%; 11.2 s | 0 / 10; 100%; 29.5%; 14.1 s | 0 / 4; 88%; 62.2%; 23.6 s |

## Standing and fighting, as the game is

| Mover | 0.75 (now) | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 10; 100%; 24.2%; 2.4 s | 0 / 10; 100%; 19.4%; 2.4 s | 0 / 10; 100%; 20.9%; 2.5 s | 0 / 10; 100%; 21.1%; 2.7 s |
| Shadow Reaver | 10 / 0; 20%; 100.0%; 2.4 s | 10 / 0; 20%; 100.0%; 2.5 s | 10 / 0; 20%; 100.0%; 2.5 s | 10 / 0; 20%; 100.0%; 2.7 s |
| Elementalist | 0 / 10; 100%; 13.8%; 4.1 s | 0 / 10; 100%; 13.0%; 4.2 s | 0 / 10; 100%; 13.7%; 3.9 s | 0 / 10; 100%; 16.3%; 6.4 s |
| Blood mage | 10 / 0; 15%; 100.0%; 2.4 s | 10 / 0; 15%; 100.0%; 2.4 s | 10 / 0; 6%; 100.0%; 2.5 s | 10 / 0; 2%; 100.0%; 2.7 s |
| Dual mage | 0 / 10; 100%; 14.4%; 2.4 s | 0 / 10; 100%; 14.2%; 2.4 s | 0 / 10; 100%; 14.1%; 2.5 s | 0 / 10; 100%; 15.5%; 2.7 s |

## The hands, and what this cannot say

`flee` and `keep` face away or toward it, keep to deep water, sidestep a windup
they have seen for a quarter of a second, dodge when it is within 4 m, and
never dodge twice in under three quarters of a second. `keep` throws about
twice a second. `stand` is the hand the other water tables use. None of them
tires, panics, or makes for the shore, and the fights are kept to one patch of
the lake.
