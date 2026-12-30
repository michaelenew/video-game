# Code map: `crates/game`, screen, menus, online, sound, tools, film

Paths are under `crates/game/src/`; the number is lines. Back to [game.md](../game.md).
What the HUD says is decided in `view::hud`, `view::bars`, `view::hits` ([view.md](../view.md)).
Subject page for what a player meets: [first-hour](../../first-hour.md). All BUILT unless said.

## HUD

| File | What it holds (main items) |
| --- | --- |
| `hud.rs` 2017 | Health, rounds, action frame readout, class meters (Champion momentum and tempo), online and hill text, seat rows, class buttons (dev, F8). |
| `vitals.rs` 611 | Top left and right: name, health, meters, the score. |
| `tiles.rs` 373 | The button tiles at bottom centre. |
| `bars.rs` 323 | Creature health bars (`view::bars`). |
| `hits.rs` | Damage numbers (see [bodies.md](bodies.md)). |
| `crosshair.rs` 211 | The crosshair: fixed at screen centre; the camera moves. |
| `typeface.rs` 156 | The reading face (Alegreya) and sizes and colours. |
| `voice.rs` 373 | The dying hunter's words over a black fade; hides `Hushed` HUD. |

## Hints and teaching

| File | What it holds |
| --- | --- |
| `tutorial.rs` 384 | The class halls' checklist ([tutorials](../../../design/tutorials.md)). |
| `course_hud.rs` 394 | Challenge-course clock, best, keys. |
| `course_hint.rs` 253 | Moves a course part needs, drawn with key caps. |
| `records.rs` 128 | Best course times, per player. |

## Menus and choosing

| File | What it holds |
| --- | --- |
| `front.rs` 1507 | The front door: `Screen` (Landing, Courses, Hunts, Versus, More, Settings, Friends, Travel, Paused), `lands`, `draw` ([doc](../../../world/front-door/README.md)). |
| `menu.rs` 692 | The Esc menu, dev mode's extra rows, replays, fast travel. |
| `picker.rs` 669 | Which creature, arena and temper (`start`, `toggle`, `next`, `next_stage`, `temper`). |
| `trophies.rs` 272, `cairns.rs` 304 | What this player has beaten and touched, kept outside the fight. |
| `settings.rs` 302 | Mouse speed, FOV, volume, delay; `key = value` file. |

## Host, online

| File | What it holds |
| --- | --- |
| `platform.rs` 1049 | Flags and query string (`Options`, `flag`, `value`, `env`), where saved files live, panics, what the browser lacks. |
| `online.rs` 1237 | Playing a person: `Driver`, rooms and links (`link_of`, `join`, `leave`), pacing, `announce`. Netcode is `crates/net`. |
| `bake.rs` 127 | Commits a tuning session (desktop only). |

## Sound

| File | What it holds |
| --- | --- |
| `sound.rs` 439 | Plays `crates/sound` cues: `Soundscape`, `play`, `roar`. Decides nothing about timbre ([sound.md](../../../design/sound.md)). |

## Developer tools

| File | What it holds |
| --- | --- |
| `palette.rs` 423 | F7, the Oven: every tuned number live (`Palette`, `UiFocus`). |
| `hub.rs` 1123 | F9, the animation hub: timeline, key editor, IK, save and re-bake (`anim` crate). [animation](../../../design/animation.md). |
| `debug.rs` 854 | F1 overlay: hit and hurt boxes, guard arcs, shields, mechanic markers. |
| `shot.rs` | `SHOT_RENDER`, `SHOT_IDLE`, `SHOT_OPEN`, `SHOT_FILM`, `SHOT_REC`, `SHOT_PLACES`. |

### Capturing combat feedback

Bevy screenshots including `SHOT_REC` omit egui. Even a frame with visible
tiles and crosshair can lose all damage numbers, creature health bars and
dialogue in the file. Judge these in the live window. For repeatable captures
on an isolated X11 display, run the game and [window capture](../../../../scripts/film-window.sh)
on the same display, using the same first frame, last frame and step.

```sh
SHOT_FILM=100,120,4 "$GAME" --replay "$TAPE" &
game_pid=$!
scripts/film-window.sh 100 120 4 target/hud
wait "$game_pid"
```

Use a matching build and a tape that extends through the requested frames.
For a late insert, set `SHOT_PREROLL` to an earlier frame, e.g.
`SHOT_PREROLL=18900 SHOT_FILM=19112,19120,8`. Replay batches the initial
ticks, leaving time for trails and camera motion to settle before capture.
The script needs xwininfo and ImageMagick. It waits for each held frame by
window title and fails on missed frames. Set `FILM_WAIT` for waits longer than
600 seconds per frame. Use `SHOT_REC` for continuous motion and effects.

## The intro film (developer flag only; see [intro scene](../../first-hour/intro-scene.md) for its state)

| File | What it holds |
| --- | --- |
| `introfilm.rs` 3978 | `--introfilm`: the whole scene as a function of the film's time (`IntroPlugin`). [script](../../../world/intro/script.md). |
| `introland.rs` 2545 | The film's bowl, river, cave and the long body. |
| `introcut.rs` 791 | The cut film: shots over the action. |
| `introcast.rs` 777 | The stone and blood moves remade for close view. |
