# The crystal hollow on the builder's hill (round 15)

A small find where the climb toward the roof ends: `crates/sim/src/underfall/perch.rs`, held by
`crates/sim/tests/underfall_perch.rs`.

## What the climb is

The ledges a blind tester climbed toward the hole in the roof are the treads of the builder's hill
(`underfall/spray.rs`, the front way, 21 treads). They end on the hill's bare summit, about (-152, 397), y 84. The
east and north ways end there too. The roof is 135 m up and the hole over the wreck is about 370 m off to the
south. The climb is a bonus branch and no way out.

## What is there

- A leaning **horn** of worn rock on the south-west shoulder with blue crystal at its head (top about y 101.5).
- A **notch** of four rocks round the north, and a **knot of crystal** in its lee (the one interest).
- A **tongue** of two turned slabs out over the east side, looking at the lake and the great fall.

All `Shape::Round` or `Shape::Turned`, no box. The way down is the way up: the hill's three ways, unchanged.

## Pictures (Novice's camera, `game --underfall --novice`, `DEMO=0 SHOT_IDLE`, 1280x760, lavapipe)

**a, b, c, d and g were taken one step before the last change**: the horn and its crystal are now about 2.6 m
taller and the crystal a third wider, and the horn and the tallest rock are a little narrower. e and f are older
still; nothing they look at has changed but the rocks' layering.

| Picture | `SHOT_AT`, `SHOT_YAW`, `SHOT_PITCH` | What is still wrong |
| --- | --- | --- |
| `a_from_the_flat.jpg` | -145,325,1.9 / 1.75 / 0.6 | Only the tip of the crystal shows over the treads, a few pixels, the same blue as the crystals on the roof. Weak. |
| `b_from_the_dome.jpg` | -148,346,14.2 / 1.78 / 0.75 | The same from near the start of the climb: the treads hide the hill's top. |
| `c_arriving.jpg` | -158,397,81.9 / 1.18 / 0 | Bad. The horn behind the fighter pulls the camera in until the fighter and the crystal fill the view. The horn's foot is narrower now, under the 4 m that holds the camera; not yet looked at. |
| `d_arriving_east.jpg` | -153,392,81.8 / 1.94 / 0 | The horn reads as a neat stack of blocks, more cairn than rock. |
| `e_the_view.jpg` | -143.6,396.3,84.2 / 0.5 / -0.15 | The view is good; none of the hollow is in it, only the slab underfoot. |
| `f_to_the_hole.jpg` | -148,397.5,83.9 / -1.26 / 0.1 | The hole is a thin pale sliver low over the Lip: out of reach plainly, but hardly read as a hole. The fighter is faded (camera close). |
| `g_back_from_the_tongue.jpg` | -144,396.4,84.2 / 2.8 / -0.05 | The best of the hollow. The rocks' layers are regular; the summit has grass only. |

## A renderer fault found on the way (not fixed here)

`game::forms::shore::boulder` throws long flat blades, tens of metres, out of any round rock much taller than
twice its radius (its side cuts scale a vertex outward once the cut's limit goes negative). The first pictures were
full of them. The horn and the wall are laid as squat layers (`perch::layers`), and `every_boulder_is_squat` holds
that. The fix belongs in `crates/game`.
