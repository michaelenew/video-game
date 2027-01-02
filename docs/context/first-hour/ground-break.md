# Upper bowl ground break

The [live quarry hunt](quarry.md) comes first. The same creature drives the
ground on the High Plane test field and in recordings above the Underfall.
Follow the [owner decision](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29)
before revisiting camera work.

## Visual regression check

An overhead replay exposed a frozen first mound even though the mesh builder
produced 468 vertices at tick 4 and 4,860 by tick 700. Publish a new mesh handle
when replacing the moving soil. Inspect the same view before and after the strike.
A passing contact or vertex count alone cannot establish that a player saw it.
The fixed-camera patch changed at 395 pixels by tick 20 and 1,224 by tick 80
in the 800 × 450 capture. Both counts were zero before changing handles.

## Read the ground in play

- Follow the buried root. The soil rises in place and settles half a second
  after pressure passes, leaving a crease through the turn. The moving rise
  should suggest a mass much larger than the feeding tip. A stationary,
  buried creature cannot keep throwing earth.
- Only a solid plate crossing the ground ploughs up banks. The girth sets
  the width and how much soil flies out. A fishing tip makes a small scuff.
  Follow a swing across the grass. The leading side should throw more
  earth. Look for wet scrapes along the motion, strips of sod turned over
  in clumps and broken patches of roots. Watch the outside of the turn
  for repeating pale teeth or two matching banks. Either makes the track
  read like a road. Do not draw a disc or a ring following the root.
- As the creature commits, watch the patch swell over the real burst radius.
  The root eruption and an unopposed slam throw fragments along radial cracks
  that stay at the hit. The slam uses the tip, even when the root is many
  metres away. A repelled strike must not leave a false impact.
- These minor creases and loose fragments carry no collision. The actual
  attack, its knockback and the position of solid footing belong to the
  simulation. Keep the range's physical heave plates and the bowl collapse.
- Try `--ambush 40` for a long trail and `--ambush 24` to watch the bait.
  Wait and then retreat, close or fire. Check that the old ground remembers
  the pass and the eruption stays where the hunter committed. Compare the
  landing tip with the new cracks on the next slam. No directed camera,
  dialogue or cart is needed.

**In the pit** (2027-01-02) the wake reads the lower land's floor (`Furrow::lower`: pit earth, no roof mouth),
and the pass breaker's plates plough it while a pass crests (`Tail::cresting`, see
[the pit's clock](../places/underfall.md)); before this the wake only knew the bowl's height.
**Water is not earth** (2027-01-02, coordinator): where a plate (or the swell ahead, the root's crawl, the slam) is over water deeper than `clock::deep` (the waist, 0.9 m: the same test as `dry`; ankle streams are ground), `wake.rs` throws no sod or clods: it queues `view::splash` marks (`Furrow::waves`: a Shot crown and a Dive wake along the plate's motion, one per plate per 24 frames), which `main.rs` hands to the Soundscape's marks so `game::splash` draws them. Pass route unchanged. Not seen in a picture.

**Pit look** (2027-01-02): the pass breaker's body is the scute skin the bowl hunt uses (no fuller one exists: the false head is only the last scute, `quarry/tip.rs`). Its orange was the roofed-place body fill (`look::cave::BODY_FILL` 0.40, flat, no shade) on a pale hide, not emissive (exposure-scaled, negligible); the tail now takes `look::cave::TAIL_FILL` (0.10) via `cave::fill_bodies`. The bowl (fill 0) is unchanged. **Every bred hide** (the pink herd beside it) is now also capped in `skin.wgsl`: the roofed fill adds at most `look::cave::FILL_CAP` (0.08 since the fourth set, bred bodies only) of luminance, a share of the colour below that (fighters unchanged); not checked by picture. Not checked by picture; the pit has no shadow-casting light.

**Pass breaker's body and swell, round two** (2027-01-02, coordinator's ruling after pictures read "masonry" and showed no rise): (1) the back plate is a dome across (`arch`, edges rolling to a thin lip under the body) and arched along, each piece narrower at its tail end by `quarry::girth` (`taper`; core and plates alike), trailing edge a rounded leaf over the next piece; meshes only in `quarry.rs`, boxes/paints/`warm` unchanged, drawn at most 0.02 girth over the crown and 0.13 box length at the trailing edge proud of the hit boxes; `cargo test -p game quarry::armour -- --nocapture` prints the per-piece table, side outline and taper. (2) The swell ahead of a pass was four presses 0.5 m high at most (about 0.25 m drawn): it is now eight rises 2.5 m apart over the 20 m lead, 1.3 m at the head down to 0.8 m at the far end (x0.64..1.16 mesh jitter), 3.4 m radius, with a dark crack (`Soil::split`) along the crest opening 0.7 m to 1.8 m each side as the head nears (`wake.rs` `swell`, `Furrow::heave`). The crack and the mound stay in the soil history like any plough mark. Not seen in a picture: judge at 1280x760 from the Recruit camera; the pit's grass may still cover a mound under a metre.

**Pass breaker as ONE body, low-high-low; swell in the land's tone; bred-only fill cap** (2027-01-02, the fourth set: two boulders with a gap, a blue-grey swell, the pink herd still the brightest): (1) the troughs no longer dip under the floor: between humps the back's top stays `quarry::LOW_BACK` (1.2 m) over the floor line it rides (the line is the root/middle/end samples, so over the true floor it is about 0.3 to 1.2 m: it was set by the test, 0.6 left metres at a ridge uncovered), a hump crowns `HUMP_SPAN` (1.8 m) over that (`hump_centre`; plate tops 1.2 to 3.0 m over the floor line, crests 1.4 to 2 m over the low back); joints ride the floor line and sink only by the clock's `CREST_DEPTH` while surfacing or diving, so every plate is out and the line is joined. Hit volumes are unchanged (a sphere of the plate's girth, centre sunk under the floor: a 1.2 m top is a patch a metre or so wide at the floor, so a fighter beside the low back is hit only if the sphere reaches him; once per pass). `every_metre_of_the_lane_is_crossed_by_a_crest` passes. (2) The swell's turf was the fight's arena palette (the pit's cool one); it is now the land's (`wake.rs` `turf_of`: `land::palette_at`, `ground_at`, as `heave::grass` and the mesh under it); `cargo test --release -p game the_third_pass -- --nocapture` prints its lit tone beside the old one. (3) `look::cave::FILL_CAP` is 0.08 and applies to BRED bodies only: `cave::fill_bodies` sends their `Detail::on.w` negative (`look::cave::capped`; `Herd::holds`, `Coats::holds`), `skin.wgsl` caps when `on.w < 0`; fighters (and the tail, `TAIL_FILL`) are uncapped. Shader changed: `crates/game/src/skin.wgsl`. Not seen in a picture.

**Pass breaker as a coil, turf swell, scar that stays, round three** (2027-01-02, the lead's reading of deb939d: a flat-topped wall; a grey mound; nothing left behind): (1) the body is no longer a straight run. The lane holds a hump every 16 m (`quarry::HUMP_EVERY`; `hump`, `hump_lift`) and the body goes through them, so about 2 humps, 5 to 7 of 14 plates out at once (2 to 3 per hump), each crowning 1.4 m over the back's line (plate tops about 4 m over the floor on the third pass) and dipping 3.4 m under it between (the body is not hit in a trough, but the crests travel, so no spot is safe); plates tilt with the curve (`pieces` lifts each joint). The phase is how far the head has run (`pass_to`'s `run`, kept in `was.aim`, no new bytes; not `now.frame`, which the under-ground step reads), and the crests TRAVEL forward over the ground at `quarry::HUMP_PACE` (3/5) of the body's pace (coordinator: a fixed wave left troughs safe), so the humps slide rearward along the body at 0.4 of its pace and every point of the lane is crossed; `every_metre_of_the_lane_is_crossed_by_a_crest` walks it (all metres but the last 8 to 10 of passes 0 and 1, where the head dives: too few plates pass there; the fall is 6 frames, `clock::CREST_OUT`). Hit volumes are the same plates (`balls`, `pass_blow`: a buried plate has no sphere), so the hit volumes follow the crests exactly. (2) `wake.rs`: a plate mostly out of the floor throws sod from its top, outward and along the pace, more while it rises (`Furrow::high`). (3) the swell is coloured `land::ground_colour` of the floor there (`Soil::turf`), its crack `shaded(turf, 0.6)` then `CUT[2]`, not `BED`/`ROCK_TOP`. (4) the scar: `Soil::scar` (set by the head's track at 0.38 and by every plate mostly out at 0.55 to 1) is drawn as banks either side of a trench in dark earth for the rest of the visit; before this the plough marks were kept but drawn 3 to 15 cm high in near-meadow tones, which is why the film showed nothing. Bounded by the soil history's own cells (no per-frame Vec); nothing in the snapshot. `cargo test --release -p game the_third_pass -- --nocapture` prints per-plate tops at six frames, the scar cell counts and the swell's mean tone. Not seen in a picture.

**Pass breaker as its MIDSECTION, one great swell, round six** (2027-01-02, the owner: "it's not its tail breaking through, it's its midsection cresting for a few moments then falling. It should expose about half its body width above the nominal plane of the ground, so less with heaved earth coming up its sides ... truly huge"; coordinator's ruling; **supersedes the coil/hump rounds above for every PASS**; the bowl hunt's 5.2 m tail is untouched): (1) one description for sim and drawing: a straight back `quarry::PASS_LONG` 48 m long, radius `quarry::PASS_GIRTH` 12 m (24 m thick), rounded ends (`pass_girth`), its axis on the floor line at the crest so the top stands 12 m over the plane; NO humps (`hump*`, `LOW_BACK`, `CRESTS` and the run kept in `was.aim` are gone). `clock::crest`: one smooth swell, up over 120 frames (2 s), held, down over the last 120 (all three passes reach 1; the old .65/.9/1 caps are gone). (2) Hit: `pass_blow` samples every second piece (7 spheres, each the piece's `pass_girth`, only where out of the floor); the roll blow, 140 of 1000 once per pass, is unchanged; `pass_aside`/`pass_carry` (`state/bred.rs`): a fighter met is thrown straight away from the axis, lifted onto its flank `PASS_CARRY` 16 m off it (a fall's drag carries nobody more than ~5 m, so the back carries them first), and ends 20.3 m off the axis (`PASS_CLEAR` 20), alive, never inside the 12 m body. (3) Lanes: `Pass::ahead` is now the NEAR EDGE of the heaved earth (`clock::PASS_EDGE` 20 m = 12 m body + 8 m skirt); the axis is `ahead + 20`: passes 50, 30, 12 m near edge (axis 70, 50, 32), the third is the chase's start as before; the lane is laid only where both flanks (+/-12 m) and 52 m behind the head are floor and dry, else the centre line alone, else any floor. (4) Drawing (`game/src/quarry.rs`): one tube remade each frame from `quarry::pieces` (17 ring sections of 13 points over the top half, smooth normals; `Part::Pass`) in `look::hide::pass_back` (the tail's darkest swatch on the spine, mixed toward dark earth down the flanks; tested dark and unsaturated), with 7 large overlapping scutes down the spine only (`Part::Scute`, the existing `scute` builder, u 0.9); the tail's boxes are hidden during a pass; same `SkinMaterial`, new `Paints::pass` colours only (warm test passes); roofed fill `look::cave::PASS_FILL` 0.03 (tail 0.10). (5) Earth (`wake.rs`): at 5 places along the back the ground is pressed up (`heave`, radius 12 + `SKIRT` 8 m, `HEAVE` 8.5 m x crest, every 3 ticks), torn under it (scar 1.15 x radius) and clods/sod are cast down its flanks (0.6 to 2 m, up to 600 in the air); the lead swell ahead of the head is 8 m radius, 3.2 m high; the old per-plate plough is not made for a pass (it would be 19 m wide x 14 plates a tick). (6) Sound: the plough plays at three places along the back and its clod is size 18 (`sound/cue.rs`). Measured by `tests/underfall_pass_crest.rs` (crest 12.0 m, one swell, thrown clear, lanes) and `cargo test --release -p game --bin game -- --nocapture the_third_pass`. Not seen in a picture: the lead's worker takes them.

[Wake sampling](../../../crates/game/src/bowl_holes/breakage/wake.rs) runs
once per local simulation step. Both the live and replay paths submit these
meshes through [the quarry](../../../crates/game/src/quarry.rs). Map coordinates
keep marks anchored through a world origin change. A restart or rewinding
behind the latest disturbance clears this presentation history.

## The opening and its aftermath
The original film sold the surprise with apparently sound grass, turf splitting under
the blow, slabs pitching down and earth torn up behind the burrower. Keep those causes
visible in the game. Never mark the future opening with a brown patch, a cutaway or
text, and never just switch off a lid.

- The new hole and the waterfall are different. The waterfall stays open. Use the
  simulation's intact plug rows, the surrounding meadow's palette and the normal
  ground material right up to rupture. Keep the fresh lip and debris out of sight.
- Use the same ground response in the recording. Where the moving solid actually crosses the surface, it
  should look like an enormous plough. Throw angular earth, roll up both banks and
  leave a dark, irregular track through turns, camera cuts and the handoff. The
  buried approach leaves pressure marks. Empty air or an open hole cannot
  churn fresh ground. No particles on a timer.
- The back rises while the meadow still holds. The beating tail must land
  before a break can travel from the contact towards the burrow. See torn
  layers of sod in profile, then the actual pit between moving shelves.
  Earth in flight falls under gravity. The falling debris is scenery and does not
  restore a platform, change a replay or add invisible walls.
- Judge the moving wide shot before and after the drum cut, the low view across
  the wake, the view into the pit, and the same ground after the cart falls.
  Check nearby actors, camera clearance and contact against gameplay and prose
  as well as screenshots. Keep sound tied to the same contact and breach.

Start with [the live roof](../../../crates/sim/src/underfall/bowl/failure.rs),
[the quarry's core](../../../crates/sim/src/breed/quarry.rs) and
[the ground renderer](../../../crates/game/src/bowl_holes.rs).

## Implementation and checks

[The shelves](../../../crates/game/src/bowl_holes/breakage/shelves.rs)
carry grass across the same spans the ground renderer cuts out. The raw
plug also covers permanent ledges, which must remain after the fall.
Keep streamed grass off the opening. Watch a tuft and the adjacent furrow
in profile as their sod tips away. Neither should remain in midair.

[Breakage](../../../crates/game/src/bowl_holes/breakage.rs) uses the
simulation's breach tick and impact point in map coordinates. Footing
samples `failure_delay` at the point bearing weight. The renderer samples
the same function at each shelf's centre and torn edges. The first edge
to go starts the turn, the last holds the hinge until release. The core
drops hard under the blow. The further bank should still be visibly
carrying weight as the first gap opens. Watch the fracture travel at
normal speed and check individual frames for a sudden outline, a sheet
sagging in unison or shrinking tiles. Any of these spoils the surprise.
Gravity is the Oven's heave clod gravity.

Record the wake in the local simulation loop, including every shot pre-roll tick.
A contact sweeps from the previous cut of that same plate. Losing contact
resets the stroke. Large displacements belong to the live crest and soil in
flight. Once settled, the track remains walkable. Check a hunter stepping
across a repeatedly struck patch from foot height. Keep the feet and attack
readable. A lasting ditch that can trap a player would require a matching
change to the simulation and its traversal tests.
A complete recording carries the wake into the playable pit. A fresh start,
a skip or a save load does not reconstruct unobserved contacts. Check with
`cargo test -p game bowl_holes::breakage` and watch the full recording on Story.

In `show_roof`, the fresh rim, falling slabs and loose earth each change visibility.
Keep their Bevy queries disjoint. Surface rubble comes loose in small groups
when the nearby lip loses support. The wall below is visible through the
first opening. In the wide view check that the grass over the far bank hides
its outline until the split arrives. The clod colour selection uses remainder to
support the workspace's Rust 1.85 minimum.

## The surviving cable

The first pass drew the taut iron straight down through the road. Bending the drawing alone would have added up to 10.75 m of cable that the drum never paid out. [The line](../../../crates/sim/src/irons.rs) now bears on the last supported edge between engine and socket, then runs over the prow itself as the cart passes the edge. Both lengths contribute to the same drum’s payout, and the bend changes the direction of the pull. The renderer and the prose reader ask the simulation for the same support point. Sample the visible span beyond the muzzle, since the pivot sits inside the engine collision box. Do not infer screen visibility from the existence of a line.

At tick 3480, the straight distance is 68.6 m. The loaded run is 80.0 m, of which the drum has paid 78.4 m. The difference is spring extension. The prow crosses the broken lip at 3797. The front flukes lose their grip, leaving the rear pair to drag. The line reaches its 150 m limit at 3946. Once the last runner leaves the bank at 3968, gravity takes over. Listen for the drum before the scrape gives way to air. Re-record [sound](../sound.md) against the new take, even if an earlier take lasted the same number of ticks.

The atlas cuts away a wider band than the opening to accommodate the standing rim. Using that margin to measure the drop and averaging a missing runner with supported ones let the deck take its riders through solid rock for 286 frames. [The test](../../../crates/sim/tests/bowl_intro.rs) checks every lashed rider against the actual plug rows, checks the line clears the road and bounds the extension over the whole fall. [The reader](../../../crates/view/examples/opening_read.rs) rejects embedded riders even if they are in frame. Compare the early escape, late cut and uncut control through the handoff after any change to drag, payout or rim geometry.

On the 4,088-tick recording ending in `41b33963e7b013d8`, peak stretch measured 4.84 m. The reader caught the surviving line at 57.70 s, the prow at 63.28 s, the end of payout at 65.77 s and Dace’s last Bear at 67.53 s. It detected the last runner losing support at 66.13 s only in the audit. Watch the stern there in motion. If the cart appears to drop without crossing the ledge, the shot still fails even when every rider clears the rock.

## The last attempt

On any harpoon cart, the [same stroke](../../../crates/sim/src/state.rs) that checks bodies also checks both loaded pivots. The foreleg must pass through the attachment point on the strike tick. A frozen pose cannot strike again. [Cut the line](../../../crates/sim/src/irons.rs) only when fast or taut. Remember which side broke at the pivot in the cart snapshot and checksum until reload. The loose feed whips back to the drum. A rope axe frees the opposite end and the feed runs forward. Place the sound and sight test at the end that actually broke.

Run the [two-sided approach and miss test](../../../crates/sim/tests/irons.rs) and [replay with and without the cast](../../../crates/sim/tests/bowl_intro.rs). Dace reaches the engine after the runners leave the bank. At 4052 the far cable parts. The same hold with his last ability input removed leaves it attached. Compare both cart positions and velocities at the playable cut. An earlier release from both drums still saves the crew. When the last iron parts with the root still descending through the hole, [finish swimming down](../../../crates/sim/src/breed/quarry.rs) before resuming a hunt. Reacquiring a target immediately let the root jump to the lower floor at 4053.
