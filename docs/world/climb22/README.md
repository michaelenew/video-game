# The climb in one minute: caught, and carried (plan, 2026-12-23, second draft)

The owner, after playing it: "too slow and unforgiving ... no checkpoint that lets me avoid redoing the entire section if I mess up 3/4
of the way up ... you're supposed to give players sections that move them for free or somehow make it much faster to traverse, so
that they can traverse the entire section (scale matters, gives a vantage that is cool and a feeling of conquering something) but
not get bored halfway up and frustrated when they lose progress." On the first draft's three minutes: "3 minutes is a long time for a
clean run. **Target 1 minute.** 3 minutes of play without mistakes is a lot for anyone, especially a beginner."

The whole height stays, lake to roof. **Nothing here is built.** `side_on.png` is the climb seen from the side.

| height | what you do | a clean run | a fall costs, at worst |
| --- | --- | --- | --- |
| 1 to 8 m | **burst 1**: 4 hops off the shore, over the lake | 8 s | the burst: 8 s and the swim out |
| 8 to 46 m | **thrown**: step into the fall's rising spray | 4 s | the next throw |
| *Rest 1, 46 m* | the lake and the wreck, from above | | |
| 46 to 52 m | **burst 2**: 4 hops | 8 s | the burst: 8 s |
| *Rest 2, 52 m* | | | |
| 52 to 102 m | **the ride**: a broad stone goes up beside the fall; the great view | 11 s, 2 of them waiting | caught at 42 m: burst 2 and the ride, 20 s |
| *Rest 3, 102 m* | the whole pit; the builder's hill below you | | |
| 102 to 108 m | **burst 3**: 4 hops, the stones swaying a little | 8 s | the burst: 8 s |
| *Rest 4, 108 m* | the great crystals close by | | |
| 108 to 152 m | **thrown** up into the shaft of the hole | 4 s | burst 3 and the throw, 12 s |
| *Rest 5, 152 m* | daylight on the stones | | |
| 152 to 158 m | **burst 4**: 4 hops, the easiest of all | 8 s | the burst: 8 s |
| 158 to 190 m | **lifted out** on a broad stone, into the open | 8 s, 2 waiting | burst 4 and the lift, 16 s |

**16 hops, 164 of the 190 m carried, about 60 seconds.** That is arithmetic: 2 s a hop (a stone to the next is 6 to 8 m, a second and a bit at
a run), a throw at the engine's 16 m/s and a second to settle, 50 m of ride at about 6 m/s eased. Not measured. The worst fall anywhere
costs about 20 seconds; today it costs the climb.

## Every hop is easy to make and easy to see

The owner, of the top section: "I'm not sure anyone but a reaver is supposed to navigate the topmost section ... quite confusing where
you're supposed to go next, and the jumps get pretty hard." [`top_hops.md`](top_hops.md) has today's 26 hops inside the roof against every
mover and the Novice: on paper every class lands every one, and they ask no more than the hops below do (46% of what a Novice lands, on
average, at both; the widest 57 to 59%). What is different: **the next stone's top does not show at 10 of 26** (they rise over 1.7 m, an eye's
height), at five another stone is as near as the right one, all in shade; and many round stones refuse a hand
(`docs/world/ledges21`), so a short jump is a fall of the whole climb. So, for all sixteen hops and not only the top:

1. Gap at most 2.5 m; **rise at most 1.6 m, under the eye**, so the next top is always seen. That is about a third of what a Novice lands.
2. Stones 6 m across or more, unlike each other; three to a burst; **no other stone within reach** but the last and the next.
3. **The next one is the lit one.** In the shaft that is daylight, on pale dry tops against dark wet walls; below it, spray and the crystals' light.
   A throw or a ride starts from a rest and is the one thing moving there.
4. Bursts get no harder upward: the height is the fear, not the jump.
5. **Harder lines** for a Reaver may leave the way and join it again, as extras, never on it.

Checked by a picture from the Novice's own camera on every stone, and by three blind walks by hand.

## How a fall is caught: rising spray (the owner still to say if it feels right)

Under each burst above the lake, a **layer of rising spray**, a few metres deep, as wide as the burst and the ride beside it. A body that falls
into it is lifted, unhurt, and set down at that burst's first rest. Three layers in all: at 42, 98 and 148 m.

- **Why not rock**: a fall is free to 9 m and costs 50 health a metre after, so a shelf under a 50 m ride kills; and twice we measured stones
  under the high line turning into killing floors. The lake's water belongs to the land; there is no hung water today.
- **It exists**: `valley::Vent`, rising air on the open map, 16 m/s, that draws a body to its middle and starts its fall over again. Read
  in the code, **not yet run** on a body falling 50 m.
- The throws are the same air, narrow and strong. So one thing is learned once: *the spray carries you*.

## What goes, what stays

Today's 75 line stones and the foot's upper arm go: they are the slowness. The apron, the shore and the first boulders stay, and the
lookout as a place to stand. With most stones gone the lake shows from the top again, and the fall can be seen from the apron.

## What I will measure, before and after

1. From every stone, rest and ride: where does a fall end, how long to be back. None over 25 s, none hurts, none ends under its section's rest.
2. Apron to top: a clean run (target 60 s, at most 75), and skill 75 and 50, 20 seeds each. Target: skill 50 reaches the top 9 times in 10,
   in under 3 minutes with its falls. Today: 0 in 10.
3. Three blind walks, by hand and not by the tool's `climb`.

## What I need, and from whom

- **Engine** (asked): does a Vent catch a body at full speed, unhurt; broad and thin layers; a gentle one and a strong one; a drift riding 50 m.
- **Look**, after the proof: the spray, faint from afar and plainly rising from near; the riders unlike the still stones; light on the next stone.
- **Rig**, after the proof: the bot must know spray lifts and a rider rides, or the numbers will be wrong.

## Order

1. **One catch and one rider on today's climb**, ugly, proved on a real body. Nothing laid out, no stone removed, until the owner has said
   whether being caught by spray feels right.
2. Lay out the sections from the bottom up, the table of falls after each. 3. Look's drawing. 4. The blind walks.

## What may go wrong

- With 164 m carried it may stop being a climb and become a lift. The bursts must feel like yours: if walkers say "it did it for me",
  give the bursts more stones before giving the rides less height.
- Waiting for a rider: two on one path, half a cycle apart, so never over 4 s.
- A broad layer may read as fog and hide the way, or set a faller down far from the rest.
