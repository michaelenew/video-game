> Superseded 2027-01-02: the class is now earned at the Harrowgate camp with the first plate (`docs/context/first-hour.md`); nothing is chosen at the summit.

# HISTORY (2026-12-28; superseded 2027-01-02, no choice at the summit now): the class choice at the top of the climb

Branch `claude/world-systems-camp` (the paused `claude/world-systems-choice`, merged onto `sim::advance`).

**Worked then (no longer: the summit's hunters are pictures, the class is earned at Harrowgate's camp hunters, `sim::harrow::camp`, `Where::Camp`).** Out of the climb the view is the player's: the relief captain does not hail until the recruit has been
in the open on the summit `camp::BREATH` (180) frames, or is within `camp::PAST` (10 m) of him, whichever comes first.
Then his lines; then five hunters in a half circle round a fire, each in a class's body with its own things, each with
one plain line of what the class does; `X` before a hunter asks, `X` again takes the class; walking away cancels;
only before that class's hunter. It goes through `World::advance_class` (`Where::Hunter`), the only class change by
progression. Not saved between sessions (`records.rs` holds none). Tests: `tests/underfall_camp.rs`,
`tests/advance.rs`. The film: `cargo test -p sim --test underfall_camp -- --ignored film_the_leaving` writes the path
(`FILM_OUT`, `FILM_CLASS`), `SHOT_PATH` plays it, `SHOT_NOVICE=X@n,X@m` presses the key.

**The film** (sheets every half second, from the fighter's own camera): `choice_film_1_view.jpg` (the climb-out and
the view, no one speaks for the first five seconds), `choice_film_2_captain.jpg` (his lines), `choice_film_champion.jpg`,
`choice_film_reaver.jpg`, `choice_film_three_more.jpg` (each hunter, `X`, `X`, the new class and the captain's word).

**Faults seen.** The Recruit and the Champion hunter share a body and the blue (the Recruit's own look is its own commit).
Each hunter is now 1.5 m beside the mark you hear them from (`Hunter::body`): before that the recruit stood exactly in
front of the hunter and hid them, even at the line's own 2.2 m. A boulder on the way up from the climb-out fills the left
of the view while the captain speaks. After the choice the captain's flare and the class's own ring play on the spot.
No hunter holds a thing that tells the class beyond what the branch drew (sword, orbiting stones, blood, light/dark).
Not seen: the choice at night or from the other side of the fire.
