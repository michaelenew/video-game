# Animal look and motion: the standard (from the Lakestilts, 2026-12-08)

How the next Underfall animal is made to look and move like an animal, from what the Lakestilts taught. Code: `view::waders` (poses), `game::waders` (the body), `look::waders` (colours), `crates/view/tests/waders.rs`. Clips: `docs/world/creatures/lakestilt-reel/`.

## 1. The route, and what it costs a species

1. **Body**: the family's cut (decision 0106) -> `cut_species!` -> `grown::grow_at(anatomy, 140)` -> one skinned mesh a kind, 16 joint entities a slot. Everything a species still owns is a cut (40 integers), an `Anatomy` fix-up (below), a table of colours and a pose function. No Blender, no new material type (`SkinMaterial` and the warm list already cover it).
2. **Size the cut to the hit box, not to the page's drawing.** The spike's cuts were 5.2 m against a 3.6 m box. A drawn head above its box is a head you swing through. Test it (`the_head_up_is_the_top_of_the_box_and_no_more`).
3. **Anatomy fix-ups the grown body needs for any bird or thin-legged animal** (each cost a screenshot to find):
   - rename the tail bone (`"rump"`): a bone called `tail*` grows spines;
   - `look.spikes = None`, `horns = None`, `stance = None` (the Ridgeback's look is the default and gives quills);
   - set `long = Some(0)` on every box written along its bone's x (toes grown along the bone were spikes);
   - clear `weak` and `breakable` on parts that are not weak points;
   - split the body box into breast, belly and rump boxes (`Anatomy::parts` may grow): the smooth union is an egg, one box is a can.
4. **Vertex colours are linear.** Write palettes as sRGB in `look`, convert once. Pale animals in the Underfall need a little emissive (0.17-0.20): the fall is behind the herd and the side a fighter sees is in shade.
5. **Grid.** 260 cells gave 24k vertices a body; 140 looks the same at 4 m and costs about a third. A herd pays every vertex ten times.

## 2. Proportions that read

Tall wader: legs about 42% of crown height, body an egg riding at 45% of it, neck three links summing to 45%, bill 17% of the neck, toes long and flat. Make the **young** its own cut, not a scale: bigger head and eye against body, short blunt bill, legs a little shorter. At 40 m the young must still be smaller than any adult standing in the same pose.

## 3. The poses each mood needs (and nothing else)

Blend between a few absolute neck lines (world pitches of the five links) and read the blend from the snapshot. For a wader: **easy** (long loose S, head level, a slow sway), **taut** (neck a straight post, bill level and pointed), **drink** (neck bent down to the water in front of the chest; the legs stay straight under the body, because a crouch with the body pitched splayed them like a spider), **flee** (neck thrown level and forward, body low, legs reaching, wings a little off the body).

| Sim fact | Shown as |
| --- | --- |
| `Critter::body().height` (the head, rising over 12 f) | share between drink and up: the crown is the box's top at both ends |
| mood Alert (or sentinel not Calm) | taut line, legs straight, no sway, no glances: stillness is the read |
| mood Bolting, speed | flee line weighted by speed, so a pose follows the body's acceleration, not the mood's flip |
| speed | gait: cycle length = speed x a fixed period (a foot never slides) |
| `FLINCH` timer | body snaps back, wings flare, head shakes, decaying with the timer |
| leader flag | scale to the box (3.8/3.6) and a slow irregular head sweep |
| `DEAD` | on its side, neck let go |

## 4. Timing

- **Periods are powers of two** (gait 128/64/32 frames, sways 256-2048). The clock wraps at 65536, so anything else pops after eighteen minutes. `a_pose_is_a_function_of_its_cue` caught the first version doing exactly that.
- Gait period by band, not by speed (walk <2.4 m/s, brisk <5.5, run above); the cycle length carries the speed. One pop at a band change is the price of staying a pure function.
- A mood that flips with no ramp in the snapshot (Alert -> Uneasy) is a one-frame change of neck line. Hide it behind something that does ramp (a head drop, a speed) or accept it as a snap; a noticing animal should snap.
- What reads at 30 m: the **line of the neck** (a post against water) and **which way the bill points**; a warm bill colour says so from a long way. What does not: leg phase, wing detail, anything under 20 px.

## 5. Cost

Per body per frame: one `Pose` (a few hundred bytes of stack), one `Rig::build` (about 1.5 us), sixteen `Transform`s. Nothing allocates (`a_herd_posed_and_placed_never_touches_the_heap`). **Draw cost is the issue, not logic.** A body is skinned in six passes (prepass, main, four shadow cascades), so a vertex costs six, and about 0.065 ms of lavapipe per thousand invocations: ten 6.6k-vertex bodies added +41% (boxes 181 ms, bodies 254 ms, the first measure).

What worked (`game::waders`, medians of three alternating runs, dev-opt build, lavapipe, ten on screen, same view; boxes / old bodies / new bodies):

- herd 30-40 m off: 238 / 279 / 241 ms (+17% -> +1%);
- herd 18-26 m off, the worst a player gets: 214 / 254 / 220 ms (+19% -> +3%).

1. **Three grids, by distance from the camera**: 140 cells (6.6k vertices) inside 14 m, 70 (1.6k) to 60 m, 50 (0.7k) beyond, with a 12% gap coming back so a bird on a line does not flicker. Two grids (140/70 at 32 m) only got the 30 m view to parity; the close view stayed +12% until the fine grid was held to 14 m.
2. **No shadow cast past 40 m** (`NotShadowCaster`, a command only on the frame it flips; the state is kept in the pool, so nothing allocates).
3. **Culling with our own box.** Bevy computes no `Aabb` for a skinned mesh, so `NoFrustumCulling` was the only way it drew. Insert an `Aabb` and drop `NoFrustumCulling`; the vertices come from the joints and ignore the entity's transform, so **move the entity to the body each frame** or the box stays at the origin and culls the herd. The box is generous and fixed (7.2 x 5.4 x 7.2 m).
4. Measure with `--profile` (frame_time, mean of the last five readings of a 70 s run) and alternate the configurations; load on the machine moves a run by 10%.

Not done: a shadow-only coarse mesh (Bevy has no shadow-only flag), a far tier of unposed bodies (the Meadow's far herds are `game::far_waders`: one shared 100-triangle mesh, no skin, from the sighted records).

## 6. The loop

`cargo run -p view --example wader_poses -- out.parts` then `python3 docs/world/playbook/tools/wader_sheet.py out.parts out.png` is a side-view sheet of every pose with crown and bill heights printed, in seconds. Judge the real thing with `scripts/reel.sh` and `SHOT_EYE`; **the shared target directory's `game` binary is overwritten by whoever built last**: copy your binary right after your build and run the copy. Choose a camera before a clip (the follow camera sat behind a pier box on the Underfall's shore): one eye, 12 m from the herd's flank, showed all four moods.

## 7. Not done, so do not assume it

Alert -> bolt "legs ripple" (the memo's clock is not public), Flatten and the young's Bolt as their own poses, Stamp/Jab/Shove (stage 3), mourning, a dead body that fades, painted-cast strokes on the wader bodies, a shadow-only LOD.
