# Components: system (part 3)

Entries of kind `system`, continued from [system.md](system.md); format in [the catalogue](README.md).

### class-advance-table
- is: the one table a class changes by: a seat goes from one class to another only if a row of `ADVANCES` says so (this class, to that one, here), and `World::advance_class` is the only thing that does it; `World::becoming`/`became` say how far along the change is.
- aka: class advancement (the rule), advance_class, becoming, became, the notch (the mark the change leaves), the hand-over's effect
- kind: system
- state: BUILT (last touched 2027-01-02); five rows, one `Where::Camp`: the Recruit must be at that class's own hunter of the five at Harrowgate's camp holding the first hunt's plate (`FirstHunt::HarrowPlate`), and handing it over is the choice and the notch.
- lives: `crates/sim/src/advance.rs`; `crates/sim/tests/advance.rs`; [plan](../../world/first-hour/class-advancement.md); [0039 class advancement](../../design/exploration/0039_class_advancement.md)
- needs: world-snapshot
- used by: class-advancement, advancement-flash, first-hunt, recruit-first-job (conceptual: an aim of the stream, not a code use)
- try: `start recruit_hunter champion` in `play`, then `take`; `./scripts/test-all.py -p sim --only advance`
