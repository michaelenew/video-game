# 0045 -- Rooms people walk in and out of

Status: **an exploration, 2026-12-23. Nothing here is built** except one bug's
fix (§3). The owner: "Ideally we also finally fix the multiplayer thing where
you have to spawn a room at a fixed size of players; players should be able to
freely enter and leave a room without messing with each others' games."

**In short.** Most of the machinery was built in October and works: people can
join and leave a running fight. Five things stop it being what the owner asked
for, and the worst is that **two friends in an Underfall room never meet**.
Build first: one shared Underfall for everybody in the room, up to eight, with
no number asked. Then: a friend who goes silent is let go after about a second,
and coming back is joining again.

Every figure is from `crates/net/tests/rooms_reading.rs` or `burst.rs` (run
with `-- --ignored --nocapture`), over lines inside one program with a delay
added. No browser, no real network, idle or random buttons.

## 1 · Why a rollback game wants to know who is playing

Every machine runs the whole fight itself and sends only button presses. For
the machines to agree, each must feed the same presses, for the same players, on
the same frame. While a press is on its way it is guessed, and a wrong guess is
corrected by going back and playing those frames again (a rollback), twelve
frames at most. Two things follow:

- **Who is playing is part of the fight.** It can change, but only at one frame
  everybody agrees on.
- **Nobody can get more than twelve frames past the last press heard from
  everybody.** One silent friend stops the whole room.

The rollback library (GGRS) also fixes its players when a session starts. So
today each change of who is playing starts a new session.

## 2 · What a room is today

| | A fight: an arena, a hunt | A place on a map: the valley, the Underfall |
| --- | --- | --- |
| Code | `net::drop_in` on GGRS | `net::group`, our own rollback |
| Worlds | One, everybody in it | One each; near neighbours' worlds are merged, and split as they part |
| A newcomer | Seated by the host at an agreed frame, sent the world | Starts alone, merges on coming near |
| Somebody closing the game | Seat free at once | Gone at once |

Both find each other the same way: a public message board carries a few short
notes, then every pair opens a direct line. `players=` in the link is the size
that must be chosen: the most who may come, and how many fighters the world is
built with. The world has eight slots whatever it says.

## 3 · What goes wrong, measured

1. **Two friends in an Underfall room never meet.** In the town two are one
   group after 0.5 s; in the Underfall never, in 20 s. It is a map, so it plays
   in groups, and a merge is refused there twice over: both worlds have
   creatures in them (a world holds one hunt), and both keep a Meadow, the
   distant herds, which cannot be merged.
2. **A silent friend freezes everybody.** Silent for 3 s: the others stood
   still for 2.8 s. Silent for good, in a fight: 15.0 s, then let go. In a
   group: still frozen after 40 s, because nothing there gives up on silence;
   only a closed line counts. A browser stops drawing a page whose tab is
   hidden, so looking at another tab should do exactly this (not tried in one).
3. **Somebody let go for silence cannot come back.** Their game stands still
   for good, saying "In the room."
4. **Joining stops the fight for everybody**, on GGRS, because a new session
   makes everybody introduce themselves again (five trips there and back):

   | One way | Fight: the others wait | Group: the others wait |
   | --- | --- | --- |
   | 20 ms | 0.46 s | 0.03 s |
   | 50 ms | 0.63 s | 0.10 s |
   | 100 ms | 1.12 s | 0.22 s |

   Leaving by closing the game costs nothing you can see (one frame).
5. **The first friend to arrive restarts your game**, by reading: a room's first
   session starts from the link's world, not from where you had got to
   (`DropIn::tend`, `tend_groups`).

Smaller, for whoever builds:

- **A newcomer wears the last occupant's gear.** `World::seat_join` keeps the
  seat's kit: a Novice sat where one with a spear had left, and had the spear.
- A merge does not carry a player's morph (`sim::group::merge`, by reading).
- The link does not say Novice, so a room made as one is not one.
- A meeting gives up after 30 s even while a page is still loading.
- **Fixed today**: a second newcomer to a group could freeze for ever.
  Newcomers' worlds all count from nought, so two handed over at the same
  frame, and the second was thrown away as a repeat of the first. At 50 and
  100 ms it happened every time I tried (`net::group::Incoming`).

## 4 · Ways to let people come and go

**A · Empty seats, and a snapshot at an agreed frame.** Eight seats always
there. A newcomer is sent the world as it stands at one frame and plays from
it. This is what `drop_in` does.
**B · Start again at each join.** Everybody goes back to the beginning. Simple,
and it is the complaint.
**C · Watch, then sit.** A newcomer gets the world and everybody's presses, plays
along unseen until they have caught up, then is seated. Nobody waits for their
download or their slow page; the seating itself still needs a way to change
who is playing.
**D · A world each, merged when near.** What the valley does. Right for a big
map with quiet between places. The Underfall is one level with one great
hunter, and two of it cannot be made one.

| | World's bytes | Worst rollback | What the others feel at a join | When somebody leaves |
| --- | --- | --- | --- | --- |
| A on GGRS | none: eight seats are already paid for (25,728 of 26,624) | below | 0.5 to 1.1 s | nothing; silence, up to 15 s |
| A on our own rollback | none | below | about 0.03 to 0.2 s (a merge's figure) | the same once silence is dealt with |
| B | none | same | the fight is over | the fight is over |
| C | none | same | the seating only | same as what carries it |
| D | none | smaller groups, less work | as A on our own | nothing |

**Eight in the Underfall fit.** The worst rollback with four of its creatures
awake and eight people there is 1.96 ms, against 1.60 with four people and a
budget of 4.17; sending the world is about 26 KB to the newcomer, plus the Meadow.
Eight people are also 28 direct lines, and everybody waits for the slowest of
eight. That is not measured.

## 5 · What I would build, in order

**The idea underneath: leaving, going silent and arriving are one thing.**
Somebody is in the fight while their presses arrive. When they stop, the seat
stands empty; when they start again, they take a seat. Nothing else needs a
name, and nobody has to say how many are coming.

**First: one Underfall, shared.**
- A room in the Underfall plays as one world for everybody (`Driver::Room`),
  not in groups. The lobby already seats a third and a fourth there and carries
  the Meadow (`tests/meadow_room.rs`), and eight seats ran in the reading.
- No number anywhere: every room is for eight, `players=` in an old link is
  ignored, and the menu's row of numbers goes.
- **Your game becomes the room.** Whoever opened it plays on, and the first
  friend is seated in that world like any other newcomer.
- A newcomer has their own gear, never the last occupant's.

This alone answers the owner's words, but for the pause at a join.

**Second: silence is leaving.** After about a second without presses the others
let the seat go, on an agreed frame, and play on. The silent game, when it wakes,
asks to come in again and is given its own seat, gear and place if it is
still free. A newcomer is seated only once their page has drawn the level, so
nobody waits for a download. The price: a bad second of wifi costs that player a
short rejoin rather than costing everybody a freeze.

**Third, if the pause is felt:** the same room on our own rollback
(`net::group`), which takes in a newcomer in about 0.1 s where GGRS takes 0.6
(50 ms apart). It needs two things: to hand over *a fighter* rather than merge two worlds,
which also ends the refusal in §3.1, and to keep the Meadow, which only
the GGRS path does today. Not first, because it is the largest piece and the
first two do not wait on it.

## 6 · How each would be tested

- `tests/drop_in.rs` and `meadow_room.rs`, with eight, in the Underfall, with
  creatures awake: come, go, come back; every frame agreed by everybody.
- `ggrs_synctest`: a seat taken and given up under forced rollbacks.
- `rooms_reading.rs` becomes a test with limits: nobody waits more than 1.5 s for
  anybody's silence, a returner plays again, the opener's frame count never goes
  back.
- The room scripts in a browser: two tabs in the Underfall see each other; one
  hidden for ten seconds, the other never stops; it comes back and plays.
  `room-smoke.mjs` fails on this machine already (software drawing freezes a page
  longer than a meeting waits), and the second step should mend that.

## 7 · For the owner

1. **Where does a friend arrive**: at the start of the level, as now, or beside
   you? I would say beside you: the Underfall is over 500 m from end to end.
2. **How long is a silent friend's seat kept?** I would say until somebody else
   needs it.
3. **Do friends share one hunter, or does it grow harder with more people?** One,
   unchanged, to start with.

For Systems' menu: *Play with friends* needs no choices. It turns the game you
are in into a room and gives you the link; *Leave* takes you back to playing
alone, from where you stand.
