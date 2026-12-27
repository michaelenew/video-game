#!/usr/bin/env bash
# places: pictures of several places in ONE start of the game, to look at.
#
#   ./scripts/places.sh target/p 'x,z[,y][@yaw,pitch];x,z...' [game arguments]
#   ./scripts/places.sh target/p '-21,0.8@0,-0.2;-25,-1.6' --arena training
#
# Writes target/p_place1.png, target/p_place2.png, ... The game does the moving
# and the saving (`SHOT_PLACES`, crates/game/src/shot.rs): it stands player one
# on each place as SHOT_AT does, turns the look there if `@yaw,pitch` (radians)
# is given, waits SHOT_PLACE_FRAMES render frames (default 40) and saves. A start
# of the game costs 30 to 40 s and a picture about 1 s more, so four places are
# about a minute where four starts are two to three.
#
# **FOR LOOKING, NOT FOR A HAND-OVER**: a picture after the first is drawn after
# the ones before it (what is drawn, the camera, the time of day), so it is not
# a fresh start's. Take what goes into a report from a start of its own
# (scripts/screenshot.sh). DEMO=0 here: nobody plays.
# Needs what `./scripts/setup-tools.sh shot` installs.
set -euo pipefail
cd "$(dirname "$0")/.."

OUT="${1:?usage: places.sh target/p 'x,z;x,z' [game arguments]}"
PLACES="${2:?the places: 'x,z[,y][@yaw,pitch];...'}"
shift 2
WAIT="${PLACES_TIMEOUT:-240}"
DISPLAY_NUM="${DISPLAY_NUM:-99}"

BIN=$(./scripts/game-bin.sh)
mkdir -p "$(dirname "$OUT")"
rm -f "${OUT}"_place*.png

export WGPU_BACKEND=vulkan
Xvfb ":$DISPLAY_NUM" -screen 0 1280x760x24 >/dev/null 2>&1 &
XVFB=$!
trap 'kill $XVFB 2>/dev/null || true' EXIT
sleep 2

DISPLAY=":$DISPLAY_NUM" DEMO=0 SHOT_OUT="$OUT" SHOT_PLACES="$PLACES" "$BIN" "$@" >/tmp/game-places.log 2>&1 &
GAME=$!
trap 'kill $GAME 2>/dev/null || true; kill $XVFB 2>/dev/null || true' EXIT
for _ in $(seq "$WAIT"); do
  kill -0 "$GAME" 2>/dev/null || break
  sleep 1
done
kill -0 "$GAME" 2>/dev/null && echo "places: the game was still running after $WAIT s; stopped" >&2
grep "shot: place" /tmp/game-places.log || true
ls -1 "${OUT}"_place*.png
