# The great trunk: its cost, and faults seen in it

`--underfall --novice`, `SHOT_AT=x,z,y` / `SHOT_YAW` / `SHOT_PITCH`. `before_*`
is offer/trunk (20dee74d), `after_*` is this work.

| picture | spot | what is still wrong in it |
| --- | --- | --- |
| `before_shore`, `after_shore` | -140,440,12 / 2.07 / 0.20 | Trees hide the roots' feet. Furrows are alike in weight. |
| `before_foot`, `after_foot` | -147,617,8 / 2.92 / 0.38 | Lighter now, but large flat panels with no grain at a body's scale. The fighter is not in the picture, before or after. |
| `after_nose` (before: `../../trunk26/nose.jpg`) | -108,635.5,3 / 3.11 / 0.05 | The crest reads as wood. Moss is a soft green wash; the bottom of the frame is still dim. |
| `after_root` | -175.4,633.5,30 / 3.05 / 0.12 | Not dark, but flat brown panels: nothing says wood up close. The fighter is faded by the near camera. |
| `after_boughs` | -193,558,10 / 2.18 / 0.80 | The ribbed head is faceted like rock. |
| `after_wake` | -21,24,100 / 1.93 / 0.02 | Small: the bark does not read, and the hill hides the foot. |
| `after_lake` | -20,590,8 / 2.93 / 0.22 | The pale sheet is still there: it is the fall's mist (`scale::mist`), mended elsewhere. |

No sky through the bark was seen in any `after_*` picture. Only these spots
were looked from.

## Cost

| | before | now |
|---|---|---|
| triangles sent | 396 768 | 199 360 |
| made natively (4 cores) | 1.4 to 1.9 s, when first drawn | about 0.3 s, while a run in the pit loads |

In a browser it is made on one thread, so takes longer; not timed there.
Ends and feet are capped. The folds are not remeshed: culling one side left
hair-thin slivers of sky at the foot, so the trunk's paint culls neither side
(`paint::BothSides`). Frame time: not measured. `root::KNEE`, solid and not
drawn before, is now a burl.
