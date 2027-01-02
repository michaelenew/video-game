# The camp answers the Recruit (2027-01-02)

[captain_points.jpg](captain_points.jpg): a Recruit coming down the through road, 7 m from the captain, who
stands in the yard's open mouth beside the time board. He has turned to face the newcomer (his head stays on them)
and thrown his right arm straight out west, toward the saddle where the hunt is; 2 s, then [back to work](captain_back_to_work.jpg).
Player camera, full size. Honest reading: the man, the mouth and the arm are unmistakable; "go that way"
is plausible from the arm and the road it follows west, but a stranger could read it as "over here" or "look at me";
it says "not this yard" less well than it says "that direction". Owed: a blind walk.

## Round two (2027-01-02): the gesture larger, and the veterans show the class

[captain_8m.jpg](captain_8m.jpg) (7.6 m, arm coming out) and [captain_4m.jpg](captain_4m.jpg) (arm held): the body is now
three-quarters to the road with the arm out along its length, a pace toward the road, held 3.5 s with a jab, made again every
approach (re-armed past 14 m). Honest reading: at 4 m a stranger reads "that way, along the road, west" (the arm is out against
the road and the hill); at 8 m he is a 40 px figure against dark tents and the arm is a few pixels in a still, so it is the turn
and the jab in motion, not the still, that would catch an eye. Owed: a blind walk.

The veterans (`camp/show.rs`), a Recruit within 7 m, drawn at the peak from the player's camera
([Champion](veteran_champion.jpg), [Reaver](veteran_reaver.jpg), [Elementalist](veteran_elementalist.jpg),
[Blood mage](veteran_blood.jpg), [Dual mage](veteran_dual.jpg)): an orange ring and thrown stone from a blade brought down;
a run down a dark streak to the shadow and back; three stone pillars 3 to 5 m tall; three red spikes out of the pool; six
light and dark orbs out along a wave. Each is plainly larger than anything a Recruit can do. Honest: the camera sits behind
the Recruit, so the veteran's body is small and it is the effects that carry it; in some frames a tent or another veteran's
effect stands in the way (the camp is crowded), and the Champion's overhead blade is not readable at this distance.

## Round three (2027-01-02): the captain findable at 8 to 15 m

The coat is now vermilion (`look::party::COAT_*`) with a cream sash: the fawn one was lost among dark tents. Nothing was moved; no mark.
[captain_15m.jpg](captain_15m.jpg) and [captain_8m_v2.jpg](captain_8m_v2.jpg), player camera, full size, a Recruit on the road at 15 and 8 m.
Honest reading: at 8 m he is the one warm-coloured figure in the yard's mouth and a stranger notices him; at 15 m he is a 15 by 40 px red
speck in front of a dark stall and a pale-green tent: findable if you look at the yard's mouth, not yet caught by a glance. The east face is in
shade (`camp_things::lift_shade` only lifts scenery), which dims him; the dark stall behind his left is the next thing to lighten. Owed: a blind walk.

## Round four (2027-01-02): the dark stall behind him lightened

The dark stall at his left was the camp's hide frame (`sim::harrow::camp` Rack, Sand, x -36.5 z -3): outside the yard's bounds, so
`camp_things::lift_shade` never lifted its shaded face and a tan hide read as black. It is now named (`hide_frame`) and lifted 6 (`HIDE_LIFT`); only drawing
changed, no box moved. [captain_15m_v3.jpg](captain_15m_v3.jpg), player camera from the arrival side, full size (the recipe is a80032dfa's, shot from x -13.7, a little nearer than v1).
Honest reading: the black patch beside him is gone, the frame is a soft brown, and he stands against a pale path and the green tent. He reads a little
better, but at 15 m he is still a 15 px red figure: the yard's dark board at his right (a yard row, not touched) and the dark tent behind are the remaining heavy shapes. Owed: a blind walk.
