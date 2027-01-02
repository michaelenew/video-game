# How the game looks and sounds

[Owner direction, 2026-12-29](principles.md) — Show by default. Restrict player-facing text to what the current context requires.

Colour, surfaces, shapes, characters, animation, hit effects, ground cover and sound. Almost all of
it is **derived by code** (no painted textures, no recorded sounds), decided in small crates with no
engine (`look`, `view`, `anim`, `sound`) and only drawn or played by `crates/game`. The Look lead's
own log, latest offers and known faults: [look-and-sound/look-stream.md](look-and-sound/look-stream.md).

- [Sound lead, effects and listening checks](sound.md) covers sourcing, auditioning and revising effects, starting with the opening.

## Already exists: check here before asking for it

- [Crew at the mast](look-and-sound/crew.md) covers the Recruit's hitch, moving under tow, the two-handed axe grips, the missed stroke and the cut line.
- The [live opening fight](first-hour/intro-scene.md) tracks the first sweep and cuts above the cart for the Vise (`view::rehearsal`).
  The earlier `introcut.rs` covers stand-ins. The original Look handoff at `1e6404e96` says no live camera code was waiting.

- **Creatures have grown skins**, not only boxes. BUILT. The cast is grown from species tables by
  `crates/game/src/grown.rs` and `contour.rs`; a crossbreed by the same growth
  (`crates/game/src/bred.rs`); nine bred Underfall kinds have a baked skin
  (`crates/game/assets/bred/`, `BAKED` in `crates/game/src/bredskin.rs`; `./scripts/bake-bred.sh`).
- **A "flesh" pass gives 24 bred kinds muscle, haunches, bellies and necks**, in the hit boxes too.
  BUILT 2026-12-24. `FLESHED` in `crates/sim/src/breed/build/flesh.rs:43`; only applies when a genome
  equals a table row whole; Oven `bred_flesh`. [Notes](../world/creatures/notes/flesh/README.md).
- **Sheet tools**: `scripts/bred-sheet.py`, `breed-sheet.py`, `bred-silhouettes.py`,
  `breed-motion.py`, `bred-before-after.py`; `cargo run -p look --example brood`. The box sheets show
  boxes only, **and the owner judges animals only with the full grown skin, in daylight, with a
  fighter for scale** (2026-12-27).
- **Three creatures (ridgeback, galewing, mantis) and five classes have built models**: `crates/game/assets/*.glb`.
- **One command turns on the prettiest picture**: `cargo run -p game --release -- --pretty` (`?pretty`).

## Colour and sky (`crates/look`)

- Four stacked modules: `sky`, `palette` (surface colour), `edge` (accent and outline), `skies` (one
  table, a sky an arena, from which the palette follows). BUILT.
- Judge without the game: `cargo run -p look --example skies` or `palettes`. **Judge lit
  (`palette::lit`), never raw albedo.** Loop: derive, look, tweak, fold the tweak back (`CLAUDE.md`).
- Other `look` tables: `hit` (six kinds of blow), `cover`, `hide`, `magic` (creature magic marks),
  `brood` (bred coats), `class` (class colours), `targets` (course boards), `strew` (roof crystals).
- Map sketches: `cargo run -p look --example valley`, `atlas`, `eyeview`, `cover`.

## Surfaces and painting

- `crates/game/src/paint.rs` + `paint.wgsl`: the one material for everything standing still (vertex
  colour, lit). A shader that fails to compile is silent; check by screenshot or with
  `--features bevy/bevy_log`. New mesh/material pairs go on `crates/game/src/warm.rs`'s list.
- **Painted (Guild Wars 2 brush) looks**: BUILT 2026-10-15, **opt-in** (`--look brushed`) since 10-16
  because it costs too much. [painting.md](../design/painting.md) (read "What did not work" and
  "Picking it back up"). Strokes as quads: `crates/game/src/splats.rs`, `splats.wgsl`; the brush:
  `crates/look/src/strokes.rs` (built also as `crates/strokes`), numbers `look/src/wash.rs`.
- **The rule**: the brush is a primitive, never a per-pixel search and never a texture of a painting.
- **Painted characters**: `--painted-cast`, `crates/game/src/brushwork.rs`. The owner's rules P1-P10,
  what was refused, and the recipe: [cast-look.md](../design/cast-look.md) §4;
  [0025](../design/exploration/0025_painted_in_motion.md).

## Shapes: what a box is drawn as

- The collision box is the truth and the form is drawn inside it. BUILT:
  `crates/game/src/forms.rs` `form_of`, `crates/game/src/forms/`, `shapes.rs`;
  [forms.md](../design/forms.md). The town is `crates/game/src/town.rs`, the land `land.rs`, loaded
  by distance by `stream.rs`.

## Characters (a script, not a file)

- Six classes are skinned models built by `art/<class>/build.py` on `art/lib/`; never edit a `.glb`.
  BUILT 2026-10-20/21. `art/blender.sh art/reaver/build.py`; [art/README.md](../../art/README.md);
  [0024](../design/exploration/0024_a_character_done_properly.md); loading `crates/game/src/models.rs`.
- The Recruit wears an undyed smock, a waist sash and brown trousers. The reference body
  shares the Champion’s clips, but `models::model_of` and `Model::shown_as` use the actual class.
  Rebuild with `art/blender.sh art/recruit/build.py --size 1024`. The first asset used Blender 4.3
  with the garment shell taken at the cloth gap on a 5.8 mm distance grid, then smoothed.
  The standard Blender 5.2 builder also bridges small hollows, so check folds on regeneration.
  `crates/game/tests/model.rs` checks the skeleton and dye material. `view::arms` reads the
  Recruit’s carried weapon directly, even during attacks.
- Judge lit, in the game: F6 walks round a fighter; `SHOT_PORTRAIT`, `SHOT_SPIN` with
  `./scripts/reel.sh` ([cast-look.md](../design/cast-look.md) §5 has the commands).
- Creature models (`ridgeback`, `galewing`, `mantis`): `art/<name>/build.py`, skeleton from
  `cargo run -p anim --bin export_beast`.
- PAUSED: a faceted style study, `art/parked/facets.py`. Gear tiers: a look only, not a system
  ([0026](../design/exploration/0026_gear_tiers.md)).

## Animation

- Pose is a pure function of the snapshot; 21 joints, `crates/view/src/skeleton.rs`. Clips are
  recipes in `crates/anim/src/clips/`, baked by `cargo run -p anim --bin bake`; creatures in
  `crates/anim/src/beast/`, `bake_beast`. BUILT; [animation.md](../design/animation.md).
- Check without the game: `cargo run -p anim --bin preview -- <clip>`; `--bin audit` draws each
  move's hit volume over the hands.
- Run, walk, sideways and backward are fitted from motion capture (`clips/recorded.rs`, 2026-12-25);
  seen on the Champion only.

## Hits and attacks on screen

- On by default: numbers, a cut line, rings, tint and shove, the same on a fighter as on a creature.
  BUILT 2026-12-26. `look/src/hit.rs`, `game/src/hitfx.rs`, `hits.rs`, `view/src/hits.rs`; `--hits off`.
  [hits/README.md](../world/hits/README.md) (the owner's choices), [films](../world/hits/films.md).
- **Owner's rules**: generic hit signs stay plain, nothing thrown; richness belongs to a move's own
  animation; lines follow the blade's path, lightning dances, rings never sit still.
- A [heavy knockdown](intent/recovery.md) draws the fighter with trailing arms
  until an air recovery opens, when a knee draws in. On descent the palms reach
  for the landing, the shoulders give and the legs sprawl. Once the palms take
  weight again the fighter can spring up or roll. Waiting brings one foot under
  the hips before standing. Native play and Quick Eye use the same snapshot pose.
  The [presentation test](../../crates/view/tests/presentation.rs) checks palm and
  knee clearance and the height of the head through the rise on every body build.
  The [prose harness test](../../crates/play/tests/fight_words.rs) takes the
  Champion’s Shockwave and chooses each exit from the reported body position
  through ordinary jump, directional dodge and wait commands.
- [Spear contact at the den](places/underfall-exchange.md#seeing-the-spear-land) follows the posed joint that the weapon touched. Compare the guard’s haunch with the nearer leg.
- Trails: `game/src/swing.rs`, `slash.rs`; the Reaver's ink spray `impact.rs` (stays, by the owner).
- The testers' tool once left the look at the floor after an attack
  ([attack-look.md](../world/status/attack-look.md)): mended in `crates/play/src/intent.rs` (`LEVEL_DOWN`).
- Camera (2026-12-27, BUILT): the arm passes through creatures near the fighter, what it crosses is
  drawn away, and one's own weapon thins as the eye nears it. `crates/view/src/camera.rs`, `arms.rs`,
  `crates/game/src/beast.rs`, `wild.rs`, `bredskin.rs`; check `crates/view/tests/camera_by_a_creature.rs`.

- A hand thrust in the [crossing](places/underfall-exchange.md) used
  to send a long gold line and white hoop across the camera, even
  when the spear went straight away from the eye. Keep the short
  strokes at the entry point. There is no second missile. The spitter
  has its own visible jet and splash. Its hit still rocks the hunter.
- Recoil must turn about the feet as they move. Pivoting around the
  start of a rush swings the whole animal away from its collision.
  Fade the extra motion over the last six ticks of windup. On a live
  attacking limb the striking pose wins, with the hit tint and streak
  still visible. The [recovery test](../../crates/view/tests/first_hunt_spent.rs)
  checks that a strike during contact cannot throw the animal off its
  feet a second time when it relaxes.

### Generated creatures in contact

- Author the forecast on the body in `sim::breed::strike`. The first quarry paws while it
  crouches, gallops in proportion to ground covered and skids into its stop. A step or
  stomp should read from the planted and raised feet before any particle appears.
- [Tracks](../../crates/view/src/spoor.rs) samples the posed feet and `world::blow_out`
  on simulation ticks, including replay and rollback. [The renderer](../../crates/game/src/spoor.rs)
  throws material back on a driving step and ahead of the braking claws. Each skid
  follows the foot's last sweep. The scars fade and have no collision.
- During a rush warning the forefeet rake in turn. At each grounded contact,
  fan the water or grit out on that foot's side. In a head-on view at the
  [ford](places/underfall-exchange.md), the old spray disappeared behind
  the legs. Watch the rakes separately from the larger splash at launch.
- A stamp can hit a hunter before its pressure wave reaches the floor. Keep the cracks
  on the wave's own tick, centre and radius. The centre uses the body's height, so
  `continuous_bank` checks support and the intervening slope before projecting a wave
  farther than 0.8 m vertically. Ordinary steps keep the shorter cutoff.
- On the [Harrowgate side approach](creatures/exchange.md#seeing-the-charge-from-the-side)
  at `b10784801`, the downhill wave at frame 1545 sat 1.22 m above the floor. The old
  cutoff lost the mark entirely. Recheck after terrain changes with a fresh tape.
  Inspect the posed foot as well as the mark. Quick eye draws only the current tick.
- **Stamp check, 2026-12-30.** At `0306563ba` the `side` hunter took damage at 1534
  from the raised shin. Replaying those inputs with [the hoof contact fix](creatures/first-hunt.md#pressure-after-the-first-job)
  gives one hit at 1540 from the descending foot. The `late` hunter clears the foot
  and takes the wave at 1545. Check both grass skids at 1325 and the single fracture
  under the hoof at 1545 in each take. Re-record after changes to the simulation.
- `./scripts/cargo.sh test --release -p view --test spoor -- --nocapture` prints
  contact ticks. Verify at normal speed and step the frames around those ticks in
  a native replay (`SHOT_REC=from,to,1`). Check ground contact, sight of the hunter,
  the last dangerous frame and whether the opening reads without relying on colour.

## Ground cover and terrain art

- Grass, sedge, reeds and flowers on the Underfall, drawn only: `look/src/cover.rs`,
  `game/src/cover.rs`, `cover.wgsl`; [cover-budget.md](../world/ground/cover-budget.md). BUILT 12-09.
- [Wood above the lake](look-and-sound/trees.md) covers the Underfall giant and the bowl groves.
- Trees, bushes and stones by distance: `game/src/growth.rs`. Pictures `docs/world/ground/`.
- **Owner's rules**: ground must be intricate and naturally shaped, never box edges.

## Sound (`crates/sound`)

- A sound is computed from the simulation's numbers; nothing recorded. BUILT 2026-10-08. **Nearly all
  unheard by a person** (only footfalls were reported and remade). [sound.md](../design/sound.md) §7 is
  the listening list, the parry chime first.
- `cargo run -p sound --example sheet` renders the original palette to WAVs and spectrograms.
  Use [the sound lead’s review commands](sound.md) for live opening and gameplay effects.
  `sound/src/cue.rs` reads the simulation, `patch.rs` and `foley.rs` make waveforms, `game/src/sound.rs` only plays.
- [Quarry warnings, roll, plate sounds and run](../design/sound.md) ported from `7abdb71be` and `6078bbbbb`.
  See `cue::quarry_tail` and the [sound sheet](../world/creatures/quarry/sound_sheet.jpg). Human listening is still owed.

## Screenshots and films

`./scripts/setup-tools.sh shot` once. Every variable is listed in `crates/manual/src/lib.rs`
(`./scripts/help.sh`); the hooks are `crates/game/src/shot.rs`.

| Want | Use |
| --- | --- |
| One picture | `./scripts/screenshot.sh out.png 20`, with `DEMO=0 SHOT_FRAME=150` |
| Stand somewhere, look somewhere | `SHOT_AT=x,z SHOT_YAW= SHOT_PITCH=`; free camera `SHOT_EYE=` |
| Several places in one start | `./scripts/places.sh target/p 'x,z;x,z'` (not for a hand-over picture; its timing against the simulation drifts, so for a picture of something that lasts frames use `DEMO=0 SHOT_AT=x,z SHOT_YAW=r SHOT_FRAME=n SHOT_IDLE=out.png --camp-save '<line>'`, as the camp's [veteran shows](../world/first-hour/answers/README.md) were) |
| A film or contact sheet | `./scripts/reel.sh name display frames gap VAR=.. -- args`; `SHOT_PRESS=` presses moves |
| Wait until the scene is drawn | `SHOT_IDLE=out.png` (`SHOT_FRAME` counts simulation frames only) |
| Character close-up, turntable | `SHOT_PORTRAIT=seat,deg,dist,height SHOT_SPIN=` |
| Pose a creature's move | `SHOT_MOVE=`, `SHOT_BRED=`, `SHOT_STONE=` |
| A camp hand-over | `--camp-save '<Start line>'` (`sim::harrow::start::recruit_with_plate_start(class).to_line()`) with `DEMO=1 SHOT_PRESS=_:5,TAKE:1,_:99999 SHOT_FRAME=n SHOT_IDLE=out.png`; the flash is frames 5 to 95, an open column of light with a ring and motes ([film](../world/first-hour/advancement/film_sheet.jpg)); `SHOT_REC=2,104,6 SHOT_OUT=p` films it; **a film with sound: `./scripts/advancement-film.sh <class> out.mp4`** (chime from `cargo run -p sound --example advancement`; 3 s at game speed; [Champion](../world/first-hour/advancement/advancement_champion.mp4), [Reaver](../world/first-hour/advancement/advancement_reaver.mp4)); the new body is in plain view from frame 0, the light is beside and round it, never over it; the camp's hunters are veterans (cape, dulled colour) so the bright new body is not their twin; wide shot: `places.sh` with `'-65,0@0,-0.05'` (yard metres = map metres) |
| The lit way to the hunt | `./scripts/places.sh target/way 'x,z@yaw,pitch;...' --camp-save '<recruit_camp_start().to_line()>'` (the first place is a loading frame: repeat it; yaw in radians from +x toward +z, west is 3.14); the way is none by default (2027-01-02, the owner), or stakes with lanterns, or lozenges (`WAY_LOOK` in `camp/guidance.rs`, or `--way stakes` / `--way lozenges`, `--way none`: nothing drawn, [none](../world/first-hour/way/look_none.jpg); pooled, depth-tested; [stakes](../world/first-hour/way/look_stakes.jpg), [lozenges](../world/first-hour/way/look_lozenges.jpg)); the way back (plate held) is the same with `recruit_with_plate_start(class).to_line()` as the start (it stands the seat on the hunter's mark; `places.sh` moves it, e.g. `'-190,58@0,0;-120,45@0,0'`, east is yaw 0); the opening look is `DEMO=0 SHOT_FRAME=150 SHOT_IDLE=out.png` with `--camp-save` (the east arrival's start line, on the rise, is `cargo run -p sim --example camp_plan -- line`: `recruit_arrival_start()`; the bend's is `recruit_camp_start()`; `SHOT_AT=x,z SHOT_YAW=3.14159` walks the road; [pictures](../world/first-hour/east/arrival_look.jpg)) (under `xvfb-run`, `WGPU_BACKEND=vulkan`) |
| Frame cost | `./scripts/profile.sh out.log 45 --arena ...` |

Traps: the software renderer is slow, so a heavy look needs a longer wait or land is missing; never
read speed off a picture build; the game binary is reused by `./scripts/game-bin.sh`.
