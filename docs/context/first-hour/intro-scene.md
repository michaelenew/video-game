# The opening attack and the handoff to the Recruit

**State (coordinator, 2027-01-02): the intro's art review is not this week (focus week); its scene plays in Story; not paused as a system.** **Story** on [the joined branch](../streams.md) plays 895 ticks of hauling and 4,088 ticks of fighting and falling in the bowl. At 60 Hz this is 83.05 seconds. Both
recordings must pass the local driver with matching checksums. See [the rules](../principles.md)
and [delivery checks](../roadmap/first-hour-delivery.md).

The recorded crew has no ambient followers. The valley map also serves ordinary
play, where each local bag can supply a pet. Keep that fallback off for the
original column, the last-bend approach and the bowl fight through the fall,
including direct replay and rehearsal. Check the road at the hunters’ feet
and the first view of the wreck. Only there should the Recruit find the
unformed morph waiting. See [heel placement](../../../crates/game/src/heel.rs).

The Reaver clears the returning sweep and draws the next slam. Dace meets the sweep
with a held sword at tick 1009. Remove the jump or charge separately and the respective
fighter loses 130 HP. Standing in the aimed slam costs the Reaver 180 HP. One line
pulls the cart into the breach. Releasing both leaves it above. A lashed fighter cannot
also grip the lip. Check the late Bear before the fall and Maren at the wreck.
Reproduce the controls with `cargo test --release -p sim --test bowl_intro`.
The camera test checks sight lines. Review the rendered motion separately.

Subtitle time starts at zero on each recording. Maren’s order to cut the
lines must still be visible as the first rope parts. The Story handoff test
reads the drum state from the replay to locate this shot. Check both subtitle
tracks against their own cameras after changing the pace.

**Developer rehearsal.** `--scene` or `?scene` follows the bare-handed Recruit in a live
eight-seat fight on the High Plane. Use `--scene 7` or `?scene=7` for another tail.
The [port notes and original timing sheet](../../world/intro/scene/README.md) record what
came from `3a4fda42a`. The staged film remains available separately.

**The film must use a recorded fight** ([owner ruling](../intent.md)). The
[recording instructions and audit](../../world/intro/scene/README.md) cover the eight
inputs, tail state and five ability effects. The upper-map take uses the same tail AI and real attacks on the terrain above the pit.

**Prose check.** `cargo run --release -p view --example opening_read -- opening.replay`
estimates the Recruit view. Append `--recorded-look` for the original input or `--track docs/world/intro/scene/bowl.track` for the shipped camera with the matching bowl recording. The shown take
now frames the caster, Vise origin and target plate together for 48 of 48 frames, up
from zero. These are simulation sight checks. Rendered occlusion and comprehension are open.

## The moving bait

[The hunt](quarry.md) and the opening share the buried predator's offer. The cart arrives while the Reaver goes ahead. At tick 61 of the bowl the animal starts to offer its tip. The Reaver closes from tick 86. Keep her and the apparent prey together on the last steps. She commits at 330. The other hunters react to the withdrawal. Maren orders the Reaver back, then sends the Recruit to the cart. The script lines are subtitles. The dialogue gives the crew's reading of the situation. The game decides when the animal responds and what each hunter can reach.

Regenerate the [camera](../../../crates/sim/examples/bowl_film.rs) with `cargo run --release -p sim --example bowl_film -- docs/world/intro/scene/bowl.replay /tmp/bowl`. Compare `/tmp/bowl.track` with the [shipped rows](../../world/intro/scene/bowl.track). Use the same command with the approach recording and a column output stem. The [reader](../../../crates/view/examples/opening_read.rs) checks the actual end of the final plate against terrain and the camera before the commitment. The centre of that plate can still be underground. A render is required to judge the size of the eyes and the movement of turf.

The first read lost ten offered ticks and one gunner. Picking up the Reaver ten ticks earlier and moving the harpoon shot three metres toward the deck restored the bait endpoint for 257 of 257 ticks, with the nearest hunter framed for 185. After the [gunner draws the third slam clear](quarry.md#drawing-the-third-slam-off-the-prow), both launches at 1836 and 1838 and the simultaneous catches at 1843 are in view. The crew cannot see a monster simply because the replay knows it is underground.

## The return sweep

The Champion meets the blow with a held sword. The Reaver baits and dodges, then earns Lever. `bowl_intro` forks the recording before the return sweep. The first roll costs the Reaver 290 health. Without the jump the sweep costs another 130. Without the hold Dace drops from 1,000 to 870. Inspect the Reaver at 988 and the sword, plate 11 and contact ring at 1009. The camera tests check the hunters, plate and recoil through contact. Later the tail aims at the Reaver for a slam. A stationary Reaver loses 180 health. Running into the returning roll costs 290. Compare 14.30 s and 22.87 s at speed. The Reaver moves 8.7 m from each warning. The first route gets her hit, the second gets her clear. Keep both the moving edge of the roll and her choice of route legible so someone can learn the dodge by watching. The next overhead gives the Elementalist the opening. Vise pins at 1601. Bear, Lever and Thorns work plate 10. Lance sheds plate 12.

## One missing command

Run `cargo run --release -p sim --example no_lash -- docs/world/intro/scene/bowl.replay /tmp/loose.replay` with a fresh output path. [The control](../../../crates/sim/examples/no_lash.rs) clears only the Recruit’s single crew command to lash, plays through the recording, then serializes and verifies the result. Use the same camera track for both. It stays with the mast and pulls back past the stern so both landings can be judged against the same rail. Use the normal playback rate first. A slow-motion repeat is an inspection aid.

The command at input frame 1844 takes effect at 1845. Removing it throws the Recruit on tick 2471. They hit the ground at 2495, 9.8 m from the cart. At the handoff at tick 4088 the lashed Recruit has fallen with the deck to 159.71 m. The other Recruit is back on the road at 190.00 m. Compare ticks 2384–2568. The control runs to the end of the original input stream even though the loose Recruit never enters the pit.

## Earlier camera reviews

**Camera follow-up after the first combined build.** The reader lost the raised tail from 13.68 to 14.57 and could not see either harpoon catch. Tilt the return shot high enough to keep the tail through the Reaver’s jump. Cut from the Lance to the cart at tick 1164. Looking back from the first drum side hid the second gunner behind the mast even at twice the distance. Looking across the deck from behind both engines shows both shots and both irons catching. The bowl test also checks sight to the Reaver at wind-up, jump and landing and to each shooter and each end of the line on the four event frames. No recording inputs changed.

**After reviewing the first complete march and the Clash.** Foreground trees masked the cart at about 5–8.7 and 30–33 seconds. For both travelling shots the generator requires at least six metres of horizontal clearance between the central sightline and each numbered trunk. Inspect the frame edges as well. The active tail and the revealed body share a plum base. The red sockets and pale break lips retain their separate signals. Tracked shots keep every remaining plate solid. In free play the camera still fades parts between the player and the eye. The earlier renderer hid a core at 436 and two at 740 because its aiming ray ended on the tail. The new close angle checks the line to Dace against the oriented collision boxes through the Clash. Compare rendered frames before treating the visibility issue as closed.

## The Story button

The ordinary loading cover uses three pulsing dots. Only development mode shows build counts. Keep the menu, Story and the cover in the same verification pass.

**Test through the menu as well as the tapes.** The landing view is already inside the Underfall. Story jumps upstairs on the same atlas. Reusing the completed pit view once left the cart over open air while the road rebuilt a few tiles at a time. In [opening.rs](../../../crates/game/src/opening.rs), rearm the cover after selection and on skip or fall. Wait for the new camera and a complete stream pass. The upper road and fight share a view of the same storey, so their cut needs no second cover. Run `story_waits_for_the_upper_road_and_the_return_to_the_pit` and inspect the first menu-launched frame after loading, with road, cart and trees together.

**Keep the pit open on the first step.** Native menu playback exposed a second loading cover after returning control. At frame 0 the ground was still. The first simulation step activated the pit line, invalidating the freshly loaded view at frame 5 in that run. [The stream](../../../crates/game/src/stream.rs) now reserves the lower tiles for that line before the first step. [Flying earth](../../../crates/game/src/earth.rs) still waits for the real line before building clods and trees. The [handoff test](../../../crates/game/src/story/feed.rs) checks the same cache key at wake, through the first second of movement and on skip. Verify both from Story. Look for one pit cover lift, an unarmed Recruit, and an unclaimed morph. Hold W, save with Y and check that the saved movements replay. Review the [cart clearance follow-up](quarry.md#follow-up-from-the-menu-recording) before the next retake.

The handoff regression in `crates/game/src/story.rs` checks the ordinary Play settings, the Recruit, camp and companion. It holds the normal forward input for 60 ticks and requires the Recruit to move after the recording ends.

A fresh Story selection plays the [march](../../world/intro/scene/column.replay) then the [fight](../../world/intro/scene/bowl.replay) with a shot track and subtitles for each. Space skips to the existing Recruit with camp and morph. Direct `?novice&morph` and a restart still begin there. Start incompatibility or end divergence logs a warning and opens the normal pit. Review `crates/game/src/story.rs` and the offline tick loop when changing the handoff. Check it with the game test `the_recording_ends_at_the_playable_cut` and on screen before merging.

The camera follows the deck pitch and roll at the cut and the final cast. The bowl test reads the shipped camera rows and checks both axe hands on the cut and Dace, the Recruit and the paw at the last Bear. At 4000 look across the deck at the loaded engine. At 4052 the reader sees Dace cast and the foreleg shear the line. The Bear fades where the blow landed while the deck drops away. Check that the feed recoils towards the drum in motion. Only the geometry and prose have been checked for this final angle. The drum centres are inside their own collision volumes. Check the actual edges, recoil and faces in rendered frames.

For a long render, use `scripts/bowl-resume.py /path/to/game /scratch/frames column`, then repeat for `bowl`. The same command resumes after an interruption. Each 45-frame MP4 is verified before publishing. `capture.json` checks the build, tape, track and timing before reuse. Keep the output directory intact. Each take ends with `contact.jpg` and a silent `take.mp4`. Resume runs the entire input prefix and lets the poses settle for the last 60 ticks. Purely visual effects seeded by render time may differ at a restart.

The capture helper sets the game asset root even when the binary lives outside the checkout and checks for the exact recording length in the successful load message.

For the [stereo effects review](../sound.md), run `cargo run -p sound --release --example opening_fx -- column column.wav` and repeat with `bowl bowl.wav`. This checks the recording and camera length, applies the game’s distance falloff, approximates camera pan and omits the continuous bed. Join at unity gain. Use `SOUND_TRACE=1` for event timing and `SOUND_SOLO=<tick>` to hear just the cues starting on a tick. Keep the corresponding SRT files next to the silent captures for the script lines.

## Approach

**Pacing pass.** The older 67.4 s staged film reached the disturbance by about nine seconds. The first full gameplay cut spent 51.15 s on the approach, almost half the film. The new opening keeps the last bend, a close look at Dace and Maren and the Recruit running to catch up. It gives the tail two more attacks before capture. The ride alternates deck height with views along the tight lines. No time scaling, health edits, hits or forced outcomes enter either tape.

The first adjusted camera lost the injured gunner, the second roll warning, Bear, Thorns, Lance and the second harpoon shot in the prose read. The revised angles restore them. The reader measures the Reaver’s displacement, checks sight to the top of the cut drum and samples actual raised ground on the breach path. Review the rendered split and the outline of the back separately. The longest later event gap still covers several seconds while the cart is drawn in.

The 895-tick [march](../../../crates/sim/src/scene/column.rs) ends at `3a24ded1e363ebd6`. Dace takes the outside of the bend before crossing the bow. The earlier route took him within 2 m of the nose for 75 ticks, passing through the rail. He now stays 4.81 m from the nose at closest approach. As the Recruit catches up, the haulers take up their lines in succession and turn the cart west. Across the cut, the centre moves 1.23 m and the heading changes 1.4°. Both haulers start the hunt within a metre of their last positions, previously nearly ten. The Recruit still shifts 2.41 m. [Exercise the two routes](../../../crates/sim/tests/column.rs), including the 3,069-tick rehearsal. The longest wait with the entire squad still drops from 4.00 to 1.13 seconds. Watch for the dark silhouette against the rail around 260. The approach still directs attention down the empty road as the squad fans out left. The quarry first appears in the attack take.

**Check in motion.** At 671 follow Dace on the near side of the shell. The reader credits both hunters’ swings, but the armour hides the Reaver from this angle. At 860 see her committed to the wrong jump before the flash. Compare her second route at 1372. The cut at 1006 restores the impact and recoil but interrupts the anticipation. Both continuous alternatives lost Dace behind the gunner or the shell despite a clear ray to his chest. Find an angle that holds the brace through contact. At the mast, keep both versions identical through 2500 so the thrown Recruit has landed before easing the lens to a stop short of the branches.

Use the [approach read](../../world/intro/scene/README.md#the-approach) to check the runners’ paths, hauling lines and positions across the cut. Both tapes must replay with matching checksums. The offline recorders saved inputs without regional reports. Playing the march with the normal regional feed changed its checksum and skipped the attack. `game/src/story/feed.rs` selects the original advance method for just those two offline scene/build combinations, including capture. The local driver test also runs the actual ledger gate, input history and confirmation around every step. Normal games and other replays retain their feeds. The short take has its own replay marker (`scene=approach`), camera and dialogue. Keep the original `scene=column` replay start for the full trail. The test in `crates/sim/tests/column.rs` checks that all eight remain alive, both haulers stay attached, the cart covers at least 40 metres on the last bend or 260 on the full trail and both the cart and the Recruit reach the next set of marks within three metres. Keep Pell, the cage, physical tracks under the trees and the full party-count exchange on the remaining list.

## On the upper map

Use `--scene bowl` or `?scene=bowl` to run the crew on the upper map. Record and check it with
`BOWL_TAPE=/tmp/bowl.replay cargo test --release -p sim --test bowl_intro -- --nocapture`,
then run the prose check above with that path. The tape identifies the opening and
`arena=underfall` separately. Older High Plane takes still start on their own map.

- The formation faces back down the [trail](../../../crates/sim/src/underfall/bowl.rs). The quarry hunts freely underground. After an iron bites it must swim back to the start of RUN, then follow the escape route under its own power. A replay with a stable checksum once stalled within millimetres of the route. Require progress as well as equality.
- The intact upper land spans the future breach. With 150 m of its escape left, the running lure drives its back around BODY. The bank rises beneath the copse while the roof still holds. On the final bend the tip curls inward and drills through turf. A striking core must intersect the actual surface over the weak roof before it opens. The [loaded shelves](ground-break.md#implementation-and-checks) then fail outwards from the fault as the tail descends at its swim speed. In the early escape control, cutting both irons before the stroke must save the roof while leaving the raised bank. The two axe hands use ordinary drum inputs from their own positions. After the breach, line tension accounts for the vertical drop.
- The live rehearsal and menu Story both open the existing Recruit and morph start. The handoff requires both the living Recruit and the cart below the dividing height. Playback stays on the tape through its checksum. Test the released-cart control too.

The shown take opens the roof on frame 3266. Hold the impact and the breach in the same shot. Both gunners try once after 2.4 s to react to the blow. The nearer hand cuts on 3411. The replay looks ahead for the press to raise the rope axes, then follows each drum’s actual state for recoil. The far hand checks high behind the mast. One iron still pulls until the last runner leaves the bank. In the control, with Dace helping immediately on the second drum, both lines part and the released cart remains at about 190.5 m, with the falling cart at 157.4 m on frame 4088 (68.13 s). The simulation test compares both and checks the saved take’s final checksum.

**Checks on the new reveal.** The [routed take](../../world/intro/scene/bowl.replay) ends at `41b33963e7b013d8`. At 3170 cutting both lines kept the back up but stopped the slam. The actual strike intersects the surface at (−83.97, 190, 68.48) on 3266 while (4, 190, 62) still takes weight until 3345. With the new [framing](../../../crates/sim/examples/bowl_film.rs), the reader sees a 19 m tree tipping at 44.88 s, a 16 m tree at 46.52 s and the tip rising at 53.20 s. At 3220 come close enough to see the plate strike and turf crack under it. At 3298 cut high and watch the far shelf give at 55.53 s. At 3336 turf still separates the tip from the great arc, leaving room to mistake it for a second animal. Keep the lower axe view from 3363. Follow the remaining cable from 3462 to the exposed bend and sinking tip. Both tapes clear the central stem and four leaders under the camera’s crown estimate. Check the edges separately. Inspect the surviving cable at normal speed as well as through the reader. A centre ray can miss a tree and still leave a hunter obscured. [The surviving cable](ground-break.md#the-surviving-cable) must stay visible over the lip.

**First directed take.** The [camera plan and dialogue](../../world/intro/scene/README.md#upper-bowl-take) follow the real fight. The Recruit read missed the line parting and left 11.4 s blank after the tail vanished. The new track takes the broadside past the copse first, pulls out to show how far the back stretches, then returns to the tip, the strike and the drums. Its rings use the original purple meshes in `introland`, each fitted to the simulation's moving crest and joined to the descending root. The back slides along the track of disturbed earth, arching and twisting behind the moving front. The first joint runs from the buried root even before the roof tears. Watch closely for a gap, a floating plate or any part appearing suddenly at impact. The render mesh has no independent hits. Collision is the lifting land. The old lower-land broken-ground renderer must stay off here or it cuts the lake and reloads on impact.

Dace aims along the cart as its centre falls below 182 m and commits the cast below 179 m. Lashed riders must not catch the stationary lip on the way down. The old player step let them hang at 190 m while the cart kept moving their bodies, so Dace could no longer act. Tying in releases an existing grip and the player step skips the automatic catch until the rider unties. The same inputs now keep all hands free. The Bear appears on frame 4052 with the paw 5.70 m forward and 1.20 m to the side, over the deck. The [recorded adaptation](../../world/intro/script.md) keeps Dace’s final attempt within reach. The tail is over 100 m below him. The [Bear](../../design/kits/champion.md) tears through the remaining line at the pivot. It cannot shield anyone or slow a cart already falling. Check the recoil and the continuing fall together at normal speed. See [the controls](ground-break.md#the-last-attempt).

The wake ledge uses the same Maren name, Dual mage model, seat colours and skeleton as the fighting crew. The [four orders](../first-hour.md#waking-orders) now name the wagon first and end at the original twenty seconds. Over the last second her right hand lowers with a three-notch token. The token is a prop on her wrist. Picking it up and presenting it at the summit still need gameplay work and must stay separate from the Recruit earning the first notch at Harrowgate.

**Remaining direction.** Check the scale and continuity of the reveal. Add displaced turf and trees. The crew must see the back before the final blow. Verify that the new order reads at speed. The sidecar contains dialogue from the script. Add spoken delivery, a gameplay consequence for the last Bear, water cut and the approach from camp to the start of the torn trail. Check both axe grips at normal speed, the roof material, streaming, view, sound and first playable input in the game before promoting the branch.

## Documents

- [intro/script.md](../../world/intro/script.md): fourth draft of the script, who is in it, what the player should understand.
- [intro/staging.md](../../world/intro/staging.md): every position and time the film stages.
- [intro/systems-plan.md](../../world/intro/systems-plan.md): the plan for running it as a real fight, with snapshot bytes and build order.
- [intro/storyboard.html](../../world/intro/storyboard.html): third draft; the script supersedes its scene 2.
- [creatures/quarry/design.md](../../world/creatures/quarry/design.md): the burrowing quarry as a bred creature.
- [exploration 0046](../../design/exploration/0046_ground_that_breaks.md): the design for ground that breaks.

## Built, on the working line, behind flags

| Piece | State | Where / how to see |
| --- | --- | --- |
| Live eight-hunter attack | Developer rehearsal, through the ride | `crates/sim/src/scene.rs`, `crates/sim/tests/scene.rs`, `--scene` |
| The staged film (stand-ins, not the simulation) | BUILT, reference only; the owner liked the third flow | `crates/game/src/introfilm.rs`, `introland.rs`, `introcast.rs`, `introcut.rs`; `--introfilm`; films in [intro/film1](../../world/intro/film1) |
| Buried approach | `burrow::approach` stops at the surfacing radius. Hidden collision, warning and emerging hit volumes are checked on the High Plane. | `crates/sim/tests/quarry_burrow.rs`. Solid avoidance and moving ground remain open. |
| Tail sounds | Procedural warnings, impacts, breaking plates and running | [Sound index](../look-and-sound.md), [roll](../../world/creatures/quarry/sound_roll.wav), [run](../../world/creatures/quarry/sound_run.wav) |
| The quarry's tail | BUILT | `--quarry [metres]`, with `--crew` (five scripted hunters) or `--ride`; tests `crates/sim/tests/quarry.rs` |
| Ground that breaks | BUILT | `crates/sim/src/heave.rs` and `heave/`; `--heave`; tests `heave*.rs` |
| The harpoon cart | BUILT | `crates/sim/src/cart.rs`; `--cart`; films in [intro/cart](../../world/intro/cart) |
| Irons and lines | BUILT | `crates/sim/src/irons.rs`; films in [intro/irons](../../world/intro/irons) |
| Five abilities (Elementalist Vise, Champion Bear, Reaver Lever, Blood mage Thorns, Dual mage Twin lance) | BUILT, balance not done | key `0` in dev mode; `crates/sim/src/vise.rs`, `thorns.rs`; films in [intro/abilities](../../world/intro/abilities); tests `crates/sim/tests/abilities.rs` |
| The bowl above the pit | BUILT (block-out) | `crates/sim/src/underfall/bowl.rs` |

## Not done (state from the logs; verify before relying)

- The Look handoff (`git show 1e6404e96:docs/world/status/look.md`, 2026-12-26)
  confirms directed cameras over the live scene were never begun on the old branch.
  The new sweep and Vise shots are in `crates/view/src/rehearsal.rs`. Verify them on screen,
  finish directing the attacks and ride, add dialogue and cut into the pit.
- Check the handoff through the climb into the [existing class choice](../first-hour.md).
## Scene 3 during ordinary play

[The script](../../world/intro/script.md) asks for two signs after the fall.
[The west bank](../../../crates/sim/src/heave/pit.rs) uses the same plates,
footing, throws and camera clearance as the heave trials. Its buried path runs
east from (−124, 243) to (−8, 261), on the dry side of the lake. The lead
distance in the recorded heave drives both passes.

- At about two minutes a short warning precedes the swell. The bank rolls and settles.
- Four minutes later the bank breaks. The opening's purple ring meshes slide
  up through the seam and sink. Cross near either end where the crown settles low.
- The rumble reaches the Recruit wherever they stand. The water rings, the view
  shivers and calm Lakestilts face the bank. A hunter already fleeing can still run.

Run `tell journey champion --bank --save bank.replay` to visit the west bank,
wait for both passes and cross before resuming the climb. A guided run on
2026-12-29 reached the bank at 43.7 seconds, crossed at 392, climbed out,
took the lesson, lost and then won the hunt. Replay matched at frame 37,905.
The long deliberate wait is a test fixture. Inspect the rise and remnant in [the simulation checks](../../../crates/sim/tests/underfall_pit.rs).
On a sample plate 42 m along, the passing swell reached 1.61 m, the crest
rose 4.94 m, and 1.48 m remained. The back rose above half height there for
234 frames. The rider was launched and survived. The [sound test](../../../crates/sound/src/cue.rs)
rendered two non-silent warnings.
Judge the warning under the roar of the waterfall, the silhouette of the
back, the footing, foliage and the path onward in the rendered build.
The automatic pilot can reach the summit well before the second pass.
Check whether a new player sees either event without being told to wait.
The exposed back uses the heave as its path and has no independent combat
body here. The herd reaction does not cover every roaming species. A reward
from the seam and tree animation remain open.

## The owner's measure, when it resumes

Blind first-time players are asked who they are, what attacked, who sent them and whether they would go on.
The cutscene should make this clear "without just straight up telling the user".

## What the next take must show

The owner on the staged cut, “Probably the only thing that really lands is the reveal of the monster, and a bit of the elementalist's portion with the earth coming up around their feet before the ability comes out. It has the beats though, and the idea is the gameplay needs to look good enough and read well enough that it belongs in a cinematic”.

Keep the [cut's](../../world/intro/film1/cut1.mp4) sequence in the bowl above the Underfall, the scale of the purple creature's reveal and the ground moving at the caster's feet. Use the [individual gameplay captures](../../world/intro/abilities/) to judge the moves. The Lever was fifth to land. All five still need a readability pass.

### Before the pin

The owner, “I think the cinematic would read a lot better if the tail fought back during the fight. Bait, dodge, first hit, then a clash, a few neutral hits, the capture, then the lever. Right now the tail sits there longer than any of our monsters truly will. I think this may come from the gameplay earning the cinematic, but it's worth saying”.

The Elementalist now lets the first slam play out. Dace and the Reaver close on flank plate 8 and use normal attacks. They stop on a crack or leave recovery time before a possible roll. The tail can roll into a crowd, get up early, sweep or choose another hunter. After a roll Dace crosses the sweep to draw the next attack toward the opposite flank. The Vise waits for another landing. No new timing or outcome is applied to the monster.

The reader separates ordinary starts from swing contacts, damage before the Vise input from damage before the pin, and visible consequences from off-camera events. The first read caught Dace swinging five times without contact from too far away. It also missed Maren taking the roll behind the mast. The revised crew closes to four metres horizontally before attacking and the camera follows Maren and the plate from above the cart during a roll.

The 54-second tape preserves the ride after a longer fight. In the shown take Dace jumps at 3.47 s. Removing only his jump during the first sweep costs him 130 health. The first slam lands at 6.07 s. Both hunters connect twice, for 87 combined damage including follow-up ticks. The roll catches Maren for 290 at 9.87 s. A second sweep and slam precede the Vise at 15.13 s and pin at 15.92 s. The insert needed another two metres of height to keep all three Vise points visible. Across 18 replay checks the quarry attacks again before the pin every time. In the six short-recovery runs it rises before the roll threshold. The other twelve include a roll. Bait remains a tactical attempt. The creature still chooses its target.

### After the pin

The first Lever hit widens the crack a little. The Blood mage now waits for the Reaver’s **wrench** to move or shed plate 10. The scene test withholds the Reaver’s input and sees a crack without a Thorns input. Across six seeds and three rest timings it checks the input and effect order, health loss on the marked wound, second plate removal, both irons, eight riders and the recorded replay.

In the shown exchange the Lever appears at 17.65 s. At 18.25 s the wrench tears plate 10 off. Thorns starts at 18.48 s and bursts at 19.38 s on exposed flesh for 221 damage. At 19.92 s Maren casts and at 19.93 s **a different plate**, 12, comes off. The [script](../../world/intro/script.md) still calls for spikes through a crack and a lance finishing that same opening. The current take cannot show that claim. The reader now reports the wrench, burst and second plate separately.

Aiming at 10 from Maren’s usual station hit intervening armor or missed. Moving her station and aim to 10 with ordinary inputs dealt 195 there in six normal-timing seeds. Plate 12 stayed cracked and neither iron fired. Keep her on 12 while testing how to let a single wound feed the second shot. Both irons can still share one socket in this rehearsal. The first gunner’s launch at 19.95 s still falls outside the estimated sightline. Both catches are visible. Frame both engines for the volley next. Check what a fresh viewer sees in ordinary gameplay and again on film before judging the handoff.

### What the lash changes

[Record both rides](../../world/intro/scene/README.md#compare-the-ride-with-one-input-removed) using the same commands except for a single Recruit lash. At 23.80 s the second line pulls taut. The cart turns as well as accelerates. `Cart::deck_velocity` includes the local velocity of that turn. The unlashed Recruit at the stern clears the edge at 24.00 s and lands on the ground at 24.20 s, unharmed but left behind. The lashed Recruit stays aboard. The four later slams land 35.7 to 49.2 m ahead of the cart. The opening reader now reports the separation and distinguishes the airborne and lashed outcomes. For the upper map use the live controls above. The High Plane ride has no roof to break.

The new boarding path exposed an early solo shot in the short-recovery seed 1000. It turned the quarry away before the second iron could land. The gunners now allow a paired shot as long as reloading a lost iron would take. The timing still depends on the actual line of fire.

### On screen

The frame 430 Chromium capture (7.17 s, before this timing change) shows the raised stones around the tail and cart, but the caster is tiny. Even with `shot_bare=1`, the High Plane title, morph tutorial and Bare Hands controls overlap the fight. The web mouse hint was separately hidden. Model loading timed out under software rendering. Clear the overlays for playback, bring the caster and first stones closer, then watch the motion with models loaded. The prose cone cannot prove visual legibility. Keep the High Plane as a mechanics test only.
