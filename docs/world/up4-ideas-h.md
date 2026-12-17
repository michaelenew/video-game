# Up, beside the fall: 18 ideas (H)

Ideation for the Underfall lead. Nothing here is built or tested. Read-only work except this file.

## What was read

- The owner's words in `docs/design/plans/world-engagement.md` §2g, including the 2026-12-16 rulings: the fall is the objective, the unit is the **stop** (not a path), density beats size, the pit must feel teeming, and the trees, crystals, seed pods and stalagmites are the owner's own ideas.
- `docs/world/fall-view/` (README and pictures 0-3). Picture 1 was looked at directly.
- `docs/world/roof/` (README and pictures). Pictures 2 and 3 were looked at directly; 1, 4 and 5 are read through the README only.
- `docs/world/lures3-trials.md`: four blind walks. Testers asked for "a way up the cliffs" and "the brackenmaw den". H-hunt once jumped a brown ledge and crossed stepping stones in the low water. Nobody set out for the fall by name.

## What the pictures say from the wake spot

- The wake spot is about 546 m straight out from the fall's foot (wake about (-21, 24), foot (7, 569)). At that spot the fall fills about 22 % of the frame height, with two columns and mist at the foot.
- The cliffs either side read as sheer. No ledge, stair, sign or colour marks a route (fall-view 1 and 3).
- The one vertical on the skyline is a dark red post right of the fall, reaching the rim. It already reads as a column, but nothing on it says "climb".
- The debris heaps at the pool's far edge are a row of dark blocks, too low and small to read as steps (fall-view 2). They are about 40 m from the wake spot, so they are the first thing a player walks to.
- The roof is plain dark rock. Sky shows only through the hole the player fell through. The roof is the darkest value in the frame, so anything pale or lit is read first.

**Reading rule for this set:** at 500 m a climb is read through three things only: a silhouette against the roof, a light, or a moving thing. Each idea below gives at least one, and the top five give two or more.

## Novice numbers used

Walk 7 m/s, held jump 4.0 m high and about 6.3 m long, dodge 3.7 m, ledges at most 4 m up, gaps at most about 6 m (the owner's and the brief's numbers). **My margin, not the owner's:** plan ledges at 3.5 m and gaps at 5 m, so a newcomer who misjudges by a metre still makes it. These are checked on the movers (`sim::class::MOVERS`), never with the Bulwark, per CLAUDE.md.

---

## The ideas

### 1. Trees as columns, branches as steps
- **From 500 m:** pale tall trunks run up the fall's near side, each with a crown reaching toward the roof. The crowns catch light, so a line of them climbs the dark wall.
- **Up close:** a trunk with side branches at each step. Some branches canopy under the roof; some punch through to the next floor as smaller trees (owner, 2026-12-15).
- **Climb:** a branch every 3.5 m of rise; no gap between branches over 5 m. A held jump gets the first branch; a dash covers the odd gap.
- **Cost:** boxes for trunks and branches, made by the same tree algorithm as the great wood (spacing and kinds as knobs). Canopy shapes are new art from the Look lead. Boxes first.

### 2. Crystal lights on the roof, thickest over the climbs
- **From 500 m:** small cold points on the dark roof, brighter and denser above the route. The eye reads them as a lit line down to the fall.
- **Up close:** clusters of hanging crystal, uneven in size, with leafy growth bunched under them where they hang lower (owner's "stalactite style").
- **Climb:** each lit cluster sits over a ledge or a branch, so a newcomer walks toward the light. Light marks the route but never is the route.
- **Cost:** cheap. Emissive points and a density rule (more light near the fall). Crystal shapes and glow are Look lead work.

### 3. A stepped wreck stair at the pool's far edge
- **From 500 m:** the debris row becomes a stair. Heaps rise 1.5 m, 2.5 m, 3.5 m toward the cliff, so the row reads as a diagonal rather than a line.
- **Up close:** the heaps are the caravan's wreckage: crates, a cart, a split barrel, a torn cloth. Scavenge loot here (owner: armour and basic weapons).
- **Climb:** the first step is about 1 m off the pool edge; each step is 3.5 m or less; gaps between heaps 2 m or less. This is the first climb a newcomer can make from the wake spot's side.
- **Cost:** boxes plus a loot rule. Cheap. The rubble and wreck art is Look lead work.

### 4. Stones in the spray at the fall's edge
- **From 500 m:** pale flat stones hang in the spray along the fall's edge, a row climbing beside the sheet. The fall is the biggest shape in frame, so anything on its edge is read against it.
- **Up close:** flat stones stand out of the water at the edge. Some sit in jets that push up. At the top a stone sits behind the curtain: the objective.
- **Climb:** stones 2 to 3.5 m apart in height, gaps 5 m or less. Standing in a jet lifts a newcomer a metre or two, which buys the last step.
- **Cost:** boxes and a rule; the jets are vents (idea 7). Spray and water art is Look lead work.

### 5. Stalagmite ring at the foot, tops in steps
- **From 500 m:** a dense ring of pale stalagmites of graded height, tallest on the outside, makes a stepped silhouette in the mist. Density, not size (owner, 2026-12-16).
- **Up close:** each tip is flat enough to stand on. Drips from the roof make a sheen on the tops.
- **Climb:** the ring rises in 3 m steps with 2 to 4 m between tips. A route round the ring takes a newcomer up to the level of the fall's foot.
- **Cost:** boxes from the algorithm (count, spacing, a height law). Cheap. Stalagmite shapes are Look lead work.

### 6. Seed pods that sail down and across
- **From 500 m:** large pale pods hang under the canopies and drift on slow arcs. One drifts across the diagonal the eye wants.
- **Up close:** a pod is a glide platform. Step on and it carries you on a fixed arc, out and down, like a parachute (owner: "giant seed pods that you can sail down on").
- **Climb:** step on from a ledge up to 4 m high and ride a gap of about 6 m. The arc is fixed in advance, so every player's ride is the same.
- **Cost:** a drift (a box whose place is a function of the frame) plus a rule. Cheap. Pod art is Look lead work.

### 7. Updrafts you can see
- **From 500 m:** a thin pale shimmer rising off the pool or a stone, reading as a pillar of air.
- **Up close:** an updraft lifts whoever stands in it. Holding jump inside gains height faster. Spray goes up with it.
- **Climb:** inside the column a newcomer gains height to the next ledge. Ledges stay at 4 m or less, so the vent is a shortcut, never the only way (owner: "but that's not the only thing").
- **Cost:** vents already exist (`versus::Stage::vents`). Cheap. The shimmer effect is Look lead work.

### 8. An elemental lift between two posts
- **From 500 m:** a bright stone or disc goes up and down on a jet between two dark posts. It is the only thing moving on the wall.
- **Up close:** the owner's "elemental magic shuttle". Stand on the stone and a jet lifts it to an upper stop, then drops it back.
- **Climb:** two levels 8 m apart. The lift takes a newcomer past the first 4 m; the next ledge takes them on.
- **Cost:** a drift box on an up-and-down path. Cheap. The jet and stone art is Look lead work.

### 9. A slab you push off the ledge
- **From 500 m:** a flat pale slab on a high ledge, pointed at the fall. Flat things are rare on a wall, so it stands out.
- **Up close:** push it over the edge; it glides about 10 m and settles on a lower ledge. A newcomer rides it across (owner: "push a rock off that glides a bit").
- **Climb:** the launch ledge is 4 m or less high; the landing is lower, across a gap of 6 m or less.
- **Cost:** boxes plus a glide rule. Cheap.

### 10. A root knot swinging from the roof
- **From 500 m:** a dark root mass hangs from the roof on a chain and swings slowly over the drop. It catches the crystal light as it passes.
- **Up close:** timing. Jump from a ledge when it swings near; its arc carries you across.
- **Climb:** the launch ledge is 4 m or less; the swing covers about 6 m sideways. Its low point is the window, so a newcomer can time it by watching a few swings.
- **Cost:** a drift on a fixed swing. Cheap. Root art is Look lead work.

### 11. A hill that heaves up and sinks back
- **From 500 m:** a rise of ground in the pool swells, lifts and sinks back. The moving silhouette says "this place is alive" (owner: "hills that pop up and move, then subside").
- **Up close:** jump onto it at the top of its rise. It carries you up a few metres before it sinks.
- **Climb:** the rise is about 4 m. A newcomer gets on at the top and steps to the next ledge: a matter of timing, not a leap.
- **Cost:** a drift. Cheap. Heave timing is a tuning knob, not a rule.

### 12. The caravan's wreck on a high ledge
- **From 500 m:** a broken cart with a tarp on a ledge partway up the wall. A patch of colour on grey rock: the only warm colour near the fall.
- **Up close:** a stop with loot: armour, a basic weapon, a guard's body. What it gives is the Systems lead's call (survival subsystem still open).
- **Climb:** reached from the rubble of idea 3 or a branch of idea 1. A step of 3.5 m or less, a gap of 4 m or less.
- **Cost:** prop boxes and a loot rule. Cheap. The cart and cloth are Look lead work.

### 13. Creatures that climb the same route
- **From 500 m:** small pale creatures move in a slow line up a wall beside the fall. They are the only motion on the cliff, and the eye follows them.
- **Up close:** they use the same ledges the player would, so the route is worn into the world. This is the teeming question the owner wants asked: why is a sealed hollow so alive?
- **Climb:** the creatures' route is the reachable route by design. A player who follows them learns the way without a sign.
- **Cost:** needs the critter system and a route rule. Cheap if the critters exist; their look is Look lead work. **Runner-up for the top five.**

### 14. A fight that comes down the wall
- **From 500 m:** a dark shape shifts on a ledge halfway up, turns and comes down the wall. Motion is read first.
- **Up close:** a stop that comes to the player (owner, 2026-12-16: "some of which come find them (fights)"). The ledge is the arena; its edge is a drop.
- **Climb:** the way up is the way past it. The ledge must be wide enough to move in; the drop rule keeps the Novice on the ledge.
- **Cost:** reuse a small bestiary creature. Cheap if reused; the fight space is checked with `cargo run --release -p sim --bin fightspace`. Art is Look lead work if new.

### 15. A den mouth in the wall, lit and calling
- **From 500 m:** a round dark hole in the wall beside the fall, with a faint warm light. The only lit opening on grey rock.
- **Up close:** a tunnel into the cave, with blind cave dwellers and burrow marks. This is the owner's "old burrow or tunnel system". It answers the testers' "the den".
- **Climb:** a line of ledges, each 3.5 m or less, from idea 1's branches or idea 3's rubble. The mouth is about four steps up.
- **Cost:** a box tunnel with a light and a sound. Cheap. The mouth art is Look lead work. **Top five.**

### 16. The hole you fell through, as a light
- **From 500 m:** a pale disc of sky in the roof above the fall, the one bright point up there.
- **Up close:** from the top of a tree (idea 1) or the fall's top ledge you see the hole and the rubble cone under it. The way out waits for the rubble to be cleared later (owner, room left for later).
- **Climb:** a view, not a route. Nothing is climbed yet.
- **Cost:** cheap. The hole already exists; the light is a sprite and a rule.

### 17. The ledge behind the fall: the reward view
- **From 500 m:** a small ledge in the mist behind the curtain, a dark notch in the sheet at the top of the route. This is the goal of the climb.
- **Up close:** stand behind the sheet on a stone; the water sound fills the space; the whole pit shows from above (owner: "a cool reward ... to see that from above").
- **Climb:** reached by idea 4's stones and a jump at the sheet's edge. The last step is 4 m or less.
- **Cost:** boxes and a rule. Cheap. The owner wants less empty space behind the fall, so this ledge is small on purpose.

### 18. A sound that marks the stops
- **From 500 m:** you would not hear it at that distance; at about 100 m you would. Its job is to draw a player to a stop once they can see it.
- **Up close:** the calls of the den dwellers, the drip of the roof, the wreck's creak in the wind.
- **Climb:** no route. It makes the stops feel occupied.
- **Cost:** cheap. A sound patch in `crates/sound`, not in the game crate.

---

## The five to build first

1. **Trees as columns (1).** The owner named it; it is the biggest readable shape near the fall; one algorithm makes the whole set.
2. **Crystal lights (2).** Without light nothing else reads from 500 m, and it is the cheapest item here.
3. **Wreck stair (3).** The first climb, about 40 m from the wake spot, and the Novice's first lesson in climbing on objects.
4. **Stones in the spray (4).** It puts the way up on the objective itself, against the largest shape in frame.
5. **Den mouth (15).** The testers asked for it by name; it gives a destination with a reason to go.

Runner-up: **creatures on the route (13)**, for the teeming bar.

## Where the den could be

- **A. Beside the fall, west wall, its mouth about four ledges up.** Matches the owner's "beside the fall" and idea 15. Visible as a dark round hole next to the sheet from the wake spot. **My pick.** The land there needs checking with `camcheck`.
- **B. Where the testers already looked: the brackenmaw's area, about x -45, z 80 to 120.** H-hunt looked there for the den and never got close. It is about 80 m from the wake spot, so it works as a first stop and a rumour, with a track or scratch pointing toward A. It is not beside the fall.
- **C. Behind the fall.** Not a den: the reward view (17).

## Checks before any of this is handed over

Per the three standards: every route walked by the movers, `cargo run -p view --example camcheck`, `tests/spawns.rs`, the hunter for any fight (idea 14), and screenshots from the Novice's own camera at the wake spot. The heights and gaps above are plans, and the pit's and the fall's heights are not in the docs I read, so each figure needs measuring before it is trusted.

## Lures already in the world

The lures3 trials name six existing cues: the root gallery, the hulk's roof, the ring's stone, the drip garden's crown, the plug's ledge and the gouge's floor. The ring's stone may be idea 5, and the drip garden's crown may be idea 2. Whether they are the same places is for the lead to say; the log gives only the first frame each was seen, not where.
