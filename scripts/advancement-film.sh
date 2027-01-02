#!/usr/bin/env bash
# advancement-film: a film WITH SOUND of a class being taken at the camp, for
# the owner to judge (the flash is crates/game/src/ascend.rs, the chime
# crates/sound's `Patch::Ascend`, the same cue the game plays on
# `World::became`).
#
#   ./scripts/advancement-film.sh <class> <out.mp4>
#   ./scripts/advancement-film.sh champion docs/world/first-hour/advancement/advancement_champion.mp4
#
# <class>: champion, reaver, elementalist, dual or blood (sim::class::MOVERS).
# How: the Start line comes from `recruit_with_plate_start(class)` (printed by
# `cargo run -p sound --example advancement`, which also renders the chime to a
# WAV); the game is run with --camp-save, DEMO=1 and SHOT_PRESS pressing TAKE
# at frame PRESS (default 40), and SHOT_REC films every 2nd simulation frame
# from PRESS-30 to PRESS+150 (the deterministic recorder: the software renderer
# is slow, but every picture is exactly 2 sixtieths of a second on from the
# last). The 91 pictures are played at 30 a second, i.e. at game speed (3.0 s),
# the chime is placed at the press with adelay and silence is elsewhere;
# H.264 yuv420p + AAC, 1280x760, CRF raised until under ~6 MB.
# Env: DISPLAY_NUM (default 97), PRESS, KEEP=1 to keep target/advfilm/<class>/.
# Needs `./scripts/setup-tools.sh shot` (Xvfb, lavapipe) and ffmpeg.
set -euo pipefail
cd "$(dirname "$0")/.."
class=${1:?usage: advancement-film.sh <class> <out.mp4>}
out=${2:?usage: advancement-film.sh <class> <out.mp4>}
press=${PRESS:-40}
disp=${DISPLAY_NUM:-97}
work=target/advfilm/$class
rm -rf "$work"; mkdir -p "$work"

./scripts/cargo.sh run --release -q -p sound --example advancement -- \
  "$class" "$work/chime.wav" "$work/start.txt"
BIN=$(./scripts/game-bin.sh)

Xvfb ":$disp" -screen 0 1280x760x24 >/dev/null 2>&1 & X=$!
trap 'kill $X 2>/dev/null || true' EXIT
sleep 2
DISPLAY=":$disp" WGPU_BACKEND=vulkan DEMO=1 \
  SHOT_PRESS="_:$press,TAKE:1,_:99999" \
  SHOT_REC="$((press - 30)),$((press + 150)),2" SHOT_OUT="$work/p" \
  "$BIN" --camp-save "$(cat "$work/start.txt")" >"$work/game.log" 2>&1 || true
kill $X 2>/dev/null || true
n=$(ls "$work"/p_*.png | wc -l)
[ "$n" -ge 80 ] || { echo "advancement-film: only $n pictures, see $work/game.log" >&2; exit 1; }

# The pictures are numbered by simulation frame; number them 1..n for ffmpeg.
i=0; for f in $(ls "$work"/p_*.png | sort); do
  i=$((i + 1)); ln -sf "$(pwd)/$f" "$work/n_$(printf %04d $i).png"
done
# The press is the 16th picture (30 frames before it, 2 to a picture): 0.5 s.
delay_ms=500
for crf in 24 28 32 36; do
  ffmpeg -y -loglevel error -framerate 30 -i "$work/n_%04d.png" -i "$work/chime.wav" \
    -filter_complex "[1:a]adelay=${delay_ms}|${delay_ms},apad,aformat=sample_rates=44100:channel_layouts=mono[a]" \
    -map 0:v -map "[a]" -c:v libx264 -preset slow -crf "$crf" -pix_fmt yuv420p \
    -c:a aac -b:a 128k -shortest -movflags +faststart "$out"
  [ "$(stat -c %s "$out")" -lt 6000000 ] && break
done
[ -n "${KEEP:-}" ] || rm -rf "$work"/p_*.png "$work"/n_*.png
ls -l "$out"
