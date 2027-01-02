#!/usr/bin/env bash
# Build the whole game as a web page.
#
#   ./crates/web/build-game.sh   ->  target/web/
#   ./crates/web/build-game.sh --quick
#
# `--quick` is for a check on this machine (`scripts/web-smoke.sh`): the same
# source without the pass over the whole program, a third larger and a little
# slower, in a fraction of the time. Never publish one.
#
# Three files, a marker and a folder: the page, the wasm-bindgen glue, the
# module, and `assets/` with the characters' models, fetched as they are wanted.
# Serve the directory over HTTP -- ES modules and `fetch` do not work from a
# `file://` URL -- or publish it. `.github/workflows/pages.yml` runs exactly
# this and hands the directory to GitHub Pages.
#
# What comes out is the same build the desktop runs: see
# `crates/game/src/platform.rs` for the places the two differ, and
# `docs/design/web.md` for why it is the whole game rather than a cut-down one.
set -euo pipefail
cd "$(dirname "$0")/../.."

# The source as it stands, in one line: the commit, and `+dirty` with a digest
# if any file differs from it. Kept beside the page (target/web-from.txt), and
# asked for alone with `--from`: `scripts/web-smoke.sh` holds one to the other.
source_now() {
  local from
  from=$(git rev-parse HEAD 2>/dev/null || echo dev)
  if [ -n "$(git status --porcelain 2>/dev/null)" ]; then
    from="$from+dirty-$({ git diff HEAD --binary; git ls-files -z --others --exclude-standard | xargs -0 -r sha1sum; } | sha1sum | cut -c1-10)"
  fi
  echo "$from"
}
if [ "${1:-}" = --from ]; then
  source_now
  exit 0
fi

PROFILE=wasm-release
if [ "${1:-}" = --quick ]; then
  PROFILE=wasm-quick
fi
OUT=target/web
WASM=target/wasm32-unknown-unknown/$PROFILE/game.wasm

# ---------------------------------------------------------------------------
# The glue generator has to match the crate it is generating glue for.
#
# A mismatch does not fail the build. It fails in the browser, at load, with a
# message about schema versions that reads like a bug in the game -- so it is
# checked here, where the fix is one line and can be printed.
# ---------------------------------------------------------------------------
want=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[",]/, "", $3); print $3; exit }' Cargo.lock)
have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
if [ "$have" != "$want" ]; then
  echo "wasm-bindgen ${have:-(not installed)} but the lock file wants $want." >&2
  echo "  ./scripts/setup-tools.sh web" >&2
  exit 1
fi

rustup target add wasm32-unknown-unknown >/dev/null 2>&1 || true

# `wasm-release` is `release` with `opt-level = "s"`, `panic = "abort"` and the
# symbols stripped: small, because download size is the cost of a link
# somebody is not sure they want to click, but not at any speed (the root
# `Cargo.toml` says what `z` cost a frame).
#
# `ARENA_BUILD` is baked into the module and sent in the hello two players
# trade before a match (`crates/game/src/online.rs`, `terms`): two pages from
# different deploys are told so, rather than left to desync.
#
# The commit alone, the way `crates/game/build.rs` stamps a desktop build, so
# a desktop built from the deployed commit can join a page's room.
ARENA_BUILD="$(git rev-parse --short=7 HEAD 2>/dev/null || echo dev)"
export ARENA_BUILD
# Asked before the build, and gone while there is no whole page to speak for.
FROM=$(source_now)
rm -f target/web-from.txt
# The messages say where the game's build script put what it baked.
mkdir -p target # a fresh worktree has none yet (2027-01-02)
MESSAGES=target/web-build.json
./scripts/cargo.sh build -p game --target wasm32-unknown-unknown --profile "$PROFILE" \
  --message-format=json-render-diagnostics >"$MESSAGES"

rm -rf "$OUT"
mkdir -p "$OUT"
wasm-bindgen --target web --no-typescript --out-name game --out-dir "$OUT" "$WASM"

# The characters' models, beside the page: the game reads each one the first
# time somebody plays the class (`crates/game/src/models.rs`), so the module
# does not carry five of them.
mkdir -p "$OUT/assets"
cp crates/game/assets/*.glb "$OUT/assets/"
# The bred creatures' baked bodies, fetched as the Underfall is entered.
mkdir -p "$OUT/assets/bred"
cp crates/game/assets/bred/*.bred "$OUT/assets/bred/"
# The painted looks' two pictures, fetched by the page when a link asks for one.
cp crates/game/src/paper.jpg "$OUT/assets/"
STROKES=$(python3 - "$MESSAGES" <<'PY'
import json, sys
for line in open(sys.argv[1]):
    if line.startswith("{"):
        m = json.loads(line)
        if m.get("reason") == "build-script-executed" and "/crates/game#" in m["package_id"]:
            print(m["out_dir"] + "/strokes.png")
PY
)
cp "$STROKES" "$OUT/assets/strokes.png"

# ---------------------------------------------------------------------------
# What gets published has to be something a browser will actually accept.
#
# This check is here because the first published build was not. The step it
# replaces ran `wasm-opt -Oz --all-features` to shrink the module;
# `--all-features` tells binaryen it may use everything it knows, GC included,
# and it wrote a type section no browser would parse -- `CompileError: invalid
# value type 0x0 @+198`, on a page that had loaded eighteen megabytes first. It
# passed locally because this machine had a different binaryen from the
# runner's, which is the whole reason a check belongs in the script rather than
# in somebody's memory of having looked once.
#
# `WebAssembly.compile` is the same validator the browser runs, so this is the
# real thing rather than a proxy for it. Node is on every CI runner; when it is
# missing, say so rather than implying the build was checked.
# ---------------------------------------------------------------------------
if command -v node >/dev/null 2>&1; then
  if node --input-type=module -e "
      import { readFile } from 'node:fs/promises';
      await WebAssembly.compile(await readFile('$OUT/game_bg.wasm'));
    "; then
    echo "the module validates"
  else
    echo "REFUSING TO PUBLISH: a browser cannot compile $OUT/game_bg.wasm" >&2
    exit 1
  fi
else
  echo "node not found, so nothing has checked that a browser can load this" >&2
fi

# The controls panel comes from the manual, so the page cannot describe keys the
# game does not have. The build stamp is so a bug report can name a build.
CONTROLS=$(cargo run --locked -q -p manual -- --html)
STAMP="$ARENA_BUILD"
git diff --quiet 2>/dev/null || STAMP="$STAMP+dirty"
STAMP="$STAMP · $(date -u +%Y-%m-%d)"

CONTROLS="$CONTROLS" STAMP="$STAMP" python3 - crates/web/game/index.html "$OUT/index.html" <<'PY'
import os, sys
template, out = sys.argv[1], sys.argv[2]
html = open(template).read()
for marker, value in (("__CONTROLS__", os.environ["CONTROLS"]), ("__BUILD__", os.environ["STAMP"])):
    assert marker in html, f"the page is missing the {marker} placeholder"
    html = html.replace(marker, value)
open(out, "w").write(html)
PY

# GitHub Pages runs Jekyll over anything without this, which is slower and has
# opinions about files beginning with an underscore.
touch "$OUT/.nojekyll"
[ "$PROFILE" = wasm-release ] || FROM="$FROM quick"
echo "$FROM" > target/web-from.txt

echo
echo "$OUT"
ls -l "$OUT" | awk 'NR > 1 { printf "  %-16s %6d KB\n", $9, ($5 + 1023) / 1024 }'
echo
echo "Try it:  python3 -m http.server --directory $OUT 8080"
