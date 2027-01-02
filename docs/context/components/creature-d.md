# Components: creature (part d, the Underfall's threats)

Entries of kind `creature` that the first-hour threat work asks for; format in [the catalogue](README.md).

### pod-guardian
- is: a hard but beatable monster at the tree root and its seed pods, beatable or circumventable with a few well-timed dodges, so the climb's first reward is contested and skipping the root still meets a challenge
- aka: the tree-root guardian, the pod guardian, a tough monster at the pods
- kind: creature
- state: OWED (owner 2027-01-02: "reasonably beatable, or circumventable with a few well timed dodges. It should be hard but not an impossible fight"); no kind exists and no commit on `claude/underfall-threat` names it; the den guard is a crossing fight, not this
- lives: [owner's words](../intent/first-hour-length.md); [Underfall](../places/underfall.md); [crossing fights](../places/underfall-exchange.md)
- needs: bred-creatures, underfall-tree-root, glide-pods, bred-moves-and-brain, knockdown-recovery
- try: none yet; `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay` shows the neighbouring den guard

### near-unbeatable-monsters
- is: one or two big, slow monsters a player would not reasonably beat that give up the chase easily, so a player can run and come back later; damage is never denied (no turned hit), the danger is what comes back, and there is a reason to approach them at all
- aka: the big slow ones, insurmountable fights, run and come back later, the dark souls approach, near-unbeatable
- kind: creature
- state: OWED (owner 2027-01-02: "one or two more that are hard enough you wouldn't reasonably beat them ... big, slow, and give up the chase easy enough you can escape them"); no big slow kind exists; the truly unbeatable one is the pass breaker (pass-breaker-monster)
- lives: [owner's words](../intent/first-hour-length.md); [design intent](../../design/intent.md)
- needs: bred-creatures (design: the big slow kind is to be bred, moved and perceived by this, damage never denied, owner 2027-01-02; docs/context/intent/first-hour-length.md), creature-generator (design: the big slow kind is to be bred, moved and perceived by this, damage never denied, owner 2027-01-02; docs/context/intent/first-hour-length.md), bred-moves-and-brain (design: the big slow kind is to be bred, moved and perceived by this, damage never denied, owner 2027-01-02; docs/context/intent/first-hour-length.md), perception-filter (design: the big slow kind is to be bred, moved and perceived by this, damage never denied, owner 2027-01-02; docs/context/intent/first-hour-length.md), hit-resolution (design: the big slow kind is to be bred, moved and perceived by this, damage never denied, owner 2027-01-02; docs/context/intent/first-hour-length.md)
- try: none yet

### finned-water-beast-body
- is: the drawn body of the Underfall's water beast: a skinned animal with fins, not the virus look; kind 15 has no baked skin and draws as boxes ("a periscope on a spider")
- aka: the finned body, fins not the virus look, the lake beast's skin, kind 15's body
- kind: creature
- state: OWED before the beast is shown again (owner 2027-01-02: animals are judged only with full skin); the simulation beast is ON BRANCH `claude/underfall-threat` (5.5 m, kind 15)
- lives: [owner's words](../intent/first-hour-length.md); [the water beast](../intent/components.md#the-water-beast-the-same-message); on the branch only: `docs/context/places/underfall-beast.md` (the seventh picture set)
- needs: creature-skins, creature-generator, water-beast
- try: none yet
