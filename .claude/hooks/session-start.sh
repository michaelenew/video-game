#!/usr/bin/env bash
# Run when a Claude Code session opens. In a cloud session the container is
# fresh, and the desktop build will not compile without ALSA's headers
# (`alsa-sys`, for the game's sound), so install them before anything else
# runs. `scripts/setup-tools.sh` is the one place the install is written and
# skips in under a second when it is already there. Never fails the session:
# a failed install shows as a build error naming `alsa-sys`, and the log
# says why.
set -uo pipefail

[ "${CLAUDE_CODE_REMOTE:-}" = "true" ] || exit 0

cd "${CLAUDE_PROJECT_DIR:-$(dirname "$0")/../..}"
mkdir -p target
./scripts/setup-tools.sh desktop > target/setup-tools-desktop.log 2>&1 \
  || echo "setup-tools.sh desktop failed; see target/setup-tools-desktop.log" >&2

# Warm the blind playtester's binary (rig/play-mcp.py) so its first call does
# not wait on a build: detached, low priority, never waited for. A failure
# only shows in target/play-build.log; the server rebuilds on demand.
if ! pgrep -f "cargo build --release -p play" > /dev/null 2>&1; then
  nohup setsid nice -n 10 ./scripts/cargo.sh build --release -p play \
    > target/play-build.log 2>&1 < /dev/null &
fi
exit 0
