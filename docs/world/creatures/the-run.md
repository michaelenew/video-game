# The run: a hunt on the Shelf that nobody has to be there for

Two big grazers and the hunter that is after them, on the bare rock of the
Shelf west of the great bones (map x -290 to -182, z 484 to 547), south of the
worn way. It goes round for ever. A walker on the way passes it at 30 to 80 m
and can stop, walk on, or go down and join in.

Code: `crates/sim/src/shelf/open/run.rs` (the whole scene: who, where, when).
Tests: `crates/sim/tests/shelf_run.rs`.

## The cast

| who | row | body | flat out | why this one |
| --- | --- | --- | --- | --- |
| the runner | U31, huge browser | 6.3 m long, 6.9 m tall, six legs, a long neck | 6.8 m/s | the tallest thing up there; still a figure at 80 m |
| the club-tailed grazer | U26, huge grazer | 6.4 m long, 2.9 m tall, wide-set legs, a sail and a club tail | 5.2 m/s | low and broad: nothing like the runner |
| the hunter | U14, huge charging hunter | 9.0 m long, 3.8 m tall, a square frill as tall as itself | 4.6 m/s | long and low with a wall for a head |

U26 and U31 are on U14's own list of prey in the Underfall's food web. No
species is changed. Each keeps its home in the basin as well, and one killed
in either place is dead in both.

Not taken: U23 (3.3 m long, small at 60 m), U29 (4.1 m/s, slower than the
hunter, so its escape would be a lie), U04 (4.1 m/s, a swimmer), U32 (3.5 m/s).

## The clock

Eighty seconds, read off the frame number:

| second | what |
| --- | --- |
| 0 | the hunter breaks from about 25 m and goes straight at the runner |
| 1.5 | the grazer bolts south |
| 3 | the runner sees it last, and goes: at the closest they are 11 m apart, middle to middle, which is about 3 m from nose to tail |
| 3 to 25 | the runner goes 130 m east, round the great bones, to the reeds at the seep |
| 20 | the hunter has fallen 48 m behind; it stops 72 m short of the reeds and watches |
| 32 to 66 | the runner walks home |
| 41 to 61 | the second rush: the hunter is after the grazer, round in a ring that comes within 31 m of the way |
| 61 to 80 | they graze; the hunter circles round behind |

## How to join

- **Come within 18 m** of any of them and it thinks for itself. The hunter
  notices you whatever its senses make of you (its eyes are made for the dark,
  and on the open roof it would run past a man in its way). The other two
  notice you if you move. All three fight when they have noticed you.
- **Hit one** and it turns on you.
- **Leave** and it gives up as any bred creature does, and trots back to the scene.
- **Kill the hunter** and the grazers graze to and fro; nothing bolts again.
- **Follow the runner** and you are at the seep, where the trail of prints starts.

## What a walker sees

Setting out from the fork by the ridge at twenty moments spread over the round
and walking west without stopping (39 seconds to the mountain's foot): 18 of 20
have the hunter in a rush within 80 m, 14 of 20 for four seconds or more.
The other two pass while it is between rushes.

- **30 m** (`notes/run/rush-30m.png`): each is as big as your own figure on
  the screen. The hunter comes in from the left, the tall one turns and goes,
  its neck forward, the frill right behind it.
- **50 m** (`notes/run/ring-50m.png`): the second rush, the hunter's frill on
  the grazer's tail, coming round toward you; the runner walks in from the right.
- **80 m** (`notes/run/rush-80m.png`): small, not specks. The runner's neck and
  the frill are plain; the grazer is a low shape with legs. Who is chasing whom reads
  from the movement.

They do not skate: each is stepped by its own legs toward its point, never
faster than its own top speed, and the legs' beat is worked out from the
speed. No body is ever put anywhere while it is awake.

## The rules under it

- Where each is meant to be is a function of the frame number, as a drift's
  box is. Nothing of it is in the snapshot: the pool is 496 bytes and the world 25,600, as before.
- One wakes at its point on the score for that frame, and the fighter's
  distance is measured to that point: twice the ordinary distance (90 m), and
  its distance counts for a third against the Shelf's other animals, because
  only four are awake at once.
- The three lurkers (the bone guard, the thing in the reeds, the thing by the
  hole) now wake at the ordinary 45 m; the wanderers at 90 m, as they did.

**Where the cast is awake together**: from the way between x -295 and -190
(abreast of the scene), and from all round the grazing. East of -175 the
grazer is out of reach and you see the runner, and the hunter after it; east of -130
nobody. West of -310 the runner is out of reach. Somebody abreast of the grazing
loses the runner when it is 140 m off, just short of the reeds, and has it
again on its way home at 90 m.

**Cost** of a frame with a watcher on the way, least of seven goes: mean 21.3 us
without the scene and 24.9 us with it; worst 49.0 and 54.4 us.

## Not good yet

- They stand to graze: no head goes down, because the bodies have no such pose.
- Nothing is ever caught. The hunter is slower than both, always.
- The grazer's legs go five strides a second flat out, which looks like a scuttle.
- Turning round, a nine-metre body creeps for two or three seconds first.
- Awake but left far off (after a fight), one goes straight back to its point and may walk
  through the great bones or a rock on the way. On the score none is ever in one.
- Two of them may overlap in passing after a fight has put one late.
- The rush makes no sound of its own beyond what the bodies already make.
- The runner fights rather than flees when you corner it at the reeds.
- No blind player has walked past it yet, and it has not been seen in the game's own
  renderer, only in the testers' pictures.
