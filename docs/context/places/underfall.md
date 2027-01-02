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
| **The lookout's shelf, the edge fight (2027-01-02, BUILT and WIRED: kind 29 lives on it)**: the climb's first rest as LAND, a broken rock 12 by 6.5 m with one lip over the beast's water, a back wall, south boulders, the lane drawn on the floor | `underfall/shelf.rs`, `seam.rs` (R0 has no stone now), `valley/land.rs` (`Pad::bank`), `breed/homes.rs` (`SETTLED` 29), `tests/underfall_ledge.rs` | see [the ledge fight](#the-lookouts-shelf-the-ledge-fight) |
| The lake's beast: one animal (kind 15) in the fall's pool | `crates/sim/src/breed/beast.rs`, `homes::BEAST` | BUILT in the sim 2027-01-02, see [the beast](underfall-beast.md) |
| The pass breaker's passes, first pictures from the player's camera (958db23; faults listed) | `docs/world/first-hour/underfall-threat/` | [pictures and reading](../../world/first-hour/underfall-threat/README.md) |
| The pit clock's region (2027-01-02): the passes and the pursuit run only for a fighter on the lower land inside `clock::in_the_pit` (`PIT_X` -250..250, `PIT_Z` 0..700, map metres); the Brackenmaw shore hunt stands INSIDE it (its `SHE` (-6, 260) is the pit floor, built from the same `World::arrive` Underfall world) so `crates/hunt/src/shore.rs` still clears the quarry record each frame; a hunt marked 'not a wake' would cost snapshot bytes | `crates/sim/src/underfall/clock.rs` | BUILT; test `the_clock_runs_only_in_the_pit` |
| **The pass breaker as the pit's clock** (the real quarry: three passes at 75/135/194 s of the Recruit's time in the pit, **the midsection of a 24 m thick, 48 m long back cresting 12 m over the plane (owner 2027-01-02: "truly huge"; [ground-break round six](../first-hour/ground-break.md)), the near edge of its heaved earth 50/30/12 m ahead of the Recruit (axis 70/50/32)**, lasting 342/314/286 frames; released as the hunt at about 199 s; a dawdler standing on the floor dies at about 230 s; a climber 10 m or more over the floor is out of its reach and it never swims up a face; the Lip 45 m up is out of reach; the quarry here is not a "hunt" (`pit_clock`), a death is the pit's own wake; **nobody lives on its root** (2027-01-02): its blows never reach the ground within 6.7 m of it, so looming with a fighter within `clock::ROOT` (5 m) it dives and comes up under them with the burst's 60-frame warning (`quarry::dive_under`, called by the clock only, the first hunt unchanged); open: a swimmer 15-18 m off a root on a bank about 3 m above him is also never hit, a separate hole (not the root, not fixed)) | `clock.rs`, hook `World::tend_the_pass_breaker`, `Heave::pit_age`, `quarry::passing` | BUILT in `sim` (2027-01-02); **a pass shows its back** (2027-01-02, owner: "cresting through ground it splits, armored body rushing by"): `clock::crest` (up over 60 frames, out, down over the last 60; caps .65/.9/1 for passes 1-3) is written with the heading into the record's own stage (`quarry::pass_to`: aim, and `far` below minus one; `Tail::cresting`), so `quarry::pieces` puts the plates out of the floor (`crested`), `game::quarry` draws them, `wake.rs` ploughs the pit's floor with them (banks, thrown earth, pit colours; it used to read the bowl's height and marked nothing in the pit) and `sound::cue` plays the plough along the body (`Tail::ploughing`); no world bytes; **and it is real** (2027-01-02): plates struck like any and counted, a touch costs `quarry_roll` 140 and a floor-ing shove (see [quarry.md](../first-hour/quarry.md)), each plate on its own floor, tracks dry of deep water (near the fall's pool, where none is, the nearest floor that fits), a 20 m swell and a plough heard ahead of the head; **over deep water a plate throws water, not earth** (`clock::deep`, [ground-break](../first-hour/ground-break.md)); **measured on the Recruit** (seat 0 is one: 140 of 1000 hp once per pass, floored; 8 m off 0; a dodge started 11-20 frames before the contact takes 0; a spear thrust on a cresting plate counts); [tests](../../../crates/sim/tests/underfall_pass_crest.rs); pictures not yet judged; [tests](../../../crates/sim/tests/underfall_pass_breaker.rs) hold the numbers |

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
The crossing's hunters chase a walker and mark heavy moves on the floor
(2027-01-02, [threat](underfall-threat.md)): walking past costs 899 of 1000.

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
Scope: the climb's first rest (`seam::RESTS[0]`) in the Underfall, simulation only. **State (2027-01-02, later): built and wired. The shelf is LAND, its animal is kind 29, asleep on it; the real-World fight is tested.**

- **Not 24 m:** the lookout on a pillar 24 m over the lake (`course.rs` header) is the OLD climb. With `seam::LAID` the first resting place is **R0, 5.45 m over the lake's surface** at (2.2, 558.1) m, straight on from the first two steps (A1, A2); the drop to the water is 5.45 m, the water 3 m.
- **The shelf is land, not stones** (`underfall::shelf::PADS`, `valley::land::Pad::bank`): six overlapping rectangles of the land's own ground (union = a broken outline, 12.0 m, x -4.25 to 7.75, by 6.5 m, fill 0.90) raised over the lake, `bank` 5 (rise over run) so every face is a wall to a walker (`too_steep_to_climb`); the other pads keep `land::BANK` 1 (45 degrees, walkable); a raised rock's reach in the land is 5 m (`ROCK_REACH`, so the other 40 pieces' queries are not slowed; the land's heights are identical over the Underfall on a 3 m and a 10 cm grid). The plunge pool's digs left a dome under it: `shelf::LEVEL` is a hollow that takes it out (before `PLUNGE` in `layout::mounds`, so `undug()` still drops the last ones). Top measured 5.20 to 5.85 m over the surface (`PADS` y 4.6 to 4.7): `Rest::holds` for R0 has a 1.1 m slack (`shelf::SLACK`). **R0's own stone is kept, buried in the land** (the climb's 14 stone tests stand on it at exactly 5.45 and ask for a stone at the rest); the three stones that widened the shelf are gone (`STONES` 21, `STEPS` 21). `world::home_in` and `Place::floor` read the land unchanged. R0's crystal moved to (-2.0, +3.0) from R0 (north of the lane). The Recruit and every `MOVERS` walk on (by the south-west tongue: a 2.4 m hop up 1.3 m), across, to the lip, home and the lift (`tests/underfall_ledge.rs`).
- **The lip is the west end** (x -4.45, along the lane z 558.0), over the water the beast's loop goes round (9.9 m to its nearest waypoint). **The back** is three rock buttresses (`shelf::WALL`). **The south kerb** (`shelf::ROCKS`, 0.35 m solids along the whole south rim, the tongue's neck included): a charge's drive meets rock but not a face of land (it runs up and off a cliff), and a charge at a fighter on the step before ran straight off the south face onto the apron's bank (thrown, not swept, stranded below); now it is stopped by the kerb, which a fighter simply steps over. The lift waits level with the top on the north side.
- **The home** `shelf::HOME` (3, 558) m, `homes::SETTLED` (29, (3, 558)) (it left `KNOT_HOMES` and the `KNOTS` pair with 9): 7.4 m from the lip. Everything on the shelf and A2 is within 7.5 m of it, inside the Rush's 13 m.
- **The animal: kind 29** (large grazer-ambusher, 4.51 m long, 2.76 m tall, 109 health; kind 23 keeps the far shore). **One honest attempt, and it charges**: it wakes as a fighter comes within `bred_near`, conjures (stone, 6.8 m) and walks in at close range, and **Rushes (move 8, 104 damage, 41 + 13 + 61 frames, 13.5 m) at a fighter 6 m or more off, and at one closer too**; swept depth is 1.6 m (`swept_depth`), so 3 m of water sweeps it though it is taller than that. **Its Rush slot is 8** (kind 23's is 5): the lane cue finds the Rush by `MoveKind` (`stone::charge_cue`), and `homes::LANE_KIND` is 29 (`tells_its_lane`, `game::spoor`, `world::rushing`), so nothing is hard-coded; `tests/support/ledge.rs::rush_of` finds it for the synthetic harness.
- **Engine change: a land body that walks is stopped by a face too steep to climb** (`Actor::keep_to_water`, `steep`): `keep_to_water` only stopped a walker at water it may not wade, so a walker followed the land down any cliff. Land steeper than `terrain_steepest` is a wall to a fighter; now to a walking animal (a lunge still goes over: the fall; its drive is not stopped by a face of land, only by solids). Pins may move where a walker met steep land. Asked only where the floor differs from the feet by 10 cm or more.
- **What the real World shows** (`tests/underfall_ledge.rs`, a Recruit walked on, `bred.on` off until it stands 0.9 m from the lip): the animal wakes at home, **Rushes west along the lane, the drawn lane 6.0 to 7.5 m ending at the lip**; a fighter who dodges aside late in the windup (SHIFT + north, 33 frames in) is not hit; either way the animal goes over the west lip (fell at x -5.4 to -6.0), is swept in the deep water about 80 frames later and **beaten**, no carcass. Standing in the lane cost the scripted Recruit 290 health (Rush and stone; 10 Rushes kill it; no per-kind knob). **Finding, unchanged: it goes over for anybody in the lane, dodged or not**: the Rush drives its full 13 m. The dodge decides only whether the fighter is hit. **The lip rule** (a lunge that CONNECTS stops at the lip into its recovery; only one that hit nobody goes over) is not on the line yet: `a_charge_that_connects_stops_at_the_lip_and_only_one_that_hit_nobody_goes_over` is `#[ignore]`d, to un-ignore when it lands. The animal also goes over the north rim (deep water: swept, beaten) for a fighter on the north side; the south is the ridge.
- **Green (2027-01-02, the builder who closed the red):** `underfall_seam` 34 of 34, `underfall_ledge`, `underfall_beast` 19 of 19. **The south rim is a kerb, not boulders** (`shelf::ROCKS`, 10 rock columns r 0.8 m, 0.35 m over the top, along z 556.75 from x -1.0 to 8.9; a run of narrower ones to the west): a lunge's drive is stopped by a wide low solid (0.30 m or a 0.5 m wide one is stepped over; 0.35 stops it), every fighter steps over it (0.75 step-up), the climb's straight lines and the seam's bots cross it unchanged, and no gap is left for a charge to leave by (a 1.1 to 1.5 m gate between boulders leaked: the lunge squeezes through). **The animal's home is (3, 558)** (at x 4 the body is pushed to z 560 and never rushes). Tests changed and why: the seam's `go` and the ledge's `go` call a body level with the shelf within 0.4 m (the kerb is stood on); the apron's crystal is looked at 1.8 m up (its tip, 2.2 m tall; the kerb stands in the 1 m line); `get_on` waypoint on the kerb; the beast's swim start (-7, 556) (the shelf is where (-4, 556) was; its 20 m swim out ran through it) and the table's window 4200 frames (table: 1.9 / 43 / 49 s before, 1.4 / 28.1 / 62.4 s after, the swim starting 3 m further west), its return swim 120 frames out then round by (-8, 553). Added: `a_fighter_south_of_the_rim_is_never_charged_off_it` (ten spots), `a_fighter_who_goes_over_the_lip_lands_in_the_water_alive_and_swimming`. Budget: see the report in streams.
- **Fight by the sheet:** [fight-sheet.md](../creatures/fight-sheet.md), the row for kind 29.
- **Not verified:** pictures from the fighter's camera (`camcheck` places stops on the land; the shelf's look, the boulders and the faces as natural rock, the lane on the floor, the game build's drawing of land faces); the rest's light on the whole shelf beyond the test walks; a fighter who jumps in while the animal is mid-Rush at the tongue (it goes out by the tongue, thrown onto the apron's bank: seen in the scripted walk); the Reaver's jump costs it 250 health on any ground (seen on the shelf walk).

