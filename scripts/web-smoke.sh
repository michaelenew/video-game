#!/usr/bin/env bash
# Prove the browser build starts: build it if the one there is not of this
# source, serve it, load it in headless Chromium and report. Then prove two
# pages can play each other: two tabs open one room and must meet
# (`crates/web/room-smoke.mjs`).
#
#   ./scripts/web-smoke.sh [screenshot.png]
#
# Then the page saves a replay with Y and the harness judges it
# (`crates/web/replay-smoke.mjs`, then `cargo run -p hunt --bin replay`).
# Then one painted look (`?look=brushed`) is loaded, failing on any console
# error. Then the Esc menu: one tab creates a room from it, another joins from it
# (`crates/web/menu-smoke.mjs`). Then a room that cannot form must say why, in
# the console and with F10 in the menu (`crates/web/diag-smoke.mjs`).
#
# WEB_ROOM=0 skips the room, menu and diagnosis checks, which load the game
# five times more.
# The page is built again whenever it was not built from the source as it
# stands: another commit, or a file changed since (2026-12-24: a day of page
# loads was of an old commit's page, because one was there). The last lines say
# PAGE BUILT FROM and the exit status, and it fails if HEAD has moved on by then.
# WEB_REBUILD=1 rebuilds whatever is there. WEB_QUERY=hunt=gnawers
# loads the page asking for something, so a creature can be checked reachable. The build needs
# `./scripts/setup-tools.sh web` and the browser needs `... browser`; both are
# idempotent and a session that knows it will end here starts them first, in
# the background (see CLAUDE.md, "Tools that are not on every machine").
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="${1:-target/web-smoke.png}"
PORT="${PORT:-8080}"

built_from() { cat target/web-from.txt 2>/dev/null || echo "an unknown commit"; }

SERVER=
finish() {
  status=$?
  [ -z "$SERVER" ] || kill "$SERVER" 2>/dev/null || true
  now=$(./crates/web/build-game.sh --from)
  if [ "$(built_from)" != "$now" ]; then
    echo "web-smoke: FAIL: the page is not of the source as it stands, $now" >&2
    [ "$status" != 0 ] || status=1
  fi
  echo "PAGE BUILT FROM $(built_from)"
  echo "web-smoke: exit $status"
  exit "$status"
}
trap finish EXIT

if [ ! -f target/web/game_bg.wasm ] || [ "${WEB_REBUILD:-0}" = 1 ] || [ "$(built_from)" != "$(./crates/web/build-game.sh --from)" ]; then
  echo "web-smoke: building the page: the one here is from $(built_from)"
  ./crates/web/build-game.sh
fi
# And the module says so itself: the commit is baked into it.
if ! grep -aq "$(built_from | cut -c1-7)" target/web/game_bg.wasm; then
  echo "web-smoke: FAIL: the module does not carry the commit it is said to be of" >&2
  exit 1
fi

python3 -m http.server --directory target/web "$PORT" >/dev/null 2>&1 &
SERVER=$!
sleep 1

node crates/web/smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "$OUT"

# The page saves a replay with Y, and this build reproduces it bit for bit:
# the file leaves the browser and goes through the harness that judges fights
# (`docs/design/replays.md`). The judge exits non-zero if the replay does not
# reproduce, which fails the smoke.
node crates/web/replay-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}"
cargo run -q -p hunt --bin replay -- "${OUT%.png}.replay" | head -4

node crates/web/front-smoke.mjs "http://127.0.0.1:$PORT/" "${OUT%.png}-front"

# A painted look compiles shaders of its own, and one that the browser refuses
# takes the page down (2026-12-24, `wash.wgsl`): one of them is loaded too.
node crates/web/smoke.mjs "http://127.0.0.1:$PORT/?look=brushed" "${OUT%.png}-painted.png"

if [ "${WEB_ROOM:-1}" != 0 ]; then
  node crates/web/room-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-room"
  node crates/web/menu-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-menu"
  node crates/web/diag-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-diag"
fi
