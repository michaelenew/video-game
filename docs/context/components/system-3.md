# Components: system (part 3)

Entries of kind `system`, continued from [system.md](system.md); format in [the catalogue](README.md).

### class-advance-table
- is: The one table that says which class a seat can become and when, with a single entry point that performs the change. Could drive any class progression or unlock.
- aka: class advancement (the rule), advance_class, becoming, became, the notch (the mark the change leaves), the hand-over's effect
- kind: system
- state: BUILT; not verified against every row
- lives: `crates/sim/src/advance.rs`; `crates/sim/tests/advance.rs`; [plan](../../world/first-hour/class-advancement.md); [0039 class advancement](../../design/exploration/0039_class_advancement.md)
- via: sim::advance
- needs: world-snapshot, harrowgate, bred-creatures, move-tables, novice-recruit-kit
- try: `start recruit_hunter champion` in `play`, then `take`; `./scripts/test-all.py -p sim --only advance`
