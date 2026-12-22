# Shelf round 1: the two blind walks

### slot 1: shelf
- **Sight mode**: both
- **Tester model**: haiku
- **Played**: 36091 frames = 602 s of game time (10:01), 252 commands; began 23:03:12, ended 23:12:51 (log time).
- **Started**: `start shelf`
- **First looked**: f0 `obs`; f22 `look round`; f22 `look -90 -20`; f322 `watch 5s every 5s`
- **First went**: f472 `raw w 60`; f2652 `raw w 90`; f3726 `raw w 150`; f5781 `raw w 200`; f6031 `raw w 250`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f5781 @-325,485 y190; f12024 @-21,24 y45; f16217 @-1,117 y-1; f17721 @33,104 y1; f19898 @82,70 y3; f32135 @139,666 y-1; f36091 @115,688 y-1
- **Farthest from the start**: 555 m at f11276; ended 180 m from the start at f36091 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f12024 `lure seen: the hulk's roof`; f13488 `lure seen: the cart's trail`; f15864 `lure reached: the cart's trail`
- **Stuck / refused**: f496 `go down 40s` -> error no_target: there is no lower place you have stood on -- `go <x> <z>`, or a name from the `landmarks:` line; f1866 `go mountain 60s` -> woke: unseen t=1866 ran=1370f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=7; f2508 `go mountain 90s` -> woke: unseen t=2508 ran=578f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=10; f2562 `go mountain 90s` -> woke: unseen t=2562 ran=0f hp=1000/1000 why="the way there is not all on ground you have seen; look round first"; f5557 `go lid hole 120s` -> woke: unseen t=5557 ran=710f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=23; f6946 `go lid hole 120s` -> woke: unseen t=6946 ran=315f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=28; f7270 `go lid hole 120s` -> woke: unseen t=7270 ran=300f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" run=r1 pic=30; f7294 `go lid hole 120s` -> woke: unseen t=7294 ran=0f hp=1000/1000 why="the way there is not all on ground you have seen; look round first" ... +10 more
- **Stalls** (within 4 m for 15 s or more): f2652-f3576 (15 s) at -238,586; f11880-f12984 (18 s) at -23,22; f13008-f14138 (19 s) at -19,25; f33667-f36091 (40 s) at 115,688
- **Deaths / put back**: none
- **Last reply** f36091 after `score`: (no woke line)
- **What it said it wanted** (its words):
  - - I wish I could keep my camera level when I attack. Doing "do attack" kept pitching my view to -50..-70 at small targets, so swings went into the ground.
  - - I wish I could get out of deep water when "get away" and "go" say nothing is reachable (frame 32219).
  - - I wish hp came back. It stayed at 648 from 17858 to 19883 and at 483 from 32135 to 36091.
  - - I wish I could tell where the Brackenmaw is from a distance (frame 14108: it came back to 70 m several times without warning).
  - - I wish the climb bot could use the stepping stones (blue cylinders) to get up the 4.1 m ledge (frame 23584).
- **Why it said it stopped** (section 3b):
  - frame 36091: standing on the shore area at (114.9,687.9), hp 483/1000, looking at the horizon. Reason: the game's minimum session time (10:00) reached, and I had nothing I wanted to do that was safe to start. Choice: "nothing left I wanted to do" for now, not dead, not an ended game.
  - What I still wanted to do next: fight a lakestilt herd in shallow water with the spear and hammer properly (the spear had no clear hit in my tries); climb the crag or another steep wall with a stair of ledges; find where the Brackenmaw sleeps; find how hp recovers (it did not in 300 frames at 18159). Stopped by the time limit and by low hp.

#### The walker's own report

```
REPORT

1. What I did, in order
frame 0: start shelf. Champion at the climb-out (-24,574) on the roof, facing west. Looked around, obs, look round. Nothing alive in view, only a blue cylinder I took to be a stepping stone (the sound cue says "step stone").
frame 322-382: looked down and sideways; nothing alive, just stone and terrain.
frame 412-472: turned and walked forward (raw w); only the blue stone and a rock wall.
frame 496-1866: "go mountain" bot walked me about 1370 frames to a flat plain. Bot refused "unseen" ground until I looked round.
frame 2508-2676: "go mountain" again, saw a cliff drop on the right, walked on by hand.
frame 3576: watch 15s, nothing moved. Empty world.
frame 4468: arrived at the big mountain (climb/go bot). Frame 4678: climb stopped: the steps end, target 82 m higher.
frame 4823: a "lid hole" landmark came into view 620 m off; went to it, arriving at frame 11276 (lid hole, terraced crater walls).
frame 11330-11460: looked down into the crater and walked forward off the edge; fell from y190 at frame 11460 to landing at y45 at frame 12000. hp stayed 1000/1000 (no fall damage seen).
frame 12026: on the crater floor a herd of about 20 "lakestilt" (in water) and a "LEADER" appeared; the herd bolted when I came close.
frame 13008: a Brackenmaw (m0, hp 7000) first came into view at 70 m, "prowl". It kept reappearing around the lake for the rest of the session. I used get-away to stay ~40-70 m from it (frames 14108, 14630, 14827, 16644, 16809, 19858, 20463).
frame 14466-14610: a Brackenmaw came to 19 m (14610); I fled (14630).
frame 14466-14550: fell through a gap/pit, landed at y9, hp 1000.
frame 16062-16251: fought a crawler (b5) in the lake shallows. Hit for -31 (16251). Killed nothing there.
frame 16869-17296: fought a four-legged creature (b17, 345 hp) with the sword; it was reduced to 9 hp by 17233 and I left it nearly dead several times. Took hits from a larger four-legged spitter (b14, 1542 hp, "spew", -79 at 17625, -79 hit at 17280).
frame 17858: KILL 1: six-legged creature b26 (0.7 m) with the sword.
frame 19246-19383: a many-legged crawler (b19) took 4 sword hits, killed around 19483-19877? No: b19 was still alive (57 hp) at 19246 and I broke off at 19858 when b14 was near.
frame 19858-20354: fought b27 (six-legged, 0.4 m) with the sword, plus raw rmb (spear windup, recovery, first use, no hit) at 19971-19997.
frame 20354: KILL 2: b27 (six-legged, 0.4 m) with the sword.
frame 20463: got away from Brackenmaw (70 m).
frame 21000-23034: "go crag" bot, long walk (2299 frames). Arrived in a new area at 23034 (lakestilt herd 480 m, Brackenmaw 220 m).
frame 23088-23584: tried "climb crag": climb stops at a 4.1 m step; a jump (raw w+space) did not get me up. Tried stepping on a blue stone at the wall base: no.
frame 23584: "go c29" (lakestilt in deep water) bot said it needs swimming; a 90 s go ran 5400 frames to frame 28984 (at 275,510).
frame 29008-31248: "do approach c28" bot 2240 frames to the water edge; herd bolted (31781).
frame 32099-32187: fought lakestilts in deep water: hit c21 with sword (64 dmg), used hammer (mmb) raw; took a -40 jab from c21 (32135). The LEADER (c20) charged at me (charge windup 48f at 32159). Dodged right (32219, do dodge r).
frame 32219-32649: got stuck over deep water: "free air" at y -1.3, "get away" and "go" refused, raw w/a/s/space did nothing visible for ~400 frames.
frame 32709-32943: "a+w" moved me; then "go 120 640 swim 40s" took me out of the water (32943, ground).
frame 33117-33691: walked (raw w) on land between the water and wall, looked round.
frame 33691-36091: watch 40s every 20s, nothing attacked me. Stopped at frame 36091 (10:01 game time).
frame 36091: looked up (look 0/40) and ran "score": 23 falls, 22 blows taken, 1171 damage taken, 2 kills (b26, b27 by my own count: the score screen does not list kills).

2. The moments
Arrival: frame 0 (start shelf, on the roof at -24,574).
First sight: frame 322 (a blue stone and rock terrain; no creature yet). First creature: frame 12026 (lakestilt herd and LEADER, from the crater floor).
First fight: frame 16062-16251 (crawler b5 in the lake shallows; first hit on me -31 at 16251). First real fight with a plan: frame 16869 (b17).
First death: did not die. Lowest hp: 483/1000 at frame 32135 and held there to the end.

3. Where I was lost, bored or stuck
- frame 1866-4468: the "go mountain" bot kept stopping with "unseen" and needed me to look round or walk by hand; I walked a lot by raw w.
- frame 4678: climb to the mountain stopped at the end of the steps (82 m higher, no jump within reach).
- frame 11330-12000: stepped off the crater edge by accident (raw w) and fell 145 m; no damage, but unplanned.
- frame 14108-20463: repeated Brackenmaw scares. I could not learn where it was; "get away" and "look at m0" were the tools I used.
- frame 16869-19858: the attack command (do attack) kept dropping my view to the ground (look pitch -50 to -70) so my hits missed; I had to set "look <yaw> <pitch>" and raw lmb by hand.
- frame 23088-23584: climb crag was blocked by a 4.1 m ledge and a jump did not reach it.
- frame 32219-32649: stuck over deep water in "free air" for about 430 frames; no movement answer until I moved sideways (a+w) and then used go ... swim.
- frame 33691-36091: nothing much happened; I waited (watch) to reach 10 minutes.

3b. Where I was when I stopped, and why I stopped
frame 36091: standing on the shore area at (114.9,687.9), hp 483/1000, looking at the horizon. Reason: the game's minimum session time (10:00) reached, and I had nothing I wanted to do that was safe to start. Choice: "nothing left I wanted to do" for now, not dead, not an ended game.
What I still wanted to do next: fight a lakestilt herd in shallow water with the spear and hammer properly (the spear had no clear hit in my tries); climb the crag or another steep wall with a stair of ledges; find where the Brackenmaw sleeps; find how hp recovers (it did not in 300 frames at 18159). Stopped by the time limit and by low hp.

4. I wish I could ...
- I wish I could keep my camera level when I attack. Doing "do attack" kept pitching my view to -50..-70 at small targets, so swings went into the ground.
- I wish I could get out of deep water when "get away" and "go" say nothing is reachable (frame 32219).
- I wish hp came back. It stayed at 648 from 17858 to 19883 and at 483 from 32135 to 36091.
- I wish I could tell where the Brackenmaw is from a distance (frame 14108: it came back to 70 m several times without warning).
- I wish the climb bot could use the stepping stones (blue cylinders) to get up the 4.1 m ledge (frame 23584).

5. It would be cool if ...
- the bot's attack kept the camera on the target at the height of its body;
- a kill (or a hunt) list showed in "score", since score showed falls and blows but not kills;
- the herd and the Brackenmaw showed up on a small map or a compass, so I could plan the walk.

6. Would I go on? Yes. The world is large, the lakestilt herd and the Brackenmaw are interesting, and I still have not found the Brackenmaw's den, the lakestilt grazing ground in shallow water, or a way up the big walls. The fights were slow to control, though, and the health does not come back, so I would go on carefully, probably near the lakestilt herd with the spear and hammer.

7. Answers at pauses
(no pause questions were asked)

Notes on what the game said (quoted where it mattered): "the way there is not all on ground you have seen; look round first" (bot stop, frames 1866, 2562, 6946, 7270, 10642); "the herd bolts away from you" (frame 16211, 31781); "the only way to c29 is through deep water, over a head; swimming it" (frame 23584); "nowhere further from m0 on ground you have seen" (frame 14466). The blue cylinders are labelled "step stone" by the sound cue; I did not confirm what they are for.
```

### slot 2: shelf
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 39019 frames = 650 s of game time (10:50), 138 commands; began 23:03:12, ended 23:09:35 (log time).
- **Started**: `start shelf elementalist`
- **First looked**: f22 `look round`; f62 `look 270 0; step 40`; f102 `look 0 -10; step 40`; f142 `look 90 -5; step 40`
- **First went**: f192 `look 0 -30; raw w 20; obs`; f1619 `raw w 60; obs`; f1865 `look 0 -5; step 20; raw w 180; obs`; f1925 `raw w+jump 60; obs`; f3212 `look 51 0; step 30; raw w+jump 40; obs; raw w 5; raw w+jump 40; obs`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f1469 @-24,551 y-1; f4942 @-9,569 y55; f16244 @-158,614 y190; f21343 @50,518 y-1; f25949 @49,149 y-1; f27982 @3,118 y-1; f39019 @-14,546 y166
- **Farthest from the start**: 458 m at f28199; ended 30 m from the start at f39019 (turned back: it ended well inside its farthest point).
- **Lures reached** (marker `^lure (reached|seen): `): f24480 `lure seen: the cart's trail`; f24480 `lure seen: the hulk's roof`
- **Stuck / refused**: f1665 `go c13 swim 30s` -> woke: cannot t=1665 ran=0f hp=1000/1000 why="a jump from here lands nowhere nearer: seen ground 4.8 m up within 9 m is in a held jump's reach (5.0 m); the nearest seen ground above a jump within 9 m is 19.9 m up (a held jump makes 5.0 m); water up to 3.0 m deep round it"; f4902 `climb waterfall 90s` -> woke: slow t=4902 ran=1500f hp=1000/1000 foes=11 nearest=c0@426.4m why="made no headway for 5 s (still within 1 m of -9,569); the stone you came from is 11 m behind you, 5 m down" run=r1 pic=37; f18268 `look at near; look 70 40; step 40; climb -125 613 90s` -> error no_target: no `near` to look at -- `obs` lists ids; f21343 `wake new=off; go m0 swim 90s` -> woke: cannot t=21343 ran=0f hp=998/1000 why="a jump from here lands nowhere nearer: seen ground 2.2 m up within 9 m is in a held jump's reach (5.0 m); water up to 3.0 m deep round it"; f28199 `raw a+dodge 8; step 4; wake -hit; get away from m0 10s; obs` -> woke: cannot t=28199 ran=0f hp=603/1000 foes=3 nearest=m0@0.9m why="nowhere further from m0 on ground you have seen: water up to 0.8 m deep round it" run=r1 pic=115; f38791 `go -29 555 30s; look at near; look 320 -30; step 30; eye` -> error no_target: no `near` to look at -- `obs` lists ids
- **Stalls** (within 4 m for 15 s or more): f695-f1665 (16 s) at -24,551
- **Deaths / put back**: none
- **Last reply** f39019 after `look 320 10; step 20; raw q 4; step 20; raw rmb 4; step 40; obs`: woke: time t=39019 ran=40f hp=287/1000 run=r1 pic=130
- **What it said it wanted** (its words):
  - see the thing that is winding up at me when it is in the water (crawler, frame 25590-25949).
  - know what the spikes on the floating ledges are and whether I am meant to get to them (frame 591, 4942, 38931).
  - be told what "step stone" does; I heard it constantly and never knew when I had made one or how to use it (frame 324, 12769, 19104).
  - gain height on purpose with a spell, to get onto the tower (frame 16648-16761).
  - see where a Fire pillar or Bolt went and why it missed (frame 26069, 38448).
  - swim faster, or dodge through water usefully (frame 1619-1865).
  - turn to face what is hitting me without the view tipping to the floor (frame 28115-28474).
- **Why it said it stopped** (section 3b):
  - frame 39019: falling back down the pit below the spiked ledge (y 165), 287 HP. I stopped because of something else: I had passed both session minimums, had tried the last things on my list, and decided to stop.
  - What I still wanted to do next, and what stopped me from doing it: reach the spiked ledge (I could not jump that far), get onto the tower's ledges (too high from any step I found), go through the "lid hole" and see the brackenmaw's den. The last two I simply decided not to pursue.

#### The walker's own report

```
REPORT

Scenario: `start shelf elementalist`. I stopped at frame 39019 (session time 10:50) after well over a hundred commands. I did not die. HP went from 1000 to 287.

1. What I did, in order
   frame 0: started on a high roof facing west. A tall statue-like rock, a mountain and green things far off.
   frame 22-172: looked round in four directions. A blue cylinder stayed at the same spot on screen, and I took it to be me.
   frame 256-324: tried Bolt, Air ball and jump. Jumps made "step stone" sounds.
   frame 561-621: went to the "course" and looked down a pit at a ledge with two spikes on it, over water.
   frame 695: fired Air ball at the spikes and ended up shifted and lower.
   frame 779-1559: fell about 190 m into a huge cavern, unhurt, and ended floating at water level.
   frame 1619-1965: tried swimming; it was very slow. The bot said "cannot" (frame 1665). Saw lakestilts far off.
   frame 2085-2638: saw the whole cavern; the brackenmaw first showed at 455 m (frame 2145).
   frame 3057-3402: went to the giant waterfall and got up a few stones.
   frame 4902: had climbed to y 54.8; saw red platforms and another spiked ledge overhead.
   frame 7862: climbed 37 more steps and came out on the roof again.
   frame 7927-12373: saw a huge tower, but first walked to the mountain.
   frame 12645-12966: the mountain climb stopped after 2 m; chaining jumps got about 7 m and then I dropped.
   frame 15413-18494: crossed to the ledged tower and tried every side. I got from y 190 to 201 (frame 18268), never onto a ledge. A hard landing cost 2 HP.
   frame 16648-17154 (approx.): tried the in-air Gale and repeated jumps to get height; neither got me onto the tower.
   frame 20219-21343: walked back to the pit and jumped down again.
   frame 22003-25236: swam and walked west to a forest of dead trunks, with crawlers, four-legged things and lakestilts.
   frame 25590-27135: fought a 1.9 m crawler and a four-legged thing. My casts did nothing to either.
   frame 27640-27680: reached the lakestilt herd and saw the brackenmaw behind it. A small crawler bit me for 31.
   frame 27713: "the herd bolts toward you".
   frame 27849-28424: the brackenmaw turned on me. I landed one Cataclysm for 52 (7000 to 6948).
   frame 28381-28812: fled with dodges while it stayed on top of me, down to 287 HP.
   frame 29006: "the brackenmaw limps away to its den".
   frame 30612-30652: saw a spiral of stones up the waterfall column to a patch of blue sky.
   frame 33865-38327: went there and the climb bot took me 56 steps back to the roof.
   frame 38357-38618: tried Fire pillar and crouch on the roof.
   frame 38791-38931: tried to leap to the spiked ledge and fell short.
   frame 39019: cast Bolt and Gale while falling, and stopped.

2. The moments (for each: what I expected, what happened, the frame)
   Arrival: I expected an arena or an obvious goal. I got a quiet rooftop with a lot of far shapes and no instruction, and I turned round to find something to walk to (frame 0-172).
   First sight: I expected the little spikes to be the thing of interest. Falling past them opened a cavern with water and a herd 400 m away (frame 1049-2085). I changed plan and swam toward it. The brackenmaw at frame 2145 was only a name and a distance; I first saw its shape at frame 27640-27869 as a small red creature behind the tall stilts, and I went to look at it.
   First fight: I expected my casts to hit a crawler 14 m away that was winding up (frame 25590). It was never visible to me on screen, and it stayed at 479/479 through bolts, a pillar and Cataclysms (frame 25654-27135). The game listed it, gave windups, and I dodged things I could not see.
   First death: did not die. The closest was frame 28674, at 287 HP with the brackenmaw 0.8 m behind me. I kept dodging and running until it left (frame 29006).

3. Where I was lost, bored or stuck (frame, and what I tried)
   frame 1469-1665: floating at y -1.3 reading "free air", barely moving. Tried w and jump; holding jump got me onto "ground" (frame 1925).
   frame 1665 and 21343: the bot answered "cannot ... water up to 3.0 m deep". I swam by hand.
   frame 12645-12966: the mountain had no steps I could take. Tried chained jumps.
   frame 16244-19154: the tower was my longest stuck spot. I saw ledges all the way up and tried the climb bot from four sides, Gale downward and double or triple jumps. The bot said "water up to 3.2 m deep round it" where I saw flat grey ground, and I did not understand it.
   frame 1049-1469 and 20339-21343: the long falls were dull the second time.
   frame 25590-27135: confused by invisible enemies.
   frame 27982-28674: in the brackenmaw fight the camera ended up looking straight down at my feet, and I lost all sense of direction.

3b. Where I was when I stopped, and why I stopped
   frame 39019: falling back down the pit below the spiked ledge (y 165), 287 HP. I stopped because of something else: I had passed both session minimums, had tried the last things on my list, and decided to stop.
   What I still wanted to do next, and what stopped me from doing it: reach the spiked ledge (I could not jump that far), get onto the tower's ledges (too high from any step I found), go through the "lid hole" and see the brackenmaw's den. The last two I simply decided not to pursue.

4. I wish I could ...
   see the thing that is winding up at me when it is in the water (crawler, frame 25590-25949).
   know what the spikes on the floating ledges are and whether I am meant to get to them (frame 591, 4942, 38931).
   be told what "step stone" does; I heard it constantly and never knew when I had made one or how to use it (frame 324, 12769, 19104).
   gain height on purpose with a spell, to get onto the tower (frame 16648-16761).
   see where a Fire pillar or Bolt went and why it missed (frame 26069, 38448).
   swim faster, or dodge through water usefully (frame 1619-1865).
   turn to face what is hitting me without the view tipping to the floor (frame 28115-28474).

5. It would be cool if ...
   the spiral of stones up the waterfall to the patch of sky were something you could see from the roof before jumping; finding it from below (frame 30652) was the best view I had.
   the herd bolting when the brackenmaw comes (frame 27713) could be used, for instance by hiding among their legs.
   the floating spiked ledges did something when a spell hit them.
   the tower had one visible first step, so that the ledges read as a way up.

6. Would I go on? Why, or why not?
   Yes, for a while. The cavern is large and things in it act on their own (the herd, the maw creeping at them and then limping off), and the climb back out worked well. I would be less keen to fight again until I could see what I am hitting. My own climbing was mostly the bot's doing: I typed "climb" and watched the result (frames 7862 and 38327).

7. Answers at pauses (only if the game asked at a pause)
   The game asked nothing at a pause.
```
