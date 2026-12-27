#!/usr/bin/env python3
"""Where this machine's build and check time went. Reads logs, changes nothing.

    python3 rig/ops/times.py [YYYY-MM-DD]      # a UTC day; today if left out

From the main checkout's target/: build-times.log (scripts/cargo.sh writes a
line a command), gate-*.log (the last gate) and test-times.json."""
import collections, datetime, glob, json, os, re, subprocess, sys

common = subprocess.check_output(["git", "rev-parse", "--git-common-dir"], text=True).strip()
target = os.path.join(os.path.dirname(os.path.abspath(common)), "target")
day = sys.argv[1] if len(sys.argv) > 1 else datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")


def kind_of(cmd):
    """What a command line was for, in a few words."""
    crate = re.search(r"(?:-p|--package) (\w+)", cmd)
    crate = crate.group(1) if crate else ("workspace" if "--workspace" in cmd else "?")
    if "wasm-release" in cmd:
        return "the page's module (wasm-release)"
    if "wasm-quick" in cmd:
        return "the page's module (quick)"
    if "wasm32" in cmd:
        return "browser type-check"
    for word in ("clippy", "check", "test", "bench", "build", "run", "fmt"):
        if re.search(r"cargo (?:\S+ )*?%s\b" % word, cmd):
            if word == "test" and "--no-run" in cmd and crate in ("workspace", "?"):
                return "test programs, whole workspace"
            return "%s %s%s" % (word, crate, "" if "--release" in cmd or word in ("clippy", "check") else " (debug)")
    return cmd[:40]


rows = []
for line in open(os.path.join(target, "build-times.log"), errors="replace"):
    f = line.rstrip("\n").split("\t")
    if len(f) < 9 or not f[0].startswith(day):
        continue
    end = datetime.datetime.strptime(f[0], "%Y-%m-%dT%H:%M:%SZ").timestamp()
    rows.append(dict(start=end - int(f[1]), end=end, secs=int(f[1]), kind=f[2], warm=f[3],
                     crates=int(f[4]), load=f[6], tag=f[7], cmd=kind_of(f[8])))

total = sum(r["secs"] for r in rows)
print("%s: %d commands, %.0f min in all, %d checkouts" % (day, len(rows), total / 60, len({r["tag"] for r in rows})))
# Wall time at least one command ran, and how many ran at once.
marks = sorted([(r["start"], 1) for r in rows] + [(r["end"], -1) for r in rows], key=lambda m: (m[0], -m[1]))
at_once, last, by = 0, None, collections.Counter()
for t, d in marks:
    if last is not None:
        by[at_once] += t - last
    at_once, last = at_once + d, t
busy = sum(s for n, s in by.items() if n)
print("clock time with something running: %.0f min; of it, by how many at once: %s" % (
    busy / 60, ", ".join("%d: %.0f min" % (n, s / 60) for n, s in sorted(by.items()) if n)))
print("cold builds: %d, %.0f min" % (sum(r["warm"] == "cold" for r in rows), sum(r["secs"] for r in rows if r["warm"] == "cold") / 60))

print("\n%8s %5s %7s %7s %7s  what" % ("min", "times", "median", "worst", "alone"))
groups = collections.defaultdict(list)
for r in rows:
    groups[(r["kind"], r["cmd"])].append(r)
for (kind, cmd), g in sorted(groups.items(), key=lambda x: -sum(r["secs"] for r in x[1]))[:22]:
    secs = sorted(r["secs"] for r in g)
    alone = sorted(r["secs"] for r in g if not any(
        o is not r and min(o["end"], r["end"]) - max(o["start"], r["start"]) > 2 for o in rows))
    print("%8.1f %5d %6ds %6ds %7s  %s %s" % (sum(secs) / 60, len(g), secs[len(secs) // 2], secs[-1],
                                            "%ds" % alone[len(alone) // 2] if alone else "-", kind, cmd))

print("\nlast gate:")
for name in ("fmt", "one", "lint", "wasm", "tests", "timing"):
    p = os.path.join(target, "gate-%s.log" % name)
    if os.path.exists(p):
        stamp = datetime.datetime.fromtimestamp(os.path.getmtime(p), datetime.timezone.utc).strftime("%d %H:%M")
        print("  gate-%s.log, ended %s" % (name, stamp))
        if name in ("tests", "timing"):
            text = open(p, errors="replace").read().splitlines()
            for l in text[-20:]:
                if re.search(r"test-all:|^ +[\d.]+ s", l):
                    print("    " + l.strip()[:200])
try:
    t = json.load(open(os.path.join(target, "test-times.json")))
    flat = {k: (v if isinstance(v, (int, float)) else max([x for x in v.values() if isinstance(x, (int, float))], default=0) if isinstance(v, dict) else 0) for k, v in t.items()}
    print("\nslowest test programs on record: " + ", ".join("%s %.0fs" % (k, s) for k, s in sorted(flat.items(), key=lambda x: -x[1])[:15]))
except (OSError, ValueError):
    pass
