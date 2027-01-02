# The focused week: is the first hour challenging, clear and compelling?

Owner direction, 2027-01-02. Scope: every stream, until the owner says the
week has ended. Read with [design intent](../../design/intent.md),
[fight feel](fight-feel.md) and [first job](first-job.md).

> I'd like this week to be focused. I want to confirm that gameplay of the
> first hour is challenging, clear, and compelling, and I have hit a delay in
> getting playtesters working on this.

> Knockdown seemed to me like a clear win on world experience, making hits
> feel more impactful, and on depth, adding a natural punish layer in PvP and
> PvM that shouldn't feel like it adds complexity.

> I do think that the moment of advancement, as in the RO or maplestory moment
> of achieving a new kind of gameplay for having achieved something, is a core
> part of the hook for the game. Same with the difficulty and diversity of the
> creature combats, exemplified in the underfall fights (for the basics of
> movement and attacking) and the first hunt (for the full kit), which should
> be implemented by hand tuning those fights to be engaging and challenging
> then adapting the creature grower algorithm to naturally produce the
> diversity we had to build by hand.

The owner accepted the coordinator's plan ("Your plan, as described") and gave
the coordinator the repository: "The repo is yours."

## The plan, in order

1. **Knockdown and recovery, kept small.** Finish the work on
   `codex/impact-recovery` ([branches](../branches.md)). A fallen body is an
   opening anyone can read without words, in both directions. Reject it if a
   beginner knocked down twice running has no real decision.
2. **Hand-tune two fights, then stop.** The Underfall crossing (movement and
   basic attacks) and the first hunt (the full kit, paced by openings), with
   knockdown in. The creature grower is adapted only after both are good.
3. **One advancement moment that lands.** Recruit to class: the new kind of
   play visibly out of reach before, earned by the hunt, felt in the first
   half minute after. References from other games are gathered first.
4. **Evidence without human testers, in three layers.** Blind walks with
   [varied tastes](../operations/affinities.md) (where a player is lost,
   stuck or cannot say what hit them); the prose rig's measures (dead time,
   fairness of failures, lines of text on screen); the owner's own play and
   [rating sheet](../../world/ops/owner-rating-sheet-2026-12-28.md). None of
   the first two establishes enjoyment. Human first impressions are spent
   once: hold them until the first two layers come back clean.
5. **Small owed items that serve the question:** the look of a turned blow, a
   picture for the cause of a fall, the two course instructions that
   contradict their own messages; a mark where a move or a thrown body meets a
   surface if it comes cheaply with a landing.

## The main focus, restated (owner, 2027-01-02, later the same day)

> I think the gameplay being challenging and fair, somewhat soulslike, and
> building to a worthwhile class acquisition as a reward is the main focus
> right now. Supporting that is the operational efficiency target (note I
> call it operational efficiency, not build and test, because I mean it to
> encompass everything that gets regularly run, and I don't want to miss
> something with an overly specific term). Everything else will read flat if
> there isn't a good foundation of gameplay in the fights, underfall,
> training grounds, and first hunt.

On the arrival at the camp, the same message: "Overall the intro to the camp
seems fine to me though. You can see it is a camp, you have perspective to
notice the major landmarks up front, and it is clearly the place to go." and
"For now I think call the intro piece good enough, with the terrain and
whaling fantasy work queued as the refinements we'd want to make next to the
arrival scene". So the east arrival stands as built; its first view, a ridge
and the land ships are [roadmap](../roadmap.md) §3, not this week. The
operational efficiency target is in
[code health](../code-health.md#operational-efficiency).

## Not this week

Packs and groups fighting together, the draw cost of eight animals, adapting
the creature grower, character creation, equipment, player abilities, more
hunts, the opening's art review, refactoring, the arrival's terrain and first
view, the land ships. Each keeps its place in the
[roadmap](../roadmap.md); none is dropped.
