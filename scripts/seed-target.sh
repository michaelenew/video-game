#!/usr/bin/env bash
# seed-target: give a git worktree the main checkout's compiled dependencies
# (Bevy and all), so its first build compiles only this repository's crates.
#
#   ./scripts/seed-target.sh        # scripts/cargo.sh runs it for you
#
# What it copies: `target/{release,debug}/build/<package>/<hash>/` units of
# packages Cargo.lock takes from a registry, and only those missing here.
#
# Never our own crates. Cargo names a workspace member's unit by its path
# relative to the workspace and judges it fresh by file mtime, so another
# checkout's `sim` can pass for this one's while the source differs. That is
# also why the target directory is seeded and never shared.
#
# Compiled libraries are hard links (no disk, no time), which is safe because
# rustc replaces them rather than writing into them. Fingerprints, dep-info
# and everything a build script wrote are real copies: cargo and build scripts
# rewrite those in place. On a Mac every file is a copy-on-write clone.
#
# Quiet and quick when there is nothing to do; does nothing in the main
# checkout, outside git, or with CARGO_TARGET_DIR set.
set -uo pipefail

[ -z "${CARGO_TARGET_DIR:-}" ] || exit 0
here=$(git rev-parse --show-toplevel 2>/dev/null) || exit 0
gitdir=$(cd "$(git rev-parse --git-dir)" && pwd -P) || exit 0
common=$(cd "$(git rev-parse --git-common-dir)" && pwd -P) || exit 0
[ "$gitdir" != "$common" ] || exit 0
main=$(dirname "$common")
[ -d "$main/target" ] && [ -f "$here/Cargo.lock" ] || exit 0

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

mac=0
[ "$(uname)" = Darwin ] && mac=1
start=$SECONDS
seeded=0
stage=""
trap '[ -z "$stage" ] || rm -rf "$stage"' EXIT

for profile in release debug; do
  from="$main/target/$profile/build"
  to="$here/target/$profile/build"
  [ -d "$from" ] || continue
  for pkg in "$from"/*/; do
    pkg=${pkg%/}
    name=${pkg##*/}
    case "$names" in *" $name "*) ;; *) continue ;; esac
    for unit in "$pkg"/*/; do
      unit=${unit%/}
      dst="$to/$name/${unit##*/}"
      [ -e "$dst" ] && continue
      # A unit with no fingerprint never finished building.
      compgen -G "$unit/fingerprint/*.json" >/dev/null || continue
      if [ -z "$stage" ]; then
        mkdir -p "$here/target"
        stage=$(mktemp -d "$here/target/.seed.XXXXXX") || exit 0
      fi
      s="$stage/unit"
      rm -rf "$s"
      ok=1
      if [ "$mac" = 1 ]; then
        cp -cRp "$unit" "$s" 2>/dev/null || { rm -rf "$s"; cp -Rp "$unit" "$s"; } || ok=0
      elif [ -d "$unit/run" ]; then
        # A build script's run: its output files, copied, every one.
        cp -a "$unit" "$s" || ok=0
      else
        mkdir -p "$s/out" && cp -a "$unit/fingerprint" "$s/" || ok=0
        links=()
        for f in "$unit"/out/*; do
          [ -e "$f" ] || continue
          case "$f" in
            *.rlib | *.rmeta | *.so) links+=("$f") ;;
            *.d) cp -p "$f" "$s/out/" || ok=0 ;;
            *)
              if [ -f "$f" ] && [ -x "$f" ]; then
                links+=("$f") # a build script's binary
              else
                cp -a "$f" "$s/out/" || ok=0
              fi
              ;;
          esac
        done
        if [ ${#links[@]} -gt 0 ]; then
          ln "${links[@]}" "$s/out/" 2>/dev/null || cp -p "${links[@]}" "$s/out/" || ok=0
        fi
      fi
      [ "$ok" = 1 ] || continue
      mkdir -p "$to/$name"
      [ -e "$dst" ] || { mv "$s" "$dst" && seeded=$((seeded + 1)); }
    done
  done
done

if [ "$seeded" -gt 0 ]; then
  echo "seed-target: $seeded dependency units from $main/target in $((SECONDS - start))s" >&2
fi
exit 0
