# Morph cut N: the morph in the desktop game (`--morph`)

`--morph` (`?morph` on the web, through `platform::flag`) starts the Underfall
at the spawn with the cage at the hulk. `X` takes the nearest part within
`MorphSense`; `Z` feeds the first part in the bag (Shift+Z: yes, let an egg
restart a grown morph). A HUD line (bottom left) says: stage, kind, hunger
word and n of `MorphSteps`, meals, grown %, stage n of 3, what it leans toward,
the lent virtue and its time; then the bag; then which way the cage is until
it is out; then the last thing that happened (a feed's words, or the refusal).
The morph is a ball sized by growth and stage (pink until it eats an egg),
following at heel once freed; parts are small shapes under columns of light
(blue hide/ward, amber edge, pale egg). Shots: `shots/morph_*.png`
(`SHOT_MORPH`, documented in the manual).

## Where the state lives

`sim::feeding::Kept` (moved from `play/src/morph.rs`; the rig is a thin face
on it, `walk_over` picks parts up by walking as before). The game holds it in
`Sim::morph`. Counting (`tick`), `feed_at`, `STAND_IN`, the words are written
once.

Does it affect the sim? Hunger, meals, tier, eaten counts, the genome, the bag,
the morph's position: no, they decide only what is said and drawn. **The lent
virtue does**: `Kept::tick` writes an Edge into creatures' health and a Ward
into the fighter's, after `advance`. Fine in single-player (nothing replays a
frame); a rollback or a second machine would not see it.

**World bytes to put it in the snapshot: 8 per seat** (`Lent` = virtue 1 byte +
`until: u32`, padded), 32 for four seats, if the virtue is held per seat;
the edge/ward would then be applied inside `advance`. Fed-in-the-world is
the other half (an input naming the item, as `Travel::feed` already is for
`game::bag`); that needs no further bytes beyond the existing keep state.
