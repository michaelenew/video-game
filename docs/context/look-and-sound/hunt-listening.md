# Hearing the hunt

[Player replays](../sound.md#player-replays) · [Fight standard](../intent/fight-feel.md) ·
[Repeating the fight](../creatures/exchange.md)

A hunter should hear the animal taking weight, the rush past them and the
moment it offers a flank. Compare the same volume throughout. Listen without
the picture first. Can you tell two air swings from two clean cuts? Can you
hear the next move before a hit? Check in motion again with the camera turning.

## What moves the sound

- `crates/sound/src/cue.rs` reads the generated move clock and `world::stands`.
  The stored root is the start of a charge until the move ends. The animal
  and the listener can have crossed by then. Use the moving root for wounds,
  breath and the bearing of a blow in the [prose rig](../code/play.md).
- The first tick of startup begins a snarl, scrape or rattle. Short overlapping
  sounds let a stopped animal fall quiet. An interruption may leave up to
  twenty ticks of the last pull. Only real active frames release the air.
  The active sound carries from its launch position. Subsequent hoof contacts
  follow the body. They group a stride into one sound using the limb length
  and distance travelled by the plated charge. The ground wave takes its own
  location and material from `world::blow_out` on the last live tick.
- Raised plates knock. The exposed cut bites into hide. Damage changes how
  long the edge drags and the depth of the hit. Listen for the falling breath
  on the first tick of `spent_cue`. The old rising growl sounded like a new
  threat. The opening tail retains its own warnings. All synthesis is local
  to the game. There are no external recordings.
- `play` reports sounds in observations and walks, without naming a planned
  move from the sound alone. The blow described by `tell` distinguishes
  shell and hide. Check sound in motion as well as those accounts.

## Listening comparison

The seed 1 Champion [side and late takes](../creatures/exchange.md#seeing-the-charge-from-the-side)
on simulation `8f11cdc82` are a timing reference. Recheck after herd or road
changes. The old mix gave only the hunter’s steps through the warning.
The side cuts sounded at 15–17 metres, well to the right, though the animal
stood about 10 metres straight ahead. The last cut in the late take sounded
well to the left. An early revision sounded like gunfire during the run and
shake. Compare the revised lower hoof contacts and irregular loose plates.

- Charge at 1210, release at 1275. The late approach takes 350 at 1304.
  The side approach should have air and hooves but no contact on the hunter.
  Listen for the two grouped strides at 1305 and 1317, breath at 1326,
  then three centred cuts at 1367, 1390 and 1418. Only the last lands when
  late. The next rattle begins at 1426. The stamp reaches turf at 1545.
- For a short warning compare `Champion rush 1` at 1629 and its kick at 1651.
  Check `Champion learning 1` at 1507 for the club and 1550 for the hit.
  Check an Underfall crossing with the waterfall up and a rush breaking water.
- All five full takes matched their checksums. The offline mix dropped no
  starts, with at most nine starts in one tick and eleven simultaneous
  one-shots. A live picture can batch several ticks. Recheck on real audio
  hardware. The review pan approximates the listener and the hoof groups
  do not reproduce each visible foot.

## Hearing the den spitter

**ON BRANCH `codex/den-sound`.** In the [den comparison](../places/underfall-exchange.md#whose-hit-was-it)
a player watching the guard needs to hear a second mouth. The ordinary short
snarl and rush of air blended into spear hits and the guard's creaks.
[Original synthesis](../../../crates/sound/src/foley.rs) narrows the breath
through the lips and breaks it up with short, rising bubbles. Keep the pop
soft enough to hear a separate hit.

- For generated `Spit` moves, [animal](../../../crates/sound/src/cue.rs) begins
  one wet intake at the jaw on the first tick. The voice can finish after
  an interruption, bounded by the remaining windup or 15 ticks. Only a
  thrown segment on the first active tick gives a wet pop at its source,
  lasting at most five ticks. The [walk](../../../crates/play/src/passing.rs)
  describes those sounds without identifying a hidden attacker.
- Run `den_spit_only_pops_when_the_shot_leaves_the_mouth` in sound and
  `wet_cues_describe_the_sound_without_naming_an_attacker` in play. Compare
  [replays](../sound.md#player-replays) of `7 step` and `7 clear` at speed.
  Listen for the wet draw during the guard's approach and for its absence
  after the small animal dies.

### Den listening comparison, 2026-12-31

On the same `7 step` replay as `427433e1b`, seven successive draws in
`133a172a2` sounded like repeated zaps. The revised breath catches at
different points and the bubbles cluster around that catch. Compare
63.45–69.75 seconds at the fixed review level. The draw still cut through
the guard's creaks in mono. In stereo its source moved from the left
towards the right as the hunter turned. The pop can blend with a hit.

- At 3829 the draw began on the left, followed by a pop at 3844 and a
  hit at 3847. At 4085 the draw was near centre. The pounce at 4215 kept
  its snarl. Only the ten draws and launches changed across the full tape.
- In `7 clear` only two draws and launches changed. The last pop at 3674
  preceded the kill. No wet sounds carried into the guard encounter.
  Both replay checksums matched. The offline mix peaked at nine starts per
  tick and eleven voices, with zero drops. Output peaks stayed at 0.861
  and 0.867 respectively.
- Real speaker placement, device timing and whether a new player turns
  towards that second animal still need live play.
