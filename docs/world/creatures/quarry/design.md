# The quarry: a design (2026-12-26)

**Nothing here is built**, but for two pictures made by trial code that is not merged ([trial.patch.txt](trial.patch.txt)).
Answers the coordinator's six questions, and what Systems and Engine asked of it.

**In one line.** It is one animal on one line, about a kilometre long. The generator says what it is made of; a number says how far along the line it has got; only its last 45 metres, the tail, are a fight.

| The generator's own body, unchanged | Its segment and taper laid along a curve |
|---|---|
| ![](generated_today.jpg) | ![](tail_trial.jpg) |

## 1. Can the generator make it?

**Mostly, today.** Asked for no limbs, plates, a ridge and a burrower's life, it gives a chain of eleven segments, 7.4 m thick, about 28 m long, tapering to a tail, 5,629 health. It brings its own moves: a lash, an eruption (67 frames of warning), a breach and dive, a burrow.

**It lacks four things:**
1. **Length.** Its longest body is 36 m, and a body may have 48 parts.
2. **A bend.** Its chain is straight. It cannot lie along a path or arch out of a hole.
3. **Plates.** "Plated" is a look and a hardness, not pieces that crack and come off.
4. **A place in the ground.** Under the floor it is simply not there.

So the generator keeps what the animal *is* (thickness, taper, hide, colour, spines, the timing of its blows), and one new thing, a **line animal**, says how it lies.

## 2. How it moves

Every part follows the same line, head first, as a train does. The line is Underfall's: trail, run, body. **The state is how far the tail's root has come along it.** Where every other metre of the animal is follows from that.

- **Hidden:** its back is 2 m under the grass. The ground may swell; nothing breaks.
- **The tail up:** the last 45 m leave the line and arch over the ground: burst, sweep, rear, slam, held, running ahead of the cart, dive. Each is four points of a curve over time, as in Look's film, so the film's staging carries over.
- **The body up:** a front runs out from the root and what it passes rises, a third of its thickness showing at first, more as it heaves. **At about 20 m a second, 35 in a burst:** faster than that Engine's ground is thrown and not lifted, and what should be a back coming up through turf is a spray of earth (the film's end speed was 359). One front would take 48 seconds for 970 m, so the line is cut in five stretches of about 200 m, each starting two seconds after the one before it, nearest the tail first: the rise still runs away from the tail, and the ring is closed in some 18 seconds. The starts follow from one clock, so they are no bytes.
- **On the run** the tail goes at 21 m a second, well over the 11 at which its hump is lifted: so it throws the ground and leaves a furrow, which is what the script asks for. In a fight people stand in, it should keep under 11.

**Thickness:** 5 m at the root and 1.2 at the tip, as filmed. The body grows to **24 m thick from 400 m on.** Underfall's plan allows 12; from the cart, 155 m away, that would look like a hedge. 24 needs 26 m of the 55 m of rock.

**What it tells the ground each frame**, for each stretch near the surface: from where to where on the line, half its thickness, how deep its back is, how fast it goes along and up, and whether it is through. Engine's questions:

| | |
|---|---|
| Does it steer? | It runs a line set beforehand, so its way is known a whole body ahead |
| How big is the lift? | Tail: 4 m high, 22 wide is right. Body: about 0.6 of its thickness high and 2.5 of it wide, so up to 15 by 60 m |
| How fast? | 0 to 21 m/s along the line; the body rises at 20, in five stretches. It stops when held. It never turns back or crosses itself |
| Does the ground settle? | Over the trail, yes, as you have it. Where the back came through, it stays open |
| Where does it break through? | At the tail's root: a hole 12 m wide at (90, 385), then a slot 8 m wide along the run as the root is dragged. Along the body: wherever the front has passed |
| Thrown earth? | The quarry asks only for the ground's height. If a clod hurts, a little, and it is the quarry's hit |

## 3. The parts a fight needs

**Plates.** Fourteen segments, one back plate each, each with its own health.

| State | How it gets there | What it means |
|---|---|---|
| Whole | | blows do little |
| Cracked | half its health gone | the crack takes a blade |
| Open, nought to one | levered or held open; it closes again in about 3 s if nobody keeps at it | blows inside count fully |
| Off | broken while open | **the socket shows: an iron holds** |

The five moves are a fast way through, not the only one: anybody's blows can crack and break a plate, slowly. That is what makes it a fight later.

**What Systems can ask of it:** where plate `n` is, which way it faces, its state and how open; where its socket is, if it has one; whether it may be held, and hold it; and where a line is fast, how fast and which way that point goes, and how hard it pulls.

- **Held:** only when the tail is down, within 4 m of the ground. It bucks, and each buck takes from the hold. It tears free after 5 s at most (the film holds it 4.6), and cannot be held again for 10.
- **Pulling and tiring:** a taut line slows it and takes from its wind; so does every buck. Fresh it runs at 21 m/s, spent at 6, and then it dives. The drag ends because the animal is tired, not because the film says so.
- **Pain:** irons and blows inside a plate add up. Past a mark the whole body rises and the tail comes down **across whatever holds the line**. In the intro that is the cart, and the ground.

## 4. What it costs in the shared state

Its own record, not the animal pool: a pool animal is 116 bytes and has one place to stand.

| | Bytes |
|---|---|
| Which line, how far along, how fast | 7 |
| How far the body has risen (one clock for all five stretches) | 2 |
| The tail's move, its frame, its aim, and the move it blends from | 10 |
| Fourteen plates: health, and how open | 28 |
| Hold, wind, pain and where it hurts | 9 |
| Chance, whom this blow has struck, flags | 10 |
| **In all** | **about 66** |

736 bytes are free today. Systems asks about 120. **Together under 200**, which still leaves room for the pool's 216 if the owner says yes to it.
Time per frame is not measured. The tail is about as many boxes as one bred creature; of the body only the stretches near a fighter need to be solid.

## 5. The pictures

Both are from the fighter's own camera, in the Underfall, 30 and 34 m off. On the right one back plate is left off to show a socket; from there it hardly reads. The colour is the generator's pale mauve, not chosen. No ground breaks. It does not move.

## 6. Options, my pick, and doubts

| | For | Against |
|---|---|---|
| **A. A line animal, built from the generator** (my pick) | true at any length, 66 bytes, the film's staging fits, later quarries come from other genomes | a new kind of body: hits, climbing on it and aiming must learn it |
| B. A hand-made creature, as the Sandmaw is (11 m) | every tool exists | at most 48 parts, fixed poses, one animal and never another |
| C. Several pool animals in a row | nothing new | five or six records for one tail; they would come apart |
| D. The tail real, the body only drawn | cheapest | nothing to stand on or be thrown by when it rises, and the owner asked for a fight that could be played |

**Unsure of:**
1. **Whether it is a fight.** One tail on a set line can be dodged and hit. Whether hunting it is fun is for a trial with a stand-in cart, before the body is built.
2. **Standing on it.** A Champion on a bucking tail is what the owner will want to try. I would first make it something you can hit, then something you can stand on.
3. **Free steering.** A later hunt may want it to choose its way. That needs a remembered path, about 330 bytes more; the rest of the design would stand.
4. **24 m thick:** Underfall must agree, and Engine must be able to lift 60 m of ground across.

## Order

1. The tail alone on flat ground: rises, sweeps, slams, can be hit; the plates. *Pictures, then hunts with five classes.*
2. Hold, irons, pull and tiring, against Systems' cart.
3. The line, and what it tells the ground, with Engine's rule.
4. The body rising.
5. A skin and colours, with Look.
