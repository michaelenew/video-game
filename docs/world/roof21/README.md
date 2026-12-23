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
