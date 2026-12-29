# The opening attack and the handoff to the Recruit

The owner scheduled completion after the game is ready for others to try
([first-hour delivery](../roadmap/first-hour-delivery.md)). The camera follows a real fight.

**Developer rehearsal.** `--scene` or `?scene` follows the bare-handed Recruit in a live
eight-seat fight on the High Plane. Use `--scene 7` or `?scene=7` for another tail.
The [port notes and original timing sheet](../../world/intro/scene/README.md) record what
came from `3a4fda42a`. Normal Story still starts in the pit. The staged film remains available.

**The film must use a recorded fight** ([owner ruling](../intent.md)). The
[recording instructions and audit](../../world/intro/scene/README.md) cover the eight
inputs, tail state and five ability effects. The rehearsal still uses the tail on the
High Plane. The full creature and its path through deforming ground are outstanding.

**Prose check.** `cargo run --release -p view --example opening_read -- opening.replay`
estimates the directed view. Append `--recorded-look` for the original. The shown take
now frames the caster, Vise origin and target plate together for 48 of 48 frames, up
from zero. These are simulation sight checks. Rendered occlusion and comprehension are open.

## Documents

- [intro/script.md](../../world/intro/script.md): fourth draft of the script, who is in it, what the player should understand.
- [intro/staging.md](../../world/intro/staging.md): every position and time the film stages.
- [intro/systems-plan.md](../../world/intro/systems-plan.md): the plan for running it as a real fight, with snapshot bytes and build order.
- [intro/storyboard.html](../../world/intro/storyboard.html): third draft; the script supersedes its scene 2.
- [creatures/quarry/design.md](../../world/creatures/quarry/design.md): the burrowing quarry as a bred creature.
- [exploration 0046](../../design/exploration/0046_ground_that_breaks.md): the design for ground that breaks.

## Built, on the working line, behind flags

| Piece | State | Where / how to see |
| --- | --- | --- |
| Live eight-hunter attack | Developer rehearsal, through the ride | `crates/sim/src/scene.rs`, `crates/sim/tests/scene.rs`, `--scene` |
| The staged film (stand-ins, not the simulation) | BUILT, reference only; the owner liked the third flow | `crates/game/src/introfilm.rs`, `introland.rs`, `introcast.rs`, `introcut.rs`; `--introfilm`; films in [intro/film1](../../world/intro/film1) |
| Buried approach | `burrow::approach` stops at the surfacing radius. Hidden collision, warning and emerging hit volumes are checked on the High Plane. | `crates/sim/tests/quarry_burrow.rs`. Solid avoidance and moving ground remain open. |
| Tail sounds | Procedural warnings, impacts, breaking plates and running | [Sound index](../look-and-sound.md), [roll](../../world/creatures/quarry/sound_roll.wav), [run](../../world/creatures/quarry/sound_run.wav) |
| The quarry's tail | BUILT | `--quarry [metres]`, with `--crew` (five scripted hunters) or `--ride`; tests `crates/sim/tests/quarry.rs` |
| Ground that breaks | BUILT | `crates/sim/src/heave.rs` and `heave/`; `--heave`; tests `heave*.rs` |
| The harpoon cart | BUILT | `crates/sim/src/cart.rs`; `--cart`; films in [intro/cart](../../world/intro/cart) |
| Irons and lines | BUILT | `crates/sim/src/irons.rs`; films in [intro/irons](../../world/intro/irons) |
| Five abilities (Elementalist Vise, Champion Bear, Reaver Lever, Blood mage Thorns, Dual mage Twin lance) | BUILT, balance not done | key `0` in dev mode; `crates/sim/src/vise.rs`, `thorns.rs`; films in [intro/abilities](../../world/intro/abilities); tests `crates/sim/tests/abilities.rs` |
| The bowl above the pit | BUILT (block-out) | `crates/sim/src/underfall/bowl.rs` |

## Not done (state from the logs; verify before relying)

- The Look handoff (`git show 1e6404e96:docs/world/status/look.md`, 2026-12-26)
  confirms directed cameras over the live scene were never begun on the old branch.
  The new sweep and Vise shots are in `crates/view/src/rehearsal.rs`. Verify them on screen,
  finish directing the attacks and ride, add dialogue and cut into the pit.
- Check the handoff through the climb into the [existing class choice](../first-hour.md).
- "Moving hills" and shaking ground in the pit as ongoing life after the intro.

## The owner's measure, when it resumes

Blind first-time players are asked who they are, what attacked, who sent them and whether they would go on.
The cutscene should make this clear "without just straight up telling the user".

## What the next take must show

The owner on the staged cut, “Probably the only thing that really lands is the reveal of the monster, and a bit of the elementalist's portion with the earth coming up around their feet before the ability comes out. It has the beats though, and the idea is the gameplay needs to look good enough and read well enough that it belongs in a cinematic”.

Keep the [cut's](../../world/intro/film1/cut1.mp4) sequence in the bowl above the Underfall, the scale of the purple creature's reveal and the ground moving at the caster's feet. Use the [individual gameplay captures](../../world/intro/abilities/) to judge the moves. The Lever was fifth to land. All five still need a readability pass.

### What the fight actually does

The first Lever hit widens the crack a little. The Blood mage now waits for the Reaver’s **wrench** to move or shed plate 10. The scene test withholds the Reaver’s input and sees a crack without a Thorns input. Across six seeds and three rest timings it checks the input and effect order, health loss on the marked wound, second plate removal, both irons, eight riders and the recorded replay.

In the shown take the Lever appears at 8.13 s. At 8.73 s the wrench tears plate 10 off. Thorns starts at 8.97 s (formerly 8.17 s) and bursts at 9.87 s on exposed flesh for 221 damage. At 10.40 s Maren casts and at 10.42 s **a different plate**, 12, comes off. The [script](../../world/intro/script.md) still calls for spikes through a crack and a lance finishing that same opening. The current take cannot show that claim. The reader now reports the wrench, burst and second plate separately.

Aiming at 10 from Maren’s usual station hit intervening armor or missed. Moving her station and aim to 10 with ordinary inputs dealt 195 there in six normal-timing seeds. Plate 12 stayed cracked and neither iron fired. Keep her on 12 while testing how to let a single wound feed the second shot. Both irons can still share one socket in this rehearsal. The new timing puts the first gunner’s launch at 10.52 s outside the estimated sightline. Frame both engines for the volley next. Check what a fresh viewer sees in ordinary gameplay and again on film before judging the handoff.

### On screen

The frame 430 Chromium capture (7.17 s, before this timing change) shows the raised stones around the tail and cart, but the caster is tiny. Even with `shot_bare=1`, the High Plane title, morph tutorial and Bare Hands controls overlap the fight. The web mouse hint was separately hidden. Model loading timed out under software rendering. Clear the overlays for playback, bring the caster and first stones closer, then watch the motion with models loaded. The prose cone cannot prove visual legibility. Keep the High Plane as a mechanics test only.
