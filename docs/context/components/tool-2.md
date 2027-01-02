# Components: tool (part 2)

Entries of kind `tool`, continued from [tool.md](tool.md); format in [the catalogue](README.md).

### sound-sheet-tool
- is: Renders the game's whole voice to sound files and a sheet of spectrograms in about a second, plus advancement and opening-effect examples. Could support tuning or reviewing any sound without the game.
- aka: sound sheet, spectrograms, sound examples, listening check
- kind: tool
- state: BUILT; a sheet cannot judge timbre, listen
- lives: `crates/sound/examples/sheet.rs`; `crates/sound/examples/advancement.rs`; `crates/sound/examples/opening_fx.rs`; [sound](../sound.md)
- needs: sound-voice, sound-spectrum-wav
- try: `cargo run -p sound --example sheet`

### regions-ledger-tool
- is: A ledger of checksums of confirmed frames for each map region, watched the way a far-away peer in an open world would. Could support multiplayer where people spread over different regions; the simulation never reads it.
- aka: regions, region ledger, netcode ledger
- kind: tool
- state: BUILT; not a place-making tool
- lives: `crates/regions/src/lib.rs`; [regions design](../../design/regions.md)
- needs: world-regions, crowd-field, net-region-session, regions-session-watch
- try: `./scripts/test-all.py -p regions`

### component-catalogue-tool
- is: Looks up the catalogue of the project's parts, explains why one exists, and checks that the index has no pointer leading nowhere. Worth using before building anything, to see whether it already exists.
- aka: components.py, check-context, the index check, find before you build
- kind: tool
- state: BUILT
- lives: `scripts/components.py`; `scripts/check-context.py`; [components README](README.md)
- needs: none
- try: `python3 scripts/components.py find plates`
