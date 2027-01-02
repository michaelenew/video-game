# Components: creature (part c, design-document sweep)

Entries of kind `creature` that a design document describes and no other entry had; format in [the catalogue](README.md).

### strider
- is: A level-sized walker that is the level's clock, landmark and only moving ground, with everything a function of the frame. Could make a living landscape.
- aka: the Strider, level-sized walker, moving ground, decision 0107
- kind: creature
- state: PROPOSED; only a comment in code mentions its head height
- lives: [strider page](../../world/creatures/strider.md); [decision 0107](../../world/decisions/0107_the_strider.md); `crates/sim/src/underfall/layout.rs`
- needs: drifts (design: the strider is to be a function of the frame number, moving ground like a drift; docs/world/decisions/0107_the_strider.md)
- try: (nothing yet)
