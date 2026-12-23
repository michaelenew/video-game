# The climb in sections: caught, and carried (plan, 2026-12-23)

The owner, after playing it: "too slow and unforgiving ... no checkpoint that lets me avoid redoing the entire section if I mess up 3/4
of the way up ... you're supposed to give players sections that move them for free or somehow make it much faster to traverse, so
that they can traverse the entire section (scale matters, gives a vantage that is cool and a feeling of conquering something) but
not get bored halfway up and frustrated when they lose progress."

The whole height stays, lake to roof. **Nothing here is built.** `side_on.png` is the climb seen from the side, with today's stones.

| | height | what you do | a clean run | a fall costs, at worst |
| --- | --- | --- | --- | --- |
| **A** the foot | 0 to 24 m | today's new foot, over the lake | 35 s | the section: 35 s (the lake is free) |
| *Rest 1* | 24 m | the lookout | | |
| **B** | 24 to 55 m | climb, 14 hops of today's | 40 s | 8 hops, about 25 s |
| *Rest 2* | 55 m | | | |
| **C** | 55 to 95 m | **carried**: a broad stone rides up beside the fall | 15 s | the next ride: 15 s |
| *Rest 3* | 95 m | | | |
| **D** | 95 to 132 m | climb, 17 hops, the middle ones swaying | 50 s | 8 hops, about 25 s |
| *Rest 4* | 132 m | | | |
| **E** | 132 to 160 m | **carried**: the fall's own breath throws you up | 5 s | the next throw: 5 s |
| *Rest 5* | 160 m | | | |
| **F** | 160 to 190 m | climb, 13 hops, the roof coming down to meet you | 40 s | 7 hops, about 20 s |

**Aim: about 3 minutes from the apron to the top for a clean run**, 5 to 6 with a few falls. Why 3: today's clean run is about 3 for
a strong hand (the best measured is 180 s) and all of it is hopping, 85 hops; here 44 hops above the foot are left, 68 of 166 m are
free, and what time is left over goes to the rests. The seconds above are arithmetic (3 s a hop), not measured.

## How a fall is caught: rising spray

Under each climbing section, twice (every 14 m or so), lies a **layer of rising spray** off the fall, a few metres deep, across the whole
width the section wanders over. A body that falls into it is lifted, unhurt, and let go beside a stone near the layer's top. It is a
place in the world and not a menu, it is over in two seconds, and nobody falls past it to the lake.

- **Why not a shelf or a basin of rock.** A fall is free to 9 m and costs 50 health a metre after: a rock shelf under a 30 m section
  kills. It would also stand between the player and the view, and we have measured, twice, that stones put under the high line become
  killing floors. Water is free, but the lake's water belongs to the land; there is no hung water today.
- **It exists**: `valley::Vent`, a column of rising air on the open map, 16 m/s, that draws a body to its middle; the push up starts the
  fall over again (`state::ride_the_air`, `fall_rule`). Read in the code, **not yet run** on a body falling 30 m.
- **It must not be a way up**: a layer ends under the stones above it, and lets go below the next one that would skip a hop.

## How you are carried

- **C, the rider**: two broad stones on one path, half a cycle apart (`sim::drift` carries what stands on it and what hangs from it), 40 m
  in about 10 s, a wait of 3 s at each end; miss it and the other is on its way. Slow enough to look out: this is the climb's great view.
- **E, the breath**: a narrow strong column out of a cleft in Rest 4; step in, 28 m in about 2 s, set down on Rest 5. Quick on purpose.
- Later, if these work: a stone that swings across the fall in D.

## The rests

Each is broad (12 m across), flat, holds a hand on every side (today's resting places hold on 160 of 160), and **faces out**: from each
one new thing comes into view -- the lake and the wreck (1), the hill's top at your own height (2), the herd and the whole pit (3), the
great crystals close by (4), daylight through the hole (5).

## What is reused

Today's foot (A) whole; of the line's 75 stones 47 stay about where they are (B: 0 to 14, D: 31 to 48, F: 61 to 74) and 28 go. Fewer
stones hang over other stones and over the view of the lake, which has been a fault of every shape so far.

## What I will measure, before and after

1. From **every stone**: where does a fall end, and how long to stand on that stone again. Target: no fall from above a rest ends below it;
   none costs over 30 s; none hurts.
2. Apron to top: a clean run (skill 100), and skill 75 and 50, 20 seeds each: reached the top, time, falls. Target: skill 50 reaches
   the top 7 times in 10. Today 0.
3. Three blind walks, by hand and not by the tool's `climb`: do they see where to go at each rest, do they trust the rider and the breath.

## What I need, and from whom

- **Engine**: does a Vent catch a body falling at full speed, 30 m, unhurt; may a layer be broad (22 m of radius) and thin (5 m); what does
  it cost; a Vent that throws as fast as E wants, or a speed of its own. The ledge rule, already in hand.
- **Look**: the layers as mist you can see is rising, faint from afar and plain from above; the breath, much stronger; the rider unlike the
  still stones. Nothing square, nothing glowing like a menu.
- **Rig**: the bot must know a layer lifts, a rider rides and a column throws, or the numbers will be wrong; testers' words for all three.

## Order

1. One layer and one rider on the course as it is, ugly, to prove both by a body (half a day's window at most).
2. The sections laid out, B and C first, then D, E, F; the table of falls after each.
3. Look's drawing, then the blind walks.

## What may go wrong

A layer 40 m wide may read as fog and hide the way; the pull to its middle may set a player down far from their stone (then smaller layers,
one under each few stones); riding may feel like waiting (then a shorter cycle); with every fall caught the height may stop feeling
high -- the first 9 m of any fall are still a fall, and we ask the walkers.
