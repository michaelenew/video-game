# Systems E

Small systems added while making the first-hour features into trees of parts.

### camp-teacher
- is: The training captain at the yard's open mouth: stand within 2 m and press X to be offered the class's timed course, with its board beside. Could offer any lesson to a newcomer.
- aka: the teacher, the training captain, the teacher's marked spot, the board, the lesson, `targets::has_lesson`
- kind: system
- state: BUILT; offers lessons only to classes with courses; the Recruit's `first_cuts` is built (2027-01-02, claude/camp-advancement)
- lives: `crates/sim/tests/teacher_course.rs`; `crates/sim/src/targets.rs`; [courses](../first-hour/courses.md); [camp plan](../../design/plans/camp-before-the-hunt.md)
