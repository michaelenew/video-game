# Tool components: `look`'s eye (slice 2A, part 6)

Format: [README](README.md).

### look-eyeview
- is: A quick picture of a map from a given eye position, drawn on the processor in about a second so a blockout's sightlines are judged before the game is launched. Naming trap: this is not the testers' quick picture, which is a separate tool.
- aka: look::eyeview, sightline picture, blockout eye, quick eye (not the `eye` crate)
- kind: tool
- state: BUILT
- lives: `crates/look/src/eyeview.rs`; `crates/look/examples/eyeview.rs`; `crates/look/examples/valley.rs`
- needs: atlas-plan, look-contact-sheet
- try: `cargo run --release -p look --example eyeview`
