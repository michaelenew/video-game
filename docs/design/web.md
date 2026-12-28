---
status: decided
decided: 2026-09-14
---

# The browser build

```
./crates/web/build-game.sh      ->  target/web/
```

The same game, compiled to WebAssembly and pointed at a canvas instead of a
window. Not a demo of it, not a cut-down version: the same simulation, the same
renderer, the same controls -- and, since 2026-10-03, the same netcode: two
people with a link play each other (§"Playing a friend from a link").

It exists because of §8 of the [design README](README.md) — *play it against a
person* — and because of what that costs to arrange today. Installing Rust,
waiting out a first Bevy build and finding out your driver is unhappy is a large
thing to ask of somebody doing you a favour. A link is not. Everything below is
downstream of wanting the ask to be a link.

## The two browser things in this repository are unrelated

| | `build-sandbox.sh` | `build-game.sh` |
| --- | --- | --- |
| What it is | Frame data, drawn in 2D | The game |
| What is compiled | `crates/web` — the simulation and about a hundred lines of C ABI | `crates/game` — everything |
| Who it is for | Whoever is tuning a move | Whoever was sent the link |
| Size | Tens of kilobytes | Megabytes |
| Bindings | None. Raw exported functions, integers across the boundary | `wasm-bindgen` |

The sandbox answers *what are this move's frames*. The page answers *what is
this game like*. Neither replaces the other, and the sandbox is deliberately
left alone: it is small and self-contained, and the moment it grows a renderer
it stops being either.

## What a page cannot do

Five things, and every one of them is in a file that exists to hold it rather
than scattered through the crate:
[`platform.rs`](../../crates/game/src/platform.rs) has three,
[`online.rs`](../../crates/game/src/online.rs) has how the peer is reached, and `bake.rs` and
`hub.rs` have the checkout. `crates/game/tests/one_platform.rs` is what makes
that true rather than merely written down — it fails on a `std::env`,
`std::fs`, `std::net`, `std::process` or `std::thread` anywhere else in `game`.
Everything outside those four files is written once and compiled twice.

**There is no command line.** So the query string is one: `?p1=champion&dev` is
`--p1 champion --dev`. Both spellings go through the same parser, names are
matched case-insensitively with `-` and `_` alike, and a unit test asserts that
the same run spelled two ways is the same run. Environment variables come
through the same door, so `?shot_frame=200` is `SHOT_FRAME=200`. Without that,
every knob the game has would have been unreachable from a link, and the ones
worth reaching are exactly the ones you want when somebody reports something.

**There is no settings file.** Sensitivity and field of view go to
`localStorage`, holding character-for-character the text the desktop writes to
`~/.config/arena/settings.conf`. One format, two places to keep it. A shared
link cannot carry one player's sensitivity to another, which is the correct
behaviour and comes for free.

The **trophy record** (world W1) is kept the same way under its own key,
`arena.trophies`, beside `~/.config/arena/trophies.conf` on the desktop -- the
same text in both, so a person can read which creatures they have beaten.

**There is no folder to save a file in.** A replay
([replays.md](replays.md)) is a file to *send*, not a setting to keep, so on
a page it leaves the way a file leaves a page: as a download, where the desktop
writes it to `~/.config/arena/replays/`. The reverse -- `--replay <file>`,
playing one back -- a page cannot do at all, and says so in the console.

**There is no UDP socket.** So the peer is reached another way: a room on a
public message broker to meet, and a WebRTC data channel to play over. Same
`Driver::Online`, same GGRS session; only the way of meeting differs, and
`online.rs` is where it is chosen. See §"Playing a friend from a link".

**There is no checkout.** The Oven still opens on `F7` and every number in it
still moves live, which is most of what the Oven is for: you can try a tuning
idea and watch it. What the browser cannot do is *keep* one, because baking
writes `crates/sim/src/tuned.rs` and pushes it. So the Bake button and the
animation hub's Save both say so, in a sentence that names the way out, rather
than being hidden or — much worse — appearing to work. The same holds for the
hub: edit a recipe, re-run the solver, watch it on a fighter, all fine; saving
it needs a clone.

**A panic has nowhere to print.** There is no terminal, and the default answer
is a blank canvas plus `RuntimeError: unreachable` in a console nobody has open.
A panic hook writes the message onto the page instead. Somebody who followed a
link and hit a driver bug can then say *what* broke without being talked through
the developer tools, which is the difference between a bug report and "it
didn't work".

### Found by loading it (2026-12-23)

**The page had no sun, and has it now** (2026-12-26). A WebGL page draws one
distant light (Bevy's `MAX_DIRECTIONAL_LIGHTS` is 1 there) and the game has
two: the sun, and the sky's dim fill (`arenas::Sun`, `arenas::Skylight`). Bevy
0.16 sorts lights that cast no shadow *first*, whatever its comment says, so
the one it kept was the fill, and outdoors the page was all shade: the road in
the town 0.16 bright against the desktop's 0.44, from the first page on
([then](../world/web/2026-12-23_page_sun.jpg); [now, desktop beside page](../world/web/2026-12-26_page_sun.jpg)).

`game::onelight` leaves one of them out. Wherever the sun shines at all it is
the sun that is kept, and the ambient is lent what the fill gave a floor, so a
shadow is about as deep as on the desktop; under a roof, where the sun is out,
the fill is kept. It asks the lights and not the place. **Look at a page's
light on the desktop** with `--one-light --no-still`. Nothing of
it runs where both lights are drawn (`platform::draws_two_suns`).

`smoke.mjs` measures the road and fails under 0.3. That check is there because
the page was *looked at* several times in those months and called as bright as
before, which it was: it was compared with itself. Compare a page with the
desktop.

What it costs is the sun's shadow map, drawn every frame as the desktop's was
before `game::still`: with software
drawing, the only kind measured, a frame of the town went from 414 to 595 ms
and of the Great Wood from 715 to 1039 (2026-12-23, one run each, the same two
pictures). **On a real graphics card it is not known.** Not as the desktop: no
outlines, and one shadow map for everything where the desktop has four, so its
shadows are softer. It reaches 70 m and fades out toward the end; over Bevy's
150 m the fighter's own was smeared until it could not be seen.

**The page was silent, and is not now.** A browser opens a page's sound stopped
until the player clicks, and nothing started it again. The page
(`crates/web/game/index.html`) starts it on the first press, and `smoke.mjs`
fails if a click leaves it stopped.

## Why WebGL 2 and not WebGPU

WebGPU is the better target and is what this should move to eventually. It is
not what a link can rely on today: as of this writing it ships by default in
Chrome and Edge, and is behind a flag or partial elsewhere. A link that works in
one browser is not a link you can send to six people. WebGL 2 has been
everywhere for years and the arena is a few dozen procedural meshes — this
prototype is nowhere near the point where the API is what limits it.

Switching later is a feature flag in `crates/game/Cargo.toml` and nothing else.

## Two things the browser does that the desktop does not (2026-10-18)

The page used to play for about ten seconds after the click that captured the
mouse and then go black. Two causes, both fixed where the platform's
differences live:

- **A flood of mouse moves.** winit reads a `pointermove`'s
  `getCoalescedEvents()` -- every position the browser folded into the one
  event -- and makes each a `CursorMoved` and a `MouseMotion`. With the
  pointer locked, Chromium returned lists tens of thousands long, none of them
  moving, and longer the slower the last frame was: a frame spent reading
  them made the next list longer. Bevy's event queues reached a third of a
  gigabyte and the frame time ran away. `platform::one_move_an_event` removes
  the method before the game starts, so winit reads the event itself, as it
  always has on Safari. Chromium sums the folded movement into the event it
  dispatches, so the camera turns exactly as far.
- **A texture WebGL could not make.** wgpu's WebGL backend guesses a
  texture's kind from its shape, and square layers in a multiple of six are a
  cube map. The brush's twenty-four sheets (`paint::layers`) were made as a
  cube-map array, which WebGL2 does not have: an `INVALID_ENUM` on every
  upload and every bind, every frame. They carry a blank twenty-fifth sheet
  now.

How it was found, for next time: a counting global allocator, charged around
the stream's stages and the render schedule's sets, said the growth was
between frames; a stack taken from JS at each allocation over a megabyte
named `Vec<WindowEvent>`; counting `pointermove` and its coalesced events in
the page named the browser. Headless Chromium shows it only once the pointer
is locked, so a probe has to click the canvas and play.

## Why single-threaded

Threads in WebAssembly need `SharedArrayBuffer`, which needs the page to be
cross-origin isolated, which needs two response headers (`Cross-Origin-Opener-Policy`
and `Cross-Origin-Embedder-Policy`). GitHub Pages does not let you set response
headers. So `multi_threaded` is off in the browser build and Bevy's schedule
runs on one thread.

That is affordable here for a specific reason: the part of the frame that must
be fast is the simulation, and it is budgeted at a thirty-second of a frame with
no allocation and no floating point — see
[architecture.md](architecture.md) §"The frame budget". What loses the threads is
the renderer's own parallelism, on a scene of a few dozen meshes. If the arena
ever becomes heavy enough for that to bite, the fix is a host that sends the two
headers, not a change to the game.

## Determinism carries over

`sim` has no floating point, no dependencies and no I/O, and none of that changes
when the target does. A fight in the browser is bit-for-bit the fight the desktop
would have played from the same inputs, so anything strange somebody reports from
a link reproduces in a checkout. That is the property that makes a shared build
worth having as a *harness* rather than only as a toy.

It also means the browser build is not a second thing to keep in sync. There is
no wasm-specific gameplay code to drift.

## Size, measured — and why nothing optimises it

The module is the whole cost of a link somebody is not sure they want to click,
so it is worth having the real numbers rather than a feeling about them.

| | Module | Over a gzipping connection | Loads? |
| --- | --- | --- | --- |
| **As the compiler leaves it — what is published** | 23.9 MB | **6.9 MB** | yes |
| `wasm-opt -Oz --all-features` | 17.9 MB | 7.1 MB | **no** |
| `wasm-opt -Oz`, features named explicitly | 20.0 MB | 7.1 MB | yes |

Plus 108 KB of `wasm-bindgen` glue and a 26 KB page.

**The characters are not in the module** (2026-10-21, exploration 0024
sec. 11). They were compiled into it, 40.6 MB of models every visitor
downloaded before the page drew; they are now files in `assets/` beside the
page, each fetched the first time somebody plays its class -- about 3 MB
over a gzipping connection. (The module itself has grown since the table
above: 42.7 MB, 18.8 MB gzipped, as of the same date.)
Those were the first numbers, at `opt-level = "z"`. By 2026-10-21 the module
had grown to 42.0 MB (18.8 MB gzipped), and it is built at `"s"` now, for
speed: 48.3 MB (19.8 MB). See §"What a browser frame costs".

**`wasm-opt` is not in the build, and the middle row is why.** It shipped once
and every visitor got `CompileError: WebAssembly.instantiate(): invalid value
type 0x0 @+198` after downloading eighteen megabytes to find out.

The mechanism is worth writing down because the mistake is easy to repeat. The
`wasm-release` profile sets `strip = true`, which removes the `target_features`
custom section — the compiler's own record of which post-MVP WebAssembly
features the module uses. Without it `wasm-opt` refuses to touch the module,
naming the first thing it trips over (bulk memory). Passing `--all-features`
makes that error go away, and it is the wrong answer to it: it does not say
"here is what this module uses", it says **"you may use anything you know"** —
so binaryen enabled GC and typed function references and re-encoded the type
section in a form browsers reject. The right set was never in doubt; it was
sitting in the section that got stripped:

```
bulk-memory  bulk-memory-opt  call-indirect-overlong  multivalue
mutable-globals  nontrapping-fptoint  reference-types  sign-ext
```

No `gc`. Naming those explicitly works (third row) — and that is the version to
reinstate if raw size ever matters, because the failure mode is then gone by
construction rather than by having chosen a good binaryen.

**But the first row is the one to ship, and not only for safety.** Look at the
second column: optimising makes the *compressed* size slightly **worse**.
Compacting code by sharing and reordering leaves gzip less repetition to find,
and the compressed size is what a visitor actually pays on any host that
compresses. So `wasm-opt` buys 4–6 MB of raw size, costs 3% of wire size, and
carries a dependency on which binaryen the machine happens to have. That is a
bad trade for a prototype somebody is following a link to, and dropping it also
takes two and a half minutes off every build.

The build script now checks what it is about to publish with
`WebAssembly.compile` — the same validator the browser runs — and refuses to
write a module that fails. That check, not a better flag, is the actual lesson:
the broken build passed locally because this machine had binaryen 124 and the
runner had 108.

**What is actually in the 23.9 MB**: about 16 MB of code and 6 MB of data, and
almost all of both is Bevy, `wgpu` and the shader compiler. The game's own code,
the Oven's 1,225 knobs and the baked animation tables are a rounding error next
to that. Dropping `bevy_egui` — which would cost the Oven and the animation hub
— is the one obvious cut left, and on the crate sizes it looks like a few
megabytes rather than a step change. If the number ever has to come down a lot,
the thing to attack is Bevy's feature list.

## What a browser frame costs (measured 2026-10-21)

"The browser version is super slow" was the report. A page cannot run
`--profile`'s readout (it prints to a terminal a page does not have, and
WebGL cannot time its own passes), so this was measured from outside: the
page in headless Chromium on SwiftShader, a software GPU, timing frames with
`requestAnimationFrame` and sampling the page's own thread with the
DevTools profiler. A software GPU is slow in absolute terms -- the proving
ground at 0.83 s a frame, Hearth's square at 1.3 s -- so read the ratios.

**The page's thread is nearly idle; the GPU is the frame.** The page's
thread -- the game and all of Bevy -- was busy under 2% of the time. And
the GPU's share is paid **by the pixel**: the same fight in a quarter of
the pixels (640 x 380) was 0.26 s against 0.83 s.

Two things changed for it:

| | Before | After | Why |
| --- | --- | --- | --- |
| Pixels drawn on a 2x screen | four a CSS pixel | **one** | winit sizes the canvas's picture by the screen's own pixels, so a laptop with a 2x screen drew four times the pixels a 1x one does. `?scale=2` asks for them back: 2.98 s a frame against 0.83 s at 1x. `platform::fewer_pixels`, the same kind of change to what the browser reports as `one_move_an_event`. |
| The page's own work a frame | 15.8 ms (`opt-level = "z"`) | **12.9 ms** (`"s"`) | Single-threaded, so all of Bevy's machinery is on the frame, and `z` gives up inlining to save bytes. The module goes from 42.0 MB (18.8 MB gzipped) to 48.3 MB (19.8 MB). `opt-level = 3` was 12.0 ms for about a quarter more download, which a link pays before it plays. |

What the first costs: the picture is stretched to the page by the browser,
so it is softer on a 2x screen, the HUD's text included; and the mouse,
whose movement winit hands over in the canvas's pixels, turns the camera
the same on every screen rather than twice as fast on a 2x one.

Two more were tried and **not** kept:

- **The depth prepass**, which on a desktop is what lets the main pass
  shade each pixel once. Bevy copies the prepass's depth into a texture
  after drawing it, and WebGL2 refuses that copy:
  `GL_INVALID_FRAMEBUFFER_OPERATION` from `glCopyTexSubImage2D`, every frame.
- **The still world's shadow drawn once** (`game::still`), with WebGL2's
  `EXT_color_buffer_float` asked for at start. It ran, and drew the same
  picture, and was no faster in the town or the Great Wood under SwiftShader,
  so it stayed off rather than ship a change nothing has measured paying.
  On a real GPU, whose pixels are cheap and whose draw calls are not, it may
  be different: that is a measurement to make on one.

What is left to reach for, both of them choices about the look rather than
free: the hard shadow edge (`?profile&shadow_filter=hard`, a seventh of the
main pass under lavapipe, `architecture.md`) and dropping FXAA
(`?profile&no_fxaa`). The `?profile` is needed: the render knobs are read
only with it on.

## Publishing

`.github/workflows/pages.yml` runs `build-game.sh` on a push to `main` and hands
`target/web/` to GitHub Pages. It needs Pages switched on for the repository,
with the source set to GitHub Actions — Settings → Pages → Build and deployment
→ Source.

It is a deploy, not a gate: it does not run the test suite, and a red build there
does not block anything. The checks in [CLAUDE.md](../../CLAUDE.md) are still the
only checks, and they still run on a person's machine before a push.

Locally, `python3 -m http.server --directory target/web 8080`. Opening the file
directly will not work — ES modules and `fetch` both need an origin.

## Playing a friend from a link

*Built 2026-10-03.* What a person does:

1. Opens the page and presses **Play with a friend**. The URL gains
   `?room=k3x9qw#key=…` -- six random letters to recognise the room by, and
   twenty-six after the `#` that seal it (§"Sealed rooms") -- and the page
   shows that link with a Copy button.
2. Sends it. Their friend opens it -- in a browser, or on a desktop with
   `game --join '<link>'` (§"A desktop in a browser's room").
3. Both pages say *Online: you are player one / two*, and the match starts from
   the beginning. Whoever opened the room first is player one.

While waiting, the fight runs as training, so the wait is practice. The match
then starts from the world the link describes, not from wherever practice got
to: classes and arena are the link's (`&p1=`, `&p2=`, `&arena=`), and in a
match the training tools that edit the world on one machine -- Tab, Backspace,
pause, stepping, rewind, the class pickers -- are switched off rather than
allowed to desync it. `H` and `T` still work, because they travel on the wire.

### From inside the game: the Esc menu

*Built 2026-10-06.* The same rooms, from the client rather than the page, and
the same on a desktop as in a browser (`crates/game/src/menu.rs`). Escape
steps out of the fight and brings up a menu; a click in the arena goes back.
In it:

- **Create a room**: a fresh name and secret, and the fight being practised --
  both classes, the creature, its temper, the arena -- written into the link
  (`picker::describe`). The match starts from the world *the link* describes,
  built by the same function a friend's client will use (`start_world`), so
  the two agree even where the link cannot say everything about the practice.
  Beside the button, **for 2 / 3 / 4 players** (2026-10-22): the link carries
  `players=`, and the match starts when that many have opened it. Without it
  every room made here was for two -- the practice only ever has two -- and a
  third friend was quietly paired off into a match of their own.
- **Join**: paste a friend's link. It is unpacked exactly as `--join` is.
- **The active room**, while there is one: its name, how meeting is going, the
  link with a **Copy link** button, and **Leave**. In a browser the link also
  goes into the address bar, so a reload stays in the room.
- **Save replay**: the fight so far as a file (a download, here), for
  `cargo run -p hunt --bin replay` to judge. `Y` does the same without the menu.
- **Progress** -- the creature list with trophies and tempers -- on the right,
  and only while the menu is up.

A room made on a desktop links to the published page, so a friend without the
game clicks it and plays in their browser; `--page <url>` points it at another
deploy. A page releases the mouse itself on Escape without the key reaching the
game, so the game also opens the menu when the page reports its mouse lock gone.

### How the two pages find each other

Two browsers cannot talk directly until each knows how to reach the other, and
learning that takes one note each way -- an *offer* and an *answer*, in
WebRTC's words. Something has to carry those two notes. Three options were on
the table: copy and paste them by hand, run a small server of our own, or
borrow public infrastructure. **The third, for now**: free public MQTT brokers
(`broker.emqx.io`, `broker.hivemq.com`, `test.mosquitto.org`), which any page
can reach over a WebSocket. A room is a topic; every note goes to all three, so
one being down does not close the room. Google's and Cloudflare's public STUN
servers tell each page what its address looks like from outside its router.
None of them carries a frame of the match: once the data channel is open, the
two browsers talk to each other and nobody else.

### Sealed rooms

*Built 2026-10-05.* A public broker's topics are readable by anyone, and the
two notes a room trades hold each player's network addresses. So the link
carries a secret -- 26 random letters, about 129 bits, after `#key=`, the part
of a link a browser never sends to the server it came from -- and two things
are derived from it and the room's name with SHA-256 under separate labels:
the **topic** the brokers see (a hex string that names nothing), and a key
that seals every note with ChaCha20-Poly1305. A note that does not open is
dropped, so a stranger can neither read the room nor forge a hello into it.
The topic is bound into each seal, so a note lifted from one room does not
open in another, and every note gets a fresh random nonce, so a repeated hello
is not recognisable as a repeat.

It is one more `Board`: `seal::Sealed<B>` wraps any board, so the room never
sees a sealed note and the brokers never see an open one, and nothing else
changed. A link without a key still works, sealed under the room name alone,
which stops somebody watching every topic but not somebody who can guess six
letters.

### A desktop in a browser's room

*Built 2026-10-05.* `game --join '<link>'` opens the link a friend's page made:
`platform.rs` unpacks its query and its `#` into the same settings a page
reads from its own address -- room, key, classes, arena -- with any flag typed
beside it winning. Then `net::native` builds the same room from different
parts: the same brokers over a TLS WebSocket (a thread per broker, because
connecting blocks), the same sealed notes, and the same data channel from
[str0m](https://github.com/algesten/str0m), a WebRTC library that does no I/O
itself -- it is handed packets and the time, so the room's once-a-frame polling
drives it with no async runtime. A desktop asks a STUN server for its own
outside address with a twenty-byte question of its own (RFC 5389), since str0m
leaves gathering to its caller. Either side may make the room or the offer.

The two must be the same build: `crates/game/build.rs` stamps a desktop build
with its commit, the way `build-game.sh` stamps the page, so a desktop built
from the commit the page was deployed from (the page's footer names it) is
the page's build.

### Built in three seams, so any one can be swapped

`crates/net/src/meet.rs`:

| Seam | What it is | Today | Slots in later |
| --- | --- | --- | --- |
| `Board` | Where strangers leave notes under a room name | Public MQTT brokers (`browser::public`, `native::public`); any one broker (`?broker=wss://…`); two tabs of one browser (`browser::tabs`, `?board=tabs`); the UDP port itself on a desktop (`direct`); any of these sealed (`seal::Sealed`) | Our own signalling server; Nostr relays; copy and paste |
| `Line` | The direct connection, opened by trading an offer and an answer | WebRTC data channel, unordered and never resent: a page's own (`browser::RtcLine`), or str0m on a desktop (`native::RtcLine`); UDP (`direct::UdpLine`) | A TURN relay |
| `Rendezvous` | The whole meeting, polled once a frame until it hands GGRS a socket | `Room<B: Board, L: Line>` | Matchmaking; a lobby |

`Room` is the protocol and it is four lines of text, which is why a board can be
anything that carries text. Every note is repeated until what it asked for has
happened, because a public broker delivers at most once. A hello carries the
**terms** -- the build stamp and the checksum of the starting world, which
covers both classes, the arena and every tuned number -- and a room never
answers a hello with different terms: two pages from different deploys, or one
with a different `?p1=`, are told so rather than left to desync. The peer with
the lower random id makes the offer, and the offer says who is player one, so
the seats are decided once, by one side, and cannot come out differently on the
two machines. Offers are numbered: a page only speaks from its frame loop, a
frame can take seconds, and an offerer that gave up and started over must never
be handed the answer to its previous offer, which describes a connection that
no longer exists. (The first two-tab run found exactly that.) `crates/net/tests/meet.rs` runs the whole protocol and a real
GGRS match in memory, with notes lost at random.

The desktop's `--port`/`--peer` is the same `Room` over a board and a line that
are both the one UDP port. That also fixed a bug: seats used to come from
ordering the two addresses, and each machine knew its own only as
`127.0.0.1`, so on two real machines both claimed player one.

### When a room will not form: F10

*Built 2026-10-06*, after the first real try failed on both a page and a
desktop with "Could not reach any meeting point", and nothing anywhere said
why. A room is a chain -- look up a broker, connect, TLS, WebSocket, MQTT,
subscribe, hear a hello, open the line -- and that sentence is the end of it,
so every link in it now leaves a trace.

**F10 switches dev mode on mid-session** (`--dev`, without relaunching), and
in dev mode the Esc menu lists the meeting's own account of itself,
`Rendezvous::report`, with a *Copy details* button:

- **Each meeting point, step by step, with times.** `Board::report`, from a
  `meet::Trace` each board keeps. A desktop can say everything: the address a
  broker's name looked up to, which address it connected to or why not, the
  TLS and WebSocket handshake (with the HTTP status if a server answered), and
  the broker's MQTT answer with its refusal code spelled out. A page can say
  much less, by design -- a browser does not tell a page why a connection
  failed, so that a page cannot probe a network -- but it does give the close
  code, and 1006 before the socket ever opened means refused, blocked,
  unreachable or a bad certificate. The browser's own console line beside it
  names the real reason.
- **The sealed room**: its topic, and how many notes on it would not open,
  which is the answer when two clients hear each other and never meet (two
  links with different secrets).
- **The room**: this client's id, hellos posted, notes read, the friend's id
  and when they were last heard, and the stage of the offer and answer.
- **The direct line**: on a desktop the local and outside addresses and the
  ICE state; in a page the connection, ICE, gathering and channel states.

When a meeting fails, the same lines are printed to the console -- the
browser's, or the terminal -- whether dev mode is on or not, because once it
has failed it is too late to switch anything on for the same story.

The first trace this was built to read turned up a bug before it ran:
**a desktop could never reach a `wss://` broker.** tungstenite's TLS uses
rustls, rustls 0.23 will not connect until a process names its cryptography,
and nothing did, so each broker's thread panicked inside the handshake -- and
a panicked thread never marked its broker down, so the room said "Reaching the
meeting point…" for ever. `net` now builds rustls with aws-lc (which str0m
already builds) and `native::install_crypto` names it, so a second backend
arriving with some later dependency cannot make it ambiguous again; a broker
thread that panics anyway reports itself down with the panic's message. `native::tests::a_tls_handshake_fails_with_a_reason_rather_than_a_panic`
fails without the fix. The desktop tests had only ever used a local `ws://`
broker, without TLS, which is why none of them saw it.

### Playing online should feel like playing locally

*2026-10-06*, from the first match between two real people, which found three
things.

**Input delay is none.** GGRS held each player's own input back two frames,
the usual starting point for a fighting game, and against the local game that
was felt at once -- which defeats the reason for rollback, whose job is to make
the network invisible. `net::p2p::INPUT_DELAY` is now zero: a press acts on
the next frame, and everything the far side does is predicted and corrected.
The cost is longer rollbacks (half the round trip, up to the session's
eight-frame window), which the frame budget was set for. `delay=` (`--delay`)
gives a frame or two back, on one side only, for a link where the other
fighter visibly jitters.

**The side that is ahead slows down.** Two clocks never agree, and the faster
one drifts ahead until it hits the prediction window and stops dead -- felt as
lag. GGRS measures the gap and leaves closing it to the game: `online::pace`
holds back one tick in ten on whichever side is ahead.

**Class changes travel on the wire.** Tab and the class pickers used to rebuild
the world on one machine, so a match refused them and you were stuck with the
link's classes. They are now `Travel::class(seat, class)` in your input, like
the creature picker's H: `World::advance` restarts the same fight with the new
class on the same frame on both machines, and both players changing on one
frame both count. Against a person you change only your own.

**So does everything else one keyboard does to the fight.** The rule, from
the same session: *online is two people at one keyboard, with one of them on
another machine.* Backspace, P and `]` are `Travel::RESTART`, `PAUSE` and
`STEP`, acted on by `World::advance` on both machines on the same frame;
`World::paused` is in the snapshot, and a paused frame changes nothing but the
frame count the rollback session owns. Only `[` stays training's -- it steps
back through a history this machine alone keeps.

**H and N used to drop your friend.** Not a desync in the simulation (a page
and a desktop agree bit for bit through every creature and course, run as
wasm32 and x86_64 alike): the first frame of an arena a page has not drawn
before compiles its shaders, on the page's one thread, for seconds. GGRS
counted two seconds of silence as a disconnect, so the side that pressed the
key said "your friend disconnected" and played on with blank inputs for them,
which the other side saw as a desync. `net::p2p` waits fifteen seconds now,
the screen says when your friend has gone quiet, and `online::pace` closes a
gap of more than three frames every other frame rather than one in ten.
`crates/net/tests/trips_online.rs` freezes one side for three and a half
seconds after a trip, and plays every trip and control from either side.

**And the camera of whoever joined.** It read the yaw of a second player on
one keyboard, which nothing turns online, so player two's fighter turned and
the camera did not. The camera now always reads the mouse, and a match starts
with the mouse facing the way your fighter stands.

### What it does not do yet

- **Some network pairs will not connect.** Mobile data and strict office or
  school networks often refuse direct connections. That needs a TURN relay,
  which carries the match and costs money to run. The page says so in a
  sentence rather than hanging.
- **The brokers still see who is talking.** A sealed room hides what the notes
  say, not that two network addresses connected to a broker at the same time.
  And the link is the key: whoever has it can join.
- **A room holds what its link says** (`players=`, up to four): people come and go, and one past the
  size is told it is full ([versus.md](versus.md) §6).
- **A desktop and a browser on one home network: expected to work, not yet
  seen to.** Chrome hides a page's local address behind a `.local` name that a
  desktop cannot look up, so the connection rests on the page reaching the
  desktop's local address, which the desktop does publish. (The smoke test
  turns the hiding off; two real machines on one network are the check.)
- **The link chooses the classes you start with.** Each of you can change
  your own after that, with Tab or your class picker (see below).
- **Public brokers promise nothing.** Swapping them for one we run is one
  constant, `meet::BROKERS`, and `?broker=` (`--broker`) tries one without a rebuild.
- **A tab in the background stops.** Browsers pause a hidden tab's frames, and
  the meeting and the match both run on frames. Waiting with the tab hidden is
  fine -- the room is still there when you come back -- but hiding it mid-match
  drops the connection.

## What this build cannot tell you

Worth being clear, because a link is easy to over-read:

- **Less about netplay than it looks.** Two tabs on one machine
  (`crates/web/room-smoke.mjs`) prove the pages meet and play, but with no
  latency to roll back over. Real latency is two people on two networks.
- **Nothing conclusive about performance.** The browser is slower and
  single-threaded. A frame that misses here may be fine natively.
- **Only as much about the versus match as you bring a friend for.** Alone it
  is one player on a dummy that stands still, blocks, or attacks on a
  seventy-frame cadence: *does this class feel like anything*, not *is this
  matchup fair*.

## No mesh of nothing (2026-12-24)

A mesh with no vertices is a buffer of no bytes. The desktop draws nothing and goes on; WebGL
refuses it and the page dies. The page did not load for an hour and a half on 32 of them, with every test
passing. Now every mesh is looked at as it is made (`game::empties`): an empty one is an error on
the console, which `web-smoke.sh` fails on, and is given a triangle of no size so that a player's
page goes on. And the game's own tests start the whole game with no window and no graphics card
(`headless`) at three of the places a player opens on, and fail on any. What that cannot see: a mesh
first made further in, and anything else only a browser minds; for those, load the page.
