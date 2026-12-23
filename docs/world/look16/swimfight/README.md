# A swimmer struck, and a swimmer's swing against its volume

All in the Underfall's lake at `-30,548,3`, a Champion unless said, the lake
pictures before the change being the game at `6ca29df0` plus the screenshot
hook. `SHOT_STRUCK=hit@90` (also `heavy`, `stagger`, `held`) lands a blow on
player one on that frame; nothing near the player in the lake does it on its
own. It writes the state directly, so there is no knockback, no sound and no
effect of a real blow. Dodges are `SHOT_PRESS=_:90,SHIFT+A:3` with `DEMO=1`.

## What changed

- A light and a heavy hit drew the same pose (both used the light clip), and
  from behind it could hardly be told from treading. Now the whole body is
  thrown back about the hips, rolls to a side, sinks and flings its arms:
  24 degrees back for a light hit, 40 for a heavy one, easing upright as the
  stun runs out.
- A stagger tips back and rolls side to side, 40 frames to a roll.
- A treading swimmer's attack leans 24 degrees, not 14.
- A hold, the dodges and everything on dry ground are unchanged
  (`view/tests/swim.rs`, the `on_dry_land_*` tests).

A hold can reach a swimmer only from another fighter's grab or a pinning
effect; the lake's creatures were not found to have one.

## states-from-the-fighter.jpg

Top row before, bottom after. Tread, light hit, heavy hit, stagger.

1. Tread: legs fade out in the water.
2. Light hit, before: the tread with the coil moved. After: leans to a side;
   still modest, and nothing flashes or splashes to say a blow landed.
3. Heavy hit, before: the same picture as the light one. After: thrown back,
   an arm in the air. The head goes partly under and the body is dark against
   the water.
4. Stagger, before: an arm out. After: little different in this frame, which
   is where the roll passes through upright. The stagger is the weakest of the
   three.

## states-from-the-side.jpg

The same, the camera a quarter turn round.

1. Light hit, after: chest up and back; easy to miss.
2. Heavy hit, after: a clear arch. The legs trail stiffly; they do not kick up.
3. Stagger, after: leans back a little, arm out. Reads as unsteady only in
   motion, which no still here shows.

## held-and-dodges.jpg

As it is now (not changed this round): held, dodge left, right, back.

1. Held: arms drawn in, legs as treading. Nothing says who holds, and there is
   no struggle.
2. Left and right: flat, head first, the way it goes. They read well. The
   coil at the hands looks like a spring held out front.
3. Back: head first toward the camera, so it foreshortens to a small knot with
   the legs standing up behind. It reads as a tumble more than a dive back.
   No wake or splash on any of the three.

## volume-hammer.jpg and volume-sweep-executioner.jpg

The debug overlay (red or orange: `state::hitbox`; blue: the hurtbox) on an
active frame: swimming behind and side, then on land behind and side.

| Swing | Land | Swimming |
| --- | --- | --- |
| Champion hammer (air hammer in water), head to the volume's end | 0.00 m | 0.00 m |
| Blood mage Sweep, scythe tip to the volume's end | 0.00 m | 0.00 m |
| Reaver Executioner, nearer hand outside the volume | 0.00 m | 0.00 m |

Measured in code on every active frame
(`a_swimmers_swing_is_drawn_on_its_volume`), which also poses each swum frame
standing and holds the swum one to within 0.1 m of it, for the Champion, Blood
mage, Reaver and Bulwark. Swimming is no worse than land, so no pose was moved
to the volume.

1. Hammer: taken with `SHOT_ALPHA=1`. Between two simulation frames the drawn
   head is part way from the last frame's place, on land and in water alike,
   and can sit well off the volume on a fast overhead.
2. Sweep and Executioner: taken without it, so the same lag may show.
3. Sweep, swimming: the scythe is under the surface and very faint.
4. Executioner: the volume is flat (tested on the floor, any height), so only
   the floor distance is measured. The Reaver's blades and the Bulwark's
   shield are part of the model and were not measured, only the hands.
5. Land pictures are at the start point in poor light, with a creature in two
   of them.

## Not done

- No before picture of the 14 degree treading lean beside the 24.
- No clip: the stagger and the easing back upright were not seen in motion.
- Only the Champion was pictured struck.
