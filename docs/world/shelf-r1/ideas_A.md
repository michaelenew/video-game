# Shelf round 1, ideas A: start from the mountain

**The line.** The walkers went west because the mountain is the only big thing
in the frame. So the mountain gets a road, and the road gets four stops, each
a different answer to "what is out there". Everything stands on the lid
(y 190; a drop of at most 9 m is free, so the lid is the catch under every
drop), west of x -36 and inside 250 m of the exit unless it is the mountain
itself. Dominant school: **Air**, the Moorings' own breath (cells lifting the
crust, stems pulling taut). Moved things are drifts (`sim::drift`: a function
of the frame, never in the snapshot). Nothing else is magic here.

| id | where (x, z) | pull | challenge | reward | school | cost |
| --- | --- | --- | --- | --- | --- | --- |
| A1 Tumble | -45..-115, 540..605 | a ridge of tumbled grey rock, 3 m to 11 m, rising away NW of the exit | 2-3 m hops up scree steps, free 1-4 m drops | the crow rock: the mountain's whole west face | none | 40 solids |
| A2 Bobbers | -125..-185, 515..565 | three pale slabs rising and sinking beside a tall tooth, 15 m | jump onto a moving slab, then slab to slab, then the tooth | the tooth's top: the road, the stair, the cut | Air | 14 solids, 3 drifts |
| A3 Hanging Stair | -335..-385, 495..535 (the tall horn's foot) | pale slabs hung up the horn's face, to a stone ring at its top, 273 m | none for now: lowest slab 14 m up | the ring, seen the whole way | Air | 12 solids, 7 drifts |
| A4 Hawser | -80 → -330, z 560..590 | a pale braided stone cord lying across the plate toward the mountain | run its back, 1.5-2.5 m up, swaying; leave it anywhere | the cut end and the stair's foot | Air (taut) | ~90 solids |

## A1 Tumble: first ten seconds

*Pull.* From the exit the first thing at the left edge is rock that climbs: the
existing RISE boulders (x -53..-28) are its first lumps, grown into a ridge
that runs NW and tops at 201 m about 90 m out. It is dark against the pale
plate, so the eye goes to it before the mountain.
*Challenge.* Scree. Rocks 1 to 3 m, no step over 2.7 m, drops at most 4 m onto
rock or lid; there is always a way round at lid level, a longer one. The player
goes up because a flat walk beside it looks dull and the top is 11 m.
*Reward at once.* The crow rock (a flat-topped lump at about (-108, 586), top
201 m): the mountain's west face is now in view without the exit's trees.
Both horns are seen to have ledges on their north flank (this is A3, 280 m
off), and a pale thread running out to them (A4).
*Built.* One outline, a closed polygon of 18 to 24 points in centimetres,
irregular (an elongated lobed shape, long axis NW). Rule: walk the outline's
medial line at `spacing` (knob, 140 to 260 cm, jittered by `jitter`), at each
step place a `Solid::round` with radius = `fill` (0.55) of the local width,
foot at lid, top by a height ramp along the axis (`rise`, 2 to 11 m) plus noise
(`lumpiness`). A second pass drops `scatter` small rocks (0.4 to 1.2 m) on the
lid around it, clustered (`cluster` knob), and fallen dead wood (drawn only).
*Novice.* Plain jump takes every step (2.7 m under 3.9). Dash not needed.
*Breaks.* A deep crack between two lumps a boot cannot leave: keep every gap
over 2.2 m or under 0.5 m; test that a walk gets off every lump.

## A2 Bobbers: where the road starts to be magic

*Pull.* A tooth of dark rock, 15 m, off the road's south side at 150 m, with
three pale slabs beside it slowly rising and sinking, a few metres in the air.
Moving things read at range, in the same way the mountain's size does.
*Challenge.* The slabs are moored (a thin stem from each into the lid, drawn
only). Each rides a breath: `lift` 1.2 m, `period` 4.5 s, phases apart by a
third. Slab tops sit 2.5, 5, 8 m over the lid; the tooth's ledge is 10.5 m.
Step on a slab at its low point, ride, jump at the high point to the next
(gap 3 m flat). Miss and you land on the lid: a free drop, a walk back. The
tooth's far side is a scree ramp, so the top can be reached by walking, slowly
and without the view of the slabs: the magic is the quick way.
*Reward at once.* The tooth's top, 200.5 m, a long look west: the road (A4) is
now seen as a line the whole way, and the cut end shines.
*Built.* The tooth is a 5-tier stack of round solids from a small outline
(a bent oval, 5 by 9 m); `taper` knob reduces radius per tier. Slabs are
three `Solid::turned` with a drift each (`lift`, `period`, `phase`). Reeds and
seed (cheap, drawn) rise round them.
*Novice.* First slab at 2.5 m is a plain jump from the lid; each later hop is
2.5 to 3 m, within 3.9 with the slab's own rise. The dash is for a late
timing. If a slab is missed, the ramp is the answer.
*Breaks.* A slab sinking into a body: drifts carry riders but a drift
dropping under a body standing beside it is a squeeze; keep a slab's low
point clear of the tooth by 1 m. A body on a slab when it crosses another's
path: slabs never overlap in x/z.

## A3 Hanging Stair: absurd, not for now

*Pull.* The tall horn's north-east face from the exit is a stack of dark
courses (the PEAK, 360 m off, 83 m up from the lid). A line of pale slabs
hangs on it, lowest at 14 m above the foot, each a few metres higher and
a few across, going up and over to the short ledge below the top, where a
stone ring (a hoop, 6 m across, sky through it) stands on the summit. From the
exit it reads as a pale zigzag and a bright ring in the sky.
*Challenge.* The first slab is 14 m up a smooth wall: out of reach of a jump
and a dash (the Novice's best is about 8 m). It is a promise, not a gate. A
class with a wall-jump or an upward dash might do the first; this is for
later. Below it a steady breath pulls loose seed *up* the face, so it reads as
a place the wind wants to take you.
*Reward.* None now. At the foot, a glance up shows the whole stair, and the ring
is seen through the slabs; the horn has no way at all, that is the point. A
reach-free "plaque" of stone at the foot (a flat rock, tidy and dry) is a place
to stand.
*Built.* Slabs placed by rule up a spline from the foot to the summit: `slabs`
count 12, rise 6 m (`riserise`), swing in x/z (`wander` 2 to 5 m), no two the
same size. Each is a drift with a gentle sway (`sway` 0.4 m, `period` 7 s).
The ring is four round solids on a circle with a gap. These sit on the
existing PEAK: the builder must read `summit.rs`'s PEAK table, not duplicate it.
*Novice.* Cannot reach; nothing depends on it. *Breaks.* A slab that touches
the horn solid at its low point and traps someone: keep each 1.5 m off the wall.
The 7 drifts per frame are `Atlas::drifts`; keep them few.

## A4 Hawser: the road is a thing, and one sign

*Pull.* A pale cord of braided stone, 2 m thick, laid on the lid in a long
slow S, starting not far from the Bobbers and running to the mountain's foot.
It is a taut line; the ground tugs a little near it. It looks like a road,
so players take it.
*Challenge.* Its back is a running line 1.5 to 2.5 m up, 1.5 m wide, with
gaps of 2 to 4 m where it sags (jump) and a stretch of 5 m that sways
(`sway` 0.8 m, period 5 s, a row of drifts). Falling is a 2 m drop onto the lid,
and the lid beside it is open ground: a player can walk beside at no cost, it
is just slower and less seen.
*Reward at once.* Every 40 m the cord crosses something: a heap of shed plates
(a place to stand), a view change, a small hollow. At the end, a cut: the cord
ends flat, clean, a blade's width, with stone dust under. This is the one
sign of intent (the Shearer's work) and is not explained.
*Built.* Defined by one centreline of 14 points (data), `Solid::round` every
`pitch` (110 to 170 cm) with radius jittered, height from a profile table
(`sag`, `swell`). Sway stretch is five `turned` slabs along it, each a drift.
*Novice.* Every gap is under 3 m and every rise under 2.5 m; the sway stretch
can be walked round on the lid. *Breaks.* The cord must not wall the plate:
every 60 m a 3 m sag or an end-on gap leaves lid-level walking across.

## What sits together

From the exit: A1 on the left grows into the crow rock, A2 on the right at
150 m shows a shining line, A4 runs between them, A3 is the sky behind it.
Some beat every ten seconds. The mountain pays at last: the road gets you to
its foot, the stair is seen, and the cut says someone does this here.

I have not run anything; no numbers here are tested.
