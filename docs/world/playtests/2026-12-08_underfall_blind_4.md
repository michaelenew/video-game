# Blind walk 4 of the Underfall: the hunter, the herd that answers, the take

2026-12-08, fresh session, claude/world-rig = the line (486c5004) + the creature slice (1a72214d) + the
rig's goto fix (9232cb68). `blind-playtester-1/2/3`, prompts exactly `start underfall champion`,
`start underfall bloodmage`, `start underfall dualmage`, in parallel on separate slots. All three audits
passed (only their slot's play tool).

**Did the answer change? Yes, for danger; no, for the goal; and nobody saw the take.** Walks 2 and 3 said
"no goal, no danger, the herd only ran". This time two of three were hurt by something alive and fought for
their lives: the Champion was jabbed and charged by the herd it attacked (245 taken, the leader killed --
"the leader fight had some tension"); the Blood mage found the Brackenmaw, fell to 119 hp and fought it to 65
hp by learning a rhythm ("spike, watch the windup, dodge, spike ... it feel[s] like a comeback") and is the
first tester in four walks to say plainly **"Yes"** to going on; the Dual mage met it and found it "hopeless"
(38 of 7000 a hit). None asked for a goal in the words of walks 2-3; the Champion still "could not tell what I
was doing right or wrong". **The take was seen by no one:** no tester's game reached frame 4800 (they stopped
at 3075, 3861 and 1311), and nothing in any reply before then mentions a lakestilt caught or the herd fleeing
a hunter. Two of three had left the Lip by frame ~900-1800; at 80 s in they would have been fighting, not
watching. A blind tester plays about 1,300-3,900 frames (20-65 s of game time): anything meant to be watched
has to happen inside that, or be where they already are.

| | Champion (slot 1) | Blood mage (slot 2) | Dual mage (slot 3) |
| --- | --- | --- | --- |
| Commands | 22 | 48 | 23 |
| Last frame | 3075 | 3861 | 1311 |
| Nearest the herd | 0.2 m | 43.9 m | 56 m |
| Fought | lakestilts; leader killed ~f3014 | Brackenmaw 7000 -> 65, then out of view | Brackenmaw 7000 -> 6924 |
| Damage taken | 245 (herd jabs and a charge; a fall) | 1425 (Brackenmaw; a 398 fall) | 523 (a 398 fall; a rake) |
| Died | no (lowest 755) | no (lowest 119) | no (ended 477) |
| `eye` / `look` | no / yes | no / yes | no / yes |
| Would go on | "Maybe" | "Yes" | "Slightly" |

**For the rig** (tool faults): `do attack` and `do auto` walk a body off a long drop for 398 with no warning
(goto rehearses its steps; these do not); a hit with no visible source reads "from nowhere you can place,
silently"; the look ends pitched 55-77 deg down after `do attack`; `do attack` takes a Blood mage into melee
when her ranged spike is what works; the score's "landed" counts are still wrong (0 of 10 sword); no kill
line for a body that dies out of view; crowd `new` wakes still cut commands (fixed for goto only).
For the creature lead: "TOPPLED (open!)" read well; the Brackenmaw at 7000 hp against 38 a hit read as
"hopeless" to the Dual mage. For the Underfall lead: the take at ~f4800 is later than any tester stayed.

## Tester 1 (Champion), verbatim

1. What I did, in order
   frame 0: The first `help` replied that the game was still being built. I sent it again and got the command list. I ran `start underfall champion`. I was at -3,23.8 on high ground, with 8 lakestilts about 95 m away. Each one was marked "standing".
   frame 0: `kit` showed Sword (lmb), Spear (rmb), Hammer (mmb), dodge and jump.
   frame 189: `do approach c9` walked me along. I saw a LEADER (c0) and about 17 foes at around 87 m.
   frame 319: Another approach ended in a fall. I took -25 damage from a hard landing.
   frames 384-390: Approach kept stopping on "new" wakes after 3 frames each time. I sent `wake -new` and that fixed it.
   frame 991: Approach ended with "no target" and nothing in view. I turned around, stepped, and still saw no creatures.
   frame 1764: `do goto -6 120` took 708 frames. I arrived among about 8 lakestilts, with c1 at 5 m.
   frame 1793: `do attack c1`. c1 started a jab windup at 1.8 m.
   frame 1829: I took -40 from c1 and was in hitstun. c1 was at hp464.
   frame 1894: I took another -40. c1 was at hp328.
   frame 2369: The leader c0 started a charge windup at 1.3 m.
   frame 2417: I tried `do dodge b` and then attacked. I still took -100 from the charge. c0 was at hp192.
   frame 3014: c0 was "LYING DEAD". It was now shown as "adult". I was at hp795.
   frame 3075: I attacked c1, which was at hp28, and took -40 (hp755).
   frame 3075: `score` showed 10 sword throws with 0 landed, 10 backcuts with 0 landed, and 6 upcuts with 1 landed. It also showed dodges 0 and damage taken 245.

2. The moments
   Arrival: I expected a scene I could look at. I got a text list of 8 small creatures marked "far (standing)" at about 92-101 m (frame 0). The wall line said a 9 m ledge was 2 m ahead.
   First sight: The lakestilts, at about 95 m, ahead and far (frame 0). The leader c0 first showed up at frame 189.
   First fight: I expected to swing the sword and watch the damage. I used `do attack c1` and got "windup jab 36f" at frame 1793. Then I was hit for -40 "from nowhere you can place, silently" at frame 1829. Their HP numbers dropped, but I could not tell which of my swings did it.
   First death: Did not die. The lowest I reached was hp755 of 1000 (frame 3075). The leader was killed at about frame 3014, but I did not see the killing blow.

3. Where I was lost, bored or stuck
   - frames 189-390: Approach kept waking on "new" every 3 frames. I fixed it with `wake -new`.
   - frames 319-991: I walked a long way and lost the herd. After 601 frames the result was "no target", and my view showed nothing. I used `look` and `step` and still saw nothing. I eventually used `goto` to a spot where I had seen them earlier.
   - frames 1793-3075: The `do attack` reflex ran for hundreds of frames without my input. Several results had me facing 60-77 degrees downward (look -55 to -77). I could not tell what the hits were doing. I never used the Spear or the Hammer myself.
   - I found out only at `score` that most of my swings did not land.

4. I wish I could ...
   - See a picture or a map. I was trying to find where the herd went, and I only had text bearings.
   - Know why a swing missed. The score said 0 landed, and I was trying to work out what I was doing wrong.
   - Know where a hit came from. "From nowhere you can place, silently" did not help me dodge.
   - Have a dodge that works against a charge. I dodged back at frame 2417 and still took -100. The score showed dodges 0.
   - Control the attack direction. The look was pointing at the ground, and I wanted it level.

5. It would be cool if ...
   - The game told me the cost of a charge before it hit, with a clear "dodge now" cue.
   - It told me which creature I was killing, and which blow did the damage.
   - The leader's death came with some kind of moment, such as a message or a pause.

6. Would I go on?
   Maybe. The leader fight had some tension: at frame 2369 the charge came with only a 48-frame windup. But I could not tell what I was doing right or wrong. I would continue only if I could learn what my swings were doing.

7. Answers at pauses
   The game did not ask me any questions at a pause.

## Tester 2 (Blood mage), verbatim

1. What I did, in order
   frame 0: Sent `help`. The first two tries returned "game still being built", and the third worked. Then `start underfall bloodmage`. I stood on a high ledge at @-3,23.8 and saw 8 lakestilts about 95 m away. `kit` listed my moves: Rend, Sweep, Black spike (reach 22) and Coagulate.
   frame 189: `do approach c9`. It walked me across the level. Constant "new" wakes kept interrupting, so I sent `wake -new`.
   frame 268: Took -25 from a hard landing, and a brackenmaw (m0) appeared.
   frame 1468: `do approach m0 20s` ran the full 1200 frames and ended with "view: nothing". I lost the brackenmaw and turned around looking for it (frames 1528-1588).
   frame 1761: `do auto` took me down a long drop and cost -398 from the landing. hp was 577. m0 was 25 m away, with 7000 hp.
   frame 1924: `do attack m0`. It started a pounce windup at 6 m. I dodged left (frame 1952).
   frames 2009-2302: I traded melee blows with the brackenmaw. I lost 140, 130 and 100 hp in single hits, and my own hits did very little. hp fell to 389 and its hp stayed at about 6700.
   frame 2380-2593: I retreated, then approached again. It kept winding up (flank snap, stomp, pounce).
   frame 2613: First Black spike (`raw mmb 20`) from about 4 m. It flinched, and my hp went up.
   frames 2651-2931: I held mmb in repeated 24-frame blocks. Its hp dropped from 6500 to 4740. At frame 2931 it was "TOPPLED (open!)".
   frame 2981: I tried Rend and Sweep on the toppled brackenmaw. I got hit for -130 and went back to spikes.
   frame 3173: The brackenmaw got behind me. I used `look at m0` and then dodged back (frame 3212).
   frame 3428: hp fell to 143 after two more hits. I retreated and dodged its pounce at frame 3477.
   frames 3525-3813: Spike spam at 4-5 m. hp climbed from 143 to 584 and the brackenmaw dropped from 3000 to 65.
   frame 3861: After two more spikes the brackenmaw was gone from view. There was no kill message. `score` showed 28 spikes thrown and 23 landed, 7 blows taken and 1425 damage taken. I stopped here.

2. The moments
   Arrival: (frame 0) I expected a normal starting area. I was on a ledge at y45 with a herd of lakestilts far off in a line, and `obs` said every direction was a ledge, with a 9 m drop two metres ahead.
   First sight: (frame 189) 17 foes listed, the nearest at 86 m, plus one at 692 m "far (walking)". The first brackenmaw appeared at frame 268.
   First fight: (frame 1924-2058) I expected Rend to hurt it. Instead the pounce windup came first. After I dodged, I was at 0.4 m and took -140 at frame 2058. My melee did about 112 damage in total (7000 to 6888), and I healed a little from sweeping.
   First death: did not die. My lowest hp was 119 at frame 3428.

3. Where I was lost, bored or stuck
   frames 189-192: "new" wakes cut every `do` command to a few frames. I fixed this with `wake -new`.
   frame 1468: `do approach m0 20s` burned 1200 frames and then reported "view: nothing". I didn't know where the brackenmaw had gone. I turned left and right and found nothing, so I used `do auto`.
   frame 1761: `do auto` walked me off a big drop for -398 hp, with no warning in the reply.
   frames 2009-2300: I didn't understand why melee was losing. I only worked out that Black spike from range was the answer at frame 2613.
   frame 3173: The brackenmaw got behind me while I held mmb. I only noticed from the obs line "R168".
   frame 3861: I couldn't tell whether the brackenmaw was dead or had just left my view. It was at 65 hp, then "view: nothing", and I saw no kill event.

4. I wish I could ...
   - See a plain "m0 dead" message, or a way to ask about a target that isn't in view (frame 3861).
   - Have `do attack` use Black spike by default for a blood mage. It walked me into melee range instead (frame 1924).
   - Be warned before `do auto` or `approach` walks me off a long drop (frame 1761).
   - See my own healing and hp change per action, so I'd know sooner that spikes restore hp (frame 2613).
   - Get a sound or direction hint for a lost target (frame 1468).

5. It would be cool if ...
   - The reply said when the brackenmaw was "TOPPLED (open!)" and what the best follow-up was. I used Rend there and got hit anyway (frame 2981).
   - The 692 m "far (walking)" creatures were explained somehow.

6. Would I go on?
   Yes. The fight became a readable rhythm once I found it: spike, watch the windup, dodge, spike. Healing from spikes made it feel like a comeback. I'd want to know what happens after the brackenmaw is gone, and what the lakestilt herd does.

7. Answers at pauses
   The game asked no questions at a pause.

## Tester 3 (Dual mage), verbatim

1. What I did, in order
   frame 0: `help` first said the game was still being built. I sent it again and got the command list. I ran `start underfall dualmage`. I spawned at hp1000/1000 on a ledge. 8 lakestilts were listed 92-101m ahead.
   frame 0: `kit` showed Storm (lmb, 48 dmg, 7m), Lance (rmb, 40 dmg, 16m), Flurry dash (mmb), Abyss (q), and Judgement (e, 200 dmg, reach 0).
   frame 216: `do goto -3 60` walked me to @2.4,38.3. About 20 lakestilts were visible (hp 120 and 600), ~82m away.
   frame 309: `do approach c9` made no progress. The distance stayed ~83m, with a ledge 10m down ahead.
   frame 321: a big brackenmaw (m0, hp7000) appeared 58m away.
   frame 621: `watch 5s` showed the lakestilts only idling (head-up/head-down). The picture was a lake and cliffs with name labels.
   frame 694: `do attack m0` took me off the ledge. A hard landing cost 25 hp.
   frame 887: another drop cost 398 hp (hp577).
   frame 1005: I was 11.5m from m0.
   frame 1042: m0 wound up a pounce. I dodged back (f1071), then left (f1099). It was then "recovering ... (open)".
   frame 1111-1131: I turned and used Storm. It did 38 damage (m0 6962/7000). My aim was off to the side.
   frame 1151-1171: I used Judgement (e) twice. It did no visible damage, because its reach is 0 and m0 was off-aim.
   frame 1199-1229: I dodged a snap, then used Lance. It did 38 damage (m0 6924).
   frame 1242-1311: I used `do auto`. I took 100 damage from a rake at f1273 (hp477) and was in hitstun. The second rake was winding up, and I dodged at f1311. I stopped there.

2. The moments
   Arrival: I expected a fight to start soon. I got a ledge, a far-off herd, and a stopped clock (f0).
   First sight: the lakestilt herd, "ahead far (standing)", at f0. The brackenmaw at f321 was the first thing that looked dangerous.
   First fight: I expected to hurt it a lot. At f1111-1229 each hit did about 38 of 7000 hp, so it felt hopeless. m0 hit me for 100 at f1273.
   First death: did not die. I ended at hp477/1000.

3. Where I was lost, bored or stuck
   - f309: `approach` did nothing against the lakestilts. I think the ledges blocked it, but nothing told me so.
   - f694 and f887: `do attack` walked me off drops and cost me 25 and 398 hp. I did not expect that.
   - f1111-1171: my look was often 17-30 degrees off the target. `look at` arrives slowly, so Storm and Judgement missed or did little. I could not tell which of them landed.
   - Judgement has "reach 0" and I never found out how to use it.
   - f621: the 5-second watch was just idle animals.

4. I wish I could ...
   - See a hit confirmation or damage number for my own attacks. I had to compare the hp of m0 before and after.
   - Know that a route to the herd was blocked, instead of the distance not changing (f309).
   - Be warned before `attack` walks me off a drop (f887).
   - Tell what each skill does, such as Abyss and Judgement. I never learned that.

5. It would be cool if ...
   - The picture came back automatically each time, since the labels in it were useful.
   - The lakestilts did something, such as flee or charge. They did nothing in the time I watched.

6. Would I go on?
   Slightly. The windup and recovery warnings at f1042 and f1099 gave me something to react to. But I was doing about 0.5% damage per hit, and I didn't know how to do more. I would need to learn how the kit works first.

7. Answers at pauses
   The game asked no questions at pauses.
