# The intro film as a cut film

The owner, on flow3, 2026-12-25:

> "Feedback on structure is that now it is quite hard to actually understand the
> fight and who is doing what. I wouldn't mind a cinematic take that uses zoom
> ins and close ups to emphasize the casts, who does what, etc
>
> The elementalist's and blood mage's pieces also don't read very cinematic
> either, though maybe that's more of a detail"

What stands from before: it must not feel turn based (nobody waits for anybody);
the ride is calm, everyone roped to the mast; the body is plainly one creature;
nothing thrown about in little blocks; no Bulwark; no white flashes. The
recruit's own view stays for the ride and the reveal. Everywhere else the camera
is free.

## How it is built: an edit over the action, not new action

The action keeps its clock `t`. Over it goes a list of shots:

    Shot { name, from: t, rate, seconds, eye: fn(&Play, t, k) -> (eye, look, fov) }

The film's clock runs through the list; each shot says which `t` it starts at
and how fast `t` runs (1.0, or 0.35 to 0.6 for an impact, eased in and out). A
cut may step back up to 0.6 s in `t`, so that a move is seen begin on a face and
land from outside: that is what gives each person two seconds out of the one the
action takes, while everybody else in the picture keeps moving. A shot may never
jump forward over something that matters. `INTRO_FROM`/`INTRO_TO` count the
film's clock. Everything drawn is asked for at `t`, as now.

## Rules for every shot

1. One subject a shot, named in its `name`. If a stranger could not say who is
   doing what to what, the shot is wrong.
2. A move is three pictures: who (face, hands, waist up), what (the power
   leaving them, from beside or behind them, the tail in the same picture),
   and what it did (the tail, close). The next person starts in the back of the
   picture before the cut to them.
3. The creature is always toward the right of the picture and the crew toward
   the left, until the reveal. Never cross that line.
4. No shot under 0.7 s but an insert of a hand or a crack (0.4 s). No two shots
   running from nearly the same place.
5. Long lens for faces (fov 20 to 28 degrees), 45 to 55 for the doing, 60 to 70
   for the wide ones. The camera moves a little in every shot: a push, a drift,
   a follow. It never spins. A hard blow shakes it for a quarter second.
6. Faces are seen: from in front or three quarters, at their own height or
   lower. The head turns to what matters.
7. Each keeps a colour that is theirs only: Elementalist earth and pale stone,
   Dace pale blue, Reaver violet black, Blood mage red, Maren gold and dark.

## The shots (about 58 seconds)

| # | Name | t from | rate | s | Picture |
| --- | --- | --- | --- | --- | --- |
| 1 | bowl | 0.0 | 1 | 3.0 | High and wide from behind: the bowl, the river, the torn trail, the cart and nine people small in it, moving. Slow push down |
| 2 | cast | 0.2 | 0.8 | 4.0 | Low, moving backward in front of the column past each in turn, near to far: Reaver, Blood mage, Elementalist, Dace, Maren last and longest. Each fills a third of the picture for 0.7 s |
| 3 | recruit | 0.9 | 1 | 1.0 | The recruit's face, looking up; the ground jolts under them |
| 4 | burst | 1.5 | 0.8 | 2.4 | Low, from the grass: the ground splits and the tail comes out over us, crew running in left |
| 5 | order | 2.3 | 1 | 1.0 | Maren, waist up, from the front: arm out, shouting; people cross behind her |
| 6 | cart opens | 2.4 | 1 | 1.6 | Low at the skid: it drops into the ground, flukes bite, an engine turns over it |
| 7 | elementalist | 3.4 | 0.7 | 1.5 | Her, low from the front: plants a foot, both hands dragging the weight of the ground upward; the turf round her lifts |
| 8 | the pin | 3.9 | 0.6 | 2.0 | Over her shoulder: the stone comes up in a running line from her to the tail and closes on it both sides |
| 9 | it is held | 4.6 | 1 | 0.9 | Close on the tail between the stones, straining, stone cracking |
| 10 | dace runs | 4.7 | 0.8 | 1.4 | Beside him, following, up the stone; he grins |
| 11 | dace strikes | 5.2 | 0.45 | 1.8 | From below, wide: he is at the top of the leap, the bear rears behind him and they swing together |
| 12 | plate cracks | 5.6 | 0.5 | 0.7 | Insert, a metre off: the hammer lands, the crack runs |
| 13 | reaver | 5.9 | 0.8 | 1.4 | Along the ground with her shadow, fast, up the tail's side; she stands up out of it |
| 14 | reaver levers | 6.4 | 0.6 | 1.3 | Close, three quarters: blade in the crack, whole weight on it, the plate lifts |
| 15 | blood mage | 6.6 | 0.7 | 1.6 | Her, face and hand: she closes her fist; the red comes out of the crack in ribbons, toward her |
| 16 | thorns | 7.1 | 0.5 | 1.7 | In the crack, looking up along it at her far behind: the red turns and grows into thorns that prise the plate up |
| 17 | maren | 7.6 | 0.7 | 1.6 | Low, hero: gold on one side of her, dark on the other, winding into one lance over her shoulder |
| 18 | the lance | 8.2 | 0.5 | 1.7 | Flying behind the lance into the opening; the plate comes off past the camera, big, turning slowly |
| 19 | irons | 8.8 | 1 | 1.4 | Beside the engine as it fires; whip to the iron going home; the line snaps straight |
| 20 | climb on | 9.0 | 1 | 1.6 | The recruit runs, Dace's hand comes down and hauls them up |
| 21 | ropes | 10.6 | 1 | 1.5 | Hands: a turn round the waist, a turn round the timber, pulled tight |
| 22 | under way | 11.8 | 1 | 3.0 | Alongside, travelling with it, wide: the whole machine, the ploughed earth, nine people swaying at the mast, the tail ahead |
| 23 | dace laughs | 14.6 | 1 | 1.3 | Close, both faces: Dace laughing, the recruit beginning to |
| 24 | slam | 15.4 | 0.8 | 1.6 | From ahead and low: the tail comes down between us and the cart |
| 25 | the ride | 17.0 | 1 | 4.0 | The recruit's own view |
| 26 | clerk | 21.2 | 1 | 1.0 | A face at the mast stops smiling and turns, then the next |
| 27 | the rest of it | 22.2 | 1 | 6.5 | The recruit's own view, following the body round. As flow3, people kept in the near picture |
| 28 | how big | 27.6 | 0.8 | 3.0 | High over the bowl: all of it at once, one body, from the tail in the lines right round, the cart a toy |
| 29 | maren knows | 29.8 | 1 | 1.3 | Her face. Then her arm: cut us loose |
| 30 | axes | 30.6 | 1 | 1.0 | An axe on the line; one parts |
| 31 | it comes down | 31.0 | 0.6 | 1.4 | From the deck, up: the tail over us, against the sky, falling |
| 32 | the ground goes | 31.8 | 0.8 | 2.0 | From above: the cracks race under the cart, the sag |
| 33 | the fall | 33.0 | 1 | 2.8 | The recruit's own view, down the deck |
| 34 | the hole | 35.2 | 0.8 | 1.0 | Up: the bright ragged hole getting small, a hand reaching across it |
| 35 | pit | | | 2.0 | Black 0.3 s; the pit |

`t` and rates are first guesses: move them to where the thing is best seen.

## The two moves that need making again (their own file, `introcast.rs`)

**The Elementalist's.** Today: two smooth pillars rise. It should look like the
ground obeying her. A foot planted; hands low, dragging up. The turf round her
lifts in a ring and hangs. A ridge of broken stone tears along the ground from
her to the tail, each block thrusting up out of the last, quicker and quicker,
and at the tail it splits and rears up either side: five or six great six-sided
columns of uneven height a side, leaning in, closing on it like fingers. The
stone is her stone as the game draws it. The tail strains; two columns crack
through and hold. Dust low along the ground, never a cloud over the picture.

**The Blood mage's.** Today: red spikes in a crack. It should be frightening. The
crack weeps; threads of red lift off it against gravity and stream through the
air to her raised hand, thickening into ribbons that wind round her arm (the
game's own blood ribbon). She closes the fist: everything stops for a beat. She
turns the wrist, and it all goes back, fast, into the crack, and grows: thorns
as thick as a leg, forking, curling, prising the plate up from inside while red
light comes out from under it. She is still, and it costs her: she sinks to a
knee.

## Order of work

1. The edit layer and all the cameras, rough, on flow3's action: one still a
   shot, from the middle of it, on one sheet with the names under them. The lead
   judges that sheet before anything is filmed.
2. The whole at 640 by 360, 24 to 30 pictures a second.
3. The two moves, put in as they land.

## On the real scene (26 December)

What the real parts change for the cameras, as each lead has told us:

- **The body closes its ring in about 13 seconds**, one unbroken line 24 m thick,
  its front running away from the tail at 90 m/s and each place taking 2 s to come
  up (Creature, settled with Engine and Underfall; `quarry/design.md`), where the
  film took 7.5. It is cut, and `t` never runs fast for it:

  | s | Shot |
  | --- | --- |
  | 0 to 1.0 | 26 a face at the mast stops smiling and turns |
  | 1.0 to 5.5 | 27 the recruit's own view, following the front from the tail's root round the left |
  | 5.5 to 6.8 | From the grass in the front's way: it comes at us and goes over, trees falling, the cart small beyond |
  | 6.8 to 8.0 | 29 Maren's face; then her arm: cut us loose |
  | 8.0 to 9.5 | 30 axes at the line, the front running behind them |
  | 9.5 to 13.0 | 28 high over the bowl: the gap that is left, and the front closing it round the cart |
  | 13.0 to 15.0 | 27 again, the recruit's own view of the far side shut; the tail lifts out of the picture, up |

  The gap is whatever the front has not reached, and it shuts where the line ends:
  the high shot looks from there. The order is given while there is still a way
  out, which is better than the film's.
- **The river goes over its own hole, 414 m from the break.** No water beside the
  fall; the glow from the pit lights it. The high shot shows both holes.
- **The run is one long left turn**, 324 m, from (-111, 297) to the wreck at
  (-34, 30), the ground at y 190; the left side is clear out to the body's line,
  about 150 m off.
- **The stone must not hide the wound**: it grips lower or leaves the crew's side
  open.
