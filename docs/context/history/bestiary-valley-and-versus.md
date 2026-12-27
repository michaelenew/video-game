# The bestiary, the valley, versus and the first opening, 2026-09-30 to 11-03

Back to [history](../history.md). All of this is BUILT code that still runs. As **direction** for the new
world, the valley is scrap (2026-12-26) and the creatures are proofs of mechanics (2026-12-06).

## Monsters (09-12, then 09-30 to 10-02)

- The Ridgeback, "a monster you fight by climbing it", came first (09-12), rebuilt and made dangerous through 09-26.
- Ten more were built from the [bestiary](../../design/bestiary.md) in two days, with species as tables, critter
  packs, hazards, falls, trophies and tempered rematches. The builders' own decisions wait for the owner by ID in
  [review.md](../../design/review.md).

## Friends, courses, looks (10-03 to 10-08)

- Rooms from a link, then an Esc menu to make and join them; online with no input delay (10-06).
- Jump courses: built to a search's envelope, then hand-authored "to be played" (10-04; [courses](../../design/courses.md)).
- A sky and palette derived per arena (10-06); forms (what a box is drawn as) and derived sound (10-08).

## The valley (10-08 to 10-23)

- 10-08: the valley and a haven town, Hearth, "a world to climb with a friend", where the game starts.
  10-09: one map of places with distance loading; the land became a height function ([valley](../../design/valley.md),
  [atlas](../../design/atlas.md)).
- 10-15, 10-16: Spire, Great Wood, Deep, High Plane, creatures roaming ranges; wall slides, wall jumps, ledge grabs.
  **Vines removed** (owner: "the vines are just awful to get stuck in").
- 10-22: moving stones; creatures out of rooms and onto the land.
- 10-22 to 10-27: the sleeping-dragon mountain, reshaped a request at a time until it was laid out to be seen
  from the High Plane ([valley](../../design/valley.md) §1f).

## Painting and characters (10-14 to 10-22)

- The owner asked for a brushed, painterly look, naming Guild Wars 2's concept art. It was made the default and
  then made opt-in the same stretch because it cost too much ([painting](../../design/painting.md)).
- Characters became skinned models built by script ([0024](../../design/exploration/0024_a_character_done_properly.md));
  the owner's rules for the cast were written down on 10-22 ([cast-look](../../design/cast-look.md)).

## Scale and netcode (10-03 to 10-22)

- Checksum regions for an open world, built and brought onto main 10-14 ([regions](../../design/regions.md));
  eight fighters build and run.
- 10-22: rooms you can join and leave mid-fight, versus lobbies, input delay 2 by default. The owner asked again on
  12-23 for players to "freely enter and leave a room"; [0045](../../design/exploration/0045_rooms_you_come_and_go_from.md)
  records what still failed then.
- 10-23: networking "like an MMO" measured and laid out, not built ([0029](../../design/exploration/0029_networking_at_scale.md)).

## Crossbreeding, roaming, tutorials (10-18 to 10-23)

- A creature as a genome, built, crossed and reared, with eggs and a "morph" companion fed on trophies
  ([0022](../../design/exploration/0022_crossbreeding.md)). This became the base of the creature generator.
- Creatures that chase out of their range and survive the map changing frame ([0023](../../design/exploration/0023_roaming.md)).
- Tutorial halls, one a class (10-23; [tutorials](../../design/tutorials.md)).

## Versus and fight spaces (10-21, 11-02)

- Knockback that grows through a round; floating duel stages; King of the Hill.
- The owner, 11-02: "everyone just stands in the middle and spams abilities". Fight places are now sized in the
  classes' own moves ([fight-spaces](../../design/fight-spaces.md)).

## The first opening (10-29 to 11-03), superseded

The owner, 10-29: "Nothing in the game today has the right substance that I am looking for." Models were Dark
Souls' first minutes: "the cards were stacked against you from the start". A prison, a climb and the Warden:
a first blockout failed the level standards and was replaced by the Warden's keep on 11-03
([opening.md](../../design/opening.md), `--arena warden`). The 12-06 world plan started over.
Still worth reading there: §0-§3, why a dull valley and a medal panel were not the hook.
