# Look components: colour and light as data, `look` (slice 2A, part 1)

Each `look` module is a pure function from a few numbers to a colour, with no engine; the game's half draws it. Format: [README](README.md). Dates are `git log -1` dates of the main file. Whether each is BUILT and drawn is the game's (worker B's) half; here the state is that of the data.

### look-wash-strokes
- is: Defines the painted look as numbers: the watercolour wash, brush-stroke sheets, colour mixing that behaves as the eye does, and where accents go along edges and on high things. Worth a look before changing how the whole game is painted.
- aka: look::wash, look::strokes, look::tint, look::edge, painterly look, --look, painting, the brush, stroke sheets
- kind: look
- state: BUILT; the baked stroke sheets are only the fallback to the shipped brush
- lives: `crates/look/src/wash.rs`; `crates/look/src/strokes.rs`; `crates/look/src/tint.rs`; `crates/look/src/edge.rs`; [painting](../../design/painting.md); [0020](../../design/exploration/0020_brush_splats.md)
- needs: (none)
- try: `cargo run -p look --example palettes`

### look-contact-sheet
- is: Draws a labelled sheet of pictures to a file, the shared helper behind the look example programs. Could be reused for any quick visual comparison.
- aka: look::sheet, contact sheet, label sheet
- kind: look
- state: BUILT
- lives: `crates/look/src/sheet.rs`; `crates/look/examples/skies.rs`
- needs: (none)
- try: `cargo run -p look --example skies`

### look-creature-colours
- is: Holds the colours for each hunted creature and its school, what a morph wears of what it ate, warning flashes and what a hit looks like. Could colour any new species consistently.
- aka: look::brackenmaw, look::waders, look::magic, look::morsel, look::flash, look::hit, creature colours, flash seen coming, morsel
- kind: look
- state: BUILT; grown-skin colours are in creature-skins
- lives: `crates/look/src/brackenmaw.rs`; `crates/look/src/waders.rs`; `crates/look/src/magic.rs`; `crates/look/src/morsel.rs`; `crates/look/src/flash.rs`; `crates/look/src/hit.rs`
- needs: brackenmaw, lakestilts
- try: `cargo run -p look --example palettes`

### look-class-colours
- is: Gives each of the five mobile classes its colour from its dress and magic, plus the Reaver's marks and the dying hunter's stain. Could keep any class effect on palette.
- aka: look::class, look::marks, look::introcast, look::hunter, class colour, reaver marks, intro cast colours
- kind: look
- state: BUILT; the Bulwark has none because it is not a mover
- lives: `crates/look/src/class.rs`; `crates/look/src/marks.rs`; `crates/look/src/introcast.rs`; `crates/look/src/hunter.rs`; [0040](../../design/exploration/0040_reaver_setups_and_cash_ins.md)
- needs: move-tables
- try: `cargo run -p look --example palettes`

### look-targets
- is: Defines how a challenge course's target boards look: colour, edge and flat face. Could style any new target.
- aka: look::targets, target boards, course boards, button colours
- kind: look
- state: BUILT
- lives: `crates/look/src/targets.rs`
- needs: challenge-course-tables
- try: `cargo run -p look --example palettes`

### look-underfall-ground
- is: Holds the Underfall's natural ground colours: plant cover, crown shading, fallen rock, fungus, bones, course stones and the wounded hunter's trail. Worth a look for dressing a cave or pit.
- aka: look::cover, look::growth, look::fallen, look::stone, look::summit, look::thread, ground cover, strew of bones
- kind: look
- state: BUILT; the sheet draws with the cover example
- lives: `crates/look/src/cover.rs`; `crates/look/src/growth.rs`; `crates/look/src/fallen.rs`; `crates/look/src/stone.rs`; `crates/look/src/summit.rs`; `crates/look/src/thread.rs`; `crates/look/examples/cover.rs`
- needs: underfall-growth-table, underfall-summit, look-wash-strokes
- try: `cargo run -p look --example cover`

### look-camp-and-party
- is: Colours the hunters' camp ground under the city wall and the relief party's camp at the top of the climb, including people's gear and the captain's coat. Could dress any camp.
- aka: look::camp, look::party, camp ground colours, relief party colours, captain's coat
- kind: look
- state: BUILT
- lives: `crates/look/src/camp.rs`; `crates/look/src/party.rs`
- needs: underfall-summit-camp (design: draws the relief party's camp at the top of the climb; crates/look/src/party.rs)
- try: `cargo run -p look --example atlas`
