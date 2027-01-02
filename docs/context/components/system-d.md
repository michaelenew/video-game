# Components: system (part d, camp courses, the Underfall's loops, land ships)

Entries of kind `system` for work owed or on a branch; format in [the catalogue](README.md).

### camp-trainees
- is: five hunters (pictures only, not fighters or solids) who cycle the Span by a pure function of the frame number, each crossing in its own class's way, and respond to a Recruit on D1 within 3 m of the lip by turning and beckoning; no text, no sound but footfalls
- aka: trainees, hunters doing the shelf course, veterans at their crafts, the response, `harrow::span::TRAINEES`
- kind: system
- state: OWED (plan section 4 of the camp shelf plan; the owner 2027-01-02: "I like the idea of other hunters ... doing the shelf course")
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (section 4); [owner's words](../intent/first-hour-length.md)
- needs: the-span, harrowgate-camp, drifts, camp-drawn
- try: none yet; planned `./scripts/test-all.py -p sim --only harrow_span`

### recruit-course-first-cuts
- is: the Recruit's first target course (walk and the stroke): five targets, a turn each way, one on the 1.5 m top; medal and time the only reward
- aka: `first_cuts`, the Recruit courses, the first cuts course
- kind: system
- state: OWED (proposed in the camp shelf plan; the Recruit has no course today, so the teacher offers nothing)
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (the courses section); rows to go in `crates/sim/src/targetcourses.rs`
- needs: class-courses (design: one of the class courses; docs/context/first-hour/courses.md), challenge-course-tables, kit-recruit (design: sized to the Recruit kit; docs/design/plans/camp-shelf.md)
- try: none yet

### recruit-course-up
- is: the Recruit's course that ends at the foot of the Span: a line north across the yard over the 1.2 m fence (one jump) to the stair, its last target on the second stair's top, so the fence and the trainees' path are the only invitation
- aka: `up`, the Recruit courses, the course that ends at the Span's start
- kind: system
- state: BUILT 2027-01-02 (five targets, 10.6 s the hunter's bare run; `first_cuts` is the first, the same Next and Previous words pick between them, no menu)
- lives: `crates/sim/src/targetcourses.rs` (`up`, `UP_SPEAR`, `UP_BARE`, `UP_MAUL`, `recruit_cuts`); `crates/sim/tests/recruit_up.rs`; `crates/hunt/src/course.rs` (`Runner::first_cuts` plays both); [camp shelf plan](../../design/plans/camp-shelf.md) (the courses section)
- needs: class-courses (design: one of the class courses; docs/context/first-hour/courses.md), challenge-course-tables, kit-recruit (design: sized to the Recruit kit; docs/design/plans/camp-shelf.md), the-span (design: ends at the foot of the Span; docs/design/plans/camp-shelf.md)
- try: `./scripts/test-all.py -p sim --only recruit_up,teacher_course`; `./scripts/test-all.py -p hunt --only courses,hints`

### pit-clock
- is: the pass breaker's schedule as the Underfall's clock: three passes under the pit floor (at 75, 135 and 194 s of the Recruit's time), each nearer, then the hunt; a function of frames since the Recruit woke, so nothing in the snapshot; if left behind it rests and returns every `RETURN` frames
- aka: the pit clock, the passes, `underfall/clock.rs`, PASSES, the race against the clock
- kind: system
- state: ON BRANCH `claude/underfall-threat` (`crates/sim/src/underfall/clock.rs`; simulation built; huge midsection drawn as a dark ridge, not a living back; unmerged)
- lives: branch `claude/underfall-threat`: `crates/sim/src/underfall/clock.rs`; [branches](../branches.md); [owner's words](../intent/first-hour-length.md)
- needs: pass-breaker-monster, heave-plates, bred-creatures, underfall-pit-roof
- try: on the branch `cargo test --release -p sim --test underfall_pass_breaker` (not run here)

### lake-beast-loop
- is: the closed loop of the lake's deep water (28 waypoints, about 936 m, 312 s a lap at 3 m/s, plus 14 chords) the water beast wanders as a function of the frame, with the shortest-water-way route to a swimmer; it strikes only swimmers and never rests while a fighter is on its lake
- aka: the lake beast's loop, `breed::beast::LOOP`, `beast::CHORDS`, the wander, kind 15 route
- kind: system
- state: ON BRANCH `claude/underfall-threat` (simulation only: no sound, no art, not yet seen in the game; unmerged)
- lives: branch `claude/underfall-threat`: `docs/context/places/underfall-beast.md`; [branches](../branches.md); [owner's words](../intent/first-hour-length.md)
- needs: bred-creatures, bred-record-and-body-rule, underfall-lake-crossing
- try: on the branch `cargo test --release -p sim --test underfall_beast` (not run here)

### land-ships
- is: the expedition's vessels: bigger, metal-reinforced, worked by hand (raising sails, docking, a flurry of activity), much more substantial than the opening's cart; hovering by default and a land-bound skid is the owner's open question
- aka: land ships, whaling expedition vessels, the caravan's ships, hovering ships
- kind: system
- state: OWED (owner 2027-01-02: "probably an eventual thing"; not built; queued with the arrival's terrain)
- lives: [roadmap section 3](../roadmap.md); [focus week](../intent/focus-week.md); [camp plan section 8](../../design/plans/camp-before-the-hunt.md)
- needs: harpoon-cart
- try: none
