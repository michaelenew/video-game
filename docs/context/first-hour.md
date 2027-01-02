# The first hour: what a new player meets, and what the screen tells them

[Owner direction, 2026-12-29](principles.md) — The unformed morph waits in the wreck. Older descriptions of a starting follower describe superseded behaviour.

The goal is one hour of play the owner finds compelling. The order now (owner 2027-01-02: "the first hunt being how you earn the first class"): climb out of the pit, meet the captain and see the five hunters at the top (nobody is chosen), go to the camp under a city wall AS A RECRUIT, hunt once alone, then hand the plate to one of five camp hunters: that is the class. Training courses follow the class.
See [first-hour delivery](roadmap/first-hour-delivery.md) for the remaining playtest gates.

## Waking orders

Gameplay decision, 2026-12-29. A blind Story player ran over the lip on Maren’s
waterfall line. The wagon order came midair at ten seconds. The near weapon was
11.8 m away horizontally, inside the 25 m cutoff for salvage light. The earlier
[three prose walks](../world/playtests/2026-12-24_hunter/README.md) missed this.

Keep the [script’s four lines and token gesture](../world/intro/script.md).
[Orders](../../crates/sim/src/underfall/orders.rs) now give the Recruit the wagon
and its bearing on frame zero. The exit follows at 4.8 seconds. One
[gold light](../../crates/game/src/novice.rs) marks the maul while unarmed,
fading from ten metres to three. Other loot keeps its usual fade. No additional
HUD directions. Check the runner and reading time in `sim/tests/underfall_orders.rs`
and the fade in `look/src/beacon.rs`. A fresh rendered walk must still show
whether the gold catches the eye before the first step, whether the player
arms at the wagon and can name the way out within two minutes without coaching.

If a newcomer misses the wagon, let them continue without giving directions.
Record where they first look back, whether they find the wreck and how they
return to Maren. The rock heap below her at map x = −21 m allows a Recruit to
jump back from the wagon. The [runner and return tests](../../crates/sim/tests/underfall_orders.rs)
check hearing distance and physical access. They cannot establish whether a
player can see the route back from below. Check that separately from the
success of the first instruction.

### First-hour Oven settings

On 2026-12-29 the [Oven](../../crates/sim/src/oven.rs) took over the existing
values without changing the defaults. Offering a hand at the wreck has its own
reach and height (2 m and 1.5 m), distinct from collecting parts. The plate
drops 3 m toward the road to clear the frill. Both taking and returning it
allow 2 m vertically. The first swell precedes the breach by 240 seconds.
Keep the three floor probes and the column director’s trail waypoint separate
from these gameplay values. See the [gate reasons](../../crates/sim/tests/knobs.rs).
After a bake, check the Oven, `teacher_course`, `harrow_proof`, `underfall_pit`
and both opening replays. Adding controls changes the Oven fingerprint. The
replays check world state separately, so keep the original inputs and compare
the original final state hashes.
See [the opening’s cart and bowl controls](code/sim-world/places.md#opening-oven-settings).

### The wagon while Maren speaks

A fresh Story player reached the maul during Maren’s directions and tried
other keys because the action tiles were hidden. **X still works while she
speaks.** Put the [available wagon action](../../crates/game/src/novice/pickup.rs)
under her line, then let the tiles carry it once she finishes. The waiting
animal has priority in reach. Only a piece the kit can accept gets a Take
prompt. Walking away or picking it up must clear or change the key immediately.
Keep the full tile row quiet during dialogue. Test by reaching the maul before
the waterfall line ends and checking X equips it without skipping the order.

## Finding the foot of the climb

An [observed](operations/observed.md) Recruit who explored both banks swam under
the first rest. At (−0.2, 554.1) the rig said zero metres and aimed 85° up.
Anchor `course` to the boulder on the shore. Its worn lips reach down to swimmers.
Keep the [blue crystal fan](../../crates/look/src/climb.rs) on its far shoulder and
the landing bare. [Check from both sides](../../crates/play/tests/landmarks.rs).
Let players spot the foothold after a detour and work out their own jump.

## The last lift in daylight

A blind climb lost the blue stone edges, checkpoint and rising lights on
the jumps after lift three. The camera can pass the 160 m boundary while
the player is still crossing the 152–157 m stones. [Climb lights](../../crates/game/src/climblight.rs)
belong to the route across both storeys. Keep them on the shared map root
while the climber has a lit checkpoint and is still over the climb’s ground,
including the fourth ride to 190 m. The cart overhead has no lit checkpoint.
Check the approach, ascent and exit in play. Pit trees and the change of
daylight use separate visibility rules.

During the climb, [daylight](../../crates/game/src/storey.rs) follows the
last slab through the boundary. A jump or camera bob before it rises must
not flash the pit into day. On the way up, [stream](../../crates/game/src/stream.rs)
the summit stonework and the bowl’s actual ridges before their fine detail.
Keep both holes open. The peg’s swinging root moves even before its tower
loads. Draw it only with the tower or it looks like a black loop in the sky.
The trees and fittings must have visible support by
the time the player steps onto grass. Check the ascent in motion on a cold
stream. Loading directly at camp hides missing ground and floating props.

## Finding training and returning proof

The [summit exchange](../../crates/sim/src/underfall/camp.rs) is skippable; X at the captain once he is done (`wreck::Camp::leave`) takes the Recruit to Harrowgate.
Players wanted to report Maren's wound. The captain sends a rope crew with
a litter. Leave [her fate](../world/intro/script.md) open. The climb earns
the kit, the first kill's proof earns a notch. Show [two days on the road](../../crates/game/src/opening.rs)
only on the live crossing. Check quick loads and saved graduates.

A blind graduate kept the summit camera angle and followed an empty road
to the map edge. On the live crossing to Harrowgate, turn the view once so
the training captain and board are ahead. Leave recorded looks and later
mouse movement alone. Check the first playable view before steering.

At Harrowgate, make the training yard the first invitation. The captain and
board should be easy to find. Neither a lesson nor a hunt is required to
explore. Check that the player can linger, leave and return in safety.

See [the road out of Harrowgate](first-hour/pasture.md) for the route over
the saddle. **The way out is lit, not said** (2027-01-02, the owner: "blindingly obvious"): a run of hunters' lit stakes (1 m near, 2.5 m at 120 m; lantern, pool of light, depth-tested like any object) planted along the road to the saddle's crest, from the seat's nearest point (`World::harrow_hunt_way`, `sim::harrow::way`), ending at a tall banner on the crest, gone once over it; [stakes](../world/first-hour/way/stakes_a_opening.jpg), [by the fire](../world/first-hour/way/stakes_b_by_fire.jpg), [30 m short](../world/first-hour/way/stakes_c_road_short.jpg); **three looks, one switch** (`camp::guidance::WAY_LOOK`: `None` is the default since 2027-01-02 (the owner: no markers if blind players find the hunt unaided; three of four did) = nothing spawned out or back; `Stakes` and `Lozenges` kept: `--way stakes|lozenges` / `?way=stakes`): [stakes](../world/first-hour/way/look_stakes.jpg), [lozenges](../world/first-hour/way/look_lozenges.jpg), [none](../world/first-hour/way/look_none.jpg) from the same opening frame; no text, the roadside hunter's gesture and line are removed ([lozenge pictures](../world/first-hour/way/a_arrival_facing_west.jpg)). The opening look (arrival, loaded camp, `--harrowgate`, graduation) faces it: `camp::guidance::opening_yaw`, the third light turned 0.6 rad toward the hunters (before: [`a0`](../world/first-hour/way/a0_arrival_default_look.jpg) faced the teacher, no light); only the camp's edge tent shows, the yard is behind; a human walk is owed. **And back** (plate held, `HarrowPlate`): the same stakes lead the other way from the seat's nearest road point to the camp, ending in the banner at the camp's hunters (lozenge look: the diamond there; one marker, not two), from anywhere on the hunt side; gone within 12 m of the middle hunter, in a course, in a fight and once the class is taken (`World::harrow_way_back`; [pictures](../world/first-hour/way/)). The herd stays out of sight until the crest. Check the approach from the stream as well
as the road and preserve the choice to turn back. After a kill, follow the
proof from the loose plate to the hunter and through a save and reload.

Only show the **X** action in reach. The plate is lifted by X where it lies; handing it to a camp hunter (X, `harrow::camp::HUNTERS`) is the class, the flash and the notch at once. Walking away, lingering or loading a notched save should
leave the view clear. Keep permanent directions, compass bearings and reward
summaries off the HUD. See [guidance and tests](../../crates/game/src/camp/guidance.rs),
[proof rules](../../crates/sim/src/harrow/proof.rs) and the
[training route](first-hour/courses.md). Exercise both the field kill and
the reloaded roadside plate. The second can put both X actions within reach
of the same spot.

Schedule the prompt after the simulation tick. A native replay of the
roadside pickup caught **Show the plate** over the start of the hunter’s
thanks for one rendered frame. Check the exact frame of the handover and
look for the gold diamond against sunlit grass. At 800 × 450, approaching
down the centre of the yard hid the captain behind the runner. Keep the
captain in the yard's open mouth (2027-01-02: blind walks stood 3 m off him behind the fence and board; the fence's west run now stops at the board's foot and he stands 3 m south of it, `harrow::{fence, TEACHER, CAPTAIN}`, walked to and seen from the road by `tests/harrow.rs`). **A Recruit within 8 m is answered, shown, each approach (re-armed past 14 m)**: he turns three-quarters to the road, steps, and holds an arm out west toward the saddle 3.5 s with a jab (`game/src/camp/captain.rs`, a picture, no text, [8 m](../world/first-hour/answers/captain_8m.jpg), [4 m](../world/first-hour/answers/captain_4m.jpg); his coat is vermilion with a cream sash so he is the one warm figure at the yard mouth, seen at [8 m](../world/first-hour/answers/captain_8m_v2.jpg) and [15 m](../world/first-hour/answers/captain_15m.jpg): findable, not yet caught by a glance at 15 m; the dark stall behind him was the hide frame at x -36.5, its shaded face lifted 2027-01-02 so it is tan, not black, behind him: [15 m, v3](../world/first-hour/answers/captain_15m_v3.jpg); the yard's own dark board at his right is the next); **each of the five veterans, approached within 7 m by a Recruit, does the class's move once, bigger than a Recruit's** (`camp/show.rs`: slam and ring, shadow dash, stone pillars, blood spikes, orb chain; drawn only; [pictures](../world/first-hour/answers/README.md)); a spear thrust on a post answering like a hit is **NOT built** ([streams](streams.md)). Hold records and medal
thresholds until the lesson ends so the player can see the high targets.

## Keeping a hunter

**Story** stays a guest run. Both guest and named Recruit play the recorded opening. Space skips to the pit (`story::recruit_ready`, tested natively in `story/feed.rs`: a solo Recruit; the page test waits for the cover to lift before Space). The Recruit wakes alone. Start again goes directly to gameplay and a saved hunter (Recruit or class) returns to camp. **Characters** (also `--front characters`) previews a name, a shield colour and a mark. **Keep and play** starts that same solo Recruit. Select a saved name to play again. The crest is an identity on the roster and pause screen. There is no model editor. Every recruit earns a class at Harrowgate by handing the first plate to a camp hunter.

- **Resting at the camp fire** (2027-01-02, the coordinator's 'Dark Souls bonfire deal' on the owner's "you don't because the consequences of getting hit back are much worse"): scope, Harrowgate camp, the hunt laid, won or the plate held (never the notch). A fighter on the ground within 4 m of the fire (`RestReach`), still (`RestDrift`) for 90 frames (`RestDwell`) is whole, and **the first hunt's animal is made whole at the same frame at any distance** (`Pool::first_quarry_whole`: chase dropped, full health; a dormant one is whole already). So the fire is a retreat that costs the fight's progress, never a way to whittle the animal. **Fighting** = hit in the last 180 frames (`RestLockout`, `Player::bruised`), or the animal on a chase, or within `FirstHuntLeash` of the seat; a course or a flash refuses it too. Repeatable by leaving and returning. Cue `World::rested(seat)` (`RestFlare` frames): `game/src/rest.rs` flares the fire and glows the fighter, no text; the sound crate may read it later ([pictures](../world/first-hour/fire/)). Code `sim/src/fire.rs`, tests `sim/tests/camp_fire.rs`, start `harrow::start::recruit_hurt_by_fire_start`.
- Before graduation a saved character starts at the wreck. On the first arrival at Harrowgate, save a fresh attempt there (a Recruit as a Recruit with the wreck loot it holds: weapon, armour, salves and the armour's wear, saved as the `.kitN.wearM` suffix of the camp line, an old line loads bare-handed; the camp start tools now hand the Recruit the spear; after the advance the chosen class, graduated kit) with any acquired companion and bag. A rest clears combat effects. Keep what the hunter earns. Picking up or feeding a part updates the same save as victory, collecting the plate and receiving the notch. A Recruit's save is written and loaded as a graduate's (`front.rs`, `roster.rs`; `sim/tests/camp_save.rs` holds the four reload points and a defeat restart); a reload before collecting the plate brings it to the camp road; with the plate held it ends at the camp hunters. Temporary buffs and mid-climb positions do not persist. Player abilities remain [withheld](intent/first-job.md) on reload.
- `game/src/front.rs` and `front/roster.rs` own the selection and local profiles. `platform.rs` stores them in `~/.config/arena/characters.conf` (`ARENA_CHARACTERS`) or browser `arena.characters`. A malformed save or another writer blocks an overwrite. Guest Story stays available.
- `sim/src/replay/camp.rs` preserves a solo hunter or rebuilds the morph from the ordered feedings the world accepted and checks its body before saving. The first eight meals and eight held parts keep their original slots. For longer histories the optional `.more` list extends the recipe to 80 meals. Reject incomplete or longer recipes with a save warning, never truncate. `tend::Kept::at_camp` reattaches the companion without a second wake. A live arrival also leaves uncollected wreck props behind and restarts the walker beside the player (`tend/tests/camp.rs`). `sim/tests/advance.rs` exercises each camp hunter's advance, camp reload and first move on tape. `sim/tests/teacher_course.rs` checks death and Backspace after reloading a fed companion, plus replay and restart after each reward step, later meals across reloads and malformed saves. Run the optional longer `FRONT_CHARACTERS=1` mode of `crates/web/front-smoke.mjs` to create two recruits through the canvas, reload and select the first. The hand waits for the newly loaded menu before selecting the saved hunter, follows moving rows before pressing, and checks Space reaches the lone Recruit.

## Read these first

- [first-hour/direction.md](../world/first-hour/direction.md): the owner's current words (2026-12-26): courses, the camp, what is paused. Read its newest section first.
- [first-hour/plan.md](../world/first-hour/plan.md): a lead's plan of the ten-minute walk from the top of the fall to the hunt.
- [plans/world-engagement.md](../design/plans/world-engagement.md): the accepted world plan (2026-12-06). Section 2g holds the opening premise and every dated ruling up to 2026-12-23. Sections 1 to 3 give the rules Q1-Q6 and the creature standard C1-C8.
- Premise in one line: you are a low-level recruit of a hunting party, fallen into a roofed pit (the Underfall), and the only way out is up the waterfall.

## Deeper pages

- [first-hour/courses.md](first-hour/courses.md): the challenge courses. What exists per class, how they are made, medals, hints, commands, the owner's rules, unmerged work.
- [first-hour/intro-scene.md](first-hour/intro-scene.md): the intro cutscene and attack. Scheduled after the gameplay handoff. The pieces already built behind developer flags.

## The way through, stage by stage

| Stage | State | Where |
| --- | --- | --- |
| Wake in the pit, arm from the wreck, climb the fall | BUILT | `crates/sim/src/underfall/` (`course.rs`, `wreck.rs`, `orders.rs`); run `cargo run --release -p game -- --underfall --novice` |
| A dying hunter's orders on screen | BUILT | `crates/sim/src/underfall/orders.rs`, drawn by `crates/game/src/voice.rs` |
| The bowl above the pit, where you climb out | BUILT (block-out) | `crates/sim/src/underfall/bowl.rs`, [bowl30](../world/bowl30) |
| Captain and five hunters at the top (pictures) | BUILT 2027-01-02 (sim and game) | Nobody is chosen here. `sim::underfall::camp` (captain, five pictures); X at the captain once done (`wreck::Camp::can_leave`/`leave`) queues the arena travel: the Recruit goes as a Recruit, loot and morph kept. Cut: the hunters' lines, "Pick a hunter", the AFTER line, `after_choice`. The game: `game::camp` draws the captain and the five (summit table) and, at Harrowgate, the same five at `harrow::camp::HUNTERS[i].body`; X at the captain is `Camp::leave` (`main.rs`). |
| Arrive at the camp under the wall | BUILT as the course yard; the Recruit arrives from the summit and the hunt is laid. Seats spread along the road by the arrival marker's own radius. | `crates/sim/src/harrow/`, [harrow plan](../world/first-hour/harrow/README.md); optional "up" (the Span) and the Recruit's `hops`/`up`: PLANNED (`first_cuts` BUILT), [camp-shelf](../design/plans/camp-shelf.md); **BUILT 2027-01-02: a first crossing arrives on the east rise (`harrow::ARRIVAL`) and walks a through road past the yard, Span site and veterans to the bend (`harrow::ROAD`, where defeat, Backspace and a reload stand): 45.5 s to the crest, no lit stake in the camp** ([what changed](../design/plans/camp-before-the-hunt.md), [pictures](../world/first-hour/east/arrival_look.jpg); first view does not yet read as looked down on: [study sheet, section 8](../design/plans/camp-before-the-hunt.md#8-first-view-study)) |
| Timed target courses | BUILT; optional teacher route from free Harrowgate camp: offered to every class with a course, the Recruit's `first_cuts` included (2027-01-02: the prompt and the blue marker lead a Recruit too; before, a Recruit had none); after the notch the new class is led (blue marker) to the teacher and X starts its first course (`teacher_course.rs`, every mover; [after the flash](../world/first-hour/after/after_elementalist.jpg), the ring over the teacher's board is in view from the hunters) | [first-hour/courses.md](first-hour/courses.md) |
| One small first hunt | Built in simulation, and laid on arrival at Harrowgate | X beside the kill lifts a [loose plate](creatures/first-hunt.md). X before one of the five camp hunters (`harrow::camp::HUNTERS`, round the fire) hands it over: the class, the flash (`became`) and the notch in one press (`World::at_camp_hunter`, `Where::Camp`); nothing at the roadside watcher (no hunter is drawn there now). The game shows one short prompt, `X  Hand over` (`camp::guidance::prompt`), only in reach of a hunter with the plate held, and the light leads to them; the flash is `ascend.rs` (pictures: [advancement](../world/first-hour/advancement/film_sheet.jpg), Champion and Shadow Reaver, from `--camp-save` with `recruit_with_plate_start`). A defeat returns the fallen hunter to the camp road. Backspace in the field restarts there with the chosen class, kit, companion and victory status. In a lesson it still retries the course. See [retry tests](../../crates/sim/tests/teacher_course.rs). |

## The Novice, looting, growth

- The Novice, now `Class::Recruit` (bare kit, one click, takes weapons, armour and salve from the wreck): BUILT. `crates/sim/src/salvage.rs`, `crates/game/src/novice.rs`; flag `--novice`; `X` takes, `Z` mends.
- Recruit hands read `Player::kit` directly in `view::arms`. Bare blows share a move slot with the Champion but draw no sword, coil or blade arc. A salvaged spear or maul stays solid until it breaks. The regression in `crates/view/tests/arms.rs` exercises a bare attack and wears both weapons out.
- The optional morph waits beside the wagon tongue, between the wreck and the broken crates. A pink, unformed body faces the Recruit above a warm ring. Within two metres, X offers a hand. Walking past leaves it there. The first part fed with F gives it a form. The action tiles show one local prompt. The old automatic gnawer start remains in the standalone morph trial. See [morph-in-play](../world/systems/morph-in-play.md); `crates/sim/src/morph_seat.rs`, `crates/game/src/morph_pop.rs`. Kills drop parts.
- Loot design: equipment that changes your clicks plus a carried mend; no survival subsystem (provisional, [decision 0108](../world/decisions/0108_novice_and_looting_first_call.md)). Seat log: [status/systems.md](../world/status/systems.md) (its "Running" section is not current).
- Loot beacons are one gold colour (2026-12-24): [loot](../world/loot/README.md), `crates/look/src/beacon.rs`.
- Gathering plants or stones: NOT DECIDED, build nothing. The owner leans to kills giving armour, weapons, enchantments, guild standing and morph food (2026-12-24, from coordinator, recorded in docs/context/intent.md).
- Animals that come back: OWED. A killed bred kind stays dead today; the owner wants a standing pool that refills, some not hostile (2026-12-24, from coordinator, recorded in docs/context/intent.md).
- Class advancement ([0039](../design/exploration/0039_class_advancement.md)) and the ability layer on keys 1-3 ([0041](../design/exploration/0041_the_ability_layer.md)). The ability layer is withheld from players across classes and modes.
- Trap: `docs/world/growth/` is pictures of how plants and boulders grow, not player progression.

## The first hunt

- Harrowgate uses [world markers and nearby prompts](#finding-training-and-returning-proof). Keep the [place label](../../crates/game/src/valley.rs) empty here. A new graduate, loaded camp and `--harrowgate` practice open toward the training captain. After falling to the quarry, the road back past the watcher should be in view as soon as the hunter stands up. Recorded looks remain authoritative. The existing `downed_by` hint explains a defeat. Discoverability still needs a fresh player check.

- Outline (2026-12-27; the owner said "Hunt looks right"): `docs/world/first-hour/first-hunt/outline.md`, a meadow past the west saddle, about three minutes. The quarry feeds over the saddle beyond Harrowgate. The creature remains generated seed 33:5 (see [creatures](creatures.md), [streams](streams.md)); the valley meadow route in the outline is not the active site.
- The earlier [creature branch](creatures/first-hunt.md) and menace gene studies explain the body. Its earlier site is superseded.
- The quarry can see farther than it pursues. Starting a chase when the hunter was still on the camp road spent the chase in a frame, leaving a silent half-minute before any warning. It now waits for the hunter to cross the leash. Leaving the hunt fully resets both its health and its pursuit. [Regression from the road](../../crates/sim/tests/first_hunt.rs) checks the approach to a charge and a safe retreat.
- The older Underfall hunt (the Brackenmaw) is playable. Blind walks on it: [2026-12-23_hunt](../world/playtests/2026-12-23_hunt/README.md), [2026-12-24_hunt1](../world/playtests/2026-12-24_hunt1/README.md).

## Hit feedback: numbers, bars, reactions (BUILT, on by default)

- Switch `--hits both|body|stream|rise|off`, default `both`: `crates/game/src/hits.rs` (`Trial`).
- Damage numbers (one stream per body, on the body, size by distance) and the running total (one per player, top of their screen) always show actual health lost. Compare creature hits across jobs with the same size and colour scale. Heavy starts near two scavenged hammer blows. Fighter duels have their own scale. See `crates/view/src/hits.rs`, `crates/game/src/hits.rs`.
- The struck body's reaction (pale flash, rock, one streak, two rings) and the crosshair warming: `crates/look/src/hit.rs`, `crates/game/src/hitfx.rs`, `flash.rs`, `crosshair.rs`. Fighters and creatures use one path.
- "!" numbers: BUILT for the Champion's true link and the Reaver's fifth mark (`crates/view/src/hits.rs`, `SPECIAL`). Other causes are proposed only; the list and the owner's refusals: [numbers/special-hits.md](../world/numbers/special-hits.md). The Elementalist's combined hits are on hold ([streams](streams.md)).
- Owner's rules: a "!" needs a cause the player notices unaided; no new place for numbers without asking; nothing thrown by a generic hit; lines follow the blade and fade: [hits](../world/hits/README.md) (also holds the mock-ups and films).
- Creature health bars (every creature): BUILT. `crates/view/src/bars.rs`, `crates/game/src/bars.rs`; pictures and known faults in [bars](../world/bars/README.md).

## HUD, tiles, menu

- Move tiles (one per mouse button, bottom centre) and the "what can be done here" line: BUILT. `crates/view/src/hud.rs`, `crates/game/src/tiles.rs`. They show the standing tap only; held, air and `Q`/`E` moves are named nowhere. Faults: [hud](../world/hud/README.md).
- Health label at the top left (a label, not a button), the rest of the HUD: BUILT, `crates/game/src/hud.rs`.
- Front door (Story, Characters, Courses, Hunt, Versus, Join a friend, Explore, Settings; Esc menu with "Main menu"): BUILT 2026-12-25, `crates/game/src/front.rs`. Plan and open questions: [front-door](../world/front-door/README.md).
- Guest Story ends at the main menu. [Characters](#keeping-a-hunter) supports multiple named hunters, summit advancement and camp checkpoints. Course records and trophies persist separately. Versus still asks five things on one screen and the title is a placeholder.
- Class tutorial halls (a ten-room checklist per class): BUILT, `crates/sim/src/tutorial/`, `crates/game/src/tutorial.rs`, [tutorials.md](../design/tutorials.md). Not on the new player's path.
- What happens when you lose a fight: three proposals, none chosen: [lost-fight](../world/lost-fight/README.md).

## What blind play has taught (machine testers, not people)

- Index of rounds: [docs/world/playtests/](../world/playtests); how to drive a walk: [playbook/tools/play.md](../world/playbook/tools/play.md) (`scripts/play.sh`).
- With the hunter's orders, 3 of 3 walkers knew to go to the waterfall: [2026-12-24_hunter](../world/playtests/2026-12-24_hunter/README.md).
- The climb by hand is where walkers stall: [round14-underfall](../world/playtests/round14-underfall/README.md), then `2026-12-24_climb` to `_climb6`.
- Given all three clicks at once, walkers leaned on one and went straight at the biggest creature; machines cannot say whether it overwhelms: [intro-clicks/results.md](../world/intro-clicks/results.md). Courses are the plan instead of one click at a time.
- The Underfall's walk as prose, wake ledge to the fall's foot (what is in view, what turned toward her, how long the fall was on the screen, the long empty stretches): `cargo run --release -p tell -- walk underfall` (BUILT on `claude/world-rig`, 2026-12-28; [engine](engine.md)). Its first run found 17 s and 12 s with nothing new on the last half of the walk.
- `cargo run --release -p tell -- journey champion --save story.replay` walks from the Recruit’s wake to a first kill, lifts the loose plate and returns to the hunter for the first notch. It takes the first optional lesson, returns, deliberately takes hits until defeated, then walks back to fight. `--skip-lesson` goes straight to the hunt. A saved run has passed a second simulation from frame zero with the same final checksum. This guided check knows the climb and the enemy. A fresh reader still needs to find the path and judge the prompts, challenge and pace. It reloads a copy after each milestone and feeds a dropped part after the notch if one was gathered. It does not exercise the title screen, opening fight, rendered camera or storage device.
- The staged summit-to-first-quarry live observer: `cargo run --release -p tell -- first-hour` (BUILT; since 2027-01-02 staged at the summit's captain: hears him out, leaves and arrives as a Recruit, walks live to the quarry's first warning, then a second staged start hands the plate to a camp hunter). It does not claim to cover the climb or camp approach.
- Creature density on the opening walk: [creatures/opening.md](../world/creatures/opening.md) (measured 2026-12-22; `cargo run --release -p hunt --bin opening -- map|density|stand|walk`).
- The owner's own play found ledge grabs failing: [2026-12-23_owner](../world/playtests/2026-12-23_owner/README.md). Rule since: every ledge can be grabbed.

## Do not build from

- [docs/design/opening.md](../design/opening.md) (prison, climb, first fight): the premise is dropped.
- Anything set in Hearth or on the valley's map: SCRAP for the first hour (owner, 2026-12-26: the valley is parts to take from).
- [docs/design/courses.md](../design/courses.md) is about JUMP courses (`crates/sim/src/course.rs`), a different thing from the challenge courses (`crates/sim/src/targets.rs`).
