# 0043 -- The Minecraft problem: why the combat feels one-dimensional

Status: **the owner's problem statement, 2026-12-23. Nothing tested yet.** It
is one of the things the ability layer ([0041](0041_the_ability_layer.md),
[0042](0042_ability_concepts/README.md)) is meant to solve, but the causes it
lists reach past abilities into the core.

## The owner's words (2026-12-23)

> One thing I want abilities to solve is this problem. Leaving it here for reference
>
> The problem: the combat feels too Minecraft-y.
>
> Interpretation:
> - The combat is too one dimensional. W+M1 style, minimal thinking, mostly walking forward and mashing attack. There are no meaningful decisions to make moment to moment.
> - Possibly, the apparent most effective thing is to simply click faster. There's no apparent reason to vary movement, dodging, or use anything but the single highest damaging move.
> - The pace is monotone. There's no give and take, no clash and retreat. Both parties each do one thing until one comes out on top
> - Most of space doesn't matter. The only real thing that makes any difference is how far you are from the opponent you're facing. Moving sideways, jumping, dodging all don't have a place in a real fight.
> - Combat overall has no variety. Every engagement is a copy/paste.
>
> Possible root causes:
>
> - The combat is genuinely not deep. The most effective thing is always the simplest one: click faster. Can be confirmed or ruled out with: strong bot / weak bot comparison. If a mashing bot wins 50% of the time against one finely tuned, then the combat needs to be rethought.
> - It's a skill or knowledge gap. Smash has a similar curve. New players get into the game and spam whatever single move makes the most sense to them over and over, but the combat at high levels of play is very deep. Can be confirmed by putting more play time towards learning each class deeply and seeing if depth emerges.
> - It's a speed thing. There is depth, but the depth lives in gaps that are frames long, too quick to ever feel. Can be confirmed by slowing the game down and seeing if the aparent depth emerges.
> - It's a cadence thing. There are no resources, no cooldowns, no cast times. 100% on all the time feels monotonous and boring, or too frantic to fully enjoy.
> - It's an animations thing. A big part of the effectiveness of a move is in how far it depletes a health bar, but 2x the health drop doesn't feel like twice as big of a move, so all moves end up feeling roughly the same. Can be confirmed by making two versions of some character and seeing how much the effect goes away: big polished animations vs minimal animations
> - It's a variety thing. Size of hit boxes, direction and speed of knock back, timing, charging moves, etc just don't change that much move to move. Can be confirmed by auditing the numbers and comparing to smash.
>
> Possible solutions:
>
> - If combat is genuinely not deep: Examine what we thought would create engaging combat that didn't. Understand what does create depth in other games, layer those in, see what clicks.
> - If it's the skill / knowledge gap, then it depends on the type of game we're trying to make.
>     - fighting game: do what smash does: Make Kirby. New players choose Kirby, float up, then down b dozens of times in a row. This is repetitive, but it offers a sense of control by letting the player escape from the fray, focus on their own timing and rhythm without worrying about being attacked, then have some way to strike without needing precise timing. It's about creating an effective and interesting experience that is not strongly tied to skill.
>     - RPG: let them build up their character one step at a time so they learn each new move deeply before moving on.
> - If it's a speed thing: slow it down. You need the slower times to process the faster ones.
>     - Cooldowns
>     - Longer animations (paired with bigger effects)
>     - Cast times
> - If it's a cadence thing:
>     - Resources (does dual mage feel this way too?) - stamina / mana
>     - add mechanics that give bonuses during slow parts of combat. Would class with many class' incentives to be aggressive
> - If it's an animations thing: better animations that highlight impact and look visually different for the different kinds of move
> - If it's a variety thing: Tweak numbers so stun locks, knockback, etc have more variety. Add more interesting and obvious secondary effects

## Where the ability layer meets it (the lead's first read)

Not a conclusion -- the root cause is untested, and the owner named a test for
each. What 0042's picks already do against each cause, if it turns out to be
that one:

- **Space doesn't matter.** Most picks make places: Ringstones, Penumbra, the
  Spreading Sickness, Lists, Firestorm and Falling Heaven's landing shadows all
  put ground on the field that you must leave or must not enter. Sideways
  movement and the jump get a reason (the Reaching Dark's hands are cleared by
  a jump; the Great Reap's blade by a jump).
- **Cadence.** Every ability is on a cooldown that starts running at the fight's
  start, so a fight has a before and an after: the moment one is spent is a
  window, and the wait for it is the slow part.
- **Kirby.** A one-press big move with no timing test is the Kirby answer:
  something effective that does not need precise execution.
- **Animations and variety.** Abilities are big by rule, so they at least are
  not "the same move with a bigger number" -- but that does nothing for the
  clicks themselves.
- **Not deep / speed.** Abilities do not touch these. The bot comparison and the
  slowed game are the owner's own tests, and come before any answer.

The references gathered for 0042 (Witch Time rewarding the dodge, domains that
own ground, the meteor's warning shadow) mostly answer *space* and *cadence*.
