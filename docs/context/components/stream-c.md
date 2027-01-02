# Components: streams, part 2 (the Underfall's threat and the fights, the Recruit, the camp, the opening's look)

Workstreams split out of the big ones so each has its own state and its own `uses:` (OWED uses included). Sources read 2027-01-02: `streams.md`, `roadmap.md`, `intent/first-hour-length.md`, `intent/first-job.md`, `intent/focus-week.md`, `branches.md`, and the docs of `claude/underfall-threat` (read from that branch, not run here).

### underfall-pass-clock
- is: The pass breaker as the Underfall's clock: it passes under the pit floor again and again while the player crosses, cresting through the ground as one huge armoured back, heard before it is seen. Could give the whole crossing a pacing pressure.
- aka: the race against the clock, the pit clock, the passes, the monster under the Underfall, traces while you traverse, the creature moves under the earth, the midsection crest
- kind: stream
- state: ON BRANCH claude/underfall-threat: built in simulation with a huge midsection; pictures read as a dark ridge, not a living back; no person has reviewed it
- lives: [owner's words](../intent/first-hour-length.md); [roadmap section 3](../roadmap.md); [ground break](../first-hour/ground-break.md); [quarry](../first-hour/quarry.md); on the branch only: `docs/world/first-hour/underfall-threat/README.md` (pictures and readings)
- uses: pass-breaker-monster, heave-plates (ON BRANCH use: the pit's passes use the real plates), heave-bowl-failure, pass-breaker-ground, pass-breaker-drawn (OWED: the huge midsection is not drawn as a living back), underfall-lake-crossing, underfall-west-bank, underfall-pit-roof, bred-creatures, oven-knobs-rule, sound-cues (OWED: a pass is not yet heard in the game crate), fight-sheet (OWED: no row), pass-breaker-ground-plates (design: the Underfall's passes break as real plates; docs/context/first-hour/ground-break.md, docs/context/intent/first-hour-length.md (a few moments of it cresting through ground it splits)), pit-clock (design: the clock's simulation is this entry: the owner's race against the pass breaker turning under the player; docs/context/intent/first-hour-length.md (answers to the proposed beats)), fight-numbers (design: owed; every fight gets a row in the common measure; docs/context/intent/first-hour-length.md (A common measure for every fight), docs/design/references/fight-numbers.md)
- try: on the branch `cargo test --release -p sim --test underfall_pass_breaker` (not run here)

### pass-breaker-ground-plates
- is: The pass breaker breaks the ground as plates of shattered earth and leaves a scar where it passed, wherever it is met, not as a smooth swell. Could make any huge ground-breaking effect believable.
- aka: plates, ground that breaks, heave, shattered earth, the crest that looks like a wave sim, the quarry's ground, use the plates
- kind: stream
- state: OWED here: the live ambush still shows a smooth swell; the underfall-threat branch already uses the real plates, unmerged
- lives: [ground break](../first-hour/ground-break.md); [design 0046](../../design/exploration/0046_ground_that_breaks.md); [components intent](../intent/components.md); [owner review](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29)
- uses: heave-plates, heave-plates-drawn, heave-dust-drawn, drawn-soil-mesh, heave-scenery, pass-breaker-ground, pass-breaker-monster, burrow-surfacing, terrain-queries
- try: `./scripts/cargo.sh run --release -p game -- --heave` (the plates alone) against `--ambush 24` (the smooth swell)

### underfall-water-beast
- is: Something big and nasty in the Underfall's deep water that tracks swimmers faster than they can swim, so swimming is a nerve-wracking choice and a fall is a real scare. It has fins, not the virus look the owner rejected.
- aka: the lake beast, the water monster, kind 15, the thing in the water, swimming dread, creatures in the water, the virus (the look the owner rejected)
- kind: stream
- state: ON BRANCH claude/underfall-threat: simulation built, unmerged; no finned body or sound yet, which are owed before it is shown
- lives: [owner's words](../intent/first-hour-length.md); [the water beast](../intent/components.md#the-water-beast-the-same-message); [branches](../branches.md); on the branch only: `docs/context/places/underfall-beast.md`
- uses: water-beast, bred-creatures, bred-record-and-body-rule, creature-generator, creature-skins (OWED: a finned body), underfall-lake-crossing, hunt-water-fights, splash-drawn, sound-cues (OWED), fight-sheet (OWED: no row), fight-numbers (design: the beast's fight is owed a row in the common measure; docs/context/intent/first-hour-length.md (A common measure for every fight)), finned-water-beast-body (design: owed; the owner wants the water beast with fins, not the virus look; docs/context/intent/components.md (The water beast)), lake-beast-loop (design: the beast wanders the deep waterways, tracking a swimmer; docs/context/intent/first-hour-length.md (On the water beast, 2027-01-02))
- try: on the branch `cargo test --release -p sim --test underfall_beast` (not run here)

### underfall-pod-guardian
- is: A hard but beatable monster guarding the tree root and seed pods, beaten or avoided with a few well-timed dodges. Could make the climb's first reward contested, and make skipping the root still meet a challenge.
- aka: the tree-root guardian, the pod guardian, a tough monster at the pods, challenge if you skip the tree root
- kind: stream
- state: OWED; nothing built on the branch; the existing den guard is a different fight
- lives: [owner's words](../intent/first-hour-length.md); [Underfall](../places/underfall.md); [crossing fights](../places/underfall-exchange.md)
- uses: underfall-tree-root, glide-pods, underfall-climb, bred-creatures, bred-homes-ecology, bred-moves-and-brain, knockdown-recovery, fight-numbers, hunt-bred-fights, fight-sheet (OWED: no row)
- try: none yet; `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay` shows the neighbouring den guard

### underfall-unbeatable-monsters
- is: One truly unbeatable monster (the pass breaker) and one or two big, slow, near-unbeatable ones that give up the chase, so a player can run and come back later; damage is never denied. Could give the Underfall a run-away-and-return danger.
- aka: insurmountable fights, run and come back later, the dark souls approach, no turned hit, you can always do damage
- kind: stream
- state: OWED; no big slow creature exists; the pass breaker's part is underfall-pass-clock
- lives: [owner's words](../intent/first-hour-length.md); [design intent](../../design/intent.md)
- uses: pass-breaker-monster (design: the one truly unbeatable monster is the pass breaker; docs/context/intent/first-hour-length.md (answers to the proposed beats, 2027-01-02)), hit-resolution (design: damage is never denied: a dagger does as much to the pass breaker as to a lizard, the danger is what comes back; docs/context/intent/first-hour-length.md (answers to the proposed beats, 2027-01-02)), fight-numbers (design: the common measure of every fight, bigger ones needing more hits at similar windows; docs/context/intent/first-hour-length.md (A common measure for every fight)), near-unbeatable-monsters (design: the stream's one or two big slow escapable monsters are this kind; docs/context/intent/first-hour-length.md (answers to the proposed beats), docs/context/branches.md claude/underfall-threat)
- try: none yet

### underfall-ledge-fight
- is: A fair fight on the lookout's shelf on the way to the waterfall: a well-timed dodge near the edge beats the animal, which charges and goes over the lip. It is high risk, high reward.
- aka: the ledge fight, the edge fight, the lookout's shelf, the lane, kind 29, the fair fight on the waterfall (not the crossing fights)
- kind: stream
- state: ON BRANCH claude/underfall-threat: built in simulation and tested; the lip rule for a connected lunge and fighter-camera pictures are open
- lives: [owner's words](../intent/first-hour-length.md); [knockdown by kind](../creatures/knockdown-by-kind.md); on the branch only: `docs/context/places/underfall.md` (the lookout's shelf)
- uses: knockdown-recovery, knockdown-fall, creature-climb, bred-creatures, underfall-west-bank, underfall-climb, floor-signs-telegraphs, fight-numbers, fight-sheet (OWED: no row)
- try: `./scripts/test-all.py -p sim --only ledge_fall` (on this line); `underfall_ledge` only on the branch

### fight-numbers
- is: Gives every fight a common measure (dodges needed, dodge windows, hits to kill, safe hit windows, hits you can take), compared with Dark Souls and Monster Hunter. Could tune how grindy or exacting each area is and keep attacks readable and fair.
- aka: fights worth coming back to, the fight sheet, soulslike numbers, tough but fair, feel lives in frames, lean towards dark souls
- kind: stream
- state: PARTLY: the fight sheet is built for the first hunt only; every other fight has no row yet
- lives: [fight numbers reference](../../design/references/fight-numbers.md); [fight sheet](../creatures/fight-sheet.md); [fight feel](../intent/fight-feel.md); [owner's words](../intent/first-hour-length.md)
- uses: fight-sheet, tell-fight-measures, hunt-report, hunt-scripted-hunter, anim-attack-track, overlay-hitbox-rule, floor-signs-telegraphs, windup-glint, defence-guard-dodge, first-hunt-rules, feel-properties-rule, first-hunt (design: the one built fight row is the first hunt's animal; docs/context/creatures/fight-sheet.md)
- try: `cargo run --release -p hunt --example sheet` (path from the fight-sheet entry: `crates/hunt/examples/sheet.rs`; arguments not verified)

### weapons-never-break
- is: A weapon never wears out however many blows land; armour still wears. Worth knowing before designing any gear durability.
- aka: no breaking weapons, the splinters and cracked notes, blows left
- kind: stream
- state: BUILT; owner: no breaking weapons, ever
- lives: `crates/sim/src/salvage.rs`; `crates/sim/tests/salvage.rs`; [owner's words](../intent/first-hour-length.md)
- uses: novice-recruit-kit, kit-recruit
- try: `./scripts/test-all.py -p sim --only salvage`

### recruit-first-job
- is: The Recruit starts with a few honest ways to fight, move and survive, then steps up at advancement in kit and damage so the class's core actions feel clearly stronger. Could guide how any new class feels on arrival.
- aka: first job, the first job grant, the Recruit's damage, the step up, marks belong to the move, Ragnarok first job, the freedom to hunt
- kind: stream
- state: PARTLY: kit and damage targets measured; whether a fresh player feels the step is unchecked; the owner's running and proportions pass is owed here
- lives: [first job](../intent/first-job.md); [classes](../classes.md); `crates/sim/tests/first_job.rs`; [cast look](../../design/cast-look.md)
- uses: kit-recruit, novice-recruit-kit, weapons-never-break, move-tables, first-hunt-rules, class-models-drawn (design: the owner called out awkward running, movement and human proportions; docs/context/intent/first-job.md), class-motion-poses (design: the owner called out awkward running, movement and human proportions; docs/context/intent/first-job.md), class-advance-table (design: advancement gives the class its core actions; docs/context/intent/first-job.md)
- try: `cargo test --release -p sim --test first_job -- --nocapture` (prints damage over 600 frames, per classes.md)

### player-abilities
- is: The bigger abilities beyond the three clicks, withheld from every player until the owner restores them; once the first hour is polished they become the intro's promise and must work in PvP. Could drive late-game depth.
- aka: the ability layer, first cut abilities, Lever, Vise, Bear, Thorns, Twin lance, the withheld layer, abilities for the intro
- kind: stream
- state: PAUSED by the owner; the moves exist for the recorded crew; earning them and PvP balance are owed after the first hour
- lives: [first job](../intent/first-job.md); [feel and fun](../intent/feel-and-fun.md); [0041 ability layer](../../design/exploration/0041_the_ability_layer.md); [classes](../classes.md)
- uses: ability-layer, move-tables, input-controls, aiming, one-aim-rule, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage, vise-drawn, twin-lance-drawn, champion-bear-drawn, thorns-and-claimed-ground-drawn, lever-drawn, versus-stages, intro-scene-opening (design: the opening cinematic is meant to dangle what you will become; docs/context/intent/first-hour-length.md (first-hunt-earns-the-class answer))
- try: `cargo run -p sim --bin frametable` (every move and its aim kind)

### underfall-onboarding
- is: The place teaches the start: wake ledges as a rubble pile, the bag introduced, the morph easy to get, seed pods obviously usable, and animals in clusters with open ground between them. Could make the opening readable to a first-time player.
- aka: the owner's Underfall play fixes 2026-12-28, rubble at the start, seed pods obvious, the bag, species clusters in the Underfall
- kind: stream
- state: OWED; the morph hand prompt is built; clusters exist on a branch not verified here
- lives: [intent section 5](../intent.md); [roadmap section 3](../roadmap.md); [morph in play](../../world/systems/morph-in-play.md); [Underfall](../places/underfall.md)
- uses: underfall-wake-ledge, underfall-wreck-site, underfall-tree-root, glide-pods, glide-pods-stopgap, look-lights-and-pods, keep-bag-and-heel, novice-recruit-kit, morph-companion, bred-homes-ecology, underfall-growth-table, underfall-pod-guardian, blind-playtest-rig, animal-groups-and-packs (design: species clusters in place of an animal every few metres; docs/context/roadmap.md section 3 (From the owner's play of the Underfall, 2026-12-28))
- try: `cargo run --release -p tell -- walk underfall`

### camp-east-arrival
- is: The Recruit arrives at the camp from the east over the ridge, looking down on the whole camp, and walks a through road past the yard and the veterans to the bend. It mends the old start, where the animal was reached seconds after arriving.
- aka: the east arrival, the through road, the arrival view, first view of the camp, `harrow::ARRIVAL`
- kind: stream
- state: BUILT; owner: good enough; terrain and first-view refinements queued; claude/camp-advancement has newer commits
- lives: [plan section 7](../../design/plans/camp-before-the-hunt.md); [first hour](../first-hour.md#the-way-through-stage-by-stage); [focus week](../intent/focus-week.md); `crates/sim/src/harrow/mod.rs`
- uses: harrowgate, harrowgate-east-rise, harrowgate-camp, harrowgate-training-yard, harrowgate-west-road, camp-drawn (design: the arrival view is judged on the drawn camp; docs/design/plans/camp-before-the-hunt.md), camera-rig (design: the first view is judged from the fighter's camera; docs/design/plans/camp-before-the-hunt.md)
- try: `cargo run --release -p sim --example camp_plan -- walk`

### camp-span-and-trainees
- is: A course above the camp that hunters train on and the Recruit can see but not cross until advanced, two Recruit courses, and trainees who react when a Recruit nears what he cannot yet do: up, shown not told. Could give the camp life and a reason to come back.
- aka: the Span, the shelf course above camp (NOT the Shelf tier), the camp shelf, trainees, veterans at their crafts, things you cannot yet do
- kind: stream
- state: OWED; plan measured, only two tests built; order: east arrival (built), the Span, the courses, the trainees
- lives: [camp shelf plan](../../design/plans/camp-shelf.md); [camp plan](../../design/plans/camp-before-the-hunt.md); [owner's words](../intent/first-hour-length.md)
- uses: the-span, harrowgate, harrowgate-training-yard, camp-east-arrival, class-courses, challenge-course-tables, kit-recruit, movement-envelope, play-jump-measure, bulwark-not-a-mover-rule, class-advancement (OWED: the crossing after advancement), recruit-course-first-cuts (design: the Recruit can do and finish the first_cuts and up courses at the camp; docs/context/intent/first-hour-length.md (On the camp before the hunt)), camp-trainees (design: the trainees are part of this stream; docs/design/plans/camp-shelf.md), recruit-course-up (design: its Recruit course; docs/design/plans/camp-shelf.md)
- try: `./scripts/test-all.py -p sim --only span_gap,recruit_jump`

### opening-look-and-reveal
- is: The opening looks and reveals as it should: trees in scale with the underground trunks, the monster shows itself then visibly smashes through the ground, and the tail leaves a scar as if an enormous plough came through. Could make the opening believable.
- aka: the art review, the reveal, the trapdoor problem, the look review, trees small and crude, the plug
- kind: stream
- state: OWED; owner's review open; not this week; the live predator comes first
- lives: [owner review](../intent/intro-review.md); [quality evidence](../intent/quality-evidence.md); [look stream](../look-and-sound/look-stream.md); [ground break](../first-hour/ground-break.md)
- uses: intro-cutscene, intro-camera-work, heave-plates-drawn, drawn-soil-mesh, pass-breaker-drawn, forms-drawn, underfall-bowl, sky-and-fog, look-sheets-tool, pass-breaker-ground-plates, bowl-continuity (design: trees in scale with the underground trunks; docs/context/intent/intro-review.md)
- try: `cargo run --release -p game -- --introfilm`

### bowl-continuity
- is: The bowl above the Underfall and the pit under it are one place: giant trunks join the woods above, no tree pokes through the ceiling, and the Shelf and pass carry the broken-rock marks of what collapsed them. Could make the world feel continuous.
- aka: scene continuity, trees poking through the ceiling, the giant trees, a wooded bowl, the Shelf's markings, the monster collapsed the pass
- kind: stream
- state: PARTLY: bowl built as a block-out; trunks not yet joined to a wood; the Shelf's marks are owed
- lives: [roadmap section 3](../roadmap.md); [late December](../intent/late-december.md); [owner review](../intent/intro-review.md#owner-review-after-pr-263--2026-12-30); [Underfall](../places/underfall.md); [shelf log](../../world/status/shelf.md)
- uses: underfall-bowl (design: the bowl above the Underfall is the continuity work; docs/context/intent/late-december.md), underfall-pit-roof (design: no tree pokes through the ceiling; docs/context/roadmap.md section 3 (continuity holes), docs/context/roadmap/first-hour-delivery.md (Underfall and world art)), underfall-tree-root (design: giant trunks and roots join the woods above; docs/context/roadmap.md section 3 (The ground over the Underfall is a wood of giant trees)), underfall-growth-table (design: the scattered trees above come from this table and left the bowl largely unchanged; docs/context/intent/intro-review.md (Owner review after PR 263)), shelf (design: the Shelf carries the attacker's marks; docs/context/intent/late-december.md), forms-drawn (design: trees drawn small and crude beside the underground trunks, owner 2026-12-30; docs/context/intent/intro-review.md), plants-drawn (design: the grown giant trees are drawn here; the owner found the trees small and crude (2026-12-30); docs/context/intent/intro-review.md)
- try: `cargo test -p game trunk_gap -- --ignored --nocapture` (from the trunk-gap-measure entry; measures the trunks against the roots)

### land-ships-arrival
- is: The caravan arrives on bigger, metal-reinforced land ships worked by hand, with sails, docking and activity, far more substantial than the opening's cart, and the camp's first view refined to match. Could give the arrival a whaling-fleet feel.
- aka: land ships, whaling expedition vessels, the caravan, hovering, the arrival's terrain and first view, whaling fantasy
- kind: stream
- state: OWED; an eventual thing; not this week; hovering undecided
- lives: [roadmap section 3](../roadmap.md); [focus week](../intent/focus-week.md); [camp plan section 8](../../design/plans/camp-before-the-hunt.md)
- uses: harpoon-cart, cart-drawn, intro-cutscene, camp-east-arrival, harrowgate-east-rise, drifts (inferred: a moving deck is a drift), camera-rig, land-ships (design: the arrival's vessels; owner 2027-01-02, docs/context/roadmap.md section 3 (Land ships))
- try: none
