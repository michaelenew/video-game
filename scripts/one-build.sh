#!/usr/bin/env bash
# one-build: do the tests ask for the same outside libraries as the game?
#
#   ./scripts/one-build.sh      # a second; prints and fails on a difference
#
# A library built with one more feature is another library to cargo, and so is
# everything that rests on it. On 2026-12-24 a test's font reader, asked for
# with its default features, had the text half of the engine (six crates of
# Bevy among them) compiled twice in every container: once for the game and
# once for the tests. The cure is to ask in [dev-dependencies] for exactly the
# features the library already has (`default-features = false`, and the ones
# used). scripts/gate.sh runs this.
set -uo pipefail
cd "$(dirname "$0")/.."
asked() {
  cargo tree --offline --workspace --prefix none -f '{p}|{f}' -e "$1" 2>/dev/null |
    sed 's/ (\*)$//' | grep -v '(/' | sort -u
}
game=$(asked normal,build)
[ -n "$game" ] || { echo "one-build: cargo tree said nothing"; exit 1; }
# A library only the tests have costs one build, and is not this.
names=$(printf '%s\n' "$game" | cut -d' ' -f1,2 | cut -d'|' -f1 | sort -u)
twice=$(comm -13 <(printf '%s\n' "$game") <(asked normal,build,dev) |
  while IFS= read -r line; do
    printf '%s\n' "$names" | grep -qxF "${line%%|*}" && printf '%s\n' "$line"
  done)
[ -z "$twice" ] && { echo "one-build: ok"; exit 0; }
echo "one-build: the tests ask for these with other features than the game does,"
echo "so they, and all that rests on them, are compiled twice:"
printf '%s\n' "$twice" | sed 's/^/  /'
exit 1
