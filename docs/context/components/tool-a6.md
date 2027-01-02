# Tool components: `look`'s eye (slice 2A, part 6)

Format: [README](README.md).

### look-eyeview
- is: a quick eye: a picture of a map from a given eye position, drawn on the CPU in about a second so a blockout's sightlines are judged before the game is launched
- aka: look::eyeview, sightline picture, blockout eye, quick eye (not the `eye` crate)
- kind: tool
- state: BUILT (last touched 2026-12-31); NAMING TRAP: not `eye-quick-picture`, which is the separate `crates/eye`
- lives: `crates/look/src/eyeview.rs`; `crates/look/examples/eyeview.rs`; `crates/look/examples/valley.rs`
- needs: atlas-plan, look-contact-sheet
- used by: place-generator, look-sheets-tool
- try: `cargo run --release -p look --example eyeview`
