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
