# Round 14: the climb by skill, before and after the bot's water and landing mends

**Method.** As round 13's (`examples/skill_course.rs`): Novice, bred creatures off, from the apron, `climb course 15s`
over and over, 10 seeds, 8 game minutes. The level is Underfall's head 642ff15f. *Before* is the bot at 10a19864,
*after* at 8418372f, both read with the same mended tool (below).

| Skill | | Lookout (y 22.5) | Median s to it | Lid (y 188.5) | Highest, median (range) m | Died |
| --- | --- | --- | --- | --- | --- | --- |
| 100 | before | 10 of 10 | 15 | 0 of 10 | 62 (62-62) | 0 |
| 100 | after | 10 of 10 | 16 | 10 of 10, 96 s | 193 (193-193) | 0 |
| 75 | before | 8 of 10 | 37 | 0 of 10 | 26 (20-42) | 2 |
| 75 | after | 10 of 10 | 47 | 0 of 10 | 66 (26-166) | 7 |
| 50 | before | 0 of 10 | - | 0 of 10 | 16 (2-22) | 0 |
| 50 | after | 3 of 10 | 102 | 0 of 10 | 18 (13-36) | 7 |

**What to read in it.** Before, 8 of 10 runs at 75 and 2 of 10 at 50 ended with the bot standing still ("no way on"),
and skill 100 was let go of in mid-jump; none of that was the course. After, no run ends so: a run ends at the lid, on
the clock, or dead of its falls (4 to 41 falls a run, 20 to 30 usual). A clumsy hand still never reaches the lid.
Skill 100 presses the same buttons whatever the seed, so its ten runs are one run.
The tool's hands are guesses at a clumsy player, not measured from one.

**A mistake in every earlier table made with this tool.** A death on the Underfall is a waking at the start, y 45,
which is over the lookout's line. The tool scored such a run "reached the lookout", highest 45 or 48. So the lookout
figures at 75 and 50 in rounds 12 and 13 (`round12/skill.md`, `round13-underfall/skill.md`) may be too high, and any
highest of 45 or 48 there is suspect. Lid figures and skill 100 are not touched. A run now ends "died".
