# Components: creature (part d, the Underfall's threats)

Entries of kind `creature` that the first-hour threat work asks for; format in [the catalogue](README.md).

### pod-guardian
- is: A hard but beatable monster at the tree root and its seed pods, beatable or skippable with a few dodges. Could make the climb's first reward contested.
- aka: the tree-root guardian, the pod guardian, a tough monster at the pods
- kind: creature
- state: OWED; no creature kind exists yet
- lives: [owner's words](../intent/first-hour-length.md); [Underfall](../places/underfall.md); [crossing fights](../places/underfall-exchange.md)
- needs: bred-creatures, underfall-tree-root, glide-pods, bred-moves-and-brain, knockdown-recovery
- try: none yet; `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay` shows the neighbouring den guard

### near-unbeatable-monsters
- is: One or two big slow monsters no player would beat that give up the chase easily, so a player can run and return. Could give the world threatening landmarks.
- aka: the big slow ones, insurmountable fights, run and come back later, the dark souls approach, near-unbeatable
- kind: creature
- state: OWED; the truly unbeatable one now is the pass breaker
- lives: [owner's words](../intent/first-hour-length.md); [design intent](../../design/intent.md)
- needs: hit-resolution (design: damage is never denied: a dagger does as much to the pass breaker as to a lizard, the danger is what comes back; docs/context/intent/first-hour-length.md (answers to the proposed beats, 2027-01-02))
- try: none yet

### finned-water-beast-body
- is: The drawn body of the water beast: a skinned finned animal, not the virus look. Could make the crossing's threat visible.
- aka: the finned body, fins not the virus look, the lake beast's skin, kind 15's body
- kind: creature
- state: OWED before the beast is shown again; the simulation beast is ON BRANCH claude/underfall-threat
- lives: [owner's words](../intent/first-hour-length.md); [the water beast](../intent/components.md#the-water-beast-the-same-message); on the branch only: `docs/context/places/underfall-beast.md` (the seventh picture set)
- needs: creature-skins, creature-generator, water-beast
- try: none yet
