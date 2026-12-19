# Blind walk 2 of the Underfall

2026-12-08, fresh session. `blind-playtester-1` with `start underfall champion`, `blind-playtester-2`
with `start underfall dualmage`, in parallel on separate slots. Both audits passed (each used only its slot's
play tool). Both reached the herd (0.5 m and 4.2 m) and fought it; neither died; each took 50 (a fall).

| | Champion (slot 1) | Dual mage (slot 2) |
| --- | --- | --- |
| Commands | 12 | 16 |
| Last frame | 5124 | 5077 |
| Nearest the herd | 0.5 m | 4.2 m |
| Fought | yes, no kill seen | yes, leader 600 -> 306, then gone from view |
| Would go on | "Only a little" | "Somewhat" |

What both said, for the Underfall lead: a long empty walk (~3000 frames by `goto`); no goal; the herd only
ran; no kill message (could not tell dead from gone). Neither turned the camera, used `eye`, or looked
around: nothing in the words invited them to. Rig side: score shows 0 of 13 Sword / 0 of 39 Storm landed
while the target's health fell -- the score's "landed" is wrong or misleading for this fight; to check.

## Tester 1 (Champion), verbatim

REPORT

1. What I did, in order
   frame 0: Sent `help`. The first reply said the game was still being built. I sent it again and got the controls.
   frame 0: `list`, then `start underfall champion`. I was at @-3,22 with 8 or more lakestilts and a LEADER about 330 m ahead. There were ledges 4 m in front of me.
   frame 0: `kit` showed Sword (lmb), Spear (rmb) and Hammer (mmb).
   frame 942: `do goto 0 330 30s`. I took a 9 m drop and a "hard landing" ev, -50 hp, hp 950.
   frame 1425: `do goto 0 330 60s` again. A "new" wake listed the herd about 200 m away.
   frame 3024: Arrived at 0,330. The herd was 20 to 26 m off and showed head-up or head-down.
   frame 3624: `do attack c2 10s`. c2 dropped to hp28. The lakestilts were "running" and sounded swings and windups from behind me.
   frame 4524: `do auto` gave an error, because the hall has no hunter plan. I used `do attack near 15s` and chased them. One was down to hp20.
   frame 5124: `do attack c6 10s`. c6 dropped to hp328. `score` printed 13 Sword throws, 0 landed, and 2 of 13 Backcut and 4 of 10 Upcut landed. It also showed 0 blows taken and 50 damage taken (the fall).

2. The moments
   Arrival: I expected a fight arena. I got a long empty walk, and the herd was 330 m off (frame 0).
   First sight: A list of "lakestilt" creatures at 330 m with hp600, and one with hp120. I only saw them as obs lines, and the first real sighting was at frame 1425.
   First fight: I expected them to fight back. They ran, and I chased and hit them (frame 3624). None of them hit me.
   First death: did not die.

3. Where I was lost, bored or stuck
   frame 0 to 3024: Mostly waiting for `goto` to cover about 330 m. It took about 3000 frames.
   frame 3624 to 5124: Chasing running creatures with `do attack`. I could not tell what the aim of the scenario was. I did not use `task`, `eye` or dodge.
   frame 4524: `do auto` errored, so I had no scripted plan.

4. I wish I could ...
   - Know the goal. I was trying to work out what to do at frame 0, and nothing said.
   - See the herd without walking 330 m.
   - Tell which of my hits landed. I was reading the score, which showed 0 of 13 Sword landed.

5. It would be cool if ...
   The creatures reacted to me, or the start were closer to the action.

6. Would I go on? Why, or why not?
   Only a little. The commands were clear and the numbers were easy to read. But the creatures only ran and I had no goal, so I stopped at frame 5124.

7. Answers at pauses
   The game asked no questions at pauses.

## Tester 2 (Dual mage), verbatim

REPORT

1. What I did, in order
   frame 0: First `help` said the game was still being built. I sent it again and got the controls. I started `underfall dualmage`. I saw a dual mage with 1000 hp, and a herd of "lakestilt" creatures about 330 m ahead, led by a LEADER (c0, hp600).
   frame 0: `kit` listed the buttons: Storm, Lance, Flurry dash, Abyss and Judgement, plus dodge.
   frame 600: `do approach c0 10s`. I ended up in the air at y85. After `step 60` I was on the ground at frame 660.
   frame 681: `do approach c0` again. It woke at once because 10 creatures came into view, about 276 m away.
   frame 1182: `do approach c0 30s` ran 501 frames. A hard landing from a drop cost 50 hp (hp 950).
   frame 3495: `do approach c0 60s`, called twice. I stopped 4.7 m from the leader, with 7 other lakestilt within about 11 m.
   frame 3975: `do attack c0 8s`. The leader's hp dropped from 600 to 448. The herd was running.
   frame 4455: I attacked again. The leader was at 306 hp.
   frame 5077: `do attack c0 15s` ended with "target gone". The leader was no longer listed, and foes went from 10 to 9. A second attack gave `no_target`.
   frame 5077: `score` showed 84 s, 29 Dark auto thrown and 29 landed, 39 Storm thrown and 0 landed, 11 jumps, 0 blows taken, and 50 damage taken, all from the fall.

2. The moments
   Arrival: I expected a fight nearby. I got a long empty run to a herd 330 m away (frame 0). The game started a tiny herd far off and I crossed the map by auto-walk.
   First sight: The herd of 8 to 10 lakestilt with a LEADER, first listed at frame 0 and seen in view at frame 681.
   First fight: Frames 3495 to 5077. I used the auto attack, and the leader's hp fell from 600 to 306 and then it vanished from view. I did not see a kill message.
   First death: did not die.

3. Where I was lost, bored or stuck
   - frame 600: I woke up in mid-air with no idea how I got there. I only had `view: nothing`.
   - frames 681 to 3495: the long walk toward the herd was boring. I could do nothing but wait for a cap or a wake.
   - frame 5077: I could not tell if the leader was dead or had only run off. I tried `score`, which did not say.

4. I wish I could ...
   - Know whether a target died or only left view, because I was trying to finish off the leader at frame 5077.
   - Use the buttons myself instead of only `do attack`, because I never tried Lance, Judgement or Abyss. I did not get to them.
   - See the 39 Storm throws land, because the score said 0 landed and I did not know why.

5. It would be cool if ...
   - The start put me nearer the herd.
   - There were a kill message and a goal shown when the leader is down.

6. Would I go on? Why, or why not?
   Somewhat. The leader was losing hp and nothing hurt me, which was satisfying. But most of the run was walking and waiting, and I could not tell what I had achieved.

7. Answers at pauses
   The game asked no questions at pauses.
