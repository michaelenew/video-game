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

## The table, drawn (2026-12-24, 01:10Z)

`plan.py` holds the numbers and makes `plan_below.png` (from below, 100 m bar) and `plan_wake.png` (from the wake ledge, the game's own look).
Everything is a first draft for Look to move.

**The story it tells.** Water found its way through the roof and widened a leak: the fall's hole. The roof is cracked round that hole and round
the one the recruit fell through, and one long crack joins the two. Water carries mineral down the cracks, so **crystals stand on cracks and
nowhere else**: thickest where two cracks meet and where most water comes, a run of small ones, then a long dark stretch. The one great trunk's
roots push along cracks too. Folds of the rock hang between, dark and bare.

- **The way out is the brightest line on the roof.** The long seam runs from over the wake ledge to the fall's hole, with the greatest cluster
  (18 m) half way. Look up, follow the light, and you are looking at the fall.
- 7 cracks, 5 folds (5 to 9 m low), 3 hollows, 10 great crystals in 7 places, 217 clusters in all (1,265 today, none great), 6 roots.
- **Only one trunk counts**: the other four stand behind the pit's back wall (`roof::WALL_Z`, z 960). Confirmed: the wall stops every sight line to them.

**What the builder must mind**
1. `underfall::growth` lays the plants by the crystals' light (`crystals::table`), and `tests/underfall_table.rs` pins that table; the climbable
   trees are chosen from it. New crystals must not move the forest: growth keeps reading today's lattice, under its own name, or every tree moves.
2. A quarter of the clusters is less light. The pit must not go dark: the light each gives goes up (Look), measured from the four places.
3. Today's roots are hashed evenly along the old rent's rim (`game::forms::lid`): that ring is what reads as "too evenly placed". It goes.
4. The cracks as drawn here are straight between points: the table wants a jag every 15 to 25 m.
5. Bodies: the folds hang to 126 m over the lake. The top of the climb and the flights of birds pass nowhere near; check the camera's vault.
