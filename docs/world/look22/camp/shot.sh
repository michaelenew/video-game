#!/bin/bash
# shot.sh <outdir> [flags...]: the camp from four places
OUT=$1; shift; mkdir -p $OUT
Xvfb :46 -screen 0 1280x760x24 >/dev/null 2>&1 & X=$!; sleep 2
while read n at yaw pitch; do f=$OUT/$n.png; rm -f $f
 DISPLAY=:46 WGPU_BACKEND=vulkan DEMO=0 ARENA_CHECKOUT=/home/user/video-game/.claude/worktrees/bodies SHOT_AT=$at SHOT_YAW=$yaw SHOT_PITCH=$pitch SHOT_IDLE=$f SHOT_IDLE_EXTRA=40 /home/user/video-game/.claude/worktrees/bodies/target/game-bin --course sword "$@" > $OUT/$n.log 2>&1 & G=$!
 for i in $(seq 1 240); do [ -s $f ] && break; kill -0 $G 2>/dev/null || break; sleep 1; done
 sleep 2; kill $G 2>/dev/null; wait $G 2>/dev/null; echo "$n $(stat -c %s $f 2>/dev/null) ${i}s"
done <<L
start -25,0 0 0.02
road -80,24 1.0 0.08
fire -45,8 0.3 0.05
back 28,4 3.2 0.05
arrival -62,24 -1.5708 0.1
L
kill $X; echo DONE
