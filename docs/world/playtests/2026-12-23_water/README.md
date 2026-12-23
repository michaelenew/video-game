# Three blind walks in the water and over it (2026-12-23)

`underfall_lake` (swimming, the Brackenmaw 11 m off and after them) as a
Champion and an Elementalist; `underfall_stones` (a stone 20 m over the plunge
pool) as a Novice. Eleven, ten and ten minutes; all three pass the audit. The
reports and the testers' own words are beside this. Three walks, one a class:
each is something that happened, not how often it does.

| Asked | What happened |
| --- | --- |
| Does a swimmer's fight read? | From a few metres, yes: both saw the pounce wind up and dodged it (f71). Against the body, no. "The view pointed almost straight down at water"; "I often could not tell what I was doing". That view is the tool's `look at`, which aims at a middle 0.4 m off and 1 m under |
| Is it a fair fight? | It depends who swings. The Champion took it from 6999 to 2376 in 1231 frames and was never hit, most of it by the `fight` verb: "it felt easy". The Elementalist, by hand, dealt 500 and took 770, and left at 230 health |
| Do shots 1 to 3 m short read as missing? | **Not answered.** Every shot was thrown from under 2 m |
| Does the swimmer get out? | Yes, both, neither asking how. The Elementalist was held for 5 s with the animal across the way |
| Does the pool save a fall? | Yes. The Novice missed the first jump and went in from 20 m unhurt (f156 to 296), climbed out, and went up the whole climb. Later, off the very top, 190 m, unhurt too: "it would be cool if the big fall ended in a splash" |

By bodies rather than testers (`tests/underfall_plunge.rs`): five movers off
five stones, sixteen ways, walked and jumped, 800 falls. The pool caught 334
and hurt none of them. 314 came down on another stone, 214 hurt, the least
health left 598; 152 on the bank, 133 hurt, least 653. None died.

## Faults found

1. **Bred creatures were in no picture** (`eye`), only in the words: a tester
   struck a five-metre animal a pace off, looking at bare grass. **Every blind
   walk since they came into the world (17 December) had it.** What testers said of the bred creatures, that
   they pop or cannot be seen, wants reading again with that in mind. Fixed;
   33 kinds of 33 are drawn (`eye/tests/draws.rs`).
2. **Hanging by the hands was called `air`**: the Novice hung 280 frames under
   the top of the climb, saved by a rim, and thought it a fault. The words now
   say `hanging-by-the-hands`. Fixed.
3. A swimmer's own body is hardly in the picture: the water is drawn opaque.
   Two testers took "a blue post" for something else before guessing it was
   them. Not fixed (the Rig's).
4. `score` says a placed start "does not reproduce": the lake start sets the
   creature, which a tape cannot hold, as `shelf`'s is not on it either. Known.

## What they said of the rest

- **The climb is what they went for**, all three, unprompted: the pillar and
  its floating steps, seen from the water or the shore, and the open sky.
- **On top there is little**: "flat grey ground", 90 seconds of it to the lid
  hole; the tower and the mountain both beat two of the three, who could see
  steps and not the first one (the Shelf's).
- Long swims are dull, and `go` gives up in them (the Novice, f9901 to 13852).
- Pressed against a wall by the Brackenmaw the view is all rock (two of three).
- Nobody could tell what the Elementalist's Air ball or the Champion's lesser
  buttons had done.
