# Blind walk 7 of the Underfall: the witnessed take

2026-12-08, fresh session. claude/world-rig at 1f10e14c (line + Underfall terraces + creatures' witness
slice 06f5086e). `blind-playtester-1/2/3`, prompts exactly `start underfall shadowreaver` / `champion` /
`elementalist`. All three audits passed.

**Did they see the take? Yes -- all three, for the first time in seven walks.** Each was walking toward the
Brackenmaw when `woke: seen` fired: "the brackenmaw lunges at a young lakestilt 54 m to the right" (Reaver,
f786), "... 44 m ahead" (Champion, f544), "... 43 m ahead" (Elementalist, f552); two also got the kill and the
bolt ("a young lakestilt goes down under the brackenmaw, 37 m ahead"; "the herd bolts away from you, 31 m
ahead"). The Reaver had watched the stalk from the spur for 6 s first ("the brackenmaw crept toward the herd
and stopped with its head down ... It already felt like a hunt"). **Did they stop and watch? No.** Every
tester's next commands were `do attack m0` or `do approach m0`, three in a row; none watched the kill, none
turned to the herd, none waited. They reported it in passing, as a line in a list; the Champion's verdict was
"The brackenmaw hunting the herd was interesting." **What next?** All three fought the Brackenmaw at once, and
two took it far down (to 2091 and 1038 of 7000) before it **left view at low health** -- "stuck: target gone:
lost sight of it" -- and neither could find it again. Nobody killed it and nobody died, so "what do you want
when it is dead" is still unanswered; what they wanted instead was **to know where it went**: "see what the
brackenmaw was doing after it left view (fled, or dead?)", "I wanted to say 'keep fighting m0', and nothing told
me where it went" -- the wounded Brackenmaw going home is, by the plan's own C3, a place to follow it to; the
testers wanted exactly that and the tool gave them no thread. **Where the tool, not the game, shaped this:**
`do attack` played the fight for them ("too automatic for me to feel I was playing it"; "mostly ran on its own
while I only watched hp numbers"), so attacking was the path of least effort straight after the lunge; the
look sat at -69 to -75 deg (third walk running); the score said 0 of 14 sword swings landed while the
Brackenmaw lost 6000 (third walk running); a lost target gave no bearing or sound; and the Elementalist, in
reach of the corpse at f834, received no "goes down" line (to check: the kill fell between its replies while
it was in view?). Would go on: "Yes, but only a little", "Yes, a bit", "Yes, a little".

| | Shadow Reaver (slot 1) | Champion (slot 2) | Elementalist (slot 3) |
| --- | --- | --- | --- |
| Commands | 36 | 17 | 22 |
| Last frame | 2634 | 2306 | 1484 |
| Saw lunge / kill / bolt | f786 / f858 / f977 | f544 / f604 / f723 | f552 / -- / -- |
| Next commands after the lunge | attack, attack, attack | attack, attack, attack | approach, raw mmb, step |
| Brackenmaw | 7000 -> 2091, then lost from view | 7000 -> 1038, then lost from view | 7000 -> 6511 |
| Damage taken | 418 of 750 | 150 | 500 |
| Died | no | no | no |

## Slot 1: Shadow Reaver, verbatim

REPORT

1. What I did, in order
   frame 0: `help` failed three times with "game is still being built". The fourth try worked. I ran `start underfall shadowreaver`. I saw a brackenmaw (m0, 7000 hp) 90 m away and about 10 lakestilts in view.
   frame 0 to 360: `kit`, then `watch 6s`. The brackenmaw crept toward the herd and stopped with its head down. The lakestilts grazed.
   frame 519: `do approach m0` woke on new creatures coming into view.
   frame 786: approached again. The brackenmaw lunged at a young lakestilt 54 m to the right.
   frame 858: `do attack m0`. A young lakestilt went down under the brackenmaw.
   frame 977: the herd bolted. The brackenmaw was dragging its kill, 26 m away.
   frame 1134: the brackenmaw began a pounce windup at 5.6 m. I dodged left twice (raw a+dodge) at frames 1142 and 1170.
   frame 1247: attacked. Its hp went from 7000 to 6751. It began a shoulder check. I dodged back at 1255 and took 78 damage at 1264.
   frames 1343 to 2243: repeated `do attack m0`, with occasional dodges. Its hp fell steadily, to 4647 at 1793, 3722 at 2085 and 2727 at 2243.
   frames 1978, 2274, 2309: took hits of 140, 100 and 100 (rear-up stomp, rake, second rake). My hp fell from 672 to 332.
   frame 2411: its hp was 2115. At 2460 it was 2091.
   frame 2589: `attack` ended with "stuck: target gone: lost sight of it". The brackenmaw was no longer in view.
   frames 2594 to 2634: turned a full circle. I found nothing but the herd, now grazing again, and the dead young lakestilt. `score` showed 37 of 39 Reaves landed and 418 damage taken.

2. The moments
   Arrival: I expected a quiet start. At frame 0 I got a big valley, a brackenmaw 90 m away and a herd. It already felt like a hunt.
   First sight: frame 0. The `eye` image was a teal cavern with a waterfall and name labels with distances. The text list told me far more than the picture.
   First fight: frame 1134 to 1247. I dodged the pounce, then landed Reaves, and its hp dropped by 249.
   First death: did not die. I finished at 332/750 hp.

3. Where I was lost, bored or stuck
   - Frames 0 to 3: `help` refused three times. I just resent it.
   - frames 1247 to 2589: `do attack` mostly ran on its own while I only watched hp numbers. The look pitch was about -70 (looking at the ground), which seemed odd.
   - frame 2589: the target vanished without any message that said whether it fled, died or hid. I turned around four times and found nothing. I didn't know where it went.

4. I wish I could ...
   - see what the brackenmaw was doing after it left view (fled, or dead?). I was trying to finish it.
   - dodge reliably in the middle of `do attack`. I only dodged by hand with `raw`, and I still took hits from windups it had announced.
   - pick which of the four Reaver moves `attack` uses. I never saw Executioner or Shuriken used.

5. It would be cool if ...
   - the end of a fight said plainly "it fled" or "it fell".
   - the `eye` picture showed more than a wide, low view.

6. Would I go on?
   Yes, but only a little. The windup warnings and the way its hp dropped were satisfying, and I wanted to see whether it would return. I stopped because I lost the creature and wasn't sure what to do next.

7. Answers at pauses
   The game asked no pause questions.

## Slot 2: Champion, verbatim

REPORT

1. What I did, in order
 frame 0: Sent `help`. It said the game was still being built, so I retried. Then I started underfall as champion. I was at 1000 hp. A brackenmaw (m0, 7000 hp) was about 90 m away and a herd of lakestilts was further out. The ground ahead ended in a ledge.
 frame 0: Sent `kit`. It listed Sword, Spear and Hammer on lmb, rmb and mmb, plus dodge.
 frame 159: `do approach m0`. It woke on new creatures. The brackenmaw was creeping at the herd.
 frame 544: Approached again. The brackenmaw lunged at a young lakestilt, and the log showed it rushing.
 frame 604: `do attack`. A young lakestilt went down under the brackenmaw, and I was still 34 m away.
 frame 723: The herd bolted. The brackenmaw was dragging its kill, 19.5 m away.
 frame 1227: A pounce windup woke me at 5.4 m.
 frame 1235 and 1245: I tried `raw a+dodge 8`, then `raw d+dodge 10`. The first barely moved me. The second left the distance at 5.2 m.
 frame 1258: Took a hit of -150 (hp 850) from the pounce.
 frame 1387 to 2172: Repeated `do attack m0`. The brackenmaw's hp fell from 7000 to 6616, then 4569, 2409 and 1038. I stayed at hp 850 through all of it. The brackenmaw used rear-up stomps and haunch swings.
 frame 2306: The reply said "stuck: target gone: lost sight of it". Then I ran `score`.

2. The moments
 Arrival: I expected a quiet look around. I got a numbered list of 20 creatures and a ledge 2 m ahead (frame 0).
 First sight: The brackenmaw was 90 m off and "creeping at the herd, head carried at the ground" (frame 159).
 First fight: The pounce windup at frame 1227 was the first real fight. I dodged, but I still took -150 at frame 1258. I expected the dodge to dodge it.
 First death: did not die. I ended at hp 850/1000.

3. Where I was lost, bored or stuck
 - Frames 1235 and 1245: I couldn't tell whether the dodges did anything. Position barely changed and the pounce still hit.
 - Frames 1387 to 2306: `do attack` ran the fight in 130 to 300 frame chunks. I couldn't see what I was doing, so I just repeated it. The look pitch was -74 or -75, and the replies said "backcut" and "upcut".
 - Frame 2306: The target vanished ("lost sight of it") at about 1000 hp left, and I stopped there. I never saw it die.
 - The score said 14 sword swings, 0 landed, yet the brackenmaw's hp dropped a lot. I don't understand that.

4. I wish I could ...
 - See how much of my dodge was blocked or wasted, so I could learn to dodge a windup (frame 1235).
 - Take one swing at a time and see the result (frame 1387).
 - Find out why the target was lost at frame 2306. I wanted to say "keep fighting m0", and nothing told me where it went.
 - Try the spear and hammer. I only used the scripted attack.

5. It would be cool if ...
 - The reply said when my hit landed (a damage number on my own hits).
 - The start gave a one-line goal, such as "kill the brackenmaw" or "protect the herd".

6. Would I go on?
 Yes, a bit. The brackenmaw hunting the herd was interesting. The fight was too automatic for me to feel I was playing it. I would want to control the swings myself.

7. Answers at pauses
 The game asked no questions at pauses.

## Slot 3: Elementalist, verbatim

REPORT

1. What I did, in order
   frame 0: Sent `help`. The first three tries returned "the game is still being built -- send the same command again". The fourth try worked and showed the command list. Then `start underfall elementalist`. I was at hp 1000. A brackenmaw (m0, 7000 hp) was 90 m away and 7 lakestilt herd animals were about 94-100 m away. The wall line said "ledge 9m in 2m".
   frame 0: `kit` showed 4 attacks (Air ball, Fire pillar 175 dmg, Bolt 45, Cataclysm 190). `task` said "not in a hall".
   frame 159: `do approach m0` walked me forward until a "new" wake (more lakestilt came into view). m0 was 78 m away.
   frame 552: `do approach m0 20s` woke on "the brackenmaw lunges at a young lakestilt 43 m ahead".
   frame 834: `do approach m0 10s` ended "in reach of m0" at 7.2 m. A young lakestilt (c9) lay dead nearby.
   frame 839-879: `raw mmb 5` then `step 40`. Fire pillar hit; m0 went 7000 to 6752 and flinched.
   frame 914: Cataclysm (`raw e`). The reply showed m0 winding up a pounce.
   frame 950: Dodged left, but the pounce still hit me for -150 (hp 850).
   frame 995: Tried fire pillar while in hitstun. Nothing happened.
   frame 1030: Fire pillar again, probably missed, since m0 was at my side at 0.6 m. Dodged back and took a rake for -100 (hp 750, frame 1061).
   frame 1126: `look at m0` set my pitch to -69, so my shots pointed at the ground. I took another -100 (hp 650).
   frame 1171: Took a snap for -130 (hp 520).
   frame 1226: `do retreat m0` walked me back. A "rear-up stomp" with a 48f windup started.
   frame 1280: Cataclysm missed because my look was pitched down at -36.
   frame 1323: Reset look to 90/0 and used fire pillar. It hit for 38 damage (6675 to 6637).
   frame 1366-1484: Tried `do auto m0`, `do dodge l`, `do auto` again. m0 was at 6511/7000 and I was at 520/1000 when I stopped. It was winding up a rake at frame 1484.

2. The moments
   Arrival: I expected a quiet start. I got a wide ledge landscape with a big predator and a herd far off (frame 0). It took about 830 frames of walking to reach the predator (frame 834).
   First sight: At frame 0 the brackenmaw was 89.9 m away and not yet attacking. At frame 552 I saw it lunge at a young lakestilt, and the young one was dead by frame 834.
   First fight: I expected the fire pillar to do real damage. It did 248 at frame 879, then only 38 at frame 1323. I was hit for 100-150 per blow. m0 was only down to about 6511 of 7000 when I stopped, and I was at 520 of 1000.
   First death: did not die.

3. Where I was lost, bored or stuck
   - frames 0-3 of my help attempts: the game said it was still being built, so I just resent the command.
   - frames 159-834: a long walk with nothing to do. I only used `do approach`.
   - frame 995: my attack did nothing during hitstun. I did not know that was the cause until later.
   - frame 1126: `look at m0` pitched my view to -69 degrees and I wasted shots. At frame 1280 the look was at -36 and Cataclysm missed.
   - frames 950 and 1394: I could not tell how to dodge out of an attack. The dodge direction I chose still got me hit at 950, and at 1394 it left me at 0.6 m from the pouncing m0.
   - I did not try Bolt much or the Air ball (rmb). I did not learn what Air ball does (dmg 0).

4. I wish I could ...
   - see which of my attacks actually hit, and for how much. At frames 914 and 1030 I could not tell whether I had missed.
   - keep my aim level when I use `look at`, since it tilted me into the ground (frame 1126).
   - know how much distance a dodge covers, and which direction beats a pounce (frame 950).
   - jump straight to the fight instead of a 800-frame walk (frames 159-834).

5. It would be cool if ...
   - the screen said "your attack missed: target out of reach/aim" when a shot whiffed.
   - the kit said what the Air ball does.

6. Would I go on? Why, or why not?
   Yes, a little. The fight has readable windups, and the "open" tag on m0 told me when it was recovering. I wanted to find out whether Bolt and Air ball combine into something better. But I was losing badly with my first tries, and the long approach walk made the first stretch dull.

7. Answers at pauses
   The game did not ask any pause questions.
