#!/usr/bin/env bash
# The play tool: the game on stdin and stdout. Builds the release binary (a
# no-op when it is current), then runs it with whatever arguments it was given.
#
#   scripts/play.sh                              a conversation (each reply ends in a `.` line)
#   scripts/play.sh --log s.txt 'start gnawers champion'
#   scripts/play.sh --shots ./shots --log s.txt 'eye'
#
# See docs/world/playbook/tools/play.md.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
(cd "$root" && nice -n 10 ./scripts/cargo.sh build --release -p play >&2)
exec "$root/target/release/play" "$@"
