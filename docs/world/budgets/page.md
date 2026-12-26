# The page: what its size and its wait are made of (2026-12-24)

Commit measured: `e8f52519` (the built page) and this branch on `ed00f6b9`.
Headless Chromium, **software graphics**, a four-core machine shared with other
sessions (load average 5 to 19 while measuring), so seconds are rough: compare
shapes, not digits. Served from localhost, so a download costs nothing here.

## Size

| Part of `game_bg.wasm` | raw MB before | gzip MB before | raw MB after | gzip MB after |
| --- | --- | --- | --- | --- |
| Code | 32.47 | 8.38 | 32.50 | 8.39 |
| Data | 21.50 | 12.82 | 12.49 | 3.81 |
| Everything else | 0.37 | 0.37 | 0.37 | 0.38 |
| **Whole (gzip -9, what Pages sends)** | **54.35** | **21.57** | **45.36** | **12.58** |
| Brotli, for comparison | | 17.47 | | 8.47 |

| Transfer of the module | before | after |
| --- | --- | --- |
| at 10 Mbit/s | 17 s | 10 s |
| at 50 Mbit/s | 3.5 s | 2.0 s |

`game.js` is 18 KB and the page 26 KB gzipped. Models (`assets/*.glb`, 47 MB
raw) and bred bodies (4 MB) are already fetched only when wanted. Symbol names
are already stripped.

**Data, the named parts** (before): the brush sheets `strokes.png` 8.59 MB (does
not compress), the paper scan 0.42 MB, egui's four built-in fonts 1.4 MB,
tonemapping tables 0.68 MB, the sleeper's height field 0.24 MB, our two fonts
0.06 MB; the rest is Bevy's and our shader text, type-name strings and tables.
The first two are only read by the painted looks (`?look=`, `?pretty`), and the
default page is plain.

**Code, by crate** (32.3 MB, from a names-kept build of this source; generic
code is counted to the first non-std crate in its name, so it is approximate):

| Crate | MB | |
| --- | --- | --- |
| Bevy | 16.2 (50%) | of which `bevy_ecs` about 9 |
| our `sim` | 1.8 | |
| wgpu and naga | 1.6 | |
| our `game` | 1.5 | |
| egui | 0.6 | |
| image codecs the page never runs | about 1.1 | `rav1e` 0.52, `exr` 0.26, `tiff`, `webp`, `gif`, `ravif` |
| fonts: `ttf_parser`, `read_fonts`, `skrifa`, `rustybuzz` | 0.9 | |
| `regex_automata`, `serde_json`, `ron` | 0.8 | |
| our `anim`, `hunt` | 0.7 | |

The image codecs come from `bevy_egui` 0.34, whose wasm dependency on `image`
leaves its default features on (every codec), for copying a picture to the
clipboard. A feature in our `Cargo.toml` cannot turn them off.

Bevy features asked for in `crates/game/Cargo.toml` are all used.

## Time

One load of the default page, seconds from navigation. "Before" and "after" are
the same within the noise on localhost: the gain is in the download.

| Step | quiet run (load ~5) | busy runs (load 11 to 19) | whose |
| --- | --- | --- | --- |
| Download | 0.3 | 0.5 | the network: see above |
| Compile (`WebAssembly.compile`) | 0.2 | 0.5 | browser; code compiles lazily, so some is paid later |
| `main`, before the first frame: the valley's land, the Underfall's growth, breed bodies | 4.1 | 5.2 to 5.6 | ours, everywhere |
| First frame: setup, creature meshes grown, the first view built (3.6 s), pipelines | 40 | 70 to 75 | mixed |
| Second frame: more of the place built and drawn | 10 | 20 | mixed |
| Frames until `opening: cover lifts` | the rest | the rest | mostly software drawing |
| **Cover lifts** | **56** | **97 to 104** | |

`?underfall` was the same shape: 53 s quiet, 70 to 114 s busy.

**Ours or the software renderer's.** At cover lift in a busy run (wall 98 to
105 s) the page's main thread had used 23 to 25 s of processor and the GPU
process (software drawing and shader compiling) 80 to 94 s. A sampling profile
agrees: about 25 s in our wasm, about 4 s in `useProgram`, 1.5 s in
`getShaderParameter`/`getProgramParameter` (shader build), and the rest of the
main thread blocked inside the browser, waiting. So on a real graphics card
most of the 56 to 104 s goes, and what is left is about 10 to 25 s of
processor work that every machine does, depending on its speed. That last range
is inferred, not measured: no real graphics card was available.

**Longest stretches with no yield** (one busy, profiled run; 75 s was 40 s in
the quiet run):

| s | what |
| --- | --- |
| 75.6 | first frame: setup and creature meshes (`grown::grow_with` about 10 s), first view, pipeline and shader build, waiting on drawing |
| 20.9 | second frame: `stream::stream` building boxes, the pit roof (`forms::pitroof` about 2 s), waiting on drawing |
| 5.7 | `main`: `Sim::default` -> `start_world` (land, underfall growth, breed rigs) |
| 1.5, 1.3, 1.3, 1.3, 1.3, 1.2, 0.1 | later frames, almost all waiting on software drawing |

The page is frozen through the first two: the loading words stay on screen but
nothing repaints.

**A second tab** beside a running one took 147 s to lift its cover (99 alone);
its longest stall was 92 s, and the first tab drew about 30 frames meanwhile.
Both share one software GPU process, so this is largely this machine; a real
card would not queue like that.

## What to do, ranked

| # | Win | Saves | Effort, risk |
| --- | --- | --- | --- |
| 1 | **Done.** Painted-look pictures fetched only by a link that asks | 9.0 MB gzipped (42%): 7 s at 10 Mbit/s | small, low |
| 2 | **Done** (below). Let the page repaint during the start | the long freeze, and the creature bodies that were thrown away | |
| 3 | **Done** (below). `contour.rs`: whole and half powers as products | part of the 3.0 s of `powf` in the profile | |
| 4 | `wasm-opt` with only rustc's features | not measured, see below | small; the old failure was `--all-features` |
| 5 | Stop `bevy_egui` pulling every image codec (patch or upgrade it) | about 1.1 MB code, roughly 0.3 MB gzipped | medium: a patched dependency |
| 6 | Drop egui's built-in fonts, set our own | 1.4 MB, roughly 0.7 gzipped | medium: emoji and monospace glyphs would be lost |
| 7 | Build the valley's land ahead and ship it | seconds of `main` against more download | unmeasured trade |

## What was done

The two painted-look pictures are no longer in the module on the web:
`platform.rs` (`sheet`) reads what `index.html` fetched, and fetches only when
the link has `look` or `pretty`; `build-game.sh` copies them into `assets/`.
The desktop carries them as before. The picture is the same bytes.
`WEB_ROOM=0 ./scripts/web-smoke.sh` passes (the game showed after 67 s);
`cargo check -p game` and the `one_platform` and `complete` tests pass.

## The load spread over frames (2026-12-24, later)

- **Three creature bodies were grown and thrown away.** The only species
  `beast` grows are the three with a formed body on disk, whose file replaces
  the stand-in. The stand-in is now grown only for a file that has not come
  once everything else is built (and 8 s more), or has failed.
- **Pieces under the cover until a frame has had 400 ms**
  (`crates/game/src/load.rs`): each grid of the Brackenmaw and the waders, then
  the first view in passes of 400 ms (`stream::OPENING_MS`), then the formed
  bodies. The cover says how far along it is. An arena with no cover builds
  everything in its first frame, as before.
- **Nothing of the world is drawn while it is built**: the camera looks at a
  layer only the warm-up's primers are on (`opening::UNSEEN`), so there is no
  world and no shadow to draw on frames nobody sees. The world is drawn again
  once it is all there, before the settled frames the cover already waits for.
- Whole and half powers in `contour.rs` are products and roots. Vertex counts
  of all six grown bodies are unchanged; the furthest a vertex moved is 8
  micrometres.

Desktop, no graphics card (`headless`), processor seconds are the whole
process's:

| Opening on | longest frame before | after | processor to the built view, before | after |
| --- | --- | --- | --- | --- |
| the Underfall | 6.0 to 6.9 s | 1.3 to 1.5 s | 11.5 s | 9.4 s |
| the valley | 6.0 to 7.4 s | 0.7 s | 10.3 s | 5.5 s |

**The page**, `?underfall`, software graphics, `02ad2852` without and with
this, alternating, twice each. A stall is a gap in a 50 ms timer. "Playable"
is when the last stall over 3 s ends: the page without this **lifts its cover
by giving up** (`models not loaded: gave up`, 20 s) and then freezes for 5 to
20 s at a time in play, so the lift alone does not compare.

| run, in order | load average at start | longest stall | cover lifts | playable |
| --- | --- | --- | --- | --- |
| before 1 | 1.9 | 41.1 s | 51 s, then stalls of 19 and 10 s | 77 s |
| after 1 | 4.8 | 34.1 s | 85 s | 82 s |
| before 2 | 4.3 | 50.9 s | 62 s, then stalls of 20 and 10 s | 93 s |
| after 2 | 3.0 | 44.1 s | 97 s | 91 s |

So the whole load is the same within the machine's noise (85 s and 86 s on
average), the longest stall is a little shorter (46 s to 39 s on average), and
**the cover is up longer**, over a page that goes on answering. An earlier pair
of rounds the same evening, on a quieter machine, had longest stalls of 28 and
30 s after against 42 and 39 s before. Not measured: a real graphics card.

**Still long:** the Underfall's roof is one box and one mesh
(`forms::pitroof`), 0.9 s on the desktop: no pass can be shorter. `main`
before the first frame (`sim`'s land, growth and breed rigs) is unchanged.

## Found on the way

**`?pretty` and `?look=brushed` crash the page**, before this change and after:
the `wash brush` pipeline fails to compile (`'textureLod' : no matching
overloaded function found`, WebGL 2, in `wash.wgsl`). Not fixed here. So the
fetch of the two pictures was checked only as far as the game getting past the
place that reads them.

## Not measured

- A real graphics card, a real browser over a real network, a phone.
- `wasm-opt`: version 134 from npm (a single thread, in JavaScript) with
  rustc's features and `-Os` had not finished after 7.5 minutes on the 45 MB
  module and was stopped. No size or frame time came of it. A native binaryen
  would use every core.
- Frame time: nothing here changes what a frame does.
- Room, menu and diagnosis smoke checks (`WEB_ROOM=0`).
