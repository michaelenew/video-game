#!/usr/bin/env bash
# clean-targets: what build output can go, and with --go, away with it.
#
#   ./scripts/clean-targets.sh          # lists, deletes nothing
#   ./scripts/clean-targets.sh --go
#
# Only what a build makes again: the target/ of a worktree nobody has built or
# touched for a day (CLEAN_IDLE_HOURS), cargo's incremental caches, kept games
# past the newest, and our own crates' units not compiled for that long: cargo
# keeps one for every feature set and profile there has been, and deletes none. Never a source file, never a worktree itself, never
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
  for d in "$t"/{debug,release,wasm-release,wasm-quick,wasm32-unknown-unknown/debug,wasm32-unknown-unknown/wasm-release,wasm32-unknown-unknown/wasm-quick}/incremental; do
    [ -d "$d" ] && old+=("$d")
  done
done
stale=()
ours=$(sed -n 's/^name = "\(.*\)"/\1/p' crates/*/Cargo.toml | sort -u)
for t in "${both[@]}"; do
  for name in $ours; do
    while IFS= read -r stamp; do
      stale+=("${stamp%/fingerprint/*}")
    done < <(find "$t"/{debug,release,wasm-release,wasm-quick,wasm32-unknown-unknown/debug,wasm32-unknown-unknown/wasm-release,wasm32-unknown-unknown/wasm-quick}/build/"$name" \
      -mindepth 3 -maxdepth 3 -path '*/fingerprint/invoked.timestamp' -mmin "+$((idle * 60))" 2>/dev/null)
  done
done
while IFS= read -r d; do old+=("${d%/}"); done < <(ls -1dt "$main"/target/game-bins/*/ 2>/dev/null | tail -n +2)

[ $((${#old[@]} + ${#stale[@]})) -gt 0 ] || { echo "clean-targets: nothing to clean"; exit 0; }
[ ${#old[@]} -eq 0 ] || du -sh "${old[@]}"
[ ${#stale[@]} -eq 0 ] ||
  echo "$(printf '%s\0' "${stale[@]}" | du -ch --files0-from=- | tail -1 | cut -f1)	${#stale[@]} old units of our own crates"
if [ "$go" = 1 ]; then
  # Only the two targets it touches: another worktree's build is no matter.
  busy=""
  for pid in $(pgrep -x cargo); do
    at=$(readlink "/proc/$pid/cwd" 2>/dev/null) || at=$main
    case "$at/" in "$here"/* | "$main"/) busy=1 ;; "$main"/.claude/*) ;; "$main"/*) busy=1 ;; esac
  done
  if [ -n "$busy" ]; then
    echo "clean-targets: a cargo is running; try again when it is done" >&2
    exit 1
  fi
  [ ${#old[@]} -eq 0 ] || rm -rf "${old[@]}"
  [ ${#stale[@]} -eq 0 ] || printf '%s\0' "${stale[@]}" | xargs -0 rm -rf
  echo "clean-targets: gone; $(df -h "$here" | awk 'NR == 2 { print $4 }') free"
else
  echo "clean-targets: --go deletes these (a hard-linked library frees nothing until its last copy goes)"
fi
