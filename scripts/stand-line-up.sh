#!/usr/bin/env bash
# stand-line-up: stand bodies of the creature generator on open ground in
# daylight, side-on with a fighter beside each, and tile the pictures into one
# numbered sheet. A DEV TOOL for judging what the generator makes as the
# player sees it (the game's own renderer: painted boxes, or the grown skin for
# the baked kinds in `bredskin::BAKED` -- not when a body is stood here, which
# draws boxes).
#
#   ./scripts/stand-line-up.sh target/fh/line.jpg U12 U26 11:3 F22.1
#   LEN=5 ./scripts/stand-line-up.sh out.jpg $(seq -f 'U%02g' 0 32)
#
# A body is `U<row>` or `<row>` (a baked Underfall row), or `<seed>:<index>` /
# `F<seed>.<index>` (a fresh body of `breedcheck truescale picks`: seeds 11,
# 22, 33; index 0 to 5). LEN is the length in metres a body is brought to by its
# size slider alone (default 5; 0 is each body's own). One game start a body
# (about 50 s): the knob is read at start (`Oven BredStand*`, `SHOT_STAND`,
# `crates/game/src/shot.rs`; it uses the first hunt's quarry's slot underneath,
# and the South Bank's meadow, so every body is on the same ground).
# The body is awake when the picture is taken: it may have turned or stepped.
# **It grows each body first** (`BAKE_STAND`, `bredskin::tests::bake_bred`: under
# a second a body, about two minutes the first time for the test build), so a
# body is drawn with the game's GROWN SKIN as a baked kind is, not as boxes;
# `GROWN=0` skips that and draws painted boxes. Every tile is captioned
# GROWN SKIN or PAINTED BOXES (a body whose file could not be grown is boxes).
# SWARM="U00 11:0" tags those tiles `swarm: drawn as one tiny body`.
# Needs what `./scripts/setup-tools.sh shot` installs (Xvfb, ImageMagick).
set -uo pipefail
cd "$(dirname "$0")/.."
OUT="${1:?usage: stand-line-up.sh out.jpg body...}"
shift
DISPLAY_NUM="${DISPLAY_NUM:-91}"
LEN="${LEN:-5}"
WAIT="${WAIT:-50}"
pick_of() {  # a body's number for the Oven knob: U12 / 12 / 11:3 / F11.3
  local s="${1#[Uu]}"
  case "$s" in [Ss][0-9]*) echo $((52 + 10#${s#[Ss]})); return ;; esac
  case "$s" in
    [Ff]*) s="${s#[Ff]}"; s="${s/./:}" ;;
  esac
  if [[ "$s" == *:* ]]; then echo $((34 + (10#${s%%:*} - 11) / 11 * 6 + 10#${s##*:})); else echo $((10#$s + 1)); fi
}
if [ "${GROWN:-1}" != 0 ]; then
  picks=""
  for b in "$@"; do picks="$picks,$(pick_of "$b")"; done
  rm -rf crates/game/assets/bred/stand
  BAKE_STAND="${picks#,}" BAKE_STAND_LEN="$LEN" ./scripts/cargo.sh test --release -p game --bin game \
    bredskin::tests::bake_bred -- --exact --nocapture 2>&1 | grep "^stand "
fi
BIN=$(./scripts/game-bin.sh)
TMP="${OUT%.*}_frames"
mkdir -p "$TMP"
pgrep -f "Xvfb :$DISPLAY_NUM" >/dev/null || { Xvfb ":$DISPLAY_NUM" -screen 0 1280x760x24 >/dev/null 2>&1 & sleep 2; }
for b in "$@"; do
  DISPLAY=":$DISPLAY_NUM" WGPU_BACKEND=vulkan DEMO=0 SHOT_STAND="$b" SHOT_STAND_LEN="$LEN" \
    SHOT_AT=66,-51 SHOT_EYE=62,1.5,-51.5,68,1.5,-46 SHOT_FRAME=3 \
    "$BIN" --first-hunt --p1 champion >/dev/null 2>&1 &
  G=$!
  sleep "$WAIT"
  DISPLAY=":$DISPLAY_NUM" import -window root "$TMP/$b.png"
  kill "$G" 2>/dev/null; wait "$G" 2>/dev/null
done
args=()
for b in "$@"; do
  tag="PAINTED BOXES"
  [ -f "crates/game/assets/bred/stand/$(printf %02d "$(pick_of "$b")")_${LEN}.bred" ] && tag="GROWN SKIN + FLESH"
  note=""
  case " ${SWARM:-} " in *" $b "*) note=" swarm: drawn as one tiny body" ;; esac
  args+=(-label "$b  [$tag]$note" "$TMP/$b.png")
done
montage "${args[@]}" -tile 2x -geometry 800x474+3+3 -pointsize 18 -background white -fill black "$OUT"
echo "$OUT"
