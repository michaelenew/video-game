---
status: critique of strider-1.md and strider-2.md, with a merge recommendation; written 2026-12-06
reads: world-engagement.md 1, 2 (2c, 2d), 3d; decision 0001; web-underfall.md; CLAUDE.md (drifts); crates/sim/src/drift.rs, hazard.rs
---

# Strider: two pages compared

Short version: **draft 1 is the base** (it is a buildable, learnable clock with a real
harm rule and a clean secret). **Draft 2 supplies the animal**: its habits, its head, its
irregularity and its second secret. Neither page is safe to build as written.

## Facts both pages are checked against

- `drift.rs` today: one axis-aligned `Solid` between two stops, `wait/go/stay/back` frames,
  `near_reach` = 5 tiles = **80 m**, carries riders, gives leaving speed. It has no push, no
  crush, no path, no slope, no rotation. Every "slope" on a back is therefore drawn only,
  unless built as steps.
- `hazard.rs`: `MAX_HAZARDS = 16`, placed from a table. No hazard at a function-of-frame spot
  exists yet (draft 1 says so; draft 2 never asks).
- Decision 0001: the Stem's foot and the Understory are **always** dusk (condition 5); the
  moving shade is the island's, one sweep per 20 min, at a bearing set by the sun (cond. 3).
  Nothing says the sweep has three bearings or ever reaches the Stem.
- Plan 2d: at clock 10:00 the player at the lake sees the Strider "turning toward you";
  a first jump is **3.9 m** (fightspace's "jump"); Bulwark is not a mover.

## 1 · Alive, or a hill-shaped train?

**Draft 1** is a train with good dressing. Its life is a list of ornaments: breath (0.4 m/7 s),
head nod per foreleg step, flocks, a shudder once a lap, a head "turning to look at something
on the ground", late sound. Every stride is identical, every lap is identical, and it never
responds to anything. The best items are the sound lag (4.4 s at 1.5 km, a real proof of size)
and the Motes lighting it into a spine of light at dusk. The "looks at something" beat is
decoration that cannot be explained by anything, so it reads as animation, not mind.

**Draft 2** is alive in the way that matters: the **head leads the body by two seconds** (the
player learns to read intent), each stride is a few percent off by a hash, it freezes
mid-stride for a Sailwing's bone-crack, it stops and stands to look at a skyfall for 20 s (a
free skyfall pointer), it listens at the Sinks and refuses the karst, it has moods per lap
(placid, brisk, restless). The "refuses the hollow ground" and "notices" habits give a reason to
every behaviour. Cost: two of these (skyfall, Sailwing) assume those events are scheduled by
frame; the page flags it. Take the habits; they are what the web's "beneath notice" has to be
set against.

## 2 · The circuit

**Draft 1** is the stronger plan. Lap 20 min = shade period, one clock, every district meets it
at the same point of the shade every lap. It states clock zero (4.5 min into a lap, a far hill
walking away), so plan 2d's beat at 10:00 (turning toward the lake) is met by construction,
and the shade's leading edge arrives at the Fallfield rub at clock 4:00, which matches 2d's
"4:00 the shade comes over". It respects 0001 cond. 5 (two stops always dusk, Motes always lit
there) and writes the consequence for the Underfall lead (one constant pair; changing one moves
a hunt). Every stop has a reason (moss, bones, hollow ground, water). Weak spots: the stride
count must be a whole number across stops and eased turns (tuning, not a proof); the Lip pass
"about 60 m" and the Stem-to-Fallfield adjacency are assumptions it flags.

**Draft 2** is better observed and worse built.
- Direction **reverses two laps in three** (it follows the shade's leaving edge from "three
  bearings"), forks by shade, pace slows a quarter in shade, stops shorten when brisk.
  Result: **the Strider is no longer the clock**. Where it is at minute *m* depends on a lap
  hash, the direction and the shade, so the "turning toward you at 10:00" beat of 2d and every
  Underfall hunt that leans on it cannot be promised. The three-bearings claim is not in 0001
  (sun is fixed, the island moves).
- "Lap always 1,200 s" while stops, speed and path length all vary: not demonstrated.
- It says the moving shade reaches the Stem on one lap in three. The Stem's foot is always dusk
  by 0001, so "feeds when the dusk is on it" is true every lap and says nothing.
- It never states clock zero.
Keep from it: the **two forks** idea in a **fixed** form (shade-lit shore vs ford is a fine
reason, but choose it from the lap number mod 3, not from reading the shade), and the Sinks
detour with its reason.

## 3 · Its back as a place

**Draft 1**: Withers 12x12 at 44 m, Saddle 22x16 at 36 m (the fight place, under 12 degrees),
Rump 10x14 at 34 m, 4 m knife neck-crest, five flank-fold tiers a side, mane. Honest about the
engine (twelve overlapping slabs, up to 0.5 m seams), and the bob (0.5 m per footfall, halves
out of step) is the right thing to stand on: it moves, but gently. Problems:
- Slabs are axis-aligned boxes **8 m wide on the spine**; the saddle is 16 wide. Two rows? The
  page says twelve in total. Unsaid.
- Domed 35-45 degree sides, a 30 degree knife edge, "2 degrees of roll, 3 of pitch" **cannot
  exist** as boxes: they are drawn, standing is on flat slabs. The page should say which are
  walked on.
- The flank-fold stair, the goats' route, is not in its real-near table (only slabs, legs,
  hazards). So the hinted route is not climbable.
- It says 120 m for "near"; `near_reach` is **80 m**.

**Draft 2**: tail tip, six skin-fold ledges, hip step (0.5 m risers), meadow 24x12 at 40 m,
five scutes (3 m rises), mane ridge 1.5 m, neck (ramp when low, wall when up), flank
(unstandable wall). **Everything is built as steps and plates**, which is what boxes can do;
"no riser over 0.5 m" and "plates overlap by a metre" are the right build rules. Its back is a
better place: more varied, a tightrope, a stair of scutes, a breathing cave. Problems: the
neck as a "ramp under 25 degrees" is three boxes (a stair, not a ramp); the head is "not
standable" yet the boarding route runs over lip and muzzle; belly "24 m" vs hip "36"; 21 boxes
with three more for the neck is the cost it admits, and it counts it.

What moves under a standing player: draft 1 gives the stride bob and a 6 s forward tilt at the
kneel (a tilt boxes cannot make; it would be a slab lowered). Draft 2 gives a 0.5 m sway, 0.8 m
breath rise, plates that lift with feet. Take draft 2's plates and pairings for the build,
draft 1's timing numbers.

**First boarding hint.** Draft 1: the kneel brings the withers to **8 m above the rock's top**,
described as "within a long jump". A first jump is 3.9 m and the rock is a camp, so as written
**nobody can board**. The fold-ledge stair would fix it, or the kneel should land the top
slab within about 3 m. Draft 2: lip within a long jump of the rock, the neck then a ramp;
more forgiving, and the goats walk it, but the unmarked stack of lip-muzzle-mane is vague and
its "head not standable" rule contradicts it.

## 4 · Harm

**Draft 1** gives a rule that is true to "beneath notice, dangerous near": it never steers, then
**four foot-landing hazards**: pad 5 m radius, shadow disc from mid-swing, **2 s** warning, leaves
in under a second, heavy hit not a kill with stagger, plus a 12 m ring that stumbles but does
no damage. Every danger is announced and answerable (M2). Because every lap lands each foot on
the same print, the lattice of craters **is** the warning, learnable before the first hit.
Four of sixteen slots; the cost is small. Gap: swinging legs are "not solid", so a 5 m pillar
passes through a player visually; say so or make it a hazard strip.

**Draft 2** is **harmless**: no hitbox, feet are solid boxes that nudge, a 6 m stumble ring,
4 s shadow warning. "The danger is the crowd" (Ringhounds fleeing into a person) is untelegraphed,
unspecified and lives in other pages; the Strider itself is not dangerous. Also a foot box
that "pushes out sideways by the shorter way" is a **new mechanic**: drifts carry, they do not
push (no push or crush in `drift.rs`), so the engine lead must write one. The "4 s ahead" shadow
is the better warning time, but with irregular strides (page 2's own hash) the print is not
predictable.

Verdict: draft 1 for harm; take 2's 4 s telegraph as a tuning option.

## 5 · The secret

**Draft 1, the kneel**: once a lap, 90 s at the camp rock, 20 s tremor warning in the foreleg.
Learnable by watching (it is a spectacle at the lake, visible at 10:00-13:00 on the plan's own
clock); goats board in that window; matters for **getting on** and recurs every lap, so a player who
misses it waits 20 min. Weakness: it is easy, it does not matter once you are aboard, and the
8 m gap above is a bug.

**Draft 2, the plumb neck**: at the Stem, at full reach, for 25 s, only while the shade is on
the Stem, one lap in three. It matters for **the ride up**, the point of the level, and it ties
the island's shade to the Strider, which is the best idea in either page. Learnable: three
laps (an hour) is long but the shade is visible. Weakness: depends on the shade reaching the
Stem, which 0001 does not say; "two laps in three have no full reach" makes the exit
a possible hour-long wait on a clock the player cannot see from the Stem; 25 s to climb 45 m
(a 70 degree wall) at 4 m/s is untested; and the wall climb is on a **moving** three-box neck.

**Both belong in one animal**: the kneel opens the door, the plumb neck opens the exit, and
the player's two lessons are different (watch where it drinks; watch when the shade is on
the Stem). Gate the second by the shade the player can see, but require it on one lap in
**two or three** only after the engine proof, and add an always-available fallback (the Stem
ramp, draft 1's 200 m talus) so a miss costs a lap, not an hour.

## 6 · Buildability

Both: zero saved bytes, `pose(frame)` only, the same sin-table integer work; both need a
**path-following drift** (draft 2 names it a new kind, draft 1 asks the engine lead
whether to "extend a drift"). Both need: no new shift fields; far drawing by the renderer.
- **Draft 1** asks for: path drift, 12 slabs, 4 stance columns (stance only), **4 hazards at
  function-of-frame spots** (new), a shared clock knob (lap = shade period, in the Oven), fixed
  prints as terrain data. Total ~20 near items. Lap `frame % 72_000`.
- **Draft 2** asks for: path drift, up to **21** boxes, a **push** rule on a landing foot (new
  mechanic), moving-forks and mood from lap hash and shade state, skyfall and Sailwing schedules
  by frame (not guaranteed), and a moving climbable neck. No hazards. Its own `drift::near_reach`
  number is the right one.
Neither is costed against `tests/budget.rs`; both say "a few hundred ops". Draft 1 asks less new
of the engine and its new asks are small, named and checkable; draft 2's two new asks (push,
scheduled events) are bigger and one is outside the sim.

## 7 · What each gets wrong or leaves vague

**Draft 1**: no behaviour (see 1); 8 m kneel unreachable; slopes and tilt that boxes
cannot make; flank folds unbuilt; `near_reach` stated as 120 m; slabs 8 m wide against a
16 m saddle; swinging legs not solid; the Strider's "no reason" head-turn.

**Draft 2**: loses the clock (direction, forks, pace, moods all varied); assumes a three-bearing
shade and a shade on the Stem that 0001 does not give; "lap always 1,200 s" not shown; push
mechanic not in the engine; the danger moved to "the crowd"; head standable and not; the
plumb-neck climb untested; no clock zero, so 2d's 10:00 is not guaranteed.

## Recommendation: merge

1. **Base: draft 1** (clock, circuit, print lattice, foot-landing hazards, clock zero,
   engine accounting). Fix its near radius to 80 m and its kneel to a boardable height.
2. **From draft 2, take**: the head that leads the body, per-stride irregularity (small,
   and **fixed per stride number**, so prints stay a lattice), the Sinks detour and its
   reason, the notices (skyfall, Sailwing) behind a flag, the plate/step build rules for the
   back and the scutes and tail tip as extra footholds.
3. **Secrets**: keep the kneel for boarding (extend with draft 2's low neck as the way
   from rock to back); add the shade-gated plumb neck as the ride-up secret, tied to a
   fallback, once the Shelf lead confirms the shade reaches the Stem.
4. **Cut**: draft 2's reversing direction, shade-led forks and moods (they break the clock);
   draft 1's slopes that boxes cannot make, and "looks at something" with no cause.
5. **Ask of the engine lead**: a path-following drift, four function-of-frame hazards (of 16),
   and a push rule only if the foot is solid; nothing in `World`.
