# Morph cut M: hunger is fighting time

`MorphBlood` (blows) became `MorphFight` (60): **seconds of fighting creatures
per meal**. A second (`frame / 60`) counts once if any creature lost health in
it while something of the fighter's own was at work: a blow of hers (as before),
or anything she owns in the world (`play::morph::owns`: an effect such as a
fire pillar, a bolt, a gust, a debris shard, a patch of her ground, or a bleed
she opened, `bled_by == 0`). Blows were unfair by class: a caster's Cataclysm,
pillar burn and bolts read as a handful of blows for a minute of fighting.

What is not seen: the sim keeps no "damage by seat" on a creature's health, so
the observation is a health drop on a creature coincident with owned things in
play. A creature hurt by another creature (or a floor hazard) in a second where
she has a bolt or effect still alive counts too. `morph` now prints
`N s fought` beside `blows struck`. Measure: `cargo run --release -p play
--example meals [frames] [class]` (`MEALS_KIT=1`, `MEALS_PREY=brackenmaw`).
