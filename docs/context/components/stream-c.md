# Components: streams, part 2 (the Underfall's threat and the fights, the Recruit, the camp, the opening's look)

Workstreams split out of the big ones so each has its own state and its own `uses:` (OWED uses included). Sources read 2027-01-02: `streams.md`, `roadmap.md`, `intent/first-hour-length.md`, `intent/first-job.md`, `intent/focus-week.md`, `branches.md`, and the docs of `claude/underfall-threat` (read from that branch, not run here).

### underfall-pass-clock
- is: the pass breaker as the Underfall's clock: it passes under the pit floor again and again while the player crosses, cresting through the ground as one huge armoured back, heard before it is seen, a real danger if you wait too long.
- aka: the race against the clock, the pit clock, the passes, the monster under the Underfall, traces while you traverse, the creature moves under the earth, the midsection crest
- kind: stream
- state: ON BRANCH `claude/underfall-threat` (2027-01-02): the clock is built in simulation (`crates/sim/src/underfall/clock.rs`, three passes) and a huge midsection (24 m thick, 12 m crest) after the owner's "truly huge" direction; six picture sets read it as a dark ridge, not yet a living back; drawing, sound and timing against the older `PIT_LINE` swells are unreviewed by a person; not on main or this line; owed since 2026-12-27 ("the monster under the underfall that is part of gameplay")
- lives: [owner's words](../intent/first-hour-length.md); [roadmap section 3](../roadmap.md); [ground break](../first-hour/ground-break.md); [quarry](../first-hour/quarry.md); on the branch only: `docs/world/first-hour/underfall-threat/README.md` (pictures and readings)
- uses: pass-breaker-monster, heave-plates (ON BRANCH use: the pit's passes use the real plates), heave-bowl-failure, pass-breaker-ground, pass-breaker-drawn (OWED: the huge midsection is not drawn as a living back), underfall-lake-crossing, underfall-west-bank, underfall-pit-roof, bred-creatures, oven-knobs-rule, sound-cues (OWED: a pass is not yet heard in the game crate), fight-sheet (OWED: no row), pass-breaker-ground-plates (design: the Underfall's passes break as real plates; docs/context/first-hour/ground-break.md, docs/context/intent/first-hour-length.md (a few moments of it cresting through ground it splits)), pit-clock (design: the clock's simulation is this entry: the owner's race against the pass breaker turning under the player; docs/context/intent/first-hour-length.md (answers to the proposed beats)), fight-numbers (design: owed; every fight gets a row in the common measure; docs/context/intent/first-hour-length.md (A common measure for every fight), docs/design/references/fight-numbers.md)
- try: on the branch `cargo test --release -p sim --test underfall_pass_breaker` (not run here)

### pass-breaker-ground-plates
- is: the pass breaker's ground breaks as plates of shattered earth, the same plates built for the opening, and leaves a scar where it passed, in every place it is met (the upper-bowl ambush and the Underfall's passes), not as a smooth swell.
- aka: plates, ground that breaks, heave, shattered earth, the crest that looks like a wave sim, the quarry's ground, use the plates
- kind: stream
- state: OWED on this line (owner 2027-01-02: "The pass breaker crest looks like a wave sim ... there is work elsewhere to produce plates of shattered earth ... Use that"); the smooth swell is what is built in the live `--ambush`; on `claude/underfall-threat` the pit's passes use the real plates (commit "the pass's plates are the real plates") but that branch is not merged
- lives: [ground break](../first-hour/ground-break.md); [design 0046](../../design/exploration/0046_ground_that_breaks.md); [components intent](../intent/components.md); [owner review](../intent/intro-review.md#play-the-predator-first--owner-decision-2026-12-29)
- uses: heave-plates, heave-plates-drawn, heave-dust-drawn, drawn-soil-mesh, heave-scenery, pass-breaker-ground, pass-breaker-monster, burrow-surfacing, terrain-queries
- try: `./scripts/cargo.sh run --release -p game -- --heave` (the plates alone) against `--ambush 24` (the smooth swell)

### underfall-water-beast
- is: something big and nasty in the Underfall's deep water that wanders the waterways, is faster than a swimmer and tracks anyone swimming, so swimming is a calculated, nerve-wracking choice and a fall from the climb is a real scare; it has fins, not the virus look.
- aka: the lake beast, the water monster, kind 15, the thing in the water, swimming dread, creatures in the water, the virus (the look the owner rejected)
- kind: stream
- state: ON BRANCH `claude/underfall-threat` (2027-01-02): simulation built (5.5 m kind 15 on a 936 m loop of deep water, 4.2 against a swimmer's 3.85 m/s, strikes only swimmers, holds one of the eight pool slots) and unmerged; no finned body: kind 15 has no baked skin and draws as boxes ("a periscope on a spider", seventh picture set), and the owner judges animals only with full skin; no sound; the finned body is OWED before it is shown again (owner 2027-01-02)
- lives: [owner's words](../intent/first-hour-length.md); [the water beast](../intent/components.md#the-water-beast-the-same-message); [branches](../branches.md); on the branch only: `docs/context/places/underfall-beast.md`
- uses: water-beast, bred-creatures, bred-record-and-body-rule, creature-generator, creature-skins (OWED: a finned body), underfall-lake-crossing, hunt-water-fights, splash-drawn, sound-cues (OWED), fight-sheet (OWED: no row), fight-numbers (design: the beast's fight is owed a row in the common measure; docs/context/intent/first-hour-length.md (A common measure for every fight)), finned-water-beast-body (design: owed; the owner wants the water beast with fins, not the virus look; docs/context/intent/components.md (The water beast)), lake-beast-loop (design: the beast wanders the deep waterways, tracking a swimmer; docs/context/intent/first-hour-length.md (On the water beast, 2027-01-02))
- try: on the branch `cargo test --release -p sim --test underfall_beast` (not run here)

### underfall-pod-guardian
- is: a hard but beatable monster guarding the tree root and its seed pods, beatable or circumventable with a few well-timed dodges, so the climb's first reward is contested and skipping the root still meets some other challenge on the way to the fall.
- aka: the tree-root guardian, the pod guardian, a tough monster at the pods, challenge if you skip the tree root
- kind: stream
- state: OWED (owner 2027-01-02: "reasonably beatable, or circumventable with a few well timed dodges. It should be hard but not an impossible fight"); no commit on `claude/underfall-threat` names it; the existing den guard is a crossing fight, not this
- lives: [owner's words](../intent/first-hour-length.md); [Underfall](../places/underfall.md); [crossing fights](../places/underfall-exchange.md)
- uses: underfall-tree-root, glide-pods, underfall-climb, bred-creatures, bred-homes-ecology, bred-moves-and-brain, knockdown-recovery, fight-numbers, hunt-bred-fights, fight-sheet (OWED: no row)
- try: none yet; `cargo run --release -p hunt --example underfall_exchange -- 7 step den.replay` shows the neighbouring den guard

### underfall-unbeatable-monsters
- is: one truly unbeatable monster (the pass breaker) and one or two big, slow, near-unbeatable ones that give up the chase easily so a player can run and come back later, with a reason to approach them at all; damage is never denied, the danger is what comes back.
- aka: insurmountable fights, run and come back later, the dark souls approach, no turned hit, you can always do damage
- kind: stream
- state: OWED (owner 2027-01-02, agreed in words: "I like the idea of one truly unbeatable monster ... one or two more that are hard enough you wouldn't reasonably beat them ... big, slow, and give up the chase easy enough you can escape them"); no big slow kind exists; the pass breaker's part is underfall-pass-clock; the analysis the owner asked for ("are there supposed to be insurmountable fights in the underfall") is not found written down
- lives: [owner's words](../intent/first-hour-length.md); [design intent](../../design/intent.md)
- uses: pass-breaker-monster (design: the one truly unbeatable monster is the pass breaker; docs/context/intent/first-hour-length.md (answers to the proposed beats, 2027-01-02)), hit-resolution (design: damage is never denied: a dagger does as much to the pass breaker as to a lizard, the danger is what comes back; docs/context/intent/first-hour-length.md (answers to the proposed beats, 2027-01-02)), fight-numbers (design: the common measure of every fight, bigger ones needing more hits at similar windows; docs/context/intent/first-hour-length.md (A common measure for every fight)), near-unbeatable-monsters (design: the stream's one or two big slow escapable monsters are this kind; docs/context/intent/first-hour-length.md (answers to the proposed beats), docs/context/branches.md claude/underfall-threat)
- try: none yet

### underfall-ledge-fight
- is: a fair fight on the lookout's shelf on the way to the waterfall where a well-timed dodge near the edge beats the animal (it charges and goes over the lip): high risk, high reward.
- aka: the ledge fight, the edge fight, the lookout's shelf, the lane, kind 29, the fair fight on the waterfall (not the crossing fights)
- kind: stream
- state: ON BRANCH `claude/underfall-threat` (2027-01-02): the shelf is land, kind 29 sleeps on it, charges and goes over the lip, tested (`underfall_ledge.rs`, on the branch); the ledge fall rule it needs is built on this line (`crates/sim/tests/ledge_fall.rs`); open there: the lip rule for a connected lunge (test ignored until Combat lands it), pictures from the fighter's own camera (the eighth set reads the lane as legible)
- lives: [owner's words](../intent/first-hour-length.md); [knockdown by kind](../creatures/knockdown-by-kind.md); on the branch only: `docs/context/places/underfall.md` (the lookout's shelf)
- uses: knockdown-recovery, knockdown-fall, creature-climb, bred-creatures, underfall-west-bank, underfall-climb, floor-signs-telegraphs, fight-numbers, fight-sheet (OWED: no row)
- try: `./scripts/test-all.py -p sim --only ledge_fall` (on this line); `underfall_ledge` only on the branch

### fight-numbers
- is: every fight has a common measure (dodges needed, dodge windows, hits to kill, safe hit windows, hits you can take), compared with Dark Souls and Monster Hunter, so areas control how grindy or exacting they are, no two fights share a shape too close, and attacks stay readable and fair to come back to.
- aka: fights worth coming back to, the fight sheet, soulslike numbers, tough but fair, feel lives in frames, lean towards dark souls
- kind: stream
- state: PARTLY: the outside reference page was written 2027-01-02 (DS, Elden Ring, MH); the fight sheet is BUILT for one fight (the first hunt's animal); every other fight has no row (the crossing fights, the pass breaker, the beast, the guardian) and is OWED; owner 2027-01-02: "Lean towards dark souls on the fight numbers"
- lives: [fight numbers reference](../../design/references/fight-numbers.md); [fight sheet](../creatures/fight-sheet.md); [fight feel](../intent/fight-feel.md); [owner's words](../intent/first-hour-length.md)
- uses: fight-sheet, tell-fight-measures, hunt-report, hunt-scripted-hunter, anim-attack-track, overlay-hitbox-rule, floor-signs-telegraphs, windup-glint, defence-guard-dodge, first-hunt-rules, feel-properties-rule, first-hunt (design: the one built fight row is the first hunt's animal; docs/context/creatures/fight-sheet.md)
- try: `cargo run --release -p hunt --example sheet` (path from the fight-sheet entry: `crates/hunt/examples/sheet.rs`; arguments not verified)

### weapons-never-break
- is: a weapon never wears out: the salvaged spear and maul stay whole however many blows land; armour still wears.
- aka: no breaking weapons, the splinters and cracked notes, blows left
- kind: stream
- state: BUILT 2027-01-02 (owner: "No breaking weapons, ever."): `Carry::landed_blow` only counts, verified in `crates/sim/src/salvage.rs`; the removal of the two Oven knobs and the prose is the owner page's word, not re-checked
- lives: `crates/sim/src/salvage.rs`; `crates/sim/tests/salvage.rs`; [owner's words](../intent/first-hour-length.md)
- uses: novice-recruit-kit, kit-recruit
- try: `./scripts/test-all.py -p sim --only salvage`

### recruit-first-job
- is: the Recruit starts with a few honest ways to fight, move and survive (a change from very basic to basic kit at advancement, and a decent bump in damage); the class's core actions then feel clearly stronger, and marks apply through the common combat rules on every target.
- aka: first job, the first job grant, the Recruit's damage, the step up, marks belong to the move, Ragnarok first job, the freedom to hunt
- kind: stream
- state: PARTLY: the Recruit kit and the damage targets are measured by `crates/sim/tests/first_job.rs` (mid-single digits unarmed, teens armed, about twice that per class); whether a fresh player feels the step up is unchecked; the Reaver-mark audit against generated animals and a jumping right-click mark are OWED checks (classes.md); the owner's awkward running, motion and proportions pass is OWED and belongs to no other stream
- lives: [first job](../intent/first-job.md); [classes](../classes.md); `crates/sim/tests/first_job.rs`; [cast look](../../design/cast-look.md)
- uses: kit-recruit, novice-recruit-kit, weapons-never-break, move-tables, first-hunt-rules, class-models-drawn (design: the owner called out awkward running, movement and human proportions; docs/context/intent/first-job.md), class-motion-poses (design: the owner called out awkward running, movement and human proportions; docs/context/intent/first-job.md), class-advance-table (design: advancement gives the class its core actions; docs/context/intent/first-job.md)
- try: `cargo test --release -p sim --test first_job -- --nocapture` (prints damage over 600 frames, per classes.md)

### player-abilities
- is: the bigger abilities over the three clicks (Q, E and the numbered keys), which the owner withheld from every player until he restores them; after the first hour is polished they become the promise of the intro ("you will get to do these cool things you saw in the cutscene") and must work in PvP.
- aka: the ability layer, first cut abilities, Lever, Vise, Bear, Thorns, Twin lance, the withheld layer, abilities for the intro
- kind: stream
- state: PAUSED by the owner (2026-12-30 "withhold the added ability layer from all players"; 2027-01-02 focus week: not this week); the five moves exist for the recorded crew; `Input::player_controls` filters player input (verified in `crates/sim/src/input.rs`); the first-cut system, its earning and PvP balance are OWED after the first hour
- lives: [first job](../intent/first-job.md); [feel and fun](../intent/feel-and-fun.md); [0041 ability layer](../../design/exploration/0041_the_ability_layer.md); [classes](../classes.md)
- uses: ability-layer, move-tables, input-controls, aiming, one-aim-rule, kit-champion, kit-reaver, kit-elementalist, kit-blood-mage, kit-dual-mage, vise-drawn, twin-lance-drawn, champion-bear-drawn, thorns-and-claimed-ground-drawn, lever-drawn, versus-stages, intro-scene-opening (design: the opening cinematic is meant to dangle what you will become; docs/context/intent/first-hour-length.md (first-hunt-earns-the-class answer))
- try: `cargo run -p sim --bin frametable` (every move and its aim kind)

### underfall-onboarding
- is: the place teaches the start: the wake ledges as a collapsed rubble pile, the bag introduced, the morph easy to get, the seed pods obviously usable by someone just touching the game, and animals in clusters with open ground between instead of one every few metres.
- aka: the owner's Underfall play fixes 2026-12-28, rubble at the start, seed pods obvious, the bag, species clusters in the Underfall
- kind: stream
- state: OWED ("NOT STARTED", roadmap section 3; the owner's 2026-12-28 play); partly met since: the morph is offered with a hand prompt at the wreck (built), the knots (clusters) are ON BRANCH `wt/clusters` (creatures.md), not verified here
- lives: [intent section 5](../intent.md); [roadmap section 3](../roadmap.md); [morph in play](../../world/systems/morph-in-play.md); [Underfall](../places/underfall.md)
- uses: underfall-wake-ledge, underfall-wreck-site, underfall-tree-root, glide-pods, glide-pods-stopgap, look-lights-and-pods, keep-bag-and-heel, novice-recruit-kit, morph-companion, bred-homes-ecology, underfall-growth-table, underfall-pod-guardian, blind-playtest-rig, animal-groups-and-packs (design: species clusters in place of an animal every few metres; docs/context/roadmap.md section 3 (From the owner's play of the Underfall, 2026-12-28))
- try: `cargo run --release -p tell -- walk underfall`

### camp-east-arrival
- is: the Recruit arrives at Harrowgate from the east over the ridge, looking down on the whole camp, and walks a through road past the yard and the veterans to the bend; reaching the animal 14 s after arriving was the fault it mends.
- aka: the east arrival, the through road, the arrival view, first view of the camp, `harrow::ARRIVAL`
- kind: stream
- state: BUILT 2027-01-02 (45.5 s from arrival to the crest; owner: "call the intro piece good enough"); terrain and first-view refinements queued (land-ships-arrival); `claude/camp-advancement` has 3 commits not in this line (the captain open to the road, pointing a newcomer west; the first-view study)
- lives: [plan section 7](../../design/plans/camp-before-the-hunt.md); [first hour](../first-hour.md#the-way-through-stage-by-stage); [focus week](../intent/focus-week.md); `crates/sim/src/harrow/mod.rs`
- uses: harrowgate, harrowgate-east-rise, harrowgate-camp, harrowgate-training-yard, harrowgate-west-road, camp-drawn (design: the arrival view is judged on the drawn camp; docs/design/plans/camp-before-the-hunt.md), camera-rig (design: the first view is judged from the fighter's camera; docs/design/plans/camp-before-the-hunt.md)
- try: `cargo run --release -p sim --example camp_plan -- walk`

### camp-span-and-trainees
- is: a course above the camp (the Span) that hunters train on and the Recruit can see but not cross until advanced, two Recruit courses (`first_cuts`, `up`), and trainees who respond when a Recruit nears the part he cannot cross: the motif "up", shown not told.
- aka: the Span, the shelf course above camp (NOT the Shelf tier), the camp shelf, trainees, veterans at their crafts, things you cannot yet do
- kind: stream
- state: OWED (owner 2027-01-02: "The yard is fine. I like the idea of other hunters ... doing the shelf course"); plan measured (gap 12.0 m), built so far only two tests (`crates/sim/tests/recruit_jump.rs`, `span_gap.rs`); order in the plan: the Span measurement, the east arrival (built), the Span, the two courses, the trainees
- lives: [camp shelf plan](../../design/plans/camp-shelf.md); [camp plan](../../design/plans/camp-before-the-hunt.md); [owner's words](../intent/first-hour-length.md)
- uses: the-span, harrowgate, harrowgate-training-yard, camp-east-arrival, class-courses, challenge-course-tables, kit-recruit, movement-envelope, play-jump-measure, bulwark-not-a-mover-rule, class-advancement (OWED: the crossing after advancement), recruit-course-first-cuts (design: the Recruit can do and finish the first_cuts and up courses at the camp; docs/context/intent/first-hour-length.md (On the camp before the hunt)), camp-trainees (design: the trainees are part of this stream; docs/design/plans/camp-shelf.md), recruit-course-up (design: its Recruit course; docs/design/plans/camp-shelf.md)
- try: `./scripts/test-all.py -p sim --only span_gap,recruit_jump`

### opening-look-and-reveal
- is: the opening looks and reveals as it should: trees in scale with the underground trunks, the monster shows itself and then visibly smashes through the ground, a believable opening and rubble, and the tail leaves a scar as if an enormous plough came through.
- aka: the art review, the reveal, the trapdoor problem, the look review, trees small and crude, the plug
- kind: stream
- state: OWED (owner review open since 2026-12-30; the coordinator rejected creative sign-off for the baseline); not this week (focus week: "the opening's art review"); the live predator comes first (pass-breaker-gameplay)
- lives: [owner review](../intent/intro-review.md); [quality evidence](../intent/quality-evidence.md); [look stream](../look-and-sound/look-stream.md); [ground break](../first-hour/ground-break.md)
- uses: intro-cutscene, intro-camera-work, heave-plates-drawn, drawn-soil-mesh, pass-breaker-drawn, forms-drawn, underfall-bowl, sky-and-fog, look-sheets-tool, pass-breaker-ground-plates, bowl-continuity (design: trees in scale with the underground trunks; docs/context/intent/intro-review.md)
- try: `cargo run --release -p game -- --introfilm`

### bowl-continuity
- is: the bowl above the Underfall and the pit under it are one place: the giant trunks and roots below join the woods above, no tree pokes through the ceiling, and the Shelf and pass carry the broken-rock marks of what collapsed them.
- aka: scene continuity, trees poking through the ceiling, the giant trees, a wooded bowl, the Shelf's markings, the monster collapsed the pass
- kind: stream
- state: PARTLY: the bowl is BUILT as a block-out; giant trunks not yet joined to a wood above ("backlog, not started", roadmap section 3); the owner found the trees small and crude (2026-12-30); the Shelf carrying the attacker's marks is OWED; the owner (2026-12-28): the bowl is "a strict Superset" of the scene continuity work
- lives: [roadmap section 3](../roadmap.md); [late December](../intent/late-december.md); [owner review](../intent/intro-review.md#owner-review-after-pr-263--2026-12-30); [Underfall](../places/underfall.md); [shelf log](../../world/status/shelf.md)
- uses: underfall-bowl (design: the bowl above the Underfall is the continuity work; docs/context/intent/late-december.md), underfall-pit-roof (design: no tree pokes through the ceiling; docs/context/roadmap.md section 3 (continuity holes), docs/context/roadmap/first-hour-delivery.md (Underfall and world art)), underfall-tree-root (design: giant trunks and roots join the woods above; docs/context/roadmap.md section 3 (The ground over the Underfall is a wood of giant trees)), underfall-growth-table (design: the scattered trees above come from this table and left the bowl largely unchanged; docs/context/intent/intro-review.md (Owner review after PR 263)), shelf (design: the Shelf carries the attacker's marks; docs/context/intent/late-december.md), forms-drawn (design: trees drawn small and crude beside the underground trunks, owner 2026-12-30; docs/context/intent/intro-review.md), plants-drawn (design: the grown giant trees are drawn here; the owner found the trees small and crude (2026-12-30); docs/context/intent/intro-review.md)
- try: `cargo test -p game trunk_gap -- --ignored --nocapture` (from the trunk-gap-measure entry; measures the trunks against the roots)

### land-ships-arrival
- is: the caravan arrives on bigger, metal-reinforced land ships worked by hand (raising sails, docking, a flurry of activity), much more substantial than the opening's cart, and the camp's first view and terrain are refined to match.
- aka: land ships, whaling expedition vessels, the caravan, hovering, the arrival's terrain and first view, whaling fantasy
- kind: stream
- state: OWED (owner 2027-01-02: "probably an eventual thing"; terrain and whaling fantasy work queued as the next refinements to the arrival and the opening); the owner has not decided hovering; not this week
- lives: [roadmap section 3](../roadmap.md); [focus week](../intent/focus-week.md); [camp plan section 8](../../design/plans/camp-before-the-hunt.md)
- uses: harpoon-cart, cart-drawn, intro-cutscene, camp-east-arrival, harrowgate-east-rise, drifts (inferred: a moving deck is a drift), camera-rig, land-ships (design: the arrival's vessels; owner 2027-01-02, docs/context/roadmap.md section 3 (Land ships))
- try: none
