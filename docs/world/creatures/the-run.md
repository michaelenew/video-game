# The run: a hunt on the Shelf that nobody has to be there for

Two animals and the hunter that is after them, on the bare rock of the Shelf
west of the great bones (map x -289 to -182, z 484 to 547), south of the worn
way. It goes round for ever. A walker on the way passes it at 30 to 80 m and
can stop, walk on, or go down and join in.

Code: `crates/sim/src/shelf/open/run.rs` (the whole scene: who, where, when)
and the `Track` in `crates/sim/src/breed/world.rs`. Tests:
`crates/sim/tests/shelf_run.rs`, and the roof's walks in `no_pops.rs`.

## The cast

| who | row | body | flat out | why this one |
| --- | --- | --- | --- | --- |
| the runner | U26, huge grazer | 6.4 m long, 2.9 m tall, wide-set legs, a sail and a club tail | 5.2 m/s | the only free kind that outruns the hunter |
| the humpback | U25, large eater of the dead | 4.7 m long, 3.4 m tall, a slab of a hump higher than its head | 3.7 m/s | its outline is like neither of the others' |
| the hunter | U14, huge charging hunter | 9.0 m long, 3.8 m tall, a square frill as tall as itself | 4.6 m/s | long and low with a wall for a head |

U25 and U26 are both eaten by U14 in the Underfall's food web. No species is
changed. Each keeps its home in the basin as well, and one killed in either
place is dead in both.

**The runner was to be U25 and is not**: at 3.7 m/s it is slower than the
hunter, and nobody would believe it got away. It has the other part, where
slower is right: the hunter gains on it. Of the other free kinds none is
faster than 4.1 m/s (U04, U29). U31, the first runner, is the Shelf's great
walker now.

## The clock

Eighty seconds, read off the frame number:

| second | what |
| --- | --- |
| 0 | the hunter breaks from about 25 m and goes straight at the runner |
| 1.2 | the humpback bolts south |
| 2.5 | the runner sees it last, and goes: at the closest 11.6 m, middle to middle, which is 4 m from nose to tail |
| 2.5 to 30 | the runner goes 137 m east, south of the great bones, to the reeds at the seep |
| 20 | the hunter stops 72 m short of the reeds and watches |
| 35 to 75 | the runner walks home |
| 41 to 63 | the second rush: the humpback goes round in a ring that comes within 31 m of the way; the hunter gains to 11.4 m, stops, tries again and gives up |
| 63 to 80 | they stand about; the hunter circles round behind |

## How to join

- **Come within 18 m** of any of them and it thinks for itself. The hunter
  notices you whatever its senses make of you. The runner feels the floor and
  will fight; the humpback takes no notice of you until it is struck.
- **Hit one** and it turns on you, or runs.
- **Leave** and it gives up as any bred creature does, and trots back.
- **Kill the hunter** and the other two finish the round they are in, then
  graze to and fro; nothing bolts again.
- **Follow the runner** and you are at the seep, where the trail of prints starts.

## What a walker sees

**The scene is always moving, whether or not its animals are awake.** The pool
wakes four creatures at once. One of the run that is asleep is drawn at the
walk it would be doing awake: its body is really stepped round its score once,
when its kind is built, and every frame of that is kept. So a sleeper's legs go,
it turns as it turns, and waking it or putting it to rest changes nothing: the
test holds the two equal to the last bit all the way round. An awake one is
only needed where a fighter can do something to it, so they wake at the
ordinary 45 m and take no place from the Shelf's other animals.

Setting out from the fork by the ridge at twenty moments spread over the round
and walking west without stopping (39 seconds): 18 of 20 have the hunter in a
rush within 80 m, 14 of 20 for three seconds or more. It is 43 to 78 m off.

- **30 m** (`notes/run/rush-30m.png`): the hunter comes in from the left, the
  humpback goes off behind it, the runner turns and goes.
- **50 m** (`notes/run/ring-50m.png`): the second rush: the hump, and the
  frill after it.
- **80 m** (`notes/run/rush-80m.png`): small. The frill and the great bones are
  plain; the runner is a low shape with legs. Who is after whom reads from the
  movement. This is worse than it was with the seven-metre runner.

**Nothing pops**: walks on real input along the way (at four moments of the
round), to the seep through the middle of the scene, and over the crossing to
the sinkhole and back, each looking ahead, right, back and left, count no
animal that appears, vanishes or jumps in view.

## The rules under it

- Where each is meant to be is a function of the frame number, as a drift's
  box is. Nothing of it is in the snapshot.
- That the hunter is dead takes effect at the start of a round, so nobody
  jumps. Whether it has is kept in the dead hunter's own wound bits, which
  nothing else reads.
- One that has been in a fight walks back to its place on the score. It is put
  to rest when it is there in the same stride, or when nobody sees.
- The lurkers (the bone guard, the thing in the reeds, the thing by the hole)
  wake at 45 m, the Shelf's wanderers at 90 m.
- The scene keeps clear of every other animal's ring, the rocks, the way, the
  ridge, the rent and the climb-out; the test says so of the score and of the
  walk along it.

**Cost** of a frame with a watcher on the way, least of seven goes: mean 13.5 us
without the scene and 13.7 us with it. The three walks take 40 ms to work out as
the Underfall loads (and again if a knob is moved), and half a megabyte that
every thread shares.

## The quarrel: a second scene, on the way south to the sinkhole

Three blind walks (2026-12-24) still found the plain empty south of the run,
x -160 to -90, z 450 to 110. So the great walker (U31) and the southern hunter
(U23), which walked rings of their own at (-236, 348) and (-56, 182), are now
one scene there: x -154 to -79, z 195 to 325. No kind was added.

**Why not the run carried south**: its hunter does 4.6 m/s. South and back is
600 m, more than two minutes, and all that time nothing would be at the north
end. The run's round and its numbers are as they were.

| who | row | body | flat out |
| --- | --- | --- | --- |
| the charger | U23, large grazer | 3.3 m long, 2.1 m tall, two legs, a long tail | 4.7 m/s |
| the giant | U31, huge browser | 6.3 m long, 6.9 m tall, six legs, a long neck | 6.8 m/s |

Neither eats the other. The charger goes at the giant, the giant gives way
110 m north, turns round and stands, then drives the charger back where it
came from.

| second | what |
| --- | --- |
| 1 to 32 | the charger drives the giant north, round by the west |
| 32 to 40 | the giant wheels round; they face each other 14 m apart |
| 40 to 74 | the giant drives the charger south, round by the east, 9 to 17 m behind it |
| 74 to 81 | the charger wheels round; they face each other again |

**What a walker sees**, at a run, looking where he goes, from twenty moments
of the round (`whoever_crosses_to_the_sinkhole_sees_the_quarrel`): both animals
on his screen within 80 m, one driving the other.

| way | see it at all | for 3 s unbroken |
| --- | --- | --- |
| thicket to sinkhole, down the middle | 20 of 20 | 18 |
| the same, held to x -160 | 19 | 17 |
| the same, held to x -90 | 20 | 16 |
| from the climb-out, at x -50 | 5 | 4 |
| from the mountain's foot, by (-220, 340) | 7 | 3 |

Nearer than that is fewer: with both within 50 m, where the small one still
shows, two seconds or more at 11 of 20 down the middle and 5 down either side.

**What it costs**: the last two ways each lost the animal that walked beside
them. Those ways are emptier than they were, and that is not solved.

**Pictures**: `notes/run/quarrel-30m.png`, `-50m`, `-80m`. The giant reads at
all three, by its neck and its run. The charger reads at 30 m, is small at
50 m and is a speck at 80 m: from there it is a giant running, and what it runs
from is a guess.

- With one of them dead the other finishes its round and then strolls.
- Come within 18 m and they think for themselves, by their own senses. A walker
  in the way may have either run right past him without a glance.

## The dead (the pool's rule, for every bred creature)

A carcass is never taken away while it is on somebody's screen. Four records
and two places for carcasses is what the pool has. A dead creature's record is
wanted for a living one: it goes to a free one of the two places; then into the
part of another dead one's record where its brain was, which holds three; then
over the furthest carcass nobody sees. If none of those is there, it keeps its
record. So up to six dead in one view hold one record, up to ten hold two, and
the living always have the rest (`tests/carcasses.rs`). No byte was spent.

## Not good yet

- They stand to graze: no head goes down, because the bodies have no such pose.
- Nothing is ever caught.
- The runner is low and at 80 m does not stand out as the one to follow.
- The runner's legs go five strides a second flat out, which looks like a scuttle.
- Awake but left far off (after a fight), one goes straight back to its point and may walk
  through the great bones or a rock on the way. On the score none is ever in one.
- The rush makes no sound of its own beyond what the bodies already make.
- The runner fights rather than flees when you corner it at the reeds.
- No blind player has walked past it yet, and it has not been seen in the game's own
  renderer, only in the testers' pictures.
