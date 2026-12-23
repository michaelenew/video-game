# What a person sees today

Survey of 2026-12-23, `claude/world-systems` at 99127494. No code changed.

Desktop pictures: release build, Xvfb 1280x760, software Vulkan (lavapipe), a
fresh `HOME` (no settings, no trophies), `DEMO=0` unless noted, keys sent with
`xdotool`. Page pictures: `crates/web/build-game.sh`, headless Chromium with
SwiftShader. Waits of 60 to 90 s before a picture are the software renderer,
not what a real machine takes. Colours on the page are darker than on the
desktop in these pictures; not checked on a real GPU.

| file | how it was opened | what is on screen | what a newcomer could not know from it |
| --- | --- | --- | --- |
| first.jpg | `game` | Hearth's town square: the Champion, a health bar, a "Champion" button, two empty meters, "Hit:" boxes, a morph line, "Champion / free / sword / rush ready". | What to do or press, how to quit, that Esc is a menu, that other classes exist, what "morph", "(0 beaten)", the meters or the pink thing are. |
| menu.jpg | `game`, Esc | The one menu (no pages): Play a friend, Online, Replay, Tutorials, World, Versus stages; a creature list floats to its right. | That there is no Resume or Quit, that the list on the right is not clickable and is driven by H, T, N, or that the menu scrolls. |
| menu_scrolled.jpg | Esc, mouse wheel | The rest of the right column: Training dummy, Fast travel (empty), Volume. | That these exist at all; only a thin scrollbar says so. No sensitivity or field-of-view setting here. |
| menu_room.jpg | `game --broker ws://127.0.0.1:9`, Esc, Create a room | A failed room: "Could not reach any meeting point". The failure was forced by the dead broker; a working room with its link was not pictured. | What to do next; it points to F10 "dev mode". |
| room_play.jpg | then click the arena | Back in play, with the failure line drawn across the morph text. | That the two lines are unrelated. |
| menu_room_f10.jpg | Esc, wheel, F10 | Dev mode on from the menu: a "loaded: 17 of 41 places" line, and Fast travel listing every cairn. | That F10 did this, or how to undo it. |
| underfall.jpg | `game --underfall --novice`, first frame after load | The Underfall from the Lip: cave, waterfall, lake, light beams; "Novice", "Kit: bare hands ... [X take, Z salve]", a hint about a wagon wheel. | The goal, the controls beyond X and Z, what the coloured beams are. |
| underfall_menu.jpg | same, Esc | The same menu, with "The valley" lit although this is the Underfall, and "> Brackenmaw" marked in the list. | Where they are; there is no Underfall or Novice entry, so no way back once left (by the menu's entries). |
| hunt.jpg | `game --hunt` | The Ridgeback in the proving ground, a red wedge on the floor under the fighter, its health bar across the middle of the screen. | The creature's name, that the middle bar is its health, that the wedge is an incoming attack. |
| hunt_menu.jpg | `game --hunt`, Esc | The menu over a running hunt (your health has dropped). | That the fight does not pause. |
| key_h.jpg | `game`, H | From the town straight into the same hunt. | That one letter did it, or that V returns to town. |
| key_v.jpg | then V | Hearth's square again. | Nothing says what was lost or kept. |
| key_n.jpg | then N (next jump course) | Floating islands, two Champions on one, a "0 - 0" score and "launch x1.5". | That it is a jump course: no name, no goal, no timer on screen (from code: the course panel is in the text shown only with the menu). |
| key_shift_n.jpg | then Shift+N (next versus stage) | A floating stage with "choose your class 6 / Tab to change class, Enter when ready". | What the classes are or which is next. |
| versus_pick.jpg | `game --versus` | The class pick: a countdown over the arena. There is no list of classes. | What Tab will give, or what the orange bar is. |
| versus_tab.jpg | then Tab | Now the Shadow Reaver, countdown still running. | How many classes there are. |
| versus_menu.jpg | then Esc | The menu drawn over the countdown text. | Whether the clock is still running. |
| versus_match.jpg | `game --versus`, Enter | The round: two fighters, two health bars, "0 - 0", "launch x1.5". No "go". | Which player two is (a dummy), what "launch x1.5" means. |
| versus_swing.jpg | then hold J | A swing; the corner reads as a frame-data line (move, frames). | What those numbers are. |
| tutorial.jpg | `game --tutorial champion` | A hall with a text panel (what the class is, how it plays and wins) and two checkboxes, Jump and Dodge. | Well covered; the small grey text is hard to read, and quit is not mentioned. |
| hud_champion.jpg | `DEMO=1 game --hunt --p1 champion` (scripted fighter) | Champion hit by the Ridgeback: health down, "hitstun 16f", two meters. | Which meter is which, what "Hit:" counts. |
| hud_reaver.jpg | `... --p1 reaver` | Shadow Reaver with her shadow out; the only mechanic readout is a sentence in the bottom corner. | What the shadow does; no meter for it. |
| hud_elementalist.jpg | `... --p1 elementalist` | A fire pillar on the creature; move name with frames, "structures: 0". | What structures are or how many are allowed. |
| hud_blood.jpg | `... --p1 blood` | Blood mage mid-sweep; one thin empty bar, "plants: 0". | What the bar is (no label). |
| hud_dual.jpg | `... --p1 dual` | Dual mage; a segmented purple bar, "dark 0 / light 0". | What fills it and what it does. |
| dev.jpg | `game --dev` | The Oven (tuning list) open over the game, a hitbox wireframe, a loading-count line, faint debug text along the bottom. | It is a developer screen. |
| dev_f6.jpg | F7, F1, F2, F2, F6 | Close look round the fighter; the HUD stays. | How to leave (F6 again). |
| dev_f9.jpg | F6, F6, F9 | The animation hub window. | It is a developer screen. |
| page_loading.jpg | the built page, 1.5 s (wasm held back 6 s for the shot) | "Loading the arena" bar: "It is a few megabytes". | The module is about 52 MB (`game_bg.wasm 52201 KB` in the build log, before any compression). |
| page_before_click.jpg | the page, no query, 90 s | The town inside a web frame titled "Arena - prototype", with "Click to capture the mouse, Esc for the menu"; buttons Play with a friend and Fullscreen. | The footer says six classes and is cut off below the fold at 1280x760, as are the controls. |
| page_after_click.jpg | click the canvas | The hint goes; the view has swung up to the town wall and a tower. Headless Chromium did not take pointer lock (`pointerLockElement` null), and the swing may be an artefact of that. | - |
| page_menu.jpg | then Esc | The same menu, overlapping the creature list, with the page's click hint drawn over its bottom edge. | Which text belongs to which panel. |

## Not pictured

- A working room (link, Copy link, Leave, Start match): needs a broker; not run.
- F5 (nothing found bound to it), F8 alone, F3/F4 (field of view), the bag (B), an `--arena` run by flag.
- F1 and F2 were pressed; at this distance they showed nothing beyond the overlay going off, so no picture is kept.
- The whole page scrolled down: the controls list is very long (about 16,600 px at 1280 wide); not kept.
