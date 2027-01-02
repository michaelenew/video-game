# Look components: colour and light as data, `look` (slice 2A, part 1)

Each `look` module is a pure function from a few numbers to a colour, with no engine; the game's half draws it. Format: [README](README.md). Dates are `git log -1` dates of the main file. Whether each is BUILT and drawn is the game's (worker B's) half; here the state is that of the data.

### look-wash-strokes
- is: how a picture is painted, as numbers: the wash treatment, the baked brush-stroke sheets (the fallback, `--exact 0`), the colour arithmetic that behaves as the eye does (`tint`), and where the accent goes (`edge`: along the edges of things and on what stands high)
- aka: look::wash, look::strokes, look::tint, look::edge, painterly look, --look, painting, the brush, stroke sheets
- kind: look
- state: BUILT (last touched 2026-12-31); the strokes as baked sheets are the fallback: the shipped brush is the quad splats (`crates/game/src/splats.rs`, exploration 0020)
- lives: `crates/look/src/wash.rs`; `crates/look/src/strokes.rs`; `crates/look/src/tint.rs`; `crates/look/src/edge.rs`; [painting](../../design/painting.md); [0020](../../design/exploration/0020_brush_splats.md)
- needs: (none)
- used by: sky-and-fog, look-sheets-tool, look-underfall-ground
- try: `cargo run -p look --example palettes`

### look-contact-sheet
- is: drawing a contact sheet: a picture, a label on it, and a file on disk (the common drawing helper of the look examples)
- aka: look::sheet, contact sheet, label sheet
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/look/src/sheet.rs`; `crates/look/examples/skies.rs`
- needs: (none)
- used by: look-sheets-tool, look-eyeview
- try: `cargo run -p look --example skies`

### look-creature-colours
- is: what a creature and its school look like as data: the Brackenmaw's blue-black hide mottled fern-green, the Lakestilts' tall pale wader colours by part and kind, a school's magic on an animal (a stone creature's colour), what a morph wears of what it has eaten, the flash that is seen coming (gland, halo, ring, burst by time), and what a hit on a creature looks like
- aka: look::brackenmaw, look::waders, look::magic, look::morsel, look::flash, look::hit, creature colours, flash seen coming, morsel
- kind: look
- state: BUILT (last touched 2026-12-31); drawn by `game::hitfx`, `game::flash` and the creature modules (worker B); baked bred skins are `creature-skins`
- lives: `crates/look/src/brackenmaw.rs`; `crates/look/src/waders.rs`; `crates/look/src/magic.rs`; `crates/look/src/morsel.rs`; `crates/look/src/flash.rs`; `crates/look/src/hit.rs`
- needs: brackenmaw, lakestilts, morph-creature
- used by: hit-body-fx, creature-skins, floor-signs-telegraphs
- try: `cargo run -p look --example palettes`

### look-class-colours
- is: a colour for each of the five classes that move (`MOVERS`), taken from what each is dressed in and its magic; the Reaver's marks as colour and timing; the intro film's two remade moves' colours; the dying hunter's colours (old buff leather, a dark stain)
- aka: look::class, look::marks, look::introcast, look::hunter, class colour, reaver marks, intro cast colours
- kind: look
- state: BUILT (last touched 2026-12-31); the Bulwark has none (not a mover, `kit-bulwark`)
- lives: `crates/look/src/class.rs`; `crates/look/src/marks.rs`; `crates/look/src/introcast.rs`; `crates/look/src/hunter.rs`; [0040](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: move-tables, kit-reaver (conceptual: colours the Reaver's marks, no code link)
- used by: intro-cutscene, dying-hunter-drawn, class-advancement, eye-draws-things, advancement-flash
- try: `cargo run -p look --example palettes`

### look-targets
- is: the marks on a challenge course's targets: which colour and edge each button's board has, and its face as flat shapes
- aka: look::targets, target boards, course boards, button colours
- kind: look
- state: BUILT (last touched 2026-12-31); the board rocking and lit button are told by `play::observe`
- lives: `crates/look/src/targets.rs`
- needs: challenge-course-tables
- used by: class-courses, harrowgate-training-yard
- try: `cargo run -p look --example palettes`

### look-underfall-ground
- is: the Underfall's natural ground as colour data: ground cover (what grows), the lid's growth (crown shading, strata bands), the fallen things (broken rock heaps, shelf fungus, ferns, bones), the course stones (step, shore plate, hung stone, root, broken boulder), the top of the climb (one rock lid in daylight) and the wounded hunter's thread
- aka: look::cover, look::growth, look::fallen, look::stone, look::summit, look::thread, ground cover, strew of bones
- kind: look
- state: BUILT (last touched 2026-12-31); the sheet is `cargo run -p look --example cover`
- lives: `crates/look/src/cover.rs`; `crates/look/src/growth.rs`; `crates/look/src/fallen.rs`; `crates/look/src/stone.rs`; `crates/look/src/summit.rs`; `crates/look/src/thread.rs`; `crates/look/examples/cover.rs`
- needs: underfall-growth-table, underfall-summit, jump-courses
- used by: eye-draws-ground, underfall, lit-way-look
- try: `cargo run -p look --example cover`

### look-camp-and-party
- is: the ground of the hunters' camp under Harrowgate's wall by what it is (packed training-yard earth, worn grass), and the relief party's camp at the top of the climb (what the people hold, the captain's coat)
- aka: look::camp, look::party, camp ground colours, relief party colours, captain's coat
- kind: look
- state: BUILT (last touched 2026-12-31)
- lives: `crates/look/src/camp.rs`; `crates/look/src/party.rs`
- needs: harrowgate-camp (conceptual: colours for the camp's ground, named by place not by code), underfall-summit-camp
- used by: harrowgate-training-yard, camp-drawn
- try: `cargo run -p look --example atlas`
