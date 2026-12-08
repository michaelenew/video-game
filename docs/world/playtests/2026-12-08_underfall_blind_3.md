# Blind walk 3 of the Underfall (dense layout, true spawn)

2026-12-08, fresh session, line at c89fceaf (dense Underfall: Lip at 45 m, herd ~92 m off, torn rent).
`blind-playtester-1` `start underfall elementalist`, `blind-playtester-2` `start underfall shadowreaver`,
in parallel on separate slots. Both audits passed (only their slot's play tool).

| | Elementalist (slot 1) | Shadow Reaver (slot 2) |
| --- | --- | --- |
| Commands | 14 | 17 |
| Last frame | 3371 | 3323 |
| Nearest the herd | 3.5 m | 0.9 m |
| Fought | yes, no kill (three lakestilts hurt) | yes, no kill (leader to 110 hp) |
| Damage taken | 25 (a fall) | 25 (a fall) |
| Used `eye` / turned the camera | no / once (`look at c2`) | no / no |
| Would go on | "Only a little" | "Somewhat" |

**For the Underfall and creature leads** (both testers, in their words): no goal; the herd "only ran";
"never found a purpose or any danger"; could not tell prey from scenery from enemies; the chase and the
herd scattering were "interesting". Getting down now takes ~1800 frames, against ~3000 in walk 2.

**For the rig** (tool faults, not the level's): `new` wakes cut every approach to a few frames in a crowd
(both found `wake -new` only by trial); the score says 1 of 21 Reaves landed while health fell (the
"landed" count is wrong for herd fights -- second walk running); after a fall the Reaver saw the herd
listed at 650-690 m (to investigate: another group, or a tier read gone wrong); no way to cast a named move
inside `do`; no summary after a long run. Neither tester used `eye`: three walks, no pictures asked for.

## Tester 1 (Elementalist), verbatim

REPORT

1. What I did, in order
   frame 0: sent help. The first reply was a "game still being built" notice. The second gave the command list. Ran list, then "start underfall elementalist". I spawned at -3,23.8 on a ledge, with 8 lakestilts 92 m or more away, all standing.
   frame 0: kit showed 4 buttons. rmb Air ball does no damage. mmb Fire pillar does 175. q Bolt does 45. e Cataclysm does 190.
   frame 225: "do goto 0 60" ended at hp1000. Many lakestilts appeared, including one marked LEADER. Some had hp120 and some hp600.
   frame 386: "do approach c9" got me a 25 hp hard landing from a drop. After it, view was empty.
   frames 696-702: approach woke on every "new" creature, so I only advanced 3 frames at a time. I sent "wake new=off".
   frame 1811: "do goto 0 120" arrived among the herd. The nearest was 3.6 m away.
   frame 1831: "look at c2" worked. "q" as a command gave an error, because keys go through raw.
   frames 1831-2171: "raw q 10", "raw mmb 30", then "do attack c2 5s". c2 dropped to hp373, c4 to 425 and c3 to 347.
   frame 2171: "do auto" gave an error because the arena has no hunter plan.
   frame 3371: two more attack runs of 10s each. I got dragged to -73,174 and chased things. I took no more damage and dealt no more that I could see. Final hp was 975/1000.

2. The moments
   Arrival: Frame 0. I expected a fight or a tutorial prompt. I got a quiet ledge and a list of far-off "standing" lakestilts. I had no goal text.
   First sight: Frame 0, eight lakestilts at 92-101 m. At frame 225 there were 20, with a LEADER among them.
   First fight: Frame 2171. My fire pillar and bolt took hp off c2, c3 and c4. The creatures only ran, and I saw nothing hit back.
   First death: did not die. The only damage I took was 25 from a fall at frame 386.

3. Where I was lost, bored or stuck
   Frames 696-702: "new" wakes cut each command to 3 frames. I fixed it with "wake new=off".
   Frames 1811-3371: I could not tell what the goal was. "task" is hall-only. The lakestilts kept running and I could not tell whether they were prey, scenery or enemies. Attacks mostly missed or fizzled. I did not learn how to aim fire pillar or bolt.
   Frame 1831: I tried "q" as a command, which was an error.

4. I wish I could ...
   - See a goal or objective line at the start, when I did not know what to do in this arena.
   - Learn how aiming works, when my attacks only sometimes landed on running creatures.
   - Have "do attack" tell me whether it hit or missed.
   - Have the obs show the LEADER's role.

5. It would be cool if ...
   - The help text listed the elementalist's combos, or said what Air ball is for, since it does 0 damage.
   - The wake defaults did not spam "new" in a crowd.

6. Would I go on? Why, or why not?
   Only a little. The movement and goto tools work well. But I never found a purpose or any danger in this scenario, so I would need a goal to keep going.

7. Answers at pauses
   The game asked no questions.

## Tester 2 (Shadow Reaver), verbatim

REPORT

1. What I did, in order
   frame 0: first `help` replied that the game was still being built. I sent it again and got the command list. Then `start underfall shadowreaver`. I was at -3,23.8 on high ground (y45), hp 750. 8 "lakestilt" creatures were standing about 92-101 m away. I ran `kit` and saw the moves: Reave, Send shadow, Shuriken, Guillotine and Executioner.
   frame 195: `do approach c9` stopped after a "new creature seen" wake. I was at y36 and the herd was still 86 m off.
   frame 252: `do approach c6` moved only 57 frames before the next "new" wake. 20 creatures were now listed, nearest 81 m.
   frame 342: `do goto 0 120` made me take a fall (-25 hp, "hard landing"). The listed distances then jumped to 650-690 m for a walking herd.
   frame 937: `do approach c9` ran 595 frames and ended with "no target". I was at 35.6,60.5 and the herd was still 656 m away.
   frame 951: `do approach c4` was cut off again by "new" wakes. I then sent `wake -new`.
   frame 1605: `do approach c4` ran 654 frames and I ended up inside the herd, with c4 at 1.3 m and others 3-7 m away.
   frame 1965: `do attack c4` ran 360 frames. c9 dropped to hp50 and c4 to hp390.
   frame 1995: `do attack c9`. The target vanished after 30 frames.
   frame 2475: `do attack near` ran 8s. Hits landed on several lakestilts (c4 down to 320, c3 to 460).
   frame 2502: `do attack c7`. Target gone after 27 frames.
   frame 3102: `do attack c0` (the LEADER). The herd was running away and c0 was at hp110. I ran `score` and it showed 21 Reaves thrown and 1 landed, 25 damage taken, 0 dodges.
   frame 3323: a second `do attack c0` ended with "target gone". Only 2 lakestilts were left on screen. I stopped here.

2. The moments
   Arrival: I expected a fight or a threat nearby (frame 0). What I got was a quiet high ledge with a herd of standing creatures about 90 m away.
   First sight: the creatures were listed at d92-101 and "far (standing)" (frame 0). I had no image until I used `eye`, which I never did.
   First fight: I expected hard hits (frame 1965). I swung at c4 and others and got hp390 on c4 and hp50 on c9. My own hp stayed at 725, and the 25 damage was only from a fall.
   First death: did not die.

3. Where I was lost, bored or stuck
   - Frames 195-951: constant "new" wakes interrupted every approach, so I moved only a few frames at a time. I tried again several times before I found `wake -new`.
   - Frame 342: I guessed goto coordinates (0,120) and fell off a ledge. The later 650-690 m distances may be a different far group. I'm not sure.
   - Frames 1965-3323: I couldn't tell whether I was winning. `score` said 1 of 21 Reaves landed, yet enemy hp dropped steadily.
   - The herd's hp numbers (600, 120, 50) were the only way I could read progress.
   - I never killed anything and never tried Executioner, Shuriken or Send shadow. I used only the auto attack intent.

4. I wish I could
   - See where the herd is going, such as a heading or a short map, when I was trying to reach them (frame 252).
   - Have `approach` keep going through new sightings without my having to turn that wake off (frame 195).
   - Pick a move by name inside `do`, such as `do executioner c0`, when I wanted the big hit on the 110 hp leader (frame 3102).
   - Get a short summary of what happened during a long run, such as kills and damage dealt, when I got "cap" after 480 or 600 frames (frames 2475, 3102).

5. It would be cool if
   - The first view included a picture or a plain sentence saying what the herd is and what I'm meant to do.
   - The game said whether a fall was coming before `goto` took it.

6. Would I go on?
   Somewhat. The chase and the herd scattering were interesting, and enemy hp dropped when I fought. I have no goal and no feedback on whether I'm doing well, so I would want to be told what winning looks like first.

7. Answers at pauses
   The game never asked me a question at a pause.
