# Every way into a mode or place today

From the code at 99127494. `platform.rs` turns a command line (desk) or a query
string (page) into one set of options, so every flag below works on both
(`--x` is `?x`) unless said. "Both" for keys is from the code; only Esc and the
click were tried on the page. Lines are in `crates/game/src/`.

## Flags and query strings

| way in | where it goes | desk / page | back? | file:line |
| --- | --- | --- | --- | --- |
| nothing | Hearth's square, Champion | both | - | main.rs:174 |
| `--hunt [creature]` | hunt, default Ridgeback; unknown name gives Ridgeback | both | V, H | main.rs:152, picker.rs:46 |
| `--temper [n]` | hunt temper; also lets T offer all | both | T | main.rs:155, 201 |
| `--arena <name>` | a named place, course or stage | both | V; menu World | main.rs:154 |
| `--versus` | proving ground, class pick, round | both | V | main.rs:174 |
| `--tutorial [class]` | that class's hall | both | V; menu World | main.rs:182 |
| `--underfall` | the Underfall map | both | V leaves; no menu or key back | main.rs:167 |
| `--novice` | Underfall as a Novice (X, Z) | both | same | main.rs:167, novice.rs:69 |
| `--morph` | Underfall with morph keys (X, Z) | both | same | tended.rs:81 |
| `--range <name>` | a creature range with its hunt begun | both | V | main.rs:259 |
| `--open` | every waystone lit | both | restart | main.rs:196 |
| `--p1`..`--p4`, `--players n` | classes, seat count | both | Tab | main.rs:231, 246 |
| `--bot <level>` | sparring bot | both | keys 1-4 | main.rs:861 |
| `--room`, `--key`, `--board`, `--broker` | a room (`board=tabs` page only) | both | menu Leave | online.rs:259-470 |
| `--peer`, `--port` | direct to another machine | desk only | menu Leave | online.rs:496 |
| `--join <link>` | the link's room | desk only (page: open the link) | menu Leave | platform.rs:271 |
| `--replay <file>` / `--record` | play a tape / save each round | desk (replay); record both | - | main.rs:911, 965 |
| `--dev` | Oven, overlay, debug lines, every cairn | both | F10 | main.rs:2283 |
| `--help` | prints the manual and exits | desk | - | main.rs:290 |
| `--delay`, `--look`, `--exact`, `--pretty`, `--profile`, `--no-*` | netcode and drawing knobs, not places | both | - | online.rs:568, profile.rs |

## Keys

Keys are dead while a text box in the menu has the keyboard (except F10, F7).

| key | does | dev only? | back? | file:line |
| --- | --- | --- | --- | --- |
| click | capture the mouse, close menu and bag | no | Esc | main.rs:9527 |
| Esc | menu (or shuts the bag); no quit in it | no | Esc, click | main.rs:9537 |
| H / Shift+H | hunt Ridgeback or back to versus / next creature | no | H, V | main.rs:8337 |
| V | Hearth's square | no | - | main.rs:8346 |
| N / Shift+N | next jump course / next versus stage | no | V | main.rs:8354 |
| T | next temper of this creature | no | T round | main.rs:8365 |
| Tab | cycle your class (locked in a versus round) | no | Tab round | main.rs:8229 |
| Enter | ready in the class pick | no | - | main.rs:8320 |
| Backspace | restart the fight | no | - | main.rs:8328 |
| P, ], [ | pause, step, step back ([ offline only) | no | P | main.rs:8166-8185 |
| 1-7 | dummy: still, block, attack, second player, bot easy/normal/hard | no; offline only | 1 | main.rs:8372 |
| 1-5 | pick a class at the top of the Novice's climb | no | - | main.rs:8282 |
| X, Z, F | take, salve or feed (`--novice`, `--morph`) | flag only | - | main.rs:8262 |
| Y | save replay | no | - | main.rs:8393 |
| B | bag, valley only | no | B, Esc | keep.rs:1098 |
| G | rehearsal of a double jump; replaces the fight | **yes** | ends itself | main.rs:8209 |
| F1 / F2 | overlay / freeze skeleton | no | same key | main.rs:8221, 8226 |
| F6 | close look at a fighter | no | F6 round | inspect.rs:65 |
| F7 | the Oven (tuning) | **no** | F7 | palette.rs:190 |
| F8 | hide class buttons (on by default) | no | F8 | hud.rs:2069 |
| F9 | animation hub | **no** | F9 | hub.rs:190 |
| F10 | dev mode on or off | no | F10 | main.rs:8150 |
| -, =, F3, F4, PgUp, PgDn | sensitivity, field of view, volume | no | - | main.rs:9468 |
| ; ' and keys round the arrows | player two | no | - | main.rs:9097-9131, 9504 |

## Menu, buttons and places

| way in | where it goes | desk / page | back? | file:line |
| --- | --- | --- | --- | --- |
| Create a room / Join / Leave / Start match | online | both | Leave | menu.rs:174-212, 273 |
| Tutorials row (5 classes) | that hall | both | World: The valley; V | tutorial.rs:71 |
| World: valley / opening | Hearth / the Warden hunt | both | the other; V | menu.rs:353 |
| Versus stages | a stage | both | V | menu.rs:391 |
| Training dummy | add, remove, behaviour, class (restarts) | both | same | menu.rs:487 |
| Fast travel | a touched cairn (valley, out of fights) | both | another | menu.rs:567 |
| Class button by the health bar | cycle class | both | F8 hides | hud.rs:2068 |
| page: Play with a friend / Fullscreen / Leave | reload into a room / fullscreen | page only | Leave; Esc | crates/web/game/index.html:276, 493 |
| doors and waystones in the valley | walking between places | both | walk back | sim::valley |

## Launchers and scripts

| way in | what it runs | file |
| --- | --- | --- |
| scripts/play-windows.cmd, play-macos.command | install, pull, `cargo run --profile ship -p game`, args passed on | scripts/ |
| scripts/dev.sh | `game -- --dev` | scripts/dev.sh |
| scripts/play.sh | not the game window: the text "play" tool on stdin | scripts/play.sh |
| scripts/p2p-localhost.sh | two copies on one machine (not read for this) | scripts/ |
| GitHub Pages | the browser build | .github/workflows/pages.yml |

## Where the shown lists contradict this

- The manual (`--help`, and the list under the page) says `--underfall` is "a
  bare stub place with a lip and a few boxes"; it is a full map (underfall.jpg).
- It says Shift+H steps through "the Ridgeback and the ten after it"; the menu's
  list has 14 creatures.
- The page says "Six classes"; the menu's Tutorials and the dummy offer five
  (`class::ROTATION`).
- F7 and F9 are listed among ordinary tools and are not dev-gated, so any
  player can open the tuning panel and the animation editor.
- The manual's `--arena` examples do not mention leaving: only V or the menu's
  World row does.
