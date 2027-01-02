# Proposal: a workflow that builds and publishes the library cache (option b) — NOT committed into `.github`

Status: PROPOSAL 2027-01-02, for the owner's choice. The session that was to publish the cache by hand was refused
("Creating, editing, or deleting releases is not permitted for this session type", HTTP 403), so nothing is published. Context:
[operational-efficiency.md](operational-efficiency.md) section 8. The workflow would be a repository change: a file under
`.github/workflows/`, which the owner must allow, and it would run with the repository's own token, not a session's.

## What it does

Runs on a change to `Cargo.lock`, `rust-toolchain.toml`, the root `Cargo.toml` (the profiles) or any `crates/*/Cargo.toml` pushed to the
line or to `main`, and by hand. A runner compiles the third-party libraries, packs the five sets with `scripts/libs-pack.sh`, and puts
them on the `build-cache` pre-release with `scripts/libs-publish.py`, keeping the two newest keys of each set. It does not touch the
`launcher` release (`launcher.yml` creates, edits and uploads to that tag only) or the Pages deploy (`pages.yml`).

## The file (proposed `.github/workflows/build-cache.yml`)

```yaml
name: build-cache
on:
  push:
    branches: [main, claude/world-engagement-plan-x5amk6]
    paths: [Cargo.lock, rust-toolchain.toml, Cargo.toml, 'crates/*/Cargo.toml', scripts/libs-pack.sh]
  workflow_dispatch:
concurrency: { group: build-cache, cancel-in-progress: false }
permissions: { contents: write }          # a release and its assets, and the tag
jobs:
  cache:
    runs-on: ubuntu-24.04
    timeout-minutes: 90
    steps:
      - uses: actions/checkout@v4
      - run: rustup show                  # rust-toolchain.toml: the exact compiler and the wasm target
      - run: sudo apt-get update && sudo apt-get install -y --no-install-recommends libasound2-dev zstd
      - name: Compile the third-party libraries (every set the cache holds)
        run: |
          cargo test --locked --release --workspace --no-run
          cargo build --locked -p game --target wasm32-unknown-unknown --profile wasm-quick
          cargo build --locked -p game --target wasm32-unknown-unknown --profile wasm-release
      - run: ZSTD_LEVEL=19 ./scripts/libs-pack.sh pack cache
      - name: Publish
        env: { GH_TOKEN: '${{ github.token }}' }
        run: python3 scripts/libs-publish.py publish cache
```

(`libs-publish.py` uses `gh api`, which works with the workflow's token; the release, its tag and the asset uploads are the
calls a session was refused.) The compile step builds our crates too, which is wasted work (about a third of the time) but leaves
the same units a gate and a page test would produce, so the key and the units match by construction; a leaner step could build only
the registry packages (`cargo build --locked -p <each>`), not done here.

## Cost per run

Measured on a four-core container with no graphics card, cold: the third-party half of the native test build is 1,647 unit-seconds;
the page's two profiles and their build-machine halves are of the same order each, so a run is roughly **7 + 7 + 9 minutes of
compile on four cores, about 10 to 12 for the -19 packing (276 s, 136 s, 115 s and two of about 30 s here), about 35 minutes per
run**, with no tests. ESTIMATE for the GitHub-hosted runner. The repository is public, so hosted Linux runner minutes are free
(a standard runner has 4 cores and 16 GB; on a private repository it would be 2 cores and 8 GB and about twice as long, inside the
free allowance at a few runs a quarter). Runs happen only when the lock, the compiler or the profiles change, which the
[pinning rule](../../context/code-health.md#operational-efficiency) holds to about once a quarter.

## Will a runner's archives be accepted in our containers?

- **Same compiler and target:** `rust-toolchain.toml` names `1.100.1` exactly and the triple is `x86_64-unknown-linux-gnu` on both.
- **Different paths:** proved not to matter: the proof unpacked into a fresh worktree at another path and cargo compiled only our crates.
- **The operating system:** our container is Ubuntu 24.04.5 LTS (`gcc` 13.3); `ubuntu-24.04` is the same release. A hosted image's
  packages move under it, so the key includes the installed ALSA headers as their *upstream* version (`1.2.11`, not the distribution's
  patch suffix), because only a major change could alter a compiled crate; the compiled libraries link `libc` and `libasound`
  dynamically at the final link, not inside the archive.
- **What stays unproved:** that a runner produces the same units' hash directory names. They hash the compiler, the features,
  the profile and the package source, not the machine; the same lock and the same compiler give the same names (this is also
  what made the unpack work between two worktrees). It is checked the first time: the workflow's own last step can be
  `./scripts/libs-pack.sh unpack cache fresh-target && cargo test --locked --release --workspace --no-run --target-dir fresh-target` and must compile only our crates.
- **A miss** prints `CACHE MISS: <set>: ... [field] ...`; it costs the compile it always did.

## What it does not do

It does not publish anything from a session; it does not hold a secret (the token is the workflow's own); it contains no crate of
ours in the release (the packer takes only packages Cargo.lock gives a registry source); it does not run on pull requests.
