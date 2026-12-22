# Blind walk 6 of the Underfall: the kill, told -- and still not seen

2026-12-08, fresh session. claude/world-rig at d8062822 (= 5ab5cb62 + the rig's seen-events 41a2e73d).
`blind-playtester-1/2/3`, prompts exactly `start underfall champion` / `bloodmage` / `dualmage`, separate
slots. All three audits passed.

**Did they see the kill? No -- and this time no "seen" line was owed.** No tester received a single
"lunges", "goes down", "bolts" or "heard" line. The tool now names a creature event whenever it is on screen
(tested frame-exact). The logs show that at f545-734 none of the three had the Brackenmaw on screen: the
Champion was in a `goto` along a ledge at y26 (m0 last seen at f528, 68 m, "head down on the ground, standing
still, facing the herd"); the Blood mage had just fallen off a ledge and "lost sight of the brackenmaw"; the Dual
mage was in a `goto` that dropped it off a ledge at f520 with "nothing in view". All three were 66-90 m off on
the upper ledges while the kill happened on the shore below, and at that range it makes no sound the tool
reports (cues are kept to ~60 m). The Blood mage, in its own words: "I found a dead young lakestilt, which told
me the brackenmaw had hunted while I wandered." **Finding for the Underfall lead: on the arrival route at
~9-12 s the take's shore is out of sight and out of earshot** (likely the ledge edges hiding the shore now that
sight asks the land; not yet proven with a picture). **What do they want once the Brackenmaw or they are dead?
Unanswered**: nobody killed it and nobody died. The one who fought it (Blood mage, 7000 -> 6533, taking 465)
wanted "the ranged attack and a clearer way to read what is hurting the brackenmaw ... At this damage ratio I
would need a plan, not more melee", and would go on "Yes, for a while"; the two who never reached it said
"Maybe" and "Only partly" -- both blamed the tool, not the place.

| | Champion (slot 1) | Blood mage (slot 2) | Dual mage (slot 3) |
| --- | --- | --- | --- |
| Commands | 13 | 29 | 10 |
| Last frame | 1167 | 2710 | 927 |
| Nearest the Brackenmaw / herd | 66 m / 72 m | 0.2 m / 49 m | 81 m / 85 m |
| Fought | nothing | Brackenmaw, 7000 -> 6533 | nothing |
| Damage taken | 25 (fall) | 465 (fall; three swings; one "from nowhere") | 25 (fall) |
| Seen or heard events at the kill | none | none | none |
| Saw the aftermath | f705 "dragging its kill" | f1462 a dead young | no |
| Would go on | "Maybe" | "Yes, for a while" | "Only partly" |

**For the rig, now** (two of three were stopped by the tool): `new` wakes still cut `approach`/`auto` to 3
frames (fixed for `goto` only) and two of three never found `wake -new`; `approach` never says why it made no
progress; `approach`/`auto` do not path down ledges as `goto` does; the herd reading jumped to 680-690 m after
a fall for two testers (third walk running: likely a far herd's records named as "the herd"); `do attack`
takes a Blood mage into melee and leaves the look at -74 deg; "-100 from nowhere you can place" at point-blank.

## Tester 1 (Champion), verbatim

1. What I did, in order
   frame 0: First `help` replied that the game was still being built. I sent it again and got the controls. `start underfall champion` put me at -21,23.8 with 1000 hp. A brackenmaw (m0, 7000 hp) was about 90 m away and 7 lakestilt stood about 95-100 m ahead. The wall line showed 9 m ledges just ahead.
   frame 0: `kit` listed Sword (lmb), Spear (rmb) and Hammer (mmb), plus dodge and jump.
   frame 99: `do approach m0` woke on "new". m0 was "creeping at the herd, head carried at the ground", still 96 m away.
   frame 310: `do approach m0 30s` woke on a hit. I took -25 from a hard landing and hp fell to 975. I had dropped to y26 and was at -16.4,46.8. The herd readings jumped to 680 m or more and m0 was out of view.
   frame 522: I repeated the approach and a lakestilt (c6) came into view at 80 m. Nothing changed otherwise.
   frames 525 and 528: `do auto m0` ran for only 3 frames each time. At 528 m0 was back in view at 68 m, "head down on the ground, standing still, facing the herd".
   frame 528: `score` said 8.8 s played, 1 fall, 25 damage taken, 0 blows thrown.
   frame 705: `do goto -19 120` ran 177 frames and ended at 0.5,50.2. m0 was at 66 m, "dragging its kill". A young lakestilt (c9) lay dead beside it.
   frame 1164: `do goto 5 100 60s` ran 459 frames and ended at 4.8,48.1. m0 was out of view and I had made no progress.
   frame 1167: `do approach m0` ran 3 frames. Only lakestilt were visible. I stopped here.

2. The moments
   Arrival: I expected a clear view of a fight. At frame 0 the game listed a brackenmaw and a herd of lakestilt 90-100 m away, with ledges right in front of me.
   First sight: m0 at 89.9 m, "prowl" (frame 0). At frame 528 it was "head down on the ground, standing still, facing the herd". At frame 705 it was "dragging its kill", with a young lakestilt lying dead beside it.
   First fight: I did not fight. I never got within weapon reach, and no blow was thrown.
   First death: did not die. The only damage was the 25 hp from a fall (frame 211, reported at 310).

3. Where I was lost, bored or stuck
   - Frames 310 to 1167: I stayed on the ledge at y26 around x -19 to 5, z 48 to 50. Approach, auto and goto all ran a few frames or wandered without closing on m0. The distance stayed near 66-68 m.
   - `do approach` and `do auto` kept waking on "new" after about 3 frames. That cost many commands and moved me very little.
   - At frame 310 the herd was listed at 680 m or more, which made no sense to me. The numbers jumped again at frame 522.
   - I never tried `raw` with movement keys, dodge, or a manual `look`, so I may have missed a way down.

4. I wish I could ...
   - See a map or a heading to the target. I was trying to reach m0 and couldn't tell which ledge to drop from.
   - Have `approach` say why it stopped or stalled. I was trying to cross the ledges and got no reason.
   - Quiet the "new" wakes, so one command could run longer.

5. It would be cool if ...
   - The first reply gave a short line on what the scenario is and what to do (for example, "hunt the brackenmaw").
   - The herd distances stayed sensible, instead of jumping to 680 m.

6. Would I go on?
   Maybe. I'm curious about the brackenmaw and the dead lakestilt, and the sword, spear and hammer sound interesting. But I spent about 1100 frames with no fight, and the commands kept stalling. I would try `raw` movement next. If I still could not reach the monster, I would stop.

7. Answers at pauses
   The game did not ask any question at a pause.

## Tester 2 (Blood mage), verbatim

1. What I did, in order
   frame 0: The first `help` replied "the game is still being built", so I sent it again. Second try printed the controls. `start underfall bloodmage` worked. I was a Blood mage with 1000 hp. A brackenmaw (7000 hp) was about 90 m away, with a herd of lakestilts further off.
   frame 0: `kit` listed Rend, Sweep, Black spike (22 m reach), Coagulate and dodge.
   frame 99: `do approach m0` stopped on "new". The brackenmaw was creeping at the herd.
   frame 313: `do goto -14 60`. I fell off a ledge, took 25 damage from a hard landing, and lost sight of the brackenmaw. The lakestilts showed as ~690 m away.
   frames 489-492: `do approach m0` kept waking on "new" creatures. I sent `wake -new`.
   frame 1462: `do approach m0` ended "no target". A dead young lakestilt (c9) lay 58 m away.
   frame 1822: `watch 6s every 3s` showed the brackenmaw feeding 58 m away. It also gave two screenshots, which were mostly teal floor and name labels.
   frame 2299: `do approach m0` brought me to 6 m from it.
   frame 2304: `do attack m0`. It started a pounce windup.
   frames 2331-2359: I dodged back, then left. It missed me and was left recovering.
   frame 2422: `do attack`. It started a rake windup.
   frames 2449-2453: dodged back, but the next attack call got me hit for 100 (hp 875).
   frame 2471: a second rake windup. I dodged left at 2478.
   frame 2492: hit for 100 (hp 775). My Sweep landed, taking it from 7000 to 6856.
   frame 2549: a rear-up stomp windup (48f). I did not dodge.
   frame 2598: hit for 140 (hp 747).
   frames 2679-2710: dodge, attack, hit for 100 (hp 793). It was at 6533/7000.
   frame 2710: `score` showed 9 Sweeps thrown and 3 landed, 1 dodge, 4 blows taken, 465 damage taken. I stopped there.

2. The moments
   Arrival: (frame 0) I expected a hall or tutorial. I got a ledge top with a big monster far off and a herd beyond it. The `help` text was dense but enough to start.
   First sight: (frame 0) The brackenmaw at 89.9 m, with lakestilts standing around 94-100 m. At frame 1462 I found a dead young lakestilt, which told me the brackenmaw had hunted while I wandered.
   First fight: (frame 2304) I expected to open with the ranged Black spike. The `do attack` intent just walked in and used melee. The brackenmaw pounced, raked twice and stomped. My Sweep did about 36-144 damage per landing against its 7000 hp.
   First death: did not die. My lowest hp was 747/1000 at frame 2598.

3. Where I was lost, bored or stuck
   - Frames 99-492: `do approach` and `goto` kept stopping on "new" creature events. I fixed it with `wake -new` at frame 492.
   - Frame 313: `goto` dropped me off a ledge. The brackenmaw then disappeared from view, and `approach c9` errored with "no_target" at 1462. I had to `watch` to find it again.
   - Frames 2422-2710: `do attack` seems to keep swinging at point-blank range through the monster's windups. The reply only came back at the windup, so I was reacting late. I was hit about 4 times and dodged only about 3.
   - Frames 2449-2710: I could not tell how to get out of melee range. The brackenmaw stayed at 0.2-1.0 m with my look pitched at -74 degrees, so I was probably aiming at the floor.
   - Frame 2710: the fight felt unwinnable. I did about 470 damage to a 7000 hp creature while taking 465.

4. I wish I could ...
   - Fire Black spike from range and kite. The `attack` intent never used it.
   - See the windup warning early enough to react, for example a way to auto-dodge on windup.
   - Keep my look level on the monster while fighting. It kept pitching down to -70 or more.
   - Know why `do approach` stopped.

5. It would be cool if ...
   - The `eye` screenshots showed the monster clearly. Mine showed only labels and floor.
   - There were a short tutorial on the move timings and what Coagulate does.

6. Would I go on?
   Yes, for a while. Reading the windups and dodging them was satisfying, and the sound cues were informative. But I would want the ranged attack and a clearer way to read what is hurting the brackenmaw. At this damage ratio I would need a plan, not more melee.

7. Answers at pauses
   The game asked no questions at pauses.

## Tester 3 (Dual mage), verbatim

1. What I did, in order
   frame 0: First `help` replied that the game was still being built. I resent it and got the command list. Then `start underfall dualmage`. I saw a brackenmaw (m0) 90 m away, 7000 hp, plus about 7 lakestilts standing far off. Ledges were 2 m ahead.
   frame 0: `kit` showed the Dual mage moves: Storm, Lance, Flurry dash, Abyss, Judgement. `eye` gave a picture with the label "BRACKENMAW 110M".
   frame 201: `do approach m0 20s` woke on new creatures. I was at -6.7,38.1 and the herd (a LEADER plus lakestilts) was about 85 m away. m0 was not listed.
   frame 435: `do approach m0 30s` again. The herd was now off to the left and m0 was out of view.
   frame 438: `do auto m0 30s` woke after 3 frames. m0 was back in view at 81 m, head down, "facing the herd".
   frame 520: `do goto -27 100 40s` woke on a hard landing from a drop, hp 975/1000. Nothing in view.
   frame 924: `do approach m0 40s`. The herd was running, 88-93 m away. m0 was not listed.
   frame 927: `do auto m0 40s` woke after 3 frames on new creatures. I stopped here.

2. The moments
   Arrival: I expected a monster nearby. The brackenmaw was 90 m away with a herd of lakestilts behind it (frame 0).
   First sight: the brackenmaw at frame 0. In the picture it was a distant label and I could not see the creature. At frame 438 it was described as standing still, head down, facing the herd.
   First fight: did not happen. I never got within attack range, and I never used an attack button.
   First death: did not die. My lowest hp was 975/1000, from a fall at frame 520.

3. Where I was lost, bored or stuck
   - Frames 201-927: every `do approach` or `do auto` command woke almost at once on "new" creatures coming into view. Several commands ran only 3 frames. The wake events were mostly noise from the herd.
   - The distance to the target never closed. It stayed at about 80-90 m. I do not know whether the target moves away, whether the ledges block the path, or whether `approach` takes a bad route.
   - Frame 520: `goto` dropped me off a ledge with no warning that it would, and I lost 25 hp.
   - I did not try `wake -new` or the manual keys (`raw`), which might have avoided the wake loop.

4. I wish I could ...
   - Chase the brackenmaw without being woken by every herd member that comes into view. I was trying to approach it.
   - See where m0 is when it is off screen, for example a bearing or a marker.
   - Know whether the monster is actually reachable from where I stand.

5. It would be cool if ...
   - `approach` gave a reason when it made no progress.
   - The first screen said what to do (for example "kill the brackenmaw") and gave a short tutorial on the five attacks.

6. Would I go on?
   Only partly. I was curious about the big monster and the herd. But after about 900 frames I had not fought anything, and I was mostly fighting the wake system. I would try again after learning `wake -new` and `raw` movement.

7. Answers at pauses
   The game asked no questions at pauses.
