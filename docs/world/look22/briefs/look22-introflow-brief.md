# The intro film, round two: ACTION AND FLOW, nothing else
The owner, having seen intro.mp4: "That's the right vein, but boy does it read goofy right now. It looks turn based. Everything pauses while one
person or thing moves. And the running looks unspeakably goofy. Let's get the action and flow down before we move on."
No new detail, no new shapes, no subtitles, no lighting. Only how things move.

## 1. Why the running is goofy, and the cure (do this first, alone)
`step` writes `pos` from an eased lerp (`ramp`) while the W key runs the legs at full running speed: the feet pedal at one speed and the body slides
at another, slow at both ends, and the facing snaps. 15 pictures a second makes it worse.
- NOBODY'S POSITION IS WRITTEN WHILE THEY ARE ON THE GROUND. Each person has a small steering: a target point and a stance, and each frame it only
  presses buttons (W toward the target, sprint if the game has one for them, SPACE to jump) and turns the look toward where they are going by at
  most about 6 degrees a frame. The simulation moves them, so feet and ground agree. They start before they are needed and arrive running.
- Aboard the cart: carry them by the cart's own movement of that frame (add the cart's change to `pos`), and let them walk about the deck by buttons.
- In the air a jump is the simulation's; at most bend it gently toward its landing (under 2 cm a frame).
- Film at 30 pictures a second.
- A check, printed by the film itself: for each person and frame, the distance really moved (less the cart's carry) against `vel` times the frame.
  On the ground they must agree within 10 %. Print the worst.
PROOF: a 5 s clip of the recruit sprinting from behind with two others running beside, one turning, one jumping up on the deck. Send me that first.

## 2. Why it is turn based, and the cure
Each beat waits for the one before. In a fight everything goes on at once and causes the next thing.
- One continuous 36 to 40 s, and THE RECRUIT NEVER STOPS until the cart falls: walking in the column, then sprinting for the cart, jumping up on it
  as it is jerked away, being thrown about the deck. The camera follows, always moving with them.
- The tail never rests from the moment it breaks out: it sweeps, slams, coils, and answers each blow with a jerk that everyone near has to give way to.
- Every person is doing something in every second they are in the picture: running to the next place, dodging the sweep, hauling a line, winding a
  drum, striking, getting up. Nobody waits for their turn. Let them pass in front of each other and of the camera.
- Overlap by at least a third: each action starts while the one before is still going, and its cause is seen.
Timeline (seconds), all overlapping:
  0-3   the column on the move, everyone walking, the cart hauled along; at 1.2 the ground heaves, at 1.8 the tail bursts out ahead, the column
        breaks apart at a run in all directions with purpose.
  2-10  the recruit sprints for the cart along the side of the fight. Meanwhile the cart opens piece by piece, each piece slamming home as the recruit
        passes near it; the tail slams down once across the recruit's path at 4.2 and they swerve or leap it.
  4-9.5 the five moves as ONE combination, 0.7 to 0.9 s apart, each begun before the last is over: columns shoot up as the slam lands and catch the
        tail (4.6), the Champion is already running up one as it rises and comes down with the bear (5.6), the Reaver is in the crack as his sword
        leaves it (6.4), spikes force it wider (7.2) while she drops away, the lance (8.2), the plate spins off past the camera (8.8). The tail bucks at
        each. The others go on moving round it.
  9-11  both irons fly as the plate comes off; the lines snap taut; the columns burst; the cart is jerked off its place as the recruit jumps for the
        deck and is pulled in. No pause between any of these.
  11-22 the ride. The crew work: winding, paying out, ducking a branch, leaning, one falls and is caught. The tail whips across ahead.
  21-30 it slows but never stands: the lines tip downward, the deck pitches, people stagger, the ground lifts on both sides and goes on lifting while
        the axes are already hacking; one line parts at 27 and lashes over the deck.
  29-37 the tail comes over as the bear goes up, the ground goes, the cart tips and slides in, everyone sliding and grabbing. Black. The pit still.
- Speeds have weight: slow start, fast middle, hard stop, a small rebound. Big things begin before you notice and do not stop dead.
A check, printed: for each second, how many people are in the picture and how many of them moved more than 0.5 m or were in a move. No second below
two thirds. And the longest time the tail's tip moved less than 1 m/s: under 0.4 s.

## Order, each saved with look-save.sh and sent to me as it lands
(a) the 5 s running clip. (b) the whole at 640x360, 30 a second, however rough, with the two printed checks. (c) after my word, 960x540.
Film in stretches side by side as before. Name them flow_run.mp4, flow1.mp4 in docs/world/intro/film1/.

## THE OWNER'S SECOND NOTES (after the running clip), verbatim
"the tail doesn't disturb the ground despite literally erupting from it. It's hard for me to understand why there is a row on each side after the
reveal. I think the reveal needs to snake from the base of the tail we can see outward so it's clear this is all one creature.
A tip: this location should be in a bit of a bowl the size of the underfall, because it is hollow underneath, and there needs to be a river somewhere
to feed the waterfall. Walls or natural ridges will make the landscape feel big and plausible without your creating an infinite expanse of plane."

### What they mean for the film
THE PLACE is a bowl as big as the Underfall below it (about 1,100 m across and 1,050 m long), its rim natural ridges and rock walls 60 to 140 m high,
near on one side and blue with distance on the other. A river comes in through a notch in the rim, crosses the bowl beside the way the cart is
dragged, and goes down into a dark hole in the ground: the waterfall's hole. The cart's ride runs along the river toward the hole; the ground that
breaks at the end is by it, and the water goes in with them. So the pit's first picture (the fall coming through the roof) is explained.
THE GROUND ANSWERS THE TAIL. Before it breaks out the ground swells and cracks in a line that runs toward us; it bursts a hole with a raised torn lip,
slabs of turf tipped up round it and left standing, and earth pouring off the tail. Every slam leaves a trench and throws the turf up on both sides;
where it drags there is a furrow. None of that heals: the marks stay for the whole film.
THE REVEAL IS ONE BODY. No rows on either side. It starts at the BASE OF THE TAIL WE CAN SEE: the ground there humps up, and the hump runs away from
the tail as a wave, the body coming up out of the ground behind it plate after plate, in one long snaking line that swings out to the left, goes
round behind the cart and on along the far side, growing thicker all the way, trees and turf sliding off, never broken, so that the eye can follow
it from the tail's tip to where it goes over the rim. Same violet and grey plates as the tail, one after another without a gap. It takes five to
seven seconds to run its course and the camera (the recruit's look) turns to follow it. Its thickness: the tail's own 5 m at the start, 60 m or more
where it is last seen, against trees of 8 m.
