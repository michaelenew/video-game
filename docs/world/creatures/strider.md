---
status: final page, body and life only. No fight, no ride (the ride is a later phase; the two secrets set it up). Names are placeholders.
decided by: docs/world/decisions/0107_the_strider.md (page 1 base, page 2's mind), decision 0001 (the island casts the shade)
reads: world-engagement.md 2c; web-underfall.md; crates/sim/src/drift.rs; drafts/critique-strider.md
---

# The Strider

One animal. It is the level's clock, its landmark and its only moving ground. Metres throughout, against a
1.8 m player. Everything here is a function of the frame number: where it is, which foot is up, how far its
neck reaches. Nothing about it is saved.

## 1 · Size

| Part | Size |
| --- | --- |
| Shoulder / hip | 40 m / 34 m. The withers (hump) top is 44 m |
| Head | carried at about 60 m up when it walks; at full reach (the feed, section 6) 85 m |
| Neck | 30 m carried, 45 m stretched; a 4 m wide crest on top |
| Body | 70 m shoulder to rump, 18 m wide at the barrel, a skirt of flank folds 31 m wide at the lowest fold |
| Tail | 25 m, the last 6 m dragging. Nose to tail about 125 m |
| Legs | four pillars, 5-6 m thick at the top, 3 m at the foot; pad 6 m across. Legs stand 18 m apart side to side and 36 m apart fore and aft. Belly 28 m up: a player walks under it upright, in shadow |
| Gait | one foot at a time, four-beat. Each foot strides **24 m** a cycle, so a foot lands every **6 m** of travel. Nominal 4 m/s: a foot lands every 1.5 s, is in the air 2.4 s. It never trots |
| Turning | at most 2 degrees a second; most turns are made at stops. Its turns are wide and plain to see coming |
| Eye | 1.2 m across, dark, wet |

From the Lip at 1.5 km it is 2.3 degrees tall (head up) and a long low ridge with a hump at the front,
daylight under the belly and four thin moving lines in the daylight. The order of those lines is the first
thing that says it is alive. The ferns top out near 18 m (to be checked against the Understory's table): it
wades them as a cow wades grass.

## 2 · The lap

**20 minutes (72,000 frames), the shade's period.** The Strider's lap and the shade are one clock and one
knob in the Oven; a change to one moves hunts in the Underfall. **Lap minute 0:00 is the moment it arrives at
the Stem to feed.** **Clock zero of the game is lap minute 4:30**: it has just left the Stem and is a hill,
far off, walking away. The shade's leading edge reaches the Fallfield rub at clock 4:00 (lap 8:30), as
plan 2d's table has it. At clock 10:00 (lap 14:30) it turns at the shore toward the lake: the player at the
water sees it turn toward them.

**The lap length is fixed in a stronger way than a total: every stop's *arrival* is an anchor, the same
frame every lap in every temper.** What a temper changes is how long it stays after it arrives, and then it
walks to the next anchor faster or slower to keep the appointment. A body that stays long is the one that
strides on; one that leaves early ambles. Cadence stays between 1.25 and 1.85 s a foot (3.3-4.7 m/s), so
the swing never drops under 2.0 s (section 5).

| Lap min | Clock | Where and why | Stays (Easy / Even / Dwelling) |
| --- | --- | --- | --- |
| 0:00-4:00 | 15:30-19:30 | **The Stem. Feeds.** Climbs the worn talus ramp (the last stretch of the previous leg) to the terrace under the Shelf's skirt, and strips the sky-moss curtains with its lips. Torn moss rains on the Stem's foot, the first thing from above a player can pick up. Always dusk. The taps and the held neck are in here (section 8) | 220 / 240 / 260 s |
| 4:00-7:30 | 0:00-3:30 | Walks the Fallfield's edge under the Shelf's rim, scattering what has come down. 840 m | walk 230 / 210 / 190 s |
| 7:30-8:30 | 3:00-4:00 | **The Fallfield rub.** Leans its flank on the biggest bone hall (the bones are the Quarrymother's; she stands by it). The bones rattle and Tatterwings go up in a column that is not a skyfall: the first thing a player learns to tell apart. A shudder rolls front to back. The shade's edge arrives as it leaves | 50 / 60 / 70 s; walk to the Sinks 85 / 75 / 65 s (300 m) |
| 9:45-10:25 | 5:15-5:55 | **The Sinks. Listens.** Plants all four feet, lowers the head to the ground and goes still. The ground there is hollow and rings under a foot; the Swallowhog mounds mark it. It will not cross the karst: the path bends round it on solid rock a hundred metres out, the same road that is safe for a player | 30 / 40 / 50 s |
| 10:25-15:30 | 5:55-11:00 | Walks on through the Understory, the head going up into the canopy as it passes (Hangvines drop, Ribweavers' webs tear); leaves a road of flattened fern that closes over the next lap. At 14:30 it comes out to the Plunge shore and turns toward the lake. 1,218 m, at a stretch of 305 s | walk fixed by the anchors |
| 15:30-17:32 | 11:00-13:02 | **The drink, at the camp rock.** Wades to its knees and **kneels**. Not tempered: the same frames every lap (section 7). The herd, hunted or not, keeps its place | 122 s, all tempers |
| 17:32-20:00 | 13:02-15:30 | Back along the Plunge shore, passing about 80 m below the Lip with its withers about level with the ledge under the rim, then up the talus to the Stem. 594 m | walk 148 s |

Walking total 12 min 18 s over 2,952 m: exactly 123 cycles, 492 foot-steps; **every leg is a whole number
of foot-steps (a multiple of 6 m)** so every stop begins with all four feet planted. The path designer fits
the waypoints to that.

**Temper.** Each lap has one, by the lap number: lap 0 Even, 1 Dwelling, 2 Easy, then again (a player can
count them; the first lap of the game is Even). It sets the stays above and how it carries itself.
- **Even**: head at 60 m, a level tail, steady cadence.
- **Dwelling**: the head up near 64 m, tail raised; it stays long and strides on, cadence down to 1.3 s.
- **Easy**: the head low near 54 m, the tail dragging more; leaves early and ambles, cadence up to 1.8 s.
Nothing else varies: the path, the stops' order, the anchors, the kneel and the held neck are the same.

## 3 · The mind (page 2's, kept where the lap survives it)

- **The head leads the body.** The head turns toward the path two seconds ahead (up to 40 degrees), and
  the body follows. A player learns to read where it will go from the head. It is a function of the frame.
- **Stride irregularity is fixed per stride number**: each landing is off its even spot by up to 0.8 m along
  and 0.5 m across, and each cadence by a few percent, from a hash of the stride number. The offsets sum to
  zero over the lap. Prints are therefore a lattice with a slight wobble that is the same every lap.
- **It stops and listens** at the Sinks and **refuses hollow ground** (above), for a reason you can find:
  put your ear to the karst and it rings.
- **It notices** a skyfall column and the Sailwing's bone-crack by turning the head to them for several
  seconds. The body does not stop (a stop would move the clock). *Needs skyfalls and Sailwing visits to be
  scheduled by frame; if the engine lead cannot promise that, these two are cut, nothing else changes.*
- Cut: reversals, forks chosen by the shade, moods that change the path.

## 4 · What happens where it walks

**What flees.** Everything small and with feet, a hundred metres ahead. Drumbirds sprint straight (no
reason to swerve; it is not a shadow). Pebblepups freeze in the prints, then bolt. Slingpods fold, the
Bellfrog chorus drops. The Brackenmaw, Ringhounds and Husk leave its line and wait. **Only the Quarrymother
does not run**: she stands at the edge of its road facing it until it has passed. It is the one thing the
Strider steps around.

**What follows.** Tatterwings in a cloud over its feet (grubs, fern chaff, drowned Slingpods); Pebblepups
through the prints; Hookwings over the cleared road behind. The Mist-swifts go silent as its head crosses
the mist.

**What lives on it.** Motes ride its back in thousands; in dusk it is a moving line of light, its own spine.
Ledge-goats graze the rope-grass mane. Tatterwings nest in the flank folds and sleep on the rump at night.
Goats and wings on it are **drawn, scripted from the lap clock** (a few goats climb the fold stair at each
kneel, a few climb down at the next); they are not bodies in the sim.

**What it leaves.** A fern road 18 m wide, closing again. A dark road where Gloamgrubs go out under heavy
bodies, relighting in about two minutes. Chaff mounds where it drinks. And the prints.

## 5 · The prints and the four foot hazards

**Prints.** One per landing, 6 m across and a metre deep as drawn: dry dishes in the lit districts, wet with
tadpoles on the Plunge shore. They are decals, drawn from the same function, **not dug into the floor** (a
floor change per print is 492 cuts of the map; the floor stays flat and the hazard is the only thing real
about a print). Ground between prints is safe. **The prints are exactly where the feet will land:** the
lattice is the warning, readable before the first hit.

**Harm, in one place only: where a foot lands.** It does not steer round a player, look at one, slow or lift
for one. Its legs sweep nobody (a swinging foot is not solid and clears the floor by up to 3 m, and passes
over a head), its belly is 28 m up, its head is overhead or in the lake.

| Hazard | Rule |
| --- | --- |
| **Telegraph** | From the frame the foot lifts, the pad's place is marked on the floor: a pale ring and the foot's own shadow growing to a 5 m disc as it descends. It lasts the whole swing: **at least 2.0 s** (swing = 1.6 x cadence, cadence at least 1.25 s), 2.4 s nominal. Plus: the creak at lift, the rush of the air, the prints themselves |
| **The pad** | A disc of 5 m radius. Leaving it takes under a second for any mover |
| **The hit** | At landing, 6 frames: a **heavy hit, not a kill**, and a stagger, throwing the fighter to the pad's rim (at least 6 m from the centre). Oven knobs |
| **The ring** | The same landing throws a ring of shock to 12 m: a **stumble**, no damage. Running near is noticed; standing in a print is not |
| **Slots** | Four of the shared sixteen (`MAX_HAZARDS`), one per foot, raised only when a fighter is near. Each is at a function-of-the-frame spot, which is new: nothing places a hazard there today |

**The foot as a solid.** A planted foot's lower 10 m is a 6 x 6 column, solid **only during stance**, raised
once the hit window has ended and removed on the lift frame. It does not push anyone: `drift.rs` has no push
or crush, and this page adds none. So the column is **never raised while a body is inside its footprint**,
and the hit's throw to the rim is what keeps it from ever being asked to. A fighter on the pad at landing is
hit and thrown, not trapped. (If the engine lead would rather add a push, the 6 frames and the 6 m rim are the
numbers to give it.)

## 6 · Its signs before it is seen

In the order they arrive:
1. **Ground shake**: a pulse every cadence, felt in the camera from about 400 m, and a ring on the lake's
   surface from every footfall that reaches the shore.
2. **The small life** clears a hundred metres ahead, all the same way, over a lot of ground.
3. **Sky**: Tatterwings lift in a fan ahead and fall back behind it. A cloud of wings moving along the
   ground is not a skyfall and does not stand still.
4. **Sound, late**: a thump, then at 1.5 km its echo 4.4 s after the picture (the sound crate delays by
   distance); a creak; breath at the drink; the two taps (section 8).
5. **The road**: flattened ferns, a dark floor, and prints with fresh water.
6. **Gloamgrub dark patches** in a ring, a pad's size, every cadence.

## 7 · Its back as a place

Everything that is walked on is a **flat, axis-aligned slab on a path** (section 11). Surfaces that are
walked are joined by **steps of 0.5 m or less, with 1 m overlap**. The only exceptions are the **jump-ups**
named here: 2 m risers, never over 2.5 m, inside a first jump (3.9 m). Domed sides, a knife-edge crest and
2 degrees of roll are drawn, never stood on.

Heights are the footing at the stand-still pose, above the ground under it. u is metres back along the
spine from the centre of the withers; w across it. Each slab is a square.

| Part | Slabs | Top | Notes |
| --- | --- | --- | --- |
| **Withers** (highest place, the hump) | 4 squares, 12 x 12, at u = 12, 8, 4, 0 | 38, 40, 42, 44 | A stair of four **2 m jump-ups** up the rear of the hump, each tread 4 m deep. The mane hangs here as a handhold, drawn |
| **Saddle** (the open place; where a fight would be) | 6 squares, 8 x 8, two rows at w = +/-3.5, u = 18, 25, 32 | 36.00, 35.75, 35.50 | 15 m wide, 22 m long, level slabs stepping down 0.25 m a seam. Nest hollows are drawn |
| **Long back** | 3 squares, 8 x 8 at w = 0, u = 39, 46, 53 | 35.25, 35.00, 34.75 | A single row, 8 m wide |
| **Rump** | 2 squares, 10 x 10 at u = 60, 64 | 34.50, 34.25 | Tatterwings sleep here; the easy first landing |
| **Flank folds**, both sides | 5 squares a side, 8 x 8, at u = 24 | 26, 28, 30, 32, 34 | Tier k is 2 m higher and its outer edge 2 m further in than tier k-1: outer edges at w = 15.5, 13.5, 11.5, 9.5, 7.5 from the spine (saddle rim at 7.5, top 36). A stair of **2 m jump-ups**; the last meets the saddle (36 vs 34). The goats' route. Both sides are real, so a player coming from either side finds the same stair |

That is **12 slabs on the spine and 10 on the folds: 22 walked slabs.** Neck, crest, head and tail are not
solid in this page (the neck and crest are the ride's, later; the head never).

**Overlap at every heading.** Squares keep their axes while their centres turn with the body. At 45 degrees
two squares 7 m apart along the spine are 4.95 m apart along each axis: overlap 3.05 m, more than the 1 m
asked. Spacings above never exceed 9.9 m for an 8 m square, which is the 1 m limit at 45 degrees. The
two saddle rows (lateral 7 m apart) overlap 1 m at heading 0 and 3 m at 45 degrees.

**What it does to a player standing on it.** The back **bobs** 0.5 m peak to peak with the footfalls, the
fore half and the rear half out of step; the bob is spread evenly over the slabs so a seam adds at most
0.07 m to its 0.25 m step. It is carried forward at the walk, turned slowly (at 12 m from the centre a
2 degree a second turn is 0.4 m/s sideways, unseen). At a stop it is still and is the quietest ground in
the basin. A jumper off a slab keeps its speed (`drift.rs` gives it).

## 8 · The two secrets

**The way on: it kneels to drink at the camp rock, once a lap.** Not tempered: the same frames in every lap
(lap 15:30-17:32). Beats: 15:30 the **tremor**, the left foreleg's first fold and a groan, 20 s before; 15:50
the forelegs fold and the body goes down in 6 s; 15:56 it holds with its head in the lake for 90 s; 17:26
it rises in 6 s.
*The numbers that make it boardable.* Let R be the camp rock's top above the Strider's footing there
(assumed **10 m**, the Plunge lead's to confirm). The fore half goes down by **D = 24 - R = 14 m**; the hind
half by D - 3 = 11 m, so the back tips by about 2.5 degrees and every seam stays under 0.5 m
(0.25 down at rest, turning to +0.25 up; check it at every frame of the kneel). Then tier 1 of the left fold
stair, at 26 m at rest, is at **12 m: 2.0 m above the rock's top**, and its outer edge is **2.5 m from the
rock's edge** (the path puts the spine 18 m from the rock). **A 2.0 m rise over a 2.5 m gap is inside a first
jump of 3.9 m with 1.9 m to spare.** The stair then climbs in 2 m jump-ups to the saddle, now at 22 m. The
tiers never come within 2.5 m of the rock, so they cannot push a fighter on it; the window (tier 1 inside a
3.9 m jump of the rock top) is from about 15:54 to 17:28, some 94 s. If the rock is not 10 m, D moves with it
(R + 2 = 26 - D); D beyond 20 m means the rock is too low for the page.
*Learned by:* watching it at the lake (clock 11:00-13:00 on plan 2d's clock), the tremor, a goat on the stair.

**The way up: at the Stem it taps the shelf twice, then holds its neck still at full reach.** Every lap,
the same frames, no shade gate: the Stem's foot is always dusk (0001), so the shade says nothing there. Beat:
at lap 2:34 and 2:36 two slow nods, each ending in a dull knock on the Shelf's underside and a fall of moss
and flaring Motes; at 2:40 the neck goes up to its full 85 m in 6 s, and from 2:46 to 3:26 (40 s, a long
breath) the neck is perfectly still, the only thing in the basin that is; it comes down by 3:40, before the
earliest departure (3:40, Easy). The watcher learns the two taps as the cue. A miss costs a lap, 20 minutes.
What it opens is the ride phase's: this page sets only the frames and the fact. *Open: the Shelf lead's
answer on how the Shelf meets that reach (the underside within 85 m of the Stem's terrace, at one place).*

## 9 · Built inside today's limits

- **A frame function, zero saved bytes.** `pose(frame)` is the whole animal. The lap is `frame % 72_000`,
  the lap number `frame / 72_000`; nothing is in `World`, nothing is in `World::shift`, because every
  position is in map coordinates and passes through the origin the way drifts do (`d.moved(o)` in
  `carry_riders`). A rollback re-evaluates the same function.
- **Integer only.** 16.16 fixed, the sim's own sine table, hashes of integers. No floats.
- **Near a fighter (within 80 m, `drift::near_reach`, measured to each box as it is now, not to a swept
  box):** raised into the terrain: the 22 slabs, 4 stance columns, 4 hazards. 30 items.
- **Drawn only:** the head and neck, tail, belly, swinging feet, mane, skin, folds, breath, the prints, the
  road, the wake, the Motes, the goats, the wings, the ferns leaning, the shadow disc's softness. The head and
  neck turn from the frame and the notices, never from a player, so two machines draw one face.
- **Far (everything else):** the renderer calls the same `pose`; the sim computes nothing.

## 10 · For the developer

**The function.** `Strider::pose(frame: u32) -> Pose`.
Inputs: the frame. Outputs: path distance s; position and ground height; heading (fine, continuous);
temper; the four feet (phase: stance, lift, swing, land; the print index; where it lands); head yaw and
height (60/54/64 carried, 85 held); neck reach; the kneel depth D (0 to 14 m) and hind share; bob offsets;
the stance flags; the event frames (lift, land, tap, tremor, kneel, rise) for sound and the picture.

**The slab path.** A drift today is one box between two stops, with `near` measured on its swept box. A
Strider drift is a box whose centre is `pos(frame) + R(heading) * (u, w)`, side as in section 7, top
`ground + height - kneel - bob`. **It needs: a path kind of drift (the box a function of the frame, like
the others), `near` tested against its box on this frame (a swept box of a whole lap would be near
everyone), and `step(frame)` from the frame before for the carry.** It stays axis-aligned (squares, no
yaw) and its motion is 4 m/s plus 1.4 m/s of turn: `carry_riders` already handles that.
**A check to write:** over a whole lap, in every temper, sampled every few frames, any two slabs that
overlap on a walked surface differ in top by 0.5 m or less, apart from the declared jump-ups; and at 45
degrees heading each seam overlaps 1 m or more.

**The hazards.** Four records from `pose`: centre (the foot's landing point for its next landing), the
telegraph start (the lift frame), the hit window (6 frames at landing), radius 5 m, ring 12 m, throw to 6 m.
A hazard at a function-of-the-frame spot does not exist yet.

**Sounds** (the sound crate reads the events, never decides them): footfall thump (weight from the pad's
mass; delayed by distance), the lift creak, the swing's rush, the tremor groan, the kneel's long fold, the
two knocks, the neck's silence, the breath at the drink. The drawn form (skin, folds, mane, face) is the
Picture lead's; this page gives it sizes, a pose and event frames, not a look.

**Asked of others.** Engine lead: the path drift and its `near`; function-of-frame hazards; whether to add a
push (this page does without). Underfall lead: the lap clock knob; the adjacency (Stem, Fallfield, Sinks,
Plunge, Lip); the camp rock's top (R). Shelf lead: the reach at the Stem. Plan on the Lip's height: the
pass under it assumes a ledge near 60 m.

## 11 · Cost

- **Per frame, far from every fighter:** one `pose`: a lap lookup, a leg lookup, four gait phases, a head
  turn: roughly 30 sine and fixed-point steps, a few hundred integer operations. No allocation. Nothing at
  all in the sim if nobody is within 80 m of a part (the renderer does its own `pose`).
- **Per frame, near:** `pose` plus 22 slabs, 4 columns and 4 hazards, each a few multiplies and a table
  sine: some hundreds more integer operations, in fixed-size arrays; raised into the terrain only while
  within 80 m of a fighter. No heap, no `World` bytes, no new species (it is not a `Monster`).
- **A rollback of twelve frames** costs twelve evaluations. This has not been measured: it should go in
  `crates/sim/tests/budget.rs` once built, which holds the 26 KiB `World` cap and the heap check.
- The larger cost is the picture, and a different lead's.
