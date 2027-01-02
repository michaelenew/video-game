# Components: system (part d, camp courses, the Underfall's loops, land ships)

Entries of kind `system` for work owed or on a branch; format in [the catalogue](README.md).

### camp-trainees
- is: Five hunters who cycle across the camp's Span, each crossing in their own class's way, and beckon a Recruit who stands near the lip. Could teach movement by example and make the camp feel alive.
- aka: trainees, hunters doing the shelf course, veterans at their crafts, the response, `harrow::span::TRAINEES`
- kind: system
- state: OWED; planned in the camp shelf plan, owner likes the idea
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (section 4); [owner's words](../intent/first-hour-length.md)
- needs: the-span, harrowgate-camp, drifts, camp-drawn
- try: none yet; planned `./scripts/test-all.py -p sim --only harrow_span`

### recruit-course-first-cuts
- is: The Recruit's first target course: five targets, a turn each way and one on a raised top, with medal and time the only reward. Could teach the basic stroke.
- aka: `first_cuts`, the Recruit courses, the first cuts course
- kind: system
- state: OWED; proposed in the camp shelf plan, the Recruit has no course today
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (the courses section); rows to go in `crates/sim/src/targetcourses.rs`
- needs: class-courses (design: one of the class courses; docs/context/first-hour/courses.md), challenge-course-tables, kit-recruit (design: sized to the Recruit kit; docs/design/plans/camp-shelf.md)
- try: none yet

### recruit-course-up
- is: The Recruit's course ending at the foot of the Span: across the yard and over a fence to the stair, with the last target on the second stair. Could teach jumping and climbing on the way out.
- aka: `up`, the Recruit courses, the course that ends at the Span's start
- kind: system
- state: OWED; proposed in the camp shelf plan
- lives: [camp shelf plan](../../design/plans/camp-shelf.md) (the courses section); rows to go in `crates/sim/src/targetcourses.rs`
- needs: class-courses (design: one of the class courses; docs/context/first-hour/courses.md), challenge-course-tables, kit-recruit (design: sized to the Recruit kit; docs/design/plans/camp-shelf.md), the-span (design: ends at the foot of the Span; docs/design/plans/camp-shelf.md)
- try: none yet

### pit-clock
- is: The pass breaker's schedule for the Underfall: three passes under the pit floor, each nearer, then the hunt, timed from when the Recruit wakes. Could build dread across the first hour.
- aka: the pit clock, the passes, `underfall/clock.rs`, PASSES, the race against the clock
- kind: system
- state: ON BRANCH claude/underfall-threat; simulation built, unmerged
- lives: branch `claude/underfall-threat`: `crates/sim/src/underfall/clock.rs`; [branches](../branches.md); [owner's words](../intent/first-hour-length.md)
- needs: pass-breaker-monster, heave-plates, bred-creatures, underfall-pit-roof
- try: on the branch `cargo test --release -p sim --test underfall_pass_breaker` (not run here)

### lake-beast-loop
- is: A water beast that patrols a closed loop of the lake's deep water and strikes only swimmers, never resting while a fighter is on its lake. Could make swimming a risk.
- aka: the lake beast's loop, `breed::beast::LOOP`, `beast::CHORDS`, the wander, kind 15 route
- kind: system
- state: ON BRANCH claude/underfall-threat; simulation only, unmerged
- lives: branch `claude/underfall-threat`: `docs/context/places/underfall-beast.md`; [branches](../branches.md); [owner's words](../intent/first-hour-length.md)
- needs: bred-creatures, bred-record-and-body-rule, underfall-lake-crossing
- try: on the branch `cargo test --release -p sim --test underfall_beast` (not run here)

### land-ships
- is: The expedition's vessels: larger, metal-reinforced and worked by hand, far more substantial than the opening's cart. Whether they hover or skid is the owner's open question.
- aka: land ships, whaling expedition vessels, the caravan's ships, hovering ships
- kind: system
- state: OWED; not built, an eventual thing queued with the arrival's terrain
- lives: [roadmap section 3](../roadmap.md); [focus week](../intent/focus-week.md); [camp plan section 8](../../design/plans/camp-before-the-hunt.md)
- needs: harpoon-cart
- try: none
