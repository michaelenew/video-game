# Blind walk 5 of the Underfall: the kill in front of them

2026-12-08, fresh session. claude/world-rig = line f40e531e + creatures 48fc3a0c (the first take at f0:
stalk, rush ~f545, kill ~f615, herd bolts ~f734) + engine 6abde8f2 (one Meadow read, hp/mood on records,
sight asks the land) + Underfall 97df386 (spawn on a spur) + rig 4d831f2c. `blind-playtester-1/2/3`, prompts
exactly `start underfall dualmage` / `shadowreaver` / `elementalist`, separate slots. All three audits passed.

**Did they see the kill? No -- and the main reason is the rig, not the level.** All three were told at frame 0
that a brackenmaw was 90 m off "prowl"; two saw it "frozen flat" (the stalk) at f210-438. The rush and the kill
(~f545-615) fell inside long `do approach` runs (f571-723, f346-696, f357-961) that printed nothing until they
ended, and **nothing in the play tool wakes a player for one creature attacking another**: its wakes are about
the player (hit, a wind-up within 10 m of *you*, something new in view, a kill *you* made). Each tester walked
on and met the aftermath 600-1,000 frames later -- "feeding", "dragging its kill", "c9 young LYING DEAD" -- and
none of them said what had happened; the Elementalist asked "what 'frozen flat' means". The Reaver's only herd
reaction was every lakestilt "running" at f975, 240 frames after the bolt. A person at the screen would have
been watching across those 600 frames; the words layer stood between them and it. **Did "no goal" change?
Yes, mostly**: the Brackenmaw became the goal for all three -- two walked to it and fought it (the Reaver to
1979 of 7000, "the windup warnings made the brackenmaw fight readable"), and two of three said "Yes" to going
on. Only the Reaver still asked to "be told the level's goal". Time to first action is still long: the
Elementalist walked ~2000 frames and never got within reach ("mostly walking and losing the target").

| | Dual mage (slot 1) | Shadow Reaver (slot 2) | Elementalist (slot 3) |
| --- | --- | --- | --- |
| Commands | 31 | 24 | 15 |
| Last frame | 2166 | 2221 | 1989 |
| Nearest the Brackenmaw / herd | 0.0 m / 46.5 m | 0.4 m / 43.1 m | 58.4 m / 69.5 m |
| Fought | Brackenmaw, 7000 -> 6269 | Brackenmaw, 7000 -> 1979, then "target gone" | nothing |
| Damage taken | 25 + 402 (falls), 105, a run of -1 "from nowhere" | 25 + 177 (falls), 130 | 25 (fall) |
| Saw the stalk / the kill / the aftermath | stalk f438 / no / f1296 | stalk f210 / no / f1192 | stalk f357 / no / f1566 |
| `eye` / `look` / `watch` | once at f0 / yes / no | no / no / no | no / yes / once |
| Would go on | "Yes, a little" | "Yes" | "Yes, but only a little" |

**For the rig, now:** wake on what happens in view between creatures (a rush, a kill, a herd bolting) and
print it as an event, the way a player would see it; an intent's reply should carry the events seen on the way
even when nothing woke it; `do attack`/`auto`/`approach` still walk off 177-402 m falls with no warning; a run
of "-1 from nowhere you can place, silently" (to find: what is it?); "target gone" does not say died or left;
"no target" when a target leaves view should go to where it was last seen. For the creature lead: the stalk
read as "frozen flat" with no meaning to a newcomer. For the Underfall lead: two to three of the first eleven
commands are spent before time moves; the walk to the Brackenmaw is ~1,500 frames with two falls.

## Slot 1: Dual mage, verbatim

REPORT

1. What I did, in order
   frame 0: The first `help` answered "the game is still being built" and I had to resend it. Then I sent `start underfall dualmage`. It started a Dual mage with 1000 hp on a high ledge. Brackenmaw (m0, 7000 hp) was about 90m away. A herd of lakestilts was far off.
   frame 0: `kit` listed Storm (lmb), Lance (rmb), Flurry dash (mmb), Abyss (q), Judgement (e) and dodge. `eye` showed a picture with name labels on the far creatures.
   frame 201: `do approach m0` took me toward the boss. It was interrupted by a flood of "new" events from lakestilts.
   frame 435: A second approach left me at about 93m with the boss no longer in view.
   frame 438: `do auto` ran. I saw m0 at 81m, frozen flat.
   frame 571: A fall from a ledge woke me with -25 ("hard landing").
   frame 729: I turned off the "new" wake with `wake -new` because it kept waking me every few frames.
   frame 1039: The approach ended with "no target". I looked around with `look 80` at frame 1099 and saw only distant lakestilts.
   frame 1296: `do auto` ran again. A second fall cost -402 (hp 573). m0 was 39m away and "feeding", and a dead "young" lay near it.
   frame 1579: `do approach` brought me to 6m. m0 began a pounce windup (30f).
   frames 1587-1595: I dodged back (s+dodge), then right (d+dodge).
   frame 1620: I held Lance (rmb) and the pounce landed near me.
   frame 1638: I dodged back and used Storm. m0 was "recovering (open)" and Storm did -52 to it.
   frame 1658: I used Judgement (e). m0 lost 52 more. It was behind me, bearing L164.
   frame 1688: I turned with `look at m0` and used Storm twice.
   frame 1726: A haunch swing hit me for -105 (hp 468).
   frame 1880: A rear-up stomp windup (48f) began.
   frame 1964: m0 was "recovering (open)" and I attacked.
   frames 1966-2129: I kept using `do attack`. Many "-1 from nowhere you can place, silently" hits drained me (hp 451 to 431).
   frame 2166: Ended with m0 at 6269/7000 and me at 431/1000. A rake windup was starting.

2. The moments
   Arrival: I expected a fight to start soon. At frame 0 I was on a high ledge with the boss 90m away and a huge lake-and-stone view. The approach took about 1500 frames of walking, with falls on the way.
   First sight: At frame 0 the eye image showed a bowl-shaped cave with turquoise water and the labels "LAKESTILTS x30 FAR 443M" and "BRACKENMAW 110M". I expected the boss to be in front of me, but it was off to one side (R6).
   First fight: At frame 1579 the boss was at 6m with a pounce windup. I expected my dodge to avoid it, and I did not take that hit. My first damage landed at frame 1638 when it was "open", and Storm did 52. After that I was hit for 105 at frame 1726.
   First death: did not die. I was at 431/1000 hp when I stopped.

3. Where I was lost, bored or stuck
   - frames 201-729: "new" wakes interrupted every approach after a few frames. I fixed it with `wake -new` at frame 729.
   - frame 1039: the approach said "no target" after the boss went out of view. I tried `look`, then `auto`, which worked.
   - frames 1966-2129: I took repeated "-1 from nowhere you can place, silently" hits. I could not tell what they were (some kind of damage over time, or the lakestilts). I also could not tell why my attacks were doing so little to the boss. It lost only about 730 hp over my whole fight.
   - frames 1658-1688: I used Judgement (reach 0) with the boss behind me and I could not tell whether it hit. The attacks seem to need me to face the boss, and my look often pointed at the ground (pitch -58 to -79).
   - The two long falls (-25 at frame 571, -402 at frame 1296) came from auto and approach, with no warning.

4. I wish I could ...
   - Skip the very long walk to the boss. I was trying to get to the fight and spent about 1500 frames walking.
   - See my facing and the boss's bearing at the same time, because I kept attacking while facing the wrong way.
   - Know what the silent -1 damage was.
   - Know how much damage each of my attacks did to the boss.
   - Have the `do attack` intent keep facing the boss with a level pitch.

5. It would be cool if ...
   - The reply said when a long fall is about to happen on an approach path.
   - The obs marked "open" windows more clearly, so I knew when to commit to Judgement (dmg 200).

6. Would I go on?
   Yes, a little. The boss telegraphs its windups (pounce, rear-up stomp, rake) and I could dodge the first pounce. But my damage seemed tiny against 7000 hp, and I did not understand the chip damage. I would want to understand those two things first.

7. Answers at pauses
   The game did not ask any pause questions.

## Slot 2: Shadow Reaver, verbatim

REPORT

1. What I did, in order
   frame 0: The first `help` replied that the game was still being built. I sent it again and got the controls. `list` showed the fights and arenas. I started `underfall shadowreaver`. A brackenmaw (hp 7000) was about 90 m away. Seven or more lakestilts stood in the distance.
   frame 0: `kit` listed the buttons: Reave (lmb), Send shadow (rmb), Shuriken (mmb), Guillotine (q), Executioner (e), and dodge.
   frame 210: `do approach m0 10s` woke on "new" sightings of the brackenmaw and lakestilts. I was at a ledge edge, 81 m from the brackenmaw.
   frame 346: Another approach took a fall, hp 725/750, and the brackenmaw was out of view.
   frames 696-975: I tried approaching lakestilts c5 and c0. The wakes were short, 3 frames each. The lakestilts then ran away from me, 95 m off.
   frame 978: I sent `wake -new` to stop the sightings from interrupting me.
   frame 1192: `do auto m0 40s` brought a hard landing for -177 (hp 548). The brackenmaw was 33.7 m away, "dragging its kill". A dead "young" lay nearby.
   frame 1417: The brackenmaw wound up a pounce at 6.5 m.
   frames 1445-1473: I dodged left, then back. It ended up at 0.4 m, "recovering pounce (open)".
   frame 1677: `do attack m0` landed Reaves. The brackenmaw fell to 5827/7000, then wound up a rear-up stomp.
   frame 1680: I dodged back.
   frame 2010: Attacking again brought it to 1979/7000. It wound up a snap and I dodged back.
   frame 2031: A swing hit me for -130 (hp 418).
   frame 2221: `do attack` ended with "target gone". The brackenmaw was no longer listed. I did not see a kill message.
   frame 2221: `score` reported 24 Reaves thrown, 23 landed, 3 dodges, 332 damage taken, and 37 seconds in all.

2. The moments
   Arrival: I expected to land in a fight. I arrived alone on a ledge at frame 0 with the brackenmaw 90 m away and a herd of lakestilts. The level has big drops.
   First sight: Frame 0 showed the brackenmaw at 90 m, bearing R6, "prowl". I did not stop to look at it. I walked toward it.
   First fight: Frame 1417 to 2221. I hit the brackenmaw from 7000 down to 1979 hp. I took one blow (-130) at frame 2031. I dodged its windups at frames 1445, 1680 and 2010.
   First death: Did not die. I ended at hp 418/750.

3. Where I was lost, bored or stuck
   - Frames 210-975: Approach kept waking on "new" creatures, and I could not tell where I was heading. I tried approaching lakestilts, and they ran off. `wake -new` fixed it at frame 978.
   - Frame 1445: I dodged left and ended up 2.8 m from the brackenmaw. I could not tell what the dodge had done.
   - Frame 2221: "target gone" did not say whether the brackenmaw was killed, fled or went out of view. `obs` showed only the dead young.

4. I wish I could ...
   - Know whether a target died or left. I was trying to finish the fight at frame 2221.
   - See what is dangerous before a fall. I took -25 at frame 346 and -177 at frame 1192 with no warning.
   - Be told the level's goal. I had no idea what to do at the start.

5. It would be cool if ...
   - The reply named the kill, for example "m0 died", when the target disappears.
   - There were a map or compass bearing to the brackenmaw from the start.

6. Would I go on?
   Yes. The windup warnings made the brackenmaw fight readable, and I took its health down to 1979 without dying. I would want to know whether it died. I would also want to learn Executioner, Shuriken and Send shadow.

7. Answers at pauses
   The game asked no questions at pauses.

## Slot 3: Elementalist, verbatim

REPORT

1. What I did, in order
   frame 0: Sent `help`. The first two tries returned a "game is still being built" message. Then I started "underfall elementalist". I saw the brackenmaw m0 (7000 hp) about 90 m away and seven lakestilt about 94 to 101 m ahead. I stood at a ledge edge.
   frame 0: `kit` showed four buttons: rmb Air ball (dmg 0), mmb Fire pillar (175), q Bolt (45), e Cataclysm (190). `task` said "not in a hall".
   frame 215: `do goto -21 60`. I dropped off a ledge and took a hard landing for 25 damage (hp 975).
   frame 357: `do approach m0`. Several creatures came into view, including a "LEADER" c0, and m0 showed as "frozen flat".
   frame 961: `do approach m0` again. It ended with "no target" and nothing in view, so I had lost the brackenmaw.
   frame 981: I looked around. Only far lakestilt, about 670 m away and walking, were listed.
   frame 1341: `watch 6s` showed nothing new.
   frame 1560: I guessed where m0 was and used `goto -12 110`. I saw the LEADER and other lakestilt about 100 m away.
   frame 1566: m0 reappeared at 64 m, "feeding". A dead "young" creature, c9, lay next to it.
   frame 1659: I approached m0 and got to 58 m. It was still feeding.
   frame 1959: I used `goto 50 110`. The pack was now 86 to 96 m away. I had lost m0 again.
   frame 1989: I turned to look back. Only far lakestilt, 600 m away, were visible.

2. The moments
   Arrival: At frame 0 I expected to see one big monster nearby. I saw m0 at about 90 m and a herd of lakestilt at about 95 m. The scene was set, but nothing was close.
   First sight: m0 brackenmaw at frame 357, "frozen flat" at 67 m. At frame 1566 it was "feeding" on a dead young creature.
   First fight: Did not happen. I never got within attack reach, and I never used an attack.
   First death: Did not die. My only damage was the 25 from the fall at frame 215.

3. Where I was lost, bored or stuck
   - Frames 961 to 1341: `approach` quit with "no target" once m0 left the screen. I tried turning and `watch`, and found nothing.
   - Frames 1560 to 1989: I walked toward m0 repeatedly and lost sight of it each time. I had to guess its position from old bearings.
   - Distances were long, and the lakestilt kept showing up at 600 m or more.

4. I wish I could ...
   - Track a target I had lost, for example "go to where m0 was last seen", when `approach` quit.
   - See a compass or map of where the big monster is, because I was guessing from bearings.
   - Turn in place at the start and learn what the lakestilt and the LEADER do.

5. It would be cool if ...
   - The game told me why the lakestilt matter.
   - The game said what "frozen flat" means.

6. Would I go on? Why, or why not?
   Yes, but only a little. I'd want to reach the brackenmaw and try the fire pillar. So far about 2000 frames had gone by with no action, and that was mostly walking and losing the target.

7. Answers at pauses
   The game asked no questions at pauses.
