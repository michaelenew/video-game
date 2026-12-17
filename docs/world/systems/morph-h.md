# Morph cut H: a meal is an event, a grown morph goes on, a part is easy to take

Worker H, 2026-12-16, from round 5 (`walks-05-drops.md`) and the owner: the
morph "should only be able to 'eat' every so often to prevent people spam
feeding it a bunch of easy monster parts, and it needs a discoverable way in
the underfall for the player to know to feed it."

## Pacing: blows, not damage

`MorphBlood` is now **blows landed on creatures** (90), not damage (120). Why
not simply raise the damage: damage runs thirty times as fast on a crowd as
on one creature. The scripted herd fight (`crates/play/examples/meals.rs`,
the lakestilts from the Lip) dealt 900 damage in about six seconds of a sweep
through the herd, and about 70 per blow; a boss in the same minute is a
fifth of that. Blows are what the fighter does, and are bounded by how fast a
class swings. A run of frames in which something was struck is one blow
however many it hit (`Play::struck`). The refusal and the four hunger steps
are unchanged, and still say "it fills as you hurt creatures".

Measured, one scripted fight with the herd (frames 1,726-3,260, 25.6 s of
continuous fighting, 39 blows, 91 blows a minute):

| Rule | Meals after the first, in that fight | Per minute of steady fighting |
| --- | --- | --- |
| before: 120 damage | 4 (frames 1,969, 2,507, 2,643, 3,368), 8.05 in `meals` | about 8 |
| after: 90 blows | 0 (39 blows is 43% of a meal) | about 1 (91 blows a minute / 90) |

So a herd is less than a meal, and a meal is about a minute of steady
fighting. The knob (Oven, morph) is one number if that is too long.

## Growth: why it stalled, and what it does now

`Morph::eat` grafts one part of the donor per meal until the morph *is* the
donor in every part a trophy can move, then nothing (a feeding that changes
nothing is returned empty). Two things made that arrive at once:

1. A morph that never ate an egg is hatched from the Gnawers (`formless`),
   and the lakestilts' and brackenmaw's parts, having no genome, were eaten
   *as the Gnawers*: the donor was the body itself, so there was never
   anything to graft.
2. Even with its own egg, growth was capped at 100% after four meals and
   nothing came after; the word "young" in `morph` stayed whatever it did.

Now: `Morph::tier` (not in the `World`). **A grown morph (growth full) whose
meal moved it nowhere visible passes a stage** (`Morph::mature`): its size up
by `MorphElder` (0.125), at most `MorphStages` (3) of them: *grown, elder,
great, ancient*. And a grown morph is pulled toward the creature it has eaten
most of (`Play::eaten`, `leaning`), not only this part's creature: "it leans
toward the lakestilts, which it has eaten most". `morph` says
`<stage> <kind>, ... stage 2 of 3; leaning lakestilts (6 parts eaten)`.
After the last stage a meal still lends its virtue and says "it is as grown as
it will get".

**Stopgap, marked in `play/src/morph.rs` (`STAND_IN`).** A species with no
genome is eaten as the nearest creature that has one: lakestilts as the
galewing, brackenmaw as the mantis; anything else as the gnawers. Each such
meal says so: "(The lakestilts has no body of its own yet: eaten as
galewing.)" **What the creature lead must supply: a genome
(`breed::archetypes`, a `CAST` row) for the lakestilts and the brackenmaw**,
and for the Sentinel, Warden and Gnats if their parts ever drop. Delete the
rows in `STAND_IN` as each arrives.

A walk past 100% (`MORPH_BLOOD=1`, `meals` example, hunger forced to see it):

```
meal 6: morph: grown formless, 6 meals, grown 100%, stage 0 of 3; leaning gnawers (3 parts eaten)
meal 7: ... It has grown larger. It has passed a stage: now elder (1 of 3).
        morph: elder formless, 7 meals, grown 100%, stage 1 of 3
meal 9: Pair 0 has become wing (wing); it can fly. ...
        morph: elder formless, ..., stage 1 of 3, flies; leaning lakestilts (4 parts eaten)
meal 17: morph: ancient formless, 17 meals, grown 100%, stage 3 of 3, flies; leaning lakestilts
meal 18: Pair 0 has become raptorial (strike); it cannot fly now.   (brackenmaw claws, as mantis)
```

## Taking a part, and feeding by name

- `KeepPartReach` (3 m; eggs keep `KeepPickup`, 1.2 m): `goto` leaves the
  fighter up to 2.5 m off the listed spot, so one `goto` takes the part
  (`a_part_is_taken_by_one_goto_or_by_take`).
- `take [name]` in a morph session (not the Novice's, which is unchanged):
  goes for the nearest part you can see (within 30 m) whose name holds every
  word, by `goto`, and says so. An egg only if named.
- `feed <n>` or `feed <name>` (`feed talon`, `feed lakestilts talon`). A
  name that is more than one thing says so; a part's name never matches an
  egg. **Every feed reply, eaten or refused, ends with the bag as it now
  stands**, so the numbers never shift under the player between two replies.
- An egg fed to a morph that has eaten restarts it, so it asks: `feed <n> yes`.
