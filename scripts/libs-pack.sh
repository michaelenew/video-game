#!/usr/bin/env bash
# libs-pack: the compiled third-party libraries, packed and unpacked, so that a cold container compiles only our own crates.
#
#   ./scripts/libs-pack.sh key                  # the key of what would be packed, one line per set
#   ./scripts/libs-pack.sh pack   <dir>         # one archive per set in <dir>, named with its key (nothing is published)
#   ./scripts/libs-pack.sh unpack <dir> [target-dir]   # each archive whose key is the key of this checkout, into target/
#
# Why (the owner, 2027-01-02: a cold build in 10 minutes, and "Precompiled external libs is fine as long as it's reasonably
# done"): third-party libraries are 61% of a cold native build's work. The units are the ones scripts/seed-target.sh already
# moves between worktrees, `target/<profile>/build/<package>/<hash>/`, of the packages Cargo.lock takes from a registry.
#
# **A wrong archive is never linked.** The key is a hash of what warm.sh keys on (Cargo.lock, every Cargo.toml, the
# compiler's exact version) and of the root profile settings, the set's name and RUSTFLAGS; an archive of another key is not
# unpacked at all, and the compile is the fallback (exit 3). Beyond that, cargo judges every unit by its own fingerprint and
# the unit's directory is named by a hash of its inputs, so a unit that does not fit is compiled, not reused.
# Every file is stored with one date (2026-01-01), the date scripts/seed-target.sh gives every library, so cargo sees them alike.
set -uo pipefail
caller=$PWD # unpack goes where it was asked from, not to the checkout the script lives in
cd "$(dirname "$0")/.."
# profile directory under target/ for each set
declare -A SETS=( [release]=release [wasm-quick]=wasm32-unknown-unknown/wasm-quick [wasm-release]=wasm32-unknown-unknown/wasm-release [wasm-quick-host]=wasm-quick [wasm-release-host]=wasm-release )
# the -host sets are what a cross build runs on the build machine: build scripts and procedural macros, under target/<profile>
ORDER=(release wasm-quick wasm-release wasm-quick-host wasm-release-host)

key_of() { # key_of <set>
  { cat Cargo.lock Cargo.toml crates/*/Cargo.toml; rustc -vV; sed -n '/^\[profile/,$p' Cargo.toml; cat .cargo/config.toml 2>/dev/null
    echo "set=$1 rustflags=${RUSTFLAGS:-}"; } 2>/dev/null | sha256sum | cut -c1-16
}
names() { # registry package names, one per line
  awk '/^\[\[package\]\]/ { if (n != "" && s) print n; n = ""; s = 0 } /^name = / { n = $3; gsub(/"/, "", n) } /^source = / { s = 1 } END { if (n != "" && s) print n }' Cargo.lock | sort -u
}

case "${1:-}" in
  key) for s in "${ORDER[@]}"; do echo "$s $(key_of "$s")"; done ;;
  pack)
    out=${2:?where to}; mkdir -p "$out"; reg=$(names)
    for s in "${ORDER[@]}"; do
      base=target/${SETS[$s]}/build
      [ -d "$base" ] || { echo "libs-pack: no $base, skipped $s"; continue; }
      list=$(mktemp)
      for n in $reg; do [ -d "$base/$n" ] && echo "$n"; done >"$list"
      file="$out/libs-$s-$(key_of "$s").tar.zst"
      start=$SECONDS
      tar -C "$base" --mtime='2026-01-01 00:00:00' --sort=name -cf - -T "$list" | zstd -q -T0 -${ZSTD_LEVEL:-3} -f -o "$file"
      echo "libs-pack: $s: $(wc -l <"$list") packages, $(du -sm "$file" | cut -f1) MB, $((SECONDS - start)) s: $file"
      rm -f "$list"
    done ;;
  unpack)
    dir=${2:?where from}; target=${3:-$caller/target}; status=0
    for s in "${ORDER[@]}"; do
      file="$dir/libs-$s-$(key_of "$s").tar.zst"
      if [ ! -f "$file" ]; then echo "libs-pack: no archive for $s with this key ($(key_of "$s")): compile instead"; status=3; continue; fi
      mkdir -p "$target/${SETS[$s]}/build"
      start=$SECONDS
      zstd -dc -T0 "$file" | tar -C "$target/${SETS[$s]}/build" --skip-old-files -xf -
      echo "libs-pack: $s unpacked into $target/${SETS[$s]}/build in $((SECONDS - start)) s"
    done
    exit $status ;;
  *) sed -n 2,9p "$0"; exit 2 ;;
esac
