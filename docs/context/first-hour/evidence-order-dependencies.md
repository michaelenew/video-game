# What the evidence tools assume about the class choice (2027-01-02)

Owner: "Recruit alone" (the first hunt is fought by the Recruit and earns the class; the class choice moves to after the hunt). Everything below assumes **the class is taken at the summit, before Harrowgate**, and must change with the order. Scope: the tools on `claude/first-hour-evidence` and the line.

| Tool | Assumption | What changes |
| --- | --- | --- |
| `play` scenario `underfall novice` (`crates/play/src/loot_c.rs` `take_class`, `camp.rs`) | the summit hunters offer classes; `take` twice becomes the class and travels to Harrowgate | the summit offer goes away or becomes something else; the walk ends at the top, or the tester travels to a camp as a Recruit |
| `play` scenarios `harrowgate <class>` and `harrowgate_hunt <class>` (`hunt::bred::harrowgate(class)`) | arrive **graduated**: class, kit `Carry::GRADUATED`, morph | need a Recruit version: "the Recruit at the hunter" (the placed start the coordinator asked for), with the Recruit's bare kit and the wreck loot decided by the Camp lead; the class is taken after the plate/notch |
| `tell journey <class>`, `tell first-hour` (`journey.rs`, `first_hour.rs`) | the pilot chooses at the summit ("I confirm the offer and become the Champion"), lessons at the teacher, then the hunt with the class kit | the pilot must fight the hunt as the Recruit, then take the class; its script, its `--skip-lesson` and the LEDGER block's `summit` stretch |
| `rig/walk-ledger.py` and the LEDGER block in `tell journey` | `summit` ends at the text "You travel with the hunters to Harrowgate"; `camp` starts after it; the quarry's sight (`b65`) ends `camp`; the plate ends `hunt` | the event that ends `summit` (the class taken) moves to after the notch; stretches need renaming and reordering (the class becomes the last beat); the script reads the marker text, so it must be told the new one |
| The camp-start walks, screen-only walks, and `--screen` launch | tested classes (champion, shadowreaver, elementalist) | fewer class-specific results: the hunt is the Recruit's one kit; the class comparison moves to after the advancement |
| Pose sentences for kind 65 and the crossing kinds (`pose.rs`) | none: they read the creature's body, not the fighter's class | unchanged |
| `tell exchange` | none on class, but it reads the fighter's kit for armour | unchanged; a Recruit has no armour to turn a blow |
| Blind walk prompts | `start <scenario> <class>` | a scenario with no class word for the Recruit (e.g. `start underfall novice`) is already the sealed form |

**Owed when the order lands:** a placed start `hunt_recruit` (the Recruit at the roadside hunter, bare kit, no class), the journey pilot's new script, the ledger's new stretch order, and a re-baseline of the blind walks (`start underfall novice`) through the new beat.

## Agreed with the Camp and advancement lead (2027-01-02; design in progress, not shipped)
- **New order:** summit, camp (yard, shelf), hunt, plate, **class choice** (walk to one of the five hunters in camp, then the flash), notch. The Recruit travels to Harrowgate as a Recruit, so the text "You travel with the hunters to Harrowgate" stops existing.
- **The class-taken marker:** the first frame of the new `World::becoming(seat)` state (accessor name confirmed when step D lands); the journey log will print "I become the <Class>" at that frame, and the ledger is keyed on it. The notch stays the existing proof event.
- **Loot:** the Recruit keeps the wreck loot into the hunt and drops it at the advance (`Carry::GRADUATED`).
- **Placed starts:** "the Recruit at camp" and "the Recruit at the hunter" (with the plate, the choice open); the lead names the scenarios when step A lands; the current `harrowgate <class>` starts keep working (graduated).
- **Who edits what:** the Evidence lead edits `tell/journey.rs`, the rig and the ledger; the Camp lead gives the events and starts in sim/game with a one-line note at each commit.
- **Step D, sim half (branch `claude/camp-advancement`, commit 7ba3775, not on the line yet):** `World::becoming(seat) -> Option<(elapsed, length)>` in frames, `None` unless the flash runs; `World::became(seat) -> Option<Class>`, true only on the frame the advance happens. The ledger keys on `became`; `journey.rs` prints "I become the <Class>" at that frame. The drawn flash and sound need the game build. **Waiting on:** step A's scenario names for the Recruit starts; then the pilot's new script, the ledger's reordered stretches and the re-baseline.

## Also coming from the Fights lead (85e25c6 on `claude/first-hour-fights`, 2027-01-02; owner: "No breaking weapons, ever")
`Carry::landed_blow()` returns nothing, `Carry::left()` became `armour_left()` (`Option<i32>`), `Broke` has only `Armour`, `Note::Cracked` is gone. My tools that read them (`play` gear, `loot_c.rs`, `tell screentext`'s `camp_note` finding, `exchange`'s armour reading) must follow when it reaches the line; `camp_note`'s "Your weapon is cracked" line, found dead in the first review, goes away with the feature. Two earlier tester findings (mauls breaking with no warning) are now moot.
