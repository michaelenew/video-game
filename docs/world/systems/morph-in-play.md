# Meeting the morph in Story

The first question is whether the creature chose to come with you. Let a player answer by watching it. The optional unformed creature waits in the wreck until the Recruit offers a hand. It rises from that spot, rubs its cheek against the open left hand and floats out beside the hunter. Leave the player free to move. Combat takes priority and a hunt can interrupt the greeting. It hides and later comes out again. A camp return or a standalone trial must never replay the greeting.

Keep this legible with the sound off and the ordinary camera, including after taking gear at the wagon. Ask a fresh player what they think happened and what they want to do next. Check the approach, contact, following, first threat and return. A prompt disappearing alone told a player they might have scared it away. Do not add an ownership banner or pet statistics.

The shared walker in `crates/tend/src/walk.rs` drives the handoff. `crates/game/src/keep.rs` uses the solved hand position. Story prose follows that same walker. Only standalone diagnostics measure hunter combat. Exercise the offer and an interrupted greeting with `cargo test -p tend --test offer`. See [first hour](../../context/first-hour.md) for the active route and [design intent](../../design/intent.md) for why voluntary cultivation matters.

## Earlier standalone prototype and design history


**STATE: BUILT 2026-12-28 on branch `claude/world-systems-morph` (not merged).** What was built, against the plan below:
Play turns `--morph` on (`front.rs`); the morph wakes as a young gnawer (`MorphSeat::wake`, `of` = gnawers) at heel with no
cage (`tend::Kept::free` is `has`); `WRECK[0]` is a mantis trophy in the egg's slot; `MorphSeat::put` refuses an egg; Oven
`MorphFight` ships at 0 (min lowered to 0), so every feeding counts; the world's morph is drawn as the breeder's own body
(`heel::follow` reads `tend::Kept`'s walker, `keep::morph_of`) instead of `tended`'s ball, which is gone; a meal pops the body
(1.0 to 1.3 to 1.0 over 0.6 s, `meal::Meals::pose`), opens a ring and a column of light in the eaten creature's colour and
names the one new thing in at most three words (`meal::what_changed`, `morph_pop.rs`). **Not built:** the camera zoom or focus
(the Engine seat's; no camera code was written), a full-screen vignette (refused: it would blind a mid-fight player), the
callout anchored at the morph's screen position (it is fixed near the top of the screen), egg prose in the valley's `--range`
manual entries (the valley's egg-and-bag mechanic is left alone). Found while building: the game drew a ball for the world's
morph, never a creature, because `heel.rs` skipped seats with a world morph. 
**Second pass, 2026-12-28 (it did not read in the dusk):** the young one now stands at least knee high (0.6 m,
`meal::KNEE`) and is lit from inside in electric magenta (`meal::PET`, `[1.0, 0.1, 0.75]`): the Underfall is teal and
green land, blue crystals, a periwinkle sky, gold for what can be taken, the pod's peach-coral and pale pink birds, and
magenta is none of them and is the opposite of the grass. The ring and the column are the same magenta, bright for the 0.6 s
of the pop; the callout is projected over the morph's head, outlined, and clamped inside the screen. Stills from the play
camera, in [morph-in-play/](morph-in-play/): `sheet_waking_and_meals.jpg` (2x2) and `1_waking.jpg`, `2_first_meal.jpg`,
`3_second_meal.jpg`, `4_third_meal.jpg`. **No fifth-meal still**: in three runs the feeding stopped after two or three meals
(the morph hides or the key press is refused; not diagnosed). The Recruit's body is not in the play camera's frame in any
still, which was not changed (no camera work).

**Third pass, 2026-12-28 (the owner: "'Bigger' and 'new head' aren't reading right. Just zoom in and show the change"):**
- **No text at a feeding**: the callout is gone. The ring and the column of light stay (magenta, `meal::PET`).
- **The body is the change**: it wears the colour of what it ate last on every part (`keep::place_morphs`, `colours.hide`,
  lit a little from inside), takes the grafted shape (the genome, as built), and a **magenta rim**, not magenta all over: each
  box is drawn again a little bigger, inside out and unlit (`keep::MorphRim`, `Kit::rim`), so only its edge shows.
- **The local feeding camera** uses the drawn companion's position and the age of the last accepted meal.
  It eases in, holds, then returns over 72 simulation ticks. It leaves aim alone, respects the existing
  shortened camera arm and yields to combat, hiding and first-person views. A new world clears old bursts.
  The previous film missed a fifth meal because only four parts had reached the bag, as detailed below.
- **Feeding was not stopping for want of trophies**: six parts are six meals (`play/tests/morph.rs`
  `the_wrecks_parts_are_five_meals_and_a_sixth`). The film stopped after two or three because a hiding morph refused a feeding
  "hiding, 4 m off, feed reaches 4 m" (`Kept::feed_at`), and the same refusal failed the line's join test. A hiding morph now
  holds a spot on a leash of `HeelCover` (`tend::walk`), and `feed_at` no longer refuses for distance
  (`tend/tests/walk.rs`).
- **Stills of the third pass** (steep play camera, `SHOT_PITCH=-1.0`): `third_pass_sheet_closeups.jpg` (2x2 crops: waking,
  first meal with ring and column, then the body after four meals twice) and the full frames `third_pass_full_f*.jpg`, all in
  `morph-in-play/`. Not captured: five consecutive meals from one camera. **The fifth meal never came because the film's
  script took only four of the six parts** (the bag read "empty" in the later frames' text); it was not a refusal in the
  last run. The morph sits at the player's side, low in the play camera's frame, so a sheet of consecutive meals needs a
  hook that frames it (or the Engine lead's pull-in, `meal::pull_in_request`).

The rest of this page is the plan as written.

# Morph: from the start, no egg, one clear step a feeding (read-only research)

## The ten-line plan

1. PLAY (`front.rs` `settings_for(Pick::Play)`) sets `novice` only; add `morph` there. `--morph` is what makes `main.rs` `kept_for` / `tended::wanted` build the cage and `tend::Kept::wake`, which sends the MORPH word that makes the sim call `World::wake_morph` (state.rs step, `Destination::Morph`). Without it a player has no morph at all in the Underfall.
2. Then the morph exists from frame one: `MorphSeat::wake` in `crates/sim/src/morph_seat.rs`. Make it wake as a young gnawer (set `of` = GNAWERS in `wake`, or `Morph::hatch` then `of`), NOT `Morph::UNFORMED`. That alone ends "feed a trophy before an egg does nothing": today a formless morph eats the trophy (genome changes, meals counts) but the game draws the pink blob (`game/keep.rs` blob when `of == UNFORMED`; `tended.rs` pink ball) so nothing visible happens.
3. Remove the egg from the wreck: `morph_seat::WRECK[0]` is `Item::Egg(HORNBACK)`; replace with a trophy (same slot, so `underfall::wreck::PARTS` positions and the `taken` bit mask do not change). Make `MorphSeat::put` / `World::granted` refuse `Item::Egg` for a seat with a morph so no path can feed one.
4. A step = one meal of any accepted part (`MorphSeat::eat_slot`). Sim already does, per trophy: a generation grafted from the part's creature (`Morph::eat` -> `cross::feed`, always a visible change via `cross::visible` / `changes`), growth +0.15 toward full (`MorphGrows`), swell by the creature's length (`Morph::swell`, `heft`), a virtue (Edge or Ward, 45 s). After full growth it passes a tier (`Morph::mature`, size +0.125, up to `MorphStages` 3). Born at 0.4, so steps 1 to 4 are growth, then 3 tiers = about 7 steps of clear change. No new rule needed.
5. Make "nothing that can be fed does nothing" true: the one remaining do-nothing is `Appetite::ask` -> `Refusal::Eating`: after the first meal it refuses until `MorphFight` (30) seconds of fighting. Decision for the lead: set the Oven knob `MorphFight` to 0 (or 1) and bake (`bake_tuning`), or have `ask` always say yes while the morph has steps left. Zero new bytes. Note it also removes the "hunger of 4" pacing text in `tend::headline`; keep or hide.
6. Body change per step (what the player sees): (a) size: `swell` and growth already enlarge it every meal; (b) colour: `game/meal.rs` flushes in the eaten creature's colour for ~1.4 s and keeps forelimbs in the last-eaten colour; (c) a feature: a knob on the back per part (up to 10) and claws once a clawed part is eaten. Proposed sharper rule: each step also guarantees one NEW named feature from the existing `breed::morph::Line` list (the genome change `cross::feed` already makes), shown by a sized-up pop (scale 1.0 -> 1.3 -> 1.0 over 0.6 s, `meal.rs` already does a squash and swell).
7. Cost in World bytes: 0 for the above (all state exists: `MorphSeat` 172 B a seat, 1,376 B for eight, already in the World; `meals`, `tier`, `heft`, `growth` already hashed). World is 26,080 against a 26,624 cap (`SNAPSHOT_CAP = 26 * 1024` in `crates/sim/tests/budget.rs` and again in `tests/thread.rs`): 544 B spare. `MorphSeat` has padding (`taken` u8 sits in it), so one more u8 or u16 (for example "frame of last meal" for the draw side) is free or at most 8 B a seat, 64 B total. I recommend none: the draw side already notices a meal by the `meals` count rising (`meal.rs`), rollback safe.
8. Cost in frame time: nothing new in `advance` (a feeding is input driven, `World::morph_feed`, a handful of integer ops; the morph seat is skipped and not hashed if `has` is false). The draw side adds a few meshes/lights for a flash and one UI node. All inside the `view` budget unless a mesh is rebuilt per frame (do not).
9. Draw the eye (game crate alone, no camera code): on the frame `meals` rises, (a) a bright ring/halo around the morph on the floor plus a vertical column of light in the eaten creature's colour for 1.5 s (reuse `look::beacon` and the `flash.rs` ring pool style), (b) a UI callout anchored on screen at the morph ("It grew! It has claws now": one `tend::meal_line`-style line, 3 s, larger type), (c) briefly dim and desaturate the rest of the screen with a full-screen egui vignette that leaves a hole round the morph's screen position. A real zoom or focus (camera pulled toward the morph, FOV push) needs `view::camera::CameraRig` (new focus offset or FOV pulse in `update_around`) plus `crates/sim/src/camera.rs` if the aimed eye must stay identical; that is the Engine seat's. Do not do it first; the vignette plus ring gives most of the effect without touching aim.
10. Risks: the egg prose list below (about 25 strings, plus the manual), tests that feed eggs (`crates/play/tests/morph_egg.rs`, `sim/tests/morph.rs`, `keep.rs`, `grant.rs`, `play/examples/meals.rs`, `meal.rs` dev words EGG/HATCH), the Underfall walk tests that count what lies in the wreck (`morph_seat` taken mask, `play/tests/morph.rs`, `take_*`), the unfinished valley egg system still alive (see 4 of the findings), and a PLAY world that now wakes a morph in every play world (budgets, `novice_death.rs`, rollback pins: a morph with `has` true is hashed, so every Underfall pin moves).

---

## Findings

### (1) How the morph exists today

There are TWO morph systems, which is the root of the confusion.

A. The world's morph (`--morph`, Underfall only, in the snapshot):
- `crates/sim/src/morph_seat.rs`: `World::morphs: [MorphSeat; MAX_PLAYERS]` (state.rs field `morphs`), eight seats, plain. A seat is `has` false (not read, not hashed) until woken. Woken by the MORPH travel word (`Destination::Morph`, handled in the `World::step` in state.rs) -> `World::wake_morph` -> `MorphSeat::wake`: a young, "formless" gnawer genome, `of = Morph::UNFORMED`, growth `MorphBorn` 0.4, hungry for its first meal.
- A `MorphSeat` holds: the `Morph` (genome 92 B, growth, generation, `of`, seat, stance blend, `tier`, `heft`), `Appetite` (`fed`, `fought`), `counted`, `lent: Option<Lent>`, `meals`, `eaten: [u8; species::COUNT]`, `last`, an 8-slot `bag`, `taken` bitmask. Per `docs/world/systems/bytes-plan-morph.md`: 172 B a seat after padding, 1,376 B for eight seats. The World is 26,080 of the 26,624 cap (`SNAPSHOT_CAP = 26 * 1024` in `crates/sim/tests/budget.rs`, and `thread.rs`; `tests/world_bytes.rs` prints every field's bytes). 544 B spare. A new field in `MorphSeat` costs its size times eight (less if it fits the existing padding).
- `crates/game/src/tended.rs` (`--morph` only): the cage at the wrecked hulk, the parts lying round it, a stand-in ball body (pink while unformed, green once formed) and the text line; `tended::wanted(opts)` = `opts.flag("--morph")`; `main.rs` `kept_for` also requires `arena == UNDERFALL` and builds `tend::Kept::wake`. The morph is caged until fed ("Morph: caged -- feed it a part to let it out").
- `crates/tend/src/lib.rs` (shared with the text rig `play`): `Kept`, the words (`meal_line`, refusals), where it walks (`walk.rs` moods: peace, wary, hiding).
- `crates/sim/src/appetite.rs`: hunger and the lent virtue (`Lent`: Edge = +40 % to blows, Ward = turns 30 % of hits, for 2,700 frames = 45 s). Applied inside `advance`.
- `crates/game/src/meal.rs`: a meal seen and heard (see 3).
- Docs: `docs/world/systems/morph-z.md` (appetite), `bytes-plan-morph.md` (World bytes), `morph-n.md` (the cage in the game), `morph-h.md` (stages once grown), `morph-m/x/y.md`, `walks-03/04/07`, `brief-02-morph-evolution.md`; breeding design `docs/design/exploration/0022_crossbreeding.md` section 12.

B. The valley's bag morph (not in the World): `crates/game/src/bag.rs` (`Keeping`, `Held.morphs`), `keep.rs` (eggs and trophies lying on the floor, the B-key egui "Bag" window, blob drawing). It exists with no flag: every seat has one; eggs are carried in the world (`valley.keep.carry_egg`), trophies in `World::picked`. Feeding is `Travel::feed(item)`. This is what the manual describes ("Click an egg or a trophy, then Feed to morph"). Is it reachable from Pick::Play (the Underfall)? `World::fed` routes to `morph_feed` when the seat `has` a world morph, otherwise to the valley egg path; `keep::place_morphs` draws `bag.rs`'s morph. The player-facing morph for PLAY today is therefore effectively absent (no `--morph` so no cage, no keys) unless the valley bag path is used.

What turns it on: only `--morph` (or `?morph` on the page) via `tended::wanted`; `front.rs` `settings_for(Pick::Play)` sets only `novice` ("1"). Nothing on the front screen turns on the morph. That is the "I wasn't clear on how to get the morph" cause.

### (2) How it is fed today

Keys (game, `main.rs` tick_sim, `tended.rs` header, `novice.rs` hint line):
- `X` takes the nearest part in reach (`tended::take` -> `Kept::take_near` -> sim `World::take_part` for the wreck's six; kill drops are picked up by walking into them (`keep::place_loose`, `World::picked`)).
- `Z` feeds the first part in the bag (`tended::feed`, `Kept::next_to_feed`: first non-egg item, an egg only if that is all there is). `Shift+Z` is the yes an egg wants to restart a grown morph.
- With `--novice --morph` (what PLAY plus morph would be): `Z` is the Novice's salve, so feed is `F` (`Shift+F` yes), and `X` takes whichever is nearer (`novice::take_either`).
- B opens the bag window (valley bag path); click an item, then "Feed to morph".
- Words for the text rig: `feed <n>` / `feed <name>`, `yes`.

Items: the wreck's six (`morph_seat::WRECK`): one hornback egg, three gnawers' teeth, a galewing feather, a hornback horn. Kills drop one part of the species (`KeepKillParts`). The feeding is an input (`Destination::Feed(item)`) looked up in THIS seat's bag (`MorphSeat::feed`).

What each does (`MorphSeat::eat_slot`):
- Egg: `Morph::eat_egg`, starts the morph over as that creature's young (growth 0.4, `of` = species, tier 0), wipes `eaten` and `last`; no virtue. If the morph has grown (`generation > 0`) the game refuses without `yes` (`tend` "restarts_it"). Valley path: refused if the creature is still chasing you (`Refusal::Chased`) or not carried (`Refusal::Empty`).
- Trophy: tally by species; `Morph::eat_part` -> a generation grafted toward the part's creature (or toward its most-eaten for a grown one), `+MorphGrows` growth, `fill` heft, a virtue (`Lent::of`: Ward for feather, plate, shell, pelt, chitin, quill; Edge for the rest) for 45 s.
- Gear (the Novice's kit): never eaten (`eat_slot` returns None; text "The morph will not eat the ...").

What does nothing, exactly:
1. Trophy fed to a FORMLESS morph (before any egg): the sim does change the genome, grow it, count the meal and lend the virtue, but the body stays drawn as the pink blob (`game/keep.rs`: blob while `of == UNFORMED`; `tended.rs`: pink ball) and `tend::meal_line` has no body to describe (`formless` true: "it swells and a knob pushes up on its back"). The player sees nothing; the text (and in-game hints "find an egg, beat its creature" and "Your morph has not taken a shape yet. Feed it an egg.") says an egg is required. This is the owner's complaint.
2. Any part fed while it is not hungry: `Appetite::ask` refuses (`Refusal::Eating`): "the morph turns its head from the X: it is not hungry yet". After the FIRST meal it eats again only after `MorphFight` = 30 seconds of fighting creatures. The part stays in the pack. This also reads as "feeding does nothing".
3. An egg after growth without `yes`; an egg while its creature hunts you; an egg you do not carry.
4. A part when the morph is hiding or the cage is out of reach (`feed_reach`, `MorphReach`), or the seat is down.
5. A grown morph at `MorphStages` (3 tiers): `mature()` returns false; the meal still lends a virtue and changes the genome, but may change nothing visible.

### (3) What "a step" is today, and what the draw side shows

- Sim step = one trophy meal. Body change on the data: `Morph.genome` (one graft from `cross::feed`, reported as `Feeding.lines` of `Line` kinds: stance, head, tail, segments, limb, tip, jaw, crown, hide, flies, burrows, size), `growth` +0.15 (born 0.4; grown after 4 meals), `heft` (swell up to +0.1 on the size slider, half way at 15 m of creature eaten), then `tier` +1 per meal once grown and nothing else visible changed (`Morph::mature`, size +0.125, up to 3; words "grown", "elder", "great", "ancient"). Virtue: Edge or Ward, 45 s.
- Draw side (`crates/game/src/meal.rs`, `keep.rs`, `tended.rs`): at once, a gulp and squash (0.3 s) then a swell past the new size (1.4 s total), a shake, a flush in the eaten creature's colour; a refusal is a turn of the head (1.6 s). After: forelimbs in the last-eaten creature's colour, up to 10 back knobs sized by the creature, claws (4) once a clawed part is eaten. The body is the breeder's own (`sim::breed::build`) via `keep::place_morphs`; with `--morph` tended.rs also draws a ball in the cage and the line of text (`tended::headline`: "Morph: young formless | hungry (4 of 4) | 2 meals | grown 55% | stage 1 of 3 | leans toward ...", with the ward/edge seconds). A meal is noticed by the `meals` count rising past the highest seen, so rollback does not replay it.
- Melt: the blob melts into a creature over `MELT` seconds when `of` changes (an egg eaten). A creature that was never formless never melts.

### (4) Every place the game prints text about eggs

Player-facing strings:
- `crates/game/src/keep.rs`: "The {species} wants its egg back. It will not stop until you beat it." (chase warning); hint "find an egg, beat its creature, collect trophies"; "Your morph: an unformed morph -- {hint}"; bag window "Your morph has not taken a shape yet. Feed it an egg."; "Empty. Eggs lie by their creatures; trophies drop when you beat one."; "An egg starts your morph over as its creature's young."; the item name "{species} egg" (`item_name`); the doc header text on the pink egg, column of light, blob.
- `crates/tend/src/lib.rs`: `item_name` "{species} egg"; `meal_line` "The morph breaks the {s} egg open: it starts over as a young {s}."; `which` word `egg`; the refusal "the {item} would start your morph over ... `feed N yes` if you mean it" (in `feed_at`); `feed` help ("`yes` after an egg's name"); `next_to_feed` skips eggs; the text for a formless morph ("formless thing", "formless").
- `crates/game/src/novice.rs`: hint bar "[X take nearest, piece or part | Z salve | F feed the morph (Shift+F: yes to an egg)]".
- `crates/game/src/tended.rs`: header comments only plus the pink/green ball ("Pink while it has eaten no egg"); the cage line "something inside strains at what you carry" (no egg word).
- `crates/play/src/morph.rs` (the blind testers' text view): "... parts about it -- teeth, a feather, a horn, an egg (`obs` lists them as `part`)", and the egg skip rules (`want` words) -- this is the hunter/playtester line. Playtesters read it.
- `crates/manual/src/lib.rs` (the manual's flag and key text): the entries for `--range` ("its egg lying behind it", "carries the range's egg"), the valley bag ("Click an egg or a trophy, then Feed to morph. An egg makes your morph that creature's young; a trophy grows it a generation"), `--morph` ("The first meal frees it; after that it eats only when it is hungry"), `--novice --morph` ("Shift+F: yes, let an egg start a grown morph over"), and the dev `GIVE/FEED/EGG/HATCH` script entry.
- The valley's egg system itself (not prose, but eggs a player meets): `crates/sim/src/valley/roam.rs`, `valley/open.rs`, `keep.rs` (`carry_egg`, `egg_carrier`, `lose_eggs`, `KeepEggBehind`) and `breed/cross.rs`: eggs lie behind each range's creature, which hunts the carrier; the drawn pink egg, column of light and `ranges` ("hunt begun and its egg lying behind it"). Not prose to remove from `--morph` alone; if "egg prose out of the game" means all of it, the valley egg and chase is a game feature, not a string, and needs the owner (roadmap item 3: "Eggs in the Underfall and how feeding works long term are backlog"). Do the strings first, leave the valley egg mechanic.
- `game/src/meal.rs` dev words `EGG@`/`HATCH@` (dev capture script only, not shown to a player).
- Also eggs as scenery, not the morph: `far_waders.rs`, `waders.rs`, `bear.rs`, `brackenmaw.rs`, `contour.rs` (egg-shaped geometry), `arenas/climb.rs` (a nest of three pale eggs on the last island), `arenas/broodmother.rs` (egg husks). Leave alone unless the owner means those.

### (5) The minimal design, in detail

Aim: a little guy from the first second, one obvious change per feed, never "nothing".
- Turn on: `front.rs settings_for(Pick::Play)`: `o.set("morph", "1")` beside `novice`. `tended::wanted` flag is the flag name "--morph"; confirm `Options::flag("--morph")` reads a key set as "morph" (as for `novice`; the page's `?morph`). Then in the Underfall the cage exists with a morph in it. Nothing outside the Underfall.
- Decide: free it from the start rather than caged? Today it is caged until the first meal ("feed it a part to let it out") and the cage is at the hulk (-36, 83): a player who does not walk there never meets it (the real cause of "hard to miss"). Cheapest for "hard to miss": start it out and at heel (`Kept` free at wake: `tend::Kept::wake(w, false)` second argument; check what `true` means) so the little guy walks with you and parts are what is lying about. This is a `tend` / `tended` change, not the sim.
- No egg: wake as a creature (`MorphSeat::wake`: `of` = GNAWERS; keep `Morph::hatch` of the gnawer genome; drop the blob path from the PLAY morph or leave it for old games). Remove `Item::Egg` from `WRECK` and from `put`/`granted`/`feed` for a seat with a world morph; text rules for formless become dead code; `Morph::UNFORMED`, `eat_egg` and the melt can stay for the valley bag path until the owner decides.
- Steps: use the existing seven (4 growth steps, then 3 tiers); `MorphSteps` / `MorphFight` hunger knob to 0 so every accepted feed counts. Show "step 3 of 7" using `stage_of` (tend already says "stage {s} of {n}").
- Per step, each guaranteed to be visible: size (growth and swell are always positive), flush colour (3 s), plus the one `Line` of genome change `cross::feed` made (`cross::visible` ensures at least one), plus a back knob. If a step must change a named feature even when the graft changes nothing visible, only `mature()` covers that after growth; before growth, size alone does. That is "one clear change", gradual by 15 % of size a step.
- Virtue: keep as is (Edge/Ward 45 s), shown in `tended::headline` already; give it its own callout line on screen ("Edge: your blows cut deeper for 45 s").
- World fields: none new. Optional: a `u8` "meal frame low byte" in the padding if the game wants a rollback-proof flash timer (the `meals` count already does that).
- Per-frame cost: none in `advance`; a morph with `has = true` adds its hash (`MorphSeat::hash`, about 30 words) per frame per seat, only for woken seats.

### (6) "Draw the eye to it": what is in the game crate versus the camera

Game crate alone (no camera code): the signal is `Diet.meals` rising (`meal.rs` `Pose`/`diet`), the morph's screen position from its world position (the same projection the HUD uses), and any egui layer. Options: a bright expanding ring on the floor round it and a column of light in the eaten colour (`look::beacon`, `flash.rs`' ring pool is the pattern); a large callout line near the morph or screen centre ("Your morph grew: claws, ward for 45 s", reuse `tend::meal_line` and `tended` `morph_note`, 6 s today at the bottom left, too small and in the wrong place); a full-screen dim vignette with a clear hole at the morph; a bigger squash and pop of the body (already there, scale up); a sound sting (crates/sound, a cue in `sound/src/cue.rs`; not game crate). All draw-only, so safe for rollback.

Needs the camera: any zoom, focus or pull toward the morph (a focus offset or an FOV pulse). `crates/view/src/camera.rs` `CameraRig` (`focus`, `update_around`, `set_fov`) is the drawn camera; `crates/sim/src/camera.rs` `eye` / `eye_under` is the aimed one and must stay equal to it, so a drawn-only zoom must not move the crosshair's meaning: make it a short FOV pulse and a slight pull on `focus` that eases back, with aiming paused or ignored while it plays (a half second). That is the Engine / camera seat. Not proposing code. Note engine/camera.md "Do not slide the eye sideways round an obstacle".

### (7) Risks and unfinished things a player would meet

- Every PLAY world in the Underfall now has a woken morph: its `MorphSeat` is hashed, so every Underfall rollback pin and the world-byte-sensitive tests move; run `crates/sim/tests/morph_seat.rs`, `novice_death.rs`, `world_bytes.rs`, `budget.rs`, `thread.rs`, `tests/underfall_seam.rs` (prints World size), net `ggrs_synctest`. No new bytes means the cap is not touched.
- Underfall walk tests that walk to or count the wreck's parts: `crates/play/tests/morph.rs`, `morph_egg.rs` (feeds an egg: delete or rewrite), `novice_morph.rs`, `feed_reach.rs`, `named_take.rs`, `take_piece.rs`, `take_reasons.rs`, `take_after_death.rs`, `play/examples/meals.rs`; sim `morph.rs`, `morph_meal.rs`, `grant.rs`, `keep.rs`, `knobs.rs`. Changing `WRECK[0]` keeps `PARTS` and the `taken` mask (6 bits) intact.
- Changing `MorphFight` is an Oven change: `cargo run -p sim --bin bake_tuning` or `tests/oven.rs` fails; `tests/feel.rs` / `morph_seat` fight-count tests may assume hunger.
- The page (`web-smoke.sh`, `?morph`): the `Pick::Play` path is the same on the page; `platform.rs` carries the option; a visible callout is egui (works on the page). A new shader or material = `game::warm` list and `crates/game/tests/warm.rs`.
- Budgets: a ring/column/dim is a few draw items, no allocation; `view` budget 1/8 frame; keep the ring in a fixed pool as `flash.rs` does.
- Unfinished a player will meet: two morph systems (world seat vs the valley's bag morph; the valley still lays eggs behind creatures and the creature hunts the carrier: "wants its egg back"); the in-game ball is a stand-in in the cage (`tended.rs` says the real morph replaces it; real body is `keep::place_morphs`, drawn from the bag.rs copy, so check that the world morph (not the bag copy) is what is drawn in PLAY: `keep.rs` reads `keeping.held().morphs`, `bag.rs` mirrors a woken world morph from `before.morphs`; verify in a play check with a screenshot); the hint bar still names the egg and Shift+F; feeding keys are `F` with the Novice and `Z` without, and the Novice's `Z` is the salve; the `play` text rig names the egg for blind testers. The cage is 40 m or so from the wake (hulk at -36, 83); owner's "hard to miss" is as much about where it stands as the feed.
- Egg scenery strings (climb nest, broodmother husks, waders) are unrelated; do not remove.
- Index to update in the same commit (per CLAUDE.md): `docs/context/creatures.md` (Morph line), `first-hour.md` (morph line, state), `intent/feel-and-fun.md` (settled), `streams.md`, `roadmap.md` (item 3), `code/game/bodies.md` and `sim-world/creatures-and-things.md`; run `python3 scripts/check-context.py`.
