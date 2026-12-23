# A swimmer who fights: what the pose needs

For the Look and Rig leads. Fighting while swimming is on
([fighting in water](fighting-in-water.md)); nothing in the drawing was changed,
and what follows is read off the code. One picture since bears out its first row:
[the Shadow Reaver swimming, and twelve frames later in her
slash](swimmer-attacks.jpg), standing in the water.

**Where the swim is chosen.** `view::play::free` (`Action::Free` only) returns
`swim(input)` when `PoseInput::swimming` is set, from `PlayerView::afloat`;
`shape_of` gives it shapes 220 (treading) and 221 (swimming) for the crossfade.
`swim` puts the hips by the surface: `water_float` (1.3 m) over the feet.

**What shows the wrong one.** `pose_for` sends every other action elsewhere
before `swimming` is asked about, and a swimmer is never `grounded`:

| State | Drawn now | Looks like |
| --- | --- | --- |
| Channel, startup, active, recovery | the move's clip (the air move's) | upright, hips about a third of a metre below the crawl's: stands up, then lies down again |
| Dodge | `Clip::AirDodge`, no roll (`interp::roll_of` is upright off the floor) | an airborne dodge sunk to the chest, though it is a burst along the surface |
| Hit stun | `Clip::Launched` | tumbling in place in the water; right only when the blow throws her clear of it |
| Block stun, guard | cannot happen: no guard in the water | |
| Stagger, held | their own clips, hips at standing height | upright in the water; passable |
| Rush, hauls (zip, Flurry dash) | the move's clip | as the attack |
| Reave over deep water | the ground clip, with its stride | legs striding under the surface |

**What the renderer is already told.** `afloat` (every frame, whatever the
action), the action and its frames, the move's kind, `travel` and speed, facing
and aim. The surface is `water_float` over the feet. **Nothing is missing from
the simulation.** `afloat` is derived from where the body is, so a rollback
redraws it. One caution: it turns off on the frame a blow lifts her over the
surface, and on again as she falls back.

**The smallest set that would do**: one swimming base, with the arms layered
over it. No new clip per move.

1. Attacks and channels: `swim()` for the hips and legs (the treading branch,
   leaned toward the crawl with speed), with the move clip's torso, head and
   arms over it (`Pose::take_group`, as `attack` already takes walking legs),
   aimed as now. The torso should keep the swim's forward lean in part, or the
   crawl-to-strike change still reads as standing up.
2. Dodge: one new pose, flat and streamlined on the surface, arms ahead, a
   hard kick; turned to `travel`.
3. Hit: the tread with `Clip::HitLight`'s torso and arms over it
   (`Pose::layered` on its difference from rest); `Launched` only when not
   afloat.
4. Stagger and held: the tread's legs and hips under their own upper body.

So: one new pose (the dodge) and three uses of layering. Check the big
two-handed swings (hammer, scythe) by eye: they may want the hips higher than
the tread's.
