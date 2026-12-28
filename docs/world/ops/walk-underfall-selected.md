# The Underfall walk, told by selection (2026-12-28)

`cargo run --release -p tell -- walk underfall`: the Recruit, played by the testers' bot, from the wake ledge to the
great waterfall's foot (1:36 of game time). The output below is exactly what the command printed (the walk's tape
replayed; `--detail` tells the old full form, [walk-underfall-2026-12-28](walk-underfall-2026-12-28.md), 2,433
tokens). The default is told by selection: a landmark first seen (or gone for good, or twice as near), a creature
that turned, came on or ran, something new within 40 m, what lies in her way and what is known of a big creature,
a change of ground, a long empty stretch; every other beat is "She walked on". The bands are in
[bands.rs](../../../crates/tell/src/bands.rs). What it still cannot say: the roar and spray, her own state, the
brackenmaw's intent beyond what it has shown, and what a block is made of; a creature's kind is read from its genes
(`fights what it senses` is the cast default, so every unbred cast creature says it).

```
A walk of 1:36 from the wake ledge toward the great waterfall's foot, 570 m on the map at the start.
[0:01] At the start the screen holds nothing large; a many-legged crawler is standing, 95 m 47 degrees right; about 2.1 m, 1.2 times her height; its kind fights what it senses; it has not moved and faces her.
    Ahead: the great waterfall, 570 m (not on the screen); on the straight line the ground is 10 m of climb, 14 m of descent, 323 m of water.
[0:03] A four-legged creature is standing, 97 m 29 degrees right; about 2.1 m, 1.2 times her height; its kind fights what it senses; it has not moved; something solid 15 m ahead, 3 m wide and 2.1 m high, on her line; she must go round it; the great waterfall comes into view, 560 m dead ahead; the crag comes into view, 380 m 28 degrees right; the fall's climb comes into view, 530 m dead ahead. She covered 14 m in 2 s (5.4 m/s), down a slope (9 m down), at 78 percent of her pace with no water or slope to account for it.
[0:08] The brackenmaw is frozen flat, 77 m dead ahead; about 3.9 m, 2.2 times her height; nothing shows whether it is a threat; it has not moved; a six-legged creature is standing, 83 m 36 degrees left; about 4.5 m, 2.5 times her height; its kind fights what it senses; it has not moved; something solid 9 m ahead, 3 m wide and 1.5 m high, 3 m right of her line; she must go round it. She covered 34 m in 5 s (6.8 m/s), down a slope (9 m down).
[0:12] A two-legged creature is standing, 98 m 51 degrees left; about 6.1 m, 3.4 times her height; its kind feeds on the dead; it has not moved; a six-legged creature is standing, 99 m dead ahead; about 6.4 m, 3.5 times her height; its kind fights what it senses; it has not moved. She covered 24 m in 4 s (6.8 m/s), down a slope (9 m down).
[0:15] A six-legged creature is standing, 100 m 9 degrees left; about 2.5 m, 1.4 times her height; its kind lies still and springs on what comes within reach; it has not moved; a six-legged creature is standing, 97 m 45 degrees left; about 3.9 m, 2.2 times her height; its kind fights what it senses; it has not moved; a many-legged crawler is standing, 4 m 126 degrees left; about 0.9 m; it has not moved; something solid 6 m ahead, 5 m wide and 1.9 m high, 1 m left of her line; she must go round it. She covered 24 m in 4 s (6.7 m/s), down a slope (17 m down).
[0:20] A many-legged crawler is standing, 39 m 28 degrees left; about 0.4 m; it has not moved; a many-legged crawler, about 0.4 m came on toward her, closing 5.9 m/s; it is 36 m 31 degrees left. She walked on, 29 m in 4 s.
[0:27] A four-legged creature is standing, 33 m 25 degrees left; about 0.5 m; it has not moved; a six-legged creature is standing, 40 m dead ahead; about 0.5 m; it has not moved; a swarm, dozens moving as one, each about 0.1 m is running, 13 m 41 degrees right; about 0.8 m; it is running; something solid 8 m ahead, 1 m wide and 4.6 m high, 1 m left of her line; she must go round it; a two-legged creature is standing, 38 m 13 degrees left; about 0.4 m; it has not moved. She walked on, 49 m in 7 s.
[0:31] A six-legged creature, about 0.5 m: running; it is 12 m 13 degrees left; a six-legged creature is standing, 37 m 43 degrees right; about 0.4 m; it has not moved and faces her; something solid 2 m ahead, 1 m wide and 3.5 m high, 2 m left of her line; she must go round it. She walked on, 28 m in 4 s.
[0:35] A swarm, dozens moving as one, each about 0.2 m is standing, 40 m 41 degrees left; about 0.8 m; it has not moved; a six-legged creature, about 0.4 m came on toward her, closing 6.6 m/s; it is 13 m 30 degrees right; a six-legged creature, about 0.4 m: running; it is 9 m 58 degrees right. She walked on, 30 m in 4 s.
[0:37] Something solid 12 m ahead, 1 m wide and 3.1 m high, 3 m left of her line; she must go round it. She walked on, 14 m in 2 s.
[0:42] A six-legged creature, about 6 m came on toward her, closing 3.5 m/s; it is 23 m 67 degrees right; the crag has doubled on the screen (210 px, 28% of the screen's height), now 190 m off (was 380 m). She walked on, 31 m in 4 s.
[0:47] A six-legged creature, about 6 m came on toward her, closing 6.5 m/s; it is 33 m 48 degrees right. She walked on, 32 m in 5 s.
[0:58] The fall's climb has doubled on the screen (489 px, 64% of the screen's height), now 270 m off (was 530 m); the great waterfall has doubled on the screen (333 px, 44% of the screen's height), now 280 m off (was 560 m). She walked on, 77 m in 11 s.
[1:02] The fall's climb now fills the screen's height (844 px), 230 m off. She walked on, 29 m in 4 s.
[1:02-1:21] 19 s with nothing new, a long empty stretch. She walked on, 131 m in 19 s.
[1:21] The great waterfall now fills the screen's height (1019 px), 140 m off. 
[1:34] The crag has been off the screen since 1:21 and was not seen again; something solid 14 m ahead, 7 m wide and 1.2 m high, 6 m left of her line; she must go round it. She walked on, 86 m in 12 s.
[1:36] She stops 50 m from the great waterfall's foot. She walked on, 14 m in 2 s.
   Ahead: the great waterfall, 50 m; on the straight line the ground is 4 m of descent, 45 m of water.
---
Numbers (no pass marks): 38 new things in 1:36 (23.9 a minute, the opening picture not counted); the longest stretch with nothing new was 19 s from 1:02 (one long empty stretch over 10 s); 5 creatures turned toward her.
The great waterfall was first in view at 0:03, 92 s before the walk ended (she reached its foot); it was on the screen for 74 s of the 96 s, 77 percent of the walk.
25 lines, about 1385 tokens.
```
