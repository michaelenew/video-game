# The way up the near trunk (2026-12-24)

**The lead's ruling (03:46Z): a trial, kept as `root24.patch.txt`, not landed and not offered.** What it proves: a body runs up a stepped root
at full speed, 69 m in about 44 s with 8 jumps, and the view from up there is worth the climb. What is wrong: the limbs hang 8 to 50 m off the
trunk, so it is a road in the air; no drawing mends that.

**The next layout, in this order of say:**
1. **It grows from the trunk.** Every limb starts inside the bark and leaves it once; every shelf and the burl touch it. Only a limb's far end
   is in the air. The great roots come first (the drawing lead's list: two great, two or three middling, small ones, bunched, a wide bare bay
   toward the wake ledge, one forked), and the way uses one of them.
2. **Falls are kept kind some other way than by moving the limbs off**: a fall on to a lower limb of the same tree may cost something, if it
   never kills from full health (about 9 m is free, then 50 hp a metre); crossing limbs are set so that the one below is off to the side; the
   deep water does the rest.
3. **Round, not square**: the slabs' sides may lean in under the walk, so that the drawing can make a round limb without a foot off its edge.
4. The way stays runs and few jumps; the time stays under a minute.

The owner asked for a giant trunk that can be climbed. This is the way up the one trunk a player can reach, `(-250, 640)`, without the seed
pods (`docs/world/trunks23/README.md`, part 3 and the lead's ruling). A bonus: the waterfall climb stays the one obvious way.

**The line**: up a great root, across the fungus, out along two limbs.

Data: `crates/sim/src/underfall/root.rs`. Test: `crates/sim/tests/underfall_root.rs`.

## Does a body run up a root made of turned boxes

Yes. Measured on a chain of turned slabs, 1 m from one step to the next, each 0.27 m higher than the last and running 2 m on under it,
by the Novice and all five movers, on the middle and at 0.7 of the half width to either side:

- **Up**: 6.99 of 7.00 m/s (the flat), on the ground every frame, nothing snagged or hung. Steps of 0.35 m (19 degrees) also ran clean.
- **Down**: full speed, but **in small hops**: on the ground only 14 to 30% of frames on the root. A body's feet follow a floor that falls
  away only on the land, not on boxes, and the simulation has no sloped solid. The lead has ruled that this is fine; `arena::Terrain` is
  not touched.

## It must not be SEEN as a stair

The solids are stepped. The picture must not be. **For the drawing lead**:

- Draw each run (`root::RUNS`) as **one swept piece** along `root::point(run, s)`, which gives the spine, the top and the half width at any
  distance, and hide the slabs as boxes. No per-slab mesh, edge line or colour change: a line every metre is a stair whatever the shape.
- Run its top surface through the middles of the steps. The largest step is 0.2 m, so the drawn surface is then never more than 0.1 m
  (within a hand's width) from the top a foot stands on.
- The root is one piece across its three runs, broken at the two gaps; the limbs leave the bark and carry bark between them. Burl and
  shelves (`root::RESTS`) as growth, not as drums.

**Without that** the game drew every slab as a driftwood log lying across the run: a row of huge drums with the body buried in them,
unreadable. So there is a stopgap in `crates/game/src/arenas/mod.rs` (`run_piece`): each slab draws its own tread only, bent to a slope
(`root::piece`), in one tone of bark. The runs now read as smooth, plain ramps with no stair, within 0.1 m of where feet go. It is not a
root: square section, no bark, no growth. The sloped strip can be thrown away when the drawing lead has the real one.

## The pieces (from the data; heights over the lake)

One run of the climb, in order. 330 boxes in all.

| | what | length, size | height | to get there |
| --- | --- | --- | --- | --- |
| 1 | the root, foot | 38 m, 8.4 to 7.8 m wide | -0.5 to 10 | swim to it and walk up |
| 2 | the root, middle | 30 m, 7.6 to 7 m | 10.2 to 19 | jump 1: a 3.6 m break |
| 3 | the root, head | to the bark, 7 to 6.4 m | 20 to 27 | jump 2: a 4 m break, 1 m up |
| 4 | the burl | 12 m across | 30 | jump 3: 3 m up |
| 5 | three shelves of fungus | 10, 8.4, 9.2 m across | 33.4, 36.7, 40.2 | jumps 4 to 6: 3.0 to 3.5 m up, 1.9 to 3.8 m apart |
| 6 | the low limb | 42 m, 5 m wide | 43 to 50 | jump 7: 3 m up |
| 7 | the leaning limb | 54 m, 5 to 4.4 m | 50 to 64 | walk on to it |
| 8 | the crown limb | 62 m, 6 to 3.6 m | 67 to 69 | jump 8: about 3 m up |

The root is about 100 m of running for 27 m of height (the ruling asked about 24 over 80 to 100). The crown limb is come on to about two
thirds of the way along: the run out to its end is about 27 m, and the rest goes back toward the bark, stopping 4 m short of it.

**Where it is.** All of it stands in the deep water on the trunk's east side, x -185 to -117 (the root's foot at -124, 538). The proposal had
the shelves and limbs round at bearings 250 to 285: **the water there is 0.6 m deep**, not 2 to 3, and a fall from 40 m into it kills. So the
way was brought round into the deep sector, and laid out by a search so that no walk off a higher piece lands on a lower one from a height
that hurts.

## Measured (`tests/underfall_root.rs`, 7 tests)

- **Climb**, scripted, from the water off the foot to the end of the crown limb: Novice 44 s, Champion 44, Reaver 43, Elementalist 43,
  Blood mage 43, Dual mage 44. One pair of scripted hands with no hesitation: a player will be slower.
- Every run walked up and down, middle and both sides, all six: full speed, no snag, no hang. With a dodge or a jump pressed on the way:
  nothing caught.
- A swimmer gets up on to the foot from off its end and both sides.
- **484 walks off** every run (both sides every 2.5 m, both ends) and every rest (eight ways), by the Novice and the Dual mage: none cost
  health, none left anybody hanging. (A tick of 1 to 3 health on settling is not counted: under 10 passes.)
- At points 3 m out from every run and rest the water is 1.6 m or deeper (points under the trunk's own foot are moved out to its flank).
- Nothing else in the place is within 3 m of any piece but the trunk; all of it is 90 m or more west of the fall's climb.

**Steps are 0.2 m at most, not the 0.27 first tried**: a jump rises 0.27 m in its first frame, and taken right against a riser that tall it
lost its forward speed, as against a wall.

## Pictures

![From the west shore](shore.jpg)

`shore.jpg`: the way reads as a way: a bending pale road out of the water, then two more above it. **It does not read as a root**: a concrete
road on props of nothing, the trunk behind it untouched. The lead saw the earlier one and did not offer it ("a concrete flyover"); the bends
and uneven widths since make it less ruled and do not change that.

![At the foot](foot.jpg)

`foot.jpg`: **still a blunt block at the end**, though the data dives (top 1.3 m under the water at the tip, out of it from about 4 m).
Why the picture does not show that is not diagnosed.

![On the root](root.jpg)

`root.jpg`, looking a little down along the middle run: the bends and the narrow show. Flat grey planks.

![On the low limb](limb.jpg)

`limb.jpg`, on the low limb (taken before the bends were put in).

![At the end of the crown limb](crown.jpg)

`crown.jpg`, **the reward**: the lake, the fall and the course's stones. The end is narrow now; still a square cut.

## The camera on the root

The body was out of frame in the first picture on the root because that picture **looked up** (pitch +0.15). It is the camera's own
level-up look and the same anywhere: looking up, the eye comes in to the head (0.65 m back, 1.7 m over the feet, at every point of every
run, facing uphill, downhill, out and in) and the body drops out of the bottom of the frame. `look_up_flat.jpg` is the same on the flat of
the low limb. Measured from `camera::eye` and `eye_under`: **nothing holds the eye on the root**, neither the slabs overhead nor the
trunk. Not our shape, and nothing was changed for it. It does matter here: a person running up a 15 degree root looks up it.

![Looking up on the flat](look_up_flat.jpg)

Also seen: looking level and **downhill**, the root 9 m behind stands as high as the eye (2.3 m), and its surface fills the lower third of
the picture. That is the slope itself. `camcheck` cannot judge either: it walks the ground, and counts a route along the root as inside a
solid (1187 of 1419 frames skipped).

## The shape, as grown

Each run has its own uneven bends (0.4 to 1.1 m aside, kinked, two or three a run) and widths (84 to 118%) (`Run::grain`). The root's
foot goes down into the lake over its first 10 m, from 3 m wide. The crown limb thins to 1.5 m over its last 15 m and droops 0.9 m.
330 boxes. All 7 tests pass on this shape (climb 43 to 44 s, 484 walks off cost nothing), and `play`'s `placed` (13 of 13).

## Still wrong

1. The foot's end still shows as a block in the picture (above).
2. Going down is small hops (on the ground 14 to 30% of frames): Engine's, to be mended later. A jump pressed while running down may be
   taken a moment late.
3. It is drawn as ramps, not a tree: the list above for the drawing lead. Nothing draws the bark that should join limbs to trunk.
4. **The limbs are not the tree's** (below, "Against the trunk"): the biggest fault of shape left.
5. The climb was not walked by a person.
6. The crown limb is joined about two thirds along; the run out is about 27 m, not 60.

## Against the trunk

**The limbs stand far out from the bark.** Worked out from the data against the solid trunk: the low limb leaves 8 m off it and is 39 m off
at its end; **the leaning limb is 38 to 50 m off it all its length**; the crown limb runs from 4 m off to 66. The search that laid the way
out to keep every fall free pushed the runs apart, and nothing in it held a limb to the tree. As built, the low and leaning limbs are a bow
in the air held by nothing at either end but each other and the crown limb. It climbs and it reads as a road; it does not read as limbs, and
bark drawn on it will not mend that. The next layout should hold each limb's root to the trunk and accept the search's cost elsewhere.

`trunk_gap` (the drawing against the solid):

- **On this branch and the line** the trunk's drawing is **not yet held to its solid** (that work is on `origin/claude/world-picture`):
  drawn 7 to 15 m out past the solid from the water to y 70. No run is inside it anywhere. The burl and the three shelves are partly inside:
  near edges 2.9, 5.0, 9.0 and 5.3 m into the bark; the second shelf wholly.
- **With the drawing from `world-picture`** (its files checked out for the one measurement, then put back; nothing merged): within 0.5 m of
  the solid. No run is inside it. The burl **stands 2.7 m clear of the bark** (it should touch), the three shelves' near edges are 2.2 to
  2.6 m into it, which is right for fungus.
