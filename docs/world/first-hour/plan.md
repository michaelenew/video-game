# From the top of the waterfall to the first hunt: the plan

Systems, 2026-12-26, second version, for the owner's words in [direction.md](direction.md), "challenge courses, not one click at a time". It
replaces the first version (one click, then a second), which is dropped. **A plan; nothing of it is built**, except the choice at the camp, under way.
Times are aims, and guesses until somebody plays.

**In short.** You choose a class and have all of it. In the training yard of a hunters' camp, under a city's wall, you break targets against a clock: a course for each click, then one
that puts them together. Then a small hunt. About ten minutes, and the courses are there to come back to.

## What the player goes through

| | At | What happens | Lasts |
| --- | --- | --- | --- |
| 1 | 0:00 | Over the edge of the hole, the camp in view, the captain's few lines | 40 s |
| 2 | 0:40 | Walk up to one of five hunters, one line each; confirm once. You are that class, whole | 90 s |
| 3 | 2:10 | Dark screen; the hunters' camp outside a city's wall, its training yard a few seconds on | 25 s |
| 4 | 2:35 | **Course one, the first click.** Your hunter: "Break those. Left click." Targets stand up; your first step starts the clock; the last target stops it. Your time, and the hunter's time to beat | 10 to 30 s a run, about 90 s with a second go |
| 5 | 4:05 | **Courses two and three**, the other two clicks. The next stands up as soon as the last is done | 3 min |
| 6 | 7:05 | **Course four, together**: targets that need one click after another | 90 s |
| 7 | 8:35 | "There's one over the river. It's yours." The small hunt, about a minute, with the whole class | 90 s |

**Rules.** One line on the screen: what breaks these, and the button. A clock, your best and the hunter's time; nothing else. One key starts the course again
at once, from anywhere in it. Nothing is locked: walk past, or leave a course half done. **You never fail one**: slow is still done.

## A course is a table

The yard has fixed furniture: a few blocks, a wall, a lane, something high. A course is only a list of targets standing in it, so a new one costs lines,
not ground. A target is: where it stands, how high; **what breaks it**; and how many blows.

| Kind of target | Breaks to | Teaches |
| --- | --- | --- |
| Straw | anything | getting there fast |
| Marked | one named click, or one named use of it (held, in the air) | that move; its colour says which click |
| Heavy | several blows | staying on it |
| Mending | several blows **close together**: wait, and it is whole again | combinations |
| In order | this click, then that one | which goes into which |

**How it works in the game.** A target is one of the small bodies (`critter`) that every move of every class already strikes, and the blow already carries which class
and move it came from; so "breaks only to" is one question in one place, and no move is touched. The clock is the one jump courses have (`course::Run`):
frames counted in the simulation, so a time is exact to a sixtieth of a second, the same on two machines, and a recording plays back to the same time.
**New bytes: none** expected (32 small bodies and a 12-byte run a fighter are there, unused in a yard); the first step proves it.

## The first set: twenty

| | First | Second | Third | Together |
| --- | --- | --- | --- | --- |
| Champion | **Sword**: six close, two of them above your head | **Hammer**: three heavy ones, then a cluster for the held slam | **Spear**: a line down the lane, one high for the leap | mending dummies: sword, sword, hammer; then spear to the far one |
| Shadow Reaver | **Reave**: posts a dash apart, one from the air | **Blades**: far and high ones | **Shadow**: some behind a wall, where only the shadow gets | mark with blades, finish with a cut |
| Elementalist | **Stone**: raised under them, then a line for the held one | **Fire**: clusters, and one you must be in the air for | **Wind**: near for the small ball, a row for the grown one | wind through fire: breaks only to a burning gust |
| Blood mage | **Red hand**: close ones, one held | **Spike**: only from blood on the ground | **Scythe**: a ring to sweep, a far one for the cast | cut to bleed it, then the spike |
| Dual mage | **Dark** | **Light** | **Chain**: far ones, pulled in | dark and light by turns: the two bars stay level by themselves |

The hunter's time is a scripted player's honest run, not a guess: it must finish every course, or the course is wrong (a test holds it). It is set so that a
second or third try beats it. The Dual mage's first two courses must be short enough that one hand does not burn her; the same player measures that.

## Best times, and saving

Kept per class and course, beside the trophies: a file on the desk, the browser's own store on the page. Shown: this run, your best, the hunter's.
The same record keeps the class you chose, so PLAY takes you back to the camp. Only a frame that every machine agrees on is written. Later, if it is
wanted: your best run as a ghost to race, which costs little because a run is a list of buttons.

## What becomes of the class halls

**Kept:** their checks (a question for nearly every move of every class), which are what "held", "in the air" and "one into the next" are asked with; and the
halls themselves, in the menu, as reference. **Dropped from the new player's way:** the ten-room walk, the lists, the counts. Their advanced rooms
(five or so a class) are the ready list for the next courses.

## Hunt

It stays, with the whole class. Creature's plated flasher at twice its health was measured with one click; with all three it will fall faster, so it is measured again.

## The places (Underfall)

**Replaced on 2026-12-26 by the owner:** "Hearth sucks. Make it a camp outside city walls so we don't have to build an entire city, but not hearth, and
not the valley. We will pick the valley apart for scrap to make a better world." So the square, the yard by Hearth's gate, the South Bank and the marks for them below are
**history**; Underfall is planning the hunters' camp, its yard and where the small hunt stands. Nothing here loads the valley. The relief camp by the
climb-out stands as written. The courses' own coordinates do not change.

Measured today; pictures in `places/today_*.jpg`. Everybody walks 7 m a second, the recruit and every class alike, so one time holds for both.

| | Place | Today | To build | Walked |
| --- | --- | --- | --- | --- |
| 1 | **The camp** by the climb-out (`bowl::CAMP`) | bare grass, 33 m off, behind a boulder and beside a tall pine | see below | 5 s |
| 2 | **Where you appear** | Hearth's square, looking down the street at the open gate. It serves as it is | nothing | -- |
| 3 | **The yard** (to be larger now: see "What I need") | meadow, just outside that gate, beside the road | a low fence 14 by 14 m, open to the road; the post's mark, the hunter's, yours; a rack, a bench, straw | 44 m, 7 s |
| 4 | **The hunt** | the South Bank, a level strip 110 by 40 m over a shallow river, seen from the yard; six gnawers and a Big One roam it and come at you 12 s from the square | the animal's mark and yours; the gnawers absent; a proper footbridge (today a pink slab) | about 40 m, 6 s |

**The way is one line:** street, gate, yard, bridge, hunt. Nobody walks back. The three legs are 13 s of walking in all.

**The camp, as you come over the edge.** The climb-out faces away from it, so three things pull you: a line of rope with coloured rags from the lip to the
fire, smoke, and the captain standing at the near end, facing you. Then a half circle, 12 m across, round the fire: five hunters 4 to 6 m apart, each
beside the thing that tells them apart, all turned to the captain's mark.

| | Beside them |
| --- | --- |
| Champion | a rack: sword, hammer, spear, as tall as they are |
| Shadow Reaver | a half-packed pack, and a shadow on the ground that does not match |
| Elementalist | three stones pulled up out of the turf in a row, one scorched |
| Blood mage | a table with a red basin and bandages |
| Dual mage | an open book on a crate, a white lamp on one side and a black one on the other |

Behind them the worn road runs to the east saddle, with the towers beyond it. Rope crates carry the crowned seal and no town's name.

**What stands in the way.** The boulder and the pine at the climb-out hide the camp from the first step; the camp moves or they do, whichever the first
picture says. The valley was drawn long before the bowl: coming from one to the other, its hills and water look plain. That is for Look to judge; the first
hour needs only the gate, the yard and the South Bank brought up.

**Order and cost, one worker each, two at once.** (a) The camp, blocked out with stand-ins so that Systems' marks are real, then dressed. (b) The bowl's edge
(a rule of the place, Engine's design: past the ridges you are set back inside), then the yard and the hunt's ground. Nothing in the snapshot for either.
Each is offered with pictures from the player's camera and walked by every mover.

**Marks agreed since (map centimetres; degrees from +x toward +z).** The courses' field, 60 by 30 m, north of the road outside the gate: corners (6300, 1200)
(12200, 2200) (11700, 5200) (5800, 4200), 8 s from the gate, 7 s from the bridge; built when the owner has played the first four. The hunt: the animal at
(4700, -4700) facing 45, 15 m open round it; the player wakes at (6450, -800) facing 256. The gnawers **and the Riverside herd** are away until the hunt is over.

## What I need

**From Underfall:** the yard larger: about 40 by 30 m of flat ground beside the gate, its furniture one table (a wall to go round, two blocks at 1.5 and 3 m, a
20 m lane, a post 6 m high), open to the road; a spot for the hunter and one where a run starts. The camp, square and hunt as agreed.
**From Creature:** the flasher as agreed, measured again with whole classes. **From Look:** targets that say at a glance what breaks them, by shape as well as colour.
**From the owner:** play the Champion's four when they stand, before the other sixteen are laid out.

## Build order, two workers at most

| | What | Proof |
| --- | --- | --- |
| 1 | The camp's choice (under way) | walked, timed, pictures |
| 2 | The course: targets, clock, restart, the hunter's time; the Champion's four, on a stand-in yard, behind `--course` | a film; the scripted player's times; the owner plays |
| 3 | From the choice to the hunters' camp and its yard | the load timed, on the desk and in the page |
| 4 | The other sixteen; best times and saving | the player finishes all twenty |
| 5 | The hunt; the whole way from the lip | the whole clock |
