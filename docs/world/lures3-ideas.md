# Lures, round 3: stops (ideas first, then the cheapest build)

Ideator `lures3` (branch `lures3`). Module `crates/sim/src/underfall/lures3_a.rs`,
tests `crates/sim/tests/lures3_a.rs`. Rows are in `docs/world/lures.md` under
"## Round 3". This file is the volume the brief asked for first: twelve
or more different stops, one line each, with what a **Novice** (walk 7 m/s, held
jump about 4.0 m, one 3.5 m dodge, no wall-jump, no ability) overcomes and what
the stop pays. A stop is a place worth stopping at, or a place a fight comes to
find the player in; none is on a corridor and none is first.

Sizing used everywhere: a step up is at most **3.2 m** (the held jump is 3.9-4.0
m, so a 0.7 m margin), a gap is at most **5.0 m** across at the same height
(a plain jump carries about 6 m level; no dash is counted), a drop is whatever
the catch aprons forgive (9 m on rock, as on the way down).

## The ideas

| # | stop | one line | overcome | gained |
| --- | --- | --- | --- | --- |
| 1 | **Root stair** | The near pillar: a tree-trunk's buttress roots step up its flank to a gallery in the roof's first branches, off the line to the fall. | Three root-steps of 2.7-3.0 m, each a hop with a landing. | The whole pit seen from 8 m up and the fall's shaft seen across it: "you are rewarded for going up". A nest shelf (sign). |
| 2 | **The hulk** | The caravan's wagon, thrown on its side across the foot of the debris, its wheel and canopy-bows a silhouette from where you come to. | A 3 m hop onto the upturned wheel, 2.6 m onto the bed, a squeeze at its tail. | A roof to stand on and look from; the lee inside it (a cache site for the Systems lead); the dead lie by it. |
| 3 | **The echo ring** | A ring of fallen slabs round a bare gravel floor, three gaps, a stone in the middle: where a fight comes to you. | Nothing to take; the ring's lip (2.6 m) is how a Novice with one dodge gets off a blind thing's line. | Ground to fight from and to leave a fight by; a stone to circle; a cache in the middle that makes you cross the gravel. |
| 4 | **The drip garden** | Where the creek leaked down, flowstone steps up toward the fall's bank among stalagmites of every size, a pool on each step. | Four flowstone steps (3 m) through a thicket of stalagmites that make a Novice choose a line. | Spray on the face, the first sight of the fall's light on water; a sink of clean water; every straight line to the fall crosses it, so it is the fall's own approach. |
| 5 | **The plug** | The caved-in narrow tunnel: a cone of rubble against the west wall, its mouth packed solid, light and air through a chink. | A rubble stair climbed in four 3 m steps up the wall to a ledge. | A look through the chink into a tunnel that goes on (the loop back, later), a draught on the face, scratch-marks going in: the thing went this way. |
| 6 | **The gouge** | A trench 5 m deep and 8 m across torn across the floor by something passing under: the tracks of the great monster, seen as size. | Down a 3 m scree lip into the trench, out by a rubble ramp at the far end. | A sense of scale (the width of the thing), cover to creep in, a short cut under a ridge; tracks converge in it (teeming). |
| 7 | **The roost** | A shelf 9 m up on the wall under a cluster of ceiling crystals, white with droppings; the dwellers come down from it. | A scree ramp in two 3 m steps. | Light (the crystals), sign (dung, shed skins, nests), a sight over the plain. A fight comes down from it. |
| 8 | **The midden** | A heap of caravan bits, bone and cut stone piled in a hollow by something that collects; it is too tidy. | A 3 m climb over the heap's lip. | A find site (Systems) and a question: who stacks? |
| 9 | **The nursery** | An alcove behind two boulders with eggs in a bed of warm sand. | A squeeze between boulders (1.6 m), a 2.5 m hop. | A sight of the brood; if you take the way through, the brood's keepers come (a fight). |
| 10 | **The arch over the sink** | A natural stone arch over a 10 m sinkhole glowing from the burrow below. | A 3.2 m climb onto the arch's root, a 4 m span. | The view into the burrow's mouth below and a shortcut across it. |
| 11 | **The stepping creek** | The leak's creek braided across the floor, stones spaced 2-4 m. | Hops over water (a miss costs only wet knees). | Cress and water (Systems) and the creek's tracks to its source. |
| 12 | **The warm vent** | A hollow where the floor is warm, the fern and glow-moss thick, and life gathered round a draught from below. | A 3 m bank round the hollow. | Warmth and a question (why is a sealed pit warm and alive?); an updraft that a later class can ride. |
| 13 | **The ribs** | The dead burrower's old cast shell or ribs arching over a way: curved ribs a Novice walks under and can climb. | Stepping up each rib's root (2.8 m). | A canopy to see the roof's holes through; bones that read as a larger thing than the monster. |
| 14 | **The lamp stalk** | A single stalagmite 14 m tall, lit by a crystal that hangs straight over it, drip landing on its tip. | Nothing: a landmark to be seen and walked to. | A reason to cross open ground; a pool under the drip with life round it. |
| 15 | **The drift ferry** | A slab of the roof's fallen stone that drifts across a water gap on a slow cycle. | Timing a 4 m hop onto a moving box. | A shortcut that skips the drip garden. Needs the engine's drift table. |
| 16 | **Sound pit** | A bell-hollow floor: footfalls ring and carry; blind things come to the sound. | Crossing it quietly (walk, not run) or fast and loud. | The creature lead's blind hunters have a place to hear from; the loud route is faster. |

## The brief's open questions, answered

1. **Where on the rubble is the wreck?** The hulk lies across the foot of the
   debris, 25 m out from where you come to, with the dead along the way you fell:
   not seen at the first look (the first look is out, over the pit); seen on
   turning, its wheel and canopy-bows against the lit debris. Found as you go.
2. **Where do you come to?** Thrown clear: on the debris, on the lowest terrace
   at about (-20, 9, 66), face out (+z, the lit pit), the hulk behind and left. First
   thing in view: the one shaft of daylight on the far water, with spray in it.
3. **The morph?** In the hulk, in the lee behind the driver's bench: a 2.6 m
   climb onto the bed and the squeeze at the tail. What finding it asks of you is
   the Systems lead's; the place is there.
4. **What says "up, by the fall"?** Light. The two holes are the only daylight;
   the one over you is above any jump (the Lip is 36 m over the debris), its rim in shadow. The fall's shaft is wide, lit,
   moving, and every growth bends to it. The drip garden's steps, the pillar's
   roots and the gouge's tracks all point toward it.
5. **The great monster?** Heard and read as scale, not seen: grit falling, a
   slow scrape through the rock from the plug's side, and the gouge's width.
   Creature lead: not built here.
6. **First mid-sized goal?** The root stair's gallery (8 m up, about 150 m from where
   you come to), to see the pit and the fall. On the way: the hulk, with the
   dead and a cache.
7. **The caved-in tunnel?** The plug, on the west wall at (-138..-154, 252): a rubble stair up the wall.
8. **10-15 minutes?** A straight line is under two minutes of walking; the
   time is not in distance. It is in what the line passes: from the first stop to
   the fall it crosses the echo ring's apron, the drip garden's four steps and
   the fall's own climb, and each stop is 50-90 m from the next so that the
   player is always in sight of two. The near pillar (the root stair) stands 60 m
   off the straight line, west.
9. **Keep, move, reuse?** Keeps the Lip as the rim of the new hole, the terraces
   as the debris, the herd's water on the way (stops near it, not in it), the
   pool and fall as the objective, the stems as the roof's pillars. The chimney
   is not needed (nothing wall-jumps; nobody climbs back to the hole).

## What was built, and why those

Built: **1 root stair, 2 the hulk, 3 the echo ring, 4 the drip garden, 5 the
plug, 6 the gouge** (the six that map onto a different kind of stop: up, a thing
to climb in, a fight comes, the objective's approach, a mystery of the pit, scale
of the monster); each needs different things of the other leads, so the set
shows the range. Not built and why: 7-9 are variants of 1-3's place with a
creature behind them; 10, 15 want the engine (a drift, a hole in the land); 11
needs water the land builds; 12 a vent is round-2 raw material (WB1) and the
Novice cannot be told to want it; 13, 14 and 16 are Look's before ours.

## What each stop needs from the other leads

Built, 162 boxes (7776 bytes) in all: root stair 24, hulk 14, ring 28, garden
36, plug 24, gouge 36. Nothing here is a creature, a find or a drawn tunnel.

| stop | creature lead | Systems lead | Look lead |
| --- | --- | --- | --- |
| 1 root stair | Roosters or nesters on the gallery (8 m up, three 3 m hops, so only a thing that can climb or fly gets there: a reason to be up there); two nest lumps are the sign sites. | Nest eggs as food (the morph's feeding is theirs); nothing else. | The trunk is a 7 m-through wood box to the roof: draw it as a stem with roots and a canopy; crystals over the gallery so it is lit; the gallery's light is the pull. |
| 2 hulk | Carrion feeders at the wreck (they come to a body, so the dead along it are bait); the dead are not built. | The cache: a find in the lee under the bench, a second on the bed; the morph's place (open question 3); dead with armour and a spear. | A wagon: the bed, the upturned floor, the bows and the wheel are boxes in `lures3_a::solids` and want a table like the town's (`sim::arena::hearth`). |
| 3 echo ring | **The fight stop.** Blind or half-blind dwellers that hunt by sound, coming through the three 8 m gaps; floor 30 m across (a Novice crosses it in 4 s); footfalls on the ring floor should carry (a loud material); slabs 2-3 m high they cannot climb and a stone 3 m high; a charge lane of 8 m through each gap. Ask the creature lead for a perception by sound and a hearing radius. | A cache at the stone, so the floor has to be crossed. | Slabs as slabs, not lumps; a gravel floor (not `Sand`, which a burrower reads as soft). |
| 4 drip garden | Cave life in the stalagmites (cress-grazers, blind fish at the bed); a thing in the water under the steps. | Clean water and cress at the crown; wet and dry footing. | Flowstone and stalagmites as drawn stone with drip and spray; a pool on each step; the crystal over them lit; the sheet's face from the crown (20 m off). |
| 5 plug | A scratching, a tremor, grit falling from the ceiling near it (Look and sound); a thing behind the rubble the creature lead can leave for later. | Nothing: the plug is the tunnel's door for later (a rubble that can be cleared: Systems or the lead's). | A mouth: the lintel and jambs are lumps standing on a slope with the wall behind; draw a dark opening and a draught; the carve into the wall is the lead's (`Plan::carves`), not mine. |
| 6 gouge | Tracks and their makers: the great monster's passing, read from the width; an ambush from a berm (3 m up) onto the trench; the hunter's loop should not enter it. | A find in the trench (a shed piece, a bone). | Berms as thrown spoil with a worn floor and claw marks; the track under it. |

Not built and left for the lead: the opening cutscene's end (the player comes to on the lowest terrace at about (-20, 9, 66) facing +z); the roof; two holes; the plug's carved opening; the fall's climb.
