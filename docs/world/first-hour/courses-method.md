# How a challenge course is built and tuned

Systems, 2026-12-26, for the owner's words at the end of [direction.md](direction.md). The form of a course is in [plan.md](plan.md); this page is how one is
judged. **The bars below are proposals, for the owner to change after playing the Champion's four.**

## The rule

**A course teaches one interesting thing in the kit, and names it.** Whatever sends you back is what goes wrong when you do not do that thing. If a course can be
finished comfortably without it, the course is wrong, however pleasant it is.

## Sections, and going back

A course is one or more **sections**, each with a checkpoint where it begins. Fail a section and you stand on its checkpoint again, that section's targets whole,
your class as fresh as at the start. **The clock runs on**: a failure costs you time, never the run. Restart (one key) is always the whole course.

| What fails a section | Written in the table as | Good for teaching |
| --- | --- | --- |
| **Too slow** | the section must be done within so many frames of its first blow | combinations, the beat |
| **A gate shuts** | a door that closes so many frames after something | dashes, movement moves |
| **A fall** | off the lane, or below a height | moves that carry you |
| **The wrong one** | a target that must not be struck | aim, narrow moves against wide ones |
| **Out of order** | the marks of the section taken in another order | which move goes into which |

A mending target is the mild form of the first: it alone becomes whole again, and nobody goes back.

**You must see why.** Going back takes one frame. The thing that did it flashes, and one short line says it for a second: "too slow", "not that one". The same line never
blames: it names what to do.

## What the Champion's four teach

| Course | The interesting thing | What sends you back |
| --- | --- | --- |
| Sword | **the beat**: a press in the gold stretch makes a true link, stronger and quicker | a row that shuts unless each cut follows on the beat |
| Hammer | **the held slam** takes a crowd at once | a cluster that must fall to one blow |
| Spear | **reach, and the leap**: thread a line, then go up with it | a wrong one standing beside the line, where a wide swing would catch it |
| Together | **any weapon at any place in the string** | one target, three marks, too slow if you stop between |

## The report

One command, a row a course: `cargo run --release -p hunt --bin targets`.

| Column | Who runs | What it is for |
| --- | --- | --- |
| **Clean** | the good player, no mistakes | the hunter's time |
| **Shaky**, at three strengths | the same player with its hands made to jitter: late and early presses, aim off, now and then the wrong button | how many finish, tries a section, spread of times. This sets the leniency: how long a window, a gate, a mend |
| **Wrong way** | players that refuse the lesson: only the other clicks; mashing; the right clicks off the beat | must fail, or be far slower |
| **Hardest section** | from the shaky runs | where to look first |

**The bars.** (1) At the beginner's jitter every section falls within three tries, on the middle run, and the whole course within 90 seconds. (2) The good player never fails.
(3) The wrong way fails, or takes more than twice the hunter's time. (4) No section takes more than half of all the failures, unless it is the one that teaches.
A test holds all four for every course, so a change to a class that breaks a course is noticed.

**Medals** come from the same runs, never by hand: **gold** a tenth over the clean time; **silver** the middle time of the lightly shaky player; **bronze** the middle time of the
beginner. Finishing at all counts as done.

## Making one, in order

1. Name the thing. If you cannot say in one line why it is interesting, stop.
2. Lay the targets where doing it is the pleasant way through.
3. Choose what fails, so that not doing it is what sends you back.
4. Run the report. First the wrong way: if it passes, go back to 3. Then the shaky player: widen the windows until bar 1 holds.
5. Look at it from the player's camera, and film it.
6. A person plays it.

## Where the bots stop being a fair judge

They know what the marks mean, where every target is, and what to do. So they can say whether a course is **possible, lenient enough, and about the right thing**. They cannot say
whether a person **understands** it in two seconds, whether going back feels fair or insulting, whether the camera helps, or whether anybody wants another go. For the first twenty
that is enough to lay them out, and one evening of people then corrects them. I would stop trusting bots alone for: any course with more than about three sections; any with a jump that has
to be aimed; any where finding the way is the challenge; and every course for the best players, where the scripted "good" player is simply not good enough to set a time.
