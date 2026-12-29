#!/usr/bin/env bash
# Capture a verified take into a new directory. No game build or display setup.
#   scripts/bowl-capture.sh path/to/game output-dir [from to step width]
set -euo pipefail
game=$(realpath "${1:?path to native game}")
out=$(realpath -m "${2:?new output directory}")
cd "$(dirname "$0")/.."
case "${TAKE:-bowl}" in
    bowl|column) take="$PWD/docs/world/intro/scene/${TAKE:-bowl}" ;;
    *) echo "Use TAKE=bowl or TAKE=column" >&2; exit 2 ;;
esac
limit=$(( $(wc -l < "$take.track") - 1 ))
step=${5:-4}
from=${3:-4}
to=${4:-$limit}
width=${6:-960}
if (( from < 1 || from > to || to > limit || step < 1 || width < 320 || width > 3840 )); then
    echo "Expected frames 1..$limit, a positive step and width 320..3840." >&2
    exit 2
fi
to=$(( from + (to-from)/step*step ))
mkdir -p "$(dirname "$out")"
mkdir "$out"
# Bevy normally resolves assets relative to the compiled executable, which
# can live outside this checkout during a headless review.
export CARGO_MANIFEST_DIR="$PWD/crates/game" BEVY_ASSET_ROOT="$PWD/crates/game"
export DEMO=0 RUST_LOG="${RUST_LOG:-warn}"
export ARENA_CHECKOUT="$PWD" SHOT_BARE=1 SHOT_WIDTH="$width" SHOT_TRACK="$take.track"
export SHOT_REC="$from,$to,$step" SHOT_OUT="$out/frame"
export SHOT_PREROLL=$(( from > 60 ? from - 60 : 0 ))
"$game" --replay "$take.replay" >"$out/render.log" 2>&1 || {
    tail -30 "$out/render.log" >&2
    exit 1
}
grep -Fq "replaying $take.replay: $limit frames of " "$out/render.log" || {
    echo 'The game did not load the recorded fight.' >&2
    exit 1
}
python3 - "$out" "$from" "$to" "$step" <<'PY'
from pathlib import Path
from PIL import Image, ImageDraw, ImageStat
import sys
out=Path(sys.argv[1])
first,last,step=map(int,sys.argv[2:])
frames=sorted(out.glob('frame_*.png'))
ticks=[int(p.stem.split('_')[-1]) for p in frames]
if not ticks or ticks[0]>=first+step or ticks[-1]<last or any(b-a!=step for a,b in zip(ticks,ticks[1:])):
    raise SystemExit(f'Incomplete capture, {len(ticks)} frames, {ticks[:4]} ... {ticks[-4:]}')
chosen=sorted({round(i*(len(frames)-1)/11) for i in range(12)})
sheet=Image.new('RGB',(3*320,4*200),'#161616')
ink=ImageDraw.Draw(sheet)
for n,index in enumerate(chosen):
    with Image.open(frames[index]) as image:
        tile=image.convert('RGB').resize((320,180))
    if max(ImageStat.Stat(tile).stddev)<2:
        raise SystemExit(f'Featureless frame at tick {ticks[index]}')
    x,y=320*(n%3),200*(n//3)
    sheet.paste(tile,(x,y))
    ink.text((x+4,y+182),f'{ticks[index]}   {ticks[index]/60:.2f}s',fill='white')
sheet.save(out/'contact.jpg',quality=93)
print(len(frames),'frames from',ticks[0],'to',ticks[-1])
PY
ffmpeg -v error -framerate "60/$step" -pattern_type glob -i "$out/frame_*.png" \
    -c:v libx264 -threads 1 -crf 18 -vf 'pad=ceil(iw/2)*2:ceil(ih/2)*2' \
    -pix_fmt yuv420p -movflags +faststart "$out/take.mp4"
