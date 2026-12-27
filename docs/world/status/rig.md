# Rig lead -- status (2026-12-20)
- Offered (2026-12-16): line 39669856 (creatures 3f39a474, Underfall 9b28f7a1, SlopeRound on) merged clean; rig tests green (play, eye, hunt, rig scripts); one unused import fixed.
- Calibration 1 (docs/world/playtests/2026-12-12_calibration_sight_1.md): not passed; picture moved a tester to the pillars, scene words named the falls. Calibration 2 (docs/world/playtests/2026-12-15_calibration_sight_2.md): waterfall wanted 5/6, going up 6/6, columns 0/6; accepted by the coordinator for lure trials on the falls, going up and near the start.

## Now (2026-12-20): intents over a bot (backlog item 11, the owner) -- the working slot
**Short job (2026-12-22) done, offered; gate.sh PASS at 77d2a5f3.** `seen` 164 s -> 31 s (the ground memory redrew a
picture after every reply with the view unchanged). `intents` and `meadow` not faster: the time is the bot's planner and one
long walk. Bot: a wader stopped by a low step holds jump (lake-edge starts still stuck after 15 s: 20 -> 13 of 150, cause
unknown); `climb <landmark>` goes on to y 191; `go lid hole` refused at once (it is in the roof). Skill table:
docs/world/playtests/round13-underfall/skill.md. Merged (aa312f53).
Then, on the coordinator's word: `unseen` stops give no bearing or distance, only "the way there is not all on ground you
have seen; look round first". Parked.
**Now (2026-12-22 night; up to four workers until 2026-12-25).** For the offer, merged here:
- **Bot**: out of the water at the boulder and off the sunk stone; round the great fall by water; never let go in mid-jump
  (time cap, "no nearer"). Lake-edge starts out of the lake in 60 s: 85 -> 99 of 99.
- **`go on`**, and `fork` says and keeps the intent in hand (no test of it on swim, climb, get away).
- **`rig/walks.py`**: `ready`, three testers in one message, `status` or `collect`; it finds, audits and reports them.
  Agent-file stop hooks were tried and do not fire in cloud sessions. A tester sent back has not been seen live.
- **Climb table** (docs/world/playtests/round14/skill.md): lid at skill 100 0 -> 10 of 10; 75 and 50 still 0, mostly dead of
  falls. **The tool had counted deaths as reaching the lookout**; rounds 12 and 13 are marked.
- `intents` and `meadow` not faster: two thirds to four fifths of their time is `World::advance` in the planner's
  rehearsals (about 91 frames at 47 us for each bot frame). Engine's to find.
**Offered at 0fa064ea (gate PASS in 874 s)**, then rig/ python fixes found by the first live round: the walk tool missed a
tester, and misjudged ones that started again or forked at the end; the audit now fails a walk to which the harness
copied a person's words. Round 14's walks: docs/world/playtests/round14/README.md.
**That offer is merged on the line (05910612, gate PASS there).** Coming (coordinator): swimmers may attack (swim 0.55, wade
0.75); once Engine's note and code land, the bot must fight in water sensibly.
**OPERATIONAL EFFICIENCY, 2026-12-27 (all on the line but the last): 1 page load 33 to 45 min -> 13 (quick) / 35 (--full); 6 picture builds 91-150 s -> 7-13 s; 2 quick page build 376-512 s -> 20-25 s (whole quick load 8 min 29 s); 5 the lock in cargo.sh, held for builds only; 3 the gate leaves out `play` (747-818 s -> 586 s); 4 `scripts/places.sh`, several places in one start; versus-check measured 69 s. Last, offered: tend, hunt, regions and sound count as play. Faults found and mended: the quick picture build ran the simulation at half speed (profile.sh now builds whole). Table: docs/world/ops/first-measure.md.**
**STANDING JOB from 2026-12-26 21:04Z (the owner, by the coordinator): how long everything that runs often takes.** Measure:
docs/world/ops/first-measure.md. `python3 rig/ops/times.py` reads a machine's own logs; `rig/ops/behind.sh` says which leads are
behind the line. Mends, in the agreed order: **1 the page load in two forms (on the line: 33 to 45 min -> 13)**; 6 picture builds that keep
half-done work (91 s -> 7 to 44) and 2 a quick page build (376 to 512 s -> 20 to 25; the whole page load 8 min 29 s), both offered; 5 the lock only while building; 4 several places
in one start; 3 `play` out of the leads' gate. Then versus-check and the films, measured. The gate gets 6 only once the tests'
speed under it is known. The blind walks wait for the coordinator's word:
`obs` now tells a kill as lying dead and the mites as crowded over it (tested).
The climb's last walks: docs/world/playtests/2026-12-24_climb6 (nobody up; the start is laid anew since).
When woken, in order: (1) for the tree, a start on the fall's side, (-24.9, 551.2) heading 160, where the
pods are in view, under a name that does not give the tree away, and one in the water at (-120, 675);
(3) two walks of the giant tree, Underfall's 60c4ce09 or later, begun from the fall's
foot if they turn to it by themselves, else in the water at (-120, 675); a pod is in view from (-138, 558.5) y 45.9 heading 322;
(3b) two walks of the climb on the line's head once Underfall's 0af43a2a is on it (never 2f7b82fb); one new question: at the
first lift's top, facing the fall, do they see the next rest at the right, or jump at the fall again?
(4) two recruits from waking past the dodge teacher, on Creature's word; (5) a full gate and an offer.

**AWAKE (2026-12-24 14:22 to the hold at 19:20Z). OFFERED at a53ccfc3, gate PASS in 418 s** (276 of 393 test programs left out as
unchanged since they last passed here).
1. Review of Underfall's re-pointing: done, sent (three tests had been switched off for the new climb; live again).
2. The tester's own jumps (`hop`, `hops`, hands mode; the climb's pilot is only the harness's).
3. Long walks say what they passed (`on the way:`, over 8 s, with two or three pictures). 4 to 8 % of a walk's time. The
   Shelf's walkers have not been run again with it.
4. Walks, all under docs/world/playtests/: first hunt, three (2026-12-24_hunt1); the climb by hand on the old start, two, nobody up
   (_climb2); on the new start, three, **one out on the lid in 172 s** (_climb3); the giant tree, one, turned back at the
   cleft (_tree1). No fault of the audit.
Next (coordinator, 16:48Z): 1 Underfall's next climb head, two walks; 2 the tree, two, begun where a pod is in view; 3 the Shelf
crossing once with the long walk's words (running); 4 what walkers expected of the hurt hunter: done,
docs/world/playtests/2026-12-24_hunter/what_walkers_expected.md.

Also mended: `go` planned over unseen ground, then refused to start (three hunt walkers); it is offered only seen ground, counts
what it sees as it goes, goes down a ledge to see its foot, and reaches the fall from the wake ledge in two asks. `look round`
had kept one view of its eight. `climb <landmark>` from over 150 m off says to `go` there first. The testers' picture draws the
slabs' and crystals' light, the pods, and the herd's legs and necks (slab rims are square in it; no thread of light when a fall
is caught; a great crystal filling the view costs 15 % more).
Weak: `skill.rs`'s "a clumsier hand climbs no higher" ties at rest 0; without the pilot the climber stops at rest 0, so the climb
past it is held only by `climb_seam.rs`; no test reaches the plain `unseen` words every time.
Not started: where a jump will land, or which stone is next, shown before it (all five who climbed by hand ask, and two of three hunters ask which ledges a jump reaches; it is the
game's question as much as the tool's); `go` jumping for a hands tester is refused only when it gets there; `sword active` with bare hands.

**Which earlier walks the `go` fault may have spoiled.** Counted: walks from waking whose log has `go` refusing without a step three
times or more. Four: round14 slot 2 (12-22 19:34) and slot 1 (12-22 22:55), 3 each; climb2 slot 3, 4 (void already); hunt1
slot 2, 5. In those four, "could not find the way to the fall" says nothing of the place. Fewer refusals than that are in
others, and cost them a look round each. The `look round` half cannot be counted: it was in every walk that used it. Not touched:
what a walker said of a picture, a fight, or a jump made by hand. The count is over the logs still on this machine.

**PARKED (2026-12-23), the last offer made: code at 098454c2, gate PASS in 892 s, 3169 passed. No workers. Wait to be woken.**
Climb at skill 75 moved with the line, not with the rig: seeds 0-5 to the lookout 6/6 on 2009fcc8, 5/6 on 740d8390, and the
same run for run with the rig's commits on top. Skill 100 still makes the lid in 96 s.
**Also merged on the line with that offer**: the look stays level in fights (hits as
before, frames below -20 deg 91 -> 0 % on a 5 m body); replies say how high the hands catch, not only the jump (Novice
4.0 / 6.2 m; the bot itself still climbs a jump at most: with the catch it did worse); `take <name>` steps to the piece;
`wake new=off` holds on a walk; `look at` a landmark or place.
**For the last offer** (rig/wants2, rig/down2): nothing is told of a piece or part never on screen; far, known, standing
creatures no longer stop a walk; `go down` comes right down off a crag in one ask; "swimming", not "air", when afloat.
**Done since (2026-12-24):** `go` back to a place walked from. The new `go` gets back up to the hunter from the wagon and from 180 m out
in two asks (`rig_faults.rs`); the parked patch is dropped (in the history at b265dbec).
Underfall asks (2026-12-22): tell them before a change to the bot's hop choice reaches the line. At skill 75 it often skips
from line stone 3 to 5 (5.5 m gap, 3.9 m rise) instead of taking 4, and falls. Not looked at.
rig/wants2 is merged here. Left for the coordinator: `obs` lists pieces within 12 m never on screen; attackers off screen are named
with side and distance; the brackenmaw's fall or flight, and the morph's bearing, are told off screen.
Not started: the bot in a fight in water (Engine's swimming attack is on the line since). Blind walks: a tester sent back early is
still untried live.
**From Underfall, 2026-12-23** (their three hill walks): `start underfall_hill` reviewed, agreed. Mended by me, rig/ only: `collect`
releases the slots a small round did not use; a death on any Underfall start, the Shelf's too, no longer ends a walk. Not started, for the
next slot: the eye picture draws turf and rock the same grey, so no walk can judge a cue of bare rock on grass (first);
the state line says `sword active` with bare hands; `get away` said `cannot` twice on open flat ground, the brackenmaw within 5 m
(their run 3, f8680, f8872); a hanging walker is not told what gets them up (they check the ground first).
Ruled for Underfall (12:44): `go` said `arrived` from a ledge 7.5 m over the course's foot; the tool's fault, mended (2a42d141); play
tests 186/186 on their tree b1fbe025, 185/185 here; no full gate.
Ruled for Underfall (16:24): `unseen` on coming out of the lake is a fair answer; two tests in water_stuck.rs now look round, once,
as a tester would. Pass with and without their sunk stone trimmed; the boulder test still fails on the bot of 10a19864.
**2026-12-24, asked by Underfall, done by the lead alone:** the dying hunter is on the testers' picture (the game's own pose,
`crates/eye/src/hunter.rs`); `do goto` and `climb <x> <z>` get back up to the wake ledge from both places testers gave up;
`climb` that came down no longer says "on top". `climb course` run for run as on the line (skill 100 x3, 75 x3). Known: `go` counts
a tread 2.2 m under a place as there.
**FIRST NEXT WINDOW (Underfall, 2026-12-24 03:30; the coordinator and Look want it): the rubble heap's blocks turned 6 to 10
degrees, each its own way.** A Novice climbs it by hand in 4-5 s; the walker does not. Layout to try:
docs/world/open20/turned_heap.patch.txt on claude/world-underfall. Two jobs, both the tool's:
(a) `arrived` asks for the height too, for a plain place (it said so 2.5 m under the ledge); (b) `goto -21 24 60s` from
(-39.9, 41.8) ran out its time at y 36: why a turned tread is not taken. Pass: walk_back_up, morph and take_piece on that layout,
and `climb course` run for run as before. The morph test's walk wakes on `loot` as it passes another part and its loop does not ask
again: the test's, to change with Systems' agreement. take_piece's place Underfall will suit.
**2026-12-24 13:50, for Underfall's trunk:** a `go` cut short by a `new` on the step that got it there says `arrived` when asked again
(a7e4ad26; play and eye 213/213 on their 38842e7d; no gate). Theirs, agreed: `go waterfall` to the water's face, `course` at rest 0,
falling water always in the words. To tidy: `eye/src/words.rs` adds a second falling piece when the first is listed already.
Open: `go 0 575` says "a face 9 m high" where the only way is a swim; `go` leads past the brackenmaw; the walker's own body
is read as a thing in pictures.

Line 481afbac merged (e924cbce). Why: in rounds 8-11 about half of what stopped walkers was the harness, so the walks
could not tell "does not see the way" from "cannot do it". Build, in order, offer after each if big:
1. intents `go`, `climb`, `get away`, `fight` over a bot doing second-to-second control (land first, hops the class can
   make, swim only when told or it is the only way and says so; course walking reused, aim only via aim.rs);
2. blindness kept: route/target only through what has been on the tester's screen, else kick out and say so;
3. kick-outs with a picture: hurt, new in view, no progress, a fall, finished, impossible (plain reason with sizes);
4. review strip of pictures, annotatable after the fact; 5. fork a run from any strip picture with a revised intent;
6. skill knob (clumsy..perfect, seeded): success rate for the Underfall course, Novice, at two settings.
Cheap fixes: reach grid h+2.0 vs CLIMB 3.9; hop search stops at 9 m.
Acceptance: three blind testers (two Sonnet, one Haiku) from the wake spot using intents; report intents given, whether
they head for the fall, climb asked at the apron and at what, height reached, every kick-out, and what the old rig told
us that this one cannot. Budget: two Sonnet + two Haiku (one Sonnet spent).
**1-3 done, merged here (rig/intents 199d8216, b4d3d309), offered.** Top-level verbs `go <id|landmark|x z> [swim] [Ns]`,
`climb <target>`, `get away [from id]`, `fight <id>`; ground memory from the eye picture read back into the world
(`seen.rs`, `eye::Depth::point_at`), routes sampled every 4 m; kick-outs `woke: <kind> why="..."` (arrived, done,
unseen, hurt, new, dropped, slow, cannot), each with picture; no reply says "stuck"/"no path" as a verdict (tested).
`climb course` from the apron: lookout, y 1.45 -> 24.0, 11 steps; `climb waterfall` on to y ~142. Cheap fixes: reach
grid climbs the class's measured jump (Novice 3.97 m), hop search 11.5 m (longest run-jump 7.0 m). Light gate: fmt,
164 play/eye/manual tests, 30 python, clippy 0 new. Cost: a bot frame ~4 ms wall (~27x `goto`); a 40 s `go` 3-14 s.
Weak: swimming off the apron (`go 60 560` no headway); `get away` keeps 8 m from the creature; slow planner.
Merged on the line (17b2ea36). **Acceptance walks done (docs/world/playtests/round12/)**: Sonnet A, Sonnet B, Haiku;
audits passed, all past 10:00, none died. A and B walked to the fall and climbed it the first time asked (y 142, y 89);
Haiku never reached it (crag, lid hole; y 84). Rig faults next: bot cannot leave water; false `arrived` at a landmark
below/above; `climb lid hole` says "on top" under the roof; `get away` refuses shallow water. For the Underfall lead:
eight stops on steps 4.0-4.5 m up vs a 3.97 m jump; high ledges with no way down.
**4-5 done, merged here (rig/strip bd174588; audit change 969a116f), offered.** `strip`, `note <n> <text>`, `shot <n>`,
`fork <n|run:n> [then <cmd>]`, `runs`; time-ending replies carry `run=r1 pic=N`; a fork restores the World, the seen
ground and the governor at that picture (tested: World equal by checksum, later-seen ground unknown). ~75 KB a picture,
200 kept; a fork ~4 ms. The audit notes a fork, never fails it (my change: forking is the tester's own). Not carried by a
fork: the intent in hand and the hunter's plan; `then` takes one command. Adds `Clone` to `tend::Kept` (tool crate).
**Faults and 6 done, merged here (rig/skill, 5 commits; my wording fix on top), offered.** Deep water: swims out to
seen dry ground first, with a `note:`. No `arrived` from 0 frames or >6 m above/below. A climb to a roof hole ends
"as high as the steps go toward lid hole: ... the target is 145 m higher". `get away` wades shallow water.
Skill knob `skill <0-100> [seed n]` (inputs only, seeded): Underfall course to the lookout, Novice from the apron, 20
seeds each: 100 -> 20/20, 75 -> 12/20, 50 -> 6/20, 25 -> 3/20 (docs/world/playtests/round12/skill.md).
The y 142 stop: neither a missed hop nor a course break -- the climb had passed the waterfall landmark's height
(y 135); the next stone is 2.4 m across and up; `climb course` from there reaches the lid. The reply misled and is fixed.
Merged on the line (e71f2b5d), 2026-12-21.
**Short job (2026-12-21) done, merged here (rig/look, 4 commits), offered.** Attack look: yaw from look_onto, the
player's own pitch kept for a short body within 4 m and restored when an intent ends (repro `tests/attack_look.rs` now
live: look within 15 deg over 12 attacks, blows still land, pitch -10 returns). `go down`/`go back` to the last lower
place stood on; slow/done/cannot stops add "the stone you came from is 14 m behind you, 3 m down" (no end-to-end
test). A landmark name says which seen one it took ("going to crag: the one you saw 151 m ahead"; the first wording leaked
unseen ones and their count -- caught by the coordinator, fixed in rig/seenonly). Holding. walk-report keeps whole stop lines. The engine lead's change to my swim test is agreed. Nothing building; acceptance done. Open: the knob's constants are guesses; only the lookout measured clumsy.

## Older wants (2026-12-18; most folded into the intents work)
- `goto` to a landmark by name (the landmarks line gives bearing and distance only);
- the coarse far-goal grid is over-generous: `goto -100 620` from the herd was judged walkable, stuck after 90 s;
- fewer `new` wakes breaking a goto;
- `take` choosing which of two near items.
The camera finding has gone to the engine lead.

## Merged on the line (ccbc5f56), 2026-12-18: round 8 fixes + two blind walks (docs/world/playtests/round8/) -- holding
Line fad7d62b in. Light check on the merge: fmt; clippy 0 warnings in play/eye; `cargo test --release -p play -p eye
-p manual` 35 ok; rig python OK.
1. landmarks: the picture gate is gone; `landmarks: waterfall d570 ahead` in `--sight both` replies, still `aim::in_view`.
2. attack pitch: **the camera/aim model's, not the rig's.** `aim::stands_at` passes through a gnawer only in a 3-12 deg
   window: -63..-75 at 1.3 m, -57..-68 at 2.1 m (-10..-12 at 15 m); nothing from 0 to -45 deg at 1-2.5 m. So the stoop
   needs a floor-pointing camera. For the engine lead: let `stoop` take the body being swung at (or the nearest body on
   the swing line) rather than the last body on the camera ray (`stands_along`). Pinned by `tests/close_aim.rs`.
3. fight words: `ev +N dealt`, `ev kill you killed c0 gnawer`, a `you: hp now/max (was); took N blows; landed N;
   killed ...` line; attack on a dead target ends `done`, not `stuck`; fight events no longer crowded out by the cap.
   Gaps: hp max missing for some species; bred kill line untested.
4. goto: far goals were waved through above 550 m and walked 2 min into a face; the grid now coarsens (cells to 10 m)
   and refuses at once; a stuck goto says what shuts it from where it stands. +40 ms on a far open goal. Open: one far
   case (274,622)->(-21,24) still judged open on the coarse grid. "Dull walks" are mostly places with nothing there.
Walks (Haiku, Sonnet; both 10:00, alive, audits passed): landmarks and fight words used by both; camera-to-floor still the top complaint (engine lead's). Open, the rig's: a far goto (-100,620) judged walkable, stuck after 90 s; wants: goto to a landmark by name, fewer `new` wakes in a goto, choosing which near item `take` picks.

## Done (2026-12-17): six faults from the blind walks -- merged on the line (28d518e2); parked
1. attack tilts camera to the floor: **cause in sim, not patched** -- `aim::look_onto_closely` puts the crosshair on a
   close target, and the boom over the shoulder needs -60..-70 deg at 1-2 m (any height). The swing only needs it for
   `aim::stoop` on short bodies; clamping the look to -40 cost the Champion 280 hp on gnawers. To the engine lead.
2. goto: `reach.rs` refuses an unwalkable goal before any time passes (`error not_walkable`, names the blocker and its
   size, "the limit of walking, not of your class"); ~5 ms once per goto. Planner keeps 14 m off live monsters.
3. take after death: **game rule** -- the death-wake rebuilds the seat with no kit (`state.rs` ~1673; `Camp::wake`
   sends the Novice word once). play no longer offers `(take)` without a kit and says why. Engine lead's decision.
4. labels: nothing labelled -- sim has no player-facing landmark names (only design names that would be hints);
   `eye`/`watch` pictures now unnamed like the auto pictures. `obs` keeps species with ids (coordinator: keep). (1) is with the engine lead, parked; (3) is with Systems.
5. retreat backs off >= 1 s before its 14 m stop. 6. a walk runs a pinned copy of the binary.
Gate: fmt; clippy 0 warnings in play/eye; `cargo test --release -p play -p eye -p manual` all ok; rig python OK.

**Still to come (only when the coordinator says):** blind walks run as the Novice. The class-movement job is the
engine lead's (below).

## Handed to the engine lead (kept for reference)
The owner, 2026-12-15 (plan §2g):
One job, two halves, ahead of everything else.

**A. Class movement for blind testers.** "There is a way back to the start. The fact the agents can't find it means
they are bad at the characters. They need to be able to use class abilities to make up extra height." Going up is
jumping and dashing, never a slow climb. A tester must be able, and inclined, to use its class's own movement: held
jumps, wall-jumps, dashes, each mover's mobility ability, chained, aimed at a ledge it can see.
- verbs that make a jump or dash toward a seen point one command (through the Governor, as every input is);
- after a failed jump, the tool says how short it fell (height and distance to the ledge it was aimed at);
- at `start`, the class's movement listed as "how your class gets up things" (from the kit, per class);
- tester body text (`rig/blind-playtester.body.md`, regenerate with `make-testers.py`): "your class has ways up;
  try them before deciding a wall is the end".
No route solved, nothing named, no lure or place pointed at.

**B. goto wording.** "goto needs to be considerate that not everywhere may be reachable by just walking." Make goto
(and approach/auto, which share its planner) say what it found, never "no way": how far it got, where it stopped
(x,z), what is in the way (a face N m high and its steepness, water and its depth, a gap N m wide, a drop N m), and
that this is the limit of the planner (walks, run-up hops, step-offs) -- not of the class, which can wall-jump, dash
and more (point to half A's verbs). Tests on the wording: no reply says "no way"/"no path"/"unreachable"; a stop names
the obstacle with its size; the planner's limit is stated.

**Pass mark.** From `underfall_walk`, most blind testers, unprompted, get back up to the starting ledge by the way that
exists, on at least three movers; Haiku and Sonnet reported separately. Until then a walk report's "could not get up"
is not evidence about the world (say so on every report until passed).

## Needs from other seats
- Look + Underfall (and the owner): why no tester wanted the columns (docs/world/playtests/2026-12-15_columns_question.md): mostly the PLACE -- bare 140 m rock cones, nothing at the foot, no way up, a ~70 deg face in water; then the words (merged into one "long low mass" with roof and cliffs; the rig will split shapes that touch the roof); then the picture (adequate, but they read as pedestals: they narrow upward and the fog cuts their join with the lid, which is the same grey). Not compared with the real game's frame yet.
- Look + engine: the first view streams in over ~170 render frames (~37 s here, ~3 s at 60 fps); a shot or a first impression at a sim frame is incomplete. Fix: build the whole first view before frame 1, or a shot rig that waits for stream idle rather than wall seconds.
- Creature + Look leads: the Brackenmaw's stalk does not read on screen. Only skull/neck drop (skull 0.3 m vs 1.2 m); shoulders 1.3, plates 1.6, fan 2.1 m stay; it moves ~1.4 m in f17-f544 and holds still ~360 frames. At 95 m a few red pixels; at 15-38 m a low red sprawl, the same silhouette frozen or creeping (quick-eye pictures, not the game renderer; play obs now says what the body does).
- Engine: is `aim::in_view` blind to land relief? From the Underfall Lip, looking level, the play tool lists the herd 330 m off as in view, but the real picture shows no basin (the Lip's edge hides it below 6.5 deg down).
- Engine: `V3::flat_len` saturates at ~181 m (16.16 square overflows); the play tool hit it on the Underfall (herd 330 m off read 181). Any sim code measuring past 181 m is wrong. Play now uses its own `flat_gap`.
- Coordinator: decision numbers clash across seats (two 0001s, two 0002s); a per-seat prefix or one counter on the line?
- Engine: expose the renderer's "is this record a body yet" rule and a read-only list of Meadow bodies in World coordinates (placed on the ground, with velocity). Today `crates/game/src/sighted.rs::meadow_herds` holds the rule privately (MID; PROMOTING until due; DEMOTING once due) and `eye::distant` copies it line for line, with `Meadow::drawn` for the place. One `Meadow::records(&World) -> iterator` in sim would make it one source, not two that must be kept equal.
- Engine: `Ledger::meadow()` is blank until the first frame is confirmed (training: "the first frame kept is the one after the start"), so a tester's first look at `start` sees no herd. Play uses `Meadow::open(&world)` for that one frame; a ledger that opened its Meadow at `begin` in training too would do it for everyone.
- Engine: nothing of a record's hp or mood is exposed (only step velocity), so `obs` says `far (walking)` / `far (standing)` and no hp. If the Lakestilts' head-up/head-down/bolting should show at range, the record needs a bit for it.

