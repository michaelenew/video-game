# The pool: animals that come back, several of a kind (plan, 2026-12-24)

Approved by the coordinator on the owner's word, agreed with the engine lead. **Not built.** It waits for the user's go-ahead in the creature lead's own session.

## The shape
- **A lair takes the place of a kind.** A table a place, 64 rows at most: kind, home, way in, group. Everything indexed by kind goes by lair: `slain`, `wounds`, `Live.kind` (becomes `Live.lair`), `Carcass.kind`, `RELICTS`, the Shelf's `run::FOES` and `CAST`, the lid homes, `drawn_in`, `MOST_DRAWN`; and `stream.rs`, `dens.rs`, `look/cover.rs`, `observe.rs`, the replay judge, `bredskin.rs`. The derived half (actor, brain) stays by kind.
- **Coming back:** a dead lair's two wound bits count sweeps of `World::frame`; alive again at three, 3 to 5 minutes, a knob. No byte.
- **Arriving:** put home if nobody's look finds the lair; else born at its way in, itself unseen at that moment, and walks home; else it waits.
- **Temper**, a const a kind: ignores, fights back when struck, hunts, comes up to you.
- `LIVE` 4 to 6 (Engine: 8 only if a `Live` gets down to 80 bytes from 108). Pool's ceiling 720 B.

## Engine's conditions
1. `slain` and `wounds` are one word for two places: clear them when the pool's place changes.
2. A lair is not free while its dead one has a record: to a `Carcass` first, and the sweep skips it until then.
3. The sweep writes nothing while `slain` is 0, or a pin moves.
4. A group wakes whole or not at all, and one being fought keeps its slots.
5. No group needs more than `LIVE`: asserted over the table.
6. In the renderer, memory between pictures goes by lair; meshes by kind.
7. "On nobody's screen" asks every player's look, and the way in is asked at the moment of birth.
- Tests: `ggrs_synctest` with two of a kind awake and one coming back during a rollback; warm against cold with two of a kind; a body killed and watched for ten minutes, never seen to appear; groups under `LIVE`. Send Engine the commit before the gate.
- The coordinator: a member not awake is never a statue. It is out of sight or drawn living. Measured by pictures from the path, not counts.

## Stages, an offer each
1. Lairs for kinds, one a kind, nothing seen to change; then `LIVE` 6 as its own commit.
2. Coming back and arriving.
3. Tempers, the table below, hunts and pictures.

## The fourteen, and the mix (47 animals; a swarm counts as one)
| Row | What you see | How they live | What it does to you | Animals |
|---|---|---|---|---|
| 1 | small long-legged runner | 2 groups of 5 | ignores you, bolts together | 10 |
| 25 | bigger than a horse, plated, six legs | 2 groups of 4 | one group ignores you, **one comes up to look at you**, slowly | 8 |
| 0 | mites, a swarm | 2 swarms | ignores you, eats your kills | 2 |
| 5 | glowing spiders, a swarm in the shallows | 2 swarms | fights back | 2 |
| 17 | furred, a sail on its back, spits | 1 group of 3 | fights back | 3 |
| 7 | large, eight legs, guards a den | single, far apart | fights back, or if you come to its den | 2 |
| 24 | the blind builder on its hill | single | fights back, or if you come to its den | 1 |
| 19 | crawlers, a swarm | 3 swarms | hunts | 3 |
| 3 | clings to walls, drops on you | single | hunts | 3 |
| 4 | large wader with a sail, lies in wait | single | hunts | 2 |
| 29 | large, horned, light magic | single | hunts | 1 |
| 23 | large, feathered, on two legs, stone magic | single, off the way | hunts | 1 |
| 11 | forearm-long flyer, long neck | 2 groups of 4 | **comes up to you, harmless** | 8 |
| 30 | the one that teaches the dodge | single, on the way | begins its flash as you near | 1 |

In shares: 34 in 100 ignore you, 17 fight back, 21 hunt, 26 come up to you, and the teacher. (Row 31, the fire animal, was swapped for 23: this is a place of stone and light.) Chosen for having a skin already (3, 4, 7, 17, 24, 25, 29), for being unlike each other in outline, and for magic (stone, light) and flight, so that what they drop differs ([drops-proposal.md](drops-proposal.md)).
**Not checked:** that eleven's flight and "coming up to you" look right, and that groups fit the ground beside the path. The other nineteen stay bred for other places; two of them (8 and 5's herds) live on the Shelf's plain already.

## Added since (the coordinator, by way of the engine lead)
- **How long a lair takes to come back is its own number**: a column in the lair table, how many sweeps go by for each of the three counts, over one knob for a sweep's length.
- **The Brackenmaw comes back when the place is entered again**, not by the clock.
- **Show the cost with six awake and fighting**: `tests/bred_cost.rs` prints four awake today, 20 us a frame and 90 us for a twelve-frame rollback; the budget of a rollback is about 4 ms.
