# Offer 05 -- a Novice who dies is still a Novice; the morph kept; nothing forged

One head on `claude/world-systems` (see the message), with the line merged in.

## What is in it
1. **A Novice who dies wakes a Novice** (worker W). The rebuilt seat keeps its worn weapon
   and armour (with their wear) and its salves (`Carry::kept_through_death`); the fight's
   moments start again. Every rebuild a death goes through: the Underfall wake, hill and
   front respawns, a round start, a lost hunt (`woke_outside`). Tests: `sim/tests/novice_death.rs`.
   **The rig lead's `take_after_death` test pinned the old bug** (loot not offered, `take`
   refused `no_kit`); it now says the opposite, `after_a_death_the_novice_still_takes_the_loot`,
   agreed with the coordinator.
2. **The morph survives a restart and the valley trip** (worker V): the `Restart` and `Valley`
   words carried no morph; now they do, whole. Walking between places never lost it.
   **So does the Novice's kit** (worker Y), on the same paths and on the V key inside a valley
   place (`go_alone`), which turned a Novice in Hearth into a plain fighter.
3. **Wreck parts without a forgeable word** (worker V): a nameless `Take` has the sim find the
   nearest untaken wreck part in reach itself (`World::take_part`, `MorphSeat::taken`).
   **`Grant` is heard only in a developer's world** (worker Z, the engine lead's ruling):
   `World::dev`, set only when a world is made (`--dev`, tests), hashed only when set,
   carried through every rebuild; a Grant in a plain world changes nothing (`sim/tests/grant.rs`).
4. **The Edge finishes a creature at 1 hp** (worker V), through the same death a blow uses
   (`Monster::take_extra`, `pack::hurt`), so the part drops. Meals unchanged: 0 past the
   first by default, 4 fast, 1 kit.
5. **`take` says why it refuses** (worker X): bag full, out of reach with the distance, or
   nothing by that name. **`feed` says how near** the cage it reaches (the `morph_reach`
   knob, 3 m) and walks you there from up to 30 m; **one `take`** walks to a piece and takes
   it, though a pickup on the way wakes the walk (worker AA).

## Proof, run by the lead
- On 21c004ea: `cargo fmt --all` clean, `cargo clippy --workspace --all-targets` exit 0, `cargo test --workspace` exit 0 (284 result lines, determinism and synctest included).
- On 6d8cbfc4 (since then only `crates/play/tests` changed): `versus-check` PASS, 51 names,
  pins unmoved; walk 25's `score` "reproduced bit for bit"; World 25,440 B (sum of fields
  25,427). We added no bytes: `dev` and `taken` sit in padding. The +32 is the Creature lead's.
  Late join is the raw World, so unchanged by us.

## The blind walks (`walks-08-line-bred.md`)
- **Walk 26 (Haiku, the line):** a newcomer mostly understood it. The morph eats bred
  creatures: a lakestilt talon grew it toward flight. Three deaths to the Brackenmaw, each
  waking bare (fixed here, item 1). `take` refusals (item 5).
- **Walk 27 (Sonnet, c9e05c03):** it works. Three meals in ten minutes, fed by fighting the
  herd; no death; the Brackenmaw limps off when hurt. "Would I go on? Yes."

## What does not work, or is left
- A replay recorded in a developer's world fails its start check: `replay::Start` does not
  carry `dev` (about 13 literals to touch). Plain replays are unaffected.
- A Restart outside the valley (a hunt or arena) still drops the kit; Hunt, Arena and Versus
  trips drop the morph.
- After a Restart, wreck pieces not yet taken are gone and are not laid again (a death
  already behaves so). The owner's call whether that is intended.
- `obs` does not mark a part un-takeable while the bag is full. Walk 26's "nothing near" at
  1 m was never reproduced; a full bag is the likeliest cause.
- `take` re-walks at most 4 times when news wakes the walk.
- For other leads, from the walks: `goto` into the Brackenmaw and `do attack` looking down
  (rig); hits "from nowhere you can place" (creature, rig); a way up to the sky hole (Underfall).
- Survival evidence (recorded, not built): three deaths to one predator (walk 26); walk 27
  ended at hp 173 with every salve used, wishing to heal another way.
- No pictures: nothing drawn changed.

## Time
Workers W, X, V, Y, Z, AA, AB wrote the code (about 9 worker-hours between them). The lead
briefed, read each change, resolved one merge (Y with Z, both kept), wrote up the walks and
ran the gates.

## I followed these principles for this:
- D1 stages: each fix landed on its own branch and was merged after reading; the offer waited
  for the four failing tests.
- D2 a small whole: one head that merges the line clean.
- D3 the play check: two blind walks, per model, one on the line and one on the fixes.
- D4 load it: the release `play` built and run (walks, `score`).
- D5/D6 the report: this file, with what does not work.
- D7 promise card: not touched.
