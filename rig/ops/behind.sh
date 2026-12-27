#!/usr/bin/env bash
# Which lead branches are behind the line, and by how much.
#
#   ./rig/ops/behind.sh          # the leads
#   ./rig/ops/behind.sh --all    # their workers' branches too
#
# "behind" is commits on the line the branch lacks; "ahead" what it has to offer.
set -euo pipefail
line=origin/claude/world-engagement-plan-x5amk6
all=${1:-}
git fetch -q origin
echo "line $(git log -1 --format='%h, %cr: %s' "$line" | cut -c1-90)"
git for-each-ref --format='%(refname:short) %(committerdate:unix)' refs/remotes/origin/claude/world-\* |
  while read -r branch when; do
    [ "$branch" != "$line" ] || continue
    # claude/world-engine is a lead's; claude/world-systems-cart a worker's.
    [ "$all" = --all ] || [[ "${branch#origin/claude/world-}" != *-* ]] || continue
    [ $(($(date +%s) - when)) -lt 604800 ] || continue # quiet for a week: not a lead at work
    read -r behind ahead < <(git rev-list --left-right --count "$line...$branch")
    printf '%-34s behind %4d  ahead %4d  last commit %s\n' "${branch#origin/}" "$behind" "$ahead" \
      "$(git log -1 --format=%cr "$branch")"
  done | sort -t d -k2
