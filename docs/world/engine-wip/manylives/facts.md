# Facts for many lives (researcher, 2026-12-06)

Snapshot: size_of::<World>() = 26,192 of SNAPSHOT_CAP 26,624 (budget.rs:82); 432 B spare.
Biggest: effects 11,264 (128x88, MAX_EFFECTS=32*POOLED_FOR); players 5,760 (8x720); ground (Blood mage) 2,048;
critters 1,924 (32x60); lore 1,156; crowd field 768; pack 460; monsters 432 (2x216); debris 1,008; bolts 288; gusts 288; edits 256; Journey 136.
One hunt = ~4 KiB fixed slots. MAX_MONSTERS=2 (monster.rs:52), MAX_CRITTERS=32 (critter.rs:52), one Pack, one Lore (one owner species).

Frame cost (release, idle fighters, ns/frame): versus 8,300; Gnawers 22,600 (full 32: 43,600); Hornback 19,000 (full: 53,000);
Pair 34,500; Ridgeback 44,600; Broodmother 50,700 (full: 85,600). Budget per advance 347 µs (FRAME_NS/48).
Creature ~15-35 µs; critter ~1-1.5 µs. keep_apart O(n^2) over 32 slots (pack.rs:1703). pack::step and senses() copy self.effects (11 KiB) by value each frame (state.rs ~3634).
world.clone() ~1.15 µs; world.checksum() ~35 µs per save, flat (probably oven::base_hash, guess) -- ggrs_glue.rs:179 every save; 12-frame burst = ~0.4 ms checksums. digest at state.rs:4974.

Existing tiers: far = valley/sight.rs (wander/roam(range, frame), dice(range, leg), 1200-frame legs, nothing stored; no per-individual identity).
Wake: valley/open.rs reframe (:95), WAKE 30 m; begin_hunt (:549) -> World::hunt_in then sight::stand(frame) so creatures wake where drawn.
Calm (:628): discards monsters/pack/critters/lore -- health, positions, kills lost; only Journey keeps per-range rest timer.
Roaming (0023, valley/roam.rs): hunt leaves its range; world frame rebases; a chase through a second range does not wake it (one hunt).
Crowds (0018): crowd::Field 768 B, fed via advance_with(inputs, due) (state.rs:3251) -- the only existing channel of confirmed, non-snapshot outside input; tape in regions::Ledger, re-fed on rollback (ggrs_glue.rs:128,148); lag >= lookahead 210 frames so it never causes rollback.

Net: MAX_ROLLBACK_FRAMES=12 (net/src/lib.rs:86); measured 2.4 rollbacks/s, 1.7 frames each. Save every frame (ggrs_glue.rs:173-183). The sim cannot see a confirmed frame; confirmation lives in regions::Ledger, net/region.rs, group.rs. 0029: Touch/See/Know tiers; groups share one World (one hunt + up to 8 fighters); regions 96 m hexes, 46 m horizon; bodies exact before they could touch.

Interactions: creatures act only on fighters: monster.step_with(&[Quarry; MAX_PLAYERS], senses, here, &lore) (state.rs:3600-3625). No creature-vs-creature target, hit or perception. Pair shares Lore; Siegeshell/Broodmother own critters (pack.owner, mount). Critters read herd via pack::World.herd; Scene.critters empty when pack steps. Order: monsters, pack, species fight.frame, fighters.

Hardest problems: (1) the hunt is hard-wired to one (Herd [Option<Monster>;2], one Pack, one Lore.owner, one Journey.den, shift/reframe); handover cannot just copy a Monster (own words + lore cells). (2) near->far loses state; middle outside the snapshot must be rebuilt identically on rollback or be a pure function of confirmed frames+events, and peers differ in what they have confirmed; invisible to checksum. (3) no creature-vs-creature channel; 10-20 near creatures fill the 347 µs budget, x12 on a burst.
