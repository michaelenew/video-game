#!/usr/bin/env bash
# Prove the browser build starts: build it if the one there is not of this
# source, serve it, load it in headless Chromium and report. Then prove two
# pages can play each other: two tabs open one room and must meet
# (`crates/web/room-smoke.mjs`).
#
#   ./scripts/web-smoke.sh [--full] [screenshot.png]
#
# **Two forms, and the last lines say which one ran.** The quick one, without a
# flag, draws the plain page and the painted look, and loads the rest with the
# drawing itself skipped (`crates/web/drawing.mjs`): what they check is buttons,
# rooms and replays, and here a picture takes most of a second. They leave no
# pictures. It is also built quickly (`build-game.sh --quick`), so it is not
# byte for byte what is published. `--full` (or WEB_FULL=1) builds the page as
# it is published and draws every step, half an hour more: it is the form to
# run before anything goes to main.
#
# Then the page saves a replay with Y and the harness judges it
# (`crates/web/replay-smoke.mjs`, then `cargo run -p hunt --bin replay`).
# Then one painted look (`?look=brushed`) is loaded, failing on any console
# error. Then the Esc menu: one tab creates a room from it, another joins from it
# (`crates/web/menu-smoke.mjs`). Then a room that cannot form must say why, in
# the console and with F10 in the menu (`crates/web/diag-smoke.mjs`).
#
# **It tests the commit it says, and the line may move meanwhile** (2027-01-02).
# A page built from a checkout that is committed to while it builds is of neither
# commit, so the run is voided; that froze the shared line for an hour. So the run
# goes to a worktree of its own, on a fixed commit (`target/smoke/tree`, beside
# the main checkout's target, moved to each commit so its compiled crates stay warm), and nothing
# anyone does in their checkout touches it:
#
#   ./scripts/web-smoke.sh --full          # a clean checkout: --at HEAD, as below
#   ./scripts/web-smoke.sh --at <rev> [--full]   # that commit, whatever is checked out
#   ./scripts/web-smoke.sh --here          # this checkout as it stands, uncommitted
#                                          # changes too; it must not change meanwhile
#
# The last lines say `TESTED <full hash>` (and how far the checkout has moved
# since, which is information, not a failure), `FORM`, and the exit status.
# One page test at a time on a machine (`target/.paging`): a browser holds 3 to
# 5.6 GB and the steps refuse to start beside another browser.
#
# WEB_ROOM=0 skips the room, menu and diagnosis checks, which load the game
# five times more.
# The page is built again whenever it was not built from the source as it
# stands: another commit, or a file changed since (2026-12-24: a day of page
# loads was of an old commit's page, because one was there). The last lines say
# PAGE BUILT FROM and the exit status, and it fails if HEAD has moved on by then.
# WEB_REBUILD=1 rebuilds whatever is there. WEB_QUERY=hunt=gnawers
# loads the page asking for something, so a creature can be checked reachable. The build needs
# `./scripts/setup-tools.sh web` and the browser needs `... browser`; both are
# idempotent and a session that knows it will end here starts them first, in
# the background (see CLAUDE.md, "Tools that are not on every machine").
set -euo pipefail
# The script is this checkout's, whatever commit it tests: it runs in the worktree
# of that commit (WEB_SMOKE_TREE), whose own crates/web/*.mjs it uses.
here=$(cd "$(dirname "$0")/.." && pwd)
cd "${WEB_SMOKE_TREE:-$here}"

FULL="${WEB_FULL:-0}"
# The two tabs by the menu and the diagnosis assert rooms, buttons and text, not pixels, and drawn they took 1,306 s and 77 s
# against 298 s and 26 s (2027-01-02): undrawn unless WEB_UNDRAWN says otherwise (WEB_UNDRAWN= draws every step).
WEB_UNDRAWN="${WEB_UNDRAWN-menu,diag}"
AT="${WEB_AT:-}"
HERE=0
while [ $# -gt 0 ]; do
  case "$1" in
    --full) FULL=1; shift ;;
    --here) HERE=1; shift ;;
    --at) AT="${2:?--at needs a commit}"; shift 2 ;;
    *) break ;;
  esac
done

# One page test at a time on a machine: a browser holds 3 to 5.6 GB, and the one
# worktree below is moved to the commit asked for. Taken here, before anything is
# moved, and held by the run that takes over (the descriptor survives `exec`).
if [ -z "${WEB_SMOKE_IN_WORKTREE:-}" ] && command -v flock >/dev/null; then
  lockdir=$(dirname "$(cd "$(git rev-parse --git-common-dir)" && pwd -P)")/target
  mkdir -p "$lockdir"
  exec 7>>"$lockdir/.paging"
  if ! flock -n 7; then
    echo "web-smoke: another page test is running on this machine; waiting for it"
    flock 7
  fi
fi

# Out of the checkout: a worktree of the commit, and this script run again there.
# A clean checkout's full run does that unasked; only --here keeps to the checkout.
if [ -z "${WEB_SMOKE_IN_WORKTREE:-}" ] && [ "$HERE" = 0 ]; then
  if [ -z "$AT" ] && [ "$FULL" = 1 ] && [ -z "$(git status --porcelain 2>/dev/null)" ]; then
    AT=HEAD
  fi
  if [ -n "$AT" ]; then
    rev=$(git rev-parse --verify "$AT^{commit}") || { echo "web-smoke: no commit $AT" >&2; exit 2; }
    main=$(dirname "$(cd "$(git rev-parse --git-common-dir)" && pwd -P)")
    tree="$main/target/smoke/tree"
    mkdir -p "$main/target/smoke"
    if [ -d "$tree" ]; then
      git -C "$tree" checkout -q --detach "$rev"
    else
      git worktree add -q --detach "$tree" "$rev"
    fi
    echo "web-smoke: testing commit $rev in $tree (this checkout is free to move)"
    # A picture path given relative is kept beside the checkout that asked.
    args=()
    [ "$FULL" = 1 ] && args+=(--full)
    if [ $# -gt 0 ]; then
      case "$1" in /*) args+=("$1") ;; *) args+=("$PWD/$1") ;; esac
    fi
    WEB_SMOKE_IN_WORKTREE=1 WEB_SMOKE_TREE="$tree" WEB_SMOKE_ASKED_FROM="$PWD" exec "$here/scripts/web-smoke.sh" ${args[@]+"${args[@]}"}
  fi
fi
OUT="${1:-target/web-smoke.png}"
if [ "$FULL" = 1 ]; then
  # The quick profile, always (the coordinator, 2027-01-02): the published profile is built and validated by
  # build-game.sh in the publishing workflow. WEB_PUBLISHED=1 builds and tests the published one (843 s cold, 538 incremental).
  if [ "${WEB_PUBLISHED:-0}" = 1 ]; then
    quick=""
    PROFILE_SAID="the published profile"
  else
    quick=" quick"
    PROFILE_SAID="the QUICK profile (WEB_PUBLISHED=1 for the published one)"
  fi
  FORM="FULL: every step drawn${WEB_UNDRAWN:+ except $WEB_UNDRAWN (WEB_UNDRAWN)}; the page built in $PROFILE_SAID"
else
  quick=" quick"
  FORM="QUICK: a quick build, and drawing skipped in the replay, front menu, room, menu and diagnosis steps; run --full before main"
  # No picture of an older run to be taken for this one's.
  rm -f "${OUT%.png}"-front-*.png "${OUT%.png}"-room-*.png "${OUT%.png}"-menu-*.png "${OUT%.png}-diag.png"
  export WEB_DRAW=0
fi
# A port nobody is using, unless one was asked for: two checkouts may have a
# server each.
PORT="${PORT:-$(python3 -c 'import socket; s = socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')}"

# **Steps side by side** (2027-01-02). Measured on four cores with no graphics card
# (docs/context/code-health.md): a drawn page takes about 85 s to its first picture
# alone and 89 to 91 s with three beside it, because it waits on the software
# renderer rather than on the processors. So the steps that do not depend on one
# another run in lanes: the front menu; the menu's two tabs and the diagnosis; and
# the plain page, the replay with its judge, the painted look and the room.
# WEB_LANES=1 is the old one-at-a-time order. The default is what the memory
# allows (a browser holds 3 to 5.6 GB): one lane for each 5 GB, at most three.
memory_gb=$(awk '/^MemTotal:/ { print int($2 / 1048576) }' /proc/meminfo 2>/dev/null || echo 0)
LANES="${WEB_LANES:-$(( memory_gb / 5 > 3 ? 3 : (memory_gb / 5 < 1 ? 1 : memory_gb / 5) ))}"

built_from() { cat target/web-from.txt 2>/dev/null || echo "an unknown commit"; }

# The browsers this user has running. Each step starts one and closes it; one
# left alive by a step that stalled or was killed holds three or four gigabytes
# and is beside the next step's, which is how a run on a 15 GB machine is
# killed for memory (2026-12-28).
chromes() { pgrep -u "$(id -u)" -f chrome-headless-shell | tr '\n' ' ' || true; }

# A step does not start beside another browser, and what it leaves behind it
# does not outlive it.
step() {
  local name="$1" from=$SECONDS before after pid code=0
  shift
  # Side by side (LANES above 1) the browsers beside it are other lanes', so it
  # cannot tell whose is whose: the whole run is checked before it starts and
  # swept after it ends.
  if [ "$LANES" = 1 ]; then
    before=$(chromes)
    if [ -n "$before" ]; then
      echo "web-smoke: FAIL: a browser from before is still alive (pid $before); stop it (kill $before) and run again" >&2
      return 1
    fi
  fi
  echo "web-smoke: $name"
  "$@" || code=$?
  if [ "$LANES" = 1 ]; then
    after=$(chromes)
    for pid in $after; do
      echo "web-smoke: $name left a browser alive (pid $pid, $(ps -o rss= -p "$pid" | tr -d ' ') kB); closing it"
      kill "$pid" 2>/dev/null || true
    done
  fi
  [ "$code" = 0 ] || return "$code"
  echo "web-smoke: $name ok, $((SECONDS - from)) s"
}

SERVER=
finish() {
  status=$?
  [ -z "$SERVER" ] || kill "$SERVER" 2>/dev/null || true
  now="$(./crates/web/build-game.sh --from)$quick"
  if [ "$(built_from)" != "$now" ]; then
    echo "web-smoke: FAIL: the page is not of the source as it stands, $now" >&2
    [ "$(built_from)" = "an unknown commit" ] ||
      echo "web-smoke: something changed this checkout while the test ran; ./scripts/web-smoke.sh --at HEAD tests a commit in a worktree of its own, which nothing can change" >&2
    [ "$status" != 0 ] || status=1
  fi
  echo "PAGE BUILT FROM $(built_from)"
  tested=$(git rev-parse HEAD 2>/dev/null || echo unknown)
  echo "TESTED $tested$(git diff --quiet HEAD 2>/dev/null || echo ' plus uncommitted changes (not a commit)')"
  if [ -n "${WEB_SMOKE_ASKED_FROM:-}" ]; then
    ahead=$(git -C "$WEB_SMOKE_ASKED_FROM" rev-list --count "$tested..HEAD" 2>/dev/null || echo '?')
    echo "THE CHECKOUT THAT ASKED is $ahead commits past it (information: this result is of $tested only)"
  fi
  echo "LOAD while it ran: $(cut -d' ' -f1-3 /proc/loadavg 2>/dev/null) on $(nproc) cores$([ -z "${WEB_PATIENCE:-}" ] || echo '; MACHINE WAS BUSY, so a failure is not a result')"
  echo "FORM $FORM"
  echo "web-smoke: exit $status"
  exit "$status"
}
trap finish EXIT

# **A result under load is not a result.** The page test passes on an idle machine: beside a test run on all four cores
# it failed in two steps on 2027-01-02 (the front menu's 18 minute limit, two tabs that never met). So the load is
# read before the build (the build itself would raise it), the patience limits are stretched when it is high, and the last lines say so.
cores=$(nproc)
echo "web-smoke: this machine: $(python3 scripts/calibrate.py 2>/dev/null || echo unknown) (the times in docs/context/operations/check-times.md were measured at calibration 1.0 s)"
load_at_start=$(awk '{ print int($1 + 0.5) }' /proc/loadavg 2>/dev/null || echo 0)
if [ "$load_at_start" -ge $((cores / 2)) ]; then
  export WEB_PATIENCE=2
  echo "web-smoke: MACHINE BUSY: load $load_at_start on $cores cores before the steps; limits doubled (WEB_PATIENCE=2). A failure now is not a result: run again when idle"
fi
if [ ! -f target/web/game_bg.wasm ] || [ "${WEB_REBUILD:-0}" = 1 ] || [ "$(built_from)" != "$(./crates/web/build-game.sh --from)$quick" ]; then
  echo "web-smoke: building the page: the one here is from $(built_from)"
  step "the page built" ./crates/web/build-game.sh ${quick:+--quick}
fi
# And the module says so itself: the commit is baked into it.
if ! grep -aq "$(built_from | cut -c1-7)" target/web/game_bg.wasm; then
  echo "web-smoke: FAIL: the module does not carry the commit it is said to be of" >&2
  exit 1
fi

python3 -m http.server --directory target/web "$PORT" >/dev/null 2>&1 &
SERVER=$!
sleep 1

# WEB_UNDRAWN=menu,diag,room,replay,front,plain,painted runs the steps named with
# their draw calls skipped (crates/web/drawing.mjs), as the quick form does for
# most. Nothing is undrawn unless asked. Measured 2027-01-02: the two tabs by the
# menu take 1,306 s drawn and 274 to 303 s not, and are the longest lane.
as() { # as <key> <step arguments...>
  local key=$1
  shift
  if [[ ",${WEB_UNDRAWN:-}," == *",$key,"* ]]; then WEB_DRAW=0 step "$@"; else step "$@"; fi
}

judge() { cargo run --locked -q -p hunt --bin replay -- "${OUT%.png}.replay" | head -4; }
BASE="http://127.0.0.1:$PORT/"
ASKED="$BASE${WEB_QUERY:+?$WEB_QUERY}"

# The steps, in three groups that a lane takes whole. Each stops at its first
# failure.
group_rest() {
  as plain "the plain page" node crates/web/smoke.mjs "$ASKED" "$OUT" || return
  # The page saves a replay with Y, and this build reproduces it bit for bit:
  # the file leaves the browser and goes through the harness that judges fights
  # (`docs/design/replays.md`). The judge exits non-zero if the replay does not
  # reproduce, which fails the smoke.
  as replay "a replay saved" node crates/web/replay-smoke.mjs "$ASKED" "${OUT%.png}" || return
  step "the replay judged" judge || return
  # A painted look compiles shaders of its own, and one that the browser refuses
  # takes the page down (2026-12-24, `wash.wgsl`): one of them is loaded too.
  as painted "a painted look" node crates/web/smoke.mjs "${BASE}?look=brushed" "${OUT%.png}-painted.png" || return
  [ "${WEB_ROOM:-1}" = 0 ] || as room "two tabs in a room" node crates/web/room-smoke.mjs "$ASKED" "${OUT%.png}-room"
}
group_front() {
  as front "the front menu" node crates/web/front-smoke.mjs "$BASE" "${OUT%.png}-front"
}
group_menu() {
  [ "${WEB_ROOM:-1}" != 0 ] || return 0
  as menu "two tabs by the menu" node crates/web/menu-smoke.mjs "$ASKED" "${OUT%.png}-menu" || return
  as diag "a room that cannot form" node crates/web/diag-smoke.mjs "$ASKED" "${OUT%.png}-diag"
}

started=$SECONDS
case "$LANES" in
  1)
    # The old order, one browser at a time, its output as it happens.
    as plain "the plain page" node crates/web/smoke.mjs "$ASKED" "$OUT"
    as replay "a replay saved" node crates/web/replay-smoke.mjs "$ASKED" "${OUT%.png}"
    step "the replay judged" judge
    group_front
    as painted "a painted look" node crates/web/smoke.mjs "${BASE}?look=brushed" "${OUT%.png}-painted.png"
    if [ "${WEB_ROOM:-1}" != 0 ]; then
      as room "two tabs in a room" node crates/web/room-smoke.mjs "$ASKED" "${OUT%.png}-room"
      group_menu
    fi
    ;;
  *)
    mapfile -t stale < <(chromes | tr ' ' '\n' | grep .)
    if [ ${#stale[@]} -gt 0 ]; then
      echo "web-smoke: FAIL: a browser from before is still alive (pid ${stale[*]}); stop it and run again" >&2
      exit 1
    fi
    echo "web-smoke: $LANES lanes side by side (WEB_LANES=1 for one at a time); each lane's log is printed when it ends"
    lane_of() { # lane_of <name> <groups...>
      local name=$1 g
      shift
      for g in "$@"; do "group_$g" || return; done
    }
    names=() pids=()
    if [ "$LANES" = 2 ]; then
      lanes=("front" "rest menu")
    else
      lanes=("front" "menu" "rest")
    fi
    i=0
    for l in "${lanes[@]}"; do
      i=$((i + 1))
      ( lane_of "lane $i" $l ) >"target/web-smoke-lane-$i.log" 2>&1 &
      pids+=($!)
    done
    lane_failed=0
    i=0
    for pid in "${pids[@]}"; do
      i=$((i + 1))
      code=0
      wait "$pid" || code=$?
      echo "web-smoke: ---- lane $i (${lanes[$((i - 1))]}), exit $code ----"
      cat "target/web-smoke-lane-$i.log"
      [ "$code" = 0 ] || lane_failed=1
    done
    for pid in $(chromes); do
      echo "web-smoke: a browser was left alive (pid $pid, $(ps -o rss= -p "$pid" | tr -d ' ') kB); closing it"
      kill "$pid" 2>/dev/null || true
    done
    echo "web-smoke: $LANES lanes: the steps took $((SECONDS - started)) s by the clock"
    [ "$lane_failed" = 0 ] || exit 1
    ;;
esac
