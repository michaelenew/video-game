# Code map: command-line flags, `SHOT_*` and other variables, developer keys

[Owner direction, 2026-12-29](../../principles.md) — The unformed morph waits in the wreck. Older descriptions of a starting follower describe superseded behaviour.

Back to [game.md](../game.md). The full wording is `crates/manual/src/lib.rs` (`SECTIONS`), printed by
`cargo run -p game -- --help` or `cargo run -p manual`. In a browser every flag is the query string
(`?dev`, `?p1=champion`), and every variable may be spelled there too (`?shot_frame=200`) or as a flag
(`--shot-frame 200`): `platform::env`, `crates/game/src/platform.rs`. Verified against the code 2026-12-27.

## Flags

| Flag | What it does | Read in |
| --- | --- | --- |
| `--help`, `-h` | Print the manual and exit. | `main.rs` |
| `--dev` | Dev mode: hitbox overlay, the Oven, dev keys. | `platform.rs`, `picker.rs` |
| `--p1`..`--p4 <class>`, `--players <n>` | Classes and number of fighters (2 to 4). | `main.rs` |
| `--bot <level>` | Start against the sparring bot (beginner to expert). | `main.rs` |
| `--hunt [creature]`, `--temper <0-3>` | Start a hunt; how clever it is. | `picker.rs`, `main.rs` |
| `--arena <name>` | Fight or run a course in a named arena, stage or valley place. | `picker.rs` |
| `--underfall`, `--valley`, `--versus` | Start on the Underfall map, in the valley, or on the proving ground. | `main.rs` |
| `--open` | Every valley waystone lit. | `main.rs` |
| `--range <name>` | Walked into a creature range, egg behind you. | `main.rs` |
| `--tutorial [class]` | That class's teaching hall. | `main.rs` |
| `--course <name>` | A challenge course (`sword`, `hammer`, `spear`, `together`). | `main.rs` |
| `--quarry [m]`, `--ride`, `--crew` | The quarry's tail hunt; ride already begun; five classes at once. | `main.rs` |
| `--cart` | A war sledge ahead of player one (dev words are Home, End, Delete). | `main.rs` |
| `--heave` | Two fighters beside a line of ground about to break. | `main.rs` |
| `--novice`, `--morph` | Story starts a Recruit at the wreck. An unformed creature waits nearby until the player offers a hand. | `novice.rs`, `tended.rs` |
| `--picked`, `--front <screen>` | Skip the class pick; open on a front-door screen. | `main.rs`, `front.rs` |
| `--record`, `--replay <file>` | Save a replay each round; play one back (desktop only). | `main.rs` |
| `--hits both\|body\|stream\|rise\|off` | How a hit is shown (default both). | `hits.rs` |
| `--peer <ip:port>`, `--port <n>`, `--delay <frames>` | Direct two-player netplay; input delay. | `online.rs` |
| `--join '<link>'`, `--room`, `--key`, `--broker`, `--page`, `--board tabs` | Meet through a room (`--board` is the browser's). | `platform.rs`, `online.rs` |
| `--pretty` | Brushed look, painted cast and grown creatures at once. | `pretty.rs` |
| `--look brushed\|painted\|depths\|wash` | A painted look (opt-in). | `wash.rs` |
| `--exact <m>`, `--smear <share>` | Brush worked at the pixel within m metres; brush resolution share. | `splats.rs`, `wash.rs`, `governor.rs` |
| `--painted-cast` | Brush strokes on the Reaver, Champion, Blood mage. | `brushwork.rs` |
| `--grown-creatures` | Ridgeback grown by rule instead of the sculpted model. | `grown.rs` |
| `--box-creatures`, `--box-bred`, `--box-brackenmaw` | Draw as hit boxes. | `grown.rs`, `bredskin.rs`, `brackenmaw.rs` |
| `--introfilm` | Draw the intro cutscene to numbered pictures and exit. | `introfilm.rs` |
| `--scale <n>` | Pixels per page pixel in a browser. | `platform.rs` |
| `--profile` | Frame cost and every pipeline, every two seconds. | `profile.rs` |
| `--sync-pipelines`, `--quit-after <s>` | Compile pipelines like a browser; leave after s seconds. | `main.rs`, `profile.rs` |
| `--cascades <n>`, `--shadow-reach <m>`, `--shadow-map <px>`, `--shadow-filter hard\|gaussian` | Shadow settings, for measuring. | `profile.rs`, `onelight.rs` |
| `--no-outline --no-fxaa --no-prepass --no-wash --no-still --no-shadow-lookup --no-vsync --casters no-giants\|moving` | Take a pass or caster away, to measure it. | `profile.rs`, `still.rs`, `paint.rs` |
| `--no-growth --no-cover --no-crystals --no-glow --no-crystal-lights --no-growth-fade --one-light` | Underfall layers off; a page's one light on desktop. | `stream.rs`, `crystal.rs`, `paint.rs`, `platform.rs` |

## `SHOT_*` variables (screenshots and films)

Run with `./scripts/screenshot.sh out.png 20` or `./scripts/reel.sh` (needs `./scripts/setup-tools.sh shot`).
Set-ups are the `shot_*` functions in `main.rs`; render-side timing is `shot.rs`. Any of `DEMO`,
`SHOT_FRAME`, `SHOT_AT`, `SHOT_BARE` also skips the front door (`front.rs`, `lands`).

| Variable (all start `SHOT_`) | What it does |
| --- | --- |
| `FRAME=n`, `ALPHA=a` | Stop the simulation at frame n; draw a share of the way to the next. |
| `IDLE=path`, `IDLE_EXTRA=n`, `OPEN=path` | Picture once the scene is built; of the first frame after the opening cover lifts. |
| `RENDER=a,b`, `OUT=prefix` | Pictures on those drawn frames from launch. |
| `PLACES=x,z[,y][@yaw,pitch];...`, `PLACE_FRAMES=n` | Several places in one start (`scripts/places.sh`). |
| `FILM=from,to,step`, `REC=from,to,step`, `SLOW=n[,from]` | Hold frames for a screen grabber; film at game pace; slow motion. |
| `AT=x,z`, `AT2`, `AT3`, `AT4`, `FACE=a,b`, `FALL=1` | Stand fighters somewhere; turn them; leave one falling. (`AT3`, `AT4` are not in the manual.) |
| `YAW`, `PITCH`, `LOOK`, `LOOK2` | Camera bearing and pitch; pitch for a `PRESS` script. |
| `TRACK=path`, `WIDTH=w` | Native file with eye x y z and target x y z in metres per line for each simulation frame from zero. Overrides EYE while supplied. Optional width 320–3840 selects 16:9. |
| `PREROLL=n` | With REC and replay, step through recorded inputs in batches to frame n before returning to ordinary speed. Leave time for animation to settle. |
| `EYE=x,y,z,tx,ty,tz`, `CART_EYE=x,y,z[,h]` | Free camera; camera riding with the cart. |
| `PORTRAIT=seat,angle,dist,height`, `BEAST=angle,dist,height`, `SPIN=deg/s` | Camera round a fighter or the hunt's creature; turntable. |
| `HUNTER=deg,m,h`, `NO_HUNTER=1` | Camera round the dying hunter; leave him out. |
| `BARE=1`, `NOWATER=1`, `BASE=1`, `SHARE=s` | No HUD; water off; pre-slope-work camera; camera rise share. |
| `PRESS=R:20,_:2`, `PRESS2`, `STAND=n` | With `DEMO=1`, scripted keys per seat; stand still until frame n. |
| `DUEL=level`, `DUEL_FROM=n` | The sparring bot plays player one too. |
| `STRUCK=hit@90`, `HURT=frame,pct`, `CHASE=1`, `CLIMB=up\|down` | Force a blow on player one; hurt every creature; an egg chase; a creature on the platform. |
| `MOVE=name`, `STONE=stamp\|crack\|hurl[,from]`, `BRACKEN=x,z[,deg]` | Make a creature wind a move; a stone creature attack; place the first creature. |
| `BRED=m,apart,row,...`, `BRED_MOVE=move,frame`, `BRED_FREE=frame`, `BOXES=1` | Stand bred creatures; hold a frame of a move; release them; draw hit boxes over skin. |
| `BARS=dark,light`, `WEIGHT=n`, `MOMENTUM=n`, `FORM=weapon,n`, `BLOOD=1`, `REAP=1`, `TALLY=n`, `LOG=1` | Start a class meter or scene: Dual bars, Bulwark shield, Champion momentum and weapon shape, Blood mage's work, Reaping, Reaver marks; log her picture changes. |
| `NOVICE=X@60,...`, `MORPH=NEAR@5:1,...`, `MEAL=GIVE@120:16,...`, `TRAIL=...`, `LIT=n` | Novice and morph key scripts; a fed morph; the wounded hunter's trail; climb rests lit. |
| `SPLASHES=n,x,z[,age[,kind]]`, `SWING=uv\|alpha` | Hold splashes on water; draw the Champion's cut arc solid. |
| `CART_LASH=2,3`, `CART_GUNNER=1`, `CART_TOW=x,z`, `CRACK=n`, `STRIP=2,3`, `AIM_PLATE=n`, `CREW=classes` | Cart and quarry set-ups. |
| `DIST=m` | **Listed in the manual but no code reads it** (checked 2026-12-27). |

## Other variables

| Variable | What it does |
| --- | --- |
| `DEMO=1` | Player one is scripted. |
| `DEBUG_OVERLAY=1`, `OVEN=1`, `OVEN_SEARCH=text`, `BIND_POSE=1` | Start with F1 overlay, F7 Oven (and a search), skeleton at rest. |
| `ARENA_SETTINGS`, `ARENA_REPLAYS` | Settings file; replay folder. |
| `ARENA_TROPHIES`, `ARENA_TIMES`, `ARENA_CAIRNS` | Where trophies, course times and cairns are kept (`platform.rs`; not in the manual). |
| `ARENA_CHECKOUT` | Read models from, and bake into, this checkout (set by `scripts/game-bin.sh`). |
| `ARENA_BUILD` | The build stamp, at compile time (`build.rs`). |
| `INTRO_FROM`, `_TO`, `_STILLS`, `_OUT`, `_CUT=0`, `_SHEET`, `_BIG`, `_CHECK`, `_PROOF`, `_BODY`, `_CAVE` | With `--introfilm`: which stretch, stills, single take, checks. |
| `BAKE_BRED=1` | Makes the baking test write `assets/bred/` (`scripts/bake-bred.sh`). |
| `GROWN_OBJ`, `GROWN_LINES`, `GROWN_STAGES`, `BRED_DUMP`, `BRED_GAIT`, `BRED_ATTACK`, `BODIES=0/4` | Ignored `cargo test -p game` dumps of grown and bred bodies to `target/`. |

## Developer keys

| Key | What it does | Where |
| --- | --- | --- |
| F1, F2 | Hitbox overlay; skeleton at rest. | `main.rs` `tick_sim`, `debug.rs` |
| F3/F4, `-`/`=`, PageUp/Down | Field of view, mouse speed, volume (settings, not dev only). | `main.rs` `mouse_look`, `settings.rs` |
| F6 | Walk round a fighter up close. | `inspect.rs` |
| F7 | The Oven (live tuning). Bake writes and commits (`bake.rs`). | `palette.rs` |
| F8 | Dev: class name buttons on or off. | `hud.rs` |
| F9 | Animation hub: edit every clip live. | `hub.rs` |
| F10 | Dev mode on or off mid-run. | `main.rs` `tick_sim` |
| `8` | Idle dummy. [First job](../../intent/first-job.md) withholds added powers in every player mode. No player cast on 1, 0, Q, E, F, R or side buttons. Keep contextual F for feeding. | `main.rs` input readers, `Input::player_controls` |
| Tab | Change your class where classes are chosen. | `main.rs` `tick_sim` |
| `H`, Shift+`H`, `T` | Dev: hunt or not, next creature, next temper. | `picker.rs` |
| `N`, Shift+`N`, `V` | Dev: next jump course, next versus stage, back to the valley. | `picker.rs`, `main.rs` |
| `G` | Dev: play the double structure jump. | `main.rs` `rehearsal` |
| `P`, `[`, `]`, Backspace, `Y` | Pause, step back and forward, restart, save a replay. | `main.rs` |
| `1`-`7` | What the other fighter does (still, block, attack, second player, bot). | `main.rs` |
