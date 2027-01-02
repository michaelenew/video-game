#!/usr/bin/env bash
# Install the tools that are not on every machine, once, and only the ones
# asked for.
#
#   ./scripts/setup-tools.sh web     # the browser build: wasm-bindgen-cli
#   ./scripts/setup-tools.sh shot    # headless screenshots: Xvfb, a software
#                                    # Vulkan driver, ImageMagick
#   ./scripts/setup-tools.sh browser # loading the built page: Playwright and
#                                    # its Chromium, for scripts/web-smoke.sh
#   ./scripts/setup-tools.sh broker  # an MQTT broker on this machine, for
#                                    # scripts/room-desktop.sh
#   ./scripts/setup-tools.sh desktop # the desktop build on Linux: ALSA's
#                                    # headers, for the game's sound
#   ./scripts/setup-tools.sh art     # building a character's model: Blender
#                                    # as a Python module, MakeHuman's data
#   ./scripts/setup-tools.sh all
#
# Idempotent: a tool already there at the right version is skipped in under a
# second, so it is safe to run at the start of every session and every CI job.
# It is the one place the install steps are written down -- the Pages workflow
# calls it, a cloud environment's setup script calls it, and a person on a new
# machine calls it -- so they cannot drift apart.
#
# Made to be started in the background and checked later:
#
#   ./scripts/setup-tools.sh web > target/setup-tools.log 2>&1 &
#   ...                                  # do the work that does not need it
#   wait; tail -n 3 target/setup-tools.log   # before the step that does
#
# Every line it prints says what it did or why it could not, and it exits
# non-zero if anything it was asked for is still missing at the end, so a
# caller can tell "installed" from "gave up" without reading the log.
#
# What each target needs and why:
#
# web   `wasm-bindgen` at exactly the version of the `wasm-bindgen` crate in
#       Cargo.lock; `crates/web/build-game.sh` refuses any other. It is a cargo
#       install, about ninety seconds cold. The wasm target itself comes from
#       rust-toolchain.toml and needs nothing here.
#
# shot  `scripts/screenshot.sh` renders the desktop build under Xvfb with the
#       lavapipe software rasteriser and grabs the window with ImageMagick.
#       Debian packages, so this half only works where apt-get exists and this
#       is root (or sudo works); elsewhere it prints the package list and
#       leaves the rest to you.
#
# browser
#       `scripts/web-smoke.sh` loads the built page in headless Chromium
#       through Playwright, installed globally with npm so one copy serves
#       every checkout. The browser download is the slow part, a couple of
#       hundred megabytes; a machine that already has one (the cloud
#       containers do, at PLAYWRIGHT_BROWSERS_PATH) is skipped.
#
# broker
#       `scripts/room-desktop.sh` has a page and the desktop build meet in a
#       room, through mosquitto on this machine rather than a public broker.
#       A Debian package, like `shot`.
#
# desktop
#       The desktop build itself, on Linux: the game has sound
#       (`docs/design/sound.md`), Bevy's audio reaches the card through ALSA,
#       and `alsa-sys` wants ALSA's headers to compile. `libasound2-dev`, a
#       Debian package like `shot`. The browser build needs nothing: a page's
#       audio is the browser's.
#
# art   `art/blender.sh` runs the scripts that build a character's model
#       (`art/README.md`): Blender as the `bpy` package, at the version the
#       scripts were written against, in a virtual environment under
#       target/art/venv (a download of about four hundred megabytes; it wants
#       the Python that version of `bpy` was built for, 3.13), and
#       MakeHuman's CC0 base body, targets and rig, sparse-cloned at a pinned
#       commit into target/art/makehuman. Not needed to build or play the
#       game: the model it makes is committed.
set -euo pipefail
cd "$(dirname "$0")/.."

status=0

# --- the browser build -------------------------------------------------------
web() {
  local want have
  want=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[",]/, "", $3); print $3; exit }' Cargo.lock)
  have=$(wasm-bindgen --version 2>/dev/null | awk '{print $2}' || true)
  if [ "$have" = "$want" ]; then
    echo "web: wasm-bindgen $want already installed"
    return
  fi
  echo "web: installing wasm-bindgen-cli $want (have ${have:-none}); this is a cargo build of about a minute and a half"
  if cargo install wasm-bindgen-cli --version "$want" --locked --force >/dev/null 2>&1; then
    echo "web: wasm-bindgen $want installed"
  else
    echo "web: FAILED: cargo install wasm-bindgen-cli --version $want --locked" >&2
    status=1
  fi
}

# --- Debian packages, for `shot` and `broker` --------------------------------
# apt_packages <target> <what, for the log> <package...>
apt_packages() {
  local target="$1" what="$2"
  shift 2
  local missing=""
  for p in "$@"; do
    dpkg -s "$p" >/dev/null 2>&1 || missing="$missing $p"
  done
  if [ -z "$missing" ]; then
    echo "$target: $what already installed"
    return
  fi
  if ! command -v apt-get >/dev/null 2>&1; then
    echo "$target: no apt-get here; install the equivalents of:$missing" >&2
    status=1
    return
  fi
  local sudo=""
  if [ "$(id -u)" != 0 ]; then
    if command -v sudo >/dev/null 2>&1; then sudo="sudo"; else
      echo "$target: not root and no sudo; run: apt-get install -y$missing" >&2
      status=1
      return
    fi
  fi
  echo "$target: installing$missing"
  if $sudo apt-get install -y --no-install-recommends $missing >/dev/null 2>&1 \
     || { $sudo apt-get update >/dev/null 2>&1 && $sudo apt-get install -y --no-install-recommends $missing >/dev/null 2>&1; }; then
    echo "$target: installed$missing"
  else
    echo "$target: FAILED: apt-get install -y$missing" >&2
    status=1
  fi
}

# --- the library cache ---------------------------------------------------------
# `zstd` unpacks the compiled third-party libraries scripts/warm.sh fetches (scripts/libs-pack.sh); the image does not have it.
libs() {
  apt_packages libs "zstd, for the library cache" zstd
}

# --- headless screenshots ------------------------------------------------------
shot() {
  apt_packages shot "Xvfb, lavapipe and ImageMagick" xvfb imagemagick mesa-vulkan-drivers libxkbcommon-x11-0
  shot_cpu
}

# **Can this processor run the software graphics driver?** (2026-12-28: a
# container on a host with AVX-512 VNNI but without AVX-VNNI, kernel v5796's
# second kind, had the driver (lavapipe, Mesa's LLVM code generator) die with
# an illegal instruction in the game and in every picture script; vector
# width, one thread and the optimiser off did not help.) Mesa has no
# CPU-feature override and the image's SwiftShader cannot draw to a window
# (no VK_KHR_xlib_surface), so the machine is what decides: this says so up
# front, with the reason, instead of a game that dies.
shot_cpu() {
  local flags
  flags=$(grep -m1 '^flags' /proc/cpuinfo 2>/dev/null || true)
  if [ -z "$flags" ]; then
    echo "shot: cannot read /proc/cpuinfo; not checked" >&2
    return 0
  fi
  case " $flags " in
    *" avx512_vnni "*)
      case " $flags " in
        *" avx_vnni "*) echo "shot: processor has avx_vnni: pictures work here" ;;
        *)
          echo "shot: FAILED: this processor has avx512_vnni but not avx_vnni; the software graphics driver dies with an illegal instruction on it (seen 2026-12-28), so no picture can be taken in this container. Ask for one where 'grep -c avx_vnni /proc/cpuinfo' is not 0 (kernel v5796 on a Sapphire Rapids host had it)." >&2
          status=1
          ;;
      esac
      ;;
    *) echo "shot: processor has no avx512_vnni: not the known fault" ;;
  esac
}

# --- a broker for a room on this machine ------------------------------------------
broker() {
  apt_packages broker "mosquitto" mosquitto
}

# --- the desktop build's own system library ---------------------------------------
desktop() {
  apt_packages desktop "ALSA's headers" libasound2-dev
}

# --- building a character's model ------------------------------------------------
BPY_VERSION=5.2.2
MAKEHUMAN_COMMIT=a8bc2d54ff0ac92e78ff71431b1023eda42bf482
art() {
  local py=target/art/venv/bin/python
  mkdir -p target/art
  if [ -x "$py" ] && "$py" -c "import bpy, sys; sys.exit(bpy.app.version_string.split()[0] != '$BPY_VERSION')" >/dev/null 2>&1; then
    echo "art: blender $BPY_VERSION already installed"
  else
    local base
    base=$(command -v python3.13 || command -v python3)
    echo "art: installing blender $BPY_VERSION as a python module (about 400 MB)"
    if "$base" -m venv target/art/venv >/dev/null 2>&1 \
       && target/art/venv/bin/pip install --quiet "bpy==$BPY_VERSION" >/dev/null 2>&1; then
      echo "art: blender $BPY_VERSION installed"
    else
      echo "art: FAILED: $base -m venv target/art/venv && target/art/venv/bin/pip install bpy==$BPY_VERSION (bpy $BPY_VERSION wants Python 3.13)" >&2
      status=1
    fi
  fi
  local mh=target/art/makehuman
  if [ -d "$mh/makehuman/data/3dobjs" ] && [ "$(git -C "$mh" rev-parse HEAD 2>/dev/null)" = "$MAKEHUMAN_COMMIT" ]; then
    echo "art: makehuman's data already there"
  else
    echo "art: fetching makehuman's CC0 body, targets and rig"
    rm -rf "$mh"
    if git clone --quiet --filter=blob:none --sparse --no-checkout https://github.com/makehumancommunity/makehuman.git "$mh" \
       && git -C "$mh" sparse-checkout set makehuman/data/3dobjs makehuman/data/rigs makehuman/data/targets \
       && git -C "$mh" checkout --quiet "$MAKEHUMAN_COMMIT"; then
      echo "art: makehuman's data fetched"
    else
      echo "art: FAILED: git clone https://github.com/makehumancommunity/makehuman.git at $MAKEHUMAN_COMMIT" >&2
      status=1
    fi
  fi
  ln -sfn makehuman/makehuman/data target/art/mh
}

# --- the page in a browser -----------------------------------------------------
browser() {
  if ! command -v node >/dev/null 2>&1 || ! command -v npm >/dev/null 2>&1; then
    echo "browser: FAILED: node and npm are needed first" >&2
    status=1
    return
  fi
  local root
  root=$(npm root -g)
  # **Pinned** (the owner, 2027-01-02: versions not covered by the lock are pinned and seldom moved). Moved only in a commit of
  # its own, with the page test rerun: docs/context/operations/check-times.md, "Versions that decide a build".
  local PLAYWRIGHT_VERSION=1.63.0
  if [ -d "$root/playwright" ]; then
    have=$(node -e "console.log(require('$root/playwright/package.json').version)" 2>/dev/null || echo unknown)
    [ "$have" = "$PLAYWRIGHT_VERSION" ] ||
      echo "browser: WARNING: playwright $have is installed and $PLAYWRIGHT_VERSION is the pinned one (the image's, or an older setup): the page test was last run on $PLAYWRIGHT_VERSION" >&2
  fi
  if [ ! -d "$root/playwright" ]; then
    echo "browser: installing playwright $PLAYWRIGHT_VERSION globally"
    if ! npm install -g "playwright@$PLAYWRIGHT_VERSION" >/dev/null 2>&1; then
      echo "browser: FAILED: npm install -g playwright@$PLAYWRIGHT_VERSION" >&2
      status=1
      return
    fi
  fi
  # Ask Playwright itself whether its Chromium is where it expects; the path
  # depends on its version and on PLAYWRIGHT_BROWSERS_PATH, so nothing here
  # guesses it.
  if node -e "
      const { createRequire } = require('node:module');
      const { chromium } = createRequire('$root/')('playwright');
      require('node:fs').accessSync(chromium.executablePath());
    " >/dev/null 2>&1; then
    echo "browser: playwright and its chromium already installed"
    return
  fi
  echo "browser: downloading playwright's chromium"
  if npx --prefix "$root/.." playwright install chromium >/dev/null 2>&1 \
     || node "$root/playwright/cli.js" install chromium >/dev/null 2>&1; then
    echo "browser: chromium installed"
  else
    echo "browser: FAILED: npx playwright install chromium" >&2
    status=1
  fi
}

if [ $# -eq 0 ]; then
  sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
  exit 2
fi
for target in "$@"; do
  case "$target" in
    web) web ;;
    shot) shot ;;
    browser) browser ;;
    broker) broker ;;
    desktop) desktop ;;
    libs) libs ;;
    art) art ;;
    all) desktop; libs; web; shot; browser; broker; art ;;
    *) echo "unknown target '$target': desktop, web, shot, browser, broker, art or all" >&2; exit 2 ;;
  esac
done
exit $status
