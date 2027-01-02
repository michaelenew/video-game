#!/usr/bin/env python3
"""check-pins: what decides what gets compiled does not move by accident (the owner, 2027-01-02: versions "pinned and
seldom updated ... I don't want this to turn into a recurring hidden cost").

  python3 scripts/check-pins.py

Fails when: rust-toolchain.toml's channel is not an exact version (`stable` or `1.100` would move under us); a script, a
workflow or a hook runs a building `cargo` command without `--locked` (cargo may rewrite Cargo.lock, which changes the library
cache's key with nobody deciding it); or the recorded versions in docs/context/operations/check-times.md ("Versions that
decide a build") name a compiler other than the one pinned. scripts/cargo.sh adds --locked itself, so a call through it is fine.
"""
import glob, re, sys

bad = []
toml = open("rust-toolchain.toml").read()
m = re.search(r'^channel\s*=\s*"([^"]+)"', toml, re.M)
if not m or not re.fullmatch(r"\d+\.\d+\.\d+", m.group(1)):
    bad.append(f"rust-toolchain.toml: channel {m.group(1) if m else '(none)'} is not an exact x.y.z version")
pinned = m.group(1) if m else None

BUILDING = r"cargo (?:build|test|run|check|clippy|install|doc|bench|rustc)\b"
files = (glob.glob("scripts/*.sh") + glob.glob("crates/web/*.sh") + glob.glob(".github/workflows/*.yml")
         + glob.glob(".claude/hooks/*.sh") + glob.glob("art/*.sh"))
for f in files:
    for n, line in enumerate(open(f, errors="replace"), 1):
        s = line.strip()
        if s.startswith("#") or "cargo.sh" in s or "--locked" in s or "--frozen" in s:
            continue
        # a command, not a sentence: cargo at the start of the line or after a shell operator
        if re.search(r"(^|[;&|(]\s*|\$\(|exec |if |! |then |run: )" + BUILDING, s) and not s.startswith(("echo", '"')):
            bad.append(f"{f}:{n}: a building cargo command without --locked: {s[:100]}")

notes = open("docs/context/operations/check-times.md").read()
v = re.search(r"\| The compiler \|\s*`?([0-9]+\.[0-9]+\.[0-9]+)", notes)
if pinned and v and v.group(1) != pinned:
    bad.append(f"check-times.md records compiler {v.group(1)} but rust-toolchain.toml pins {pinned}")

for b in bad:
    print(b)
print(f"check-pins: {'FAIL' if bad else 'PASS'}: {len(files)} files, compiler {pinned}")
sys.exit(1 if bad else 0)
