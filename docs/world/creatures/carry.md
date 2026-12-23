# What carries further in the open than where it was tuned

2026-12-23. After the Brackenmaw's pounce (`shore-hunt.md`): a creature pulls up short of the wall it is kept inside
(`Monster::walk`, "It pulls up short of the wall"), from whatever speed it is at. In a small arena a fast move is nearly always
near enough to one to be cut, so its numbers were set on the cut move. Measured, nothing changed.

`cargo run --release -p hunt --bin carry`: twelve scripted hunts (a Champion) in each creature's own arena; every time it begins a move
that carries it, that creature is copied as it stands and plays the move out twice, on its own ground and on a flat floor with nothing
round it, the fighter standing still where they were. So the walls and rocks are the only difference. "Cut" is a carry under four
fifths of the open one.

| creature | move | thrown | its arena | the open | times | cut |
|---|---|---|---|---|---|---|
| **Ridgeback** | Charge | 17 | 9.8 m | 24.7 m | **2.5** | **100%** |
| **Brackenmaw** | Pounce | 393 | 4.3 m | 9.5 m | **2.2** | 73% |
| **Sandmaw** | Breach-dive | 31 | 7.5 m | 14.8 m | **2.0** | 61% |
| Mantis | Lunge | 134 | 13.0 m | 20.4 m | 1.6 | 59% |
| Veilstalker | Retreat | 245 | 9.9 m | 14.3 m | 1.4 | 54% |
| Ridgeback | Bite (its lunge) | 64 | 1.6 m | 2.1 m | 1.3 | 36% |
| Veilstalker | Ambush lunge | 37 | 16.2 m | 20.7 m | 1.3 | 49% |
| Pair | Interpose | 17 | 11.7 m | 14.8 m | 1.3 | 59% |
| Pair | Ambush | 103 | 5.1 m | 6.4 m | 1.3 | 40% |
| Mantis | Scythe | 211 | 1.2 m | 1.2 m | 1.0 | 3% |

(In play on the shore the pounce went 8.4 m, not 9.5: water, banks and the fighter's own moving are in that one.)

**What it means.** The danger is not the distance but where it leaves the creature. A charge that goes on through is dodged as before,
and then its recovery, the player's turn, is spent out of reach. That is how a Champion went from 34 of 40 to none on the shore. The
Ridgeback's charge is the next worst, and is cut every time in the arena it was made in: nobody has fought the whole of it there.
Whether that is wanted is a question for each (a charge that overruns may be right for a charge, and wrong for a pounce with a mark on the floor).

**Where it can be met now.** A creature kept in its own arena is as it was tuned. The valley's go out of their bounds after somebody
(`valley::roam`, `arena::Den::kept`): once out they are kept only by the map, and their moves go the open distance. The
Brackenmaw is the only one of these placed in open ground to begin with.

**Not in the table**
- *Hornback*: its charge has a run of its own (a knob) and is shortened at the edge by its own rule (`hornback/rules.rs`, `run_length`). The open adds what
  the edge takes and no more. Not measured.
- *Gnawers, Gnats, the Broodmother's and the Siegeshell's young*: small bodies on their own walk, which has no braking at an edge.
- *Mireback, Galewing, Siegeshell*: nothing of theirs is carried by this (tongue, flight and stride have their own rules). The Galewing's flight and
  the Mantis's, Sandmaw's and Veilstalker's own hooks that move them outside a step are not in these figures.
- *Warden*: threw neither its charge nor its bite at this hunter in twelve hunts. *Sentinel*: no hunter. Both have the Ridgeback's moves (the Sentinel's at the
  same speeds, the Warden's a third faster), so expect the same or more.
