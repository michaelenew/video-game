# The cart: how it is to work

2026-12-26, Systems. The picture and every size are Look's: `docs/world/intro/staging.md` sections 3 and 5 on `claude/world-picture`, drawn by `cart()` in `crates/game/src/introfilm.rs` there. This is the thing itself, in the simulation.

**Room:** 128 bytes of `World` for the cart, the two irons and their lines (Engine, 2026-12-26). Out of the hash while there is no cart, so no recorded match moves; every position in it goes into `World::shift`.

## What is kept, and what is worked out

Kept (`World::cart`, `crates/sim/src/cart.rs`): whether there is one; its place (the ground under its middle) and heading; its velocity and rate of turn; how far open it is (frames, 0 shut); who is lashed (a bit a seat); two irons, each loose, flying, fast or cut, what its far end is fast to, and how much line is paid out.

Worked out, by one function each that the solids, the riders and the renderer all read: where any point of the cart is in the world; the height, pitch and roll it lies at, from the ground asked under each end of each skid with the skid's **full position**, height and all; the boxes it is solid as.

## Solid

Boxes here are square to the world and the cart is not, so the deck is a row of slabs across its length, each no bigger than what fits in the turned deck, so that nobody stands on air at a corner. **Eight boxes at the most**: the deck, the mast, and whatever is worth bumping into. Raised with `Terrain::raise_moving` in `World::terrain()` **after what players made and before the drifts** (the list keeps whoever is raised first).

## Riders

Whoever stands on it is moved with it before their own step, by the whole motion, turn as well as travel (`World::carry_riders` is the road). Whoever is **lashed** is put at a place round the mast by their seat, and is there however it bucks; they may look and turn, not walk; their arms are free. Unlashed again by the same word, or by dying.

## Lines: one rule for all of them

A line has the cart at one end and at the other: **a seat** (somebody hauling it), **a creature** (its slot, the part, and the point on it), or **a point of the ground**. Longer than what is paid out, it pulls: the cart toward the far end, and the far end toward the cart by their weights (a fighter a good deal, a creature by its own rule, the ground not at all). That is how the cart is hauled at a walk before the fight and dragged in it, by the same rule.

The cart answers a pull as a sledge does: easily along its skids, hardly at all across them, and it turns to face the pull. The skids drag a little; open, the flukes and outriggers drag a lot more and stop it tipping. Numbers to come near, all in the Oven: hauled at 6 m/s; dragged from rest to 20 m/s in about 1.8 s; stopped from 6 m/s in about 2 s.

## Words

No button is free, so what a hunter does with the cart is a word on the wire, `Destination::Crew(..)`: take up the hauling line or put it down; open the cart; lash or unlash yourself; fire iron one or two along your crosshair (the iron is an aimed skillshot from the engine: `aim.rs`); cut a line. Each only from within reach of the thing (the mast, the engine, the line).

## In what order

1. The cart stands on the ground, is stood on, is hauled about by a seat, carries people. Drawn shut.
2. It opens. Drawn opening.
3. Lashing.
4. Irons and the pull, on a creature that is there already as the stand-in.
