# A tester who gets the screen and the speakers, and fights by hand (`play --sight screen`)

Scope: the `play` text game's replies about a fight, one animal first: the first hunt's quarry (bred kind 65, `start harrowgate <class>`).
Built 2027-01-02 from [the sizing](evidence-screen-only.md); [three walks](evidence-screen-walks.md) have used it, all before the offer ([below](#on-the-fights-leads-offer-merged-as-2db8a19-their-1aecd8e-2027-01-02)). Rig words, never a HUD template.
Run: `play --sight screen`, or `PLAY_SIGHT=screen` in a slot. It sets the picture and scene words as `both` does. Code `crates/play/src/screen.rs` (words, hands, log),
`src/pose.rs` (the quarry's poses); tests `crates/play/tests/screen_sight.rs`. Every other mode's replies are unchanged.

## What the game's screen carries (checked in code 2027-01-02)
- A blow you deal: its number over the body struck, and a running total from the second hit (`view::hits`, `Hits::run`; the mode prints that same total).
- A blow you take: **no number over your own body** (`view/src/hits.rs`, "Your own body has no number"). Your health is a bar fill (`game/src/vitals.rs` `health`, no text in it).
- A creature's health: a bar fill and a pale slice (`view::bars`, `game/src/bars.rs`), thin and dim while it is unhurt and not after you, full size when it is. For a creature that can be knocked down a thin second line; the mode leaves that out.
- The quarry's floor marks (the charge's lane; since the offer a disc or a fan for four more moves, [below](#on-the-fights-leads-offer-merged-as-2db8a19-their-1aecd8e-2027-01-02)): **violet, filling brighter violet, red as it runs** (`game/src/spoor.rs` `Batch::lane`; `game/src/beast.rs` skips kind 65 in the ordinary amber markers). `crates/eye/src/marks.rs` drew it **amber**, so testers' pictures
  and reports up to this date say amber. In this mode the eye draws the game's violet (in every mode now: the option is gone, `eye/src/marks.rs` cites `spoor.rs`) and the words say violet.

## The bars
**Told to the nearest tenth, no finer** (2027-01-02; five of seven armed walks called the old eight words too coarse). A creature's bar in the default look is 46 px wide and 4 tall on a 760-tall screen, 30 by 2.5 while it is unhurt and calm (`view::bars::SLIM`; a hand-made monster's is 100). A tenth of 46 is 4.6 px, about the bar's own height: a length that can be seen and named. A twentieth is 2.3 px: it moves, but with no scale on the bar it cannot be told from its neighbours. This is reasoned from the pixels, not measured on people. Your own bar is 340 px less its heart (`game/src/vitals.rs`), so a tenth is over 30 px and a person could read it finer; it is kept to the same words.

| Left | Said | Left | Said |
| --- | --- | --- | --- |
| all | full | 45 to 55 % | about half |
| over 95 % | nearly full | 35 to 45 % | about four tenths |
| 85 to 95 % | about nine tenths | 25 to 35 % | about three tenths |
| 75 to 85 % | about eight tenths | 15 to 25 % | about a fifth |
| 65 to 75 % | about seven tenths | 5 to 15 % | about a tenth |
| 55 to 65 % | about six tenths | under 5 % | nearly empty |

**The pale slice** (`view::bars::Fill::ghost`, kept by the game's own `Memory` for both bars): *a pale slice of about a fifth just lost*, when it is at least a twentieth of the bar. It lasts about 20 frames, so it is said with the blow and in an `obs` made at once. Any smaller blow still gets three pixels in the game (`GHOST_LEAST`); that says only that it landed, which the event says.

## In a fight
**The rule (2027-01-02, second version):** a fight is on while some creature is alive within 40 m (`view::bars::RANGE`) and, in the last ten seconds, either a blow passed between you and it, or it was on your screen wearing the game's fighting bar (`Creature::hunting` or `fighting`) and it wears it still. So it ends at once when the last of them falls, is left 40 m behind or gives you up, and when you fall; a harmless grazer you strike holds it for ten seconds, or until it falls.
**What the first version did wrong:** a blow was kept with no name. If the creature struck was not after you (a grazer, or the quarry walking off), its death ended nothing and every walk was refused for ten more seconds. Eight of the nine refusals in the seven armed walks were that, all straight after a kill; the ninth was 30 frames after shooting a live grazer, and still is refused. A fire pillar or a stone was never the cause: it only happened to be in the same replies. One report's "`go` refused at 8998-9201" is not in its log: that `go` arrived.
Then every bot is refused (`error screen_only: ...`): `do`, `fight`, `go`, `climb`, `hop`, `get away`, `watch`. A walk under way when one begins stops and says so.
Refused at any time: `fight`, `do attack|auto|dodge|circle|retreat`, `get away`, `fork`, `knob`.

## The reaction limit (`hunt::REACTION`, 15 frames)
**The reply waits, not the body.** It comes back no sooner than 15 frames after the last new thing to answer was first on the screen (a floor mark, another creature's windup, the quarry's pose *drawn* over a mark already told only if the body came into view after the mark, *loosed* or *sagging*). Direction keys the last `raw` held stay down until then;
buttons do not. A new phase inside the wait starts it again, as a person who has only just seen it could not answer it either: a tester who wants to swing into the opening without having read it has to plan the swing blind, on the same line, and that is logged.

**Which press answers what** (`Session::screen_press`), each threat once by a button and once by the feet:
- A *blow coming* is one threat a move, dated by its **first** sign on the screen (the mark on the floor, else the windup's pose, else the strike if that was first seen). A dodge or a jump answers the latest that no button has answered. The phases after it are not new threats.
- An *opening* (*sagging*) is what an attack answers. A swing during a windup is judged against nothing.
- A direction key answers the latest floor mark (lane, disc or fan) not yet stepped out of (a key that goes down with a dodge is the dodge's). One already held when the mark showed is no answer.

Nothing is stopped. The side channel, so the run log, gets `REACTION early press frame= key= after= of= limit=` for an answer begun sooner than 15 frames after its threat showed, and `REACTION chained answer frame= key= after= of=` for one begun in the same command line its threat first showed in
(`step 60 wake; raw a+dodge 6`): the tester had not read it. One press can leave both. `score` counts them and `rig/walk-report.py` prints *Early presses* and *Chained answers*.
Known misses: with two creatures winding up at once the later is taken for the one answered; a windup shown by a creature other than the quarry has no opening to judge a swing by. The log also keeps a state line with the health the reply no longer prints.

## The quarry's poses
Read off `sim::breed::world::boxes`, the joints the game hangs the grown skin on (`view/src/bred.rs`) and the eye draws. **A sentence waits until the body shows it** (`pose.rs` `shows`: the height or reach of head, feet, shoulders, tail against the same animal standing), a few frames after the move begins. Once a phase, never the move's name or what follows.

| Move (`strike.rs` `motion`) | Windup, as drawn | Strike | Sure? |
| --- | --- | --- | --- |
| Charge | it drops its head low and a forefoot rakes the ground | it runs straight ahead, head low | yes |
| Stomp | it lifts one forefoot high, its head up and turned aside | the lifted forefoot comes down | yes |
| Bite | it draws its head up and back over its shoulders, haunches sinking | its head comes forward and down | jaws are not mentioned: `c.jaw` opens them in the drive, not checked in a picture |
| BackKick | it leans forward onto its forefeet, shoulders dipping, its head turned aside | both hind feet go out behind it, off the ground | the hind feet lift in the windup's second half; not said, one sentence a phase |
| RearSlam | it rears its head and forequarters up, both forefeet off the ground | it drops forward, both forefeet coming down | the descent starts nine frames before the strike (`drive_at`), the sentence after it |
| TailSweep | it twists at the hips and its tail curls up and out to one side | its body spins and its tail swings across behind it, low | yes |
| Shake | it sinks low over all four feet, head and tail drawn to one side | it springs up and its head and tail whip round to the other side | the drawn skin may jiggle more than the joints do |
| SpikeSpray | its tail lifts high over its back and quills stand up along it | quills fly out from it | said on the first frame `view::spoor` draws them (`Sign::Flight`, tested); the tail comes down over the same frames |

After any of them: *its head sinks and its frill goes down* (`world::spent_cue`, half down) and *its head comes up and its frill stands up again* (the head back near its height, at the end of the recovery). Also *it flinches* (`Live::stun`: **the eye's picture shows nothing for it**; the game's skin recoils, `view::hits::recoil`),
*it stands level on its four feet, head up* (a windup cut short), and, once after a move but the Charge and the Shake, within 4 m, *it walks away from you, head up* (**only the way it goes is measured**, the ground it covers against where you stand; "head up" is its ordinary walk's carriage, not measured; it never steps backwards in this build, `Act::Go` only goes forward).
**Could not be read headless:** the baked grown skin's own deformation, the hit recoil (`view::hits::recoil`) and the effects. The joints are the sim's; whether the *picture* reads is still open.

## The crossing kinds' poses (4, 7, 17, 22, 23)
**State 2027-01-02: the five crossing kinds (4, 7, 17, 22, 23) are told by their poses in screen mode** (`pose.rs`, wired in `screen.rs`), independently reviewed (accepted: no leaks across about 360 staged moves; all 30 moves' sentences match the joints; one fix made, below).
Read headless off `world::boxes` at every frame of every move, turned three ways and aimed near and far. A part counts as moved at a **twentieth of the body's length** (19 cm on 4, 22 on 7, 6 on 17, 7 on 22, 16 on 23). Frames below are this build's: windup/strike/recovery, then the frame each sentence comes.
**30 moves; 29 have a windup sentence, 29 a strike sentence, 28 both.** These bodies have no frill and no sag: **nothing marks the opening**. After the strike the pose is held until *it stands as it did before*, and the log's *sagging* never comes, so a punish is not judged.

| Kind, move (`strike::motion`) | Windup, as drawn | Strike | Doubts |
| --- | --- | --- | --- |
| **4, ford hunter** (six legs, 4 m). Bite 21/7/31 | 4: it draws its head back over its body | 26: its head comes forward and down | last two strike frames only |
| Stomp 33/11/49 | 6: it lifts one forefoot high, its head turned aside | 42: the lifted forefoot comes down | the head is straight again by the end of the windup |
| RearSlam 53/17/79 | 10: it rears its head and forequarters up, both forefeet off the ground | 63: it drops forward, both forefeet coming down | |
| Shake 23/7/34 (no damage) | 7: it sinks low over all its feet, head dropping | 28: it springs up and its head whips round to one side | its feet go 30 cm under the floor by the joints |
| Rush 37/12/55 | 14: its head drops low as its forefeet step down one after the other | 39: it runs straight ahead, head low | the head first goes *up*, a third of a metre: not said |
| **7, den guard** (eight legs, 5 m). Bite 19/6/28 | 6: it draws its head up and back, its body sinking | 23: its head comes forward and down | |
| LegStab 21/7/31 | 4: it lifts both forefeet up and out in front of it | 26: its raised forefeet come down in front of it | one is higher than the other |
| BellyFlop 52/17/78 | 21: it rears its front up, both forefeet off the ground | 64: its whole body drops, its legs splaying out | it sinks first, like Shake; the forefeet are down again by the end of the windup |
| Shake 21/7/31 (no damage) | 8: it sinks low over all its feet, head dropping | 26: it springs up and its head whips round to one side | |
| Rush 33/11/49 | 15: it draws its body back, lifting one forefoot and then the other | 35: it runs straight ahead, head low | the clearer sign, the head dropping, comes in the second half: not said. Before 15 a still looks like LegStab |
| **17, spitter** (four legs, 1.2 m). Spit 16/5/24 | 4: it draws its head up and back, a wet bead gathering at its mouth | 16: something wet flies out of its mouth | bead and shot are `view::spoor`'s; without the bead it is Bite's pose |
| Bite 15/5/24 | 4: it draws its head back | 19: it pushes forward, head up | 10 cm |
| TailTrip 20/6/30 | 7: its body twists and its tail lifts out to one side | 24: its body spins and its tail swings across to the other side | |
| Rake 8/2/24 | 2: it rocks back on its feet | 9: it rocks forward again | **no claw or foot moves**: it has no striking limb, the whole move is a 10 cm rock of the body |
| Pounce 16/5/24 | 4: it crouches, head low and tail up | 17: it springs off the ground, forefeet reaching out in front | |
| Leap 11/3/24 (no damage) | 4: it sinks a little on all four feet, head level, tail lifting | 11: all four feet leave the ground together, its body level | told from Pounce by the head alone, 9 cm against 30 |
| Shoulder 12/4/24 | 3: its front dips and its head turns away to one side | 14: its front comes up again and forward, head still turned aside | |
| **22, armoured swimmer** (four legs, 1.4 m). Conjure 46/15/69 | 11: it hunches down low | 56: its body comes up again | the floor's mark is the real warning |
| Bite 16/5/24 | 6: it lifts its head | 19: it pushes forward, head up | 15 to 20 cm |
| LegStab 18/6/27 | 5: it lifts one forefoot and reaches it forward | 23: the lifted forefoot comes down in front of it | |
| Curl 10/60/24 (no damage) | 2: its legs draw in under it and its tail wraps round its side | **none**: cocked and struck are one pose | |
| Shoulder 16/5/24 | 4: its head and tail turn to one side | 19: it pushes forward, head still turned aside | about 10 cm |
| Guard 5/2/24 (no damage) | **none**: nothing moves 7 cm | 6: its whole body lifts a little | the feet lift 10 cm with it: a lift of the whole drive, not a stance |
| Rush 29/9/43 | 9: its tail lifts up behind it | 30: it runs straight ahead | |
| **23, far shore hunter** (two legs, 3 m). Conjure 46/15/69 | 13: it sinks down on its legs | 59: its body comes up again | **windup the same as Shake's by joints**, so the same words; only the floor's mark tells them apart |
| Shake 18/6/27 (no damage) | 7: it sinks down on its legs | 23: it springs up and its tail swings out to one side | as above |
| TailTrip 20/6/30 | 7: its tail swings out to one side, low | 24: its body spins and its tail swings across to the other side | |
| Shoulder 16/5/24 | 4: it draws back, its front dipping and its tail turning to one side | 19: it pushes forward, its front coming up | |
| SpikeSpray 32/10/48 | 8: its tail lifts high over its back and quills stand up along it | 32: quills fly out from it | quills are `view::spoor`'s (`Bristle`, `Flight`) |
| Rush 30/10/45 | 5: its tail lifts up behind it | 32: it runs straight ahead | |

**Unstable if the Fights lead retimes them** (told 2027-01-02: these kinds are unchanged so far, bodies will not be redrawn, warnings and recoveries may be retimed, and animals shorter than a fighter may lose the knockdown). The *poses* hold; the frames move with the move.
- *It stands as it did before*, all 30: it comes out of the recovery, and is the only sign of one. Likeliest to move: the long ones, 4 RearSlam (79), 7 BellyFlop (78), 22 and 23 Conjure (69), 4 Rush (55).
- **The recovery hardly shows on 17 Rake, Spit and Leap, 22 Conjure, 23 Conjure and Shoulder**: they stand as before within a frame of the strike's end, 24 to 69 frames before they are free. Nothing in the drawn body tells a tester of that opening.
- Strike sentences that come in the last two or three strike frames (4 Bite, Stomp; 7 Bite, LegStab; 17 Bite, Shoulder; 22 Bite; 23 Conjure): a shorter strike could lose them, and the test fails if it does.
- Windup sentences latest in their first half (7 Rush at 15 of 33, 7 BellyFlop at 21 of 52, 4 Rush at 14 of 37); 17 Rake (8 frames) and 22 Guard (5), too short to read at any wording.
- 22 Guard and Curl if the guard's behaviour changes; the size rule (17, 22) touches no sentence.

**Could not be read headless:** the baked skins of 4, 7 and 17 (`bredskin::BAKED`; 22 and 23 draw as boxes), the hit recoil, jaws opening (`c.jaw`), the body swelling (5 to 17 in 100, left out), and any pose with the legs under water, where a tester sees no feet. Left and right are not said.

## What still leaks (say so in any report)
- `t=` stays a frame number, because the tester's prompt and the rig ask for frames: a tester can subtract. Distances and bearings in metres and degrees stay, standing in for the picture.
- `step 60 wake; raw a+dodge 6` on one line still answers anything at a perfect 15 frames. It is logged as chained, not stopped: read the count before reading the fight.
- Each sentence is a clean label: it reads better than a silhouette does, and two moves are rarely confused (23 Conjure and Shake share one windup sentence; only Conjure's floor line separates them). It tests whether the *idea* of a warning works, not whether the picture does.
- Other creatures only *wind up* and *strike*; poses are told for kind 65 and the crossing kinds and for no others. The one line of advice after a fall (`world::downed_by`), which the game does show, is not told by `play` in any mode.
- A walk's "on the way" lines (any `raw` with a direction key for eight seconds) use the same pose words; a state this mode has no words for is dropped, there and in `obs` (`screen.rs` `state_words`).

## Independent review (2027-01-02) and limits to state in every report
Reviewed by a second worker on `735b275`: accepted with fixes, no blockers. Verified: the scrub has no leaks across full quarry fights (champion, reaver; brackenmaw and galewing topples read "down on its side"), bots are refused in a fight, default modes unchanged (0 differing lines, 144 pictures identical), the reaction constant is `hunt::REACTION`.
**Limits a report must carry:**
1. **Evading on foot is logged only where the floor is marked**: the Charge, Stomp, RearSlam, BackKick and TailSweep (the last four since the offer). `step 60 wake; raw s 30` logs nothing against a Bite or a SpikeSpray, and `raw crouch 30` is never logged. Find such chains by searching the run log for `wake;`.
2. **The reply hold still costs:** buttons stay blocked until 15 frames after the sag shows. Bite and BackKick: a first press at f50, recovery ends f64, so 14 of 34 frames are left; Stomp 44 of 64. Taps landed inside every opening tried for champion, reaver and dualmage, but on Bite and BackKick only 1 to 6 frames before recovery ends. **A missed punish on Bite or BackKick is not evidence that the opening reads badly.** Elementalist and bloodmage punish timing is unchecked.
3. Possible over-flagging when a combo is already running as a sag appears (not reproduced); with two creatures winding up the later one is taken as the answered one.
4. Other creatures still say "winding up" and "striking"; `look at b65` still gives exact aim; `t=` is still a frame number; obs distances stay in metres; clean sentences are easier to tell apart than silhouettes, so this tests the warning's idea, not the picture.
5. How to run: `python3 rig/walks.py ready --screen <scenario> [class class class]` writes a marker file beside each slot pin (`<N>.screen` in the rig slot-start folder); `rig/play-mcp.py` then starts the game with `--sight screen` at the next `start`.

## Review of de0beab (2027-01-02): what it found and what is true now
- **Fight rule:** a blow on a practice target must not count as a fight, but the first version exempted `is_yard`, which is the whole Harrowgate map (camp, pasture and the first quarry). Fixed: the exemption holds only while a course stands (`standing_course().is_none()`); `a_blow_on_a_course_target_leaves_no_fight` fails without it. Add a camp-grazer test: still owed.
- **Poses for the crossing kinds:** 30 moves (5/5/7/7/6), 29 windup and 29 strike sentences. **22 Guard has no windup sentence** (the body moves about 0.05 of its length: "its whole body lifts a little"); **22 Curl never says when it lets go**; **six recoveries are almost invisible** ("it stands as it did before" within a frame of the strike ending: 17 Rake, Spit, Leap; 22 Conjure; 23 Conjure, Shoulder). **The same sentence marks the start of the opening on those six and the near end of it on most others** (4 Bite f54 of 59, 4 Rush f95 of 104), so **a missed punish on these kinds is not evidence that an opening reads badly**. A crossing kind's floor mark is told only while its body is visible, and the mark turning live is not announced as an event.
- **Lane colour:** `text`, `picture` and `round` sights name no colour in words ("a line churns along the floor"); `scene`, `both` and `screen` say violet/red. The game also paints a bright leading edge (0.91, 0.48, 1.0) that the eye leaves out. Twelve non-lane scenes are byte-identical to before.
- Crossing evidence is staged on turf, not in water; a natural crossing fight was not run.

## On the Fights lead's offer (merged as 2db8a19, their `1aecd8e`; 2027-01-02)
Checked in code and with the sim's own joints, all eight moves. **Built, not yet reviewed by a second worker; no blind walk has used it as it is here.** An earlier re-check ran on `f559718`, whose recoveries were 2.5 times these: its figures are gone from this page.

| Move | Windup/strike/recovery | Left after 15 frames | Left when the reply comes back (the sag is said 5 frames in, then 15) |
| --- | --- | ---: | ---: |
| Charge | 66/51/118 | 103 | 98 |
| RearSlam | 69/9/105 | 90 | 85 |
| SpikeSpray | 44/14/79 | 64 | 59 |
| TailSweep | 39/13/69 | 54 | 49 |
| Stomp | 42/6/64 | 49 | 44 |
| Bite, BackKick | 23/7/34 | 19 | 14 |
| Shake (no damage) | 26/8/39 | 24 | 19 |

- **The floor.** The Charge's lane, and now a disc for the Stomp and RearSlam (*ahead of it*) and the BackKick (*under its hind legs*) and a fan for the TailSweep (*behind it*; 280 degrees wide round the root of its tail, a small disc there included). Said as the lane is: *a violet disc on the floor ahead of it, you are standing in it*, then *the disc on the floor turns red*; the `floor:` line has it while it lies there. "Standing in it" is the drawn area, worked out from the ground the blow can reach (`world::blow_area`, `blow_wedge`). Where it lies is worked out from the cue, so a stomp turned far aside says *beside it*. The Bite, Shake and SpikeSpray mark nothing.
- **The marks overstate the danger.** In 16 of 36 spots told *you are standing in it*, a fighter who stood still was not hit by the TailSweep (the review's count). The words match what the game draws; the area is the Fights lead's. And "standing in it" is a flat distance: a fighter in the air over a mark is probably still told they are in it (not tried).
- **The clock starts at the mark.** It is there on the windup's first frame, 4 to 11 frames before the pose. The threat is dated from it, and the pose drawn over a mark already told no longer starts the reply's wait again (the lane and the crossing kinds' marks too): the reply is back 15 frames after the mark. **If the body was off the screen at any time since the mark, its pose starts the wait again** on the frame it is seen (the review of `39a8e76`: a tester who turned toward a lying mark was given the pose on that very frame).
- **Limit: a pose over a mark reaches the tester 4 to 11 frames after it is drawn, not 15** (drawn, then reply: BackKick 5, 16; Stomp 6, 16; RearSlam 7, 16; TailSweep 9, 16; Charge 12, 16). The threats stay honest: no reply comes sooner than 15 frames after a mark's first sight. But the Stomp (42-frame windup) and the RearSlam (69) both read *a violet disc on the floor ahead of it*, so only the pose tells them apart, with about 9 frames to think about it.
- **Leaving a disc or the fan** by a direction key or a dodge is logged as leaving the lane is, and with the same looseness: any direction key that goes down after the mark counts, in it or not.
- **The eye's picture** draws the disc and the fan violet and then red in every mode, as `game/src/spoor.rs` does (before, a disc vanished as it turned live and the fan was a disc). The game's violet also grows more solid as it gathers; the eye's does not.
- **Poses: no sentence changed.** Charge: the head goes 1.0 m down (and now 0.27 m forward), the forefoot lifts 0.27 m and is dragged 1.1 m back, so *it drops its head low and a forefoot rakes the ground* is still what the joints do. The crouch (0.19 m at the haunches) and the chest (2.0 m wide for 1.7) are left out: the Fights lead could not see them head-on ([tuning log](../creatures/first-hunt-tuning.md)). TailSweep: the tail tip goes 2.2 m to one side and 0.7 m up by frame 18 (it sinks again by the strike): *its tail curls up and out to one side* holds.
- **The opening:** *its head sinks and its frill goes down* holds through the whole recovery; *its head comes up and its frill stands up again* is told 3 or 4 frames before its end, on every move (4 for a TailSweep turned one way). Nothing says how long is left, or that it is nearly over: a 34-frame opening and a 118-frame one read the same.
- **The step back:** *it walks away from you, head up* is told only while the animal rests from a move, within `FirstBreathOut` (4 m) of you, and never after a Charge or a Shake. It comes when the gap really opens: 1 frame after the recovery for most TailSweeps, 1 to 65 after a Stomp, because it turns first. After a Charge it can still walk off for its own reasons: then only `obs` says *walking away from you*.
- **No glance, spark or turned blow.** A blow outside a recovery takes 85%, one inside 150%; only the number over it and the bar tell.
- **Still not read:** whether the discs, the crouch or the chest show on the baked skin from the fighter's camera; the grass over a disc; the hit recoil.

**The mending bar (2027-01-02, the Fights lead, claude/first-hour-fights 4c9687e):** the game draws the part of the first hunt's animal's bar it has got back while it mended (3 health a second) in green, from where the mend began to where health stands; it stays until the animal is hit again or made whole, and breathes only while health is rising. Screen-only mode tells it, for that animal, in the bar's words: "a green part on its bar from about N tenths to about M tenths: what it has got back while it mended; it breathes while it is still mending and stays until it is hit again" (or "it is still, and stays ..."). No word is added in the game; these are the tester's (`screen_mend`, `play/src/screen.rs`; test in `screen_sight.rs`). The bar is shown within 40 m, as in the game. Not yet merged with the fights branch's own drawing: the words follow its rule as the Fights lead described it, not its code.
