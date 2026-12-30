#!/usr/bin/env bash
# Capture the actual X11 game window including egui, while SHOT_FILM holds it.
# Run on the game's DISPLAY. Requires xwininfo and ImageMagick.
# Usage: scripts/film-window.sh FIRST LAST STEP OUTPUT_DIRECTORY
set -euo pipefail
if [[ $# != 4 || ! $1 =~ ^[0-9]+$ || ! $2 =~ ^[0-9]+$ || ! $3 =~ ^[0-9]+$ ]]; then
    echo "usage: $0 FIRST LAST STEP OUTPUT_DIRECTORY" >&2
    exit 2
fi
first=$((10#$1)) last=$((10#$2)) step=$((10#$3))
((step > 0 && last >= first)) || exit 2
command -v xwininfo import >/dev/null
xwininfo -root >/dev/null
mkdir -p -- "$4"
for ((frame=first; frame<=last; frame+=step)); do
    title="Arena film $frame"
    printf -v file '%s/%05d.png' "$4" "$frame"
    until_at=$((SECONDS + ${FILM_WAIT:-600}))
    while ! xwininfo -name "$title" >/dev/null 2>&1; do
        if ((SECONDS > until_at)) || xwininfo -root -tree |
            awk -v f="$frame" '/"Arena film [0-9]+"/ && $4+0>f {passed=1} END {exit !passed}'; then
            echo "Missed $title" >&2
            exit 1
        fi
        sleep 0.05
    done
    import -window "$title" "$file"
    echo "$file"
done
