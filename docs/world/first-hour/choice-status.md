# The class choice at the top of the climb (2026-12-28): built on the advancement table

Branch `claude/world-systems-camp` (the paused `claude/world-systems-choice`, merged onto `sim::advance`).

**Works.** Out of the climb the view is the player's: the relief captain does not hail until the recruit has been
in the open on the summit `camp::BREATH` (180) frames, or is within `camp::PAST` (10 m) of him, whichever comes first.
Then his lines; then five hunters in a half circle round a fire, each in a class's body with its own things, each with
one plain line of what the class does; `X` before a hunter asks, `X` again takes the class; walking away cancels;
only before that class's hunter. It goes through `World::advance_class` (`Where::Hunter`), the only class change by
progression. Not saved between sessions (`records.rs` holds none). Tests: `tests/underfall_camp.rs`,
`tests/advance.rs`. The film: `cargo test -p sim --test underfall_camp -- --ignored film_the_choice` writes the path
(`FILM_OUT`, `FILM_CLASS`), `SHOT_PATH` plays it, `SHOT_NOVICE=X@n,X@m` presses the key.

**Faults seen in the film** (the picture of the six): see the report of 2026-12-28 in the coordinator's log.
