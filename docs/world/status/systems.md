# Systems lead — status

Seat made by the owner 2026-12-16. Owns: the Novice, looting, whether a
survival subsystem is needed, the morph's evolution (eats only every so
often; the Underfall shows the player it is fed). Branch `claude/world-systems`.

## Running

- Cut C merged here (3299970d, head f6e13cc9): `start underfall novice-c`.
  Bare Novice = full sword, one swing a second; spear 45 / maul 26 landed
  blows; salve +350, carry 2, four places; the wagon is heard from 120 m
  and named in `start` and `obs`. Mend is in the SIM as an input word
  (`Travel::MEND`, free credit byte 0x1E, applied in `World::step`) and
  replays bit for bit -- touches engine ground, to be flagged at the offer.
  Armour soak still applied by `play` (plan: two more free input words,
  worst case 8 B; not built). Worker's checks: fmt, clippy, 2499 tests,
  versus-check 51 + TIMING OK; World 26,400 B unchanged.
- Round 2 done (`walks-02.md`): C holds (0108 addendum). Worker D
  (Sonnet): cut A and B out, `take <name>` and the cheap `obs` wishes, and
  armour soak into the sim by spare `Travel` words (own commit; asked the
  coordinator to clear the engine ground). Branch `claude/world-systems-d`.
- After D: worker E puts `--novice` into the game for the owner (Novice
  body, the wreck's pieces as stand-in shapes, take/mend keys). Then offer.
- Morph cuts built (`claude/world-systems-morph` ba4364b2; checks green,
  0 bytes; not merged here yet). X: found under a crate; eats once per
  30 s; cue = the morph "nosing at your pack" when hungry; feeding gives
  its look only. Y: found in a cage that rattles at a carried part;
  feeding frees it; eats again only after 120 damage dealt to creatures;
  a meal lends the part's virtue 45 s (ward 30 % / edge 40 %).
- Round 3 (morph) done, `walks-03-morph.md`; decision 0109: Y's rule (eats
  after the hunt). Worker Z (Sonnet): X out, Y made legible (refusals say
  why, hunger rises visibly as you fight), virtue's bytes estimated.
  Branch `claude/world-systems-morph-z`, `start underfall morph`.
- NOTE: `target/release/play` in the main tree is the morph branch's build
  right now; rebuild from this branch before any Novice walk.
- Share (coordinator, 2026-12-16): at most 2 Sonnet + 2 Haiku at once.
  Haiku for blind walks and chores; Sonnet builds and judges.
- Full `cargo test --workspace` on head 6ea882c3+: passed (246 result lines, 0 failed, exit 0).

## Done

- Brief 01; cuts A (148b100f) and B (3c711090), both on this branch as
  `start underfall novice-a` / `novice-b`; four blind walks
  (`docs/world/systems/walks-01.md`), decision 0108.

## Decided

- Looting is equipment that changes your clicks, plus a carried mend
  (0108). B's lend clock is dropped.
- Survival subsystem: not needed yet (0108) — walkers asked for healing,
  which a mend answers; nobody asked for hunger or cold.
- Novice movement floor (coordinator): walk, 3.9 m held jump, at most one
  plain dash. Both cuts: walk 7 m/s, held jump ~4.0 m, one dodge (3.5 m in
  A loosely, 7.4 m in B; C measures it once).
- Coordinator (2026-12-16): input words for MEND/armour are fine for trial
  builds on this branch, NOT for the line. Before the offer: a bytes plan
  for the Novice's kit in `World` (worker D writing
  `docs/world/systems/bytes-plan-novice-kit.md`), reviewed by the engine
  lead with the input-word commits; if small, the offer carries the real
  thing (sim refuses what is not held). `--novice` may ship on this branch
  first for the owner.

## Next

- Blind walks of the morph cuts X / Y once built (Haiku + Sonnet).

## Needs from other seats

- Rig: (1) `do dodge` ends after 2 frames; `raw x+dodge 6` gives the real
  21-frame dodge. (2) `goto` walks testers into the Brackenmaw (4/4 walks):
  a way to keep clear of a named creature. (3) `obs` lists loot only on
  screen. (4) `score` says DOES NOT REPRODUCE for anything `play` applies
  outside the sim (our armour/mend, until C's plan lands).
- Rig: (5) a Haiku tester saw 'ip_reminder' blocks inside `play` tool
  results (walk 12); probably not the game's -- worth a look.
- Underfall (answered 2026-12-16): rubble stairs up the Lip's five 9 m
  terraces, rises of 3 m or less, at least two places, on the way. Their own
  wreck hulk stands at about (-37,88) at the debris foot. Our loot and cage
  tables sit at the Lip behind the spawn; when the place lands, the loot
  moves to their wreck (a Need on us, not them).
- Underfall (was): 3/4 walkers were pinned under 6-9 m walls and could not get
  back up to the wreck with a plain jump + dodge (walks 1, 3, 4).
- Engine: clearance to use spare `Travel` credit bytes as input words
  (`MEND` 0x1E built; armour next), 0 World bytes -- asked via coordinator.
- Creatures: the Brackenmaw shadows a Novice that will not fight at 1-7 m
  for ~16k frames and never ends its hunt (walks 4, 5, 7: every death).

## Open questions for the owner

- None blocking. (0108's survival call is provisional; the owner may
  overrule it.)
