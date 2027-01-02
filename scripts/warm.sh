#!/usr/bin/env bash
# warm: compile, once and in the background, every outside library a gate, a
# picture or the play tool needs, and leave it in the main checkout, where every
# worktree takes them from (scripts/seed-target.sh).
#
#   ./scripts/warm.sh           # builds what is missing; seconds when nothing is
#   ./scripts/warm.sh --wait    # waits for one already running, then the same
#   ./scripts/warm.sh --state   # says which, and builds nothing
#
# .claude/hooks/session-start.sh starts it as a cloud session opens. A new
# container has compiled nothing: this is the 20 to 30 minutes it costs once,
# spent before anybody is waiting. Until it says `warm`, work on `-p sim`, which
# has no libraries; anything else started beside it compiles them twice.
#
# **Libraries of two builds that do not fit** ("can't find crate for `bevy`",
# with the file there) are thrown away and compiled again, once. A build gone
# that way never mends itself: cargo goes by names and dates. How they came to
# be mixed, and no longer are: scripts/seed-target.sh.
#
# **It builds what the checkout it is run from asks for.** It is done when the
# main checkout's target/.warm lists the hash of what those libraries are made
# from: Cargo.lock, the Cargo.toml files and the compiler. Until 2026-12-24 it
# asked the main checkout alone, which stays at whatever commit a container
# opened on: a line that had changed a library was cold and `--state` said
# `warm`. After merging one, run it again, in the worktree.
set -uo pipefail
cd "$(dirname "$0")/.."
if common=$(git rev-parse --git-common-dir 2>/dev/null); then
  main=$(dirname "$(cd "$common" && pwd -P)")
else
  main=$PWD
fi
mkdir -p "$main/target" target
note=$main/target
now=$({ cat Cargo.lock Cargo.toml crates/*/Cargo.toml; rustc -vV; } 2>/dev/null | git hash-object --stdin)
running() { [ -f "$note/.warming" ] && kill -0 "$(cat "$note/.warming")" 2>/dev/null; }
warm() { grep -qxF "$now" "$note/.warm" 2>/dev/null; }

case "${1:-}" in
  --state)
    if running; then
      echo "warming since $(date -r "$note/.warming" +%H:%M), step: $(tail -n 1 "$note/warm.log")"
    elif warm; then
      echo "warm"
    else
      echo "cold: run ./scripts/warm.sh"
    fi
    exit 0
    ;;
  --wait) while running; do sleep 5; done ;;
esac
if running; then
  echo "warm: already running ($(tail -n 1 "$note/warm.log")); --wait waits for it"
  exit 0
fi
echo $$ >"$note/.warming"
trap 'rm -f "$note/.warming"' EXIT

ok=1
# Where a cargo command keeps its libraries.
kept() {
  case " $* " in
    # The shipped page's go too: nothing here compiles them, so nothing here
    # would find them wrong, and every worktree takes them from here.
    *" --target "*) echo target/{debug,wasm-release,wasm32-unknown-unknown/{debug,wasm-release}}/build ;;
    *" --release "*) echo target/release/build ;;
    *) echo target/debug/build ;;
  esac
}
# `std` and `core` missing is a toolchain without the target, not this.
misfit() {
  grep -E "^error\[E04(60|63)\]" "$note/warm-step.log" | grep -qvE '`(std|core)`'
}
step() { # step <what it is for> <cargo arguments...>
  echo "warm: $1" | tee -a "$note/warm.log"
  shift
  ./scripts/cargo.sh "$@" >"$note/warm-step.log" 2>&1 && return
  if misfit; then
    echo "warm: libraries that do not fit each other; compiling them again" | tee -a "$note/warm.log"
    # shellcheck disable=SC2046
    rm -rf $(kept "$@")
    ./scripts/cargo.sh "$@" >"$note/warm-step.log" 2>&1 && return
  fi
  ok=0
  echo "warm: FAILED: cargo $*" | tee -a "$note/warm.log"
  grep -E "^error" "$note/warm-step.log" | head -5
}
: >"$note/warm.log"
# WARM_LIBS=<directory of archives> (scripts/libs-pack.sh pack): the compiled third-party libraries come from there when an
# archive has this checkout's key, and are compiled when none does (2027-01-02, off unless asked; nothing is published yet).
# Unasked, it is fetched from the repository's `build-cache` release (scripts/libs-publish.py fetch), and the compile is the
# fallback whenever that fails or the key does not match: a miss says why, in capitals, and costs the compile it always did.
# WARM_LIBS_FETCH=0 turns the fetch off.
if [ -z "${WARM_LIBS:-}" ] && [ "${WARM_LIBS_FETCH:-1}" = 1 ] && command -v gh >/dev/null && command -v zstd >/dev/null; then
  WARM_LIBS="$main/target/libs-cache"
  echo "warm: fetching compiled libraries (the build-cache release), compiling any it lacks" | tee -a "$note/warm.log"
  python3 scripts/libs-publish.py fetch "$WARM_LIBS" 2>&1 | tee -a "$note/warm.log" || true
fi
if [ -n "${WARM_LIBS:-}" ]; then
  echo "warm: unpacking compiled libraries from $WARM_LIBS" | tee -a "$note/warm.log"
  ./scripts/libs-pack.sh unpack "$WARM_LIBS" "$main/target" 2>&1 | tee -a "$note/warm.log" || true
fi
# The play tool first, every time: a blind tester's first call waits on it.
step "the play tool" build --release -p play
if ! warm; then
  step "the tests" test --release --workspace --no-run
  step "the game" build --release -p game --bin game
  step "lint" clippy --workspace --all-targets
  step "the browser check" check -p game --target wasm32-unknown-unknown
  [ "$ok" = 1 ] && echo "$now" >>"$note/.warm"
fi
if warm; then echo "warm: done" | tee -a "$note/warm.log"; else exit 1; fi
