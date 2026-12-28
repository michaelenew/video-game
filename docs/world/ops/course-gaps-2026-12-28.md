# Where the beginner falls into a pit on the courses (2026-12-28)

Method: `tell why <slug> --skill beginner` was run for all 32 course slugs on the working line
(`origin/claude/world-rig`, `323d4ec72`), and `tell verbs <class>` read for the jump figures. Course numbers
are the order within a class in `crates/sim/src/targetcourses.rs`. Only four courses make the beginner fall
into a pit: crossing, span, zip and chain_jump. The other 28 give either "did not fail" or a timeout
(no fall at all); none of the first four courses of any class has a fall. Every course whose gap needs a
verb beyond a plain jump says so in its own hint or line.

| Class | Slug (number) | Kind | Widest gap fallen at | Plain jump | What on the sheet covers it | Does the course's own design say it needs that movement? |
| --- | --- | --- | --- | --- | --- | --- |
| Champion | `crossing` (6) | Challenge (a hard course after the fifth, `trial`); not basic | 11.7 m ledge, 361 falls | 6.3 m | "Spear, spear, then the third attack held (Heaven-piercer)", 26 m; the Rush then pole vault is also 26 m but is an ability | Yes. Line: "Jump onto the low top, then spear jump across the gap"; section hint "Spear jump" (Space, right click, W); falling sends her back |
| Dual mage | `span` (5) | The fifth (challenge) course; not basic | 12.1 m ledge (12 m walked off) | 8.7 m | "Jump then dark auto", 15.6 m; the chain ride ("Chain held then jump out of it" 11.3 m) is what the hint teaches | Yes. Hint "Jump, then ride the chain" (Space, hold middle); line "Ride the chain across the gap" |
| Blood mage | `zip` (6) | Challenge (a mechanic course after the fifth, `climb`); not basic | 11.7 to 12.1 m ledge (11.7 m on 5 m up top), 97 falls | 6.4 m | Nothing on the sheet covers it as a flat figure; the sheet's "Cast then dash to the scythe" is 5.5 m flat (climbs 0.8 m), so the sheet's number does not show what the course asks | Yes. Line: "Hold the right button to cast the scythe at the far top, tap the left button to zip to it"; hint "Cast the scythe, then tap the left button to zip" |
| Dual mage | `chain_jump` (6) | Challenge (mechanic course after the fifth, `span`); not basic | No ledge: the post hangs about 27 m out and 7 m up, "no floor within 24 m", 376 falls (walks or jumps off the top toward it) | 8.7 m | "Chain held then jump out of it", 11.3 m flat, is the nearest sheet entry; the course asks for a ride, then the jump in the last frames of it | Yes. Line: "Ride the chain, jump as you arrive, then strike the post in the air"; hint (hold middle, then Space in its window) |

Notes. Shortfalls reported by `tell why`: crossing and zip at 11.7 to 12.1 m against 6.3 to 6.4 m; for zip it
says "nothing on the sheet covers" the gap, which is a gap in the sheet rather than in the course. Other
courses that fail for the beginner do so by time only (sword, reave, trial, gauntlet, ride, climb, tower,
dash_jump, finisher, structure and a few others run out of time with targets left); those are not pits.

In plain words: no gap the beginner falls at is in a basic course (the first four of any class), so the
owner's rule that basic courses should not need class movement is not broken by any fall. All four gaps are
in the later mechanic or challenge courses (crossing, span, zip, chain_jump), which each name the movement
they need in their own line and hint, as the owner intended for them.
