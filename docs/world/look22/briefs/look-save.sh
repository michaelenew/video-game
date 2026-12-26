#!/bin/bash
# look-save.sh "<message>": commit what stands in the worktree stones, merge it into claude/world-picture, push that branch only.
set -e
W=/home/user/video-game/.claude/worktrees/stones; M=/home/user/video-game
T=$'\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh'
git -C "$W" add -A crates docs; git -C "$W" diff --cached --quiet || git -C "$W" commit -qm "Look, intro film: $1$T"
H=$(git -C "$W" rev-parse --short HEAD)
cd "$M"; target/look-merge.sh "$H" "Merge the intro film's work: $1$T" 2>&1 | tail -1
git push -q origin claude/world-picture; git status -sb | head -1; echo "saved $H"
