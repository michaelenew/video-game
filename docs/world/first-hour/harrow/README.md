# The hunters' camp under Harrowgate's wall: the plan (2026-12-26)

The first job now opens [the western pasture](../../../context/first-hour/pasture.md)
beyond the saddle. Use that route and the current simulation for the extent
of the playable valley. The plan and sketches below predate the expansion.

For the owner's words: "a camp outside city walls so we don't have to build an entire city, but not hearth, and not the valley." **The camp is built** (`crates/sim/src/harrow/`, 2026-12-27); this is the plan it was built from. The
pictures are a stand-in drawn by `sketch.py`: shapes and sizes, not looks.

![Arriving by the road; the start line; from the fire; back from the far end](eyes.jpg)
![From above](plan.png)

**In one line.** One huge wall with a shut gate, a camp of hunters at its foot, their training yard beside it, and a small valley round it that you can see
but not wander off in.

| What | Size and place (metres, the yard's own frame: the run goes along +x, +z is to its right) |
| --- | --- |
| **The wall** | along the run's left, 22 m from the yard's fence: 27 m high, 310 long, towers of 34, the gate's pair 40. It faces +z. Both ends run into hillside, so no end is ever seen |
| **The gate** | between its two towers, 14 m wide, 15 high, set deep, doors shut, light in the slits. The road ends at it. Nothing is behind the wall; Look draws roofs, a spire and smoke over it |
| **The camp** | 25 by 50 m between the road and the yard: fire, logs, five tents, a rack, a table. The hunters' life is here |
| **The training yard** | 60 by 30 m, level, packed earth, post-and-rail fence: Systems' stand-in with every coordinate, top and screen where it is, so no course changes. The time board stands at the camp's end; logs to sit on along the right |
| **The ground** | a gentle fall to a stream 70 m off, two or three soft rises, tall grass on them; steep wooded ridges beyond as the edge; the road leaves over a saddle to the west. About 220 by 130 m can be walked |

**What you see.** Arriving by the road: the gate ahead, the towers going away to the right, the camp's smoke at their foot. From the start line: the
targets straight ahead, the wall leaning over your left shoulder, hills and trees behind the targets and never masonry, so a target always stands out.
From the 5 m top plus a jump (an eye at 12 m) the wall is still 15 m higher.

**How it is made.** A small map of its own (`sim::harrow`, beside `underfall`), with the yard as its middle. The menu's "Courses" and the first hour go to
the **same** place: there is no second version. What we take from the valley is parts: the way walls, towers, tents and racks are written as tables with
a kind on each row. None of its ground or look. The way out is closed by the bowl's rule (past the edge you are set back).

**What it may cost, as targets.** A step under 30 us at the yard (the bowl's groves are 25; no animals live here). On the screen, under 700,000 triangles
(the bowl's middle is 1,040,000). Opening it: at most half of what the pit takes; measured on the page before it is offered.

**Order.** 1. Block-out: ground, wall, gate, camp, yard, walked by every mover, the four courses at their same times, pictures. 2. Look draws it, wall first.
3. Dress the camp; the hunters stand in it when Systems puts them there. The plain stand-in serves until 1 and 2 are done.

**Not sure.** (1) Whether the player should arrive on the road with the gate ahead, or start in the camp: from the menu, at the start line at once; in the first
hour, on the road. (2) The name. (3) Whether a small hunt later leaves from here by the road: the saddle is kept for it.
