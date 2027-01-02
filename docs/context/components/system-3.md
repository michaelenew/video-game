# Components: system (part 3)

Entries of kind `system`, continued from [system.md](system.md); format in [the catalogue](README.md).

### class-advance-table
- is: the one table a class changes by: a seat goes from one class to another only if a row of `ADVANCES` says so (this class, to that one, here), and `World::advance_class` is the only thing that does it; `World::becoming`/`became` say how far along the change is.
- aka: class advancement (the rule), advance_class, becoming, became, the notch (the mark the change leaves), the hand-over's effect
- kind: system
- state: BUILT; the Recruit earns a class by handing the plate to a camp hunter (step A, on the line); not verified against every row.
- lives: `crates/sim/src/advance.rs`; `crates/sim/tests/advance.rs`; [plan](../../world/first-hour/class-advancement.md); [0039 class advancement](../../design/exploration/0039_class_advancement.md)
- needs: world-snapshot
- used by: class-advancement, advancement-flash, first-hunt, recruit-first-job (design: advancement gives the class its core actions; docs/context/intent/first-job.md)
- try: `start recruit_hunter champion` in `play`, then `take`; `./scripts/test-all.py -p sim --only advance`
