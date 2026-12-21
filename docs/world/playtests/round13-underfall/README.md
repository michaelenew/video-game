# Round 13, the Underfall: three blind walks

Branch `claude/world-underfall`, after line13 (the coil) and top13 (the
summit) were merged. foot13 (the front step and the slot) was **held back**:
see "Not shipped". Three walks, `start underfall novice`: Sonnet on slot 1,
Haiku on slot 2, Sonnet on slot 3. All three audits passed, and all three
played their ten minutes.

## What each did

| Walk | Commands | Highest | Route | Falls / knocked out |
| --- | --- | --- | --- | --- |
| Sonnet 1 | `go -34 34`, loot, `go course`, held `raw w` 450 m to the pillar foot, `climb course`, `go lid hole` (looped back south, stopped under an 8 m ledge), fights near the wreck, `go waterfall swim`, `climb waterfall` x2, walked off the top | **y 142.4** on the coil at (-9.7, 579.2) | **The course**, by `climb waterfall`: the first walker to climb the main line rather than the lid hole | Walked off at 142 m and came down the falling water into the pool (y 79 at 600 frames, 58 at 900, -1.3 at 1800): **0 hp lost**. Never knocked out. Lowest hp 749 (fights) |
| Haiku 2 | loot at the wreck, `go waterfall` (stopped by "unseen" over and over), salves, watched the brackenmaw and the herd, `go crag`, two fights, retreats, `climb crag` | y 45 (a ledge at the Lip's height) | Neither: never reached the fall | None. Lowest hp 857 |
| Sonnet 3 | loot, salves, went down the slope from the wreck, fought b3 and b16, fought the brackenmaw (3 hits), swam toward the course, `go course` and `go lid hole` (long loop through dead trunks), blocked by a 9 m wall under the lid hole | y about 10 under the lid hole | The lid-hole way: blocked | Knocked out once at frame 31001 by the six-legged b32 after fighting at hp 64 with a spent spear; woke at the Lip, whole |

## What this says about the round

- **The coil works for a fall.** The one walker who climbed it walked off
  142 m up and lost nothing, which round 12's line could not promise
  (worst fall 999 hp there). The water at the foot of the coil carried her
  down slowly rather than dropping her.
- **She stopped at 142 m, not on the lid at 190.** The bot's `climb
  waterfall` takes the waterfall landmark's top (y 135) as the goal and said
  so ("this climb did not look for higher steps; the stone you came from is
  6 m behind you"). The coil goes on above her; she did not ask for it. The
  summit (top13) was therefore not seen by any walker.
- **The lid-hole way is still the one two walkers tried, and it loops.**
  `go lid hole` takes them south in a long loop and stops under an 8-9 m
  ledge. Twice this round.
- **The slot at (-3.7, 557.5) did not catch anybody this round.** Sonnet 1
  held `raw w` to the pillar foot and climbed from there; nobody else got
  that far.
- **The way there is the fight.** All three spent most of their ten minutes
  among the brackenmaw's herd and the critters between the wreck and the
  lake. That is the Creature lead's ground; it is noted, not changed.

## Pictures

From the fighter's camera (the rig's eye shots):

- `1_sonnet1_on_the_coil_y142.png`: where Sonnet 1 stopped, 142 m up: a disc
  of the coil and the pillar behind it.
- `2_sonnet1_landed_in_the_pool_after_142m.png`: the landing, looking up
  (pitch 60) at the pillar's edge. It shows little; the log is the evidence.

The top, from the lit game camera, hand-placed (no walker reached it):
[`../../top13/a_view_down.png`](../../top13/a_view_down.png) and
[`../../top13/b_far_tower.png`](../../top13/b_far_tower.png).
Over the pool, lit: [`../../line13/a_over_the_pool.png`](../../line13/a_over_the_pool.png).

There is no picture of the front step from the apron: it was not shipped.

## Not shipped

foot13 (branch `wt/foot13`, kept) built the front step and closed the slot,
and its walk-north test passes, but the clumsy bot from the apron to the
lookout fell from 10/10 and 9/10 to 4/10 and 1/10 (skill 75 and 50). The hop
off the step lands a body waist-deep in the bay at (-5.2, 552.8), where a
wader is not lifted out. That is the Engine lead's water rule; the ask is
with the coordinator.
