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
# **A wrong archive is never linked.** The key is a hash of the fields `fields` prints (compiler, Cargo.lock, every Cargo.toml, the
# root profiles and any cargo config, RUSTFLAGS, the installed ALSA headers, the set's name); a .manifest beside each archive
# records them and its sha256, which unpack checks before use, and a miss says which field moved (`CACHE MISS: ...`); an archive of another key is not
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

# What a key is made of, one field a line, so that a miss can say which field moved.
fields() { # fields <set>
  echo "rustc=$(rustc -V 2>/dev/null)"
  echo "lock=$(sha256sum Cargo.lock | cut -c1-12)"
  echo "manifests=$(cat Cargo.toml crates/*/Cargo.toml | sha256sum | cut -c1-12)"
  echo "profiles=$({ sed -n '/^\[profile/,$p' Cargo.toml; cat .cargo/config.toml 2>/dev/null; } | sha256sum | cut -c1-12)"
  echo "rustflags=${RUSTFLAGS:-}"
  echo "alsa=$(dpkg-query -W -f='${source:Upstream-Version}' libasound2-dev 2>/dev/null || echo none)"
  echo "set=$1"
}
key_of() { fields "$1" | sha256sum | cut -c1-16; } # key_of <set>
# Why there is no archive for this key: the fields of the archives that are there, against ours.
why_missed() { # why_missed <dir> <set>
  local old
  old=$(ls -t "$1"/libs-"$2"-????????????????.manifest 2>/dev/null | head -1)
  if [ -z "$old" ]; then echo "CACHE MISS: $2: no archive of this set at all in $1"; return; fi
  local diff
  diff=$(diff <(grep -v '^sha256=\|^bytes=' "$old") <(fields "$2") | sed -n 's/^> //p' | tr '\n' ';')
  local was
  was=$(diff <(grep -v '^sha256=\|^bytes=' "$old") <(fields "$2") | sed -n 's/^< //p' | tr '\n' ';')
  echo "CACHE MISS: $2: the newest archive is of [$was] and this checkout is [$diff]: compiling instead"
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
      { fields "$s"; echo "sha256=$(sha256sum "$file" | cut -d' ' -f1)"; echo "bytes=$(stat -c %s "$file")"; } >"${file%.tar.zst}.manifest"
      echo "libs-pack: $s: $(wc -l <"$list") packages, $(du -sm "$file" | cut -f1) MB, $((SECONDS - start)) s: $file"
      rm -f "$list"
    done ;;
  unpack)
    dir=${2:?where from}; target=${3:-$caller/target}; status=0
    for s in "${ORDER[@]}"; do
      file="$dir/libs-$s-$(key_of "$s").tar.zst"
      if [ ! -f "$file" ]; then why_missed "$dir" "$s"; status=3; continue; fi
      want=$(sed -n 's/^sha256=//p' "${file%.tar.zst}.manifest" 2>/dev/null)
      have=$(sha256sum "$file" | cut -d' ' -f1)
      if [ -z "$want" ] || [ "$want" != "$have" ]; then echo "CACHE MISS: $s: the archive's checksum is not the one its manifest records (or there is no manifest): not used, compiling instead"; status=3; continue; fi
      mkdir -p "$target/${SETS[$s]}/build"
      start=$SECONDS
      zstd -dc -T0 "$file" | tar -C "$target/${SETS[$s]}/build" --skip-old-files -xf -
      echo "libs-pack: $s unpacked into $target/${SETS[$s]}/build in $((SECONDS - start)) s"
    done
    exit $status ;;
  *) sed -n 2,9p "$0"; exit 2 ;;
esac
