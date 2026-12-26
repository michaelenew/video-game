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
# A missed frame budget is reported on its own line and fails nothing, as in
# versus-check (docs/world/decisions/0004_an_honest_timing_gate.md); rerun
# `./scripts/test-all.py --timed` with nothing else running to judge it.
set -uo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
start=$SECONDS
fails=()

step() { # step <name> <log> <command...>
  local name="$1" log="$2" from=$SECONDS
  shift 2
  if "$@" >"$log" 2>&1; then
    echo "gate: $name ok, $((SECONDS - from)) s"
  else
    echo "gate: $name FAILED, $((SECONDS - from)) s: $log"
    grep -E "^(error|warning: unused)|FAILED|panicked|failed:" "$log" | head -20
    return 1
  fi
}

side() {
  local bad=0
  step lint target/gate-lint.log ./scripts/cargo.sh clippy --workspace --all-targets || bad=1
  step "browser check" target/gate-wasm.log \
    ./scripts/cargo.sh check -p game --target wasm32-unknown-unknown || bad=1
  return $bad
}

step format target/gate-fmt.log cargo fmt --all --check || fails+=(format)
step "one build" target/gate-one.log ./scripts/one-build.sh || fails+=("one build")
side &
beside=$!
# A test program the same to the byte as one that passed on this machine is not
# run again (scripts/test-all.py, --changed). GATE_ALL=1 runs every one.
unchanged=(--changed)
[ "${GATE_ALL:-0}" = 1 ] && unchanged=()
step tests target/gate-tests.log ./scripts/test-all.py --not-timed ${unchanged[@]+"${unchanged[@]}"} || fails+=(tests)
tail -n 16 target/gate-tests.log | grep -E "^ |^slowest|^test-all"
wait "$beside" || fails+=("lint or browser check")
if step "frame budgets" target/gate-timing.log ./scripts/test-all.py --timed --workspace; then
  echo "TIMING: OK"
else
  echo "TIMING: MISS (reported, not a failure)"
fi

grep -h "BUILD ALERT" target/gate-*.log
if [ ${#fails[@]} -eq 0 ]; then
  echo "gate: PASS in $((SECONDS - start)) s at $(git rev-parse --short HEAD)$(git diff --quiet HEAD || echo ' with uncommitted changes')"
else
  echo "gate: FAIL (${fails[*]}) in $((SECONDS - start)) s"
  exit 1
fi
