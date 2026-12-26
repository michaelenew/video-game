#!/bin/bash
# look-save2.sh "<message>": commit what stands in the worktree summit, merge it into claude/world-picture, push that branch only.
set -e
W=/home/user/video-game/.claude/worktrees/summit; M=/home/user/video-game
T=$'\n\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_018Vt8Z1XjTGPW9Qxo2SX8hh'
git -C "$W" add -A crates docs; git -C "$W" diff --cached --quiet || git -C "$W" commit -qm "Look, intro land: $1$T"
H=$(git -C "$W" rev-parse --short HEAD)
cd "$M"; target/look-merge.sh "$H" "Merge the intro land's work: $1$T" 2>&1 | tail -1
git push -q origin claude/world-picture; git status -sb | head -1; echo "saved $H"
