### slot 2: shelf
- **Sight mode**: both
- **Tester model**: sonnet
- **Played**: 36328 frames = 605 s of game time (10:05), 97 commands; began 23:14:50, ended 23:18:48 (log time).
- **Started**: `start shelf champion`
- **First looked**: f22 `look round`; f22 `look 0 -10`; f237 `look 0 -45; step 30; obs`; f267 `look 310 -30; step 30; obs`
- **First went**: f117 `raw w 60; obs`; f387 `raw w 20; raw w+jump 10; raw w 30; step 60; obs`; f507 `raw w 20; raw w+jump 10; raw w 30; step 60; obs`; f7953 `do approach c2 60s`; f8538 `do approach c2 40s`
- **Positions** (frame @x,z y): f0 @-24,574 y190; f721 @4,550 y138; f4524 @-12,520 y2; f9230 @-0,151 y-1; f13807 @-127,400 y54; f21523 @-64,470 y-1; f31617 @-124,623 y190; f36328 @-299,587 y190
- **Farthest from the start**: 425 m at f9070; ended 275 m from the start at f36328.
- **Lures reached** (marker `^lure (reached|seen): `): f7953 `lure seen: the cart's trail`; f7953 `lure seen: the hulk's roof`
- **Stuck / refused**: f1541 `look at waterfall; step 40; obs` -> error no_target: no `waterfall` to look at -- `obs` lists ids; f2933 `go waterfall swim 45s` -> woke: slow t=2933 ran=1218f hp=225/1000 why="no nearer for 10s (best 23 m off, now 28 m) -- seen ground 2.8 m up within 9 m is in a held jump's reach (4.0 m); the nearest seen ground above a jump within 9 m is 5.2 m up (a held jump makes 4.0 m); a drop of 58 m beside it; water up to 3.0 m deep round it; the stone you came from is 5 m behind you, 2 m down" run=r1 pic=20; f4524 `go c18 swim 90s` -> woke: slow t=4524 ran=601f hp=225/1000 foes=1 nearest=m0@430.4m why="no nearer for 10s (best 241 m off, now 246 m) -- water up to 1.2 m deep round it; the stone you came from is 6 m behind you, 1 m down" run=r1 pic=25; f9150 `get away 15s` -> woke: cannot t=9150 ran=0f hp=135/1000 foes=3 nearest=b4@0.3m why="nowhere further from b4 on ground you have seen: water up to 0.8 m deep round it"; f14259 `go course swim 90s` -> woke: cannot t=14259 ran=122f hp=135/1000 why="a jump from here lands nowhere nearer: seen ground 3.9 m up within 9 m is in a held jump's reach (4.0 m); the nearest seen ground above a jump within 9 m is 4.0 m up (a held jump makes 4.0 m); a drop of 27 m beside it; the stone you came from is 6 m behind you to the right, 3 m down" run=r1 pic=55; f16134 `go course swim 120s` -> woke: slow t=16134 ran=601f hp=135/1000 why="no nearer for 10s (best 188 m off, now 203 m) -- seen ground 3.1 m up within 9 m is in a held jump's reach (4.0 m); the nearest seen ground above a jump within 9 m is 4.0 m up (a held jump makes 4.0 m); a drop of 29 m beside it; the stone you came from is 3 m ahead to your right, 4 m down" run=r1 pic=58; f19668 `go course swim 150s` -> woke: slow t=19668 ran=2753f hp=135/1000 foes=8 nearest=c0@306.9m why="no nearer for 10s (best 131 m off, now 137 m) -- water up to 2.9 m deep round it; the stone you came from is 17 m ahead to your right, 1 m down" run=r1 pic=60; f20293 `go course swim 120s` -> woke: slow t=20293 ran=601f hp=135/1000 why="no nearer for 10s (best 138 m off, now 141 m) -- seen ground 0.6 m up within 9 m is in a held jump's reach (4.0 m); water up to 2.9 m deep round it; the stone you came from is 11 m behind you, 1 m down" run=r1 pic=62 ... +2 more
- **Stalls** (within 4 m for 15 s or more): f34788-f35728 (16 s) at -334,581
- **Deaths / put back**: none
- **Last reply** f36328 after `raw w 300; watch 5s; score`: woke: time t=36328 ran=300f hp=135/1000 run=r1 pic=89
- **What it said it wanted** (its words):
  - know where the climbable start of a stair is (looking up at the mountain's slabs, frame 33895).
  - see past my own body when I look at something far (watching the brackenmaw, frame 15533).
  - judge a drop before walking off it (first ledges, frames 117-657).
  - get some health back (from frame 657 on).
  - ask what "course" is (frames 237-3899).
  - get away through water (b4 and b5, frame 9150).
- **Why it said it stopped** (section 3b):
  - frame 36328: Standing on the open top near the stepped mountain, looking back at the tower. Something else: I had passed the 10 minutes and 36000 frames asked of me, and I decided to stop.
  - What I still wanted to do next, and what stopped me from doing it: climb the slab stair to the frame on the mountain top, get onto the tower ledges, and see the brackenmaw up close. The game stopped me on the first two (I could not find a first step); on the third it was my decision, and at 135 hp I was wary.

#### The walker's own report

```
REPORT

1. What I did, in order
   frame 0: Started `shelf champion` on a grey roof facing west: rock stacks, a tall spire and sky.
   frame 27: Turned east and saw a drop, a huge wall and a blue cylinder, which I took for a marker.
   frame 117: Walked toward it and went off the edge into a shaft with disc-shaped ledges.
   frame 207: Hard landing, hp 1000 to 970.
   frame 387: Walked and jumped down the ledges; red planks and green-blue water far below.
   frame 657: Fell much further, hp to 225. Landed on a red plank over water; first lakestilts listed about 410 m off.
   frame 761: Looked through a low gap at a green valley with lakestilts and decided to go there.
   frame 1501: `go` took me toward the valley; it stopped when a waterfall came into view.
   frame 1541: Saw a vast cavern with floating stones.
   frame 2933: Trying to reach the waterfall, the walker gave up mid-air; I dropped to y46 unhurt (frame 3053).
   frame 3899: Swam and hopped to "course" at water level.
   frame 4524: Came out on the green lowland; a brackenmaw (7000 hp) 430 m off.
   frame 7953: Waded about 300 m toward the lakestilts, into a stand of bare brown poles (the "trees").
   frame 8538: A six-legged 4 m creature (b4) appeared 45 m away; I walked up to look.
   frame 8984: It wound up a rush at 14 m; I dodged twice.
   frame 9030: Hit for 90 (hp 135).
   frame 9145: Landed 2 blows on it (780 to 616).
   frame 9150: A crawler (b5) and b4's rearslam together; `get away` said it could not, so I dodged and ran by hand (frame 9230).
   frame 9939: Turned on the small crawler and killed it with 5 blows in that exchange.
   frame 10299: Through the trees, saw sky beyond a tall crag with rows of blocks like teeth.
   frame 11992: At the foot of the crag, saw steps and a broken column going up to the ceiling.
   frame 13743: `climb` took me 53 m up the crag to y54.
   frame 13807: Looked back over the lake and saw a spiral of stones winding up a giant waterfall.
   frame 14293: Saw the brackenmaw at 6790/7000 and a lakestilt at 40 hp.
   frame 15533: Watched for 20 s; my own blue body filled most of the view and I saw nothing happen.
   frame 16915: Got back down off the crag, with some trouble.
   frame 20923-23923: Swam across to the foot of the spiral.
   frame 29323: `climb waterfall` carried me from the water to y180 in 90 s.
   frame 29872: Climbed out on top at y197 under open sky.
   frame 29936: Saw a tall stacked tower with ledges, a green cluster and a stepped mountain.
   frame 31151-31697: Walked to the tower, looked up it, tried to get on; never got off the ground.
   frame 33741: Walked to the mountain, which has a spiral of slabs up it and a little frame on the summit.
   frame 33855-34318: `climb mountain` managed one 2 m step; I never found the bottom of the slab stair.
   frame 34358-34788: Tried rmb, q, e, f, r, side buttons, mmb, crouch, jump and lmb in the open.
   frame 36328: Looked back at the tower, walked a bit, ran `score`, stopped.

2. The moments
   Arrival: I expected to get my bearings on firm ground. I got a high roof with big rocks and a marker-like blue thing, and walked off the edge within seconds of play (frames 0-117).
   First sight: I expected creatures to be near. They were tiny dots about 410 m off (frame 657). The view that made me change plan was the green valley through the gap: I set out for it (frames 761-781).
   First fight: I expected to get a look at the six-legged thing and back off. It rushed from 14 m while I stood in water. My dodges did not save me the 90 damage; I hit back twice while it was open, then a second creature joined and I ran (frames 8984-9230).
   First death: did not die. The nearest I came was 135 hp, from frame 9070 to the end.

3. Where I was lost, bored or stuck
   frame 117-657: I did not know the drop was that deep; one landing took 745 hp.
   frame 1541-3899: I could not tell which way the waterfall or "course" led. `go` sent me somewhere else each time, and I never learned what "course" is.
   frame 4524-7953: A long wade with little to do.
   frame 9150: `get away` answered "nowhere further from b4" while I was in shallow water with two attacks winding up.
   frame 14259-16134: Stuck on the crag stairs; `go` said a jump lands nowhere nearer, and then wandered.
   frame 18000-23923: Another long crossing, mostly swimming.
   frame 31151-31697: Tower ledges out of reach; `climb` did 0 steps.
   frame 33855-34358: Mountain stair visible but I could not find where it starts; `goto` round the back was refused by an 11 m face.
   frame 27 and after: The blue cylinder confused me. I only later concluded it is probably my own body.

3b. Where I was when I stopped, and why I stopped
   frame 36328: Standing on the open top near the stepped mountain, looking back at the tower. Something else: I had passed the 10 minutes and 36000 frames asked of me, and I decided to stop.
   What I still wanted to do next, and what stopped me from doing it: climb the slab stair to the frame on the mountain top, get onto the tower ledges, and see the brackenmaw up close. The game stopped me on the first two (I could not find a first step); on the third it was my decision, and at 135 hp I was wary.

4. I wish I could ...
   know where the climbable start of a stair is (looking up at the mountain's slabs, frame 33895).
   see past my own body when I look at something far (watching the brackenmaw, frame 15533).
   judge a drop before walking off it (first ledges, frames 117-657).
   get some health back (from frame 657 on).
   ask what "course" is (frames 237-3899).
   get away through water (b4 and b5, frame 9150).

5. It would be cool if ...
   the frame on the summit were something you could reach and look out from.
   the waterfall climb had something to find partway up.
   what the brackenmaw did out of my sight left marks I could follow (I saw its hp had dropped, frame 14293, and never learned why).

6. Would I go on? Why, or why not?
   Yes. The places kept paying off: the cavern (frame 1541), the spiral seen from the crag (frame 13807) and coming out under the sky (frame 29872). The tower and mountain are still unclimbed. I would not go on if it meant more long crossings like frames 18000-23923, and the climb bot doing the whole spiral for me (frames 23923-29323) left me feeling I had watched it rather than done it.

7. Answers at pauses
   The game asked no questions.

A note on `score` (frame 36328): it printed "DOES NOT REPRODUCE: this build ended somewhere else than the game did", and at the start the rig had said "a newer build of the game was picked up". Its damage figure (444) does not match what I saw (hp 1000 to 135), so I would not rely on its totals.
```
