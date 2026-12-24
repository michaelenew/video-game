# The great fall: the plan

The owner, playing, 2026-12-23: "very very clearly a rigid thing shaped to look a bit like a
waterfall. It has curves that just stay in one spot. And when you get close, it's just a tall solid
wall thing."

## Why it reads so today (from the code)
- `forms::skyfall` builds one opaque sheet of 72 rows once. Its edge and its tone wander down it, and
  neither ever moves: those are the "curves that just stay in one spot".
- What moves is `scale::streaks`, laid over that still sheet. The outline that the eye reads first is
  the still one, and the ink pass draws a line round it.
- It is one face, opaque, with a solid box behind it: a wall in the picture and in the rules.

## One idea carries the motion
Water has no shape of its own; it has a **moment it left the lip**. What is seen at a depth `d` now
left the lip `T(d)` seconds ago, where `T` is the time it takes to fall so far. So every pattern is a
function of (place along the lip, now - T(d)), and nothing else:
- it travels down at falling speed, faster lower down, for nothing extra;
- a streak stretches as it falls, because its lower end left earlier and is moving faster;
- it never repeats in place, and nothing is ever still but the lip.
`T` is for water in air, not a stone: it nears about 25 to 30 m/s, and spray much less. `now` is the
simulation's frame, so a rollback redraws the same water.

## What is drawn, back to front
1. **The body:** a sheet, its opacity from the pattern, whole at the lip and torn into ropes with gaps
   from about a third of the way down. Its **edge** is from the pattern too, so the outline runs.
2. **Ropes:** a second layer a metre or two ahead, sparser, faster, whiter, parting and rejoining.
3. **Veil:** spray peeling off the sides and front, slow, widening toward the foot, half gone in air.
4. **The foot:** a boil where it lands: a ring of white that heaves and spreads, waves going out over
   the lake, mist standing over it. The mist there now is kept if it fits.
5. **The lip:** smooth, dark, bending over the notch's edge, with the first tears showing.
None of it goes in the depth pass, so the ink never outlines it. No sculpted mesh is left.

## The three distances
- **Far (the wake, 500 m):** 1, 4 and 5 on a few quads. It must be plainly falling in two frames half
  a second apart, and still be the brightest thing under the roof.
- **Middle (the shore, the lookout):** all of it.
- **Near, and inside it:** the layers a body walks between, with gaps to see out through. Close to the
  eye a layer fades, so it is never a wall on the lens. Inside: white, loud (sound's part), sight cut.
  This half waits for Underfall: no solid, and the shape as stations.

## Order, each a head with a reel
A. The far view and the foot, off today's box (`forms::MOUTHS`), so that it needs nobody.
B. The same drawn from Underfall's stations (`underfall/rent.rs`): the box may then go.
C. Near and inside, with the sound.
The small fall beside it is the same with other numbers. Other arenas' skyfalls stay as they are.

## Cost
Layers seen through each other cost by the screen they cover: at worst, near, three over the whole
picture. The limit is what the splashes cost; the number is given for the wake, the shore and the
apron, before and after, with the vertices and the share of the screen. One new material, on
`game::warm`, with one uniform buffer; checked in a browser. A real card has to be measured.

## How it is judged
Reels at real speed from the wake, the shore, the apron and (C) inside; two frames half a second
apart. The question: does any curve stay in one spot? If so it has failed.

## The shape, from Underfall, 2026-12-24 00:32Z
A draft of eight stations and two breaking rocks: docs/world/climb22/fall_stations.md on
claude/world-underfall (rim at y 190, z 584; about 30 to 40 m wide; whole to y 135, ropes from 100,
white at 15, the boil at 0). They are for the new climb. **Until it is laid out, draw against today's
plane, z 586**: water leaning out from the rim would pass through ten of today's top stones.
So the drawing takes a table of stations from the start (heights, widths and thicknesses theirs, the
front held at z 586 for now), and changing the climb changes one table. A and B are then one head.
Their box goes as soon as nothing here reads it (`forms::MOUTHS`); the patch is ready on their side.
