# What water does to a shot

Decided by the owner and built (2026-12-22): "water realism less important than
fun water fights. A bit of slowness but don't make it painful", and "fire on
water burns less, not 0". The code is `sim::water` ("a shot through water"),
the tests `crates/sim/tests/water_shots.rs`.

| Rule | Knob | Value |
| --- | --- | --- |
| A shot under water travels at this share of its speed; a line delivered at once spends its reach as much faster | `water_shot_pace` | 0.75 |
| Damage fades evenly from all of it at the surface to this | `water_shot_least` | 0.6 |
| after this much water along its own path. No hard stop | `water_shot_fade` | 10 m |
| Fire over water deeper than the knee burns at | `water_fire_share` | 0.5 |

Water is never on the crosshair's ray: what is pointed at is still the first
solid thing. Versus stages hold no depth of water, and on dry ground every
result is what it was.

**Treated.** Everything thrown or delivered along a line: the Champion's
Crescent and Heaven-piercer; the Reaver's Shuriken, Fan, Tumble, both Whirls
and the Guillotine's blades; the Elementalist's Bolt and Cataclysm (reach),
Air bolt, Gale, Cinder spray, the fire bolt, stone debris and the Fire carpet;
the Blood mage's Cast and the thorns of a reaped plant; the Dual mage's Chain,
Lance and Flurry dash (fade only: its run is her body); the Bulwark's thrown
shield. Strikes from above (fade only): Meteor's blow, Judgement, Smite, Storm.
Creatures: the Ridgeback kin's spike spray, the Veilstalker's quills, the
Sandmaw's sand spit, the Broodmother's web shot, the Mireback's spew, the
Galewing's feather volley, and every bred body's thrown or spat move, the
hurled slab and thrown fire among them.

**Not treated.** Blows in hand, the Dual mage's autos among them, and bites,
tails, tongues and pounces; what rises out of the ground or is laid on the bed
(stones, Fissure, Quake, spikes, rings, fields, vines); stars, bursts round the
caster, the Air ball (it hurts nobody); a stone kicked or flung (a body with
its own weight); the Fire tornado's travel (its burn is fire's); sounds, winds
and the Siege beam at its wall.

**A splash** is not drawn or sounded yet. `World::splashes(before, ...)` says
where this frame's shots crossed the surface (`water::crossing`); creatures'
sprays, quills and throws are not in it.

**Still open:** whether animals may dive further, which is the diving work's.
