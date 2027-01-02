# Components: creature (part c, design-document sweep)

Entries of kind `creature` that a design document describes and no other entry had; format in [the catalogue](README.md).

### strider
- is: the level-sized walker: one animal that is the level's clock, its landmark and its only moving ground; everything about it (where it is, which foot is up, how far its neck reaches) a function of the frame number, nothing saved; body and life only, no fight, no ride
- aka: the Strider, level-sized walker, moving ground, decision 0107
- kind: creature
- state: PROPOSED (page: "final page, body and life only", names placeholders; no species folder; the only trace in code is a comment in `underfall/layout.rs` about its head height)
- lives: [strider page](../../world/creatures/strider.md); [decision 0107](../../world/decisions/0107_the_strider.md); `crates/sim/src/underfall/layout.rs`
- needs: drifts (design: the strider is to be a function of the frame number, moving ground like a drift; docs/world/decisions/0107_the_strider.md)
- used by: (nothing)
- try: (nothing yet)
