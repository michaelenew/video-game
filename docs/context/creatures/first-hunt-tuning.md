# First hunt: the fights lead's tuning log (2027-01-02)

> **Read this first (owner ruling, 2027-01-02, `docs/context/intent/first-hour-length.md`): "I don't like this idea of a 'turned hit'... You're never disallowed from doing damage, but you don't because the consequences of getting hit back are much worse."** What this page describes as the guard (18%), the opening cap (20%), the turned-blow spark, the cover-up pose and the Recruit-only worth (300%) was built and measured, and then REMOVED on that ruling (commit after 1729698). The sections below keep what was tried and why it went. **What stands now:** recovery x3 on the heavy moves, the step back (breath 60), the floor discs for every heavy move, the head-on charge warning, the opening bonus (a blow in its recovery is worth 150%), a modest frill mitigation outside it (85%), the animal turns 1.4 times as fast, stalks a noticed fighter and does not walk home from one within 16 m, health 0.46 of the teacher's (0.3 was the first figure), sized for the ARMED RECRUIT ALONE.


Back to [the first hunt](first-hunt.md). Knobs added, both **off** (0) so no
behaviour has moved yet: `FirstQuickAfter` holds the bite and back kick until
the animal has lost that share of its health; `FirstBreath` adds frames after
each close move (not the charge). Try without committing:
`bredfight --kind 65 --by normal --class champion --set FirstBreath=60,FirstQuickAfter=16384`.

Measured (8 seeds, 5 classes x beginner/normal/expert): the quick-move hold
alone changes little, the beginner still dies in about 20 s. Breath 120 cuts HP
lost (Champion normal 924 to 631, Blood 783 to 337) and wins rise, but guarded
time goes up to 72-76%, so the breath has to be a visible step away, not a pause.
The beginner pilot never leaves reach; it is a policy, not a person.

## Rule 1 built (commit after this note): the breath is a step back

`FirstBreath` = 60 frames and `FirstBreathOut` = 4 m are live. After any close
move (not the Charge or the Shake) the animal walks straight away from the
fighter, head up, until 4 m off, and only then chooses its next move
(`Brain::wish`, no new saved state: it reads the rest it already keeps).
`FirstQuickAfter` stays 0 (measured null). `bredfight` now counts "guarded"
only within 6 m of the fighter, so a step back is not a guard.
Tables (8 seeds, breath 60): beginner pilot still 0/8 for four classes (Dual 4/7)
but lives 36-58 s, not 20 s; normal wins 6/8 Champion, 8/8 the rest; expert
35-40 s Champion/Reaver/Blood, 9 s Elementalist, 15 s Dual. Guarded 55-60%.
Still short: the Elementalist wins in 9-12 s (rule 3, the opening cap); the
longest stretch with nothing to answer is 9-17 s for a fighter who is slow to
follow the step back (target 6 s): watch this when the cap is built.

**Correction (same day):** commit da87fcf said the breath was live, but the bake
re-ordered `tuned.rs` and FirstBreath stayed 0 there; those tables were made
with `--set`. FirstBreath 60 is committed from the next commit on.

## Rule 3 built: an opening costs at most 10% of its health

`FirstOpeningCap` = 0.10. One opening (the recovery of its own move) cannot take
more than that from it: a blow that would is cut to what is left, and the frill
snaps up for the rest (`world::spent_cue` / `opening_room`, the allowance read
off the baseline the brain already keeps; no new saved bytes). Blows after that
take the braced share (30%). Tables, 8 seeds, breath 60 + cap 10%:
Elementalist normal 12 s to 40 s, expert 9 s to 29 s (6 openings); Dual expert
15 s to 31 s; Champion normal 6/8 to 7/8 in 62 s; Blood normal 8/8 in 38 s.
Tried and rejected: cap 20% (Elementalist 13-15 s, too loose); also cutting the
guard and brace shares (melee classes then lose, Champion normal 0/8).
The tests that read a blow in full in a recovery or rouse on one now take the cap
off while they run (`with_cap` in `crates/sim/tests/first_hunt.rs`).

## The curve: opening length against what a class takes from it (commit after 8e89fe7, run with `--set`, cap off, guard 55%, expert pilot, 8 seeds)

Knobs added, neutral: `FirstRecoveryScale` (all recoveries but the Shake, Bite, Back kick; 1.0), `FirstGuardCap` (0, off).
`bredfight` prints "damage taken while open".

| recovery x | Champion | Reaver | Blood | Elementalist | Dual |
| --- | --- | --- | --- | --- | --- |
| 1 | 19 HP, 5% | 24, 6% | 20, 5% | 102, 27% | 69, 18% |
| 1.5 | 26 | 30 | 32 | 122 | 142 |
| 2 | 34, 9% | 39, 10% | 43, 11% | 188, 50% | 181, 48% |
| 3 | 52, 14% | 61, 16% | 64, 17% | 379, 100% | 184, 49% |

Melee rises about linearly and reaches 14-17% of its health at x3 (about 3.5 s on the
heavy moves); the casters take it all in one or two openings from x2. All three rules
together (x3, guard and brace 18%, cap 20%): every class wins 8/8 with 5-8 openings
(melee) or 3 (casters) of 12-23% each, in 21-41 s; the beginner pilot wins 0/7
Champion, 2/8 Dual. The guard cap (3% or 1.5% a turned blow) changed nothing: what the
casters deal outside openings is not the guard path.

## Baked at 8dfc57f, and the chain (tried, off)

8dfc57f bakes recovery x3 (Charge, Stomp, RearSlam, tail sweep), guard and brace
18%, cap 20%, breath 60 (not after the Shake or Charge). Full sim suite 2898 green.
Table on it, 8 seeds, win time: normal Champion 41 s, Reaver 28, Blood 32,
Elementalist 26, Dual 27 (all 8/8); expert 31/29/30/21/23; beginner pilot wins
0-2 of 8 and dies at 54-85 s. `first_job.rs`'s "a class is 1.6-2.5x an armed Recruit"
became 1.6-5x: with an 18% guard an armed Recruit deals 19-22 HP in 10 s.

`FirstChainBelow` (0 = off, as committed): once at or below that share of its health
the animal chains Stomp then tail sweep and Charge then rear slam, the first leaving no
recovery (`world::chains`, `Actor::cut`, `Brain::chain` kept in the top bit of the saved
rest: no new bytes). Tried at 0.5, 0.7 and 0.95: it does NOT lengthen the fight
(Champion 41-42 s, Reaver 28 s, Elementalist 26 to 33 s), and the Elementalist's
longest dead stretch rises to 10-12 s. The cycle is not the limit; the bot hits in
any opening. REMOVED (2027-01-02, on the coordinator's order; the code is in edc8631 if ever wanted: `git show edc8631`). Do not build it again: the opening count, not the cycle, sets the length.


## The armed Recruit alone, on 8dfc57f/edc8631 (for the owner's open question)

`bredfight --kind 65 --by <skill> --novice --repeats 8 --limit 21600` (spear, no class):
beginner 0/8 (dies at 81 s), normal 0/8 (dies at 146 s, 22 openings used), expert 8/8 in
250 s with 40 openings, 362 HP lost. So as tuned the animal is not a Recruit's fight: it is
a class's fight, as the owner said. Not yet tabled: the Recruit with two class hunters
beside them (the harness seats one scripted fighter; a second plan is owed).

## Pictures at 8dfc57f, from the fighter's own camera (2027-01-02)

In `docs/world/first-hour/first-hunt/fights-lead/` (README there has the commands; a scripted pilot's tape replayed in the game, nothing composited; the build took 5 min). My reading, at full size:
warning: the violet lane reads, but from the pilot's usual distance the animal is a small figure and the head drop is not visible (01); the rear slam rearing (02b) and stomp lift read well.
turned vs full blow (03 vs 04): told apart by the ANIMAL's posture (head high, frill up and tall, against head low, frill down), not by the hit mark, which is a thin arc in one and a bigger ring in the other: the glance itself still has no sign of its own.
opening (05): head and frill lowered, reads. step back (08): it walks away head up, frill up, reads.
cap snap (07b): NOT readable; the frill change across the three frames is a small lean and the Elementalist's own body ghost and pillar sit on it. A snap a fresh player can see needs a bigger drawn change.

## Cold review of the film (a reader who had seen nothing), and two drawn changes

The cold reviewer, given 18 frames of the Champion film at 8dfc57f: could not tell any warning before the tail sweep ("none"), could not tell who was hit or how much ("the health bar looks full in every picture"), found the camera swings (a top-down frame) and the player's and animal's overlap hard to follow. The one thing it read as a hit was an orange disc. So: the tail sweep's warning and the damage feedback are the next readability problems, not yet worked.
Built after the review (commit following 0ecea61), off the coordinator's order: (1) a turned blow now has a spark of its own (`hitfx.rs`: three short white-gold lines fanned off the point struck, no ring; it used to be a small version of the ordinary hit); the sound was already shorter and harder. (2) the opening's closing by the cap is now a pose: `world::capped` and `contact::cover` lift the neck, head and horns and raise the frill for the rest of the recovery.

## The two drawn changes, seen (f495e6a, from the fighter's camera)

Files `10_spark_crops_1697-1700.png`, `11_full_crops_1791-1794.png`, `12_cover_champion_3panel_*.png`, `13_cover_elementalist_3panel_*.png` in `docs/world/first-hour/first-hunt/fights-lead/`. My reading: the turned blow's spark reads as a separate thing from the full blow (a big orange slash and blue ring), but it was thin and pale at full frame: thickened and made gold after (`hitfx.rs`, not re-pictured). The cap's cover-up reads in both the Elementalist's RearSlam (frames 1893 to 1894: head up, frill upright and larger, and it stays so) and the Champion's Charge (1499 to 1500; the camera shifts, so part of it is perspective). The Champion's other openings end by themselves, never by the cap: only the Charge's long recovery can reach 20% for a melee class.

## Two warnings that had to carry (from the cold review), built, not yet seen

`strike.rs`, first quarry only: the Charge's warning now also crouches the whole body (lift -1/7 of the root) and lifts the forepaw higher (1/4, was 1/10), so the silhouette changes at 19 m; the TailSweep's warning cocks the tail out further (yaw 1/12, was 1/24, a bigger value failed `bred_contact`'s one-frame snap test) and a little up, so a hunter standing at its hind quarters sees it. Still owed: the paw pawing twice and a dust puff (no existing footfall effect found to reuse).

## At 78c0706: warnings and the faded fighter (pictures in `fights-lead/steady/`)

- Tail sweep warning from beside the hip: readable (the tail lifts and curls out and up toward the fighter before it sweeps low); no before/after at this commit, so how much is the new cock-out is not measured.
- Charge warning at 12-19 m: NOT readable. The camera is head-on, the body hides behind the frill, and the crouch and the paw do not show from the front. The fight is fought head-on (it runs down the lane at you), so the warning has to read head-on: the lane mark does, the animal does not. Proposed, not built: a head-on change (the frill tips forward and the forelegs spread, the forepaw lifted where it shows under the frill) and a dust puff at the paw.
- Spark: pale cream at full frame, not gold. Darkened to a saturated gold (`hitfx.rs`, not re-pictured).
- **The faded fighter is the floor markers.** `OnTop` in `crates/game/src/beast.rs` (about line 788) draws every floor marker with no depth test, "faint and see-through, so passing over a body or a leg tints it rather than hiding it". A fighter standing in the charge's violet lane, or under the Elementalist's own orange pillar, is veiled in that colour. Not the animal's body (the owner's 2026-12-28 ruling is kept) and not the Great Wood's window. Left as it is; a veil over the player's own legs is the wrong way round if it matters.
- The steadier film (`film_steady.mp4`, look turn capped at 150 units a tick, untracked `steady_exchange.rs` in the scratchpad) shows the tail warning, the fighter hit for 136 with the bar dropping, an opening with several blows, a step back, then a Shake and a Stomp warning; no Charge.

## The hunt is fought as the Recruit (owner, 2027-01-02: `docs/context/intent/first-hour-length.md`)

Knob `FirstRecruitWorth` (percent; 300 baked): what the first quarry takes of a Recruit's blow, so the class numbers stay where they were and only the Recruit's fight moves (`state/bred.rs::strike_bred`). The tests comparing a Recruit with a class on this body take it off while they run (`with_ordinary_recruit` in `first_job.rs`).
Armed Recruit alone, 8 seeds, recruit worth 100 / 300 / 400 (win count; mean win time; openings used): normal 1/8 (260 s; 28) / 8/8 (68 s; 12, 552 HP lost) / 8/8 (47 s; 9); expert 8/8 (243 s; 40) / 8/8 (68 s; 12, 124 HP lost) / 8/8 (50 s); easy pilot 0/8 / 2/8 (104 s) / 6/8 (70 s); beginner pilot 0/8 throughout (dies at 75-78 s; never leaves reach). At 300 a class (normal, 26-43 s) still kills it faster than a Recruit (68 s), about 1.6x. Health instead of worth was tried (0.25 and 0.15 of the teacher's): it helps the Recruit but makes the Elementalist kill it in one opening (12 s). Caveat: the scripted Recruit lands about one thrust (10 HP at worth 100) per opening, where a person has a 3.5 s recovery and could land many; the bot is timid, so a human Recruit likely does better than these rows. The Recruit with two class hunters beside them: not tabled, needs a second scripted seat in `bredfight`.

## Floor marks for every heavy move, and a head-on charge (built, not yet seen)

Audit of which moves of this animal paint the floor before they land (`breed/stone.rs`, drawn by `game/src/spoor.rs`): only the Charge had a mark (the lane, violet then red). The Stomp, Rear slam, Tail sweep and Back kick had none; the Bite has none (it is a reach of the jaw) and the Shake and Spike spray are unmarked. Now `stone::blow_cue` gives the four heavy ones a disc where they land (at the front for the stamp and slam, behind for the tail and kick, radius the move's reach), violet filling through the windup and red while out: one language with the lane. The dry scrape asked for at the start of the tail's windup already exists: `Motion::Whip` gather in `sound/src/cue.rs` plays through every windup, so no sound was added.
The Charge's warning head-on: the chest swells (`swell` 1/5) and the head is thrust out (`neck_reach` 1/4) on top of the crouch and the higher paw.


## The ruling applied: the first no-guard tables (baked values, 8 seeds)

Guard and brace 85% (was 18%), no cap, no cover-up, no glance, opening bonus 150%, recovery x3, breath 60, health 0.3 of the teacher's (`FirstHuntHealth` 19661), no Recruit worth. The design test "a class roughly doubles an armed Recruit" (`first_job.rs`) holds on this body again, with its original bounds and no knob taken off (Recruit 143, Champion 333, Reaver 310, Elementalist 282, Blood 351, Dual 300 in 600 frames).
Armed Recruit alone (win count; mean win time; HP taken of 1000): beginner pilot 0/8 (dies at 71 s; never leaves reach), easy 1/8 (147 s), normal 8/8 (96 s, 598 HP), expert 8/8 (99 s, 156 HP); 16-18 openings used. Classes ("after advancement"): normal Champion 16 s, Reaver 9, Blood 14, Elementalist 6, Dual 11; expert 12 / 12 / 11 / 5 / 8 (8/8 each): a class now ends it in 5-16 s, the reward.
Sweeps made on the way (Recruit normal win time; easy wins): bonus 150, health 0.4: 127 s, 0/8; bonus 150, health 0.3: 96 s, 1/8; bonus 200, health 0.3: 70 s, 4/8.
**Caveat: the scripted Recruit pilots are timid** (expert: 304 swings for 81 blows landed in 170 s at the old health): a person uses a whole 3.5 s recovery, so a person is probably faster than these rows.

## Markers veiling the player: cause and mend (applied)

`fade_own_body` (main.rs ~4638) dims the player's fighter when it obstructs a warning (`inside.threat.dim()`), which switches its skin to `AlphaMode::Blend`; the blended pass writes no depth, so the charge's lane (blended, depth-tested against the floor only) sorted after the fighter was drawn over their legs. Mend: `Shaded::specialize` sets `depth_write_enabled` (`crates/game/src/still.rs`, 19 lines). Before/after: `fights-lead/veil/`. NOT fixed: the fighter is still dimmed by design where it stands between the camera and a warning (olive rather than purple), and the orange `OnTop` disc (`beast.rs`, depth test Always) still draws over an opaque body: a fix needs a stencil or a per-marker rule, a larger change.

## The floor discs and the head-on charge, seen (d485912; `fights-lead/discs/`)

The discs show for the Stomp (under and just ahead of the forepaws, violet then red, the blow lands inside), the Back kick (a small wedge behind the hind feet), the Tail sweep (a thin oval under the tail and hip: foreshortened to a sliver from the low camera, and I cannot confirm the whole swept arc lies inside it) and the Rear slam (an ellipse ahead of the reared animal, but off-centre: it extends well to one side of the forepaws). Same violet and red as the charge's lane. Not checked: that the disc fills as the windup gathers, and flicker (frames sampled every 3-4). Grass blades poke through them, and the fighter is drawn in front of the disc on the tail and slam. Owed: centre the slam's disc, and widen the tail's so the arc reads.
The head-on charge: the last frame of the warning (11.8 m) has the frill a little wider and the legs set wider than the first (18.8 m), but the animal is also nearer, so I cannot say the chest swell and thrust head read as a silhouette change by themselves. Honest verdict: not shown. The lane remains what reads.

## After the gate's first run (4fb293f): what followed

- The gate found two tests pinned to the removed design: `view/tests/first_hunt_spent.rs` (the glancing-cut test is deleted with the feature; the opening test now expects the window's bonus) and `play/tests/fight_words.rs` (the head-on charge lands one frame earlier, 1278, so its script starts at 1277).
- **The fighter is no longer dimmed for a warning behind them** (coordinator, 2027-01-02): `fade_own_body` and the weapon's alpha now use only `inside.hidden` (the eye close to the body). The depth mend stays. The orange always-on-top disc over an opaque body is OWED (needs a stencil; the depth buffer cannot tell the fighter from a platform).
- **What the 85% shows, without a spark or a number:** a blow's hit effect is drawn at a weight that follows the damage dealt (`hitfx.rs`, `weight`), so a blow in its recovery (150) is 1.8 times a blow on the frill (85), and the animal's head is down and its frill low in the recovery. Nothing else differs; if more is wanted the smallest addition is a bigger flinch in the recovery.
- **The pilot:** the Recruit pilot is not timid: the plan pilot (sees everything, no lapses) wins in 95 s, the expert script in 99 s, both with about 190 swings of which about 100 are thrown while its frill is down (half the fight, 50 s) and only about 14 land in that time (0.5 a recovery): standing still, the Recruit lands 1.7 thrusts a second on the same animal (`first_job.rs`, 143 in 600 frames), so the scripts lose their time to dodging and to walking back in, and a person who stays in reach in a recovery may well be faster. Real thrusts per recovery need a person or a blind tester on the Recruit (`tell exchange`, the Evidence lead).
- Slam and tail discs: now DERIVED FROM THE HIT TEST (`world::blow_area`): the flat circle round every sphere the move's hit is made of (`blow_out`, the spheres `reaches` tests a fighter against) over its live frames, widened by a fighter's body. `bred_contact.rs::the_floor_disc_of_each_heavy_move_is_the_ground_its_blow_can_reach` holds it for the Stomp, Rear slam, Tail sweep and Back kick: nobody outside the disc is struck, and somebody inside is. How tight: Stomp and Rear slam 236 of 236 and 234 of 234 cells inside are struck (exact); Back kick 93 of 119; Tail sweep 309 of 652 (its region is an arc, the disc its bounding circle). Not yet pictured.

## Pictures at f559718 (`fights-lead/final/`): the veil is gone; the 85% is not visible

- **The fighter in the charge lane, dim removed and depth mend in: SOLID** in all five frames (1215-1275), natural colours, no purple and no see-through; the lane is still visible round the feet. (`a_crops_1245_1260.jpg`.)
- **The discs** read: Stomp (round, under the forefoot, violet then red, the blow lands inside), Back kick, Rear slam (now centred on the line it is aimed along, with the fighter inside), and the Tail sweep, now a wide fan (the double-radius version; the wedge of a3297e6 is not pictured yet), no longer a sliver. They do not visibly FILL as the windup gathers: about equally opaque from the start.
- **A blow outside its recovery against one inside it: NOT visibly different.** Both draw a grey ring and an orange slash of about the same size (170-200 px against 150-185 px; the camera was nearer for the first). So the 85% against 150% is carried by the health bar and the animal's lowered head and frill, and by nothing in the hit effect: no mark was built for it (the coordinator: show, do not build). If the bar is judged too small a carrier, the smallest addition is a bigger flinch in the recovery.
- The steady film (`film_steady.mp4`, 8.7 s): the charge warning and lane, the charge hit (1000 to 650), blows through the recovery, then the Shake and the Stomp with its disc; no deliberate step back or dodge; the camera pitches to near top-down in the charge.


## Shorter windows (coordinator, 2027-01-02: the sheet says the windows were wrong)

`FirstRecoveryScale` 3.0 to 1.2 (Charge 118 f, Rear slam 105, Tail sweep 69, Stomp 64, Spike spray 79; the Bite and Back kick 34) so that 2 to 4 thrusts fit a window, most after the Charge; `FirstHuntHealth` 0.3 to 0.46 of the teacher's (433 HP, about 29 thrusts at 150%). The Combat lead's fall margins: a floored fighter who answers well needs about 22-55 frames to act plus 30 to walk back: the Stomp's 64 leaves about 6 frames, the Rear slam 29, the Charge 34 or more. Scripted Recruits (8 seeds): normal 0/8 (dies at 132 s), expert 8/8 in 217 s, the plan pilot 8/8 in 230 s taking no damage; classes 7-39 s (normal Champion 39 s, Reaver 18, Blood 25, Elementalist 17, Dual 15). The step back: it starts when the recovery ends, and only when the fighter is within 4 m of it (`FirstBreathOut`), so after a Stomp it comes 28 to 84 frames later when the fighter is slow to close in, and after a Charge it never does (the animal has run 12 m clear of the fighter by then): by the rule, not by accident. See the [fight sheet](fight-sheet.md).

## A fighter who hangs back, and the spear's wear (2027-01-02, coordinator's asks)

`bredfight --novice --stand D` walks to a fixed spot D metres off the animal and stands there, never dodging or swinging (`BredPlan::hold`). Findings (armed Recruit, 120 s cap; the animal "sees only what moves": a fighter who holds still is noticed only within `FirstNoticeLengths` of its own lengths, which was 2): at about 5, 8, 12 and 16 m it attacked (11-19 moves) and killed the standing fighter in 70-117 s, but with stretches of nothing to answer of 12-25 s: after a move, or once the fighter had been hit and lay still, it lost sight of them and WALKED HOME (act Go back to its mark, 25 m, ~20 s) before noticing again; at 24 m it never engages (75 s of nothing: outside the 16 m of its charge, and the fighter is still). Change made: `FirstNoticeLengths` 2 to 10 (about 33 m): a fighter who stops in a fight is not forgotten; stretches for the standing fighter fall to 10-15 s, and the plan Recruit wins in 48 s (was 64 s), expert 69 s, normal 6/8 in 79 s. Not fixed: a fighter still and beyond 16 m draws nothing (the animal lies in wait); a stalking move (walk to within the charge's 16 m, then Charge) is the smallest fix if wanted. A still fighter hiding in the grass at 20 m is no longer invisible (the only stealth the old value gave).
**SUPERSEDED 2027-01-02 (owner: "No breaking weapons, ever."): a weapon no longer breaks; `SalvageSpearBlows`/`SalvageMaulBlows`, `Broke::Weapon`, `Note::Cracked` and the prose rig's blows-left are gone (armour still wears). What follows is history: the spear wore and nothing showed it.** `Carry::landed_blow` counts landed blows and breaks the weapon at `SalvageSpearBlows` (45) or `SalvageMaulBlows` (26); the only consumer of the count is the prose rig (`kit.left()`), and the 'cracked' and 'splinters' notes (`camp_note`, `main.rs`) are written and never drawn. What the player sees: nothing, until the spear is simply gone from the hand, leaving bare hands (5 a blow, 1.9 m; 433 HP would take about 58 thrusts in windows). The scripted crossing fights land 5 to 11 blows each (about 41 of the 45 over the whole road), so the spear may reach the hunt nearly spent: whether the kit's count carries to Harrowgate (`kept_through_death` keeps it) is not checked. Smallest showing, proposed not built: from two thirds of the count the spear is drawn cracked (a dark split in the shaft), a dry crack as each further blow lands, a snap and a drop when it breaks; and a replacement at camp (a rack), since bare hands make the hunt unwinnable in practice.

## The stalk, the turn, and what a still fighter meets (2027-01-02, the coordinator's 06:44 order; run on the baked values, 8 seeds, armed Recruit)

**Built.** (1) The long notice is scoped to a fight that has begun: `FirstNoticeLengths` back to 2 (a still hunter can creep up), and `FirstFightNotice` 10 lengths once the animal is roused or chasing (`Brain::notice`). (2) The stalk: a noticed fighter beyond `FirstChargeFrom` (16 m) is walked toward, then charged (`Brain::fight`). (3) A first-hunt animal on its give-up cool-down no longer walks home while a noticed fighter is within 16 m (`wish`, `lie_down`: `at_hand`). (4) **`FirstTurn` 1.4: the animal turns 1.4 times as fast as its build would.** Why: the trace of the 8 m stand showed the dead gaps were not perception at all. After a Charge it ends 12 m past the fighter, and turning back round is 0.03-0.05 of a turn a second, so 5-10 s of nothing; a fighter standing at its flank was a 6-13 s stalemate for the same reason. Turn 2.0 cured the stand but cost the normal pilot (6/8 to 2/8); 1.6 stalled at 16 m; 1.4 is the measured middle. The pilot now counts a stretch from the fight's first warning (`begun`), so the walk-in is not a stretch.

**Stand table (fighter still, never dodging, 120 s; longest stretch with nothing to answer):** 5 m 2.8 s, 8 m 2.8 s, 12 m 3.7 s, 16 m 5.5 s (was 11.7 / 10.1 / 12.4 / 14.7). At 24 m, a fighter who stays still beyond the charge after the animal has tired of chasing is left: it goes home (the stretch is 19.7 s). That is the animal giving up on somebody who will not come in, and it is the player's choice; not mended.

**Skill rows, armed Recruit, 433 HP, baked:** expert 8/8 (39-71 s, mean 53 s); normal 5/8 at FirstTurn 1.4 (2/8 at 2.0); easy 0/8, beginner 0/8 (as before); window pilot wins in 69 s with its longest stretch 2.8 s (it now walks up to a quarry that has gone home; before it waited for ever); classes unchanged in kind: Champion 32-44 s, Reaver 16-25 s, Elementalist 6-28 s, 8/8 each.

**Does the spear's wear go to Harrowgate? Yes**: `World::stand_on_camp_road` keeps the kit through `Carry::kept_through_death`, which keeps the weapon and its landed count. One test (`salvage.rs`, `the_spears_wear_goes_to_the_first_hunt_and_an_empty_hand_stays_empty`): blows landed before the camp are counted at the hunt; a Recruit with no spear arrives with bare hands (poke 5 HP, 1.9 m, about 58 thrusts for 433 HP). Nothing is given at Harrowgate. Nothing built for the spear.

**Head-on pictures of the marks (stills, the fighter's own camera, `fights-lead/head/*_montage.jpg`, at 1aecd8e):** Stomp disc YES; Charge lane YES (fighter solid in it); Rear slam PARTLY (the fighter and the Elementalist's own effect hide half the disc, solidity unconfirmed); Tail sweep wedge PARTLY (the fan reads, violet to red; no picture standing inside it; tip looks short of the far corner at the active frame); Back kick PARTLY (half disc; fighter solid; camera steeply down). Since taken (branch claude/fights-head-pics, same `head/` folder): `g_wedge_inside_montage.jpg` (Champion inside the tail-sweep wedge, frames 1768 violet, 1769 active red, 1770, 1781 hit; tape Champion no-dodge) and `h_rearslam_champion_montage.jpg` (Champion steered into the rear-slam disc, frames 2957-2960; a scratch steering example, not kept). Cold-review findings recorded, not mine to mend this week: the top-left bars are unlabelled and hard to read; the animation looks stiff, with the tail bent and a twisted lump on the back. The orange always-on-top class disc over an opaque body is still owed (needs a stencil).

## One rule for the marks, the veil mended, and who meets the Rear slam (2027-01-02, the coordinator's three asks)

**What violet and red mean, in frames (one rule for the charge's lane, every disc and the tail's wedge).** Violet is the windup: from the first frame of the move to its `startup`. Red is the blow being **out**: from frame `startup` to `startup + active`, and exactly that; it never shows before and is gone after. Red does not mean "the blow hits you now"; it means *the blow is live, and anywhere in the mark you can be struck at some frame of it*. The tail sweep shows the gap: its fan is red from frame 1769 (startup reached) and the tail reaches a fighter standing at the far end of the fan at 1781, the last live frame. What to do in red: step out, or dodge (a dodge begun in the red is invulnerable for 12 of its 26 frames, so it covers the rest of a short active window; the tail's 13 live frames are why it is a poor place to wait). Enforced by `bred_contact.rs` `every_floor_mark_is_violet_until_the_blow_is_out_and_red_exactly_while_it_is` (Charge, Stomp, Rear slam, Tail sweep, Back kick: the mark is red exactly on the move's live frames, and the sim's blow is out on no other).

**The veil mended.** The player's own fighter was dimmed whenever his head sat under the crosshair (`Framing::covering`, capped at `crosshair_dim`), which in the rear-slam frame with the crosshair on the animal made the torso half see-through over its forelegs. `InsideOwnHead.hidden` now takes the eye's nearness only (`Framing::crowding`): no animal, and no crosshair, ever makes the fighter see-through; only the eye inside the body's own head does. Before: `head/h_rearslam_champion_montage.jpg` (torso ghosted, frames 2957-2960); after: `head/h2_rearslam_champion_after_veil_montage.jpg` (same tape, same frames, torso solid).

**When does the animal choose the Rear slam?** Rarely. Armed Recruit, normal pilot, 8 fights: 2 in all; Champion 0; Reaver 1; Elementalist 8 (one a fight); the window pilot 8. It is chosen in three places: (1) as the answer to being roused (hurt by `FirstRouseShare`, 15% of its health, inside one rest: Shake, then the Rear slam for a fighter close, the Charge if in its lane out of reach, the Spike spray beyond): the Elementalist does that damage from range in one rest, a spear Recruit seldom does; (2) after a Stomp, when the fighter stays within 0.45 of its lengths at the flank and not at its very ribs; (3) in `plated_answer` when the fighter is at its nose and neither the Tail sweep, the Stomp nor the Bite can be used (each is skipped after itself). For a Recruit or a Champion that is nearly never, so **the disc of the Rear slam is a mark few will meet**: its window (105 frames, 3 thrusts) is the second-longest on the sheet. Proposed, not built (it changes the fight): lower `FirstRouseShare` for the spear (about 5-8%) so an armed Recruit's one good opening rouses it, or let it answer a fighter who stays at its face through a Bite with the Rear slam. Owner's or coordinator's call.

**Built on the coordinator's call (2027-01-02): a fighter who stays at its face through a Bite is answered with the Rear slam** (`plated_answer`, before the Tail sweep and Stomp; `FirstRouseShare` kept). Armed Recruit, 8 seeds, baked: normal 6/8 wins (was 5/8; wins 59-75 s), expert 8/8 (37-72 s), easy 0/8, beginner 0/8 (as before); Rear slams begun over the 8 fights: normal 2, expert 4, easy 3, beginner 2 (before: 2 for normal), landed 0 in all. **It barely moves anything**, because a spear Recruit fights from about 3.4 m and is almost never at the animal's nose after a Bite (the Bite itself is begun 0-1 times in 8 fights: Tail sweep and Stomp take the nose first). Widening it to "after any close move" (Bite, Stomp or Tail sweep) gave 4, 4, 3, 2 begun and normal 7/8: still few. So the Rear slam stays a mark met by those who choose to stand at its face; to make the typical hunter meet it, the lever is the rouse share (refused) or a move that brings the animal to the spear's range.

## The reset, as built and as changed (2027-01-02; the coordinator approved the fights lead's proposal)

**Before:** the frame no fighter was within `FirstHuntLeft` (35 m) of the animal's mark and none within `FirstHuntLeash` (30 m) of the animal, its health was set to FULL and its chase cleared, and it walked home: no timer, no rate; a hunter who walked off, died or left the valley all gave the same reset (a tester left it at 87 of 433 and it came back to 433). **Now (`Pool::tend`):** in that same state it regains `FirstMendHp` (3) a second, once a second; it is set to full at once only when no fighter is within `FirstResetFar` (120 m) of its mark. The camp road is 160 m from the Harrowgate mark, so a seat stood up there after a defeat, or a hunter gone back to camp, still meets it fresh, and a hunter who only steps back does not. The slow mend also answers poke-and-run past the leash. Health regained by a hunter who retreats to 60 m and waits (animal down to 139 of 433): 30 s +90 (229), 60 s +180 (319), 120 s full (433, 294 regained). Test: `first_hunt.rs` `a_hunter_who_walks_away_alive_gives_it_back_only_a_little` (20 s away regains 40-80; beyond 120 m whole); the knock-out test still holds through the road.

## Harder where it lands: tail sweep and stomp, and why the Charge never hits (2027-01-02, the coordinator's order after the seven armed Recruit walks)

**The Evidence lead's probe:** seven armed screen-only walks, no death; 96 warned moves faced, 80 avoided (83%); the 16 hits were 9 tail sweeps (136) and 7 stomps (158); no Charge hit anyone; 49 to 114 s. **Set:** `FirstTailDamage` 200 (was 136: 8 hits to die, now 5) and `FirstStompDamage` 220 (was 158: 7 hits, now 5) of 1000; the Charge stays 350 (3 hits), Rear slam 231 (5), Bite 94, Back kick 147. 240 and 220 (4 to 5 hits) dropped the normal pilot to 3/8; 190 and 210 and 200 and 220 both gave 4/8, and 200/220 has both at exactly five hits. **Armed Recruit, 8 seeds, baked at this hash:** normal 4/8 (wins 63-75 s; losses 29-58 s), expert 8/8 (37-72 s), easy 0/8 (losses 21-57 s), beginner 0/8 (18-72 s); landed blows, Stomp/Tail sweep: normal 9/14, expert 2/3, easy 12/15, beginner 6/19 (over 8 fights each), so the moves that hurt are now the ones that end fights. Normal is at its floor.

**Why the Charge never hits an armed tester (from the numbers, nothing run for it):** the lane is frozen when the warning begins and is drawn from the first frame; its half-width is `mark_radius` of the animal's length (len/4, at least 1 m: about 1 m), so a fighter leaves it by moving about 1.5 m sideways. The warning is 66 frames (1.1 s); reaction is 15 frames and a walk at 7 m/s covers 1.5 m in about 13, so leaving needs about 28 frames of the 66: the tell is more than twice as long as the answer takes, and the animal cannot steer once it runs (14 m/s for 12 m, 51 frames). It also charges only a fighter in its lane and within 16 m, and the armed Recruit mostly stands 3.4 m off at the flank, out of the lane. So the Charge is avoided by a single sidestep, exactly as designed, but nothing about it is a threat to someone who has seen it once. **Proposed, not built (smallest first):** (a) shorten the warning to about 46 frames (`FirstChargeWarning`, a knob): a leave then needs 28 of 46, still fair, a misread is punished; (b) widen the lane to 1.5 m (needs a knob on `mark_radius`'s minimum for this move; the mark is drawn from the same number, so the picture stays true); (c) let the run steer for the first third of the warning toward where the fighter is (it tracks, then commits), which makes standing off to the side worth less and is the Dark Souls tell. Recommend (a) alone first, then (c) if armed walks still avoid it.

## The Charge's lane follows the fighter, then freezes (2027-01-02, the coordinator's (c); the warning stays 66)

**Built.** The warning stays 66 frames (the readable-warning test is a principle). For the first `FirstChargeTrack` (0.5) of the warning the Charge's aim is swung each frame toward the animal's **newest** glance of the fighter, carried along the velocity seen (`Brain::charge_bearing`, `Actor::retarget`); then it is fixed and the run commits. The drawn lane is the aim of the same strike, so the lane swings with the fighter and the floor mark and the sim lane stay one thing (`the_warning_marks_its_lane`, `bred_contact`). Test: `first_hunt.rs` `the_charge_follows_an_early_sidestep_and_not_a_late_one` (a sidestep at frame 2 is followed and hit; one after two thirds of the warning is not).

**Why 0.5 and not the first third, and why the newest glance.** The animal's belief of the fighter is a glance a human reaction (15 frames) old, so a third of 66 (22 frames) sees only what the fighter did in its first 7: a player who reacts to the tell (15 frames) and walks out (about 13) is gone by frame 28 and the lane froze at 22: following did nothing (the test above failed at the first third). With the newest glance and half the warning (33 frames) the lane follows a player who leaves at 28 and freezes onto where he then stands, so he must move again after the freeze (33 to 66: time enough). **Pilots cannot show the effect**: they answer the Charge by dodging on the spot, never by sidestepping, so lands per skill are noise. Armed Recruit, baked (16 seeds normal, 16 expert for the floor, 8 the rest), by `FirstChargeTrack`: 0 (off): normal 7/16, expert 16/16; 1/3: normal 3/16; 0.4: 4/16; 0.45: 5/16; **0.5: normal 6/16, expert 15/16**, easy 0/8, beginner 0/8; 2/3: normal 6/16, expert 7/8. Charges landed over the fights: normal 6 (off) and 5 (0.5) of 22-26 begun, expert 0, easy 4 and 3, beginner 6 and 6: no change to see. **A side effect seen in a test**: with the aim swinging, the charge's head-low pose is drawn later (`screen_sight` `a_press_is_measured_against_what_it_answers` moved its press from 18 to 27 frames after the lane: the pose the player reads as "head comes down" shows 8 frames later than when the lane was fixed at once); the lane is on the floor from frame 1 either way.

## A left animal is never rested hurt, and its mending shows on its bar (2027-01-02, the coordinator's (a) and (b))

**(a) Built.** In `Pool::tend`'s rest loop the first hunt's animal is skipped while it is alive and below its full health, so the 70 m rest (which keeps wounds in quarters, rounded to nearest, so a loss under an eighth of its health, 54 HP, became nothing and it woke whole) can no longer launder a small wound. It stays awake, walks home, and regains `FirstMendHp` (3) a second; it rests once whole. Whole at once still only beyond `FirstResetFar` (120 m) or by the camp fire. Test: `first_hunt.rs` `a_small_wound_is_mended_a_little_at_a_time_and_not_rounded_away` (fails without the skip: a 50 HP wound at 100 m was put to rest and woke whole).

**(b) Built, in the game only the bar.** While a creature's health is rising in small steps (no more than 5% of its whole at a time: a mend, not a reset or a salve) the part it has regained is drawn from where the mend began in a green that pulses slowly toward a paler green (150 frames a beat); a hit, a big rise, or 150 frames with no rise ends it (`view::bars::Fill::{mended_from, mending}`, `game/src/bars.rs`); no words. Only creatures mend this way (a fighter's own bar is the HUD's and has no continuous mend: salves and the fire heal at once); if a fighter ever does, it is the same `Fill`. Test: `view/tests/bars.rs` `a_bar_that_mends_tells_the_regained_part_and_a_hit_or_a_reset_is_not_one`. **For the Evidence lead's tool:** a bar with a green part that breathes means 'it is mending; the green is what it has regained since the mend began'. No picture yet (the bar only shows it on a screenshot of an animal left and returned to; not taken).

**The camp fire and the hunt's balance (`sim/tests/camp_fire.rs`):** resting by the fire (still for the dwell) makes the fighter AND the first hunt's animal whole at any distance. So the fire is now the deliberate full reset, and it is the bonfire rule; but the 120 m reset (`FirstResetFar`) is a second, free way to the same result (the camp road is 160 m from the mark: a hunter who simply stands at camp with no dwell resets the animal too, which the fire test avoids only by keeping a second seat near the animal). Recommendation for the coordinator: remove the 120 m reset so the fire is the only full reset (the mend stays for a hunter who is merely away); otherwise the fire's dwell costs the hunter nothing for the animal's side.
