#!/bin/bash
# Grow the Underfall's bred bodies and write them to crates/game/assets/bred/
# (crates/game/src/bredskin.rs). No argument: every kind that has one now.
#   ./scripts/bake-bred.sh          the kinds in BAKED
#   ./scripts/bake-bred.sh 3 7      those kinds
#   ./scripts/bake-bred.sh all      every kind
cd "$(dirname "$0")/.." || exit 1
BAKE_BRED="${*:-1}" exec ./scripts/cargo.sh test --release -p game --bin game \
    bredskin::tests::bake_bred -- --exact --nocapture
