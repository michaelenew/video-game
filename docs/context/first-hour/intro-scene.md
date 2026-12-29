# The opening attack and the handoff to the Recruit

The owner scheduled completion after the game is ready for others to try
([first-hour delivery](../roadmap/first-hour-delivery.md)). The camera follows a real fight.

**Recover the branch work first.** The unmerged `claude/world-systems-scene` at
`3a4fda42a` holds eight scripted players, `World::intro_scene(seed)` and `--scene`.
Read `git show 3a4fda42a:docs/world/intro/scene/README.md` before porting it.
That branch reports 18 trials across six seeds and three timings. Rerun them against
today's game. The branch is far behind, so check its changes individually.

## Documents

- [intro/script.md](../../world/intro/script.md): fourth draft of the script, who is in it, what the player should understand.
- [intro/staging.md](../../world/intro/staging.md): every position and time the film stages.
- [intro/systems-plan.md](../../world/intro/systems-plan.md): the plan for running it as a real fight, with snapshot bytes and build order.
- [intro/storyboard.html](../../world/intro/storyboard.html): third draft; the script supersedes its scene 2.
- [creatures/quarry/design.md](../../world/creatures/quarry/design.md): the burrowing quarry as a bred creature.
- [exploration 0046](../../design/exploration/0046_ground_that_breaks.md): the design for ground that breaks.

## Built, on the working line, behind flags

| Piece | State (2026-12-26) | Where / how to see |
| --- | --- | --- |
| The staged film (stand-ins, not the simulation) | BUILT, reference only; the owner liked the third flow | `crates/game/src/introfilm.rs`, `introland.rs`, `introcast.rs`, `introcut.rs`; `--introfilm`; films in [intro/film1](../../world/intro/film1) |
| The quarry's tail | BUILT | `--quarry [metres]`, with `--crew` (five scripted hunters) or `--ride`; tests `crates/sim/tests/quarry.rs` |
| Ground that breaks | BUILT | `crates/sim/src/heave.rs` and `heave/`; `--heave`; tests `heave*.rs` |
| The harpoon cart | BUILT | `crates/sim/src/cart.rs`; `--cart`; films in [intro/cart](../../world/intro/cart) |
| Irons and lines | BUILT | `crates/sim/src/irons.rs`; films in [intro/irons](../../world/intro/irons) |
| Five abilities (Elementalist Vise, Champion Bear, Reaver Lever, Blood mage Thorns, Dual mage Twin lance) | BUILT, balance not done | key `0` in dev mode; `crates/sim/src/vise.rs`, `thorns.rs`; films in [intro/abilities](../../world/intro/abilities); tests `crates/sim/tests/abilities.rs` |
| The bowl above the pit | BUILT (block-out) | `crates/sim/src/underfall/bowl.rs` |

## Not done (state from the logs; verify before relying)

- Cameras and words over the live scene, and the cut from the scene into the pit.
- Check the handoff through the climb into the [existing class choice](../first-hour.md).
- "Moving hills" and shaking ground in the pit as ongoing life after the intro.

## The owner's measure, when it resumes

Blind first-time players are asked who they are, what attacked, who sent them and whether they would go on.
The cutscene should make this clear "without just straight up telling the user".
