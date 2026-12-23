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
| 8 to 46 m | **lifted fast**: a slab that rises when stood on | 4 s | back to the slab |
| *Rest 1, 46 m* | the lake and the wreck, from above | | |
| 46 to 52 m | **burst 2**: 4 hops | 8 s | the burst: 8 s |
| *Rest 2, 52 m* | | | |
| 52 to 102 m | **the ride**: a broad slab goes up beside the fall; the great view | 10 s | back to rest 2: the ride again, 12 s |
| *Rest 3, 102 m* | the whole pit; the builder's hill below you | | |
| 102 to 108 m | **burst 3**: 4 hops, the stones swaying a little | 8 s | the burst: 8 s |
| *Rest 4, 108 m* | the great crystals close by | | |
| 108 to 152 m | **lifted fast** up into the shaft of the hole | 4 s | back to rest 4, 6 s |
| *Rest 5, 152 m* | daylight on the stones | | |
| 152 to 158 m | **burst 4**: 4 hops, the easiest of all | 8 s | the burst: 8 s |
| 158 to 190 m | **lifted out** on a broad slab, into the open | 7 s | the lift again, 9 s |

**16 hops, 164 of the 190 m carried, about 57 seconds.** That is arithmetic: 2 s a hop (a stone to the next is 6 to 8 m, a second and a bit at
a run), a fast lift at 16 m/s and a second to settle, 50 m of ride at about 6 m/s eased. Not measured. The worst fall anywhere costs
about 12 seconds, two of them being drawn back; today it costs the climb.

## Every hop is easy to make and easy to see

The owner, of the top section: "I'm not sure anyone but a reaver is supposed to navigate the topmost section ... quite confusing where
you're supposed to go next, and the jumps get pretty hard." [`top_hops.md`](top_hops.md) has today's 26 hops inside the roof against every
mover and the Novice: on paper every class lands every one, and they ask no more than the hops below do (46% of what a Novice lands, on
average, at both; the widest 57 to 59%). What is different: **the next stone's top does not show at 10 of 26** (they rise over 1.7 m, an eye's
height), at six another stone is as near as the right one, all in shade; and many round stones refuse a hand
(`docs/world/ledges21`), so a short jump is a fall of the whole climb. So, for all sixteen hops and not only the top:

1. Gap at most 2.5 m; **rise at most 1.6 m, under the eye**, so the next top is always seen. That is about a third of what a Novice lands.
2. Stones 6 m across or more, unlike each other; three to a burst; **no other stone within reach** but the last and the next.
3. **The next one is the lit one**: its crystal lights when you reach the rest below. In the shaft, daylight helps, on pale dry tops.
4. Bursts get no harder upward: the height is the fear, not the jump.
5. **Harder lines** for a Reaver may leave the way and join it again, as extras, never on it.

Checked by a picture from the Novice's own camera on every stone, and by three blind walks by hand.

## Light catches, stone carries

The owner, of the first draft's spray: "Checkpoints, rising spray, I don't really know. **This is a stone and light magic place**, I'm not
actually sure how to turn that into a more forgiving climb." So no spray. The coordinator's proposal, which the proof is now for (the owner
may still overrule it):

- **(a) Light is the checkpoint and the way.** Each rest has a great crystal. It lights when you reach it and stays lit; lighting it lights
  the crystals on the next burst's stones, so the next stone is always the lit one. From the lake, how high it is lit is how far you got.
- **(b) Light catches.** A faller is drawn back, as light, to the last crystal they lit, in about two seconds, unhurt (or at a small cost: to
  be tried both ways). No layer of anything under the stones, no killing floor, nothing between the player and the view.
- **(c) Stone carries.** A broad slab rises when it is stood on, as the Elementalist's stones do, and goes back when it is left. The long ride
  is a slow one, for the view; the two throws become fast lifts, 40 m in about 3 seconds.

**When a fall is caught** (first form, to be tried): the player has lit a crystal here, is in the air over the climb's own ground, and has
fallen past the height where falls begin to hurt (9 m under the last footing). Before that it is their fall, and a ledge or a stone may still
save it. Holding crouch lets you fall on purpose, down to the lake.

**What it needs in the world's state** (all small; the world is 25,728 bytes of 26,624):

| | what | bytes |
| --- | --- | --- |
| a player | which rest is lit last, 0 to 5: a number and not a place, so nothing to shift when the map's frame moves | 1 |
| a player | how far through being drawn back, in frames; the way there is worked out each frame from where they are | 1 |
| the place | for each of the four slabs, how far through its rise it is, in frames | 2 each |

The stones' lights follow from the first of these and are nobody's state. A slab on a fixed clock would need none (`sim::drift`), but then
there is waiting, and it is not the player's doing.

**One question of place.** "A crystal seam up the wall beside the fall" needs a wall, and there is none: from the roof's underside at 135 m
down to the lake the fall drops free, and the pit's end is hundreds of metres behind. Either the seam runs from stone to stone (a vein in
each, the light leaping between), or one great broken column of rock stands beside the fall from the lake to the roof, and the rests and
stones are its shelves. The second is more natural and more of a landmark, and hides more of the view. The roof job's first table decides
where a seam would come down.

## What goes, what stays

Today's 75 line stones and the foot's upper arm go: they are the slowness. The apron, the shore and the first boulders stay, and the
lookout as a place to stand. With most stones gone the lake shows from the top again, and the fall can be seen from the apron.

## What I will measure, before and after

1. From every stone, rest and ride: where does a fall end, how long to be back. None over 25 s, none hurts, none ends under its section's rest.
2. Apron to top: a clean run (target 60 s, at most 75), and skill 75 and 50, 20 seeds each. Target: skill 50 reaches the top 9 times in 10,
   in under 3 minutes with its falls. Today: 0 in 10.
3. Three blind walks, by hand and not by the tool's `climb`.

## What I need, and from whom

- **Engine** (asked): the three small pieces of state above, the draw back, a slab that rises when stood on.
- **Look**, after the proof: a great crystal dark and lit, a player drawn as light, a slab waking under the feet.
- **Rig**, after the proof: the bot must know a slab lifts and a fall is drawn back, or the numbers will be wrong.

## Order

1. **One lit rest that draws a faller back, and one slab that rises**, on today's climb, ugly, proved on a real body, and played by the owner.
   Nothing laid out, no stone removed, before that.
2. Lay out the sections from the bottom up, the table of falls after each. 3. Look's drawing. 4. The blind walks.

## What may go wrong

- With 164 m carried it may stop being a climb and become a lift. The bursts must feel like yours: if walkers say "it did it for me",
  give the bursts more stones before giving the rides less height.
- Being drawn back may feel like a menu after all. Then it should cost something, or be seen to come from the crystal: a line of light that
  takes hold.
- Two players: a slab one has taken is up when the other comes. It goes back when left, faster than it rose.
