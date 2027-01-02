# The Underfall and the bowl over it

One map: a roofed pit (the old tunnels of something enormous) with two holes to the sky, and on top of its roof a walled
bowl 190 m up. The player wakes beside the wrecked caravan and has one objective, to cross the pit, climb the great fall
and get out into the bowl. It is BUILT and playable with `--underfall`. Earlier scope instruction for unsolicited construction: "nothing more is to be built
unasked" (2026-12-27). The full log is [status/underfall.md](../../world/status/underfall.md) (about 800 lines, not in date
order: read by date).

## Rulings that shape it (newest last; do not undo)

- One objective: cross, climb the fall, escape. Out-of-reach things are bonus branches, never a gate on the way out. [underfall-sections.md](../../world/underfall-sections.md) (2026-12-19).
- A pit you fell into, roofed, with two holes; the fall is the goal; density over size; teeming (2026-12-16; [lead-brief.md](../../world/lead-brief.md)).
- One interest per place; order against randomness is a sign a creature made it, used sparingly (2026-12-19).
- Water is not a road: deep water slows; swimming and water creatures are owed ([backlog.md](../../world/backlog.md) item 7).
- Every edge of every climbing stone can be grabbed (2026-12-23).

## Code map (`crates/sim/src/underfall/`, map plan in `mod.rs` `plan` and `stock`)

| Part | File | State |
| --- | --- | --- |
| The Lip (wake spur), its edge, the way down as rock terraces | `layout.rs`, `lip.rs`, `ledge.rs` | BUILT |
| The roof, its two holes, the torn rent outline | `roof.rs`, `rent.rs` | BUILT |
| Roof structure and crystals by rule | `geology.rs`, `crystals.rs` | BUILT; owner's judgement of the new roof not recorded |
| Growth and clutter by rule | `growth.rs` | BUILT |
| Shore cover, herd's signs | `cover.rs`, `signs.rs`, `trail.rs` | BUILT |
| The climb up the fall: the braided course, then the one-minute stone-to-light version | `course.rs`, `seam.rs` | BUILT (0af43a2a, 2026-12-24); no person has climbed it |
| Builder's hill and view; crag, den, spray way | `spray.rs`, `perch.rs`, `crag.rs` | BUILT |
| The giant trunk, its roots; tree columns | `root.rs`, `columns.rs` | BUILT; see [the living shaft](#where-the-great-trunk-emerges), [pod route](#why-climb-before-the-fall) |
| Ways back up to the wreck | `debris.rs`, `scramble.rs` | BUILT |
| The wreck, the cart's trail, a dying hunter's orders | `wreck.rs`, `cart_trail.rs`, `orders.rs` | BUILT |
| First class taken at a broken rock; top of the climb | `step_up.rs`, `summit.rs` | BUILT |
| The bowl (land, ridges, river, saddle, cart's lane, camp point, `past_the_edge` ring) | `bowl.rs`, edge rule in `../edge.rs` | BUILT |
| Lure cue table | `lures.rs` | empty on purpose: there are no lures |
| **The lookout's shelf, the edge fight (2027-01-02, BUILT as geometry, NOT WIRED to an animal)**: the climb's first rest widened to a broken rock 12 by 8 m with one lip over the beast's water, a back wall, and the lane drawn on the floor | `underfall/shelf.rs`, `seam.rs` STONES 21..23, `breed/stone.rs` (`charge_cue`), `tests/underfall_ledge.rs` | see [the ledge fight](#the-lookouts-shelf-the-ledge-fight) |
| The lake's beast: one animal (kind 15) in the fall's pool | `crates/sim/src/breed/beast.rs`, `homes::BEAST` | BUILT in the sim 2027-01-02, see [the beast](underfall-beast.md) |
| The pass breaker's passes, first pictures from the player's camera (958db23; faults listed) | `docs/world/first-hour/underfall-threat/` | [pictures and reading](../../world/first-hour/underfall-threat/README.md) |
| **The pass breaker as the pit's clock** (the real quarry: three buried passes at 75/135/194 s of the Recruit's time in the pit, 50/30/12 m ahead of it, lasting 342/314/286 frames; released as the hunt at about 199 s; a dawdler standing on the floor dies at about 230 s; a climber 10 m or more over the floor is out of its reach and it never swims up a face; the Lip 45 m up is out of reach; the quarry here is not a "hunt" (`pit_clock`), a death is the pit's own wake; **nobody lives on its root** (2027-01-02): its blows never reach the ground within 6.7 m of it, so looming with a fighter within `clock::ROOT` (5 m) it dives and comes up under them with the burst's 60-frame warning (`quarry::dive_under`, called by the clock only, the first hunt unchanged); open: a swimmer 15-18 m off a root on a bank about 3 m above him is also never hit, a separate hole (not the root, not fixed)) | `clock.rs`, hook `World::tend_the_pass_breaker`, `Heave::pit_age`, `quarry::passing` | BUILT in `sim` (2027-01-02); **a pass shows its back** (2027-01-02, owner: "cresting through ground it splits, armored body rushing by"): `clock::crest` (up over 60 frames, out, down over the last 60; caps .65/.9/1 for passes 1-3) is written with the heading into the record's own stage (`quarry::pass_to`: aim, and `far` below minus one; `Tail::cresting`), so `quarry::pieces` puts the plates out of the floor (`crested`), `game::quarry` draws them, `wake.rs` ploughs the pit's floor with them (banks, thrown earth, pit colours; it used to read the bowl's height and marked nothing in the pit) and `sound::cue` plays the plough along the body (`Tail::ploughing`); no world bytes; **and it is real** (2027-01-02): plates struck like any and counted, a touch costs `quarry_roll` 140 and a floor-ing shove (see [quarry.md](../first-hour/quarry.md)), each plate on its own floor, tracks dry of deep water (near the fall's pool, where none is, the nearest floor that fits), a 20 m swell and a plough heard ahead of the head; **over deep water a plate throws water, not earth** (`clock::deep`, [ground-break](../first-hour/ground-break.md)); **measured on the Recruit** (seat 0 is one: 140 of 1000 hp once per pass, floored; 8 m off 0; a dodge started 11-20 frames before the contact takes 0; a spear thrust on a cresting plate counts); [tests](../../../crates/sim/tests/underfall_pass_crest.rs); pictures not yet judged; [tests](../../../crates/sim/tests/underfall_pass_breaker.rs) hold the numbers |

## Tests and checks

- `crates/sim/tests/underfall*.rs` (33 files), plus `no_traps.rs` (flood fill: nothing traps a mover), `fall_way.rs`, `growth.rs`, `roof.rs`, `rent.rs`, `lip.rs`, `shore.rs`, `debris.rs`, `bowl*.rs`.
- `crates/sim/tests/deep.rs` is **not** the Underfall: it tests the valley's caves, the Deep (`arena/deep.rs`).
- Camera: `cargo run -p view --example camcheck -- underfall "x,z,from; ..."`.
- Pictures: `GAME_ARGS="--underfall" SHOT_AT=x,z,y ./scripts/screenshot.sh out.png`. Under the roof give the third number; two numbers stand on the bowl's grass.

## Open faults and unfinished work (as last written; re-check before acting)

- Bowl (2026-12-26, [bowl33](../../world/bowl33/README.md)): west floor nearly flat; south-west slope has black undersides; bones read as grey posts; a step costs 60-65 us at the camp. Nobody new has walked it.
- Climb: blind walkers mostly do not get up, and medium scripted skill struggles with the long version (2026-12-24). Walks of the newest layout are owed.
- Tree root walls look climbable and are not; letting go of pod A over the trunk's side can kill ([trunk25](../../world/trunk25/README.md)).
- Pull toward the fall: unmeasured with the course, orders and lights in place. Measure before claiming it is solved ([lures.md](../../world/lures.md)).
- Waterfall sound: state not verified.
- Partly built patches from stopped workers: `docs/world/wip27/`, `docs/world/engine-wip/`, `*.patch.txt` in the round folders. Treat as ideas, not as code that applies.

## The bowl's story in one paragraph

Built 2026-12-26 for the intro's attack (a huge animal comes in over the saddle; the cart falls down the second hole) and
as where the player climbs out. The plan is [bowl30](../../world/bowl30/README.md) (`bowl.rs` holds the numbers), how
to move its mounds is [bowl32](../../world/bowl32/README.md). The intro scene itself is PAUSED (owner, 2026-12-26):
`--heave`, `--quarry`, `--cart`, `--introfilm`, and [docs/world/intro/](../../world/intro/script.md).

## Load time (2026-12-26/27)

- On a machine with no graphics card the page's cover lifts in about 70 s (2026-12-27). No time from a real graphics card exists. See [status/engine.md](../../world/status/engine.md) "The core cleanup and the Underfall's load".
- A table built on first use freezes a frame: build it through `sim::lazy` where loading already happens (`tests/cold_start.rs`).
- Page size work (2026-12-24): [budgets/page.md](../../world/budgets/page.md); frame budgets: [budgets/frame.md](../../world/budgets/frame.md).

### Why climb before the fall?

The [first job direction](../intent/first-job.md) asks for the first reward
for going **up** roughly three fifths of the way to the fall. The reward is
freedom to fly past danger. Keep the choice visible before the last battles
and leave both the ground crossing and the waterfall climb playable.

On the east bank the long root reaches into the lake. Its low coral pod
lets someone discover the catch with a jump from the nose. Carry that
lesson up the root, over the gap, past the burl and the shelves to a
second pod at the limb tip. A jump into it and a look toward the falls
should carry a Recruit over the remaining islands to the foot of the
climb. The high fork gives more height for exploring. Check the position
of the **entry** relative to the road, not the centre of the shaft deep
behind it. Move the shaft, crest solids, branches, pod catches and visible
crown together. Follow the route with
[underfall_way](../../../crates/sim/tests/underfall_way.rs) and
[glide](../../../crates/sim/tests/glide.rs), then in play without directions.
Can a newcomer see the warm fruit and infer what to try? Can they see
the places they would otherwise have had to cross?

The [play harness](../../../crates/play/src/observe.rs) names a visible
ripe coral pod with its distance, bearing and height and reports gliding
while held. The [quick eye](../../../crates/eye/src/pods.rs) and native
game share the bough attachment, petals and body. Check both approaches to
the eastern crossing. Keep glimpses between trees from the south and
across the shallows, leaving the lower cover. A line of sight clear of
collisions can still be covered by leaves. Judge the glow in the game.

Under the low pod, let the hunter look up and reach with a free hand.
A player can find the fruit and jump into it swinging, then leave
convinced it does nothing. A held weapon is fine. An attack occupies
the hands. Only at that contact point, pair the gesture with the
[plain jump action](../../../crates/view/src/hud.rs) in both the game
and the play harness. Check the missed swing and successful retry in
[landmarks](../../../crates/play/tests/landmarks.rs). Leave the flight
and its destination for players to discover.

On catching a seed its petals open under load. Keep both hands on the
bulb through turns and release it on landing, letting go or taking a hit.
Use the [drawn rider](../../../crates/view/src/pose.rs) and the
[seed's opening](../../../crates/look/src/pod.rs) in both views. The
short glide at the root should show a newcomer what the high pods do.

Keep prey, scavengers and their reactions. Separate opportunities for a
real fight along the way, with space to pick a line, observe or withdraw.
[Homes](../../../crates/sim/src/breed/homes.rs) places the animals. The
[walk](../../../crates/sim/tests/underfall_land.rs) checks for attacks on
a moving player, not just bodies rendered. Keep huge dens off the paths.
Check the dodge lesson and the Brackenmaw at the herd against the current
Recruit using a salvaged weapon. Balance the latter through its species
tuning and generated Underfall kinds through `UnderfallHealthShare`. The
first hunt has a separate tuning knob. When changing starter damage,
preserve punish windows and opportunities to break parts, interrupt and
topple. Compare a headlong attack, a sidestep and a wait for recovery
with the same weapon. Raw life totals alone miss changes to these timings.

Keep the centres of the lake group and east grazers at least 70 metres
apart. With the ford occupied, the eastern grazer at (110, 160) stands
on dry turf and leaves the crossing clear.

The six-legged water hunter lies off the first ford. A pursuit on the
scavenger's island follows, with a quieter stretch before the spitter.
The den guard holds the opposite lip of the second crossing. The armoured
swimmer lives just off the far bank where the sand narrows. Leave the
waterfall apron itself quiet. An animal winding up out of reach nine times
is one failed pursuit. The [rush](../../../crates/sim/src/breed/brain.rs)
anticipates a crossing from the last observed stride and plants for that
line. It cannot track a dodge once the tell begins.

**BUILT**. [Compare fights along the crossing](underfall-exchange.md) with
the same Recruit, companion and salvaged spear. Save each attempt as a replay.

Use `--test underfall_land the_long_way -- --nocapture` on the simulation.
Read the warning, active frames and contacts on the same forward walk.
The test branches at the ford and den warnings, spending the first part
of each windup still moving forward before trying a lateral dodge.
Compare danger and escape on foot with [the pod flight](../../../crates/sim/tests/glide.rs).

The second ford’s guard wakes at (48, 394) m. Its [den](underfall-exchange.md#the-guards-post)
lies between the paths. Keep its mouth inside the area the guard can defend.

At the second crossing, check the guard from (37, 376) looking toward
(46, 390). In the first filmed walk the animal came fully clear of the
trees only two frames before the hit. Keep the grass underfoot and trees
behind the guard. [Thin the intervening trunks and high brush](../../../crates/sim/src/underfall/growth.rs)
far enough to see both forelegs rake the ground **before** launch. The
[visibility check](../../../crates/sim/tests/underfall_land.rs) samples
the line for obstacles. Review the running camera too, since a canopy can
reach farther than the trunk. Do not rely on a warning seen through a tree.

**Far shore, 2026-12-31.** In [`23 step`](underfall-exchange.md) a willow at
(9.35, 461.21) m hid the stone caster at frame 4686 and both bodies before
the first spear hit at 4728. [`masks_shore_cast`](../../../crates/sim/src/underfall/growth.rs)
keeps trunks a metre off the line from the sidestep to the caster. The
[test](../../../crates/sim/tests/underfall_land.rs) samples that return path.
Check the release, approach and contact in the running camera. The broadleaf
at (13.30, 455.67) m should still frame the approach.

When moving a den, check that the hunter can fight on its new ground.
[Contact tests](../../../crates/sim/tests/bred_abilities.rs) hold the animal
as soon as it wakes. An attack during setup can stun the fighter and swallow
the first click. Pair those checks with the live walk above so the contact
fixture says nothing about how safe the route is.

At 1,840 Brackenmaw health, a scripted Recruit in a direct hunt closed
and tapped the maul for 38 seconds before winning with 403 HP. Rolling
sideways on startup and waiting for openings took 28 seconds and left
799 HP. The spear took 41 and 34 seconds respectively. These are
comparisons of ordinary inputs in a controlled hunt. In the pit watch for
the stalk, the reaction of the herd, the escape of a wounded hunter and
whether a novice understands why they were hit.

### Where the great trunk emerges

The shaft at (307, 295) is inside the bowl. The other four axes are beyond
the crest. Its upper trunk uses the roof radius and axis from the pit, starts
under the turf and tapers to the fork. It is solid wood, separate from the
numbered trees the attack can topple. The four leaders above the lake boughs
belong to that same tree. [Wood above the lake](../look-and-sound/trees.md)
tracks the drawing, solid clearances and required views. Check the ring of terrain in
`the_shaft_continues_above_the_shelf` and look from the east bank and the approach road.
The far form must keep the boughs connecting this giant's crown. A camera
on the approach can crop out the entire crown and expose a flat cap if the
limbs disappear at distance. Check `giant_keeps_the_fork_in_the_distance`
in [the tree forms](../../../crates/game/src/forms/growth/trees.rs) and the
opening road view. For the two holes see [ground break](../first-hour/ground-break.md).

### Read the valley from the road, the breach and the climb

Moved to [underfall-valley-read.md](underfall-valley-read.md) (2027-01-02).

### The lookout's shelf: the ledge fight

Owner, 2027-01-02: "I like the ledge fight. I think we should make sure that a well timed dodge near the edge is a way to beat the fight. That's high risk high reward and clever play that we should encourage."
Scope: the climb's first rest (`seam::RESTS[0]`) in the Underfall, simulation only. **State: the shelf, its lane mark, the beaten rule and the tests are built; no animal lives on it yet (the three blockers below).**

- **Not 24 m (2027-01-02):** the lookout on a pillar 24 m over the lake (`course.rs` header) is the OLD climb. With `seam::LAID` the way is the one-minute climb and its first resting place is **R0, 5.45 m over the lake's surface** at (2.2, 558.1) m, straight on from the first two steps (A1, A2); the drop to the water is 5.45 m, the water 3 m.
- **The shelf** (`underfall::shelf`): R0's disc plus three pieces at its top (`seam::STONES[21..24]`, `seam::STEPS` = 21 is where the steps end): 12.0 m (x -4.75 to 7.25) by about 7.2 m, fill 0.80 of its box, so not a rectangle. **The lip is its west end** (x -4.15 along the lane z 558.0), over the water the beast's loop goes round (9.7 m to the nearest waypoint, (-11, 568)). **The back** is three rock buttresses (`shelf::WALL`, 3.0 to 3.8 m tall, wholly on the rim, no overhang). The lift (`seam::SLABS[0]`) waits level with the top on its north side: in from the south (A2, a 1.5 m hop), out to the north. R0's crystal moved to its south side (-200, -250) so the apron sees it and the lane is clear.
- **The home** `shelf::HOME` (3.4, 558.0) m: dry shelf, 7.55 m from the lip, 2 m in front of the wall; everything on the shelf and A2 is within 8.5 m, inside the Rush's 13 m carry.
- **The lane is told on the floor** (`stone::charge_cue`, the first hunt's charge lane reused): kind 23's Rush, violet through the windup, red while it runs, drawn from the body's front along the Rush and **cut where the floor drops more than `StepUp`** (`floor_runs`), i.e. it ends at the lip: 6.5 m, west. Drawn by `game::spoor` (`homes::LANE_KIND`, `world::rushing`); the game was type-checked, not run.
- **Beaten (coordinator's ruling):** a land body swept into water deeper than its draught now also sets `Pool::slain` (no carcass, never wakes): `world.rs` at the sweep; `ledge_fall.rs` updated.
- **What the run shows (`tests/underfall_ledge.rs`, Pool on the real terrain, the fighter a `Subject` who steps aside as the Rush begins):** the Rush goes over the west lip for a fighter 1.5, 2.5 or 4 m from it, swept 67 frames after the Rush began (30 windup, 10 active, about 27 in the air; 29 to 32 frames aloft off 5 to 6 m), beaten. **Finding: it goes over the west end for a fighter anywhere on the shelf, 3 m either side of the lane too**: the Rush drives its full 12 m whether or not it meets anybody, and the shelf is shorter than that. So the dodge decides whether the fighter is hit (73, floors, and the shove runs west, at the lip); it is not what sends the animal over. For "only a dodge beats it" the Rush must stop at contact, or its lane be longer than the shelf from where the fighter stands; the lead's call.
- **Blockers to an animal on the shelf (say which, then build):** (1) a kind has one home: 23's is the far shore's (`SETTLED`, 8, 470) and 23 is the only tall charger a 3 m lake sweeps (draught 2.7; kinds 7, 24, 29 are taller, 3.1 to 3.5 m of body, not swept by 3 m); `PACKS` ring within 6 m so a pack cannot do it. Smallest choices: move 23 to the shelf (the far shore loses its challenger), or give a home a second point (an engine change, with the swept bit per kind). (2) `world::home_in` puts every home on the lower land (`place.floor(lower_land)`), so a home on a stone over the lake starts at the bed; it needs a raised-home rule. (3) A bred body's `Place::floor` is the land alone: `Terrain::floor` is `relief_at`, and a solid, hung or not, is not floor to an animal. The test's `OnRock` wrapper reads the floor from the body's height; the game's Place does not. The shelf as **land** (the atlas's relief) would fix (3) and (2) together.
- **Fight by the sheet (kind 23's own numbers, not tuned):** [fight-sheet.md](../creatures/fight-sheet.md). There is no per-kind damage or health knob (only `UnderfallHealthShare`, all 33 kinds), so nothing was set.
- **Not verified:** pictures from the fighter's camera; `camcheck` places stops on the land, not on the shelf (feet at -2 m), so it says nothing about the shelf; a scripted Recruit on it (no animal to fight); the Reaver's jump costs it 250 health on any ground (seen on the shelf walk).
