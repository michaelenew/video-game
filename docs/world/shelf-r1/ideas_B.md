# Shelf round 1, ideas B: the first thirty seconds, and what the roof is

Angle: the near ground. The top of the pit is a roof over a teeming hollow, so it
is a *mat*: matted root-sod over rock, seep-wet, grazed. What lives on a roof is
what the hollow's ballast and stems feed: small stone-backed grazers, tussock, a
spring. The waterfall's source is a seep that gathers on the mat 120 m north of
the brink and runs to it. The far mountain stays a far sight; two of these four
show it from a better place. Dominant school here: **Earth/root** (stone that
moves, roots that sway). Everything stays at x < -40 (Underfall owns x > -36 and
the spur's sight); z > 584 is past the fall's far edge. **Builder: check the
rent outline (`rent.rs:23`) before placing anything at z < 584; the hole's west
rim is not a straight line.**

Map (x, z, top y; exit E = (-24, 574, 190.2); mountain far west at x -380):

```
 z 700                    S4 welling (-70,700, 205)
 z 650   ~~runnel~~~~~~~~~~~~~/  drover track ........
 z 610        S2 tussock mat (-95..-50, 585..635)      S3 peg (-125,610, 232)
 z 584 ----E(-24,574)--brink x -18..18 (Underfall's)---------
 mountain: x -380 ->
```

| id | pull | challenge | reward at once | where | built | school | Novice |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 the drover | a boulder that walks: 4 m, moss on its back, seen 40 m off moving along the rim | catch up, hop on (a drift rides), or lead it | a ride to S3's mid ledge; its trail shows S2 | loop (-45,640) to (-100,585) | 1 drift + 5 rock lumps | Earth | rides it, no dash |
| S2 the tussock mat | a pale-green rumpled field at the exit's west shoulder, dense from step one | hop 1-3 m hummocks across seep hollows; ring rims, no ruler lines | the first spring runnel and the peg seen close | (-95..-50, 585..635) | outline data + rule scatter | none | plain jump |
| S3 the peg | a grey stem-stump 40 m tall breaking through the roof, 140 m off, a root-ledge spiral too steep to read | ledges 3.5-6 m apart: dash chains and a swaying root | the stump's top at 232: the mountain's two horns and the tower, level | (-125, 610) | 14 turned slabs | Earth/root | to the mid ledge only (the drover) |
| S4 the welling | a mound with a bright seep and a swinging root over it, 130 m north | time a swing, hop three stone lips | the source pool; the runnel's whole length to the brink | (-70, 700) | ~20 rounded rocks + 1 drift | Earth/root | all of it, 1 dash on the swing |

## S1 the drover (comes to the player)

Within twenty seconds of the climb-out, something is moving where nothing moved
for the whole Underfall: a boulder with a back of moss pacing the rim, stopping,
grazing the tussock, and ambling
on. It is a **drift** (`sim::drift`: a function of the frame number, never in the
snapshot): a looped path of five waypoints, 18 s a leg, 6 s dwell at three of
them. Its path
passes within 25 m of E on its first leg, so the player sees it come. Standing on
its back carries you (`carry_riders`); at its third waypoint its back is level
with the peg's lowest root ledge (3 m up), a gap of 2.5 m the Novice's plain jump
clears; at its fourth it carries you back toward S2. Knobs: waypoints, leg time, dwell, size. Trap: its path stays 3 m clear of every solid and off the brink.


## S2 the tussock mat (the dense first thirty seconds)

Outline
**as data once**: a closed 24-point wobbly polygon (lobes, an inlet, no two sides
parallel; seeded wobble) for the mat; inside, three seep hollows as 8-10-point
blobs. Solids follow the outline: the hummocks are `Shape::Round` lumps, not
boxes. Rule placement by knobs: `spacing` 2.2-4.5 m (Poisson, jittered), `kind`
weights (tussock hummock 60 percent 0.6-1.4 m high, fallen-log slab 15 percent,
scree scatter 15, bush clump 10), `cluster` (a 30 m noise field decides thick
and thin; thin at the exit so the first steps are free, thick 40 m out),
The
hollows are *ringed*, not sunk: the floor is the lid at 190, the rim is raised
2-3 m, so there is no pit to trap; . Challenge: crossing is a rhythm of 1-3 m hops on lumps
with 1.5-2.5 m between; any line works, nothing forces a jump (every hollow has a
walk-in gap on its lee side, a gap the width of a body plus two metres).
Reward: the first runnel in the middle (a thin drawn stream, the water's trail
toward S4) and, from the highest hummock, the peg in full. Novice: plain jump
clears every hop; nothing needs the dash. Trap: the rule rejects a lump that
leaves under 2.5 m to two neighbours (`min_clear` knob; flood-filled).

## S3 the peg (the absurd one)

At 140 m it is the tallest near thing: a grey stem-stump the width of a house,
40 m, cut across the top, ledges winding up it. It looks like a post for mooring something (the Moorings:
it *is* a stem's cap, standing clear). The
outline is data: a 12-point trunk section (lumpy, fatter at the foot), and 14
turned slabs follow it around in a rising spiral. From the exit, only its top
and the lowest three ledges read. **Challenge:** ledges are 3.5-6 m up and
3-5 m out; the first three are an easy Novice-sized hop (3 m), the fourth needs
the dash, then a **swaying root** (a hanging root as a drift pendulum with a 6 s
period and a 4 m arc, swinging *toward* the next ledge) across a 6
m gap, then the last 20 m is wall-jump work up the cut face. The catch below
every drop: each ledge is 3 m above the one under it and the lowest is 3 m over
the mat; the drop to the mat is free of damage (the fall to the mat is 9 m max
at the top of a ledge with a mid-height catch shelf at every second turn). Reward at once on
each ledge: a sight (ledge 2: S4's glint and the runnel; ledge 4: the whole
brink and the pit as a pale gap; the top: the two horns level, the tower's
needle at 600 m NW, the roof flat to the horizon;). Novice: the drover carries it to ledge 3 (S1), and the
three-hop start reaches ledge 2 alone; it sees the top and cannot reach it,
which is the intended "up and out of reach". 
Trap: the pendulum gap must have a free-fall landing on ledge 3 under it, and
the top must have a down route by hop-down only (all drops free).

## S4 the welling (what the water is)

The waterfall's source: a mound 130 m north where the mat rises into a swollen
ring of grey rock, a bright seep in its top, the runnel (already seen from S2)
running to it. The mound's outline is data (a tilted ellipse of 16 wobbly points,
long axis NE-SW); rock rings follow it in three tiers (a tier is 2.5 m, lip
to lip), each tier a different outline, no two the same. From E only the glint
and a swinging shape (a hanging root over the seep, a drift pendulum, 4 s
period) are seen. Challenge: three lip hops (2.5, 3, 3 m), the last one off the
pendulum when it swings in (a body that misses lands on the middle tier, a 3 m
free drop); the dash is the safe way and the Novice's single dash fits it. The
reward at once is the seep pool: a shallow ringed bowl, drawn water, the water
that will fall 400 m. Trap: the bowl's rim has a walk-in gap (body plus 2 m); the runnel is drawn, so a half-wall of lumps 3 m before the brink keeps a walker from going over by accident.


Together: E, S1 (seen moving), S2 (dense), S3 (ceiling; S1 lifts the Novice); S2's runnel leads to S4; S3's top shows S4 and the mountain.
