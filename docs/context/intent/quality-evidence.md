# What must improve before the next integrated review

[Owner review](intro-review.md) · [Required sign-off](../coordinating.md#required-sign-off)

## Decision on the baseline · 2026-12-30

The coordinator rejects creative sign-off for the experience merged in PR 263.
The earlier route tests remain useful. The following reviews address questions
those tests could not answer. The two critics saw sampled native frames and
the old [staged take](../../world/intro/film1/cut1.mp4). Neither was blind.
Require normal-speed motion, listening and fresh tests on the revision.

**Independent art review.** The climb exposes the break between
carved, wandering roots and a straight surface taper. A survey of 435 surface
trees found heights from 6.02 to 16.92 m, median 10.81 m, then one giant
255 m tall. Its two-ring rise and flat shoulder read as a tower. Compare the
same wood on the lake approach, at the last lift, at emergence, at the base
and in the wide shot. Require a family of interlocking scales and branching
silhouettes. Check [the original promise](../../design/plans/world-engagement.md)
in §2g. Judge the bowl without props first. A player must be able to point
to the path of the water, the old road and the damage that changed it.
The fight must leave a place worth discovering from below.

**Independent cinematic review.** In the staged take at 47–52 s, people,
mast and trees stay in view while something immense knocks trees aside.
At 53–55 s the river and the bend let us measure its length. At 57–62 s
the weapon rises against the sky, comes down and breaks the ground.
In the live take's fourth chapter the slam lands around 2.37 s. Within
half a second the hole is outlined in similarly sized pieces. Only then
does the back emerge. At 5.6–11 s the viewer is looking along a purple
ribbon with little to judge it by. The earlier technical check measured
debris count and replay integrity. It missed the reversal of cause and effect.

Expose the living back while the cart is still supported. Give the crew
time to recognize the trap. Let the attack miss in a control run. Show
the connection from line to tip to animal, the distinct commitment, the
blow and the first loss of footing. Use the crossing of a familiar landmark
to measure speed. Preserve crew positions through the cut. Reject a lid
or an aerial that requires a caption to explain what just happened.

**Sound evidence.** The baseline quarter-second mono measurements rose from
about −29 to −10 dBFS at contact, peaking later at 3.25 s. The body sound
started only after the break and repeated every 49 ticks. Check what the
listener can place with the picture hidden, then check the actual mix for
causality, repetition, fatigue, the axe and line release. Level alone cannot
establish weight or material.

**Gameplay evidence.** See the [two kinds of journey evidence](../roadmap/first-hour-delivery.md).
Follow what players choose when there is no finish instruction. Test the
unmarked first kill, creature recognition, pursuit, close camera, anticipation
of abilities, curiosity about the environment and desire to continue. Compare
what they actually do with what they say. Keep the assist and timing limits
of every run visible. No route pass settles those questions.

## What players chose to do · 2026-12-30

Two [observed walks](../operations/observed.md) with fresh agents used the prose
interface and its pictures, Recruit, optional companion and manual jumps. Neither
was isolated or human. The reports and frame citations matched the game exchanges.
Keep the [affinities](../operations/affinities.md) question open. These players
were given no particular tastes. A separate walk with transport timeouts is
excluded because later inputs cannot reliably be paired with replies.

- With the simulation, play interface and eye of e0b0388a0 and an experimental sound pass, the player watched a predator take a young herd animal at frame
  1223, fed the companion and experimented with how its shape changed. After
  approaching the fall from two banks they still couldn't identify the first
  foothold. The course said zero metres while they were swimming underneath.
  At 36142 they stopped, willing to return with a clue. Preserve the detours.
  A failed approach should teach something about getting onto the rock.
- On c566e1a6c, after changing the first boulder and the landmark in d7cb54c20,
  another player tried combat, escaped pursuit, climbed, reached daylight at
  23895 and chose Elementalist. After the climb they wandered up the mountain,
  returned to experiment on quiet ground and discovered Raise at 37271. They
  wanted to combine it with fire on another ascent. That voluntary plan is
  promising evidence of curiosity. These are different agents and both the
  pictures and the directions changed. The comparison cannot establish which
  change helped. The prose session remained in Underfall after class choice.
  It says nothing about the native transition into Harrowgate.

**Corrections to the evidence.** At 13230 the player thought the view lagged.
Replay of 67 commands matched all 77 images. The words ignored the vertical
position of a glow at the bottom of the view and omitted the stone on the
right. The correction in 9d7f85c00 leaves the camera alone. At 34087 the player
couldn't explain a missed spell. From the same position a deliberate low aim
hit for 175. The kit omitted Raise and the assisted fight repeatedly cast Bolt
without a setup. In a7def2593 the same assisted exchange landed after 21 frames.
The five manual alternatives retained their outcomes. That improvement belongs
to the tool. Check whether players learn the interaction themselves in the client.

**Unresolved.** Both players experimented with feeding, lost flight and wanted
to understand that change. One expected a harvest after a kill and tried feeding
again. See whether the creature's behaviour helps people predict or respond to
a change without revealing a table of outcomes. Watch attempts to offer a hand
among overlapping equipment. Repeat from a new character in the native game
and follow returning players before judging cultivation or high-level mastery.

## Native perspectives · 2026-12-30

Two fresh agents played c566e1a6c by keyboard and mouse on a silent 800 × 480
software display. These were [preference studies](../operations/affinities.md).
Neither was an isolated walk. The severe slowdown allowed extra thinking time,
made traversal expensive and ruled out any judgment of normal timing and sound.

**Freedom and improvisation.** Asked to bring a taste for free movement and
unexpected uses of simple controls, the first player started in Hearth because
a launch setting bypassed the title screen. Exclude this from Story evidence.
They steered over a stall to reach a roof and fell through the awning. Seeing the
companion apparently stand on the awning made the rule less plausible. They
wanted to chain another jump toward the gatehouse. Inspect the difference
between a surface that looks solid and one that supports the hunter.

**Demanding opponents and cultivation.** A second player chose guest Story,
skipped the opening and followed Maren's gesture to the wagon. The hand prompt
drew them to the small creature. After accepting, they couldn't tell if it had
joined them or fled. They tried several menus. A later glimpse of it following
was a pleasant surprise. Test the greeting introduced in 575c2fefa without
telling the next player what to expect. Also check the camera clipping into
the slope on approach and the truncated Explore description on small displays.

The same player left the route to watch a predator stay behind with its kill
while the herd fled. They jumped at the warning, got hit, then rolled sideways
and escaped damage. They stopped during that fight wanting to try the roll
against a longer attack and find out if the creature could grow. This is evidence
for experimentation and interest. It leaves the outcome, the climb, feeding,
return visits, class mastery and sustained engagement open.
