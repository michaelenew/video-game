#!/usr/bin/env bash
# clean-targets: what build output can go, and with --go, away with it.
#
#   ./scripts/clean-targets.sh          # lists, deletes nothing
#   ./scripts/clean-targets.sh --go
#
# Only what a build makes again: the target/ of a worktree nobody has built or
# touched for a day (CLEAN_IDLE_HOURS), cargo's incremental caches, and kept
# games past the newest. Never a source file, never a worktree itself, never
# the main checkout's compiled libraries, never this checkout's target/.
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd -P)
cd "$here"
main=$(dirname "$(cd "$(git rev-parse --git-common-dir)" && pwd -P)")
idle="${CLEAN_IDLE_HOURS:-24}"
go=0
[ "${1:-}" = --go ] && go=1

old=()
while IFS= read -r tree; do
  t="$tree/target"
  [ -d "$t" ] && [ "$tree" != "$main" ] && [ "$tree" != "$here" ] || continue
  # Anything at the top of the tree or of its build newer than that is in use.
  if [ -z "$(find "$tree" "$t" "$t"/release "$t"/debug -maxdepth 1 -mmin "-$((idle * 60))" 2>/dev/null | head -1)" ]; then
    old+=("$t")
  fi
done < <(git worktree list --porcelain | sed -n 's/^worktree //p')
both=("$main/target")
[ "$here" = "$main" ] || both+=("$here/target")
for t in "${both[@]}"; do
  for d in "$t"/{debug,release,wasm-release,wasm32-unknown-unknown/debug,wasm32-unknown-unknown/wasm-release}/incremental; do
    [ -d "$d" ] && old+=("$d")
  done
done
while IFS= read -r d; do old+=("${d%/}"); done < <(ls -1dt "$main"/target/game-bins/*/ 2>/dev/null | tail -n +2)

[ ${#old[@]} -gt 0 ] || { echo "clean-targets: nothing to clean"; exit 0; }
du -sh "${old[@]}"
if [ "$go" = 1 ]; then
  if pgrep -x cargo >/dev/null 2>&1; then
    echo "clean-targets: a cargo is running; try again when it is done" >&2
    exit 1
  fi
  rm -rf "${old[@]}"
  echo "clean-targets: gone; $(df -h "$here" | awk 'NR == 2 { print $4 }') free"
else
  echo "clean-targets: --go deletes these (a hard-linked library frees nothing until its last copy goes)"
fi
