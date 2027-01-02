# The pass breaker's passes in the Underfall, first pictures (2027-01-02)

Scope: the Underfall threat stream. Commit 958db23 (passes break the pit floor; plates not yet solid). Player camera, Recruit, 1280x760, reduced to JPEG.
Taken with `--underfall --novice`, `SHOT_AT=53,262,8`, frames from the sim's own pass positions (crest: 4695, 8243, 11790; one second before: 4635, 8183, 11730).

| Picture | Reading |
| --- | --- |
| pass3_crest_f11790 | 12 m: an enormous armoured back, plates and ridges, fills the right two thirds; reads as a giant animal |
| pass2_crest_f8243 | 30 m: a long plated strip across the lake; could be read as a log or raft |
| pass1_crest_f4695 | 50 m: a thin strip on far water; reads as a sandbar or plank |
| the three `before` frames | almost nothing: the swell ahead of the body is not legible |

Faults: all three cross the lake (no earth visibly split); saturated orange against blue-green reads as a prop (a look question for the owner); the warning is the weakest part. Fixes owed: solid plates, land-only routing, a swell that splits the ground ahead with the sound leading the sight.

## Second set: on land, with the fill fixed (eefb7cb; 2027-01-02)

Taken from the Recruit's camera at `SHOT_AT=-70,200,1` (the dry west basin floor; all three passes run on land, nearest approach 50, 30 and 12 m). Pictures in `land/`.

| Picture | Reading |
| --- | --- |
| land/p3_leaving_18m | The clearest: the whole segmented plated body spans the screen with sod and rock shards thrown along its length, lit in the scene's teal tones (the fill fix works). Still a rigid flat-topped slab with no taper or head: reads as a wall or ledge, not an animal |
| land/p3_crest_12m | a tan plated slab with a dark plough furrow behind it; no head |
| land/p3_approach_22m | only a grey scar running ahead across the grass: a trail, not a swell |
| land/p2_crest_30m, p2_before_* | a slab at the frame's edge behind a tree; the body is already cresting 1 s before its nearest point, so no 'before' frame shows a swell; the default camera is blocked by a tree canopy |

Faults now: (a) it reads as masonry: a rounder, arched, overlapping scute profile and a taper are the next step; (b) the ground does not visibly swell ahead, only a furrow scar; (c) the default camera and the trees hide the body at several frames (choose the start, or a higher pitch, for the next set).

## Third set and a film: the arched body and the swell (deb939d; 2027-01-02)

Same start (`SHOT_AT=-70,200,1`, `SHOT_YAW=1.4`). Pictures and `pass3_film_12fps.mp4` (81 pictures, frames 11702 to 11942 at 12 fps, about 6.7 s, the Recruit still) in `set3/`. The film was made with the game's own `SHOT_REC` in one run.

Reading (lead, at full size): the back is still a long tan wall with vertical panel seams and a purple underside, lit in the pit's tones with sod in the air; only the tail end is lower and slanted. The swell is visible 50 frames before the head as a grey mound of upturned ground about 330 px wide, but it is GREY and reads as a separate rock outcrop, not grass rising; no crack is distinct. The bright pink two-bodied, orange-headed herd animal stands beside it in every frame, far brighter than anything in the pit: the roofed-fill fault on a pale bred skin (not yet fixed).
Next: colour the swell as turf, not rock; a body that is not a wall (the scute profile alone is not enough: a segmented tube with a head, or a fold of earth over it); the bred bodies' fill.

## Fourth set and film: travelling humps, turf swell, the scar, the fill cap (edbdb9f01; 2027-01-02)

Same start. `set4/`: f11740 (50 frames before), f11790 (crest, 12 m), f11810 (mid), f11990 (after), `pass3_film_12fps.mp4` (81 frames at 12 fps).

Reading (lead, full size): f11790: two SEPARATE humps, a tan-orange one with a purple underside and a pink-mauve and purple one, with a low gap of debris between them: they read as boulders, not as one body: the troughs dip fully under (3.4 m), so nothing joins the humps. f11740: the swell is a dark blue-grey mound with a ridge line: it reads as rock or water, not turf rising; the turf tint did not come through in the lit scene. f11990: a clear scar, a dark trench with broken banks, is left (the new scar works). The pink herd animal is a flat salmon pink with an orange head: better than a glare, still the brightest thing in the pit. The shader change broke nothing: the fighter, the animals and the trees all draw.
Next: shallower troughs so the back stays visible and joined between humps (a coil, not boulders); the swell lit as turf (use the lit colour of the grass beside it); lower the bred fill cap or scale it with the hide's luminance; a pale-coated fighter before and after the cap.

## Fifth set and film: the joined body, the land-coloured swell, the bred-only fill cap (81802b6fc; 2027-01-02)

`set5/` (film frames f11739, f11790, f11811, f11850, f11940, a contact sheet, `pass3_film_12fps.mp4`, 81 frames at 12 fps). The single-frame screenshot runs missed the body after frame 11790 (the pit is empty in them); the film run has the body from about 11730 to 11925: the film frames are the reading.

Reading (lead, full size): f11811: ONE low joined body: two humps (tan-orange left, pink-mauve right) linked by a low flat back of tan plates, with shards flying off: better than two boulders, but the low band is still a stiff flat-topped slab; f11739: the swell is now a dark green-teal mound with a rippled crest that reads as turf rising (the land palette worked); f11940: the scar remains (a dark broken trench). The pink herd animal is unchanged (a flat salmon pink with an orange head, still the brightest thing in the pit): the bred-only cap did not visibly dim it (its material is probably not matched by Herd::holds/Coats::holds, or 0.08 against 0.14 is too little). The fighter reads clearly; a pale-coated fighter could not be made (`--p1 champion` still draws the Recruit). Nothing is missing (no shader fault).

## Sixth set: the huge midsection (207dc921d; 2027-01-02)

`set6/` (frames of the game's film-recording run; the game's picture lags the sim's frame numbers by 30 to 80 frames): p2_f_08290 (pass 2 at its nearest, 50 m axis), pass2_before_f8240 (the swell), p3_f_11830 (pass 3 at its nearest, the 12 m near edge).

Reading (lead, full size): pass 3 at 12 m is a big black shard-topped ridge about half the height of the big oak, with a broad teal earth ramp banked up its near flank: the earth heaving up the flank is visible and reads as turf; it is far bigger than before. But it reads as a dark jagged mountain ridge, not as a living armoured back: the keel scutes show as random black shards, there is no rounded skin, and it is nowhere near 12 m over the ground (about 5 to 8 m by eye against the oak and the Recruit; not measured): check whether the drawn tube's height follows crest() at full scale. Pass 2 at 50 m: a low dark ridge with teal skirts, reads as a hill. No missing geometry, winding or z-fighting. The pink herd animal is unchanged.

## Seventh set: the water beast (360a1fd69; 2027-01-02)

`set7/` (1280x720, frames of SHOT_REC runs): 2a_bank_f1320 (from the apron, the beast about 35 m out), 2b_closing_f850 (from the swimmer, it closes at 10 to 15 m), 2c_windup_f990, 2c_strike_f1060.
Reading (lead, full size): the beast is NOT a big dark animal: it is a tall pale-lilac COLUMN with a disc cap standing on eight thin splayed legs (a periscope on a spider), and at the strike the cap becomes a big lilac blob of a head with a snout and yellow eyes: more comic than nasty. Cause (worker): kind 15 has no baked body (`BAKED` in crates/game/src/bredskin.rs omits it), so it is drawn as boxes by `crate::wild`; only about 13 of its 76 balls are above the surface (top 4.6 m); `back_under` is -0.2 m, so the chassis is submerged; no surge or back-rising wind-up is drawn. The water in the swimmer's camera is a near-white cyan glare that washes out the swimmer and the legs (a separate look question). The owner's rule: animals are judged only with their full grown skin: this one has none.

## Eighth set: the ledge fight (73b123eeb; 2027-01-02)

`set8/` (1280x760, frames of SHOT_REC runs): 3a_lane_violet_f340, 3a_lane_red_f360 (from the fighter standing in the lane on the shelf), 3b_lane_violet_on_face_f370, 3b_lane_red_on_face_f400, 3b_animal_over_lip_f430.
Reading (lead, full size): the LANE IS LEGIBLE: an orange-violet band on the floor under and ahead of the fighter, going red as the rush commits, running along the top and down the rock face toward the water; the animal (kind 29) is a REAL SKINNED body, a big striped pink and yellow animal, crouching 3 m ahead in the wind-up and seen nose-down going over the edge with the water below: the fall reads. The fight happens on a narrow shelf with the lake around it. Caveats: the lake beside the shelf is again a near-white cyan glare at water level (see the seventh set); the fighter is an ink-outline ghost in that glare; no single camera sees the lane running away toward the lip with the animal charging (the back wall pillar blocks the view from behind); the splash is not captured.

## The white water: why a swimmer sees a near-white glare (2027-01-02; fact, not a fix)

`set9/`: before_gain2.2 (this branch), line_1e8cbcb35_gain2.2 (the same frame at the line before this branch: the SAME glare: not new), after_gain0 (PATCH_GAIN_FALL = 0: the swimmer and the beast's legs read, the water is pale cyan).
Cause: the Underfall's fall-pool light: `look::lightwell::PATCH_GAIN_FALL = 2.2` (crates/look/src/lightwell.rs:22), drawn by `game::lightwell::pools` (crates/game/src/lightwell.rs ~497-535) as an UNLIT ADDITIVE sheet (`AlphaMode::Add`) 'pool of daylight under the great fall's hole' times `FALL_DAYLIGHT` (1.0, 0.95, 0.80): anything under about 0.45 white saturates; the streaks are the patch's 30 m feather edges. Unlike the climb's lights the pool has no 'gives way to an eye near it' term, so a swimmer whose eye is at the surface inside the patch sees it over two thirds of the screen. It is the real look (a software renderer cannot whiten a standard-lit surface; the sheet has no derivative/HDR/bloom/exposure dependence); the water material's reflectance made no difference. Fixes: the one constant (2.2 to 0) also removes the designed daylight pool seen from the apron (the owner's call); 0.5 is still washed out; a small shader edit (pool alpha times smoothstep(1.0, 6.0, eye height over the lake) in light.wgsl's pool branch) keeps the pool from above: not built.

## Tenth set: the pool's light gives way, and D's floor marks (4a2788950 / fc0b0a25d; 2027-01-02)

`set10/`. A: the swimmer's camera after the fix (A1_swimmer_after_f850): the WHITE BLOW-OUT IS GONE: the swimmer is a body (skin, arms, torso), the beast's box column and ghosted legs read clearly at 10-15 m; but the surface is still a BRIGHT PALE-CYAN veil with light streaks and the swimmer is tinted and partly see-through: that is the water material's own look at the surface (the same as the gain-0 picture in set9), a separate look question. A2_apron_after_f1320: the daylight pool from the apron is still there, as bright as before.
B: D's floor marks from the fighter's own camera (from a replay of `underfall_exchange 4 rush`): B1_rush_lane_violet_f1800: a clear violet lane ahead of the Recruit with the ford hunter (a skinned grey-lilac six-legged animal) winding up 3 m ahead: legible, the fighter easy to find; B1_rush_lane_red_f1820: the lane turns red/orange (partly under grass blades: still reads); B2_rearslam_disc_violet_f1920 and B2_stomp_disc_red_f2100: the discs under the fighter and the animal: clear; at the Stomp the fighter is small and partly hidden by the animal's legs. Not captured: the Stomp's violet windup and the disc after the slam.
