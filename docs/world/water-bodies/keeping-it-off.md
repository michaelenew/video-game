# Can a swimmer keep the Brackenmaw at a distance? (2026-12-23)

Measured for the owner's choice; nothing was tuned.
`cargo run --release -p hunt --bin waterfight -- --keep --seeds 10`, and `--calm`.

**In short.** Yes, at any of the paces asked about, for a fighter who keeps moving.
What loses is standing and trading blows. Its swimming pace changes how soon it
arrives (9 s after somebody swimming straight away at 0.75, 14 s at 0.55), and
little else. **A fault matters more than the pace**: once it has lost 1% of its
health it swings at nobody from any distance instead of coming on. That should
be settled before the pace is.

It starts 23 m off, hunting, over deep water; ten seeds a cell; three minutes at most.
Its pace afloat is a share of its gallop, 9 m/s, and a fighter swims at 0.55 of
a 7 m/s walk. So "0.55" is not as fast as a swimmer: that is 4.95 m/s against
3.85, and equal is about 0.43, which is added.

Each cell: **fights won / lost; health she lost; health it lost; first within
4 m after; share of the time over 8 m off.** The seconds are the mean of the
fights in which it got within 4 m at all; 0 is never.

## Backing away and throwing, as the game is

| Mover | 0.75 | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 0; 0%; 2.1%; 7.2 s; 94% | 0 / 0; 0%; 1.6%; 8.8 s; 96% | 0 / 0; 0%; 1.9%; 11.9 s; 96% | 0 / 0; 0%; 2.8%; 17.4 s; 96% |
| Shadow Reaver | 0 / 0; 0%; 71.1%; 74.4 s; 95% | 0 / 0; 0%; 59.7%; 54.3 s; 95% | 0 / 0; 0%; 49.6%; 83.3 s; 96% | 0 / 0; 0%; 51.0%; 47.0 s; 97% |
| Elementalist | 0 / 0; 0%; 60.8%; 71.9 s; 93% | 0 / 0; 0%; 54.9%; 60.0 s; 94% | 0 / 0; 1%; 47.1%; 68.9 s; 94% | 0 / 0; 2%; 44.7%; 57.6 s; 94% |
| Blood mage | 0 / 0; 27%; 60.5%; 28.2 s; 94% | 0 / 0; 10%; 53.1%; 20.0 s; 98% | 0 / 0; 8%; 71.9%; 34.9 s; 99% | 0 / 0; 3%; 53.9%; 35.6 s; 97% |
| Dual mage | 0 / 0; 10%; 3.8%; 17.9 s; 98% | 0 / 0; 0%; 2.9%; 11.3 s; 98% | 0 / 0; 0%; 1.6%; 0.0 s; 99% | 0 / 0; 0%; 2.7%; 18.1 s; 98% |

A person's hands, roughly: she faces it, backs away through deep water, throws
twice a second or so, dodges off a windup seen for a quarter of a second or
when it is within 4 m, and never dodges twice in under three quarters of a second.

## The same, without the fault

| Mover | 0.75 | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 0 / 0; 42%; 64.9%; 7.2 s; 9% | 0 / 0; 13%; 61.4%; 8.8 s; 6% | 0 / 0; 5%; 65.3%; 11.9 s; 8% | 0 / 0; 12%; 47.0%; 17.4 s; 9% |
| Shadow Reaver | 0 / 0; 0%; 80.2%; 10.9 s; 91% | 0 / 0; 0%; 74.8%; 8.4 s; 91% | 4 / 0; 0%; 86.3%; 13.4 s; 86% | 0 / 0; 0%; 73.2%; 18.3 s; 92% |
| Elementalist | 0 / 0; 25%; 67.3%; 7.8 s; 37% | 0 / 0; 12%; 66.1%; 9.7 s; 41% | 0 / 0; 11%; 67.2%; 12.9 s; 41% | 0 / 0; 3%; 67.4%; 18.9 s; 47% |
| Blood mage | 0 / 0; 42%; 66.9%; 5.5 s; 33% | 0 / 0; 36%; 67.6%; 6.4 s; 20% | 1 / 0; 31%; 66.9%; 8.2 s; 13% | 0 / 0; 37%; 65.8%; 12.4 s; 17% |
| Dual mage | 0 / 0; 4%; 65.6%; 8.9 s; 61% | 0 / 0; 0%; 66.3%; 11.3 s; 60% | 0 / 0; 6%; 66.3%; 14.2 s; 60% | 0 / 0; 0%; 65.4%; 23.7 s; 65% |

It breaks off for its den at 35% health, so "about 65%" is a fight she has all
but won. Without the fault the pace shows a little: at 0.75 she loses up to
42%, at 0.55 up to 31%.

## Standing and fighting, as the game is

| Mover | 0.75 | 0.65 | 0.55 | 0.43 |
| --- | --- | --- | --- | --- |
| Champion | 1 / 9; 97%; 36.5%; 2.3 s; 17% | 0 / 10; 100%; 24.3%; 2.4 s; 9% | 0 / 10; 100%; 29.8%; 2.5 s; 9% | 0 / 10; 100%; 33.4%; 2.7 s; 9% |
| Shadow Reaver | 10 / 0; 0%; 100.0%; 2.4 s; 16% | 10 / 0; 0%; 100.0%; 2.5 s; 17% | 10 / 0; 0%; 100.0%; 2.5 s; 16% | 10 / 0; 0%; 100.0%; 2.7 s; 19% |
| Elementalist | 0 / 10; 100%; 13.7%; 4.1 s; 10% | 0 / 10; 100%; 13.1%; 4.2 s; 10% | 0 / 10; 100%; 14.4%; 3.9 s; 10% | 0 / 10; 100%; 18.7%; 6.4 s; 10% |
| Blood mage | 10 / 0; 10%; 100.0%; 2.3 s; 52% | 10 / 0; 12%; 100.0%; 2.4 s; 48% | 10 / 0; 9%; 100.0%; 2.5 s; 47% | 10 / 0; 0%; 100.0%; 2.7 s; 24% |
| Dual mage | 0 / 10; 100%; 23.1%; 2.3 s; 8% | 0 / 10; 100%; 26.9%; 2.4 s; 8% | 0 / 10; 100%; 26.6%; 2.5 s; 8% | 0 / 10; 100%; 27.1%; 2.7 s; 8% |

## The fault

`Monster::appetite` (`crates/sim/src/monster.rs`) scales a move's score by how
well the target's distance and angle fit it, then adds "wounded animals commit
harder" on top **unscaled**. From 1% of its health gone, every move that does
damage scores over nothing at any distance, so it stops and swings at the air.
Every creature of that brain has the line, on land as in water; only the
Brackenmaw was measured. Moves begun with her over 16 m off, of all begun, a
fight, at 0.75:

- as it is: Champion 33.6 of  49.2, Shadow Reaver 49.7 of  75.6, Elementalist 57.1 of 100.9, Blood mage 17.4 of  40.1, Dual mage 22.5 of  29.2
- with "Aggression when wounded" at 0: Champion 0.0 of  56.2, Shadow Reaver 0.0 of   4.3, Elementalist 0.0 of  41.0, Blood mage 0.0 of  50.8, Dual mage 0.0 of  23.3

Scaling the wounded bonus by the fit, as the two bonuses above it are, would
mend it and keep the rest of the bonus. It makes every hurt creature harder for
anyone at range, so it is the Creature lead's to judge, not done here.

## What this cannot say

The hand never tires or panics and always knows which way deep water lies. The
two blind casters did stand and trade, and lost 460 and 960 of 1000.
