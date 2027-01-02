#!/usr/bin/env bash
# cargo.sh: cargo, used exactly as cargo, that starts warm and keeps time.
#
#   ./scripts/cargo.sh test -p sim --release
#   ./scripts/cargo.sh --report          # today's builds, for a TIME line
#
# In a worktree it seeds the dependencies first (scripts/seed-target.sh). Each
# command is a line in the main checkout's target/build-times.log:
#   time(UTC) seconds build|run cold|warm crates-compiled exit load checkout command
# cold: at least one registry dependency was compiled. warm: none was.
#
# `test`, `bench`, `nextest run` and `run` are timed in two halves, the build
# first and on its own, so a slow test is never reported as a slow build. A
# BUILD over 600 s (BUILD_ALERT_SECONDS) ends with a BUILD ALERT line on
# stderr: send it to whoever asked for the work.
#
# **It takes its turn by itself** (2026-12-26): one build at a time over every
# checkout on the machine, on the main one's target/.building, held for the
# build and let go before a test or program runs. Put no lock of your own in
# front of it. CARGO_NO_WAIT=1 takes no turn (scripts/gate.sh, for what it runs
# beside its own tests). Where there is no `flock`, a Mac, nobody waits.
#
# Arguments, exit status, stdout and stderr are cargo's own.
# BUILD_TIMES_LOG names another log file (for trying this script out).
set -uo pipefail
here=$(cd "$(dirname "$0")/.." && pwd)
CARGO_BIN="${CARGO:-cargo}"
root=$(git rev-parse --show-toplevel 2>/dev/null) || root=$here
if common=$(git rev-parse --git-common-dir 2>/dev/null); then
  main=$(dirname "$(cd "$common" && pwd -P)")
else
  main=$root
fi
log="${BUILD_TIMES_LOG:-$main/target/build-times.log}"
tag=$(basename "$root")

if [ "${1:-}" = --report ]; then
  [ -f "$log" ] || { echo "no builds logged yet ($log)"; exit 0; }
  today=$(date -u +%Y-%m-%d)
  awk -F '\t' -v day="$today" -v tag="$tag" '
    index($1, day) == 1 {
      if ($3 == "build") { n++; all += $2; if ($4 == "cold") cold++; if ($8 == tag) { m++; mine += $2 } }
      else running += $2
    }
    END {
      printf "today (%s UTC): this checkout (%s) built %d times, %.1f min; all checkouts %d builds (%d cold), %.1f min building, %.1f min running\n",
        day, tag, m, mine / 60, n, cold, all / 60, running / 60
    }' "$log"
  echo "slowest builds today (seconds, cold/warm, checkout, command):"
  awk -F '\t' -v day="$today" 'index($1, day) == 1 && $3 == "build"' "$log" |
    sort -t "$(printf '\t')" -k2,2nr | head -5 |
    awk -F '\t' '{ printf "  %s  %s  %s  %s\n", $2, $4, $8, $9 }'
  exit 0
fi

# The subcommand, past any global options.
sub=""
global=()
rest=("$@")
i=0
while [ $i -lt ${#rest[@]} ]; do
  a=${rest[$i]}
  case "$a" in
    --color | --config | -Z | -C) global+=("$a" "${rest[$((i + 1))]:-}"); i=$((i + 2)) ;;
    +* | -*) global+=("$a"); i=$((i + 1)) ;;
    *) sub=$a; i=$((i + 1)); break ;;
  esac
done
after=()
while [ $i -lt ${#rest[@]} ]; do after+=("${rest[$i]}"); i=$((i + 1)); done

# **Always `--locked`** (2027-01-02, the owner: versions "pinned and seldom updated"): a cargo that may rewrite Cargo.lock
# changes what is compiled, and with it the library cache's key, without anybody having decided to. Measured: `cargo metadata`
# with an out-of-sync manifest rewrote Cargo.lock. So the lock is refused, not mended, unless a command says `--locked` or
# `--frozen` or `--offline`-style itself; `CARGO_UPDATE_LOCK=1` lets a commit that means to move a version do it.
case "$sub" in
  build | b | check | c | clippy | test | t | run | r | bench | rustc | doc | d | nextest | fix | metadata | tree | fetch)
    case " $* " in
      *" --locked "* | *" --frozen "*) ;;
      *)
        if [ "${CARGO_UPDATE_LOCK:-0}" != 1 ]; then
          after=(--locked ${after[@]+"${after[@]}"})
          set -- ${global[@]+"${global[@]}"} "$sub" "${after[@]}"
          rest=("$@")
        fi
        ;;
    esac
    ;;
esac

# Where this command builds.
target="${CARGO_TARGET_DIR:-$root/target}"
before=() # the arguments of the subcommand, up to `--`
prev=""
for a in ${after[@]+"${after[@]}"}; do
  [ "$a" = -- ] && break
  [ "$prev" = --target-dir ] && target=$a
  case "$a" in --target-dir=*) target=${a#--target-dir=} ;; esac
  before+=("$a")
  prev=$a
done

# Another checkout's target: cargo would take its build of our crates for ours.
case "$target" in /*) full=$target ;; *) full="$PWD/$target" ;; esac
full=$(cd "$full" 2>/dev/null && pwd -P || printf '%s' "$full")
others=$(git -C "$root" worktree list --porcelain 2>/dev/null | sed -n 's/^worktree //p')
while IFS= read -r other; do
  [ -n "$other" ] && [ "$other" != "$root" ] || continue
  # The page test's worktree lives in the main checkout's target/, and its own target is its own.
  case "$root/" in "$other/target/"*) continue ;; esac
  case "$full/" in
    "$other/target/"*)
      echo "cargo.sh: WARNING: building into another checkout's target ($full)." >&2
      echo "cargo.sh: unset CARGO_TARGET_DIR; cargo will mistake its crates for yours." >&2
      ;;
  esac
done <<<"$others"

case "$sub" in
  build | b | check | c | clippy | test | t | run | r | bench | rustc | doc | d | nextest | fix)
    "$here/scripts/seed-target.sh" || true
    ;;
esac

mkdir -p "$(dirname "$log")"
marker=$(mktemp "${TMPDIR:-/tmp}/cargo-sh.XXXXXX")
trap 'rm -f "$marker"' EXIT
alert=""
paid=0
limit="${BUILD_ALERT_SECONDS:-600}"
command_line=$(printf 'cargo %s' "$*" | tr '\t\n' '  ')

changed() {
  local head stat dirs
  head=$(git -C "$root" rev-parse --short HEAD 2>/dev/null) || head="no git"
  stat=$(git -C "$root" diff --shortstat HEAD 2>/dev/null)
  dirs=$(git -C "$root" status --porcelain 2>/dev/null | awk '{ print $NF }' |
    cut -d/ -f1-2 | sort -u | head -4 | tr '\n' ' ')
  echo "HEAD $head,${stat:- nothing uncommitted}${dirs:+ (${dirs% })}"
}

# record build|run seconds status: one log line, and the alert if it is due.
record() {
  local kind=$1 secs=$2 status=$3 compiled count registry warmth load
  # Cargo writes invoked.timestamp for every unit it compiles.
  compiled=$(find "$target" -name invoked.timestamp -newer "$marker" 2>/dev/null |
    sed -n -e 's|.*/build/\([^/]*\)/[^/]*/fingerprint/invoked.timestamp$|\1|p' \
      -e 's|.*/\.fingerprint/\(.*\)-[0-9a-f]*/invoked.timestamp$|\1|p')
  count=0
  warmth=warm
  if [ -n "$compiled" ]; then
    count=$(printf '%s\n' "$compiled" | wc -l | tr -d ' ')
    registry=$(awk '
      /^name = /   { name = $3; gsub(/"/, "", name) }
      /^source = / { print name }' "$root/Cargo.lock" 2>/dev/null)
    if printf '%s\n' "$compiled" | grep -qxF -f <(printf '%s\n' "$registry" | grep .); then
      warmth=cold
      paid=1
    fi
  fi
  load=$(uptime | sed 's/.*load average[s]*: *//' | awk '{ print $1 }' | tr -d ,)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    "$secs" "$kind" "$warmth" "$count" "$status" "$load" "$tag" "$command_line" >>"$log"
  if [ "$kind" = build ] && [ "$secs" -gt "$limit" ]; then
    alert="BUILD ALERT: $command_line, $(awk -v s="$secs" 'BEGIN { printf "%.1f", s / 60 }') minutes, $(changed), $warmth ($count crates)"
  fi
}

# The turn to build. The descriptor is never handed to what is run: a server
# left behind by a command would hold everybody up (it did, 2026-12-26).
turn="$main/target/.building"
take_turn() {
  [ "${CARGO_NO_WAIT:-0}" = 0 ] && command -v flock >/dev/null || return 0
  mkdir -p "$main/target"
  exec 9>>"$turn" || return 0
  flock -n 9 && return
  local from
  from=$(date +%s)
  echo "cargo.sh: another build is running; waiting for its turn" >&2
  flock 9
  echo "cargo.sh: waited $(($(date +%s) - from)) s" >&2
}

# timed build|run command...
timed() {
  local kind=$1 start status
  shift
  [ "$kind" = run ] || take_turn
  touch "$marker"
  start=$(date +%s)
  "$@" 9>&-
  status=$?
  exec 9>&-
  record "$kind" $(($(date +%s) - start)) $status
  return $status
}

# The half of a test or run that only builds, when it can be told apart.
build_half=()
case "$sub" in
  test | t | bench)
    case " ${before[*]-} " in
      *" --no-run "*) ;;
      *" --doc "*) ;; # cargo cannot build doctests without running them
      *) build_half=("$sub" --no-run ${before[@]+"${before[@]}"}) ;;
    esac
    ;;
  nextest)
    if [ "${before[0]-}" = run ]; then
      case " ${before[*]} " in
        *" --no-run "*) ;;
        *) build_half=(nextest ${before[@]+"${before[@]}"} --no-run) ;;
      esac
    fi
    ;;
  run | r)
    # `cargo build` takes the flags and not the program's own arguments.
    build_half=(build)
    j=0
    while [ $j -lt ${#before[@]} ]; do
      a=${before[$j]}
      case "$a" in
        -p | --package | --bin | --example | -F | --features | --profile | --target | --target-dir | --manifest-path | -j | --jobs)
          build_half+=("$a" "${before[$((j + 1))]:-}")
          j=$((j + 2))
          ;;
        -*) build_half+=("$a"); j=$((j + 1)) ;;
        *) break ;;
      esac
    done
    ;;
esac

status=0
if [ ${#build_half[@]} -gt 0 ]; then
  timed build "$CARGO_BIN" ${global[@]+"${global[@]}"} "${build_half[@]}" || status=$?
  if [ $status -eq 0 ]; then
    timed run "$CARGO_BIN" "$@" || status=$?
  fi
else
  case "$sub" in
    build | b | check | c | clippy | rustc | doc | d | install | fix | test | t | bench) kind=build ;;
    *) kind=run ;;
  esac
  case " ${before[*]-} " in *" --doc "*) [ "$sub" = doc ] || kind=run ;; esac
  timed $kind "$CARGO_BIN" "$@" || status=$?
fi
# Somebody paid for a dependency: leave it where every other worktree looks.
[ "$paid" = 0 ] || "$here/scripts/seed-target.sh" --give || true
free=$(df -Pk "$root" 2>/dev/null | awk 'NR == 2 { print int($4 / 1048576) }')
[ "${free:-99}" -ge 8 ] ||
  echo "cargo.sh: only $free GB of disk left; ./scripts/clean-targets.sh says what can go" >&2
[ -z "$alert" ] || echo "$alert" >&2
exit $status
