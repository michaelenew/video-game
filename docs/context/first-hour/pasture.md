# The road out of Harrowgate

Read [the first job](../intent/first-job.md) before changing this place.
A hunter should be able to get interested in the city wall, turn down a lesson,
follow the stream or look for a view from the ridge without starting a fight.
The camp is a safe place to return to. Training and the hunt are both optional.

## What to look for on foot

- From the road at arrival only the captain at the training yard has a light.
  Try a lesson or ignore the captain. The city and the valley need to feel
  worth looking at even if you never accept a task.
- Follow the road west. A gold diamond comes into view near the class hunter
  on the shoulder of the road. Stop to talk. The hunter turns and light flies
  twice toward the saddle. Keep the camera in the player's hands. A player
  watching from behind the hunter should be able to find the way without
  being told a bearing. Run past and there should be no flash of dialogue.
- On the rise, look back to the wall, then down into the western meadow. Try
  the high shoulder, or keep to the wheel tracks. They curve away from
  the grazing ground and reach the shallows outside the herd's leash.
  The short grass leading back from the water belongs to the herd.
  Look for a herd busy feeding before it sees you. The light follows the big
  one when it comes into view, even if you passed the hunter. It shrinks
  between twenty and sixteen metres. Clear the diamond as soon as the
  quarry gives chase. Leave the lower centre free for the feet and the
  charge lane inside the encounter. The click guide returns outside it.
- Withdraw over the rise after drawing a charge. The animal belongs to the
  pasture. Returning to the captain should be safe. Try a defeat, a reload
  and the same trip after a lesson. A fresh attempt should still feel like
  setting out to hunt.
- After a kill the light marks the loose plate. Once it is picked up,
  look for the light on the crest, then by the hunter. The crest helps
  with sightlines. It never gates a hand-in by another route. Both the
  player camera and the prose rig follow [one return route](../../../crates/sim/src/harrow/proof.rs).
  Reloading before
  pickup brings the plate to the road. Keep **X** prompts within reach.
  Thank the hunter once on handover. No directions or reward summaries
  need to stay on screen.

## Where the decisions live

[Land](../../../crates/sim/src/harrow/land.rs) defines the shoulder, pasture,
stream and distant country. Keep [the edge](../../../crates/sim/src/harrow/wall.rs)
in the enclosing hills. [The watch](../../../crates/sim/src/harrow/proof.rs)
and [animal homes](../../../crates/sim/src/breed/homes.rs) supply real world
positions to [guidance](../../../crates/game/src/camp/guidance.rs).
[First hunt](../creatures/first-hunt.md) explains awakening and pursuit.
Use [the journey](../../../crates/tell/src/journey.rs) to exercise the connections
by controls. Its pilot knows the route. Judge what a newcomer notices from
unprompted play, including what draws them away from the markers.

## Two ways to scout the herd

The packers on the other side of the cart road have a hide drying between
the tents, gear on the bench and a pennant above the packed crates. Look for
the same pennant over the western ridge. The high route comes onto the old
stone watch from level ground on its east side. Through the broken parapet
a hunter can observe the herd and drop onto its flank. Following the ruts
instead keeps the crest between hunter and herd until the road bends down.

The [camp tables](../../../crates/sim/src/harrow/camp.rs) give the drawing
and collision their positions. Exercise the high route on foot with
`./scripts/cargo.sh test --release -p sim --test harrow from_the_packing`.
The test walks from arrival, checks the line from the watch across its lip
to the feeding ground and descends to the herd's home. Review actual daylight
views as well. A clear ray does not establish discovery.

From the road, look for blue canvas with a pale uphill chevron. It repeats
from the packers' camp to the lookout. Turn the high cloth across the
approach so it shows against the sky. Stand at (−173, 34) and look west
toward the herd. The first placement hung directly across this view.
Keep the pole on the northeast corner and the cloth outside the parapet.
The tent seams pull the canvas down
to ground pegs, with rolled flaps facing the fire. Keep pitched cloth on the
same footprint as the climbable steps. See [camp construction](../../../crates/game/src/camp_things.rs).

## Reading the yard from the camp road

The red wrapping on the mast and the red cloth below the highest deck
belong to the training yard. Look for the stone base and four braced bays
from the tents, then check the landing from the Elementalist's
[structure jump](courses.md). The upper deck is the first foothold.
[The tower](../../../crates/game/src/camp_things.rs) spans each face
independently. Using the shorter span on both sides left gaps through
the long wall. Keep the braces inside the [yard solid](../../../crates/sim/src/arena/yard.rs).

A 2026-12-30 mesh comparison gave the same outer dimensions for the
3.9 × 5.5 × 28 m tower, mast and 5 m platform. Together the revised meshes
added 768 triangles. Inspect them under the actual lighting too, especially
the distant cloth and the targets against it. The geometry check used
approximate lighting and did not exercise the jump.
