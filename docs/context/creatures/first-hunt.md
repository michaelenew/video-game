# The first small hunt and earlier creature branches

Back to [creatures](../creatures.md). Direction: [direction.md](../../world/first-hour/direction.md). Knockdown's measured effect: [first-hunt-knockdown](first-hunt-knockdown.md). The historical branch notes below predate the integration. See [pressure after the first job](#pressure-after-the-first-job) for the active hunt.

## Branch claude/world-first-hunt (last commit 2026-12-27)

List: `git log HEAD..origin/claude/world-first-hunt --oneline`. Read a file:
`git show origin/claude/world-first-hunt:<path>`.

- `docs/world/first-hour/first-hunt/outline.md`: the planned hunt (one squat plated animal past the camp's west saddle,
  one warned flash, about three minutes). A plan for the owner; ends with five open questions.
- `docs/world/first-hour/first-hunt/`: film and stills of rounds 1-5 of a reshaped quarry, the generator's true-scale
  sheet, 18 fresh seeds and 33 rows drawn in daylight, and seed 33:5 with its grown skin.
- `scripts/stand-line-up.sh` with `crates/sim/src/breed/stand.rs` and `BredStand*` knobs: stands any row or fresh seed in
  daylight with its grown skin. It bakes each body (0.2 to 0.9 s) into the gitignored `crates/game/assets/bred/stand/`
  and tags each tile GROWN SKIN or PAINTED BOXES. Traps: one game start per body (about 50 s); swarm kinds draw tiny;
  a stood body is a first-hunt kind, so only the bake gives it its grown skin; the nine committed `assets/bred/*.bred`
  came out different when re-baked, so they are stale against the builder; `SHOT_PLACES` needs an explicit y in the Underfall.
- `scripts/bred-truescale.py` and `breedcheck truescale`: silhouettes at one scale beside a person.
- `Menace` genes (`Genome::menace`: narrow trunk, hump, low heavy head, horns, tusks, spines, beak), note in
  `docs/world/creatures/generator/menace.md`. **Parked** ("WIP, held" commit); off for every baked row.
- The owner's standing rule on judging animals by grown skin, at the top of `contact-sheet-how.md`.
- It also edits `bred.rs`, `tuned.rs`, `world.rs`, `strike.rs` and others, so it is a merge to plan, not a file copy.

## Branch claude/world-creatures (parked 2026-12-26)

- The first attempt: one animal with the teacher's body (row 30), its flash only, 2.5x health, 420 frames spent after
  each, on the South Bank (there: `docs/world/creatures/first-hunt.md`, `first-hunt/wip.patch.txt`, `crates/sim/tests/first_hunt.rs`). Only scripts fought it; its figures
  predate class changes. Its site (Hearth and the valley) is ruled out; the camp is the place.

## Earlier staging and calibration

- **The quarry's body IS 33:5 in the game** (2026-12-28): `homes::FIRST_HUNT`
  (kind 65) takes `breed/first_hunt.rs` `GENOME` (the generator's seed 33:5 at 5 m, flesh gene on; its eyes are made not
  dark, because an eye made for the dark is blind in daylight and the animal never saw the fighter), drawn with its own
  baked grown skin `crates/game/assets/bred/65.bred` (`./scripts/bake-bred.sh 65`; the nine other committed bakes are stale
  and left alone). Its kit is its genes' seven moves plus ONE big committed charge (stage 2, 2026-12-28): behaviour only, kind 65 by genome
  equality (`homes::is_first_quarry`), never a pick, it opens with it in lane within 16 m; warning 90 f, run 14 m/s over 12 m, 350 dmg,
  then the ordinary `FirstHuntRest`; every number an Oven knob `FirstCharge*`. Stage 2b: the warning marks the lane on the floor (`stone::charge_cue`, drawn by the stone creature's floor markers); the animal gives up a chase 30 m from its mark (`FirstHuntLeash`) and is not healed while a fighter is within 16 m of it (a fight drawn 40 m off used to heal it to full: that was why beginners timed out). Stage 2c: a spent animal ROUSES when it has lost `FirstRouseShare` (0.4) of its health in one rest: its own Shake first (the visible reason), then RearSlam if close, Charge if in lane, SpikeSpray beyond (`Brain::rouse`, baseline in `Lean::base`, no new bytes); the charge opens again after every rest (not just once); the warning lowers the head (kind 65 only), the lane mark is violet; `bredfight --class` refuses an unknown class. Merged the Engine's skin-near-the-camera fix (b443c32e): `arm_through` is gone, the grown body stays drawn close up; the black bars are mended too (110b49af, merged): the strike film from the play camera shows the grown skin with the arm inside the body, no bars, no boxes. Stage 2d(A): kind 65 notices a fighter standing still within `FirstNoticeLengths` (2) of its own lengths (`senses::sample`), line of sight needed. Stage 2d(B): roused, it is NOT flinchable from its Shake's first frame until its answer is over (`Lean::steady`, read by `World::flinch`; bits 6-7 of `Lean::base`). Stage 3 (failure loop): the valley already stands a fallen fighter up whole at the gate they came in by (45,0), 51 m from the mark, and the animal is mended once nobody is within 35 m; new: one sentence saying why they went down (`world::downed_by`, shown under the place line for 12 s by `Sim::hunt_note`). No camp exists yet (paused), the gate is the camp. OWED (not built): a visual for the cause of a fall, e.g. the lane that ran you down stays drawn where you fell. Stage 2e: roused by somebody further than `FirstRouseRange` (2.5 m outside its body) it skips the Shake, turns to face them (unflinchable) and spits (SpikeSpray) -- so it acts again before it dies; the Elementalist still wins in 11-16 s because her damage (about 160 a second) outruns every move it has, and no health number fixes that without ruining the melee classes (owner call). Dual: long because her beginner bot lands about 30 a cast and about 2-3 casts an opening, not because of the animal. Stage 2f: the rest belongs to whoever stood the charge: a blow from further than `FirstRouseRange` (1.5 m outside its body) ends the rest after a visible turn and it CHARGES at that fighter (spray only where a charge cannot reach); near, the 40% share and the Shake as before. Measured (2g): at NORMAL skill every class wins in 10-22 s (Dual 20 s, Champion 15 s, Elementalist 10.5 s, expert 11-30 s) because the animal's 1092 HP is about 10 s of competent fire; only the beginner bot (sees 30% of moves, slow) makes 45-120 s. A rest of 300 instead of 420 changes losses little (Reaver 1, Dual 2 in 8). EXPERIMENT 2h (owner decides): the fight is counted in OPENINGS: the animal takes only `FirstGuardShare` (0.1) of a blow except in the recovery of a move of its own (`world::open`), health 1.3x the teacher's; `bredfight` prints openings used and guarded seconds. NOT built: the glance sign/sound for a turned blow (blows turned look like ordinary hits). Numbers in the commit message. Stage 2i (dead time): rest 150 (was 420), health 1.5x teacher, `FirstRouseShare` 0.25, mended only once nobody is within the 30 m leash of it, shot while idle from afar also rouses it (charge at them). `bredfight` prints openings used of offered and the longest stretch with no warning and no opening. Normal skill: guarded 64-71%, median dead stretch 2.8-4.6 s (outliers to 14 s when a kiter is out of its reach), fights 28-111 s; beginner bot uses 25-35% of the openings offered (notice 30%, punish 15%) and loses most fights. Open: the Elementalist still kills it in 11-15 s even so (her damage outruns the shake and the answer's windup, and she dodges the answer): needs an owner call, not a number. Film and sheets: `docs/world/first-hour/first-hunt/charge/`. Coat: `wild::coat_genome` (the generator's draw), so a mind gene does not move the colour. The old scaffolding The animal is also made whole (chase dropped, any distance) when a fighter completes a rest at the camp fire (`Pool::first_quarry_whole`, `sim/src/fire.rs`; see [first hour](../first-hour.md)).
  (the `FirstHunt` Size/Legs/Girth/Pitch/Mass/Glow/ForeLegs/ForeGirth/Reach knobs, `quarry_genome`, `BredFrontHeavy`) is deleted;
  `FirstHuntHealth`, `Rest`, `Left` stay. The drawn slump (`view::wild::spent`) follows any move now, and drags the frill.
  Worth keeping: the taper for pointed parts (`look::brood::taper`) and the per-genome coat (`look::brood::coat_of_genome`).
- Flesh by rule: `Genome.menace.flesh` (off by default; the 24 FLESHED rows are identical); the stand path fleshes any body.
- Surface table: `breed/surface.rs`, `bred_surface.rs`, `cargo run --release -p sim --bin surface`; 24 open-country bodies
  S00 to S23 with a threat score; `PLACES` not grown; no Underfall row moved. Stand tool takes `S00`..`S23`.
- Judge animals only from their GROWN SKIN: rule at the top of `contact-sheet-how.md` on the branch.

## Harrowgate hunt

`World::begin_harrow_hunt` activates the bred pool and lays the first quarry
in [the pasture beyond camp](../first-hour/pasture.md). The saddle at
`HARROW_HUNT_GATE` (-177,58) hides the mark at (-219,57) from arrivals.
The herd wakes within 84 m, before it can be seen from the road, and can
sleep beyond 104 m. While unthreatened it moves between feeding patches
on staggered clocks. The rest phase in `Live::act_a` drives the jaw and
neck of the same body that takes hits. The three small ones part at the
charge warning and scatter at a blow, a nearby death or a hunter in reach.
They watch from safety until the hunter leaves. `breed/world/flight.rs`
keeps a herd note in their unused throw word for direction and time.
Extra grounded steps change neither health nor rewards.
`FirstHunt::HarrowLaid`/`HarrowWon` keep the valley and pins distinct.
Bit 6 of `Live::surface` carries the Harrow home frame separately from
floor, wall, roof and water bits. See `crates/sim/tests/underfall_camp.rs`
for the summit's X into Harrowgate as a Recruit (kit and morph kept; the class is earned at a camp hunter since 2027-01-02), `crates/sim/tests/first_hunt.rs` for the herd.

### Checks when changing the hunt

1. **Pool activation and arrival:** `World::begin_harrow_hunt` is called on the accepted summit trip; `stand_harrowgate` clears the course targets and puts fighters at the spot it is given (`ARRIVAL` on the east rise for the first crossing, `ROAD` for a reload) before restoring their kits.
2. **Place-specific homes and facing:** `HARROW_HUNT_MARK` and `HARROW_HUNT_GATE` place the quarry beyond the saddle. No new `Live` field was added.
3. **Positions:** Harrow homes use the arena's constants while the pool's `Live` positions still follow `Pool::shift` and `World::shift`; run `tests/valley.rs::a_change_of_frame_changes_nothing` with the hunt laid.
4. **Pins:** run `determinism`, `bred_world`, net `ggrs_synctest` and replay pins. A laid hunt has its own enum discriminant and intentionally changes that world's hash.
5. **Bytes:** no new `Live` or pool field; check the eight-slot `Pool` against its 1 KiB cap with `tests/bred_world.rs`.
6. **Mark and ground:** test the mark's floor, the 25 m charge lane (`aim::room_along`, 12 m long and 2.5 m wide), and a 30 m leash disc free of the fence and wall.
7. **Walkability.** Camp to mark walked by every `class::MOVERS` (never the Bulwark): copy `every_mover_can_walk_from_the_gate_to_it` in `tests/first_hunt.rs`.
8. **Camera and look.** `cargo run -p view --example camcheck`, then films from the play camera (`scripts/film2` style: `SHOT_AT`, `SHOT_PRESS`, `SHOT_REC`, Xvfb :91): warning, run, dodge, opening, fall. Check the grown skin near the camera and the violet lane on the Harrow floor colour.
9. **Fall and retry.** `stand_on_camp_road` stands at `harrow::ROAD` (the bend) after defeat and on Backspace; a first crossing stands at `harrow::ARRIVAL` (the east rise, 2027-01-02). The previous return was the yard spawn and Backspace silently switched to the first target course. See [retry tests](../../../crates/sim/tests/teacher_course.rs).


## When the frill drops

The first quarry takes full damage during recovery from its own attacks.
[The simulation](../../../crates/sim/src/breed/world.rs) gives damage,
the breath out and [the lowered head and frill](../../../crates/sim/src/breed/world/contact.rs)
one clock, `spent_cue`. The prose rig calls this “recovering … (open)”.
Once its head comes back up the plates take 55% (`FirstGuardShare`). A blow landing in that opening also rocks the whole body away and back for 14 frames (about 5 to 16 degrees, by the blow's weight; view only, 2027-01-02): the existing hit recoil (`view::hits::opening_rock`, `game::hitfx::Stricken::bred`), which used to be switched off for every creature mid-move. Clock: the blow's age from the hit history (`Blow::ago`), already snapshot-derived. Test `crates/view/tests/rock.rs`.
From the first tell through the last active frame the animal braces.
A blow then deals 30% (`FirstBraceShare`), at least one point for a
positive hit. Marks already earned cash in at full value in every phase.
Keep the difference visible. [Repeat the exchange](exchange.md#testing-the-plates)
to check the value of delaying a strike.

The longer pause between attacks used to drive the pose. In the first
1,600 frames of the stationary Champion trial on the earlier implementation
(`4c6500f24`), 895 of the 1,261 frames with a spent cue were under guard.
After a rear slam that cue lasted 167 frames beyond full damage. The
[pose tests](../../../crates/view/tests/first_hunt_spent.rs) compare actual
blows against copies of each live frame, then check the low hold and
recovery on every move. Follow up in motion from sword reach. Watch
whether a fresh player starts reserving a swing for the drop, especially
on the shorter bite, and whether a raised frill ends the opportunity
clearly. Keep the [animal whole](../engine/camera.md) through close passes.

## Pressure after the first job

Use the [first job damage targets](../intent/first-job.md) for class output.
Tune the fight against the scaled attacks. A longer health bar alone let
three aggressive melee pilots win more quickly than the evasive ones.
They walked through the front of the charge before it launched. The new
warning lasts 66 frames. Check that its head drop still reads in motion.
Only damage during the dropped-frill recovery counts in full for a normal hit.
The earlier version held guard for an extra 105 frames after that, long
enough for a hunter to ignore the opening. The new pause adds 12 frames.
The bite recovers for 34 frames and the stamp 54. Baiting the bigger slam
earns 88 frames, the charge 99. Players who hurt it enough can still
provoke the shaking warning and an answer as soon as it recovers.

Interrupting a windup earns a flinch. An interrupted move used to leave
the quarry waiting out the unused attack and recovery. One Champion run
cancelled the spine warning on frame 1594 and left 125 frames of waiting.
That pause let repeated swings cancel nearly every subsequent tell. Now
the animal can act after the flinch. The discarded frames protect it from
another interrupt. Check that the next warning still plays in full.

The [first quarry's brain](../../../crates/sim/src/breed/brain.rs) uses
the attack lanes of its dressed body. The bare plan classified both the
tail and the front slam as side attacks. At the nose look for a bite,
then a slam if you linger. Staying at the hindquarters after a pass
invites the club. The hoof turns toward its last glimpse, and the
animal has to turn before it can stamp across its body. A hunter behind
the leg once baited repeated sweeps from there. At range look for spines
between charges. Check both sides in the [position
test](../../../crates/sim/tests/first_hunt.rs).

At the ribs use the delayed glimpse. Leading a lunge through the
chest caused 230 frames of reversals. After a stamp it rears at the
shoulder, kicks at the hip or sweeps further out. The kick locks as
it loads the forefeet. After 23 warning frames only shins and hooves
strike. Use the 34-frame recovery. Staying at the hip draws the
club. Cross to the shoulder and expect a stamp instead.
The raised plates also catch melee while it commits. Keep chip and marks.
A hit that breaks its stance or lands while the frill is down avoids
the block pause and lets a Champion confirm the hit.

For the plated quarry's stamp, the start of the descent is still a warning.
[The move](../../../crates/sim/src/breed/build.rs) reserves the latter half
for contact. [The pose](../../../crates/sim/src/breed/strike.rs) eases through
the whole drop. The hoof strikes as it falls and centres the wave on landing.
The held knee can touch the hunter safely. Check the first live frame separately
from subsequent sweeps in [the contact audit](../../../crates/sim/tests/bred_contact.rs)
and compare both [side approaches](exchange.md#seeing-the-charge-from-the-side).

The plated quarry curls its pale club high, drops it beside the hip for
the low sweep, then lets it settle harmlessly. For a native check use the
[exchange rig](exchange.md) on the default saddle with
`-- Champion learning 1 /tmp/club.replay`, then `--replay /tmp/club.replay`.
The sweep warning starts at 1507 (296 frames after the charge warning),
peaks near 1525 and leads into active frames 1545–1557. Contact costs 136
health at 1550. Recheck the trace if the approach or movement changes.

### Repeating the exchange

For hands-on play use `./scripts/cargo.sh run --release -p game -- --harrowgate --p1 reaver`.
This opens a fresh solo rehearsal at the story camp with the unformed
companion, no meals and no proof of a kill. It leaves the character roster
alone. Use `champion`, `elementalist`, `blood` or `dual` for another job.
Esc and Start again repeat the arrival. The older `--first-hunt` opens
the valley encounter. Keep a full Story run through graduation and defeat
in the review to check the transition and the route back.

For frame traces, verified replays, and the test of patient play against
straight pressure see [repeating the fight](exchange.md).

## Ranged retry checks in Harrowgate

A caster who returned straight after a loss could stand 14 m behind the
animal forever. The retreat ended facing away from camp. The first quarry
now turns at home to face the gate and resumes watching when it has settled.
The [road test](../../../crates/sim/tests/first_hunt.rs) walks the longer
route from safe camp. Time the hike and the combat response separately.
The caster must cross the saddle within 20 seconds of defeat and provoke a
fresh warning within 20 seconds of crossing, after reaching 14 m. Before the first-job pressure pass this was 1,630 frames including the walk.

A [caster test](../../../crates/hunt/tests/first_hunt_caster.rs) stages a
graduated Elementalist both fresh and after a deliberate loss. Before the damage rescale, committing
pillars too early on the retry landed only 433 of 950 damage in openings.
Closing to 4 m from the body and planting on a visible recovery raised
this to 552 on retry and 626 fresh. Only the pilot waits for the frill.
The player retains the full range of the spell.

In `Kind::build` the grazers share the first hunt multiplier, then scale
by their length relative to the quarry. Only the cavern teacher uses the
Recruit scale for that body. Check that a grazer survives a stray sword
chain, falls to two and leaves no plate or trophy (`sim/tests/first_hunt.rs`).

## The kill and what follows

`breed::world::FirstHunt` stores the state shared by the bout. A save can
distinguish these stages. Each is still a win, including for restarts, the
hunt arena, and decisions about waking or drawing a dead quarry.

- `HarrowWon` means the hunter has a loose plate to collect.
- `HarrowPlate` means the party holds that plate.
- `HarrowNotched` means the party also has the first notch on its token.

The [hand-in](../../../crates/sim/src/harrow/proof.rs) uses the ordinary Take
word on the input tape. X beside the kill lifts one plate. X again by the
hunter at the west shoulder of the camp road shows it. The hunter wears the
same class as the one who accepted the Recruit at the summit, cuts the notch
and speaks the [release line](../../world/first-hour/first-hunt/outline.md).
If the carcass was put away on a restart, its loose plate returns to the
hunter. [Checks](../../../crates/sim/tests/harrow_proof.rs) exercise wrong
locations, repeat presses, all five hunters, restarting and taking a lesson.

The [western boundary](../../../crates/sim/src/harrow/wall.rs) now encloses
the meadow beyond the [saddle](../../../crates/sim/src/harrow/land.rs).
Keep the watcher on the camp side, far enough from the herd that a hunter
can turn back, speak and choose another approach. Test both the crest and
the [high watch](../first-hour/pasture.md) from the player camera. Seeing a
feeding animal from above should be a reward for taking the longer way. Tuning log: [first-hunt-tuning.md](first-hunt-tuning.md). One row per fight: [fight sheet](fight-sheet.md).
