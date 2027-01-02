#!/usr/bin/env bash
# gate: everything a change passes before it is offered or merged, once each.
#
#   ./scripts/gate.sh
#
# Format; every test in the workspace (scripts/test-all.py: the versus pins of
# scripts/versus-check.sh are among them, so they are not run a second time);
# lint; the browser build's type-check; and the frame budgets, last and alone,
# because they read a clock. Each step's own time is printed, and the last
# line is PASS or FAIL.
#
# Lint and the browser check run beside the tests: they are mostly one core
# compiling, and the tests fill what is left. They keep separate build
# directories, so no step waits for another's lock.
#
# A compiler or clippy warning in our own crates fails the step that prints it:
# the lint, the browser check and the build of the tests. It is asked of cargo
# (`build.warnings`, cargo 1.97 and later; an older one says nothing) rather than
# with RUSTFLAGS or `-D warnings`, which would change what is built and compile
# it all again beside every plain `cargo` command.
#
# One gate at a time on a machine: a second waits for the first. The tests give
# way to anything else that wants a core, and only building waits for a turn
# (scripts/cargo.sh), so a short test need not wait for a gate to end. The
# budgets keep the turn while they run: nothing is built beside them.
#
# The testers' tool, `play`, is two fifths of all test time and the line's
# integrator runs it again on every merge, so a gate leaves its tests out
# unless this change touches what it is made of: crates/play, eye, tend, hunt, regions or sound (against the line it was
# last merged with), or GATE_PLAY=1. Lint still covers it. A change to the world
# that breaks `play` is found at the integrator's: `./scripts/test-all.py -p play`
# is the one command for that (2026-12-27; docs/world/ops/first-measure.md).
#
# A missed frame budget is reported on its own line and fails nothing, as in
# versus-check (docs/world/decisions/0004_an_honest_timing_gate.md); rerun
# `./scripts/test-all.py --timed` with nothing else running to judge it.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ "${1:-}" = --state ]; then
  n=$(dirname "$(cd "$(git rev-parse --git-common-dir)" && pwd -P)")/target/gate-running.txt
  if [ ! -f "$n" ]; then echo "gate: none running, none left behind"; exit 0; fi
  if kill -0 "$(cut -d' ' -f1 "$n")" 2>/dev/null; then echo "gate: running: $(cut -d' ' -f2- "$n")"; else echo "gate: KILLED before it ended (the machine restarted, or it was stopped): $(cut -d' ' -f2- "$n")"; fi
  exit 0
fi
mkdir -p target
main=$(dirname "$(cd "$(git rev-parse --git-common-dir)" && pwd -P)")
mkdir -p "$main/target"
export CARGO_BUILD_WARNINGS=deny
if command -v flock >/dev/null; then
  exec 8>>"$main/target/.gating"
  if ! flock -n 8; then
    echo "gate: another gate is running on this machine; waiting for it"
    flock 8
    echo "gate: waited $SECONDS s"
  fi
fi
start=$SECONDS
# A gate that is killed (a machine restarted under the gate's build twice on 2027-01-02, and nobody knew for
# up to two hours) leaves this note behind, and `./scripts/gate.sh --state` says so. It names a due time.
note="$main/target/gate-running.txt"
last=$(awk '{ print $1 }' "$main/target/gate-last-seconds.txt" 2>/dev/null || echo 2400)
printf '%s %s started %s, due by %s\n' "$$" "$(git rev-parse --short HEAD)" "$(date -u +%H:%M:%SZ)" "$(date -u -d "+$((last * 3 / 2)) seconds" +%H:%M:%SZ 2>/dev/null)" >"$note"
echo "gate: $(cut -d' ' -f3- "$note") (the last gate took $last s)"
echo "gate: this machine: $(python3 scripts/calibrate.py 2>/dev/null || echo unknown) (the times in docs/context/operations/check-times.md were measured at calibration 1.0 s)"
fails=()
workspace=(--workspace)
play_depends=(crates/play crates/eye crates/tend crates/hunt crates/regions crates/sound) # what `play` is built from
line=origin/claude/world-engagement-plan-x5amk6
if [ "${GATE_PLAY:-0}" != 1 ] && base=$(git merge-base HEAD "$line" 2>/dev/null) &&
  [ -z "$(git diff --name-only "$base" -- "${play_depends[@]}"; git status --porcelain -- "${play_depends[@]}")" ]; then
  workspace=(--workspace --exclude play)
  echo "gate: the tests of play are left out: nothing it is made of (play, eye, tend, hunt, regions, sound) changed since $(git rev-parse --short "$base") (GATE_PLAY=1 runs them)"
fi

step() { # step <name> <log> <command...>
  local name="$1" log="$2" from=$SECONDS
  shift 2
  # Keep diagnostics in the step log, with live progress even when the
  # caller redirects stdout. pipefail keeps failures from the first stage.
  if "$@" 8>&- 2>&1 | tee "$log" | while IFS= read -r line; do
    case "$line" in "test-all: progress "*) echo "gate: $line" ;; esac
  done; then
    echo "gate: $name ok, $((SECONDS - from)) s"
  else
    echo "gate: $name FAILED, $((SECONDS - from)) s: $log"
    grep -E "^(error|warning)|FAILED|panicked|failed:" "$log" | head -20
    return 1
  fi
}

side() {
  local bad=0
  export CARGO_NO_WAIT=1 # beside our own tests, whose build has the turn
  step lint target/gate-lint.log ./scripts/cargo.sh clippy --workspace --all-targets || bad=1
  step "browser check" target/gate-wasm.log \
    ./scripts/cargo.sh check -p game --target wasm32-unknown-unknown || bad=1
  return $bad
}

step format target/gate-fmt.log cargo fmt --all --check || fails+=(format)
step "context index" target/gate-context.log python3 scripts/check-context.py || fails+=("context index")
step "pinned versions" target/gate-pins.log python3 scripts/check-pins.py || fails+=("pinned versions")
step "one build" target/gate-one.log ./scripts/one-build.sh || fails+=("one build")
side &
beside=$!
# A test program the same to the byte as one that passed on this machine is not
# run again (scripts/test-all.py, --changed). GATE_ALL=1 runs every one.
# For development, check examples with clippy --all-targets but avoid
# linking them too. The full merge gate still builds release examples.
unchanged=(--changed --tests)
[ "${GATE_ALL:-0}" = 1 ] && unchanged=()
step tests target/gate-tests.log nice -n 10 ./scripts/test-all.py --not-timed "${workspace[@]}" ${unchanged[@]+"${unchanged[@]}"} || fails+=(tests)
tail -n 16 target/gate-tests.log | grep -E "^ |^slowest|^test-all"
wait "$beside" || fails+=("lint or browser check")
budgets() {
  if command -v flock >/dev/null; then
    CARGO_NO_WAIT=1 flock -o "$main/target/.building" ./scripts/test-all.py --timed "${workspace[@]}"
  else
    ./scripts/test-all.py --timed "${workspace[@]}"
  fi
}
if step "frame budgets" target/gate-timing.log budgets; then
  echo "TIMING: OK"
else
  echo "TIMING: MISS (reported, not a failure)"
fi

rm -f "$note"
echo "$((SECONDS - start)) $(date -u +%Y-%m-%dT%H:%M:%SZ) $(git rev-parse --short HEAD)" >"$main/target/gate-last-seconds.txt"
grep -h "BUILD ALERT" target/gate-*.log
if [ ${#fails[@]} -eq 0 ]; then
  echo "gate: PASS in $((SECONDS - start)) s at $(git rev-parse --short HEAD)$(git diff --quiet HEAD || echo ' with uncommitted changes')"
else
  echo "gate: FAIL (${fails[*]}) in $((SECONDS - start)) s"
  exit 1
fi
