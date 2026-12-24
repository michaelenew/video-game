# The roof: structure first (planned 12-23, starts next window)

The owner, 2026-12-23: "The roof of the underfall still seems unfinished. The crystals don't look good, the roots are too
evenly placed. This should register as something natural, crystals grow in clusters and on places that it makes sense for
minerals to be deposited. The roof needs to have some more structure and interest. Right now it reads like someone added
crystals with a brownian noise generator."

**Few and large.** Agreed with the Look lead:

- `underfall/geology.rs` (ours): 6 to 10 great ribs, cracks and seams that can be read from the wake ledge, as lines and
  centres, and `lift(x, z)` worked out from them: continuous across slab edges, how deep a rib or dome may go said in the
  table (the relief stays inside the slab), where a crack is sharp marked (narrower than a mesh cell it vanishes).
- Crystals (ours, replacing `crystals.rs`'s jittered grid, 1,265 clusters today): 200 to 350, of them 8 to 12 great ones a
  player could name, with satellites along their seam and long dark stretches between; the biggest hang lowest.
- Roots (ours): lines from where a trunk meets the roof, following cracks; tell Look where, so a tree stands above each.
- Look: the roof's mesh from `lift`, grain, damp and mineral colour along the lines; the crystals' shape and glow; the roots
  drawn from the table (today hashed along the holes' rims in `forms/lid.rs`); light pools from the baked light, 8 moving
  lights as now.
- First: the table and a top-down picture of it to Look, before anything is drawn. Look has the grown animals first.
- Before and after from four places, for the owner's eye: the wake ledge, the shore by the wreck, the apron, the hill.
- Nothing in the simulation reads the crystals, so sight in the rules does not change.

## Built: the crystals and the table (2026-12-24)

`underfall/geology.rs`: 7 cracks (jagged, with width, depth and kind), 7 great crystals, 4 folds, 3 hollows, 6 roots, and `lift(x, z)`.
`underfall/crystals.rs` now hangs its clusters from it: **321, seven of them great, for 1,265**. `plan_below.png` is drawn from the game's own
table (`plan.py`). In the game: `seen/before_after.jpg` (left before, right after: the wake ledge, the shore, the hill).

**The story it tells.** Water widened a leak in the roof: the fall's hole. The rock is cracked round it and round the hole the recruit fell
through, and one long crack joins the two. Mineral comes down the cracks, so crystals stand on cracks and nowhere else: most where cracks meet,
a run of small ones here and there, long dark stretches between. **The greatest, 18 m, hangs on that long crack, straight over the way to the
fall.** The one trunk a player ever sees pushes its roots along the cracks.

- The forest did not move: plants and stops read the old scatter (`crystals::lattice`), which is no longer drawn; `underfall_table` passes.
- The first plan put a quarter of the clusters inside the mountains, which come up through the roof on both sides; refitted.
- Look's answers are in: folds steep on one side, one plainly greatest, two middling, runs and not beads.

- **Second pass, the coordinator's eye (190 clusters read as lone blobs)**: small ones are strung along each crack, thick by a great one and
  thinning, and all the way down the long seam, so a line can be followed from the wake ledge to the fall. The great ones grew differently: two
  bursts, two combs along a crack, two single spars, one curtain along the lip of the east fold.

**Is it darker? The ground hardly, the roof yes.** Brightness of a patch of ground clear of words, before and after (0 to 255): wake 46.3, 46.1;
shore 32.9, 33.9; apron 33.5, 31.8; hill 47.4, 42.0. The light the crystals give the ground, as a share of the most, by the game's own formula:

| | before | after |
| --- | --- | --- |
| the wreck | .80 | .67 |
| the lake's shore; the Brackenmaw's fight | .79; .78 | .85; .97 |
| the middle of the lake; the climb's foot | .95; .88 | 1.00; .98 |
| trees of 9 m and over (106): the darkest tenth, the middle | .60, .96 | .80, .97 |
| the empty plain behind the fall | .92 | .30 |

So the way, the fight and the canopies are lit as well or better; the plain behind the fall is the one place gone dark.

**Still to come, all Look's drawing**: the cracks and folds themselves (today only the crystals show them), the roots from the table, and the
even fringe of hanging roots along the old rent's rim, which is still there and still too even.
Not judged: how it looks moving, on a real graphics card, or from the climb.
