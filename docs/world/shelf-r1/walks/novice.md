### slot 1: shelf
- **Sight mode**: both
- **Tester model**: haiku
- **Played**: 36024 frames = 600 s of game time (10:00), 198 commands; began 23:14:51, ended 23:21:12 (log time).
- **Started**: `start shelf novice`
- **First looked**: f0 `obs`; f22 `look round`; f22 `look +89`; f142 `obs`
- **First went**: f142 `do goto -24 40 90s`; f232 `raw w 90`; f486 `do goto -34 34 40s`; f674 `do goto -34 34 40s`; f731 `do goto -36 30 20s`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1040 @-42,29 y36; f3230 @-30,66 y9; f6228 @-90,97 y1; f9774 @-65,100 y1; f11159 @-31,71 y1; f13959 @42,195 y-1; f36024 @-326,580 y190
- **Farthest from the start**: 550 m at f480; ended 302 m from the start at f36024 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f674 `lure seen: the cart's trail`; f674 `lure seen: the hulk's roof`; f1184 `lure reached: the hulk's roof`
- **Stuck / refused**: f142 `goto -24 40 90s` -> error unknown_command: no command `goto` -- `help`; f142 `do goto -24 40 90s` -> error not_walkable: -24,40 cannot be reached on foot: walking stops 32 m short of that place: a drop of 154 m lies across the way. That is the limit of walking over this ground, not of your class -- `obs` and `look round` say what is round you; other places can still be gone to; f679 `take spear` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f736 `take mail coat` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f1040 `take mail coat` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f1835 `take salve` -> error nothing_near: nothing within reach -- walk to a `loot` line from `obs` (within 3 m) and `take`; f7504 `get away 20s` -> woke: cannot t=7504 ran=637f hp=760/1000 foes=9 nearest=b2@6.1m why="nowhere further from b2 on ground you have seen: the nearest higher ground you have seen within 9 m is 7.9 m up (a held jump makes 4.0 m)" run=r1 pic=73; f9933 `get away 25s` -> woke: cannot t=9933 ran=0f hp=601/1000 foes=3 nearest=b16@1.5m why="nowhere further from b16 on ground you have seen: seen ground 0.6 m up within 9 m is in a held jump's reach (4.0 m)" ... +4 more
- **Stalls** (within 4 m for 15 s or more): f5821-f6867 (17 s) at -89,96; f28524-f36024 (125 s) at -326,580
- **Deaths / put back**: none
- **Last reply** f36024 after `wake +dealt`: (no woke line)
- **What it said it wanted** (its words):
  - - ...see my hp coming back: I wished for natural regeneration after fights (hp stayed at 760 and then 11 for ~23000 frames).
  - - ...know which creature is hitting me from behind: at frames 9800-10124 I could not see the four-legged attacker and had to guess.
  - - ...ask the bot to route around a known brackenmaw: at frames 11603 and 10661 `goto` walked me into its pounce range.
  - - ...pick up the wreck's remaining 3-4 items (they stayed "out of sight" every time I looked; I never found the rest of the salves).
  - - ...climb the mountain: at frame 27740 `climb mountain` said the steps end, and jumping at the wall (frame 27804) did not help.
- **Why it said it stopped** (section 3b):
  - frame 36024: at (-326,580) y190, in a dead-end gap between mountain walls. Hp 11/1000, spear with 12 blows, no armour, no salves. The reason: the game reached 10:00 of session time (the required 36000 frames). Category: "something else" (time reached, character alive but nearly dead and boxed in).
  - What I still wanted to do next: find a way up the mountain and past the lid hole (not found: the mountain steps end, I only found a dead end); find healing (the only heal I found was drover's salve, from the wreck area); fight the brackenmaw-free creatures for loot; explore the plateau at y190-201 more and the waterfall top. Stopped by: the time limit, and no safe route left from the dead end (the bot reported no route).

#### The walker's own report

```
REPORT

1. What I did, in order
   frame 0: `start shelf novice`. Woke on splintered boards at (-24,574) y190, facing 180. Wreck (caravan wagon) at d540 R89. Ran `help` first.
   frame 22: `look round`; the view shows mountains, ledges, and far ground. Nothing of the wreck in view yet.
   frame 142: turned to 269 (`look +89`), stepped 120 f. No wreck visible. `gear` = bare hands.
   frame 232-327: `raw w` walked me off a ledge; I fell into a chasm (y190 to y150). Woke "new": lakestilt herd at d420, then a brackenmaw (7000 hp) at d445.
   frame 480: fell and landed at (-21,24). Wreck now d17 behind me at (-34,34).
   frame 486-674: `do goto -34 34` (interrupted once by a new herd sighting, then arrived at 674). Loot seen: boiled jerkin, wheelwright's maul, guard's spear, mail coat.
   frame 679: `take jerkin` (worn; turns 25%).
   frame 731: `take spear` (guard's spear, 45 blows). Wasted frames 709-976 idle (step 240, no purpose).
   frame 1040-1064: walked to mail coat (-45,29), took it (50% turn, ~600 dmg); the jerkin was set down.
   frame 1184-1808: looked round, watched 600 f; nothing happened near the wreck; brackenmaw and herd at 70-100 m.
   frame 2011-2035: `take salve` failed (no salve in reach). Looked round, nothing found.
   frame 2166: `fight c9` (bot walked me into the lakestilt herd, LEADER among them). Then at 2424 a brackenmaw lunged at a lakestilt 62 m ahead; I stepped away with `get away from m0` (frame 2491).
   frame 2533: found "pot of drover's salve" at (-33,55) and took it (salves 1/2).
   frame 2706-3186: `go waterfall` (bot left me at -25,68); a four-legged 0.6 m creature (b1) came into view; watch 480 f: nothing.
   frame 3236: second pot of drover's salve at (-32,65) taken (salves 2/2).
   frame 3441: a two-legged 5 m creature b18 standing at d41. Watched; it stayed still.
   frame 3804: `fight b18` started; the brackenmaw was feeding 41 m away; I stepped away (3875).
   frame 4593: `go waterfall` again (routes past brackenmaw), arrived by frame ~4635 near (-39,74).
   frame 4635-5463: `fight b1` (0.6 m four-legged, 293 hp): KILLED at frame 5463, my hp unchanged at 1000 (first kill).
   frame 5535-6841: fights with six-legged crawlers b0 (legless, 262 hp) and b32 (six-legged 6 m, 1148 hp) and b29 (1067 hp), plus a four-legged attacker from behind. Armour (mail) reduced to 0 by frame 6699. Salve used at ~6030 (804 to 1000) and at ~6700 (463 to 813). b32 KILLED at frame 6841, hp 813.
   frame 6867-7733: fled ("get away"), hp 760; bot stopped at "cannot" (no further ground). Ran 'score' at 7733 (it said the replay does not reproduce).
   frame 8173-8233: `climb lid hole` stopped at a 9 m step; tried jumps (`raw w+jump`), no climb.
   frame 8427-9638: `do goto -36 36`, then `go crag`-style walking into the lake basin; `fight b0` at 9638 (legless crawler) KILLED at frame 9638, hp 760.
   frame 9774-10124: `fight b28` / `fight b16` (six-legged 4 m, 855 hp) while a four-legged spitter b8 (921 hp) hit me from behind. hp 760 down to 442. Used `raw s+d` and `get away` to break off (10184-10446).
   frame 10607-10633: took the third drover's salve at (-24,77) right next to the brackenmaw (salve 1/2 again after 0).
   frame 10661-12979: brackenmaw pounces, snaps and haunch swings repeatedly, I dodged (`do dodge l`/`b`), swam along the lake shore (raw a+w). Hits of 150 at frames ~10,700, 11059, 11721, 12601 (hp 642 down to 492, 342, 192, 11). Salve used at frame 11219 (292 to 642).
   frame 13659: `get away from m0` finally took me out of its sight at hp 11. No healing ever happened without a salve (hp stayed at 11 from 12979 to 36024).
   frame 13959-16821: waited, then `go crag` (the bot ran me 2838 f to (29,364)).
   frame 17286-18660: `go waterfall` twice; arrived at the waterfall foot at (14.5,547) by frame 18660. Looked round: stepping stone discs over water, a stone roof overhead.
   frame 22284: `climb waterfall` (3600 f cap): climbed to y116.7 on a high ledge at (-24.7,551).
   frame 25501: `climb lid hole`: climbed 84 m in 35 steps, to y201 m, past the lid hole top (y190). Plateau with distant mountain.
   frame 27740: `go mountain` to the mountain base (-324,544). `climb mountain`: no step (the mountain is a wall).
   frame 27804-28524: jumped, walked along the mountain base; ended in a dead-end gap at (-326,580) y190.
   frame 28524-35724: `watch 60s` twice and then `watch 60s every 60s`; nothing near me.
   frame 36024: 10:00 reached. `kit`, `save /tmp/claude-0/s/216787775316/scratchpad/shelf-novice.tape` (saved), `wake +dealt` (listed wake reasons).

2. The moments
   Arrival: frame 0 (the Underfall, shelf novice, on boards at (-24,574)).
   First sight: frame 0 (the wreck "540 m R89" in the first reply; the wreck itself first seen as "wreck ... d17" at frame 480).
   First fight: frame 4635-5463 vs a six-legged/four-legged small creature b1 (0.6 m). Killed at frame 5463, no damage taken. (Earlier, frame 2166 and 3804, I was walked toward a herd and a brackenmaw but did not fight.)
   First death: did not die. hp 11/1000 at frame 36024 (the lowest I got was 11 at frame 12979).

3. Where I was lost, bored or stuck
   frame 232-327: walking with `raw w` off the ledge; I fell into a chasm and did not know where I was until the wake.
   frame 709-976: stepped 240 frames doing nothing, waiting for an unknown moment. Wasted.
   frame 2011-2035: `take salve` failed; I looked round and found nothing, not knowing where the wreck's other 3-4 items were.
   frame 3186 and 3441: `watch` for 480 f and 360 f with no event. Boring.
   frame 5535-6841 and 9774-10124: long grinding fights with no armour and no healing; hard to see which creature was hitting me (the four-legged one from behind, the spitter b8).
   frame 10661-12979: the bot's `goto`/`get away` kept walking me toward or along the brackenmaw; it pounced four times. Stuck against walls and water ("nowhere further from m0 on ground you have seen").
   frame 8173-8233 and 27740: `climb` stopped at steps; I could not find the route up (mountain and lid hole).

3b. Where I was when I stopped, and why I stopped
   frame 36024: at (-326,580) y190, in a dead-end gap between mountain walls. Hp 11/1000, spear with 12 blows, no armour, no salves. The reason: the game reached 10:00 of session time (the required 36000 frames). Category: "something else" (time reached, character alive but nearly dead and boxed in).
   What I still wanted to do next: find a way up the mountain and past the lid hole (not found: the mountain steps end, I only found a dead end); find healing (the only heal I found was drover's salve, from the wreck area); fight the brackenmaw-free creatures for loot; explore the plateau at y190-201 more and the waterfall top. Stopped by: the time limit, and no safe route left from the dead end (the bot reported no route).

4. I wish I could ...
   - ...see my hp coming back: I wished for natural regeneration after fights (hp stayed at 760 and then 11 for ~23000 frames).
   - ...know which creature is hitting me from behind: at frames 9800-10124 I could not see the four-legged attacker and had to guess.
   - ...ask the bot to route around a known brackenmaw: at frames 11603 and 10661 `goto` walked me into its pounce range.
   - ...pick up the wreck's remaining 3-4 items (they stayed "out of sight" every time I looked; I never found the rest of the salves).
   - ...climb the mountain: at frame 27740 `climb mountain` said the steps end, and jumping at the wall (frame 27804) did not help.

5. It would be cool if ...
   - the brackenmaw could be seen as a threat zone on the map, and `goto` avoided it.
   - the wreck's loot list said where the far items were (the "4 things lie about it out of sight" line did not say what they were).
   - a hint showed how to heal besides salves (a 'rest' or a shrine).
   - the `score` replay line worked (it said "DOES NOT REPRODUCE" at frame 7733).

6. Would I go on? Yes, a little: the stepped crags and the plateau at y190-201 (frames 25501-27740) were the most interesting things I found, and I want to see the lid hole and the top of the mountain. But with 11 hp and no salves, the next fight would probably end the run, so I would plan carefully (find salves first, avoid the brackenmaw, use the climb routes that worked: the waterfall climb at frame 22284 and the lid hole climb at frame 25501).

7. Answers at pauses: the game did not ask a question at a pause.
```
