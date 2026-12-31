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
