# X1 geometry spike: report
Folder: /tmp/claude-0/s/953464878587/scratchpad/shelf/spike/ (code model.py, opt*.py, final.py; numbers final.json). Limits: flat ellipse, no penumbra or atmosphere, non-exhaustive search, "4:00 tide as written" not tested.

## Model
Basin disc R=750 at z=0; shelf slab z=350, 1.7 x 1.0 km, edge x=-250 (overhangs the basin's western third, the "understory"); Drift a 1.5 x 0.6 km flat ellipse, belly altitude H, ~1200 s lap, centre kept over the shelf; fixed sun (no day cycle found in look::Sky). The opaque shelf also casts a FIXED shadow F on the basin; tide = Drift shadow outside F. Rays from ~600 basin points (2 m eye) every 5-10 s. About 60k random laps (racetrack/oval, sun az/el, H out and back, speed, broadside or lengthwise), then hill-climbed.

## The result in one idea (this is a proof, not a search result)
**Anywhere the Drift's shadow falls, the Drift is on the sun ray through that point, so a viewer standing in the shadow has a clear line to it.** The shelf cannot block it: if the shelf blocked the ray, the point would be in the shelf's shadow, not the Drift's. Numerically: body visible in 100.0% of shadowed (time, point) pairs in every config. So "body hidden from the basin by the shelf" is impossible whenever the basin gets a tide. The only hiding left is distance/haze: the viewer is at H/sin(e) from the occluding belly (>= 512 m in config P, 1062 m in Q), and the sun is eclipsed by a dark body overhead.

## Conditions
Two configs:
- **P (glance)**: sun az 134 deg (from NW, over the shelf), el 43.5 deg; belly H 805 m out leg / 514 m return leg; body long axis broadside to heading; 3.4 m/s; lap 1188 s (3.03/h).
- **Q (hiding)**: sun az 173 deg, el 64.8 deg; H 2314 m out / 967 m return; 3.6 m/s; lap 1258 s.

**(a) Tide 3x/h, one direction, minutes wide: PASS with caveats; (d) understory: FAIL.**
- P: 98.6% of tide-eligible points get exactly 1 crossing per lap (1.4% get 2). Median crossing 145 s (2.4 min), max 600 s. The low return leg's shadow lands in F or off the disc. Direction: 86% of crossings within 60 deg of the mean; a swirl (the body turns on a loop), not a clean front.
- Q: 96% exactly 1; median 230 s; 94% within 60 deg.
- A 0.6 km body paints a 1.5 km basin in one pass only moving broadside, so crossing width = 0.6 km / v: 2.5 to 4 min needs v of 2.5 to 4 m/s, not 5.
- **"Every place" FAILS: 34% of the basin (P and Q) is under the shelf's fixed shadow (understory plus the band past the edge) and can never get the tide.** Fixed-shadow share vs sun elevation, sun from the shelf side (az 180): 75% @15, 66% @25, 53% @35, 45% @45, 35% @65 deg. Sun parallel to the edge gives 0 to 23%, but my search found no good lap there (unproven, not excluded).

**(b) Body hidden from the basin: FAIL (geometrically); only a haze trick is left.**
- P: body visible from 100% of basin points at some time, 86% of the lap, nearest visible 512 m.
- Q: visible from 86% of points, 64% of the lap; nearest visible 1062 m; points with the body within 900 m: 0%, within 1500 m: 38%, within 2500 m: 86%. Q is "hidden" only if the sky's haze swallows a 1.5 km dark belly at about 1.06 to 2.5 km and the eclipsed sun is not noticed. Fog (default sky reach 900 m) could plausibly do that, but it is a rendering promise, not geometry, and needs a 65 deg sun and a Drift 2.3 km up.

**(c) Drink stop (belly lowered to ~460 m over the Throat, 90 s dwell): P PASS, Q FAIL.**
- P: with the dwell, coverage unchanged (98.6% one crossing); mid-dwell the shadow is in F or off the basin (0% of basin area), so the tide is simply absent, not stalled.
- Q: dropping 2314 m to 460 m slides the shadow ~0.9 km and wrecks the lap (34% exactly-once, 60% twice or more).

**Combined: (b) and the arrival glance trade against each other.** Optimising for haze distance >= 1000 m (min visible distance 1011 to 1599 m) drives the arrival glance to 0% within 90 deg (belly to shadow separation 94 to 136 deg minimum). I found no lap with both.

## Arrival-point glance (shelf edge, eye 352 m)
Body and shadow lie on one sun line, shadow away from the sun. From the edge, belly and shadow are on opposite azimuths unless the sun is along the edge or the belly is low and near.
- P: belly-centre to shadow-centroid separation median 74 deg, min 56 deg; <= 90 deg for 88% of tide time, <= 60 deg for 15%. Belly about +30 deg elevation, shadow about -28 deg, 48 deg apart in azimuth. Belly is huge and near (512 m min).
- Q: median 123 deg, only 7% within 90 deg. The belly is at +62 deg and over the shoulder.
So the glance works only with a low, near Drift, which is exactly the one the basin can see (b).

## Pictures (folder /tmp/claude-0/s/953464878587/scratchpad/shelf/spike/)
- /tmp/claude-0/s/953464878587/scratchpad/shelf/spike/1_topdown.png (P: shelf, basin, lap, shadow sweep, fixed shadow)
- .../spike/2_section.png (side section along the sun azimuth)
- .../spike/3_visibility_P.png and 3_visibility_Q.png (where the body is ever visible; nearest distance)
- .../spike/4_arrival_view.png (az/el chart from the arrival point; the belly outline wraps oddly across azimuth, crude)

**Verdict: X1's condition cannot be met because the shadow's own sun ray is a clear line of sight to the Drift: every basin point that gets the tide sees the body (100%), the shelf can only be hidden behind by distance and haze (Q: 1.06 km+ only with a 65 deg sun and a 2.3 km-high Drift that cannot drink), the shelf's fixed shadow denies the tide to 34% of the basin, and the arrival glance only works for a low, near Drift that the basin sees plainly.**
