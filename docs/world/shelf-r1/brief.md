# Shelf round 1 brief: the first minutes on top

**The job.** Players climb the waterfall out of the Underfall and step out on
the roof of the pit at (-24, 574), feet y 190.2, facing about west. Today the
top is a flat pale plate at y 190 with a few boulders, a tree line (drawn
only, no collision) and a two-horned mountain ~360 m west (top ~y 273). Both
blind walkers who got out went straight to the mountain, found it cannot be
climbed, and called the top "flat and empty". Make the first minutes after
climbing out worth the climb.

**The owner's wants, in the owner's words** (docs/world/lead-brief.md has them all):
- The hook is "what's up there" and "what's out there". Every tall or far
  thing a player can see has a way to it or a visible promise of one. The
  mountain is the strongest pull up there and pays nothing yet.
- "The world resists, and pays at once." A lure is a pull seen from a
  distance, a challenge between you and it, something you get the moment you
  overcome it, and a sight of the next pull.
- "Start dense, give space when things are too on top of each other."
  Something to notice or do about every ten seconds of travel.
- "Natural terrain needs to have a natural shape." No box edges, ruler lines,
  perfect discs, rows of identical props. A natural outline is defined once,
  as data; drawing and collision follow it.
- "Real life is intricate." Grass, bushes, trees, boulders, scree, fallen wood,
  clustered and varied.
- "Algorithmic environment building ... some details are worth hand
  authoring, some we should write an algorithm that does it for us then tweak."
- Up, and just out of reach: reward going up; show climbs the player cannot
  make yet; at least one that looks absurd; something visible at the top of each.
- Going up is jumping and dashing on courses that may sway, swing or move by
  magic -- never a slow climb.
- Magic is clustered: name this place's dominant school; its magicked nature
  mostly shares it.
- Signs of intent (something ordered against the randomness, clearly some
  creature's recent work, unexplained) are a tool, not a quota: at most one.
- Nothing traps: anywhere a walk gets a mover into, a walk and a jump get
  every mover out of.
- The Novice will play this (a plain jump and one dash). Size nothing so that
  only a full class gets through the main way; say what would change for it.

**Hard rules.** CLAUDE.md whole (fixed point, no floats or allocation in a
frame, every magnitude a knob, ask the terrain). The roof's top cannot hold
land today: everything on it is rock solids (boxes) -- natural shapes are made
of many solids following one outline. The Underfall lead owns x > -36 (the
exit stone, the hole and its rim, the spur, three broken rocks) and the sight
from the spur's tip (-11, 535) down into the pit: keep it clear. Everything
else on top is the Shelf's, in the Shelf's own file. Build through
./scripts/cargo.sh, -p the crate you touched, one cargo at a time.

**Optional source.** The Shelf's chosen premise ("the Moorings":
docs/world/decisions/0002_shelf_premise.md, docs/world/shelf-s0/premise_X3c.md)
-- the shelf is an island held down by its stems; what goes over the edge is
ballast. Use it if it makes a lure better; it is not a spec.
