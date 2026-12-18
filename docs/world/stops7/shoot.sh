#!/usr/bin/env bash
# One picture from the Novice's own camera in the Underfall, finished world.
#   shoot.sh out.png x,z[,y] yaw pitch
# (Xvfb + lavapipe, release build; SHOT_IDLE saves once the stream is idle.)
set -euo pipefail
cd "$(dirname "$0")/../../.."
OUT="$1"; AT="$2"; YAW="$3"; PITCH="$4"
N="${DISPLAY_NUM:-97}"
export WGPU_BACKEND=vulkan
Xvfb ":$N" -screen 0 1280x760x24 >/dev/null 2>&1 &
X=$!
trap 'kill $X 2>/dev/null || true' EXIT
sleep 2
DISPLAY=":$N" DEMO=0 SHOT_AT="$AT" SHOT_YAW="$YAW" SHOT_PITCH="$PITCH" \
  SHOT_IDLE="$OUT" SHOT_IDLE_EXTRA=200 \
  timeout 600 ./target/release/game --underfall --novice > /tmp/stops7-shot.log 2>&1 || true
ls -la "$OUT"
