# Working in this repository

**Before working on this game, read [what we want players to love](docs/design/intent.md).**
Every contributor must understand the vision, use initiative to realize it and protect it
when making tradeoffs. Brief contributors accordingly. Preserve fresh player perspectives
using the [playtest guidance](docs/context/operations/affinities.md).

**The top-level chat is the coordinator unless the owner assigns another role.** Read the [coordinator mandate](docs/context/coordinating.md) before acting. Enforce role coverage, independent review and sign-off. Pursue interest and quality autonomously. Only the owner may authorize a partial result.

**Every agent must read [AGENTS.md](AGENTS.md), the [Index](docs/context/README.md)
and [standing principles](docs/context/principles.md) first.** Record every important
fact, direction and decision in the repository, state its scope, link it from the Index
and commit it. This obligation belongs to every contributor, including reviewers.

## The context index: read it first, keep it true in every commit

**Start at [`docs/context/README.md`](docs/context/README.md).** It is the one
shared statement of what is true about this project: what is built and where,
every open stream of work and its state, what the owner wants in their own
words, what is planned, and what used to be true. One line and a pointer per
thing, each page one level deeper. The project is far too large to hold in one
head, and the cost of not looking is asking for work that is already done. It
is written so that any agent can take any seat, the coordinator's included
([`docs/context/coordinating.md`](docs/context/coordinating.md)).

**Every agent that works in this repository does these, unasked** (the owner,
2026-12-27: "self-perpetuating by any agent that touches this repo"):

1. **Before you search for, design or build anything, look it up there**, and
   point others at what exists rather than asking them to find it.
2. **Before each commit, update the index in that same commit:**
   - you built, finished, changed, paused or removed something others will use
     (a feature, tool, generator, test, place, creature, flag): its line on
     the subject page, with its state;
   - you learned something that would have saved time (a trap, "this already
     exists", "this document is stale"): one line where the next reader looks;
   - the owner gave direction on what or how we build:
     `docs/context/intent.md`, with the date and their words;
   - a stream started, paused, merged or finished, or a question for the
     owner was raised or settled: `docs/context/streams.md`;
   - something was agreed for later or dropped: `docs/context/roadmap.md`.
3. **The index says what is true now:** change the line, do not append a
   second. One or two lines, a state, a pointer.
4. **A git conflict inside `docs/context/` means two threads diverged on a
   truth.** Never keep both sides and never take one unread: find which is
   true now, write that, and say in your report what had diverged.
5. Run `python3 scripts/check-context.py` (the gate runs it): it fails on a
   pointer that leads nowhere.

6. **Components** (the owner, 2027-01-02): before building or designing, `python3 scripts/components.py find <word>` or read the
   list; when you make a piece, add its entry in the same commit: what it does and what it could support, in plain words.
   [`docs/context/components/README.md`](docs/context/components/README.md).

The whole procedure, with how to write an entry, is
[`docs/context/MAINTAINING.md`](docs/context/MAINTAINING.md). A change that
should have touched the index and did not is sent back. (The blind
playtesters are the one exception: they read nothing.)

Then read [`docs/design/README.md`](docs/design/README.md) — it is the map of
the design. The design documents are the specification; the code is meant to
match them, and when it does not, one of the two is wrong and both get fixed.

## Building a place, a creature or anything broad: the standards

**Unless otherwise instructed, anything new a person will load -- a place,
a creature, a section of the world -- is built and handed over to three
standards:** [`docs/design/level-design.md`](docs/design/level-design.md)
(L1-L13), [`docs/design/monster-design.md`](docs/design/monster-design.md)
(M1-M6) and [`docs/design/delivery.md`](docs/design/delivery.md) (D1-D7):
plan before building, a play check before handing over (every route walked,
`cargo run -p view --example camcheck`, `tests/spawns.rs`, the hunter for a
fight, screenshots from the fighter's own camera), and a report. **Unless
otherwise instructed, the summary after implementing anything says "I
followed these principles for this:" and names them by ID**, with a phrase
each on how, and any set aside and on whose instruction (D6).

Below are the rules that are load-bearing enough that breaking them has cost
real time more than once. Each has a test that enforces it, named in the rule.

## Aiming: there is one model, and you do not write a second one

**Everything that decides where an ability goes lives in
[`crates/sim/src/aim.rs`](crates/sim/src/aim.rs). Everything that intersects a
ray with a shape lives in `crates/sim/src/math.rs`. Nothing else in the
simulation may do either.** Enforced by `crates/sim/tests/one_aim.rs`.

The player's whole frame of reference is the crosshair, so the model is:

> One raycast, from the **camera** through the crosshair, ignoring anything
> behind the character model. It meets terrain, structures, and the ability's
> own max-range sphere. The first thing it reaches is what the player is
> pointing at, and the ability goes there.

**Bodies are not on that ray** — not other fighters, not the creature. It is
asking which *place* is under the crosshair, and a body is a thing standing in a
place, so the ray goes through it to the geometry behind. What a shot runs into
is a separate question, asked along the ability's own path by
`aim::first_along`. The creature is why: up close it fills the screen, the
reticle lands on its chest three metres up, and with it on the ray every
skillshot came out as a metre-long stub pointed at the sky.

Three kinds of skillshot start with that ray. Three more lines of effect do not —
they are pointed by something the player decided earlier (Racing borrows the
ray for a direction, but its start and its length were decided already). **Six in total, and
every one of them is a function in `aim.rs`:**

| Kind | Call | Rule |
| --- | --- | --- |
| Grounded | `aim::grounded_path` | Ground: cast exactly there. Max range: max range on the ground in the mouse's direction. If it travels, it travels from the character to that point. **No structure is ground**: the ray goes through the Elementalist's stones to the floor, for every placement including Raise. A stone under the crosshair must never move where something lands. **The Elementalist's own placements use `aim::grounded_kept`**: where she did not point down (max range, a wall), a floor a drop below her is not where the stone goes -- it comes back to her level (`aim::kept_up`). |
| Skillshot | `aim::skillshot_path` | Ground: that spot raised to the **middle of whatever stands on it** (`aim::standing_middle`, with the height from `aim::stands_at` — a fighter's, unless the crosshair passed through something shorter), because the floor is never the target — bodies are not on the ray, so a ground hit means "there". Anything else — wall, a planted shield (its top too: `aim::sight_for_attack`), monster, range sphere — the point of intersection exactly. **No structure is on the ray here either** (2026-11-03): a crosshair through a stone goes to the place behind it. Straight line from the caster, and that line is its whole reach. |
| Swing | `aim::swing_path` | A body moving: no raycast, reach off the body. Yaw is `facing`; pitch follows the camera, **with a dead zone while standing** — level through the first 45° below the horizon, exact above it, and the leftover past it. The camera sits above the shoulder, so looking at somebody at your own height is looking slightly down at them. In the air there is no shared floor to read that way, so the pitch is followed exactly. Standing, swung at something **shorter than a fighter**, it dips to meet it at the same share of its height a level swing meets a fighter at (`aim::stoop`); the body is `aim::swing_stands` -- the one the crosshair's ray passes through if it is in reach (`aim::stands_at`), else the **nearest body in reach along the facing**, so a level look at a gnawer one or two metres off hits it; zero where only fighters stand. A **one-armed** move leaves from that shoulder rather than the chest: `Move::hand`, declared in the table beside the shape, and `aim::across` is the only thing that turns it into a direction. |
| Behind | `aim::behind_path` | The skillshot's target exactly, but leaving from `aim::behind` -- a point `behind_back` behind her middle on the line from the target through her, `behind_rise` over it, and `behind_side` over the shoulder of the being whose force it is (light her right, dark her left, both dead behind) -- rather than her hand: the Dual mage's lance and chain (2026-11-04). Her magic is aimed at her and she dodges it, so it comes from behind her, narrowly over her shoulder, through where she stood. Only the end it leaves from differs; the crosshair picks the point the way it does for a skillshot. It was Overhead, a blast out of a disk over her head, from 2026-10-12. |
| At the mechanic | `aim::mechanic_path` | Where the class mechanic is standing. The player aimed when they placed it. Guillotine lotus only -- and with the shadow at her heel, `aim::lotus_path` throws it to the crosshair's ground spot first (2026-12-16). |
| Racing | `aim::racing_path` | From the stone the Elementalist is holding churning (her own feet if there is none), **flat toward the crosshair's spot on the ground** (the point `grounded_path` would land on), as far as the hold bought. The ray chooses the direction only: the place was aimed when the stone was raised, and the hold is the distance. Fissure, and the Air ball, which rolls the same way from where she raised it (its hold buys size, so only the direction is read). The Champion's Rush reads the same direction from his own feet (2026-10-13): a body is not an ability, so it is not a sixth. |

The rest of `aim.rs` -- twenty-seven functions as of 2026-10-02 -- are **not**
lines of effect. `aim::sight` and `aim::sight_for_attack` are the one raycast
itself, `aim::origin` and `aim::hand_origin` where a cast leaves the body, and
`aim::first_along` what a path runs into, and `aim::every_along` everything it runs
into up to a wall -- the Elementalist's two pushes, along a line `aim::through`
carries on to their reach (2026-10-18). `aim::pointing_at`
answers *is the crosshair on that thing*, which the Reaver's forward dodge asks
about her shadow. It points nothing anywhere, but it is built from the eye and
the look direction, so it belongs with the rest of them — the alternative is an
angle worked out beside the ability, which is the mistake below wearing a hat.
`aim::pointing_at_disc` asks the same of a disc on the floor, which is the Blood mage's blink
asking about one of her pools; a puddle is not a body's column, so it gets its own shape.
`aim::column_on_sight` asks which of several standing columns the crosshair's ray passes
through first, in front of what it meets: her spikes asking which stain they were aimed
through, so a stain is aimed at by its height rather than its disc (2026-10-14).
`aim::clear_between` answers *is there any straight line from this body to that
one*, which the same dodge asks second: the dash crosses to wherever the shadow
is unless nothing reaches it. It is ray-against-shape work in service of a
decision about where something goes, so it belongs here rather than beside the
dodge for exactly the same reason. `aim::kept_up` and `aim::kept_along` keep a
placement nobody pointed down at on her level, past an edge (2026-10-09).
`aim::planted_ahead` answers *where does a
thing go that nobody aimed* — the slab the Elementalist's Landfall drives out of
the floor, a fixed distance along her flat facing, because she is arriving rather
than pointing. Its move still declares a line of effect (a swing, for the slam
itself); this is the second thing the same move puts in the world, and written
beside the ability it would be a facing, a distance and a floor query sitting
next to a move, which is the mistake below in its usual clothes.
`aim::shadow_faces` and `aim::copied_swing` answer *which way is forward for a
copy thrown from somewhere else*: the Reaver's shadow out on the field turns her
swing to the nearest body in reach, keeping her pitch. The copy is still a
swing; this is only its yaw. `aim::look_onto` is the raycast run backwards —
*which pitch puts the crosshair on that point* — for anything that plays the
game rather than referees it: the sparring bot, and the Elementalist rehearsal.
A bot that aimed from its chest would be the mistake below, made by a player.
It takes the fighter's `aloft` and `clear` (how high its feet are off the floor,
which the camera's bubble reads, 2026-10-12): pass both off the fighter.
`aim::look_onto_closely` is the same, settled for as many rounds as a steep look
needs (`critcheck`, and the dev pack's hunter); the bot keeps its six.
`aim::stands_at` answers *how tall is the thing under the crosshair* — the last
body the ray passed through, which never stops it — and `aim::stoop` turns that
into how far below the shoulder a standing swing meets it: what makes a
knee-high critter hittable (bestiary A1, [`docs/design/critters.md`](docs/design/critters.md)).
`aim::line_clear` answers *is anything solid on this straight line*, which a pack
asks when it cuts a ring round a fighter, and `aim::room_along` *how far along one
before something solid stops it* -- a creature's charge lane, and how far its
spray may fly before a rock (2026-10-21). Critters are on `aim::first_along`'s
list with the creatures (A2). `aim::sight_clear` answers *can something at this
point see that one* -- `line_clear`, and no floor hazard that blocks sight
(smoke) -- which a creature's perception filter asks from its head
(`crate::perception`, bestiary P5). `aim::in_view` and `aim::in_view_of` (A5)
answer *is that point on this fighter's screen and not behind anything*: a cone
round the look, from the eye, then `sight_clear` -- the Veilstalker asks so it
never reveals itself off-screen. `aim::on_screen` is that cone alone, with
nothing asked about what stands in front -- for what the renderer draws over
everything, the floor markers (the Galewing's report). `aim::in_view_from` and
`aim::off_look` ask the same of a look a creature *remembers* -- where you stood
and which way you faced, a glance old -- and how far off it a point is: the
Veilstalker's decloak, and the report's thirds of the screen. A sight test
written beside a creature's brain would be the mistake below with the roles
swapped. `aim::underfoot_up` answers *which way is up for what a fighter stands
on* -- `+y` on the floor, the mounted part's own on a creature -- which is what
`swing_path`'s dead zone is measured against (bestiary A4, the Galewing).
`aim::blink_to` answers *where does a body sent along the floor stop* -- the
Dual mage's blink, short of the first thing its feet meet -- and `aim::settle`
*what does this point stand on*. `aim::shadowstep_to` answers *where does her
Shadowstep put her* -- behind the first body on the crosshair's line, further
for a cursed one, a creature's part found by a thin probe carried along the
line (`column_meets_quarry`), and along it as Phase goes with nobody there
(2026-10-12). `aim::standable` asks *is that footing* (not a
course's drop), and `aim::walk_toward` *how far toward it could she walk*: the
Reaver's send goes no further than that -- up no ledge, over no gap -- and is
refused if not one step is walkable (2026-10-10). `aim::chain_next` answers *where does a chain of lightning go next* -- the body nearest a point, within a reach, with nothing solid between, not yet struck -- which the Dual mage's storm asks from the cloud (`aim::overhead`) over the point that follows her a beat behind, and then from each body it struck (2026-10-12; the storm, 2026-11-04). `aim::hop_to` answers *where does the hop after one of the Dual mage's autos land her* -- a blink along the held direction, short of a wall, land she could not stand on or the place's own bounds, lifted by her lower bar (2026-10-12). `aim::flurry_dash_to` answers *where does the Flurry dash's run stop her* -- straight to the disk her blows struck, up or down, short of the first solid thing, inside the bounds (2026-10-13). `aim::rise_dir` answers
*which way does a drive up go* -- Gallows: to the crosshair's point within the
drive's length, held at least an angle above level (2026-10-18), and `aim::rise_to`
*how far*: to the middle of a fighter the crosshair is on, within the drive and
above that angle, and stops there (2026-12-16; bodies are not on the sight ray, so
it used to go to the sky behind him) -- and `aim::plunge_dir`
*which way does a dive go*: the look, held inside a cone round straight down
(the Plunge, 2026-10-12). `aim::twin_lance_path` carries the Dual mage's lance on from behind her to the
first thing that is solid (her ability, 2026-12-26). `aim::vise_path` answers
*where does the Elementalist's Vise run* -- from the floor under her to the
crosshair's spot, along the ground, to the first wall (2026-12-26). `aim::thorns_mark` answers *whose body do the Thorns take* -- the Blood
mage's ability: the first body, a fighter, creature, critter or bred animal,
on the crosshair's line, unless a wall or a shield comes first.
`aim::bear_lands` answers *where does the Bear's
paw come down* -- on the line of his swing, the floor ahead of him standing and
along the look in the air (the Champion's ability, 2026-12-26). `aim::lever_to` answers *where does the Reaver's Lever put her and her
blade* -- on the first body on the crosshair's line, as the Shadowstep finds
it: the quarry's plate (a cracked one near the point met), a fighter's near
side, a small body -- or across to the crosshair's point with nobody there;
`aim::lever_on_fighter` and `aim::lever_on_plate` keep her hold on one that
moves -- not down a drop (`aim::lever_follows`), `aim::lever_footing` keeps her feet somewhere she could be (in the
place, over no pit, nothing solid between) and `aim::lever_off` is where she
steps back to (2026-12-26). **Every eye `aim.rs` starts
from is `camera::eye_under`**: the eye held under a cave's vault, which the
drawn camera starts from too; with no ceiling overhead it is `camera::eye`.

Which one a move is comes from `Move::aim()`, **declared** in the move table so
every move has an answer, and printed in the `aimed` column of
`cargo run -p sim --bin frametable`. Inferring it from what a move leaves behind
is what let Fissure — a skillshot that races along the ground, by its own kit
entry — come out as a bubble seven metres in front of the body.

**The mistake this prevents, which has been made three times:** taking a ray
from the *chest* along the *look angle*. That ray is parallel to the crosshair's
and never converges with it, so the reticle sits on one thing and the ability
goes past it — by more the further away it is. If you find yourself writing
`camera::eye(...)`, `camera::eye_under(...)`, `look_dir()`, or a ray-vs-shape call outside those two
files, stop: the thing you want already exists.

If none of the six fits a new ability, **change `aim.rs`** rather than working
around it. A change there is true of every ability at once, which is the point.
The full specification is [`docs/design/aiming.md`](docs/design/aiming.md).

## The valley is one map: ask the terrain, never walk a table

Since 2026-10-09 the valley is one map of some forty places
([`docs/design/atlas.md`](docs/design/atlas.md)), indexed in 16 m tiles by
[`crates/sim/src/atlas.rs`](crates/sim/src/atlas.rs). **Any question about
the ground goes through `arena::Terrain`** -- `World::terrain()`, or
`scene.arena` -- and asks for the boxes near something: `near`, `around`,
`along`, or a query that already does (`resolve`, `ground_under`,
`relief_at`). Walking `arena.solids` yourself reads one place's own table and
nothing of its neighbours, so on the map it is wrong at every doorway;
`Terrain::solids()` is every box round the whole place and is for planning,
not for a body or a ray, because it is the expensive one.

Two more things that follow from it:

- **The world runs in the coordinates of the place it is in**, and moves into
  the next place's when the fighters cross (`sim::valley::open`). Every
  position the snapshot keeps is shifted by `World::shift`. **A new field that
  holds a position goes into `shift`**, or the first crossing leaves it a
  reach away; `tests/valley.rs` (`a_change_of_frame_changes_nothing`) is what
  catches it.
- **The renderer draws the map by distance** (`crates/game/src/stream.rs`), off
  one root at `-World::map_origin()`. Anything the renderer remembers between
  frames in world coordinates has to move when the origin does (the camera's
  focus does: `CameraRig::shift`).

**A box that moves is a drift** (`sim::drift`, 2026-10-22): where it is
is a function of the frame number and nothing else, so it is never in the
snapshot and never in `shift`. It is on the map (`Atlas::drifts`), raised
into `Terrain` near the fighters each frame, and it carries what holds on
to it (`World::carry_riders`); a lift, a ferry or a moving wall is one of
these, never a solid moved by hand. `tests/drifts.rs` holds it.

`arena::MAX_SOLIDS` (64) now holds only for an arena fought on alone
(`tests/arena.rs`); the town and the reaches have no cap.

**The ground between places is land** (`crate::valley::land`): a height
function, not a floor per place. Ground steeper than `terrain_steepest` is a
wall (`Terrain::on_land`, `too_steep_to_climb`), and whether a box hangs is
`Terrain::hangs` -- above the floor under it -- never `Solid::hangs`, which
assumes the floor is at zero. A reach's road, seams and crags are written in
map coordinates; trees, rocks, crags and cairns are made by
`valley::layout`. Every road and every room is walked end to end by
`tests/valley.rs`: a change to the land that leaves a way unwalkable fails
there.

**A fight's edge is its rim** (`arena::rim`, `Arena::rim`): land too steep
to climb, rising off the outside of its walls -- not a hedge, a thicket or a
cliff of boxes. Inside the rim the floor is exactly what it was, so a new
arena's edge is a rim, never a tall box; on the map the land holds a room's
rim up except at its own door (`tests/rim.rs`).

**A box is drawn as what it is** (`game::forms::form_of`): masonry, a
dry-stone dyke, cordwood, a log, a column, a floating island -- chosen from
its material and shape, built inside its box. The town's buildings and props
are tables in `sim::arena::hearth` that its collision is made from and
`game::town` draws from; a building is never a box drawn by its material.

## The Bulwark is not a mover: no movement section is built for it

**The Bulwark is not to be considered for any mobility section** (the owner,
2026-10-20): it is by far the least developed class and its movement is poor,
so no jump, gully, climb, wall-jump run or course is sized to its jump, and no
test asks it to finish one. A movement section is built for
`sim::class::MOVERS` -- the other five -- and a test that walks a route "with
every class" walks it with `MOVERS`, never `ALL_CLASSES`. Do not narrow a gap,
lower a ledge or add a catch so the Bulwark can make it, and do not add the
Bulwark back to a traversal test; where an older document says "inside the
Bulwark's catch", that is history, not a constraint. Its own fights, kit and
everything that is not movement are unchanged. Enforced by the traversal tests
themselves (`tests/waterfall.rs`, `heights.rs`, `spire.rs`, `deep.rs`,
`wood.rs`, `valley.rs`), which loop over `MOVERS`.

## A fight space is measured in moves, not metres

**A place to fight is sized against the classes, in their own units**
([`docs/design/fight-spaces.md`](docs/design/fight-spaces.md), the owner
2026-11-02: "everyone just stands in the middle ... the koth levels are just
tiny relative to each class's mobility options"). `sim::fightspace` works out
a **reach** (the movers' second-longest pointed reach, 25 m) and a **jump**
(their shortest full held jump, 3.9 m) by running the classes, and measures a
place against them: how much of it is out of reach of its middle, how many
levels a jump and a half apart, where its structure is, what in it moves you.
A new fight space, or a change to one, is checked with
`cargo run --release -p sim --bin fightspace` before it is looked at; spend
the 64 boxes on big shapes and let relief, updrafts and drifts
(`versus::Stage::vents`, `Stage::drifts`) do the rest. Enforced for every
versus stage by `crates/sim/tests/fight_space.rs`; every way a stage
promises (`Stage::ways`) is walked by every mover in `tests/versus.rs`.

## Bred creatures are two halves: a record in the snapshot, a body outside it

The bred creatures, the Underfall's 33 kinds and the Great Wood's (`crates/sim/src/breed/world.rs`,
[`docs/world/creatures/generator/into-the-world.md`](docs/world/creatures/generator/into-the-world.md))
are in the `World` as **eight `Live` records, a bit per kind that has died, their
wounds and two carcasses -- `World::bred`, at most the engine lead's 1 KiB ceiling (about 1,008 B used, 2026-12-28)** -- and
a dormant one is nothing but its row in `breed::homes`, a fixed map point, so it
has no position to shift. **The eight awake are the eight nearest a fighter**
(`Pool::tend`); a swarm is one record drawn as many (`world::swarm_of`). The derived half (the `Actor`, 31 KB, and the lean
`Brain`) is a pure function of the genome and the Oven, kept per thread by kind
and the Oven's edit count (`warm()` builds them when the Underfall is stocked),
and **every field of it that a step reads is overwritten from the record
first**, so the derived half is scratch: a field a step newly reads must be loaded in `load`, or a rollback diverges -- the warm test catches it only if the fight exercises that field. A rollback cannot tell whether it was warm. Waking and resting happen
in `advance` from fighter positions and the slain bits alone. Enforced by
`tests/bred_world.rs` and net's `ggrs_synctest`. **Hash the pool only when it
is stirring** (`Pool::stirring`), so no pin moves; a new field in a `Live` is
bytes against the 1 KiB, and a new position in one goes into `Pool::shift`.

## Tuning: every magnitude is a knob in the Oven

Feel numbers live in the Oven (`crates/sim/src/oven.rs`), are edited in the
running game with F7, and are baked to `crates/sim/src/tuned.rs`. A number
written straight into the code cannot be tuned or committed from there.
Enforced by `crates/sim/tests/knobs.rs`, which lists the handful of genuine
exemptions and demands a reason for each.

After changing the Oven's shape, run `cargo run -p sim --bin bake_tuning` —
`crates/sim/tests/oven.rs` fails if the committed file is not what the Oven
would write.

## The simulation is deterministic and float-free

`crates/sim` has no floating point at all, no dependencies, and no I/O: rollback
netcode re-simulates past frames and two machines must agree bit for bit. Fixed
point is `Fx`, 16.16. Enforced by `crates/sim/tests/no_floats.rs` and
`determinism.rs`.

Anything that affects gameplay belongs in the `World` snapshot — **including
animation clocks**, because a clip advancing on the renderer's own clock pops
every time a rollback happens.

## A frame costs what it is budgeted, and a frame never allocates

The simulation runs **more than once per picture**: a rollback re-simulates up to
twelve frames and saves a snapshot for each, inside the same 16.7 ms that still
has to draw. So per-frame cost arrives multiplied, exactly when the connection
is already struggling. One rollback burst gets a quarter of the frame, one
`advance` a forty-eighth of it, one frame of `view` an eighth. Enforced by
`crates/sim/tests/budget.rs`, `view/tests/budget.rs` and `net/tests/budget.rs`.
The sim frame is timed on the thread's CPU time (wall clock where there is none), so another thread taking the core is not counted, and `scripts/versus-check.sh` reports timing on its own line apart from the pins.

**Add to the `no floats, no deps, no I/O` list: no allocation.** A simulation
frame, and the whole path from snapshot to screen in `view`, must not touch the
heap — an allocator is a lock with a tail, and it is what turns one frame in a
thousand into a millisecond. That check and the 27 KiB cap on `World` (`SNAPSHOT_CAP`, `crates/sim/tests/budget.rs`) are the
ones that matter: they give the same answer on every machine, whereas the three
timing budgets run at 5–40x the measured cost and will only catch a change of
*kind* — an accidental quadratic, an unbounded scan, a blocking call.

The full reasoning is [`docs/design/architecture.md`](docs/design/architecture.md)
§"The frame budget".

**A table built the first time it is asked for is a frozen frame.** A map or a
derived body made lazily goes through `sim::lazy::table` (or `note`), and is
asked for where something is already loading (`lazy::load_valley`,
`breed::world::warm`). What is kept per thread is built again by each new
one, so the game steps the world on the main thread. Enforced by
`crates/sim/tests/cold_start.rs`, which counts what a frame builds.

**A pipeline compiled mid-fight is a hitch.** The GPU compiles a pipeline the
first frame something needs it, and in a browser and on macOS the frame waits:
the game seizes the first time each effect, fade or new kind of box is seen.
`game::warm` asks for every mesh-and-material combination as the mesh is made;
a new material type goes on its list. Enforced by `crates/game/tests/warm.rs`;
`--profile` prints every pipeline as it is asked for, and `--sync-pipelines`
makes any machine wait for them the way a browser does.

## Feel is a set of properties, not a vibe

`crates/sim/tests/feel.rs` holds the relationships that must survive tuning:
every attack punishable on block, risk scaling with reward, and so on. If one
fails, either it is a bug **or a design decision changed** — and then
`docs/design/feel-log.md` and the relevant kit document need updating too, not
just the assertion. Record what you tried in the feel log, including the things
you reverted.

## The browser build is the same program

`game` compiles for a window and for a canvas, and **the two differ in exactly
five things, each of which lives in a file that exists to hold it.** Where a
run's settings come from (argv, or the query string — `?dev` is `--dev`), where
a player's settings are kept (a file, or local storage) and where a panic can be
read are `crates/game/src/platform.rs`. How the peer is reached (UDP, or a
public broker and WebRTC) is `online.rs`.
Whether there is a checkout to commit a bake to is `bake.rs` and `hub.rs`.
Enforced by `crates/game/tests/one_platform.rs` (built and run with `-p manual`, so that it does not build the game), which fails on `std::env`,
`std::fs`, `std::net`, `std::process`, `std::thread` or `web_sys` anywhere else
in the crate.

This rule is here for a failure that is *silent in one direction*, rather than
for one that has cost time already. A `std::fs::write` added to a system
compiles for wasm32 perfectly well — `std` is there, the call is there — and
returns an error nobody reads. The feature then works on the desk and quietly
does nothing on the web, and the first report of it comes from somebody who was
sent a link.

Build it with `./crates/web/build-game.sh`; the reasoning is
[`docs/design/web.md`](docs/design/web.md).

## The overlay draws what the hit test uses

`state::hitbox` is the one description of an attack's volume, and the debug
overlay, the browser sandbox and the creature's exchange all read it. An overlay
that can drift from the rule it illustrates is worse than no overlay.

## The art direction is a crate with no engine in it

Colour, skies and palettes live in `crates/look`, which depends on `sim` and
nothing else. The rule is the same one `view` follows for presentation logic: a
thing that is a pure function from a few numbers to a colour should be callable
without starting a game, because that is what makes it cheap to look at.

It is cheap to look at because **there will not be a developer for this game
forever**, so the cost that matters is not the arenas that exist — it is the
next one. `cargo run -p look --example skies` draws every arena's sky in one
picture in under a second; judging the same twenty-three in the game is
twenty-three launches, and what you are judging is a gradient, which does not
need a game to exist.

The loop, in that order: **derive, look, tweak, fold back.** A new arena names
one colour and gets a whole sky from it. Somebody looks at the sheet. What they
change by hand is a tweak. What the tweak turns out to be *generally* true
about is moved into the derivation, so the next arena starts closer and the
tweak is deleted. A tweak that stays a tweak forever is a derivation nobody
wrote down.

There are four modules and they stack: `sky` is what is behind everything,
`palette` what a surface's colour is, `edge` where the accent and the outline
go, and `skies` the one table that gives each arena its sky — from which its
palette follows, so an arena that names one colour has a whole look.

**Judge a palette lit, never as albedo.** `palette::lit` is the renderer's
response curve, measured off a screenshot rather than guessed, and every swatch
on the sheet goes through it. The first version of the palette looked bright and
distinct as raw albedo and arrived in the game as a white wash with the
differences flattened out of it by the tonemapper's knee. A harness that does
not predict the screen is a harness that will be tuned against *instead of* the
screen.

`crates/game/src/sky.rs`, `crates/game/src/shapes.rs` and
`crates/game/src/paint.rs` are the Bevy half: a mesh, a material, a fog
component, and the vertex colours that carry the accent. Nothing in any of
them decides what a colour should be. `paint.rs` is the one material
everything standing still is drawn in -- the vertex colour, lit -- and its
shader is `paint.wgsl`. **A shader that fails to compile is silent here**:
the game has no log plugin, and the thing drawn in it simply vanishes from
the picture while its outline stays. A change to a shader is checked with a
screenshot, or with the logging build
(`cargo run --release -p game --features bevy/bevy_log`), which prints the
error.

**The brush is a primitive, never a search at the pixel, and never a
texture of the painting.** The painted looks (`--look`,
[`docs/design/painting.md`](docs/design/painting.md)) lay strokes on every
surface. A painting's brush is the same size on the *screen* everywhere
and anchored to the *world*, and two days of baking it into textures
(`look::strokes`' sheets, a texture a tile) read as flat shapes stamped on
the ground, because a texture fixes a stroke's size to the world. What
keeps the brush on the canvas for the cost of a particle pass is what every
shipped painterly renderer does: every stroke is placed once per tile
(`look::strokes::place`) and drawn as a quad, with the stroke's own inner
loop as its fragment shader (`crates/game/src/splats.rs`,
[exploration/0020](docs/design/exploration/0020_brush_splats.md)). The brush
worked out at the pixel (`paint.wgsl` `strokes_exact`, `--exact`) is the
reference it is measured against, a hundred strokes a pixel. What *is*
baked: the sheets, as the fallback (`--exact 0`), and anything that can be a
texture read without moving the brush off the canvas.

**Sound is the same rule, in `crates/sound`.** A sound is a function from a
few numbers the simulation already has -- a blow's weight is its impact
freeze, what it struck and how big that was, a telegraph is exactly as long
as its startup, a footfall is the floor's material -- to a waveform, and
nothing is recorded. `cargo run -p sound --example sheet` renders the whole
voice to WAVs and a sheet of spectrograms in a second; `crates/sound/src/cue.rs`
is the one place the simulation's transitions are read as sounds, and
`crates/game/src/sound.rs` only plays them. If you find yourself deciding what
something sounds like in the game crate, stop: it goes in a patch. The
reasoning is [`docs/design/sound.md`](docs/design/sound.md).

## A character is a script, not a file

Every class but the Bulwark is drawn by a skinned model,
`crates/game/assets/<class>.glb` (`game::models`), and **that file is built,
never edited**: `art/<class>/build.py`, run under Blender as a Python module
(`art/blender.sh`, `./scripts/setup-tools.sh art`), from MakeHuman's CC0
body. A class is a spec -- a body recipe, an outfit, a palette -- on one
builder (`art/lib/character.py`), and its clothes are cut with one set of
tools (`art/lib/wardrobe.py`); a fix to either is true of every class. The
joints are the game's twenty-one
(`view::skeleton`), named as `Joint::name` names them and set each frame from
the skin `apply_poses` solves, so a change to the skeleton is a rebuild there.
Judge a character lit, in the game (F6 walks round one up close;
`SHOT_PORTRAIT` for a screenshot). **The owner's rules for a character's
look and motion, and the recipe for painting one, are
[`docs/design/cast-look.md`](docs/design/cast-look.md): follow it rather than
rediscovering them.** The reasoning, what failed and
what is left is [exploration/0024](docs/design/exploration/0024_a_character_done_properly.md);
the commands are [`art/README.md`](art/README.md).

## Tools that are not on every machine

Four things this repository does need tools a fresh machine does not have: the
**browser build** needs `wasm-bindgen` at the lock file's exact version, a
**headless screenshot** needs Xvfb, a software Vulkan driver and ImageMagick,
**loading the built page** (`./scripts/web-smoke.sh`, which is how a change
to the browser build is checked) needs Playwright and its Chromium, and **a
desktop joining a page's room** (`./scripts/room-desktop.sh`, how a change to
`net::native` is checked) needs all of those and mosquitto.
`./scripts/setup-tools.sh web`, `shot`, `browser`, `broker` or `all` installs
them, once, and is the only place the steps are written. (`art`, which only
rebuilding a character's model needs, is there too.) A fifth, `desktop`,
is not a tool but the one system library the **desktop build** itself needs
on Linux: ALSA's headers, for the game's sound; a build error naming
`alsa-sys` is that. The Pages workflow runs it, and so does every cloud
session as it opens: `.claude/hooks/session-start.sh`, a session start hook
in `.claude/settings.json`, runs `setup-tools.sh desktop` when
`CLAUDE_CODE_REMOTE` is set and logs to `target/setup-tools-desktop.log`.

**If that hook is not needed, say so to the owner** (2026-10-21). Whenever it
is doing work for nothing -- the environment's own setup script already
installs ALSA, the image already has it, the desktop build no longer needs
it, or it costs a session more than it saves -- tell the owner in your
report, with what you saw, rather than leaving it running or removing it
quietly.

**Decide up front, install in the background, check before the step.** The
install is a cargo build of about ninety seconds and an apt run, so it is never
worth waiting on and never worth discovering late:

1. Before starting work, read the task for whether it will end in a browser
   build (anything touching `crates/web`, `platform.rs`, the manual's HTML, or a
   "check it in the browser") or a headless screenshot (anything that has to be
   *seen*: a clip, a material, a HUD change). If it will, start the install
   **now**, in the background, logging to a file:

   ```
   ./scripts/setup-tools.sh web browser > target/setup-tools.log 2>&1 &
   ```

2. Do everything that does not need it.
3. Before the build or the screenshot, read the log. The script's last lines say
   `installed`, `already installed`, or `FAILED:` with the exact command, and it
   exits non-zero if anything is still missing.
4. If it failed, run the build's own type-check instead
   (`cargo check -p game --target wasm32-unknown-unknown`), say in the report
   which command failed and with what, and say plainly that the browser build,
   the page load or the screenshot was **not** run. "This machine does not have
   it" is a report of a failed install, never a reason to skip the step
   silently.

**`--full` runs in a worktree of its own, on a commit, so the line may move while it runs**
(`--at <rev>`; `--here` for this checkout as it stands); its last lines say `TESTED <hash>`.
A browser-build change is checked by `./scripts/web-smoke.sh`: it builds, serves
and loads the page in headless Chromium, fails on any console error, failed
request or missing controls entry, and leaves a screenshot. Look at the
screenshot; a page that loads clean and draws nothing has still failed.
Without a flag it is the quick form: drawing is skipped in the steps that only
press buttons, meet in rooms or save a replay, and the page is a quick build
(20 to 30 seconds after a change; not the one published). `--full` builds the
published page and draws every step, and is what runs before anything goes to
main; the last lines say which form ran.

**Several places in one start**: `./scripts/places.sh target/p 'x,z[,y][@yaw,pitch];...'
[game arguments]` (`SHOT_PLACES`): to look at; a hand-over picture is taken from a start of its own.

**Never read a speed off a quick build.** The picture build (`game-bin.sh`) and the
quick page keep the compiler's half-done work, which runs the simulation at about
half speed (2026-12-27: all the tests, 554 s whole and 978 s so). `profile.sh`
asks for the whole build (`GAME_BIN_EXACT=1`); a reading of the page's speed is
of `--full`'s page.

## Nobody waits: a slow check is a fault, and somebody owns it

**The owner, 2027-01-02:** "The page test is a bottleneck ... The imperative should be in the repo to prevent
exactly this scenario: waiting on builds and tests instead of working, and consistent maintenance to prevent loss of
efficiency." The whole rule, with the table of every check's time and target, is
[Operational efficiency](docs/context/code-health.md#operational-efficiency). The short of it:

- **Nobody sits and waits on a build or a test.** Start it in the background and do other work. If there is no other
  work because a check holds the line, that is the fault, and it is fixed, not waited out.
- **A check that freezes shared work is a fault to fix, not a cost to pay.** A check that is voided by someone else's
  commit, or that asks the line to stand still, is run from its own worktree on the commit it names.
- **Every check has a measured time, a date, a target and a last-looked date** in that table. **A check over its
  target is reported the same turn, like a build over ten minutes** ("CHECK OVER TARGET: name, time, target").
- **Versions do not move by accident.** The compiler (`rust-toolchain.toml`, exact), the lock and the tool versions move only in a
  commit of their own that says why, republishes the library cache and reports what it cost: about once a quarter at most
  without the owner's word. Every cargo call is `--locked` (`scripts/cargo.sh` does it; `scripts/check-pins.py` is in the gate).
- **The engine seat owns the table.** When nobody is in that seat the coordinator holds it, and says so in its first
  report of the day.
- **The gate prints its ten slowest programs; someone must read them.** The seat reads them each day the line
  moves. Whoever adds a program to the ten, or makes one a quarter slower, fixes it or reports it in that change.

## Building: warm, small, and one at a time

A cold build of Bevy is 20 to 30 minutes, and four cores are shared by every
session on the machine. So:

- **Build through `./scripts/cargo.sh`**, used exactly like `cargo`. In a
  worktree it first takes the main checkout's compiled dependencies
  (`scripts/seed-target.sh`); only our own crates compile. What a worktree
  does have to compile it gives back, so a cold build is paid for once.
- **A new container is cold.** The session hook starts `./scripts/warm.sh`,
  which compiles every outside library in the background, 20 to 30 minutes
  once. `./scripts/warm.sh --state` first; until it says `warm`, only `-p sim`
  is worth building. `./scripts/clean-targets.sh` when the disk is low.
- **Never point `CARGO_TARGET_DIR` at another checkout's target:** cargo
  judges our crates by mtime, so it takes the other checkout's build for
  yours, and replaces its libraries under a running test.
- **`-p` the crate you touched.** No `game` build unless pictures are needed,
  and then through `./scripts/game-bin.sh`, which reuses a binary built from
  the same source; its header lists what needs no rebuild (the models,
  flags, `SHOT_*`). The screenshot, reel and profile scripts use it.
- **One cargo at a time, and `cargo.sh` sees to it** (2026-12-27): a build waits
  for the one before it, on the main checkout's `target/.building`, and lets go
  before a test or program runs; a gate waits for another gate. Put no `flock` of
  your own in front of it, and a short test no longer waits for a whole gate.
- **A build over 10 minutes is reported.** `cargo.sh` ends with a `BUILD
  ALERT` line: send it on the same turn. `./scripts/cargo.sh --report` gives
  today's build time for a report.

## Checks before you push

```
./scripts/cargo.sh fmt --all
./scripts/gate.sh
```

A compiler or clippy warning fails the gate, so leave none. `gate.sh` is format, every test (but the testers' tool's, `crates/play`, unless this
change touches `crates/play`, `eye`, `tend`, `hunt`, `regions` or `sound`, or `GATE_PLAY=1`: whoever merges runs
`./scripts/test-all.py -p play`), lint, the browser build's type-check and the
frame budgets, once each; its last line is PASS or FAIL. While working, run the
tests of what you touched: `./scripts/test-all.py -p sim --only combat,feel`.
**A test that takes a minute is a cost every session pays**: the runner prints
the ten slowest programs; look at them when yours is new there.

These are the only checks there are: they run on your machine, and nothing
runs them for you. The two workflows in `.github/` publish things and test
nothing: one the browser build to GitHub Pages, the other the Windows and Mac
launchers to their release. A green run means something deployed, not that the change is
good.
