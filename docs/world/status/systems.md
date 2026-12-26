# Systems lead — status

Seat made by the owner 2026-12-16. Owns: the Novice, looting, whether a
survival subsystem is needed, the morph's evolution (eats only every so
often; the Underfall shows the player it is fed). Branch `claude/world-systems`.

## Running

- Cut C is the Novice (D merged, 4a8c70bd): `start underfall novice`
  (`novice-c` alias); A and B are out of the code. `take <name>`, `obs`
  says what a piece does, blows left, armour left and the salve threshold.
  TRIAL engine ground, not for the line: `Travel::MEND` (byte 30) and
  `Travel::worn` (byte 29) on trust; armour soak measured by running the
  frame twice (`World::step_worn`) while a Novice wears armour. Replays bit
  for bit. D's checks: fmt, clippy, workspace tests, versus-check 51 +
  TIMING OK; World 26,400 unchanged; no measurable step cost at rest.
- Bytes plan written (`docs/world/systems/bytes-plan-novice-kit.md`): full
  kit 6 B x 8 seats + `Loose` 5 -> 8 slots = +96 B, World 26,496 of
  26,624. No effects trim needed. Armour then turned in `Player::wound`,
  not by a second run of the frame. Sent to the coordinator for the
  engine lead's review.
- `--novice` in the game (E merged, 3c32bdd0): `cargo run --release -p
  game -- --novice` (`?novice` in the browser). X takes, Z uses a salve;
  pieces are stand-ins under coloured columns (blue weapon, amber armour,
  green salve); a kit line and the wagon line bottom-left. The wreck's
  rules moved to `sim::wreck`, one copy for `play` and the game. Pictures:
  `docs/world/systems/shots/novice_*.png`. Not yet: hand-played X/Z; the
  browser smoke test; online (offline only). The HUD still says
  "Champion" and "sword / rush ready" over the Novice (stand-in body).
- Morph cuts built (`claude/world-systems-morph` ba4364b2; checks green,
  0 bytes; not merged here yet). X: found under a crate; eats once per
  30 s; cue = the morph "nosing at your pack" when hungry; feeding gives
  its look only. Y: found in a cage that rattles at a carried part;
  feeding frees it; eats again only after 120 damage dealt to creatures;
  a meal lends the part's virtue 45 s (ward 30 % / edge 40 %).
- Morph Z merged (abd243eb): `start underfall morph` (`morph-y` alias); X
  gone. Y's rule (eats again after 120 damage dealt to creatures), refusals
  say why, hunger read in four steps and announced as blows land. Virtue
  still lent by `play` (in `World` it would be ~16-32 B, after the kit).
  Z's checks: fmt, workspace tests, versus-check 51 + TIMING OK; its clippy
  exit status unconfirmed -- to run myself before any offer.
- Round 4 (morph Z): Haiku 2 + Sonnet 1 done (`walks-04-morph.md`). The rule is
  learned (3/3 fed after fights; round 3 was 0/4); spam held 3/3; but 3/3
  ran out of parts and kills drop none, so the loop does not close.
- F merged (3cacddbe): effects table 128 -> 96 (8ec1e2b7; peak 44 of 96;
  World 26,400 -> 23,200; the effects hash now writes the 32 cut slots as
  zeros so the hunt pins hold -- that fix landed in 2ad5d308, not the cut
  commit). The kit in `World` (2ad5d308): `Player::kit` 6 B a seat, `Loose`
  8 slots, `Take`/`Mend`/`Novice` words checked by the sim, armour turned
  in `Player::wound` after the ward, `step_worn` and `worn` deleted; World
  23,264 (+64 B, padding took the rest), 3,360 B spare. `play` and the game
  read the kit from `World`; no rule left in either. F's checks all green.
  My own full checks running on 3cacddbe.
- **OFFER 01 re-sent at 26643d8b** (history rewritten at the engine lead's
  request: hash fix in the cut commit baae76c9, `PINNED_EFFECT_SLOTS`, the
  byte accounting). First sent at 52cf047f (`offer-01.md`): the Novice with
  its kit in `World`, `--novice`, the morph's appetite, the effects cut.
  Lead's checks on eeb0edc7 all green. Awaiting the coordinator's gate.
- Kill drops merged (G, 3ce591b5): a kill within 20 m of a fighter lays
  its species' part where it fell; walked over, it goes in the morph's
  bag. World 23,296. Round 5 (morph with drops) running: Haiku x2, Sonnet
  x1. Full checks on the drops head (88598668, old history): clippy 0, tests 0,
  versus PASS. Drops re-applied on the re-cut history (tree = that head +
  the constant + docs).
- `target/release/play` rebuilt from this branch (abd243eb).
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

- Engine lead (2026-12-16, on cd25373a): YES to the kit in `World`, if:
  (1) the effects table is cut 128 -> 96 first, in its own commit (the
  effects' own factor in `MAX_EFFECTS`, not `POOLED_FOR`; peak from
  `effects_headroom` in the commit; gated by versus-check, net checkpoint
  and budget tests, `world_bytes`); the engine will do it, or we do it and
  they review; (2) 6 B x 8 seats, 8 `Loose` slots not 10, true cost
  measured after; (3) armour turned in `Player::wound` after
  `dual::through_the_ward`, whole numbers rounded the same everywhere,
  `turned` counted from what was turned, a seat with no kit unchanged,
  self-costs never through `wound`; (4) not on the line: `step_worn`
  (delete it) and the trial `MEND` until the sim refuses it without a
  salve. Note in the plan: a 23rd creature collides with `MEND_BYTE`.

## Next

- **Offer 14 made** (2026-12-24 22:25Z): a hit is seen (numbers, Look's reaction, thin bars, on by default), the rest of the HUD, "[Shift] dodge", one golden light; gated at 54188a2a, page exit 0. Then, at 5826f302 (gate PASS, page exit 0, merged): a pack's bars stay with their animals, far numbers readable, a bigger dodge hint. Then e81095c3 (gate PASS, page exit 0): the page's mouse hint clear of the speech, the burst and its number in one picture. **First after 2026-12-26 01:00Z, with Look** (the owner, 2026-12-25: "Combat looks the same both ways"): numbers, bars and the hit's drawing on a struck fighter as on a creature, one code path; "versus is not changed" is a soft guideline that does not cover engine or look changes. The crosshair's flash is Look's now. **The menu (2026-12-25, be45bda5, gate PASS, page exit 0):** Story first, Main menu from every mode, rooms on their own screen, the old window dev mode's (`docs/world/front-door/menu25/`). **After it:** Look's other kinds of blow and its answer to a kill; the view thrown up at mouse capture in a headless browser.

- **Offer 13 made** (2026-12-24 16:50Z): the HUD, with the owner's top left; gated at 14807b27, page exit 0. The owner on classes, the same day: you build a character and fight with it, people will have several, fast switching stays dev mode's (`docs/world/front-door/README.md`, section 5); no character screen yet. Offer 12 (a friend still loading is waited for) is on the line. **Now, the owner's first priority:** how a hit is shown, Ragnarok's way (`claude/world-systems-hits`, with Look's body reaction, `--hits both`). **Waiting:** the line "[Shift] dodge" needs Creature's teaching animal on the line, then `let landed = false` in `game/src/tutorial.rs` becomes `flash_landed(before, after, me)`.

- **Holding** from 2026-12-24 04:20Z. **Offer 11 made** (replaces 10): the hunter's words on a black fade in Alegreya, the front door's steps 1 to 3, the smaller HUD with a tile a click; gated at 3ba1dbd0. Next, from the owner's pictures: the health label, score and bars in the new face; the fade a little higher and darker behind the name. Also: the morph beside a rock backed into a bank (near (-92, 601) in the Underfall, found by the Underfall lead): check it goes well back when there is no floor behind the rock. Then: words for the meters, the old menu window's looks, versus asking for a class twice. Still the owner's: the lost fight (three ways), the front door's five questions, the three about clicks.

- **Holding** (2026-12-23, 22:30Z): no workers, no check-ins. Waits on the owner: which way a lost fight goes, the five questions of the front door, the three of the
  clicks. First build when woken: the front door's steps 1 to 3.
- **Offer 09 sent** (2026-12-23; [offer-09](../systems/offer-09.md)): a health bar over every creature; "the ... stands" gone. Gate PASS at a7149df8 on line 1f675880. Not run: a person
  playing it, the page in a browser.
- **Offer 08 merged** (2026-12-23; [offer-08](../systems/offer-08.md)): the winner keeps the kit. Gate PASS at 4ef8cbc5 on line ba882a21. With it, three
  plans that wait on the owner: [the clicks](../intro-clicks/README.md) (six walks run; [results](../intro-clicks/results.md)), [the front door](../front-door/README.md),
  [losing a fight](../lost-fight/README.md). The clicks flag is on `claude/world-systems-clicks`, not for the line.
- **Offer 07 sent** (2026-12-23; [offer-07](../systems/offer-07.md)): the morph close and hiding,
  a meal that shows, the first class at the top. Gate PASS at a1e277ff on line 03883a8c (re-offered
  after the Rig lead's last offer; theirs is the rule for things never seen). What does
  not work, what was not run and the owner's defaults are listed there.
- **First when woken**: blind walks (Sonnet and Haiku) of `start underfall top novice`, and of the
  morph at peace and in danger. Then: the class keys pressed in the real game; the valley morph's
  virtue into `World` (bytes: the engine lead first).
- **Offer 06 merged** (2026-12-22; [offer-06](../systems/offer-06.md)): the leftovers of 05.

- **Offer 05 merged** (2026-12-17): passed the full check; line at b0fc15de. Holding, no
  workers. Queued for the next turn: the kit through a Restart in a hunt or arena; the
  morph through Hunt, Arena and Versus trips; `dev` in `replay::Start`; `obs` marking parts
  un-takeable while the bag is full. Untaken wreck pieces after a Restart: with the owner.
- **Offer 05 sent** (2026-12-17; [offer-05](../systems/offer-05.md)): a dead Novice wakes a
  Novice; morph and kit kept through Restart and the Valley word; wreck parts taken by the
  sim, Grant only in a dev world; the Edge can kill; take/feed say why. Walks 26-27.
  No new World bytes (25,440, the Creature lead's +32).
- **Offer 04 merged** (2026-12-17): passed the full gate; line at 0500adc1. Still holding,
  no workers. Queued for when the coordinator says: the morph surviving a restart and a
  valley trip; wreck parts without forgeable Grant words; blind walks at this head; the
  Edge finishing a creature at 1 hp.
- **On hold** (2026-12-17, coordinator): offer 04 queued for the full gate (two leads at once; the Creature lead has the slot). `--release` is now
  the everyday build; players' builds use `--profile ship`.
- **Offer 04 sent** (2026-12-17, b58a4447; [offer-04](../systems/offer-04.md)): U confirmed
  the Edge revive (411 raises in one fight) and fixed it; meals back to 0 past the first
  by default; suite, versus (51) and the replay check green on the head, run by the lead.
  World 24,704 B, late join +1,408 B. Before that, held: worker S put the morph into World: worker S put the morph into World
  (`claude/world-systems-s` 22a37fd1; World about 24,704 B; the replay check now
  reproduces), but the scripted meal pacing jumped from 0 to 6 meals, and to 29 in
  the blood run. Lead's diagnosis: the lent Edge's `max(1)` revives a creature
  the blow killed, so nothing dies while an Edge is lent, and the loop feeds itself.
  Worker U is fixing and re-measuring. S is not merged into this branch until U lands.

- **Offer 02 sent** (2026-12-16): kill drops, meal gap by blows, growth
  stages, wreck at the hulk, HUD says Novice, X/Z pressed in game. See
  `systems/offer-02.md`. Open: the meal gap at 90 (Sonnet walk to judge),
  the action line still says sword, healing for other classes (survival
  evidence), the morph in the game.

- Round 6 build (running, Sonnet x2): worker H (`claude/world-systems-h`)
  paces the morph's meals (about one a minute of fighting, measured),
  growth past 100%, parts easy to pick up and `take`, `feed <name>`.
  Worker I: **done, merged** (113b0ea0). The Underfall (1d4ed3ad) is merged
  in with no conflicts. `salvage::WRECK` reads `underfall::wreck::pieces()`,
  the wagon is the hulk, and the cage and parts sit on the hulk's south side;
  picture `systems/shots/wreck_at_the_hulk.png`, a DEMO frame rather than the
  fighter's camera. Clippy and versus-check pass. Three play tests were fixed
  after the merge; the full workspace has not been re-run since. "Frozen
  after waking" is diagnosed (`systems/frozen-after-waking.md`): the
  Underfall's lost-hunt branch in `World::advance` never leaves
  `RoundOver`. The one-line fix and the ignored repro were sent to the
  Underfall lead; the fault is still live here.

- Underfall lead (2026-12-16): the way back is built, `claude/world-underfall`
  a6d89a9d -- rubble flights (rises <= 2.25 m) up the four 9 m terraces at
  x -21 and x 79; the Novice reaches spawn and wreck from all 264,844
  reachable spots. Merge it before the next Novice walk. The place will
  own where the wreck's pieces lie: READY at `claude/world-underfall`
  6e04b045, `sim::underfall::wreck::PIECES` (8 spots round the hulk at
  about (-37,88)) and `wreck::pieces()`. `salvage::WRECK` to read them,
  after offer 01 is re-cut.

- When E and F land: merge, full checks myself, the Novice walked blind
  on the real kit, then the offer (cut + kit + `--novice`, one head).
- **Kills drop a part** (coordinator 2026-12-16, ours; the owner after
  playing: "I was hoping to get something from the fight with whatever
  that first animal was"). After F: a kill leaves one piece in
  `keep::Loose` where the body fell, taken by the same `Take`; 8 slots,
  the oldest part goes when full, the wreck's pieces never evicted; one
  placeholder part per species in a table keyed by species, for the
  creature lead to name and give meaning later. Trialled in the next
  morph walks.
- Then the morph's virtue into `World`, out of the room the cut frees.

## Needs from other seats

- (Taken back by us, coordinator 2026-12-16: kills drop a part; the
  creature lead names each species' part later.) Was: **the morph's food must come from the hunt.**
  Round 4, 2/2 walkers emptied the wreck's six parts by ~frame 13,500,
  killed creatures, got nothing ("pressed f ... nothing came into my
  bag"), and spent the rest with a hungry morph. A kill should leave a
  part (a tooth, a horn, a feather) to take up; or the place should hold
  more. The rule (eats after 120 damage dealt) wants a part per fight.
- Rig: `do retreat` reported "done, 14m clear" in 0 frames with the
  Brackenmaw 18.8 m away (walk 14).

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
