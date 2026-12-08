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

Per body per frame: one `Pose` (a few hundred bytes of stack), one `Rig::build` (about 1.5 us), sixteen `Transform`s. Nothing allocates (`a_herd_posed_and_placed_never_touches_the_heap`). Draw cost is the issue, not logic: ten waders on screen cost about +41% frame time on lavapipe (median of three alternating runs, boxes 181 ms, bodies 254 ms). Each body is about 9k vertices and is skinned in six passes (prepass, main, four shadow cascades), so about 550k skinned vertex invocations a frame; the four shadow cascades alone are +23 ms GPU. Cheaper options, not built: no shadow cast beyond ~40 m, a 70-cell grid (about 2.5k vertices) as an LOD at range, frustum culling (off for skinned bodies today), a far tier of unposed bodies.

## 6. The loop

`cargo run -p view --example wader_poses -- out.parts` then `python3 docs/world/playbook/tools/wader_sheet.py out.parts out.png` is a side-view sheet of every pose with crown and bill heights printed, in seconds. Judge the real thing with `scripts/reel.sh` and `SHOT_EYE`; **the shared target directory's `game` binary is overwritten by whoever built last**: copy your binary right after your build and run the copy. Choose a camera before a clip (the follow camera sat behind a pier box on the Underfall's shore): one eye, 12 m from the herd's flank, showed all four moods.

## 7. Not done, so do not assume it

Alert -> bolt "legs ripple" (the memo's clock is not public), Flatten and the young's Bolt as their own poses, Stamp/Jab/Shove (stage 3), mourning, a dead body that fades, painted-cast strokes on the wader bodies, a shadow-only LOD.
