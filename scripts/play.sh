#!/usr/bin/env bash
# The play tool: the game on stdin and stdout. Builds the release binary if it
# is missing, then runs it with whatever arguments it was given.
#
#   scripts/play.sh                              a conversation (each reply ends in a `.` line)
#   scripts/play.sh --log s.txt 'start gnawers champion'
#   scripts/play.sh --shots ./shots --log s.txt 'eye'
#
# See docs/world/playbook/tools/play.md.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
bin="$root/target/release/play"
if [ ! -x "$bin" ]; then
  (cd "$root" && nice -n 10 cargo build --release -p play >&2)
fi
exec "$bin" "$@"
