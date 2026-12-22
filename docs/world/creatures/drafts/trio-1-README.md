# Trio 1: how the three meet at 6:00

The Motes, the Fenstilts and the Brackenmaw. Pages: `trio-1-motes.md`,
`trio-1-fenstilts.md`, `trio-1-brackenmaw.md`. Times are §2d of the plan.

**The principle:** the lights are the warning, the herd is the reader, the
hunter is the cause. The player is shown all three links and, if watching,
works out the chain: *dark means hunter; heads up means close; the rush comes
from the dark.*

## The scene, beat by beat (about 6:00 to 8:30)

| Beat | Time | What happens | Who does it |
| --- | --- | --- | --- |
| 1 | 5:30 | The player is at the lake's edge. The herd drinks, heads down, the young at the shallows. Motes lit on their backs and on the player's own ring. | herd: Drink; motes: Glowing, Gathered |
| 2 | 5:50 | A patch of the lit field in the ferns, 30 m up the shore, goes dark and starts to move, always keeping behind the herd's edge. The player's own motes stay lit. A thin falling tone. | hunter: Stalking (musk); motes: Shy |
| 3 | 6:00 | Every head in the herd lifts at once, ruffs raised, all turned the way of the dark. Adults close round the young; one young is at the water's edge, wading out of reach. The whistle. | herd: Alert, Lift, Call |
| 4 | 6:05 | The dark stops 8 m from the young. The fan rattles once. The hunter is visible for the first time at the ferns' edge: long, low, blue-black. | hunter: Rattle (Stalking to Hunting) |
| 5 | 6:08 | The rush, sideways-on, from the right: Side Rush onto the young, a Snap to the neck. The young goes down. | hunter: Side Rush, Snap (scripted) |
| 6 | 6:10 | The stampede: the herd goes from the lake along one lane past the player's side of the shore, whistling; the ground shakes. The player outside the lane is safe; a player in it is shoved. | herd: Stampede (drawn, a drift lane) |
| 7 | 6:20 | The motes scatter with the noise, and come back, brightening. The dark patch is now over the carcass. | motes: Scattered then Glowing |
| 8 | 7:00 | The hunter drags the carcass to the ferns' edge and feeds: head in the ribs, slow. The herd is at the lake's centre, heads up. One adult stands at the edge, calling. | hunter: Fed, Carcass Drag; herd: Alert |
| 9 | 8:00 | The hunter is Fed and slow. It lifts its head every few breaths. The player could approach on its left, in the dark, where the player's own ring goes out. Or watch. Or leave. | hunter: Lift and Look; the player's choice |
| 10 | 8:30 | If the player strikes it, or enters its Lift and Look cone within 12 m, it turns Wary and the fight begins. Otherwise it feeds to the end of the shade and sleeps. | hunter: Wary, Hunting |

## The scene clock

One small shared counter holds beats 2 to 8. After beat 8 the hunter is an AI
(see the hunter's page); the herd and motes stay on the clock. The clock
should end when the shade ends. It is the only save state added for the
three species.

## What a watching player has learned by 8:00

- Dark patches are hunters, and they stop when they have food.
- The herd lifts its heads a beat before the rush, and turns the way it will
  come from.
- It strikes from its right.
- A fed hunter is slow, its head is in the ribs, and its left is the safe
  side.
- The dark hides the player too.

## What the three need from each other

- The motes need the hunter's position and musk radius: one number, one
  vector.
- The herd needs the motes' brightness near the shore: one number.
- The hunter needs the herd's heads (a count) to decide whether to stalk or
  wait. In the slice this is the scene clock.
- The three need the shade: a function of the frame number.
