# The step-off, from the Shelf's side (Shelf designer, 2026-12-06; options, not a decision)

**The arithmetic.** The Strider's head tops out about 85 m over ground it can stand on. The Shelf's top is about 330 m. Whatever we build, 245 m remain. A walk of 245 m at a slope the land allows (`terrain_steepest`) is 600-800 m of path, two to four minutes. So the question is not only what hangs at 85 m: it is what the player does for those minutes, and whether the top, unseen until now, is held back long enough to be a reveal. All three options below keep the top out of sight until the last turn.

Premise anchors (X3c): stems are braided cords holding the Shelf down; the Throat is one cord's open top; the Spill's hawser is another, taut, going over the lip; the Hangs are the underside with the lift-bulbs the Strider eats; the Brow is where the Strider's head comes level; the Flue comes up inside the Brow's wall two metres from the step-off.

## Option 1: The Sag (the edge dragged down)

**Structure.** Where the Strider holds the Shelf hardest, the mooring drags the crust down like a tent pulled at one pole. A 600 m wide fold of the rim sags to 85 m and runs up, at about 20 degrees, as a long grassed ramp (the Brow) into the Combs and the plain. Evidence: the edge is lowest exactly where the Strider's weight on the bulbs holds it, and the crust's cracks radiate from the Stem. This is the most literal "mooring drags the edge down".

**Underfall's view.** It changes the skyline: one notch where the shelf's edge visibly droops toward the Stem. That is a readable hint, but it also announces the way up from the first second, which decision 0001 condition 4 and §2e's "top unseen" are against.

**First ten seconds.** You step off onto grass at the sag's toe. The camera looks up a long ramp at fins, mist in the slots and a sky with the Drift in it. Turn round and the basin is a coin. Clear and generous, but the Shelf's top is a visible slope, not a reveal. The 245 m is a hike up a hillside: an anticlimax in the middle, an arrival without a threshold.

**Intent §3.** Weak: nothing feels dangerous; the exposure is the view.

**Cost.** Land: exists (the valley's land function and Terrain). The whole Shelf must be authored on a tilted frame at the Stem; every Shelf place sits above a ramp, so its Combs start 245 m up a hill. Streaming of a 245 m rise: planned (3D-distance). No floors, no drift.

**Underfall must match.** A drooping notch in the skyline; the Stem's foot beneath it; the Strider's stand 85 m below the toe.

## Option 2: The Whorl (the cord is the climb) -- recommended

**Structure.** The arrival stem is the outermost cord, where it meets the rim. A stem is braided stone: strands wound round each other. At 85 m a strand has been spliced, and the splice stands out as a **Cleat**, a stone flange (a ledge the size of a hall, 40 x 25 m) where the Strider's head comes level. From it one strand's groove winds up and round the stem as a road, a **whorl**, 8-15 m wide, on the lee side (away from the basin's open view) for the first turns, then out onto the sunward face. About 700 m of road, 2.5 turns, rising 245 m. Short strand-ridges between turns are the shortcuts for movers (below). At the top the strands splay and fan into the crust: the fan is the Brow's grass lifting at its roots, the tug in the soles is the cord under tension.

**Why it exists.** It is the reveal's evidence at a place the player cannot misread as ordinary stone: you climb a rope. The same braid is the Throat's rim at minute 40 and the hawser at the Spill. The player has walked up a cord before being told it is one.

**Underfall's view.** Nothing new. The Stem is already "a cliff with a colony nesting on it"; the whorl is its strand-grooves, visible as texture and as the colony's roads. Optional hint (already approved as optional): pale bands on the stems.

**First ten seconds.** 0-3 s: you step onto the Cleat. The Strider's head drops away beside it; the wall is above you, braided, a road leaving round the curve. The camera is low and pushed against the wall: the *smallest* answer first. 3-10 s: the road comes out of the lee. The basin opens, a long way down, the dusk's oval across the lake, the Drift's belly big over the horizon. Anticlimax is avoided because the height is earned in stages and the top is hidden by the stem's bulge. Minute two: the last turn; the road runs into a fan of strands; you step through grass into the Brow, and the whole Shelf is in front of you, the largest answer, with the Drift behind your shoulder. The step-off at 85 m is a threshold, and the arrival at 330 m is the reveal. That is the better design: the tease is kept by a short climb, which reads as the player's own, and it runs the "tug" of the premise's §5 through every step.

**Intent §3.** Strong. The road is 8-15 m wide and reads as a ledge on a sheer wall; a fall off it lands on the next turn of the road (15-35 m down, a few seconds' walk back), or on the Cleat. True falls to the basin exist only at two short, bone-pole-signed places. Fear is the wall of air; punishment is rare and small. The Underfall's lesson "a miss costs a little" holds.

**Movers.** Walked by all (road slope within `terrain_steepest`). Shortcuts: Champion wall-jumps strand-ridges and Rushes the flat runs; Reaver drives up with Gallows; Dual mage hops and blinks between turns; Elementalist raises stone to the next turn; Blood mage walks (her kit has no height; she is not asked for any). Bulwark is not considered, and the road is walkable anyway. No section is sized to the Bulwark, per CLAUDE.md.

**Cost.**
- Stem wall, Cleat, whorl road, strand-ridges, fan: boxes plus relief on Terrain, 245 m tall: **exists** (boxes, relief, `forms`), authored as one place; a handful of the 64-box budget if the wall is relief.
- Drawing a stem 245 m tall with the basin 330 m down: **planned** (3D-distance streaming; the basin as a low-LOD coin).
- Strider's head docked to the Cleat, head carried by the ride: **exists** (the Ridgeback ride, mounted part's own up) with the Strider's reach tuned to hold at the Cleat; scripted pose only.
- The tug (camera tremble, grass sway at roots): **new, small**.
- A world frame shift at the Cleat (basin to the Shelf's frame): **exists** (`sim::valley::open`, `World::shift`); Terrain vertical range needs checking.
- No drift, no floors: the whorl is only land.

**Underfall must match.** One stem (the Strider's feeding stem) whose braid and strand-grooves are drawn as the road's, with the Cleat modelled at 85 m on its outer face; the Strider's stand at the foot with the reach to the Cleat (within a metre or so); the colony's nests off the whorl, not in the way.

## Option 3: The Curtain (up through the Hangs, out of the Flue)

**Structure.** The crust's underside lets down root-curtains and lift-bulb vines. Near the Stem they reach to 85 m, where the Strider's mouth meets them. You step off its head into a mat of roots and net-moss in the Hangs (root halls, bulbs, dusk). You climb inside the curtain, up the roots and the Flue, a breath-lifted shaft (vents: **exist**) through the crust, and come out inside the Brow's wall, two metres from where the premise places the step-off. This makes the fold-back (1) the whole arrival.

**Underfall's view.** Tassels reach farther down at one stem; hazy, drifting. A small change.

**First ten seconds.** In the underside, dark, the bulbs lit, the Strider's mouth working next to you on them: strong and strange, but it *spends the third Window's reveal* (the Strider feeding on the bulbs, minute 9) in the first seconds, and the premise needs that scene fresh. The top is unseen until the Flue's mouth: a good reveal. The 245 m is a climb inside the dark: the player does not see the basin, so the "largest answer" is delayed to the exit and there is no look down until the Brow.

**Intent §3.** Medium. Nets and moss catch falls (cheap, measured); but a dark roots climb is cluttered rather than frightening, and a breath-lift is easy to misread.

**Cost.** Holes in the crust and the Hangs, planned floors (land walked on and under) are all **planned**, and the arrival depends on them. That puts the unbuilt feature on the critical path. Cost critic's rule (nothing on S1's path): broken.

**Underfall must match.** Drooping tassels; the Strider's mouth under them.

## Recommendation

**Option 2, the Whorl.** It keeps the Shelf's top unseen for minutes of climbing and then gives it all at once; the climb is the reveal's first witness (you walk up a cord and feel it pull); it changes nothing the Underfall's players see; it is the most exposed and the best-bounded answer to intent §3; and it is built from exists-today parts (land, boxes, ride) with only the 3D-distance view planned. Option 1 is the cheapest to understand but announces the top and makes the climb a hike; Option 3 is lovely but spends the Windows' scene and puts the floors stack on the S1 path.

**Open questions for the Underfall lead.** (a) Is the stem's outer face on the Stem district's cliff where a Cleat can be modelled at 85 m, with the colony's nests off it? (b) Can the Strider's pose hold the head at the Cleat for the step-off without a physics carry? (c) Is the vertical range of one Terrain place enough for 245 m, or is the whorl two places with a frame shift at the first turn?
