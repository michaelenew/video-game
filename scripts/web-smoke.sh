#!/usr/bin/env bash
# Prove the browser build starts: build it if the one there is not of this
# source, serve it, load it in headless Chromium and report. Then prove two
# pages can play each other: two tabs open one room and must meet
# (`crates/web/room-smoke.mjs`).
#
#   ./scripts/web-smoke.sh [--full] [screenshot.png]
#
# **Two forms, and the last lines say which one ran.** The quick one, without a
# flag, draws the plain page and the painted look, and loads the rest with the
# drawing itself skipped (`crates/web/drawing.mjs`): what they check is buttons,
# rooms and replays, and here a picture takes most of a second. They leave no
# pictures. It is also built quickly (`build-game.sh --quick`), so it is not
# byte for byte what is published. `--full` (or WEB_FULL=1) builds the page as
# it is published and draws every step, half an hour more: it is the form to
# run before anything goes to main.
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

FULL="${WEB_FULL:-0}"
if [ "${1:-}" = --full ]; then
  FULL=1
  shift
fi
OUT="${1:-target/web-smoke.png}"
if [ "$FULL" = 1 ]; then
  FORM="FULL: the page as it is published, every step drawn"
  quick=""
else
  quick=" quick"
  FORM="QUICK: a quick build, and drawing skipped in the replay, front menu, room, menu and diagnosis steps; run --full before main"
  # No picture of an older run to be taken for this one's.
  rm -f "${OUT%.png}"-front-*.png "${OUT%.png}"-room-*.png "${OUT%.png}"-menu-*.png "${OUT%.png}-diag.png"
  export WEB_DRAW=0
fi
PORT="${PORT:-8080}"

built_from() { cat target/web-from.txt 2>/dev/null || echo "an unknown commit"; }

# The browsers this user has running. Each step starts one and closes it; one
# left alive by a step that stalled or was killed holds three or four gigabytes
# and is beside the next step's, which is how a run on a 15 GB machine is
# killed for memory (2026-12-28).
chromes() { pgrep -u "$(id -u)" -f chrome-headless-shell | tr '\n' ' ' || true; }

# A step does not start beside another browser, and what it leaves behind it
# does not outlive it.
step() {
  local name="$1" from=$SECONDS before after pid code=0
  shift
  before=$(chromes)
  if [ -n "$before" ]; then
    echo "web-smoke: FAIL: a browser from before is still alive (pid $before); stop it (kill $before) and run again" >&2
    return 1
  fi
  echo "web-smoke: $name"
  "$@" || code=$?
  after=$(chromes)
  for pid in $after; do
    echo "web-smoke: $name left a browser alive (pid $pid, $(ps -o rss= -p "$pid" | tr -d ' ') kB); closing it"
    kill "$pid" 2>/dev/null || true
  done
  [ "$code" = 0 ] || return "$code"
  echo "web-smoke: $name ok, $((SECONDS - from)) s"
}

SERVER=
finish() {
  status=$?
  [ -z "$SERVER" ] || kill "$SERVER" 2>/dev/null || true
  now="$(./crates/web/build-game.sh --from)$quick"
  if [ "$(built_from)" != "$now" ]; then
    echo "web-smoke: FAIL: the page is not of the source as it stands, $now" >&2
    [ "$status" != 0 ] || status=1
  fi
  echo "PAGE BUILT FROM $(built_from)"
  echo "FORM $FORM"
  echo "web-smoke: exit $status"
  exit "$status"
}
trap finish EXIT

if [ ! -f target/web/game_bg.wasm ] || [ "${WEB_REBUILD:-0}" = 1 ] || [ "$(built_from)" != "$(./crates/web/build-game.sh --from)$quick" ]; then
  echo "web-smoke: building the page: the one here is from $(built_from)"
  step "the page built" ./crates/web/build-game.sh ${quick:+--quick}
fi
# And the module says so itself: the commit is baked into it.
if ! grep -aq "$(built_from | cut -c1-7)" target/web/game_bg.wasm; then
  echo "web-smoke: FAIL: the module does not carry the commit it is said to be of" >&2
  exit 1
fi

python3 -m http.server --directory target/web "$PORT" >/dev/null 2>&1 &
SERVER=$!
sleep 1

step "the plain page" node crates/web/smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "$OUT"

# The page saves a replay with Y, and this build reproduces it bit for bit:
# the file leaves the browser and goes through the harness that judges fights
# (`docs/design/replays.md`). The judge exits non-zero if the replay does not
# reproduce, which fails the smoke.
step "a replay saved" node crates/web/replay-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}"
judge() { cargo run -q -p hunt --bin replay -- "${OUT%.png}.replay" | head -4; }
step "the replay judged" judge

step "the front menu" node crates/web/front-smoke.mjs "http://127.0.0.1:$PORT/" "${OUT%.png}-front"

# A painted look compiles shaders of its own, and one that the browser refuses
# takes the page down (2026-12-24, `wash.wgsl`): one of them is loaded too.
step "a painted look" node crates/web/smoke.mjs "http://127.0.0.1:$PORT/?look=brushed" "${OUT%.png}-painted.png"

if [ "${WEB_ROOM:-1}" != 0 ]; then
  step "two tabs in a room" node crates/web/room-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-room"
  step "two tabs by the menu" node crates/web/menu-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-menu"
  step "a room that cannot form" node crates/web/diag-smoke.mjs "http://127.0.0.1:$PORT/${WEB_QUERY:+?$WEB_QUERY}" "${OUT%.png}-diag"
fi
