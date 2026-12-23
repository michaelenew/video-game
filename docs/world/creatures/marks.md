# Animals leave marks: a look-into, and the first one built (Creature lead worker, 2026-12-22)

The owner (backlog 9): "worth looking into how we fold this into the procedural animals as a
behavior and artifact. Digging dens or making mounds, webs, nests, scratch marks, etc are all
marks that can make a place feel inhabited and alive." Branch `marks` from
`claude/world-creatures` (9b6c42f9). Code: `crates/sim/src/breed/marks.rs`,
`crates/game/src/marks.rs`, `crates/sim/tests/marks.rs`.

## What a mark is in the genome: a reading, not a gene

**No new gene, no new byte.** A mark is what a gene the kind already has *leaves behind*, so the
table is a rule per gene, read off the genome (`marks::marks_of(row)`). Counted on the baked
table (Underfall 33 rows, Wood 31):

| Mark | Read off | Underfall | Wood | Verdict |
| --- | --- | --- | --- | --- |
| **Den mouth** (hollow, spoil heap, scrape) | `Mind::den > 0` on land | **3** (U07, U09, U12, all living since the re-stock, 2026-12-22) | 3 | **built** |
| **Burrow mound and scrape** | `Caps::burrows` (spades, small, not upright) | **0** | **6** | next: the Wood has a haunt (`homes::BURROW`) of exactly these |
| **Claw scores** down the wall under the perch | `Caps::clings` (a gripping foot) | 2 (U02, U03, living) | 0 | cheap second: a few dark grooves on the terrace face under `homes::perch` |
| **Nest** up high | `Caps::flies` | 0 | 4 (the grove) | Wood only; wants a tree to sit in (`growth` table) |
| **Scratch marks on trunks, a trail through the grass** | a large walker (size, `Stance::Level`, not a swimmer) near a tree of `growth` | many | many | needs the tree table; not cheap |
| **Shed crust, a scatter of spalls** | School Stone (9 Underfall kinds) | 9 | 1 | see "one interest" below: *disordered only* |
| **Web** | nothing | - | - | **No gene says silk.** `Organ::spit` (5 kinds) is a ranged spit, not a spinneret. A web is a new gene or it is not drawn. Do not fake it from "ambusher + clinger" |

Set stones are the builder's alone. The Underfall's one sign of intent is a stone-school animal
setting stones in order (`underfall-sections.md`, section on the builder). A stone kind's mark is
therefore **scatter, never order** (flakes shed where it rests), so that the only ordered stone in
the pit stays the builder's.

## Where marks go

- **At the kind's home** (`breed::homes::home`, one fixed map point from the baked ecology), set
  two metres behind it on the side away from where it feeds so the animal that wakes stands in
  its own doorway. A kind with no home-keeping gene leaves nothing: a place with no den-holders
  has no dens. That is the opposite of a quota.
- **Feeding ground** (`homes::feeding_ground`) is for marks that follow a creature's work rather
  than its bed (trails, scratch on trunks): not built.
- **Never moved by hand**: the position is a function of the table, so a re-bake of the ecology
  moves the marks with the kinds. No mark is placed by a coordinate typed beside it.
- **One interest per place.** `tests/marks.rs` holds every mark 100 m or more from the builder's
  hill (`layout::HILL`, (-160, 380) m; the nearest den is 190 m off), 20 m from the herd's trail
  of signs, 10 m from one another, 12 m from every way (`MAIN_WAY`, `OTHER_WAY`, `WEST_WAY`, the
  way down's foot) and on dry, level land. The three dens are all on the west floor (36 m
  apart), which is where U08, U11 and U13 happen to live; two of them are cold. If a re-bake
  puts several *fresh* dens within a stone's throw, that is the moment to fold them into one.

## What it costs

- **Simulation: nothing.** Static, a function of the baked table. No `World` byte, no `Pool` byte
  (**`size_of::<Pool>()` is still 496 B**, test `marks_are_static_and_cost_no_bytes`), nothing in
  `World::shift` (a mark is the map's own point), no frame of `advance` reads it, no allocation.
- **Renderer:** one entity and one mesh a den, built only while the camera is within 140 m of it,
  dropped past 170 m (`game::marks::update`, called where `stream.rs` calls the growth's). A fresh
  den is about 650 vertices (a heap of ~25 lumps, the arch, a scrape), a cold one about 300. The
  Underfall has three. `Paint::white()`, the material everything standing still uses, so **no new
  pipeline** for `game::warm`.
- **If a mark ever has to be in the snapshot** (a mark one *makes*: a mound that grows while a
  digger is busy), it is 1 bit a kind in a `u64` like `slain`, 8 B against the 16 B left. Not
  needed now.

## How a player reads one

| What | How it reads |
| --- | --- |
| Something lives here | the heap, the dark arch |
| How big | the mouth's width, `60..280 cm` by the kind's size slider (U09 is 0.5 m, U07 4.5 m) |
| What kind | later marks differ by gene: spoil and a scrape (a den-holder), scored rock (a clinger), a mound with a long scrape (a digger). A den says "small thing that goes home", never "hunter" |
| Fresh or old | **fresh**: bare dark spoil, a worn scrape fan, a deep mouth. **Old**: a low turfed hump, a half-fallen mouth, no scrape |
| Home now? | no. A mark is the place, not the animal: whether it is up is the creature's own wake distance (45 m) |

**Does it change?** Two states, both free. The ecology run's relict (`Placed::lives == false`) is
old from the start; a kind killed in this match (`Pool::slain`, a bit the snapshot already has)
goes cold the next time the stream passes (the mesh is swapped when the camera has moved 6 m).
Nothing ages continuously: that would be a clock in the snapshot. A kind that is *slain* in
play but a den that is *new* never happens.

## The cheapest real one, and why

**The den mouth.** It reads a gene the engine already acts on (`Mind::den`, B4: the creature
holds a home and returns to it), the position is already a fixed map point, and the picture is
a heap and a hole, which needs no tree, wall or water. It also shows the fresh/old and the
slain/cold reads, which every later mark reuses. Its weakness is plain: **only one of the three
den-holders is alive** (U13, small, two heads), so the Underfall gets one fresh den and two old
ones. That is honest, not a quota: the ecology killed the others.

The strongest *next* mark is the burrow mound, and it belongs to the Wood (6 digging kinds, one
per `BURROW` home): `marks_of` takes a row, so the Wood's rows need only the rule and the
drawing. Claw scores (2 live clingers at the terrace foot) come second.

## The relicts (asked by the Creature lead: 16 of 33 kinds were `lives == false`; **none are, since 2026-12-22**)

*As of the re-stock the Underfall has no relict, so none of what follows applies to it: the cold form is drawn only for a kind slain in the match. Kept for the Wood and for the day a re-bake lets one die.*

**Built where a gene gives a mark, not built as a blanket.** A relict's home is a free place for an
*old* mark, and the code already draws one: `Mark::lives == false` is drawn cold (low turfed hump,
half-fallen mouth, no scrape), exactly like a kind slain in the match. That covers the two relict
den-holders (U08, U11). The other 14 relicts have no den, dig or grip gene, so no rule gives them a
mark, and I did not invent a generic "cold lair" for them. Cost if someone wants it: sim nothing
(same static table, one more rule row), renderer about 300 vertices each, up to 14 within 140 m on
the west floor. Why not: the homes are 10 m apart on a lattice, so 14 identical humps would read
as a rash of the same thing (the owner's "flat quickly"), and an old mark that says nothing about
*what* lived there teaches nothing. Better: when claw scores or a dig mound exist, a relict clinger
or digger gets the old form of those. Old bones or a web nobody tends need a gene or a body part
to follow (webs: no silk gene), so they wait for one.

## Pictures

The first build's one picture, `marks/den_fresh_3m.png`, showed a pale heap lost in the grass at 8 m. **Since
2026-12-23** (`docs/world/look15/marks/`, with what is wrong in each) the cover is worn off the den's floor and a run
off it (`look::cover::Worn`), the spoil is darker and warmer earth, the mouth goes back into the heap, and a slain
kind's patch shrinks and grows back. The cold form has now been seen (by a temporary hook). **Not done:** a fresh den
reads at 8 m and hardly at 12; a small one under the trees (U12) does not read at 8; the cold heap is nearly invisible.
