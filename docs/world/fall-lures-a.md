# The fall as the draw: eight competing lures (A)

**Read first.** The wake view already shows the fall: a bright white pair of
falls at top centre, over the lake (`docs/world/crag6/1_wake_spot_toward_the_fall.png`).
It is one thing among six. The wagon creaks "66 m ahead" (a nearer, louder
sound), the wreck and the crag's heaps are closer, and the crag reads as a
building. Both blind walks went for the wagon, the lake's far shore and the
back wall, and neither named the fall. A lure has to bring a light or a sound
the wagon does not have, or a line that runs down to the foot.

**Rig fact.** `crates/play/src/lures.rs` never puts a lure line in a reply, so
a cue only counts if its words come from the game's own text. Every test below
reads the reply, not `lure seen`.

## The eight

**F1 Daylight down the hole.** *Sees:* the lid hole is the only daylight in the
pit. A dense ring of crystals (growth sort "lid crystal", thick within 15 m of
the hole, thin below) plus lit spray under it draws a pale shaft over the pool.
From the Lip the hole stands above the 95 m terrace hide line, so the shaft
shows. *Reads:* the look reply names "daylight falling, far ahead" while the
shaft is in view. *Why the fall:* the light is where the water is. *Build:* one
growth entry, one cue row at the foot (reach 8 m); Look must make the shaft
bright. 0 boxes, about 2 h.

**F2 The roar, in bands.** *Sees:* nothing; *hears:* the reply names the water
by distance: "a roar, far ahead" (over 300 m), "a roar, close, low ahead"
(under 150 m), "the roar fills everything" (under 30 m). *Why the fall:* the
wagon's creak is one sound at one place; this one grows as you turn toward
the fall. *Build:* three cue rows at the foot (radii 300, 150, 30 m) and a
reply hook in the sim (not yet there). 0 boxes, about 1 h.

**F3 Stones across the near arm.** *Sees:* a line of pale flat boxes, 2-2.5 m
apart and uneven, out from the Lip's shore across the lake's near arm. The
lake is low, so the terraces do not hide it. *Reads:* "stepping stones". *Why
the fall:* it is a jump course to the fall's side, and each stone shows the
next. *Build:* about 30 boxes, about 3 h. Every gap at 3.9 m or less, for the
Novice's jump.

**F4 A notch in the terrace.** *Sees:* the 27 m tier's front cut along the sight
line from the wake spot to the foot. An uneven gap 12-20 m wide frames the fall
through the wall as a V the eye runs down. *Reads:* "a gap in the terrace".
*Why the fall:* the one clear line from the Lip ends at the foot. *Build:*
three box edits on the 27 m tier, about 2 h. Edges ragged, never ruled.

**F5 The slab that rises.** *Sees:* a flat slab on the far arm of the lake, a
drift (`sim::drift`) that rises and sinks on a 40 s cycle and moves toward the
foot. Motion pulls the eye across the water. *Reads:* "a slab, rising". *Why
the fall:* a rider is carried toward the foot. The owner's warning applies, so
the ride must end at the foot, not at a view. *Build:* one drift box, rider
carry, about 3 h.

**F6 The cart's trail.** *Sees:* the caravan's wagon was dragged off. A trail of
split crates and shafts (boxes only, no loot) runs from the wagon over the
rubble toward the foot, a dark line from the Lip. *Reads:* "wheel ruts run off
toward the fall". *Why the fall:* it turns the wagon pull, which takes the
walks, into a line to the fall. *Build:* about 20 small boxes, about 2 h.

**F7 The lip ledge.** *Sees:* a broad shelf on the fall's west wall, 30 m up
the spray, above the terrace line. *Reads:* "a ledge at the top of the fall".
*Reward:* a view of the lid hole and the upper gallery, counted as the half
reward. *Why the fall:* it answers "what is up there". *Build:* one ledge box
and a cue at its top (reach 4 m), about 2 h. It must be reached from F3's last
stone or F4's notch, since the Novice cannot climb to it.

**F8 The breathing lid.** *Sees:* the rim over the hole sinks and rises on a
30 s drift, the spray pulsing up through it. *Reads:* "the roof groans, dust
falls, from over the water", each cycle within 200 m. *Why the fall:* the
source of the danger is at the fall. *Build:* two drift boxes and one cue row,
about 3 h. The hole stays open; the drift never covers it.

## Build together, and what fights what

- **Cheapest round:** F1, F2, F4, F6. Light, sound, a sight line and a sign,
  about 7 h, with no creatures, items or heals. They share no geometry.
- **Interfere:** F3, F5 and F7 all claim the lake, so at most two. F1 and F8
  both claim the lid over the hole, and F8's drift must not dim F1's light.
  F6 and F4 both point at the same clearing, so test them apart.
- **Look and reply hooks** (F1's light, F2's bands) are not ours. Ask the Look
  and reply owners before build.

## How a blind walk shows it worked

Novice from the wake spot, two blind walkers, four game minutes each, no
hints. **Pass:** the walker comes within 150 m of the foot, names the reason
in its own words (light, roar, notch, ruts, stones, ledge or groan), and its
heading had turned toward the fall before it said so. **Fail:** it goes to the
wagon or the lake's far shore first, or names none of them.
