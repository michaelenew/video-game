#!/usr/bin/env bash
# seed-target: give a git worktree the main checkout's compiled dependencies
# (Bevy and all), so its first build compiles only this repository's crates.
#
#   ./scripts/seed-target.sh          # before a build: main's to this worktree
#   ./scripts/seed-target.sh --give   # after one: this worktree's to main
#   ./scripts/seed-target.sh --to D   # this checkout's to D/target, release only
#                                     # (scripts/game-bin.sh: the picture builds)
#
# scripts/cargo.sh runs both for you. `--give` is what makes a cold build
# happen once: whoever pays for it leaves it in the main checkout, and the next
# worktree takes it from there (2026-12-22: seven first gates, each cold, as
# the main checkout only ever built `play`).
#
# What it copies: the `build/<package>/<hash>/` units, of every profile and of
# the browser's target, of packages Cargo.lock takes from a registry, and only
# those missing on the other side.
#
# Never our own crates. Cargo names a workspace member's unit by its path
# relative to the workspace and judges it fresh by file mtime, so another
# checkout's `sim` can pass for this one's while the source differs. That is
# also why the target directory is seeded and never shared.
#
# Compiled libraries are hard links (some 4 GB for no disk), which is safe as
# rustc replaces them rather than writing into them. Fingerprints, dep-info
# and everything a build script wrote are real copies: cargo and build scripts
# rewrite those in place. On a Mac every file is a copy-on-write clone
# (not hard links), and a BSD cp takes a process a unit.
#
# A unit arrives whole, by a rename, and never over one that is there, so
# either checkout may be building meanwhile.
#
# **Every library carries one date, in every checkout.** Cargo rebuilds what is older than something it depends on, and units
# from two checkouts' builds are of any age; the unit's name is already a hash
# of what is in it. The date is after any the registry gives a source file and
# before any build. A file is shared between checkouts, its date too, so a
# checkout that has not dated its own records yet does it before it builds
# anything (`target/.dated` says it has), and again whenever it has compiled a
# library itself (2026-12-22: one that had not was cold again, 21 minutes).
#
# Quiet and quick when there is nothing to do; does nothing in the main
# checkout, outside git, or with CARGO_TARGET_DIR set.
set -uo pipefail

aside=""
[ "${1:-}" = --to ] && aside=${2:?where to}
[ -n "$aside" ] || [ -z "${CARGO_TARGET_DIR:-}" ] || exit 0
here=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0
gitdir=$(cd "$(git rev-parse --git-dir)" && pwd -P) || exit 0
common=$(cd "$(git rev-parse --git-common-dir)" && pwd -P) || exit 0
[ -n "$aside" ] || [ "$gitdir" != "$common" ] || exit 0
main=$(dirname "$common")
[ -f "$here/Cargo.lock" ] || exit 0
giver=$main taker=$here
[ "${1:-}" = --give ] && giver=$here taker=$main
if [ -n "$aside" ]; then
  giver=$here taker=$aside
  mkdir -p "$taker/target"
fi
[ -d "$giver/target" ] || exit 0

# Registry packages: every name Cargo.lock gives a `source`, less every name
# either checkout builds from a path.
locks=("$here/Cargo.lock")
[ -f "$main/Cargo.lock" ] && locks+=("$main/Cargo.lock")
names=" $(awk '
  function flush() { if (name != "") { if (sourced) reg[name] = 1; else path[name] = 1 }
                     name = ""; sourced = 0 }
  FNR == 1 || /^\[/ { flush() }
  /^name = /   { name = $3; gsub(/"/, "", name) }
  /^source = / { sourced = 1 }
  END { flush(); for (n in reg) if (!(n in path)) printf "%s ", n }
' "${locks[@]}") "

# Every registry library that is on both sides and not the same, and all that
# rests on one: "* " (everything) if there is no telling.
at_odds() {
  python3 - "$giver/target" "$taker/target" "$1" "${profiles[@]}" <<'PY' || printf '*'
import filecmp, os, re, sys

giver, taker, names, profiles = sys.argv[1], sys.argv[2], sys.argv[3].split(), sys.argv[4:]
lib = (".rmeta", ".so", ".dylib", ".dll")


def differ(a, b):
    try:
        x, y = os.stat(a), os.stat(b)
    except OSError:
        return False
    if (x.st_dev, x.st_ino) == (y.st_dev, y.st_ino):
        return False
    return x.st_size != y.st_size or not filecmp.cmp(a, b, shallow=False)


def held(path):
    return set(os.listdir(path)) if os.path.isdir(path) else set()


odd = set()
for profile in profiles:
    a, b = (os.path.join(t, profile, "build") for t in (giver, taker))
    for name in names:
        for unit in held(f"{a}/{name}") & held(f"{b}/{name}"):
            out = f"{name}/{unit}/out"
            if any(f.endswith(lib) and differ(f"{a}/{out}/{f}", f"{b}/{out}/{f}") for f in held(f"{a}/{out}")):
                odd.add(name)

rests_on = {}
for block in open("Cargo.lock").read().split("[[package]]")[1:]:
    name = re.search(r'^name = "(.+?)"', block, re.M)[1]
    listed = re.search(r"^dependencies = \[(.*?)^\]", block, re.M | re.S)
    for dep in re.findall(r'"([^" ]+)', listed[1]) if listed else ():
        rests_on.setdefault(dep, set()).add(name)
todo = list(odd)
while todo:
    for name in rests_on.get(todo.pop(), ()):
        if name not in odd:
            odd.add(name)
            todo.append(name)
print(" ".join(sorted(odd)))
PY
}

fits() { case "$odd" in *" $1 "* | " * ") return 1 ;; esac; }

gnu=0
cp --version >/dev/null 2>&1 && gnu=1
clone=()
[ "$(uname)" = Darwin ] && clone=(-c)
start=$SECONDS
seeded=0
odd=unasked
held_back=0
stage=""
trap '[ -z "$stage" ] || rm -rf "$stage"' EXIT

# Few processes, many files each: there are some 1,700 units.
wasm=wasm32-unknown-unknown
profiles=(release debug "$wasm/debug" wasm-release "$wasm/wasm-release" wasm-quick "$wasm/wasm-quick")
[ -z "$aside" ] || profiles=(release)
for profile in "${profiles[@]}"; do
  from="$giver/target/$profile/build"
  to="$taker/target/$profile/build"
  [ -d "$from" ] || continue
  pkgs=() libs=() runs=() # names with something missing; units, as name/hash
  for pkg in "$from"/*/; do
    pkg=${pkg%/}
    name=${pkg##*/}
    case "$names" in *" $name "*) ;; *) continue ;; esac
    new=0
    for unit in "$pkg"/*/; do
      unit=${unit%/}
      rel="$name/${unit##*/}"
      [ -e "$to/$rel" ] && continue
      # A unit with no fingerprint never finished building.
      set -- "$unit"/fingerprint/*.json
      [ -e "$1" ] || continue
      # A build script's run: its output files are copied, every one.
      if [ -d "$unit/run" ]; then runs+=("$rel"); else libs+=("$rel"); fi
      new=1
    done
    [ "$new" = 0 ] || pkgs+=("$name")
  done
  [ ${#pkgs[@]} -gt 0 ] || continue
  if [ "$odd" = unasked ]; then
    # Only now, as it is not free, and most calls have nothing to hand over.
    odd=" $(cd "$here" && at_odds "$names") "
  fi
  if [ "$odd" != "  " ]; then
    keep_pkgs=() keep_libs=() keep_runs=()
    for name in "${pkgs[@]}"; do fits "$name" && keep_pkgs+=("$name"); done
    for rel in ${libs[@]+"${libs[@]}"}; do fits "${rel%%/*}" && keep_libs+=("$rel"); done
    for rel in ${runs[@]+"${runs[@]}"}; do fits "${rel%%/*}" && keep_runs+=("$rel"); done
    held_back=$((held_back + ${#pkgs[@]} - ${#keep_pkgs[@]}))
    pkgs=(${keep_pkgs[@]+"${keep_pkgs[@]}"})
    libs=(${keep_libs[@]+"${keep_libs[@]}"})
    runs=(${keep_runs[@]+"${keep_runs[@]}"})
    [ ${#pkgs[@]} -gt 0 ] || continue
  fi
  mkdir -p "$to"
  [ -n "$stage" ] || stage=$(mktemp -d "$taker/target/.seed.XXXXXX") || exit 0

  s="$stage/$profile"
  mkdir -p "$s"
  if [ "$gnu" = 1 ]; then
    (
      cd "$from" || exit 1
      if [ ${#libs[@]} -gt 0 ]; then
        # Link everything (copy, across filesystems), then swap whatever may
        # be rewritten in place for a copy of its own.
        cp -al --parents "${libs[@]}" "$s/" 2>/dev/null ||
          cp -a --parents "${libs[@]}" "$s/" || exit 1
        find "${libs[@]}" -type f ! -name '*.rlib' ! -name '*.rmeta' ! -name '*.so' \
          \( ! -perm -u+x -o -name '*.d' \) -print0 |
          xargs -0 -r cp -p --remove-destination --parents -t "$s" || exit 1
      fi
      [ ${#runs[@]} -eq 0 ] || cp -a --parents "${runs[@]}" "$s/"
    ) || continue
  else
    for name in "${pkgs[@]}"; do
      mkdir -p "$s/$name"
      for rel in ${libs[@]+"${libs[@]}"} ${runs[@]+"${runs[@]}"}; do
        case "$rel" in "$name"/*) cp ${clone[@]+"${clone[@]}"} -Rp "$from/$rel" "$s/$rel" || rm -rf "$s/$rel" ;; esac
      done
    done
  fi
  # Into place, a whole unit at a time.
  for name in "${pkgs[@]}"; do
    units=()
    for unit in "$s/$name"/*/; do
      unit=${unit%/}
      [ -d "$unit" ] && [ ! -e "$to/$name/${unit##*/}" ] && units+=("$unit")
    done
    [ ${#units[@]} -gt 0 ] || continue
    mkdir -p "$to/$name"
    mv "${units[@]}" "$to/$name/" && seeded=$((seeded + ${#units[@]}))
  done
done

# Date the libraries of one checkout alike.
date_all() {
  local tree="$1" profile dir pkg mark="$1/target/.dated"
  touch -t 202601010000 "$mark.new"
  for profile in "${profiles[@]}"; do
    dir="$tree/target/$profile/build"
    [ -d "$dir" ] || continue
    for pkg in "$dir"/*/; do
      pkg=${pkg%/}
      case "$names" in *" ${pkg##*/} "*) printf '%s\0' "$pkg" ;; esac
    done
  done | xargs -0 sh -c '[ $# = 0 ] || find "$@" -type f -newer "$0" -print0' "$mark.new" |
    xargs -0 sh -c '[ $# = 0 ] || touch -r "$0" "$@"' "$mark.new" 2>/dev/null
  mv -f "$mark.new" "$mark"
}
for tree in "$giver" "$taker"; do
  [ -d "$tree/target" ] || continue
  if [ "$seeded" -gt 0 ] || [ "${1:-}" = --give ] || [ ! -e "$tree/target/.dated" ]; then
    date_all "$tree"
  fi
done

if [ "$seeded" -gt 0 ]; then
  echo "seed-target: $seeded dependency units from $giver/target in $((SECONDS - start))s" >&2
fi
[ "$held_back" = 0 ] ||
  echo "seed-target: $held_back packages not handed over: they rest on ones the two checkouts built apart" >&2
exit 0
