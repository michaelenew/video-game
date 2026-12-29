#!/usr/bin/env bash
# game-bin: print the path of a game built from exactly this source, building
# one only if nobody has yet. What the picture scripts run.
#
#   "$(./scripts/game-bin.sh)" --hunt ridgeback
#
# Release, unless GAME_BIN_PROFILE says otherwise; GAME_BIN_FEATURES for
# cargo features. Binaries are kept for all checkouts in the main one's
# target/game-bins/<key>/, the newest three (170 MB each). The key is a hash of what the
# binary is compiled from: every file, committed or not, of `game` and the
# workspace crates it depends on (their tests/, examples/, benches/ and the
# game's assets/ apart), Cargo.toml, Cargo.lock, rust-toolchain.toml, the
# compiler, RUSTFLAGS, profile and features. The path printed is a two-line
# script in this checkout's target/ that points the binary at this checkout.
#
# NEEDS NO REBUILD (read as the game runs):
#   crates/game/assets/*.glb   the characters and creatures (art/ builds them)
#   flags         --p1 --hunt --arena --range --dev --look ... (the manual)
#   environment   SHOT_* DEMO DEBUG_OVERLAY OVEN OVEN_SEARCH BIND_POSE
#                 BRED_* GROWN_* ARENA_SETTINGS ARENA_TROPHIES ARENA_CHECKOUT
#   files         a --replay file; ~/.config/arena/
# **A build here keeps the compiler's half-done work** and is made apart from
# every other, in this checkout's target/pictures/ (2026-12-26): after a changed
# number 7 to 13 s, after a new function 44, where it was 91 to 150. The first
# in a checkout is a whole one (two to three minutes) and the folder grows to
# 1.4 GB. With under 6 GB free it builds the old way, beside the gate's.
# It is the same profile, `release`, but **the simulation runs at about half
# speed in it** (the compiler's half-done work costs inlining: all the tests, 554
# s whole and 978 s so, 2026-12-27), so a build made to MEASURE is the whole one:
# GAME_BIN_EXACT=1, which scripts/profile.sh sets. A picture does not mind.
#
# Everything else needs one: Rust, every .wgsl shader, paper.jpg, the fonts
# (assets/fonts/), tuned.rs (a
# tuning number changed by hand), the simulation's data files and Story's
# embedded recordings, camera tracks and subtitles.
#
# The commit the binary calls itself (ARENA_BUILD, used to match two players
# online) is that of its first build, so do not play online with one.
set -euo pipefail
here=$(cd "$(dirname "$0")/.." && pwd -P)
cd "$here"
if common=$(git rev-parse --git-common-dir 2>/dev/null); then
  main=$(dirname "$(cd "$common" && pwd -P)")
else
  main=$here
fi
profile="${GAME_BIN_PROFILE:-release}"
features="${GAME_BIN_FEATURES:-}"
bins="$main/target/game-bins"

key() {
  local dirs files
  # The workspace crates in game's dependency graph, build dependencies too.
  dirs=$(cargo tree -p game -e normal,build --prefix none |
    awk -v root="(${here}/" '{ i = index($0, root); if (i) { s = substr($0, i + length(root)); sub(/\).*/, "", s); print s } }' |
    sort -u)
  [ -n "$dirs" ] || { echo "game-bin: cargo tree named no crates" >&2; return 1; }
  files=$(git -c core.quotepath=off ls-files --cached --others --exclude-standard -- \
    $dirs Cargo.toml Cargo.lock rust-toolchain.toml \
    'docs/world/intro/scene/*.replay' 'docs/world/intro/scene/*.track' 'docs/world/intro/scene/*.srt' |
    awk -v dirs="$dirs" '
      BEGIN { n = split(dirs, d, "\n") }
      { for (i = 1; i <= n; i++) {
          p = d[i] "/"
          if (index($0, p) == 1) {
            r = substr($0, length(p) + 1)
            # The fonts are compiled in; the other assets are read as it runs.
            if (r ~ /^(tests|examples|benches)\// || (d[i] == "crates/game" && r ~ /^assets\// && r !~ /^assets\/fonts\//)) next
          }
        }
        print }' |
    sort -u | while IFS= read -r f; do [ -f "$f" ] && printf '%s\n' "$f"; done)
  {
    printf '%s\n' "$files"
    printf '%s\n' "$files" | git hash-object --stdin-paths
    echo "profile=$profile features=$features rustflags=${RUSTFLAGS:-} exact=${GAME_BIN_EXACT:-0}"
    rustc -vV
  } | git hash-object --stdin | cut -c1-16
}

# Print the wrapper that runs $1 against this checkout.
hand_out() {
  local wrapper="$here/target/game-bin"
  mkdir -p "$here/target"
  {
    echo '#!/usr/bin/env bash'
    printf 'export ARENA_CHECKOUT="${ARENA_CHECKOUT:-}"\n'
    printf '[ -n "$ARENA_CHECKOUT" ] || ARENA_CHECKOUT=%q\n' "$here"
    printf 'exec %q "$@"\n' "$1"
  } >"$wrapper.$$"
  chmod +x "$wrapper.$$"
  mv -f "$wrapper.$$" "$wrapper"
  echo "$wrapper"
}

k=$(key)
if [ -x "$bins/$k/game" ]; then
  touch "$bins/$k"
  hand_out "$bins/$k/game"
  exit 0
fi

flags=(-p game --bin game)
case "$profile" in
  release) flags+=(--release); out=release ;;
  dev) out=debug ;;
  *) flags+=(--profile "$profile"); out=$profile ;;
esac
[ -z "$features" ] || flags+=(--features "$features")
echo "game-bin: no game for this source ($k); building" >&2
built="${CARGO_TARGET_DIR:-$here/target}"
free=$(df -Pk "$here" | awk 'NR == 2 { print int($4 / 1048576) }')
if [ "$profile" = release ] && [ -z "$features" ] && [ -z "${CARGO_TARGET_DIR:-}" ] && [ "$free" -ge 6 ] && [ "${GAME_BIN_EXACT:-0}" = 0 ]; then
  # The outside libraries, taken from the main checkout and then linked in.
  ./scripts/seed-target.sh >&2 || true
  ./scripts/seed-target.sh --to "$here/target/pictures" >&2 || true
  built="$here/target/pictures/target"
  CARGO_TARGET_DIR="$built" CARGO_PROFILE_RELEASE_INCREMENTAL=true ./scripts/cargo.sh build "${flags[@]}" >&2
else
  ./scripts/cargo.sh build "${flags[@]}" >&2
fi
if [ "$(key)" != "$k" ]; then
  echo "game-bin: the source changed while it was building; run it again" >&2
  exit 1
fi
mkdir -p "$bins"
tmp=$(mktemp -d "$bins/.new.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
cp -p "$built/$out/game" "$tmp/game"
if [ -e "$bins/$k" ]; then rm -rf "$tmp"; else mv "$tmp" "$bins/$k"; fi
touch "$bins/$k"
trap - EXIT
# Keep the newest three, and nothing a killed copy left behind.
find "$bins" -maxdepth 1 -name '.new.*' -mmin +10 -exec rm -rf {} + 2>/dev/null || true
ls -1dt "$bins"/*/ 2>/dev/null | tail -n +4 | while IFS= read -r old; do rm -rf "$old"; done
hand_out "$bins/$k/game"
