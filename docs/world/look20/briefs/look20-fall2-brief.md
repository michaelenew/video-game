# Dying, the pale sheet, and the climb out of the water

Read /home/user/video-game/target/look20-common.md first; it binds you. Worktree `bodies`, branch look20/flesh; merge claude/world-picture into it first (it has rows 24 and 29 already, not aa7ec3f5, which is on your branch only). Pictures docs/world/look20/fall2/ (animals), docs/world/look20/out/ (the swimmer).

A. THE DEATH FALL (`view::wild::fall`, aa7ec3f5). Seen in its film: as 29's and 24's legs fold the body RISES and hangs over the ground for most of a second, forelegs tucked, head up, and only then rolls. Likely cause, to check: `give_way` swings a shin's end under the floor, and the last `lift` (rest - lowest point) raises the whole animal by as much. Make it so:
 1. The body only ever comes down: a test over all baked kinds and every frame of the fall says no trunk box's middle ever rises above where it was a frame before (but for a bounce of 7% after it lands), and the lowest point of the TRUNK reaches the floor.
 2. Legs are laid along the floor where they would go under it; they never carry the body. The head and neck go down last and end on the floor.
 3. Row 4, and any wide one, ends as a body and not as scraps: no flattening of pieces against each other.
 4. The first movement shows within 4 frames of the killing blow. The owner's words were "just means they freeze then go brownish".
 5. A swimmer seen dying in the game: floats or sinks.
B. 29's PALE SHEET: at frame 220 of docs/world/look20/flesh/row29_walk_and_fight.mp4, skin grown across a raised limb and the flank, which touch at rest. Do not let a limb's skin join the trunk's away from the hip; a test over every move for triangles stretched past some multiple of their rest length. Bake again; no limit of the drawn-against-solid test moves.
C. THE CLIMB OUT OF THE WATER, if it stays small. The simulation now has `Grip::Out` (sim::state, `Ledge::clock` to `Ledge::out_frames()`), drawn today as the ledge climb. Draw it as a haul: hands on the bank's lip, chest up, a knee over, stand, water running off; `view::ledge` puts hands on a rim already. And the stroke is now 4 m in 62 frames: three kicks to a stroke, the hand still in the water while the body passes it.
Films from the fighter's own camera at real speed for each, before and after, with what is still wrong. Commit A, B, C apart; report A as soon as it stands.

LEAD, 07:12Z: row 29 is back on its OLD boxes on claude/world-picture (497fe023): fleshed it hits about twice as hard and Creature is looking at that. Keep 29 out of `FLESHED`; take that commit's version in the merge. The pale sheet was filmed on the fleshed 29: mend the rule for all kinds, but commit no fleshed skin for 4, 20, 29 or 32, whose boxes may still move (Creature says by about 08:30Z).
